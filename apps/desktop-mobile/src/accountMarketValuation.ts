import {assetUpdateLabel} from './assetUpdateLabel';
import type {IbkrScreenshot} from './ibkrScreenshot';
import type {EastmoneySnapshot} from './eastmoneySnapshot';
import type {snapshotQuoteValuation} from './snapshotQuoteValuation';
import {sumStatementAmounts} from './brokerStatement';
import {convertAmountExact,quotient} from './brokerDisplayNumbers';
import {valuationMoney} from './brokerQuoteValuation';
import type {ValuationFx} from './assetHistoricalFx';
type Market=ReturnType<typeof snapshotQuoteValuation>;
const add=(base:string,delta:string)=>sumStatementAmounts([base,delta]);
const minus=(v:string)=>v.startsWith('-')?v.slice(1):'-'+v;
function movement(market:Market|undefined,currency:string,notBefore=0){
 const rows=market?.rows.filter((r):r is Extract<Market['rows'][number],{state:'priced'}>=>r.state==='priced').filter(r=>r.currency===currency&&r.quoteMs>=notBefore)??[];
 const delta=sumStatementAmounts(rows.map(r=>r.delta!));
 const complete=!!market?.complete&&rows.length===market.rows.length;
 const sameDay=new Set(rows.map(r=>r.quote!.time.replace(/\D/g,'').slice(0,8))).size===1;
 const today=complete&&sameDay&&rows.every(r=>r.priceMovement!==undefined)?sumStatementAmounts(rows.map(r=>r.priceMovement!)):undefined;
 return {delta,today,complete,priced:rows.length,stale:!!market?.stale,time:rows.length?Math.min(...rows.map(r=>r.quoteMs!)):undefined};
}
/** Anchor on confirmed NAV. Its non-position component stays fixed: never add
 * cash/principal again, or turn a NAV-minus-securities residual into financing. */
export function ibkrMarketAccount(s:IbkrScreenshot,market?:Market){
 const a=s.account_summary,accountMs=a?.source_date?Date.parse(`${a.source_date}T${a.source_time}:00+08:00`):0;
 const m=movement(market,s.currency,accountMs);
 const beforeAccount=market?.rows.some(r=>r.state==='priced'&&r.quoteMs<accountMs);
 // This is a signed net non-security balance, not gross cash or a loan estimate.
 const netCashDerived=a?.cash_balance===undefined&&a?.securities_value!==undefined;
 const cash=a?.cash_balance??(a?.securities_value!==undefined?add(a.net_asset,minus(a.securities_value)):undefined);
 const aligned=!!a&&!!s.source_date&&a.source_date===s.source_date&&a.source_time===s.source_time;
 const sourceCovered=valuationMoney(sumStatementAmounts(s.positions.map(p=>p.market_value)))===valuationMoney(s.securities_value);
 const positionMs=s.source_date?Date.parse(`${s.source_date}T${s.source_time}:00+08:00`):NaN;
 // A newer NAV can have a different securities subtotal because prices moved.
 // Preserve its confirmed non-security residual and replace only the fully
 // covered securities component. Never add the old snapshot delta to new NAV.
 const reconciled=!!a&&a.securities_value!==undefined&&sourceCovered&&Number.isFinite(positionMs)&&accountMs>=positionMs;
 const estimated=(aligned&&m.priced>0)||(reconciled&&m.complete);
 const currentSecurities=m.complete?valuationMoney(sumStatementAmounts(market!.rows.map(r=>r.state==='priced'?r.marketValue:'0'))):undefined;
 const delta=estimated?(reconciled&&currentSecurities!==undefined?add(currentSecurities,minus(a!.securities_value!)):m.delta):'0';
 const total=a?add(a.net_asset,delta):add(s.securities_value,m.delta);
 const floating=a?.floating_profit===undefined?undefined:add(a.floating_profit,delta);
 const covered=(aligned||reconciled)&&sourceCovered;
 // A rounded source subtotal must not introduce a second rounding path for
 // fully covered positions. NAV still retains its confirmed residual.
 const securities=estimated&&covered?(currentSecurities??add(sumStatementAmounts(s.positions.map(p=>p.market_value)),delta)):add(a?.securities_value??s.securities_value,delta);
 const leverage=estimated&&covered&&m.complete&&Number(total)>0?quotient(securities,total):estimated?undefined:a?.leverage;
 const today=m.today;
 const todayRate=estimated&&today!==undefined&&Number(add(total,minus(today)))>0?quotient(today,add(total,minus(today)),true):undefined;
 return {...m,complete:m.complete&&covered&&aligned,total,securities,floating,estimated,leverage,today,todayRate,netCashDerived,
  summary:a?{...a,cash_balance:cash,net_asset:total,securities_value:securities,floating_profit:floating,leverage}:undefined,
  reason:beforeAccount?'部分报价早于账户基准，账户金额保留原资料':!aligned&&m.priced?(reconciled?(m.complete?'部分估值：账户与持仓时间不同，现金与融资沿用原资料':'账户与持仓时间不同，等待完整且更新的持仓报价'):'账户与持仓基准未对齐，账户总值保留原资料'):undefined};
}
export function eastmoneyMarketAccount(s:EastmoneySnapshot,market?:Market,fx?:ValuationFx){
 const values=(market?.rows??[]).flatMap(row=>{
  if(row.state!=='priced')return [];
  const base=s.positions.find(p=>p.symbol===row.symbol&&p.currency===row.currency);if(!base)return [];
  const currentRate=row.currency==='CNY'?'1':fx?.rate(row.currency,'CNY'),baseRate=row.currency==='CNY'?'1':fx?.historicalRate(row.currency,'CNY',s.captured_ms);
  if(!currentRate)return [];
  const current=convertAmountExact(row.marketValue,currentRate)!,previous=convertAmountExact(base.market_value,baseRate??currentRate)!;
  return [{priceOnly:!baseRate,delta:add(current,minus(previous)),today:row.priceMovement===undefined?undefined:convertAmountExact(row.priceMovement,currentRate),time:row.quoteMs,day:row.quote.time.replace(/\D/g,'').slice(0,8)}];
 });
 const delta=sumStatementAmounts(values.map(v=>v.delta)),pricesComplete=!!market?.complete&&values.length===market.rows.length,priceOnly=values.some(v=>v.priceOnly),complete=pricesComplete&&!priceOnly;
 const sameDay=new Set(values.map(v=>v.day)).size===1;
 const today=pricesComplete&&sameDay&&values.every(v=>v.today!==undefined)?sumStatementAmounts(values.map(v=>v.today!)):undefined;
 const missingFx=market?.rows.some(r=>r.currency!=='CNY'&&(!fx?.rate(r.currency,'CNY')||!fx?.historicalRate(r.currency,'CNY',s.captured_ms)));
 return {delta,today,complete,priced:values.length,stale:!!market?.stale,time:values.length?Math.min(...values.map(v=>v.time)):undefined,
  estimated:values.length>0,total:add(convertAmountExact(s.total_wan,'10000')!,delta),
  securities:add(convertAmountExact(s.securities_wan,'10000')!,delta),floating:add(s.profit_cny,delta),
  reason:priceOnly?'部分估值：按当前汇率计算持仓价格变动，未计入汇率变动':missingFx?'港币汇率尚未齐备，人民币估值暂保留该部分原值':undefined};
}
export function marketUpdateLabel(value:{estimated:boolean;complete:boolean;stale:boolean;time?:number},fallback:string){
 if(!value.estimated||value.time===undefined)return assetUpdateLabel(fallback);
 const stamp=new Intl.DateTimeFormat('zh-CN',{timeZone:'Asia/Shanghai',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hour12:false}).format(value.time);
 return assetUpdateLabel(stamp);
}
