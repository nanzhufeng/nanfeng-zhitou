import {sameFundDraft} from './fundDraftReceipt';
import {pendingInteger,type PendingProfiles} from './pendingSourceProtocol';
export type ActualDraft={profile_id:string;account:string;account_reference:string;original_id:string;original_sha256:string;cash_account:string;currency:string;cash_event_id:string;basis:string;amount:string|null;cutoff_ms:string|null;locator:string;mapping_reason:string};
export type ActualAmounts={confirmed_amount:string;actual_amount:string;cash_amount:string;fee_amount:string|null;difference_from_confirmation:string;unexplained_difference:string|null;settlement_ms:string;confirmation_ms:string};
export type ActualComparison={basis:string;algorithm:string;currency:string;cash_event_id:string;cutoff_ms:string|null;known_ms:string;knowledge_end:string;settlement_ids:string[];amounts:ActualAmounts[];input_fingerprint:string;comparison:{status:'matched';derived:string}|{status:'difference';derived:string;stated:string;difference:string}|{status:'unknown';reason:string}};
export type ActualPreview={id:string;owner:string;draft:ActualDraft;reviewed_ms:string;boundary:{orders:{facts:string;orders:string;confirmations:string;terminations:string};settlements:string;cash_records:string;aliases:string};profile_fingerprint:string;facts_fingerprint:string;comparison:ActualComparison};
export type ActualReceipt={id:string;source:string;frozen:ActualPreview;recorded_ms:string};
export type ActualItem={receipt:ActualReceipt;current:ActualComparison};
export type ActualPage={rows:ActualItem[];next_before:string|null};
export type ActualProfiles=PendingProfiles;
export const actualBasis='actual_settled_cash_movement';
const text=(v:unknown):v is string=>typeof v==='string'&&v.trim().length>0;
const hash=(v:unknown)=>typeof v==='string'&&/^[a-f0-9]{64}$/i.test(v);
const decimal=(v:unknown):v is string=>typeof v==='string'&&/^-?\d+(\.\d+)?$/.test(v);
export function actualAmount(value:string):string|null{if(value==='')return null;if(!decimal(value))throw Error('实际现金声明须为十进制文本；缺失留空，不补零');return value}
export function validActualComparison(c:ActualComparison):boolean{
 if(!c||c.basis!==actualBasis||c.algorithm!=='fund-actual-settlement-source-v1'||!text(c.cash_event_id)||typeof c.currency!=='string'||!/^[A-Z]{3}$/.test(c.currency)||!pendingInteger(c.known_ms)||!pendingInteger(c.knowledge_end)||(c.cutoff_ms!==null&&!pendingInteger(c.cutoff_ms))||!hash(c.input_fingerprint)||!Array.isArray(c.settlement_ids)||!c.settlement_ids.every(text)||new Set(c.settlement_ids).size!==c.settlement_ids.length||!Array.isArray(c.amounts)||c.amounts.length!==c.settlement_ids.length)return false;
 if(!c.amounts.every(a=>!!a&&['confirmed_amount','actual_amount','cash_amount','difference_from_confirmation'].every(k=>decimal(a[k as keyof ActualAmounts]))&&['fee_amount','unexplained_difference'].every(k=>a[k as keyof ActualAmounts]===null||decimal(a[k as keyof ActualAmounts]))&&pendingInteger(a.settlement_ms)&&pendingInteger(a.confirmation_ms)))return false;
 const r=c.comparison;return !!r&&(r.status==='unknown'?text(r.reason):r.status==='matched'?decimal(r.derived):r.status==='difference'&&decimal(r.derived)&&decimal(r.stated)&&decimal(r.difference));
}
export function validActualPreview(p:ActualPreview):boolean{
 const d=p?.draft,b=p?.boundary,c=p?.comparison;
 return !!d&&text(p.id)&&text(p.owner)&&pendingInteger(p.reviewed_ms)&&!!b&&!!b.orders&&['facts','orders','confirmations','terminations'].every(k=>pendingInteger(b.orders[k as keyof typeof b.orders]))&&['settlements','cash_records','aliases'].every(k=>pendingInteger(b[k as 'settlements'|'cash_records'|'aliases']))&&hash(p.profile_fingerprint)&&hash(p.facts_fingerprint)&&validActualComparison(c)&&c.known_ms===p.reviewed_ms&&c.knowledge_end===b.settlements&&c.currency===d.currency&&c.cash_event_id===d.cash_event_id&&c.cutoff_ms===d.cutoff_ms&&d.basis===actualBasis&&text(d.profile_id)&&text(d.account)&&d.account_reference===d.account&&text(d.cash_account)&&text(d.cash_event_id)&&text(d.original_id)&&hash(d.original_sha256)&&text(d.locator)&&text(d.mapping_reason)&&(d.amount===null||decimal(d.amount))&&(d.cutoff_ms===null||pendingInteger(d.cutoff_ms));
}
export function actualReceiptMatches(r:ActualReceipt,p:ActualPreview):boolean{
 return !!r&&r.id===p.id&&r.source==='fund-actual-settlement-reviewed-source-v1'&&pendingInteger(r.recorded_ms)&&validActualPreview(r.frozen)&&sameFundDraft(r.frozen,p)&&BigInt(r.recorded_ms)>=BigInt(p.reviewed_ms)&&BigInt(r.recorded_ms)-BigInt(p.reviewed_ms)<=300000n;
}
export function validActualItem(i:ActualItem,account:string,profile:string):boolean{
 if(!i||!validActualPreview(i.receipt?.frozen)||!actualReceiptMatches(i.receipt,i.receipt.frozen)||!validActualComparison(i.current))return false;
 const p=i.receipt.frozen,c=i.current,f=p.comparison;
 return p.draft.account===account&&p.draft.profile_id===profile&&c.cash_event_id===f.cash_event_id&&c.currency===f.currency&&c.cutoff_ms===f.cutoff_ms&&BigInt(c.known_ms)>=BigInt(p.reviewed_ms);
}
export function validActualPage(p:ActualPage,account:string,profile:string,before:string|null,cursors:(string|null)[]):boolean{
 return !!p&&Array.isArray(p.rows)&&p.rows.length<=30&&p.rows.every(i=>validActualItem(i,account,profile))&&new Set(p.rows.map(i=>i.receipt.id)).size===p.rows.length&&(p.next_before===null||p.rows.length===30&&p.next_before===p.rows.at(-1)?.receipt.id&&p.next_before!==before&&!cursors.includes(p.next_before));
}
export function actualComparisonText(c:ActualComparison):string{
 const reasons:Record<string,string>={actual_settlement_source_cutoff_missing:"来源缺少业务截止",actual_settlement_source_amount_missing:"来源缺少明确实际金额"};
 const r=c.comparison;
 return r.status==='matched'?`已匹配 · 实际现金 ${r.derived} ${c.currency}`:r.status==='difference'?`实际现金 ${r.derived} · 来源 ${r.stated} · 差额（实际减来源）${r.difference} ${c.currency}`:`未知 · ${reasons[r.reason]??"核对原因待复核"}；不补零`;
}
