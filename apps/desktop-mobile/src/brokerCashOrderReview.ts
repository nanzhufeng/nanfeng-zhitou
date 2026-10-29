import type {EconomicProvenance} from './BrokerMonthEconomicSource';
import {same} from './BrokerMonthEconomicSource';
export type CashFact={amount:string;currency:string;effective_ms:string;order:number;order_domain:string};
export type CashAction={kind:'Record';fact:CashFact}|{kind:'Revise';target:string;fact:CashFact;reason:string}|{kind:'Reverse';target:string;reason:string};
export type RecordedCash={data_version:number;event:{id:string;evidence:{source:string;natural_key:string;version:string;raw:number[]};action:CashAction};root:string;root_source:string;root_key:string;revision:number;seq:string;recorded_ms:string};
export type CashReviewPreview={token:string;provenance:EconomicProvenance;same_clock_events:RecordedCash[];cash_prefix:string;order_domain:string;reason:string;prepared_ms:number;expires_ms:number};
export type CashReviewProof={review_token:string;owner:string;provenance:EconomicProvenance;same_clock_bindings:{event_id:string;seq:number;payload_sha256:string}[];cash_prefix:string;financial_prefix:string;source_bindings_prefix:string;order_domain:string;reason:string;prepared_ms:number;confirmed_ms:number;expires_ms:number};
export const exactKeys=(value:unknown,keys:string[])=>Boolean(value&&typeof value==='object'&&!Array.isArray(value)&&Object.keys(value).length===keys.length&&keys.every(k=>Object.hasOwn(value,k)));
const sha=(v:unknown):v is string=>typeof v==='string'&&/^[0-9a-f]{64}$/.test(v);
const text=(v:unknown):v is string=>typeof v==='string'&&v.length>0&&v.length<=4096;
const integer=(v:unknown):v is string=>typeof v==='string'&&/^-?\d+$/.test(v)&&Number.isSafeInteger(Number(v));
const amount=(v:unknown):v is string=>typeof v==='string'&&/^-?\d+(?:\.\d+)?$/.test(v);
function canonical(row:RecordedCash){
 if(!exactKeys(row,['data_version','event','root','root_source','root_key','revision','seq','recorded_ms'])||!Number.isSafeInteger(row.data_version)||!Number.isSafeInteger(row.revision)||!integer(row.seq)||!integer(row.recorded_ms)||![row.root,row.root_source,row.root_key].every(text))throw Error('完整同刻事件未核实');
 const e=row.event;if(!exactKeys(e,['id','evidence','action'])||!text(e.id))throw Error('完整事件标识未核实');
 const a=e.action,ev=e.evidence;if(!exactKeys(ev,['source','natural_key','version','raw'])||![ev.source,ev.natural_key,ev.version].every(text)||!Array.isArray(ev.raw)||ev.raw.length>1048576||!ev.raw.every(n=>Number.isInteger(n)&&n>=0&&n<=255))throw Error('完整事件原证据未核实');
 if(!exactKeys(a,a.kind==='Record'?['kind','fact']:a.kind==='Revise'?['kind','target','fact','reason']:['kind','target','reason'])||!['Record','Revise'].includes(a.kind))throw Error('同刻现金事实类型未核实');
 const f=(a as {fact:CashFact}).fact;if(!exactKeys(f,['amount','currency','effective_ms','order','order_domain'])||!amount(f.amount)||!text(f.currency)||!integer(f.effective_ms)||!Number.isSafeInteger(f.order)||f.order<0||!text(f.order_domain))throw Error('完整同刻现金事实未核实');
 const fact={amount:f.amount,currency:f.currency,effective_ms:f.effective_ms,order:f.order,order_domain:f.order_domain};
 const action=a.kind==='Record'?{kind:a.kind,fact}:{kind:a.kind,target:(a as {target:string}).target,fact,reason:(a as {reason:string}).reason};
 if(a.kind==='Revise'&&(!text(a.target)||!text(a.reason)))throw Error('修订事件未核实');
 // Match the original RecordedEvent serde field order; this verifies bytes,
 // never calculates cash, amounts or an alternative financial history.
 return {data_version:row.data_version,event:{id:e.id,evidence:{source:ev.source,natural_key:ev.natural_key,version:ev.version,raw:ev.raw},action},root:row.root,root_source:row.root_source,root_key:row.root_key,revision:row.revision,seq:row.seq,recorded_ms:row.recorded_ms};
}
export async function recordedCashHash(row:RecordedCash){const bytes=new TextEncoder().encode(JSON.stringify(canonical(row)));const result=await crypto.subtle.digest('SHA-256',bytes);return [...new Uint8Array(result)].map(n=>n.toString(16).padStart(2,'0')).join('')}
export function validateReviewPreview(value:unknown,provenance:Omit<EconomicProvenance,'effective_ms'>,reason:string,now=Date.now()):asserts value is CashReviewPreview{
 const p=value as CashReviewPreview;
 if(!exactKeys(p,['token','provenance','same_clock_events','cash_prefix','order_domain','reason','prepared_ms','expires_ms'])||!/^[0-9a-f]{32}$/.test(p.token)||!sha(p.cash_prefix)||!['ibkr-flex-economic-event-v1','ibkr-flex-dividend-receipt-v1'].includes(p.order_domain)||p.reason!==reason||!Number.isSafeInteger(p.prepared_ms)||!Number.isSafeInteger(p.expires_ms)||p.expires_ms!==p.prepared_ms+300000||p.prepared_ms>now||p.expires_ms<now||!exactKeys(p.provenance,['raw_id','raw_sha256','parser_version','kind','record','mapping','effective_ms'])||!Number.isSafeInteger(p.provenance.effective_ms)||p.provenance.effective_ms>p.prepared_ms||!same({...p.provenance,effective_ms:undefined},{...provenance,effective_ms:undefined})||!Array.isArray(p.same_clock_events)||p.same_clock_events.length<1||p.same_clock_events.length>64)throw Error('审阅完整来源、时效或现金前缀未核实');
 const ids=new Set<string>(),seqs=new Set<string>();for(const row of p.same_clock_events){canonical(row);const fact=(row.event.action as {fact:CashFact}).fact;if(Number(fact.effective_ms)!==p.provenance.effective_ms||fact.currency!==p.provenance.record.money.currency||fact.order_domain!==p.order_domain||ids.has(row.event.id)||seqs.has(row.seq))throw Error('完整同刻集合未核实');ids.add(row.event.id);seqs.add(row.seq)}
}
export async function validateReviewProof(value:unknown,p:CashReviewPreview,owner:string,now=Date.now()):Promise<CashReviewProof>{
 const f=value as CashReviewProof;
 if(!exactKeys(f,['review_token','owner','provenance','same_clock_bindings','cash_prefix','financial_prefix','source_bindings_prefix','order_domain','reason','prepared_ms','confirmed_ms','expires_ms'])||f.review_token!==p.token||!owner||f.owner!==owner||!same(f.provenance,p.provenance)||f.cash_prefix!==p.cash_prefix||!sha(f.financial_prefix)||!sha(f.source_bindings_prefix)||f.order_domain!==p.order_domain||f.reason!==p.reason||f.prepared_ms!==p.prepared_ms||f.expires_ms!==p.expires_ms||!Number.isSafeInteger(f.confirmed_ms)||f.confirmed_ms<f.prepared_ms||f.confirmed_ms>now||now>f.expires_ms||!Array.isArray(f.same_clock_bindings)||f.same_clock_bindings.length!==p.same_clock_events.length)throw Error('审阅完整许可未核实');
 for(let i=0;i<p.same_clock_events.length;i++){const binding=f.same_clock_bindings[i],row=p.same_clock_events[i];if(!exactKeys(binding,['event_id','seq','payload_sha256'])||binding.event_id!==row.event.id||binding.seq!==Number(row.seq)||binding.payload_sha256!==await recordedCashHash(row))throw Error('事件标识、序列或完整字节指纹未核实')}
 return f;
}
