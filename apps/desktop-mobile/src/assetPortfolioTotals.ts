import {assetPlatforms,type AssetPlatform} from './assetPlatformRange';
import type {ValuationFx} from './assetHistoricalFx';
import type {MonthRaw} from './BrokerMonthSettings';
import {validateStatement,sumStatementAmounts,type StatementDisplay} from './brokerStatement';
import {convertAmount,convertAmountExact} from './brokerDisplayNumbers';
import {currentFundSnapshots,type SavedFundSnapshot} from './fundSnapshotStore';
import {snapshotMetrics} from './fundSnapshotMetrics';
import type {FundNavHistory} from './fundSnapshot';
import type {EastmoneyRecord} from './eastmoneySnapshot';
import type {IbkrRecord} from './ibkrScreenshot';
import {valuationMoney} from './brokerQuoteValuation';
import {snapshotQuoteValuation,ibkrQuotePositions,eastmoneyQuotePositions} from './snapshotQuoteValuation';
import {ibkrMarketAccount,eastmoneyMarketAccount} from './accountMarketValuation';
import type {PublicQuote} from './publicMarket';
export type PortfolioSource={id:'ibkr'|'funds'|'eastmoney';name:string;currency:string;amount?:string;approximate?:boolean;partial?:boolean;date?:string;reason?:string;basis?:'reported'|'valuation'};
export function portfolioSources(cache:Map<string,unknown>|null,scope:string,brokerScope?:string,market?:{quotes:Record<string,PublicQuote>;now:number;fx?:ValuationFx},visible:readonly AssetPlatform[]=assetPlatforms):PortfolioSource[]{
 const ibkr:PortfolioSource={id:'ibkr',name:'盈透',currency:'USD',reason:'账户总值未提供，请导入账户摘要'};
 const funds:PortfolioSource={id:'funds',name:'基金',currency:'CNY',reason:'基金资料未提供'};
 const east:PortfolioSource={id:'eastmoney',name:'东方财富',currency:'CNY',reason:'账户资料未提供'};
 if(!cache)return [ibkr,funds,east].filter(s=>visible.includes(s.id));
 const selected=brokerScope?cache.get('ibkr:'+brokerScope) as {scope:string;raw:MonthRaw;data:StatementDisplay}|undefined:undefined;
 const stored=cache.get('ibkr-totals:'+brokerScope) as Record<string,{scope:string;raw:MonthRaw;data:StatementDisplay}>|undefined;
 const accounts=cache.get('ibkr-accounts:'+brokerScope) as string[]|undefined;
 const records=stored?Object.values(stored):selected?[selected]:[];
 const observations=new Map<string,IbkrRecord>();
 if(brokerScope)for(const [key,value] of cache){const entry=value as {value?:IbkrRecord};if(key.startsWith(`ibkr-screenshot:${brokerScope}:`)&&entry?.value&&key===`ibkr-screenshot:${brokerScope}:${entry.value.snapshot.account}`)observations.set(entry.value.snapshot.account,entry.value);}
 const accountIds=accounts??[...new Set([...records.map(r=>r.raw.account),...observations.keys()])];
 if(visible.includes('ibkr')&&accountIds.length){
  try{
   const values:string[]=[],currencies=new Set<string>(),dates:string[]=[];
   for(const account of accountIds){
    const broker=records.find(r=>r.raw.account===account&&r.scope===brokerScope);
    const observation=observations.get(account)?.snapshot,a=observation?.account_summary;
    const nav=broker?validateStatement(broker.data,broker.raw).nav:undefined;
    const navDate=nav?.to_date.replace(/^(\d{4})(\d{2})(\d{2})$/,'$1-$2-$3');
    // Account NAV is a separately sourced observation, never positions plus inferred cash.
    if(a&&(!navDate||!a.source_date||a.source_date>=navDate)){
     if(!a.source_date||!observation?.source_date||a.source_date<observation.source_date)throw Error('当前持仓缺少同日账户总值');
     const projected=market?ibkrMarketAccount(observation,snapshotQuoteValuation(ibkrQuotePositions(observation),market.quotes,market.now)):undefined;
     values.push(projected?.total??a.net_asset);currencies.add(observation.currency);dates.push(`${a.source_date} ${a.source_time}`);
     if(projected?.estimated){ibkr.basis='valuation';ibkr.approximate=true;ibkr.partial=ibkr.partial||!projected.complete}else ibkr.basis??='reported';continue;
    }
    if(!broker||!nav||!navDate)throw Error('部分盈透账户资料尚未提供');
    // Historical NAV cannot replace the current account balance after positions change.
    const newerHoldings=!!observation&&(!observation.source_date||observation.source_date>navDate);
    if(newerHoldings)throw Error('当前持仓缺少同日账户总值');
    const today=new Intl.DateTimeFormat('en-CA',{timeZone:'Asia/Shanghai',year:'numeric',month:'2-digit',day:'2-digit'}).format(new Date());
    if(navDate!==today)throw Error('月末报表不能代替当前账户总值');
    values.push(nav.ending.amount);currencies.add(nav.base_currency);dates.push(navDate);ibkr.basis??='reported';
   }
   if(currencies.size>1)throw Error('多个盈透账户的基准币不同，需分别核对');
   if(values.length){ibkr.amount=sumStatementAmounts(values);ibkr.currency=[...currencies][0];ibkr.date=[...new Set(dates)].sort().join(' / ');ibkr.reason=undefined;}
  }catch(error){ibkr.reason=error instanceof Error&&error.message.startsWith('BROKER_')?'账户资料待核对':error instanceof Error?error.message:'账户资料待核对';}
 }
 const fund=cache.get('funds:'+scope) as {scope:string;all:SavedFundSnapshot[];histories:Record<string,FundNavHistory>;loaded:boolean}|undefined;
 if(visible.includes('funds')&&fund?.scope===scope&&fund.loaded&&fund.all.length){
  const current=currentFundSnapshots(fund.all),m=snapshotMetrics(current,fund.histories);
  funds.amount=m.total;funds.approximate=true;funds.date=m.dates.join(' / ');funds.reason=m.total===undefined?'基金估值不完整':undefined;
 }
 const em=cache.get('eastmoney:'+scope) as {scope:string;record:EastmoneyRecord}|undefined;
 if(visible.includes('eastmoney')&&em?.scope===scope){const s=em.record.snapshot,projected=market?eastmoneyMarketAccount(s,snapshotQuoteValuation(eastmoneyQuotePositions(s),market.quotes,market.now),market.fx):undefined;east.amount=projected?.total??convertAmount(s.total_wan,'10000')??undefined;east.approximate=true;east.partial=projected?.estimated===true&&!projected.complete;east.basis=projected?.estimated?'valuation':'reported';east.date=new Date(s.captured_ms).toLocaleString('zh-CN');east.reason=undefined;}
 return [ibkr,funds,east].filter(s=>visible.includes(s.id));
}
export function portfolioTotal(sources:PortfolioSource[],target:string,rate:(base:string,target:string)=>string|undefined,visible:readonly AssetPlatform[]=assetPlatforms){
 sources=sources.filter(source=>visible.includes(source.id));
 if(!sources.length)return {amount:undefined,missing:[],approximate:false,partial:false};
 const missing:string[]=[],amounts:string[]=[];
 for(const s of sources){
  if(s.amount===undefined){missing.push(s.name+'：'+(s.reason??'金额未提供'));continue;}
  const r=s.currency===target?'1':rate(s.currency,target),converted=r?convertAmountExact(s.amount,r):undefined;
  if(converted==null){missing.push(s.name+'：缺少'+s.currency+'/'+target+'汇率');continue;}
  amounts.push(converted);
 }
 return {amount:missing.length?undefined:valuationMoney(sumStatementAmounts(amounts)),missing,partial:sources.some(s=>s.partial),approximate:sources.some(s=>s.approximate||s.currency!==target)};
}
