import {quoteOnCurrentMarketDate} from './publicQuoteSelection';
import type {IbkrScreenshot} from './ibkrScreenshot';
import type {EastmoneySnapshot} from './eastmoneySnapshot';
import {sumStatementAmounts} from './brokerStatement';
import {valuationMoney} from './brokerQuoteValuation';
import {quoteKey,marketEpoch,type PublicQuote} from './publicMarket';
import {quotient,convertAmountExact} from './brokerDisplayNumbers';
export type SnapshotQuotePosition={symbol:string;venue:'US'|'CN'|'HK';currency:string;quantity:string;marketValue:string;profit:string;sourceMs:number};
const minus=(v:string)=>v.startsWith('-')?v.slice(1):'-'+v;
export function ibkrQuotePositions(s?:IbkrScreenshot|null):SnapshotQuotePosition[]{
 if(!s)return [];
 const sourceMs=s.source_date?Date.parse(`${s.source_date}T${s.source_time}:00+08:00`):NaN;
 return s.positions?.map(p=>({symbol:p.symbol,venue:'US',currency:s.currency,quantity:p.quantity,marketValue:p.market_value,profit:p.profit,sourceMs}))??[];
}
export function eastmoneyQuotePositions(s?:EastmoneySnapshot|null):SnapshotQuotePosition[]{
 return s?.positions.filter(p=>Number(p.quantity)>0).map(p=>({symbol:p.symbol,venue:p.currency==='HKD'?'HK':'CN',currency:p.currency,quantity:p.quantity,marketValue:p.market_value,profit:p.profit,sourceMs:s.captured_ms}))??[];
}
/** Revalue confirmed quantities; retain the latest observation through outages. */
export function snapshotQuoteValuation(positions:SnapshotQuotePosition[],quotes:Record<string,PublicQuote>,now:number){
 const rows=positions.map(p=>{
  const key=quoteKey(p),quote=quotes[key],stamp=quote?.time.replace(/\D/g,''),quoteMs=stamp?.length===14?marketEpoch(stamp.slice(0,8),stamp.slice(8),p.venue==='US')*1000:NaN;
  const base={symbol:p.symbol,currency:p.currency};
  if(!Number.isFinite(p.sourceMs)||!Number.isFinite(quoteMs)||quoteMs<p.sourceMs)return {...base,state:'unavailable' as const};
  if(!quote||!Number.isFinite(quote.fetchedMs)||quote.fetchedMs!>now+300_000||quoteMs>now+300_000)return {...base,state:'unavailable' as const};
  const marketValue=convertAmountExact(p.quantity,quote.price);
  if(marketValue===undefined||Number(p.quantity)<=0||Number(quote.price)<=0)return {...base,state:'unavailable' as const};
  const cost=sumStatementAmounts([p.marketValue,minus(p.profit)]),delta=sumStatementAmounts([marketValue,minus(p.marketValue)]);
  const unrealized=sumStatementAmounts([p.profit,delta]);
  const previousValue=quote.previousClose?convertAmountExact(p.quantity,quote.previousClose):undefined;
  const priceMovement=previousValue===undefined||!quoteOnCurrentMarketDate(quote,p.venue==='US',now)?undefined:sumStatementAmounts([marketValue,minus(previousValue)]);
  return {...base,state:'priced' as const,quote,quoteMs,stale:now-quote.fetchedMs!>90_000,delta,marketValue,unrealized,priceMovement,profitPercent:quotient(unrealized,cost,true),todayPercent:priceMovement===undefined?undefined:quotient(priceMovement,previousValue,true)};
 });
 const currencies=[...new Set(positions.map(p=>p.currency))];
 const totals=Object.fromEntries(currencies.map(currency=>{const group=rows.filter(r=>r.currency===currency),complete=group.length>0&&group.every(r=>r.state==='priced');return [currency,complete?valuationMoney(sumStatementAmounts(group.map(r=>'marketValue' in r?r.marketValue!:'0'))):undefined]}));
 return {rows,totals,complete:positions.length>0&&rows.every(r=>r.state==='priced'),priced:rows.filter(r=>r.state==='priced').length,stale:rows.some(r=>r.state==='priced'&&r.stale)};
}
