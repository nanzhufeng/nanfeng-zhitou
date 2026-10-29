import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import {canonicalEarningsDecimal} from './earningsRevisionRead';
import {cashAmountFields,cashCanonical,cashDate,cashDecimal,cashTime,checkedCashSnapshot,sameCashScope,type CashSnapshot,type CashScale,type CashPeriod} from './cashQualityRead';
import {utcInputMillis} from './reportingUtc';
export type CashCaptureDraft=Omit<CashSnapshot,'recorded_ms'>;
export type CashCaptureFields={source:string;year:string;start:string;end:string;kind:CashPeriod['kind'];definition:string;currency:string;accounting:string;shares:string;provider:string;incomeComparable:boolean;amountScale:CashScale;shareScale:CashScale;observed:string;published:string;operating:string;cashCapex:string;dilutedShares:string;shareCompensation:string;netIncome:string;revenue:string;quality:CashSnapshot['quality']};
export const emptyCashCapture=():CashCaptureFields=>({source:'',year:'',start:'',end:'',kind:'annual',definition:'',currency:'',accounting:'',shares:'',provider:'',incomeComparable:false,amountScale:'units',shareScale:'units',observed:'',published:'',operating:'',cashCapex:'',dilutedShares:'',shareCompensation:'',netIncome:'',revenue:'',quality:'available'});
export const cashOriginals=(data:OrdinaryOverviewData)=>data.research?.facts.filter(row=>row.kind==='original').map(row=>row.fact)??[];
const text=(s:string,max:number)=>{if(!s||s!==s.trim()||new TextEncoder().encode(s).length>max||/[\x00-\x1f\x7f]/.test(s))throw Error('请完整填写原文口径，前后不留空格。');return s;};
export async function buildCashCapture(data:OrdinaryOverviewData,f:CashCaptureFields,now:number,forWrite=true):Promise<CashCaptureDraft>{
 if(data.loading||!data.cash||!data.research||forWrite&&!data.cashCaptureAllowed||!cashTime(now))throw Error('当前来源尚未允许记录财报快照。');
 const original=cashOriginals(data).find(o=>o.id===f.source),scope=data.cash.scope;
 if(!original||!sameCashScope(original.scope,scope)||original.collected_ms>now)throw Error('请选择同一证券已归档的原文。');
 const currency=text(f.currency,3);if(!/^[A-Z]{3}$/.test(currency))throw Error('请使用原文三位大写报告币种。');
 if(!cashDate(f.start)||!cashDate(f.end))throw Error('请核对财报期间的起止日期。');
 const timestamp=(v:string)=>{const t=Number(utcInputMillis(v));if(!v||!utcInputMillis(v)||!cashTime(t)||t>now)throw Error('请明确填写来源时间，不能晚于当前时间。');return t;};
 const amount=(v:string)=>{if(v==='')return null;if(!cashDecimal(v))throw Error('数值须为精度范围内的完整十进制文本，缺失请留空。');return canonicalEarningsDecimal(v);};
 const body={series:{scope:{...scope},currency,accounting_basis:text(f.accounting,256),share_basis:text(f.shares,256),fiscal_definition:text(f.definition,256),provider:text(f.provider,128),income_comparable:f.incomeComparable},period:{start:f.start,end:f.end,fiscal_year:text(f.year,64),kind:f.kind},amount_scale:f.amountScale,share_scale:f.shareScale,operating:amount(f.operating),cash_capex:amount(f.cashCapex),diluted_shares:amount(f.dilutedShares),share_compensation:amount(f.shareCompensation),net_income:amount(f.netIncome),revenue:amount(f.revenue),source_record:original.id,document_sha256:original.document_sha256,observed_ms:timestamp(f.observed),published_ms:f.published===''?null:timestamp(f.published),quality:f.quality};
 if(!checkedCashSnapshot({id:'0'.repeat(32),...body,recorded_ms:now},scope,now,cashOriginals(data)))throw Error('请核对期间类型、股数、支出正数、单位与来源时点；累计值不能声明为独立季度。');
 const digest=await crypto.subtle.digest('SHA-256',new TextEncoder().encode(cashCanonical(['ordinary-cash-capture-v1',body])));
 const id=Array.from(new Uint8Array(digest),v=>v.toString(16).padStart(2,'0')).join('').slice(0,32);
 return {id,...body};
}
export function sameCashCapture(point:CashSnapshot,draft:CashCaptureDraft){const {recorded_ms:_,...body}=point;return cashCanonical(body)===cashCanonical(draft);}
export function checkedCashCapture(data:OrdinaryOverviewData,draft:CashCaptureDraft,result:unknown,now:number):CashSnapshot{
 const receipt=(result as {cash_capture?:{snapshot?:CashSnapshot;inserted?:boolean}})?.cash_capture;
 if(typeof receipt?.inserted!=='boolean'||!data.cash)throw Error('财报快照保存回执无法核对。');
 const point=checkedCashSnapshot(receipt.snapshot,data.cash.scope,now,cashOriginals(data));
 if(!point||!sameCashCapture(point,draft))throw Error('财报快照保存回执与已确认内容不一致。');return point;
}
// Only these public-source fields are checkpointed. No credentials or private ledger state.
export function checkedCashFields(value:unknown):value is CashCaptureFields{
 if(!value||typeof value!=='object'||Array.isArray(value))return false;const v=value as Record<string,unknown>,empty=emptyCashCapture();
 return Object.keys(v).sort().join(',')===Object.keys(empty).sort().join(',')&&Object.entries(empty).every(([k,v0])=>typeof v[k]===typeof v0&&(typeof v[k]!=='string'||(v[k] as string).length<=512));
}
