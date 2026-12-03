import {accountBenchmarks, benchmarkReading, compareAnalysisDecimal, profitComparisonCurrency, reportingProfitAmount} from './accountAnalysis';
import {isBenchmarkMarketClosed} from './accountBenchmarkMarketCalendar';
import type {ShareAnalysis} from './accountAnalysisShare';
import {assetMoney} from './assetMoney';

export type ShareView = 'rate'|'profit'|'assets'|'winners'|'losers';
type SeriesPoint = {at:number; value:string|null};
export type ShareSeries = {name:string; points:SeriesPoint[]};
export type ShareRank = {name:string; symbol:string; amount:string};
export type ShareCard = {
  view:ShareView;
  title:string;
  period:string;
  metric:string|null;
  metricLabel?:string;
  unit?:string;
  tone?:number;
  comparison?:{label:string; value:string; tone:number; dates?:string};
  note?:string;
  series:ShareSeries[];
  ranks:ShareRank[];
  currencies:string[];
  masked:boolean;
};
const views:ShareView[]=['rate','profit','assets','winners','losers'];
export const shareViews=views;
export function shareViewLabel(view:ShareView,fund:boolean) {
  return {rate:'累计收益率',profit:'累计收益额',assets:'净资产',winners:'最赚钱'+(fund?'基金':'股票'),losers:'最亏钱'+(fund?'基金':'股票')}[view];
}
const date=(at:number)=>new Date(at).toISOString().slice(0,10);
const monthEnd=(month:string)=>Date.UTC(Number(month.slice(0,4)),Number(month.slice(5)),0);
const percent=new Intl.NumberFormat('zh-CN',{style:'percent',maximumFractionDigits:2,signDisplay:'exceptZero'});
export const sharePercent=(value:number)=>percent.format(value);
const scalar=(value:string|null|undefined):string|null=>value!=null&&/^[+-]?\d+(?:\.\d+)?$/.test(value)&&Number.isFinite(Number(value))?value:null;
export function shareMoney(value:string,signed=false) {
  const formatted=assetMoney(value).replace(/^([+-]?)(\d+)/,(_,sign:string,digits:string)=>
    sign+digits.replace(/\B(?=(\d{3})+(?!\d))/g,','));
  return signed&&Number(value)>0?'+'+formatted:formatted;
}
export function accountShareCard(value:ShareAnalysis,view:ShareView,options:{masked:boolean;fund:boolean;method:string;benchmark?:string;currency?:string}):ShareCard {
  const {masked,fund,method}=options;
  const isRank=view==='winners'||view==='losers';
  const label=shareViewLabel(view,fund);
  const start=value.from_date, end=value.to_date;
  const period=start&&end?start===end?start:start+' 至 '+end:start??end??'';
  const card:ShareCard={view,title:isRank?label+' TOP 5':label,period:masked?'':period,metric:null,series:[],ranks:[],currencies:[],masked};
  if(masked)return card;

  const performance='performance' in value?value.performance:null;
  const points=performance?.points??[];
  const last=points.at(-1);
  const currency=performance?.currency;
  const months='activity_history' in value?value.activity_history??[]:[];
  if(isRank){
    const eligible=value.rows.filter(row=>(fund?row.category==='FUND':['STK','ETF'].includes(row.category))&&scalar(row.profit)!=null&&row.profit_basis!=='reported_execution');
    const converted=profitComparisonCurrency(eligible);
    card.currencies=converted?[converted]:[...new Set(eligible.map(row=>row.currency))].sort();
    const currencyPreference=options.currency??currency;
    card.unit=currencyPreference&&card.currencies.includes(currencyPreference)?currencyPreference:card.currencies[0];
    const sign=view==='winners'?1:-1;
    card.ranks=eligible.flatMap(row=>{
      const amount=converted?reportingProfitAmount(row,converted):row.currency===card.unit?row.profit:null;
      return amount&&compareAnalysisDecimal(amount,'0')*sign>0?[{name:row.name,symbol:row.symbol,amount}]:[];
    }).sort((a,b)=>compareAnalysisDecimal(b.amount,a.amount)*sign).slice(0,5);
    if(eligible.some(row=>row.profit_basis==='reported_mtm'))card.note='所选月报期间市值变动盈亏';
    else if(eligible.some(row=>row.profit_basis==='reported_holding'))card.note='按资料所列持仓盈亏排列';
    return card;
  }

  if(view==='assets'){
    card.metricLabel='期末净资产';
    let series=points.map(p=>({at:p.at_ms,value:scalar(p.net_assets)}));
    if(!series.some(p=>p.value!=null))series=months.map(m=>({at:monthEnd(m.report.period),value:scalar(m.report.nav.Total.closing)})).filter(p=>Number.isFinite(p.at));
    const allocation=value.allocation;
    const fallback=allocation?.at_ms!=null&&(!end||date(allocation.at_ms)===end)?scalar(allocation.net_assets):null;
    const observed=series.filter(p=>p.value!=null);
    const headline=series.at(-1)?.value??fallback;
    card.metric=headline==null?null:shareMoney(headline);
    card.unit=currency??value.allocation?.currency??months.at(-1)?.report.currency;
    const first=observed[0];
    const opening=scalar(months[0]?.report.nav.Total.opening);
    if(opening!=null&&!points.length)card.note='期初净资产 '+shareMoney(opening)+' '+(card.unit??'');
    else if(first?.value!=null&&observed.length>1)card.note=(start===date(first.at)?'期初净资产 ':'首个观测点 ')+shareMoney(first.value)+' '+(card.unit??'');
    if(series.length)card.series=[{name:'净资产',points:series}];
    return card;
  }

  if(view==='profit'){
    const principal=method==='本金收益率'&&'principal_return' in value?value.principal_return:undefined;
    const series=points.map(p=>({at:p.at_ms,value:scalar(p.profit??p.source_profit_display)}));
    const headline=method==='本金收益率'?scalar(principal?.net_profit):series.at(-1)?.value;
    card.metric=headline==null?null:shareMoney(headline,true);
    card.unit=currency;
    if(headline!=null)card.tone=Math.sign(Number(headline));
    // The plotted cumulative source amount can have a different base than confirmed principal.
    if(method!=='本金收益率'&&series.length)card.series=[{name:'累计收益额',points:series}];
    if(method==='本金收益率')card.note='按已确认本金';
    return card;
  }

  const reported=performance?.reported_daily?.points??[];
  const reportedByDate=new Map(reported.map(point=>[point.at_ms,point]));
  const originalMwr=method==='资金加权'&&reported.some(p=>p.original_mwr_cumulative)&&!reported.some(p=>p.mwr);
  const series=points.map(p=>{
    const raw=reportedByDate.get(p.at_ms);
    const amount=method==='本金收益率'?p.principal_return?.rate:method==='资金加权'?
      raw?(originalMwr?raw.original_mwr_cumulative:raw.mwr):p.mwr_period:raw?raw.twr:p.twr.interval;
    return {at:p.at_ms,value:scalar(amount?.lower)};
  });
  const principal='principal_return' in value?value.principal_return:undefined;
  const headline=method==='本金收益率'?scalar(principal?.rate?.lower):series.at(-1)?.value;
  card.metric=headline==null?null:sharePercent(Number(headline));
  if(headline!=null)card.tone=Math.sign(Number(headline));
  card.note=method+(originalMwr?' · 原报累计':'');
  if(series.length)card.series=[{name:'我的账户',points:series}];

  const benchmark=('benchmarks' in value?value.benchmarks:undefined)?.find(b=>b.id===options.benchmark);
  const benchmarkName=accountBenchmarks.find(b=>b.id===benchmark?.id)?.name;
  if(!benchmark||!benchmarkName||!last||method==='本金收益率')return card;
  const exact=benchmarkReading(benchmark,last.at_ms,method).value;
  const source=benchmark.reported_daily;
  const reference=!exact?source?.price_reference:undefined;
  // Match the selected account method whenever an aligned comparison exists.
  // Price-only fallback retains its own dates and never claims a same-period result.
  const sameBasis=method==='时间加权'&&!!source?.points.some(p=>p.rate!=null);
  const useReference=!!reference&&!sameBasis;
  const comparison=useReference?reference?.rate:exact;
  if(comparison){
    card.comparison={label:useReference?benchmarkName:benchmarkName+' 同期',value:sharePercent(Number(comparison.lower)),
      tone:Math.sign(Number(comparison.lower)),dates:useReference&&reference?date(reference.from_ms)+' 至 '+date(reference.to_ms):undefined};
  }
  const indexSeries:SeriesPoint[]=source
    ? (useReference||sameBasis?source.points.flatMap(p=>{
        const value=scalar((useReference?p.price_reference_rate:p.rate)?.lower);
        return value===null&&p.quote_ms==null&&isBenchmarkMarketClosed(benchmark.id,p.at_ms)?[]:[{at:p.at_ms,value}];
      }):[])
    : method==='时间加权'&&benchmark.daily_points?.length?benchmark.daily_points.map(p=>({at:p.at_ms,value:scalar(p.rate?.lower)}))
      :benchmark.points.map(p=>({at:p.at_ms,value:scalar((method==='资金加权'?p.mwr_period:p.twr)?.lower)}));
  if(indexSeries.some(p=>p.value!=null))card.series.push({name:benchmarkName,points:indexSeries});
  return card;
}

export function hasShareContent(card:ShareCard) {
  return !card.masked&&(card.metric!=null||card.ranks.length>0||card.series.some(s=>s.points.some(p=>p.value!=null)));
}
