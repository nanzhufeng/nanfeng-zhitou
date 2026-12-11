export type ReportingProfit={source:string;conversion:{request:{base:string;quote:string;amount:string;at_ms?:number};native_amount:string;amount:string|null;issue:string|null;observation_ids:string[];context_ids:string[]}};
type ProfitAmount={currency:string;profit:string|null;reporting_profit?:ReportingProfit|null};
export function reportingProfitAmount(row:ProfitAmount,currency:string):string|null{
 const p=row.reporting_profit,c=p?.conversion;
 if(row.profit==null||!p?.source||!c||c.request.base!==row.currency||c.request.quote!==currency||c.native_amount!==row.profit||c.request.amount!==row.profit||c.issue||c.amount==null)return null;
 if(row.currency!==currency&&(!c.observation_ids.length||!c.context_ids.length))return null;
 return c.amount;
}
export function profitComparisonCurrency(rows:ProfitAmount[]):string|null{
 const known=rows.filter(r=>r.profit!=null);const currency=known[0]?.reporting_profit?.conversion.request.quote;
 return currency&&known.every(r=>r.reporting_profit?.source===known[0].reporting_profit?.source&&reportingProfitAmount(r,currency)!=null)?currency:null;
}
import type {IbkrRecord} from './ibkrScreenshot';
export type ProfitRecord={kind:string;source:Record<string,unknown>};
export type SecurityProfit={flex_history?:import("./FlexSecurityHistory").FlexSecurityEvidence;activity_instruments?:import("./brokerActivity").ActivityInstrument[];activity_trade_sources?:import("./brokerActivity").ActivityHistory["trades"];profit_basis?:'reported_holding'|'reported_mtm'|'reported_execution';reported_rate_percent?:string;reporting_profit?:ReportingProfit|null;profit_date?:string|null;conid:string;symbol:string;name:string;currency:string;category:string;closed:boolean;profit:string|null;realized:string|null;unrealized_change:string|null;dividends:string|null;fees:string|null;taxes:string|null;value:string|null;quantity:string|null;capital?:string|null;purchases?:string|null;account?:string;channel?:string;rate:string|null;issues:string[];records:ProfitRecord[]};
export type BrokerAnalysisPeriod={raw_id:string;raw_sha256:string;opening_raw_id:string|null;result:{account:string;period:string;rows:SecurityProfit[]};nav:{base_currency:string;from_date:string;to_date:string;starting:{amount:string};ending:{amount:string};components:Record<string,string>}|null};
export type PrincipalReturn={principal:string|null;net_profit:string|null;rate:{lower:string;upper:string}|null;issue:string|null};
export type ActivityMonth={raw_id:string;raw_sha256:string;report:import("./brokerActivity").ActivityReport};
export type BrokerAnalysis={archive_pending?:boolean;flex_history?:import("./FlexSecurityHistory").FlexAccountEvidence;activity_history?:ActivityMonth[];local_account?:string;risk?:import("./AccountRiskPanel").AccountRisk|null;allocation?:import("./AccountAllocationView").AccountAllocation|null;exposure?:AccountExposure|null;calendar?:AccountCalendar;benchmarks?:BenchmarkComparison[];performance?:AccountPerformance;principal_return?:PrincipalReturn;principal_dates?:string[];version:'broker-account-analysis-v1';account:string;selected_raw_id:string;periods:BrokerAnalysisPeriod[];rows:SecurityProfit[];from_date:string|null;to_date:string|null;issues:string[];snapshot:IbkrRecord|null};
export type ProfitFilter={sign:string;category:string;search:string;sort:'profit_desc'|'profit_asc'|'rate_desc'|'rate_asc'};
/** Exact ordering only; calculations and interval aggregation belong to Rust. */
export function compareAnalysisDecimal(a:string,b:string){
 const parse=(v:string)=>{if(!/^-?\d+(?:\.\d+)?$/.test(v))throw Error('金额格式无效');const [n,f='']=v.replace('-','').split('.');return {n:BigInt(n+f)*(v.startsWith('-')?-1n:1n),s:f.length}};
 const x=parse(a),y=parse(b),s=Math.max(x.s,y.s),v=x.n*10n**BigInt(s-x.s)-y.n*10n**BigInt(s-y.s);return v<0n?-1:v>0n?1:0;
}
export function profitRows(rows:SecurityProfit[],filter:ProfitFilter,shortName?:(row:SecurityProfit)=>string|undefined){
 const search=filter.search.trim().toLocaleLowerCase(),rate=filter.sort.startsWith('rate'),ascending=filter.sort.endsWith('asc');
 const currency=profitComparisonCurrency(rows);
 return rows.filter(r=>(!filter.category||r.category===filter.category)&&(!search||[r.name,r.symbol,r.conid,shortName?.(r)].some(s=>s?.toLocaleLowerCase().includes(search)))&&(filter.sign==='all'||r.profit!=null&&(filter.sign==='gain'?compareAnalysisDecimal(r.profit,'0')>0:filter.sign==='loss'?compareAnalysisDecimal(r.profit,'0')<0:compareAnalysisDecimal(r.profit,'0')===0))).sort((a,b)=>{
  if(!rate&&!currency&&a.currency!==b.currency)return a.currency.localeCompare(b.currency);
  const x=rate?(a.reported_rate_percent??a.rate):currency?reportingProfitAmount(a,currency):a.profit,y=rate?(b.reported_rate_percent??b.rate):currency?reportingProfitAmount(b,currency):b.profit;
  if(x==null||y==null)return x==null?(y==null?a.conid.localeCompare(b.conid):1):-1;
  return compareAnalysisDecimal(x,y)*(ascending?1:-1)||a.conid.localeCompare(b.conid)||a.currency.localeCompare(b.currency);
 });
}
export const profitPeriods=['近1月','近3月','近6月','近1年','今年以来','本月','上月','全部','自定义'] as const;
export const returnPeriods=['当日','本周','本月','今年','近一年','自定义','至今'] as const;
export function analysisPeriodChoices(income:boolean,period:string){
 const aliases:Record<string,string>=income?{'全部':'至今','今年以来':'今年','近1年':'近一年'}:{'至今':'全部','今年':'今年以来','近一年':'近1年'};
 const label=aliases[period]??period;
 const choices:readonly string[]=income?returnPeriods:profitPeriods;
 return {label,items:choices.includes(label)?choices:[label,...choices]};
}
export function analysisDateRange(period:string,end:string):{from_date:string|null;to_date:string|null}{
 if(period==='全部'||period==='至今')return {from_date:null,to_date:null};
 const d=new Date(end+'T00:00:00Z'),y=d.getUTCFullYear(),m=d.getUTCMonth();let from=new Date(d),to=new Date(d);
 if(period==='当日')return {from_date:end,to_date:end};
 if(period==='本周')from.setUTCDate(d.getUTCDate()-(d.getUTCDay()+6)%7);
 else if(period==='今年以来'||period==='今年')from=new Date(Date.UTC(y,0,1));
 else if(period==='本月')from=new Date(Date.UTC(y,m,1));
 else if(period==='上月'){from=new Date(Date.UTC(y,m-1,1));to=new Date(Date.UTC(y,m,0));}
 else {const months=({'近1月':1,'近3月':3,'近6月':6,'近1年':12,'近一年':12} as Record<string,number>)[period]??1;from=new Date(Date.UTC(y,m-months,1));from.setUTCDate(Math.min(d.getUTCDate(),new Date(Date.UTC(y,m-months+1,0)).getUTCDate()));}
 return {from_date:from.toISOString().slice(0,10),to_date:to.toISOString().slice(0,10)};
}

export type FundAnalysis={risk?:import("./AccountRiskPanel").AccountRisk|null;allocation?:import("./AccountAllocationView").AccountAllocation|null;principal_source?:import("./ScopePrincipalForm").PrincipalRecord|null;benchmarks?:BenchmarkComparison[];performance?:AccountPerformance|null;calendar?:AccountCalendar|null;issues?:string[];principal_return?:PrincipalReturn;principal_dates?:string[];version:'fund-account-analysis-v1'|'fund-account-analysis-v2';nav_source?:{owner:string;prefix:number;sha256:string}|null;accounts:string[];rows:SecurityProfit[];from_date:string|null;to_date:string|null};
export function analysisShareText(rows:SecurityProfit[],masked:boolean,accountLabel:string,from:string|null,to:string|null){
 const show=(v:string|null)=>masked?'••••':v??'未知';
 return ['账户分析 · '+accountLabel,(from??'已有来源起点')+' — '+(to??'最新来源'),...rows.map(r=>`${r.name} (${r.symbol}) · ${r.channel??r.currency}\n${r.closed?'已清仓／赎回 · ':''}${r.profit_basis==='reported_execution'?'证券收益待核对':r.profit_basis==='reported_mtm'?'月度MTM期间盈亏':r.profit_basis==='reported_holding'?'来源盈亏':'收益'} ${show(r.profit)} ${r.currency}；分红 ${show(r.dividends)}；费用 ${show(r.fees)}；税款 ${show(r.taxes)}${r.flex_history?`\n原报证券执行 ${r.flex_history.executions.length} 笔；现金 ${r.flex_history.cash.length} 笔；来源FIFO不作为认证累计收益。`:""}`)].join('\n\n');
}

export type RateBounds={lower:string;upper:string};
export type PerformancePoint={source_profit_display?:string|null;principal_return?:PrincipalReturn;at_ms:number;source:string;net_assets:string|null;profit:string|null;twr:{status:string;interval?:RateBounds;reason?:string};mwr_period:RateBounds|null;mwr_period_issue:string|null;mwr_annualized:{status:{status:string;root?:RateBounds;reason?:string}};external_flows:{id:string;at_ms:number;amount:string|null}[];issues:string[]};
export type ObservedDrawdown={rate:RateBounds;peak_ms:number;trough_ms:number;recovery_ms:number|null;coverage:'source_endpoints_only'};
export type ReportedDailyPoint={at_ms:number;twr:RateBounds|null;mwr:RateBounds|null;daily_twr:RateBounds|null;daily_mwr:RateBounds|null;original_mwr_cumulative?:RateBounds|null;twr_original:import("./brokerDaily").DailyPoint;mwr_original:import("./brokerDaily").DailyPoint|null};
export type ReportedDaily={flex_amounts?:import('./FlexDailyAmounts').FlexAmounts;recent_flex_amounts?:import('./FlexDailyAmounts').FlexAmounts[];origin_date:string;twr_sha256:string;mwr_sha256:string|null;basis:string;points:ReportedDailyPoint[]};
export type AccountPerformance={reported_daily?:ReportedDaily;observed_drawdown?:ObservedDrawdown|null;drawdown_issue?:string|null;account:string;currency:string;from_ms:number|null;points:PerformancePoint[]};

export type BenchmarkRaw={id:string;body:string;fetched_ms:number};
export type BenchmarkPoint={from_ms?:number;period_twr?:RateBounds|null;period_mwr?:RateBounds|null;period_issue?:string|null;at_ms:number;quote_ms:number;fx_quote_ms?:number|null;twr:RateBounds;mwr_period:RateBounds|null;mwr_issue:string|null;twr_lead_pp:RateBounds|null;mwr_lead_pp:RateBounds|null};
export type PrincipalBenchmarkPoint={at_ms:number;origin_ms:number;principal:string|null;rate:RateBounds|null;lead_pp:RateBounds|null;quote_ms:number|null;issue:string|null};
export type ReportedBenchmarkPoint={at_ms:number;quote_ms:number|null;origin_quote_ms:number|null;fx_quote_ms:number|null;origin_fx_quote_ms:number|null;rate:RateBounds|null;price_reference_rate?:RateBounds|null;lead_pp:RateBounds|null;period_from_ms:number|null;period_rate:RateBounds|null;period_issue:string|null;issue:string|null};
export type ReportedBenchmark={price_reference?:{from_ms:number;to_ms:number;rate:RateBounds;lead_pp?:RateBounds};source_sha256:string;source_origin_date:string;origin_ms:number|null;software_certified:false;basis:string;points:ReportedBenchmarkPoint[]};
export type BenchmarkComparison={reported_daily?:ReportedBenchmark;principal_points?:PrincipalBenchmarkPoint[];id:string;currency:string;timezone:string;source:string;price_return:boolean;points:BenchmarkPoint[];daily_points?:{at_ms:number;from_ms?:number|null;period_rate?:RateBounds|null;period_issue?:string|null;rate:RateBounds|null;issue:string|null}[];issue:string|null};
/** Read only the explicitly selected method; source rates never fill MWR or principal. */
export function benchmarkReading(b:BenchmarkComparison,at:number|undefined,method:string){
 const p=b.points.find(p=>p.at_ms===at),daily=b.daily_points?.find(p=>p.at_ms===at),capital=b.principal_points?.find(p=>p.at_ms===at),reported=b.reported_daily?.points.find(p=>p.at_ms===at);
 if(method==='本金收益率'&&capital)return {p,reported,value:capital.rate,lead:capital.lead_pp,issue:capital.issue};
 if(b.reported_daily)return {p,reported,value:method==='时间加权'?reported?.rate:null,lead:method==='时间加权'?reported?.lead_pp:null,issue:method==='时间加权'?reported?.issue??b.issue:'原报价格比较不提供资金加权或本金收益'};
 return {p,reported:undefined,value:method==='本金收益率'?capital?.rate:method==='资金加权'?p?.mwr_period:daily?.rate??p?.twr,lead:method==='本金收益率'?capital?.lead_pp:method==='资金加权'?p?.mwr_lead_pp:p?.twr_lead_pp,issue:method==='本金收益率'?capital?.issue:method==='资金加权'?p?.mwr_issue:daily?.issue??p?.period_issue};
}
export type AccountExposure={account:string;currency:string;source:string;source_date:string;securities_value:string|null;net_assets:string|null;cash:string|null;financing:string|null;rate:RateBounds|null;issue:string|null};
export type ChartReading={expanded?:boolean;position?:boolean;cursor_ms?:number|null;extremes?:boolean;drawdown?:boolean};
export const accountBenchmarks=[{id:'csi300',name:'沪深300',color:'#6c8f73'},{id:'sp500',name:'标普500',color:'#d69250'},{id:'ndx',name:'纳斯达克100',color:'#8b80b5'},{id:'sse',name:'上证指数',color:'#6f9caa'}];

export type CalendarContribution={reporting_profit?:ReportingProfit|null;id:string;symbol:string;name:string;currency:string;profit:string|null;rate:string|null;closed:boolean};
export type CalendarCell={source_profit_display?:string|null;fx_split?:{from_ms?:number;to_ms?:number;native_change_at_closing_rate:string|null;fx_change:string|null;issue:string|null}|null;key:string;bucket_from_ms:number;bucket_to_ms:number;from_ms:number;to_ms:number;profit:string|null;twr:RateBounds|null;mwr:RateBounds|null;principal:RateBounds|null;source_dates:number[];partial:boolean;issues:string[];contributions:CalendarContribution[]};
export type CalendarOrderEvent={id:string;order_id:string;group_id:string;account:string;channel:string;symbol:string;currency:string;kind:string;lifecycle:string;date_role:string;at_ms:number;order_date_ms:number;confirmation_date_ms:number|null;nav_date_ms:number|null;disclosure_date_ms:number|null;collected_ms:number|null;evidence_fingerprint:string};
export type CalendarDayEvidence={id:string;account:string;group_id:string;date_ms:number;status:"closed"|"not_disclosed"|"missing";source:string;evidence_fingerprint:string;published_ms:number;collected_ms:number};
export type AccountCalendar={day_evidence?:CalendarDayEvidence[];events?:CalendarOrderEvent[];account:string;currency:string;days:CalendarCell[];weeks:CalendarCell[];months:CalendarCell[];years:CalendarCell[];stage:CalendarCell[]};
