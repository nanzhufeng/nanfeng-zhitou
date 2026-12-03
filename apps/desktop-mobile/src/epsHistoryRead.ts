import {cashCanonical,cashDecimal,cashQueryKey,type CashQuery,type CashHistory} from './cashQualityRead';
import {checkedReportedFinancials,type FinancialRead} from './reportedFinancialsRead';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import type {EpsBasis} from './companyFinancialSupplement';
export type EpsHistoryPoint={period_end:string;result:FinancialRead|null;value:string|null};
export type EpsComparison={years:3|5;from:string;accounting:EpsBasis['accounting']|null;mode:'indexed'|'separate'|'unavailable';base_end:string|null;points:{period_end:string;gap_before:boolean;eps_index:string|null;cash_index:string|null}[]};
export type EpsHistory={algorithm:'disclosed-eps-history-v1';points:EpsHistoryPoint[];ranges:EpsComparison[]};
const obj=(v:unknown):v is Record<string,any>=>!!v&&typeof v==='object'&&!Array.isArray(v);
const nullable=(v:unknown)=>v===null||cashDecimal(v);
const normalized=(s:string,cents:boolean)=>{let [whole,fraction='']=s.split('.');let negative=whole.startsWith('-');whole=whole.replace('-','');let coefficient=BigInt(whole+fraction),scale=fraction.length+(cents?2:0);while(scale&&coefficient%10n===0n){coefficient/=10n;scale--}const digits=coefficient.toString().padStart(scale+1,'0');return (negative&&coefficient!==0n?'-':'')+(scale?digits.slice(0,-scale)+'.'+digits.slice(-scale):digits)};
export function checkedEpsHistory(reply:unknown,q:CashQuery,cash:CashHistory,data:OrdinaryOverviewData):EpsHistory{
 const fail=()=>{throw Error('披露每股盈利历史与期间、来源或知识时点不一致。')};
 if(!obj(reply)||!obj(reply.eps_history)||cashQueryKey(reply.eps_history.query)!==cashQueryKey(q))return fail();
 const h=reply.eps_history.history;
 if(!obj(h)||h.algorithm!=='disclosed-eps-history-v1'||!Array.isArray(h.points)||h.points.length!==cash.points.length||!Array.isArray(h.ranges)||h.ranges.length!==2)return fail();
 for(let i=0;i<h.points.length;i++){
  const p=h.points[i];if(!obj(p)||p.period_end!==cash.points[i].outcome.period_end||!nullable(p.value))return fail();
  if(q.window==='ttm'){if(p.result!==null||p.value!==null)return fail();continue;}
  const query={series:q.series,kind:q.window==='annual'?'annual':'independent_quarter',period_end:p.period_end,as_of_ms:q.as_of_ms,known_ms:q.known_ms} as const;
  const r=checkedReportedFinancials({reported_financials:{query,result:p.result}},query,data),s=r.supplement;
  const original=s?.draft.values.diluted_eps,expected=r.status==='available'&&original!==undefined&&s?.draft.eps?normalized(original,s.draft.eps.unit==='hundredths_currency_per_share'):null;
  if(p.value!==expected)return fail();
 }
 for(let i=0;i<2;i++){
  const r=h.ranges[i],from=i===0?cash.three_year_from:cash.from,points=h.points.filter((p:EpsHistoryPoint)=>p.period_end>from);
  if(!obj(r)||r.years!==(i===0?3:5)||r.from!==from||!['reported','adjusted',null].includes(r.accounting)||!['indexed','separate','unavailable'].includes(r.mode)||!Array.isArray(r.points)||r.points.length!==points.length)return fail();
  const pairs=points.filter((p:EpsHistoryPoint)=>p.value!==null&&p.result?.supplement?.draft.eps?.accounting===r.accounting&&q.series.income_comparable&&cash.points.find(c=>c.outcome.period_end===p.period_end)?.outcome.values?.per_share.value!=null);
  if(r.base_end!==(pairs[0]?.period_end??null)||r.mode==='unavailable'&&pairs.length||r.mode!=='unavailable'&&!pairs.length)return fail();
  for(let j=0;j<r.points.length;j++){const p=r.points[j];if(!obj(p)||p.period_end!==points[j].period_end||typeof p.gap_before!=='boolean'||!nullable(p.eps_index)||!nullable(p.cash_index))return fail();const pair=pairs.some((v:EpsHistoryPoint)=>v.period_end===p.period_end);if(r.mode==='indexed'&&pair?(p.eps_index===null||p.cash_index===null):(p.eps_index!==null||p.cash_index!==null))return fail();if(r.mode==='indexed'&&p.period_end===r.base_end&&(p.eps_index!=='100'||p.cash_index!=='100'))return fail();}
 }
 return h as EpsHistory;
}
