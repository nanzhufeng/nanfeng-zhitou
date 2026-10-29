import type {MonthRaw} from './BrokerMonthSettings';
import {validateStatement,sumStatementAmounts,type StatementDisplay} from './brokerStatement';
import {convertAmount,convertAmountExact} from './brokerDisplayNumbers';
import {currentFundSnapshots,type SavedFundSnapshot} from './fundSnapshotStore';
import {snapshotMetrics} from './fundSnapshotMetrics';
import type {FundNavHistory} from './fundSnapshot';
import type {EastmoneyRecord} from './eastmoneySnapshot';
import type {IbkrRecord} from './ibkrScreenshot';
import {valuationMoney} from './brokerQuoteValuation';
export type PortfolioSource={id:'ibkr'|'funds'|'eastmoney';name:string;currency:string;amount?:string;approximate?:boolean;date?:string;reason?:string};
export function portfolioSources(cache:Map<string,unknown>|null,scope:string,brokerScope?:string):PortfolioSource[]{
 const ibkr:PortfolioSource={id:'ibkr',name:'盈透',currency:'USD',reason:'账户净资产未提供'};
 const funds:PortfolioSource={id:'funds',name:'基金',currency:'CNY',reason:'基金资料未提供'};
 const east:PortfolioSource={id:'eastmoney',name:'东方财富',currency:'CNY',reason:'账户资料未提供'};
 if(!cache)return [ibkr,funds,east];
 const selected=brokerScope?cache.get('ibkr:'+brokerScope) as {scope:string;raw:MonthRaw;data:StatementDisplay}|undefined:undefined;
 const stored=cache.get('ibkr-totals:'+brokerScope) as Record<string,{scope:string;raw:MonthRaw;data:StatementDisplay}>|undefined;
 const accounts=cache.get('ibkr-accounts:'+brokerScope) as string[]|undefined;
 const records=stored?Object.values(stored):selected?[selected]:[];
 const observations=new Map<string,IbkrRecord>();
 if(brokerScope)for(const [key,value] of cache){const entry=value as {value?:IbkrRecord};if(key.startsWith(`ibkr-screenshot:${brokerScope}:`)&&entry?.value&&key===`ibkr-screenshot:${brokerScope}:${entry.value.snapshot.account}`)observations.set(entry.value.snapshot.account,entry.value);}
 const accountIds=accounts??[...new Set([...records.map(r=>r.raw.account),...observations.keys()])];
 if(accountIds.length){
  try{
   const values:string[]=[],currencies=new Set<string>(),dates:string[]=[];
   for(const account of accountIds){
    const broker=records.find(r=>r.raw.account===account&&r.scope===brokerScope);
    const observation=observations.get(account)?.snapshot,a=observation?.account_summary;
    const nav=broker?validateStatement(broker.data,broker.raw).nav:undefined;
    const navDate=nav?.to_date.replace(/^(\d{4})(\d{2})(\d{2})$/,'$1-$2-$3');
    // Account NAV is a separately sourced observation, never positions plus inferred cash.
    if(a&&(!navDate||!a.source_date||a.source_date>=navDate)){
     if(observation?.source_date&&a.source_date&&observation.source_date>a.source_date)throw Error('最新持仓晚于账户总值，请更新账户总值');
     values.push(a.net_asset);currencies.add(observation!.currency);dates.push(`${a.source_date??'截图日期未提供'} ${a.source_time}`);continue;
    }
    if(!broker||!nav||!navDate)throw Error('部分盈透账户资料尚未提供');
    if(observation&&(!observation.source_date||observation.source_date>navDate))throw Error('最新持仓资料未提供现金及账户净资产');
    const prices=cache.get(`ibkr:${brokerScope}:prices:${broker.raw.id}`) as {estimate:{complete:boolean;netAsset:string|null}}|undefined;
    const estimate=prices?.estimate.complete&&prices.estimate.netAsset!=null?prices.estimate.netAsset:undefined;
    values.push(estimate===undefined?nav.ending.amount:valuationMoney(estimate));currencies.add(nav.base_currency);dates.push(navDate+(estimate===undefined?'':'报表持仓估值'));ibkr.approximate=ibkr.approximate||estimate!==undefined;
   }
   if(currencies.size>1)throw Error('多个盈透账户的基准币不同，需分别核对');
   if(values.length){ibkr.amount=sumStatementAmounts(values);ibkr.currency=[...currencies][0];ibkr.date=[...new Set(dates)].sort().join(' / ');ibkr.reason=undefined;}
  }catch(error){ibkr.reason=error instanceof Error&&error.message.startsWith('BROKER_')?'账户资料待核对':error instanceof Error?error.message:'账户资料待核对';}
 }
 const fund=cache.get('funds:'+scope) as {scope:string;all:SavedFundSnapshot[];histories:Record<string,FundNavHistory>;loaded:boolean}|undefined;
 if(fund?.scope===scope&&fund.loaded&&fund.all.length){
  const current=currentFundSnapshots(fund.all),m=snapshotMetrics(current,fund.histories);
  funds.amount=m.total;funds.approximate=true;funds.date=m.dates.join(' / ');funds.reason=m.total===undefined?'基金估值不完整':undefined;
 }
 const em=cache.get('eastmoney:'+scope) as {scope:string;record:EastmoneyRecord}|undefined;
 if(em?.scope===scope){const s=em.record.snapshot;east.amount=convertAmount(s.total_wan,'10000')??undefined;east.approximate=true;east.date=new Date(s.captured_ms).toLocaleString('zh-CN');east.reason=undefined;}
 return [ibkr,funds,east];
}
export function portfolioTotal(sources:PortfolioSource[],target:string,rate:(base:string,target:string)=>string|undefined){
 const missing:string[]=[],amounts:string[]=[];
 for(const s of sources){
  if(s.amount===undefined){missing.push(s.name+'：'+(s.reason??'金额未提供'));continue;}
  const r=s.currency===target?'1':rate(s.currency,target),converted=r?convertAmountExact(s.amount,r):undefined;
  if(converted==null){missing.push(s.name+'：缺少'+s.currency+'/'+target+'汇率');continue;}
  amounts.push(converted);
 }
 return {amount:missing.length?undefined:valuationMoney(sumStatementAmounts(amounts)),missing,approximate:sources.some(s=>s.approximate||s.currency!==target)};
}
