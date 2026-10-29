import {sameFundDraft} from './fundDraftReceipt';
import {pendingInteger,type PendingProfiles} from './pendingSourceProtocol';
export type RedemptionDraft={profile_id:string;account:string;account_reference:string;statement_id:string;original_id:string;original_sha256:string;currency:string;shares:string|null;cutoff_ms:string|null;basis:string;unit:string;locator:string;mapping_reason:string};
export type RedemptionComparison={algorithm:string;basis:string;unit:string;catalog:string;fund:string;currency:string;cutoff_ms:string|null;known_ms:string;knowledge_end:string;pending_order_ids:string[];input_fingerprint:string;comparison:{status:'matched';derived:string}|{status:'difference';derived:string;stated:string;difference:string}|{status:'unknown';reason:string}};
export type RedemptionPreview={id:string;owner:string;draft:RedemptionDraft;reviewed_ms:string;boundary:{facts:string;orders:string;confirmations:string;terminations:string};facts_fingerprint:string;profile_fingerprint:string;statement_fingerprint:string;comparison:RedemptionComparison};
export type RedemptionReceipt={id:string;source:string;recorded_ms:string;frozen:RedemptionPreview};
export type RedemptionItem={receipt:RedemptionReceipt;current:RedemptionComparison};
export type RedemptionPage={rows:RedemptionItem[];next_before:string|null};
export const redemptionBasis='pending_redeem_requested_shares',redemptionUnit='fund_shares';
const text=(v:unknown):v is string=>typeof v==='string'&&v.trim().length>0;
const hash=(v:unknown)=>typeof v==='string'&&/^[a-f0-9]{64}$/i.test(v);
const decimal=(v:unknown)=>typeof v==='string'&&/^-?\d+(\.\d+)?$/.test(v);
const nonnegative=(v:unknown)=>typeof v==='string'&&/^\d+(\.\d+)?$/.test(v);
export function redemptionShares(value:string):string|null{if(value==='')return null;if(!nonnegative(value))throw Error('申请份额须为非负十进制文本；缺失留空，不补零');return value}
export function validRedemptionComparison(c:RedemptionComparison):boolean{
 if(!c||c.algorithm!=='fund-pending-redeem-shares-source-v1'||c.basis!==redemptionBasis||c.unit!==redemptionUnit||!text(c.catalog)||!text(c.fund)||typeof c.currency!=='string'||!/^[A-Z]{3}$/.test(c.currency)||!pendingInteger(c.known_ms)||!pendingInteger(c.knowledge_end)||(c.cutoff_ms!==null&&!pendingInteger(c.cutoff_ms))||!hash(c.input_fingerprint)||!Array.isArray(c.pending_order_ids)||!c.pending_order_ids.every(text)||new Set(c.pending_order_ids).size!==c.pending_order_ids.length)return false;
 const r=c.comparison;return !!r&&(r.status==='unknown'?text(r.reason):r.status==='matched'?nonnegative(r.derived):r.status==='difference'&&nonnegative(r.derived)&&nonnegative(r.stated)&&decimal(r.difference));
}
export function validRedemptionPreview(p:RedemptionPreview):boolean{
 const d=p?.draft,c=p?.comparison;return !!d&&text(p.id)&&text(p.owner)&&pendingInteger(p.reviewed_ms)&&!!p.boundary&&['facts','orders','confirmations','terminations'].every(k=>pendingInteger(p.boundary[k as keyof typeof p.boundary]))&&hash(p.facts_fingerprint)&&hash(p.profile_fingerprint)&&hash(p.statement_fingerprint)&&validRedemptionComparison(c)&&c.known_ms===p.reviewed_ms&&c.knowledge_end===p.boundary.facts&&c.cutoff_ms===d.cutoff_ms&&c.currency===d.currency&&d.basis===redemptionBasis&&d.unit===redemptionUnit&&text(d.profile_id)&&text(d.account)&&d.account_reference===d.account&&text(d.statement_id)&&text(d.original_id)&&hash(d.original_sha256)&&text(d.locator)&&text(d.mapping_reason)&&(d.shares===null||nonnegative(d.shares))&&(d.cutoff_ms===null||pendingInteger(d.cutoff_ms));
}
export function redemptionReceiptMatches(r:RedemptionReceipt,p:RedemptionPreview):boolean{return !!r&&r.id===p.id&&r.source==='fund-pending-redeem-reviewed-source-v1'&&pendingInteger(r.recorded_ms)&&validRedemptionPreview(r.frozen)&&sameFundDraft(r.frozen,p)&&BigInt(r.recorded_ms)>=BigInt(p.reviewed_ms)&&BigInt(r.recorded_ms)-BigInt(p.reviewed_ms)<=300000n}
export function validRedemptionItem(i:RedemptionItem,account:string,profile:string):boolean{
 if(!i||!validRedemptionPreview(i.receipt?.frozen)||!redemptionReceiptMatches(i.receipt,i.receipt.frozen)||!validRedemptionComparison(i.current))return false;
 const p=i.receipt.frozen,c=i.current,f=p.comparison;return p.draft.account===account&&p.draft.profile_id===profile&&c.catalog===f.catalog&&c.fund===f.fund&&c.currency===f.currency&&c.cutoff_ms===f.cutoff_ms&&BigInt(c.known_ms)>=BigInt(p.reviewed_ms);
}
export function validRedemptionPage(p:RedemptionPage,account:string,profile:string,before:string|null,cursors:(string|null)[]):boolean{return !!p&&Array.isArray(p.rows)&&p.rows.length<=30&&p.rows.every(i=>validRedemptionItem(i,account,profile))&&new Set(p.rows.map(i=>i.receipt.id)).size===p.rows.length&&(p.next_before===null||p.rows.length===30&&p.next_before===p.rows.at(-1)?.receipt.id&&p.next_before!==before&&!cursors.includes(p.next_before))}
export function redemptionComparisonText(c:RedemptionComparison):string{
 const r=c.comparison;const reasons:Record<string,string>={pending_redemption_source_shares_missing:'来源缺少申请份额',pending_redemption_source_cutoff_missing:'来源缺少业务截止',pending_redemption_requested_shares_missing:'待确认请求缺少申请份额',pending_evidence_incomplete:'订单事实范围不完整'};
 return r.status==='matched'?`已匹配 · 本地 ${r.derived} 份`:r.status==='difference'?`本地 ${r.derived} · 来源 ${r.stated} · 差额（本地减来源）${r.difference} 份`:`未知 · ${reasons[r.reason]??"核对原因待复核"}；不补零`;
}
export type RedemptionProfiles=PendingProfiles;
