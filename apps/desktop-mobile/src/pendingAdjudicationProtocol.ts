import {sameFundDraft} from './fundDraftReceipt';
import {pendingBasis,pendingInteger,validPendingAgreement,type PendingReceipt,type PendingAgreement} from './pendingSourceProtocol';
export type AdjudicationDraft={profile_id:string;account:string;source_receipt_id:string;reason:string};
export type AdjudicationPrefix={sources:string;profiles:string;orders:{facts:string;orders:string;confirmations:string;terminations:string}};
export type AdjudicationPreview={id:string;owner:string;draft:AdjudicationDraft;currency:string;basis:string;cutoff_ms:string;amount:string;original_id:string;original_sha256:string;reviewed_ms:string;prefix:AdjudicationPrefix;sources:{receipt_id:string;receipt_sha256:string}[];source_fingerprint:string;facts_fingerprint:string};
export type AdjudicationReceipt={id:string;source:string;frozen:AdjudicationPreview;recorded_ms:string};
export type AdjudicationItem={receipt:AdjudicationReceipt;current:{status:'evidence_current'|'stale';agreement:PendingAgreement;prefix:AdjudicationPrefix;facts_fingerprint:string}};
export type AdjudicationPage={rows:AdjudicationItem[];next_before:string|null};
const id=(v:unknown):v is string=>typeof v==='string'&&/^[a-f0-9]{32}$/.test(v);
const sha=(v:unknown):v is string=>typeof v==='string'&&/^[a-f0-9]{64}$/.test(v);
const keys=(v:unknown,names:string[])=>!!v&&typeof v==='object'&&!Array.isArray(v)&&Object.keys(v).length===names.length&&names.every(n=>Object.hasOwn(v,n));
function prefix(p:AdjudicationPrefix):boolean{return keys(p,['sources','profiles','orders'])&&pendingInteger(p.sources)&&pendingInteger(p.profiles)&&BigInt(p.sources)>0n&&BigInt(p.profiles)>0n&&keys(p.orders,['facts','orders','confirmations','terminations'])&&Object.values(p.orders).every(pendingInteger)}
export function validAdjudicationPreview(p:AdjudicationPreview):boolean{
 if(!keys(p,['id','owner','draft','currency','basis','cutoff_ms','amount','original_id','original_sha256','reviewed_ms','prefix','sources','source_fingerprint','facts_fingerprint'])||!id(p.id)||!id(p.owner)||!keys(p.draft,['profile_id','account','source_receipt_id','reason']))return false;
 const d=p.draft;
 return id(d.profile_id)&&id(d.account)&&id(d.source_receipt_id)&&typeof d.reason==='string'&&d.reason.trim().length>0&&new TextEncoder().encode(d.reason).length<=4000&&typeof p.currency==='string'&&/^[A-Z]{3}$/.test(p.currency)&&p.basis===pendingBasis&&pendingInteger(p.cutoff_ms)&&typeof p.amount==='string'&&/^(0|[1-9]\d*)(\.\d*[1-9])?$/.test(p.amount)&&id(p.original_id)&&sha(p.original_sha256)&&pendingInteger(p.reviewed_ms)&&prefix(p.prefix)&&sha(p.source_fingerprint)&&sha(p.facts_fingerprint)&&Array.isArray(p.sources)&&p.sources.length>0&&BigInt(p.sources.length)<=BigInt(p.prefix.sources)&&p.sources.every(s=>keys(s,['receipt_id','receipt_sha256'])&&id(s.receipt_id)&&sha(s.receipt_sha256))&&new Set(p.sources.map(s=>s.receipt_id)).size===p.sources.length&&p.sources.some(s=>s.receipt_id===d.source_receipt_id);
}
export function adjudicationPreviewMatches(p:AdjudicationPreview,d:AdjudicationDraft,r:PendingReceipt):boolean{
 const s=r.frozen;
 return validAdjudicationPreview(p)&&sameFundDraft(p.draft,d)&&p.owner===s.owner&&d.profile_id===s.draft.profile_id&&d.account===s.draft.account&&d.source_receipt_id===r.id&&p.currency===s.draft.currency&&p.basis===s.draft.basis&&p.cutoff_ms===s.draft.cutoff_ms&&p.amount===s.draft.amount&&p.original_id===s.draft.original_id&&p.original_sha256===s.draft.original_sha256&&BigInt(p.reviewed_ms)>=BigInt(r.recorded_ms);
}
export function adjudicationReceiptMatches(r:AdjudicationReceipt,p:AdjudicationPreview):boolean{return keys(r,['id','source','frozen','recorded_ms'])&&r.id===p.id&&r.source==='fund-pending-source-human-adjudication-v1'&&pendingInteger(r.recorded_ms)&&validAdjudicationPreview(r.frozen)&&sameFundDraft(r.frozen,p)&&BigInt(r.recorded_ms)>=BigInt(p.reviewed_ms)&&BigInt(r.recorded_ms)-BigInt(p.reviewed_ms)<=300000n}
export function validAdjudicationItem(i:AdjudicationItem,account:string):boolean{
 if(!i||!validAdjudicationPreview(i.receipt?.frozen)||!adjudicationReceiptMatches(i.receipt,i.receipt.frozen)||i.receipt.frozen.draft.account!==account||!keys(i.current,['status','agreement','prefix','facts_fingerprint'])||!prefix(i.current.prefix)||!sha(i.current.facts_fingerprint))return false;
 const p=i.receipt.frozen,c=i.current,a=c.agreement;
 if(!a||!validPendingAgreement(a,{profile_id:p.draft.profile_id,account,account_reference:account,original_id:p.original_id,original_sha256:p.original_sha256,currency:p.currency,amount:p.amount,cutoff_ms:p.cutoff_ms,basis:p.basis,locator:'adjudication',mapping_reason:p.draft.reason},a.known_ms)||BigInt(a.known_ms)<BigInt(i.receipt.recorded_ms)||a.source_count<p.sources.length||BigInt(a.source_count)>BigInt(c.prefix.sources))return false;
 if(BigInt(c.prefix.sources)<BigInt(p.prefix.sources)||BigInt(c.prefix.profiles)<BigInt(p.prefix.profiles)||Object.keys(p.prefix.orders).some(k=>BigInt(c.prefix.orders[k as keyof typeof p.prefix.orders])<BigInt(p.prefix.orders[k as keyof typeof p.prefix.orders])))return false;
 const bound=sameFundDraft(c.prefix,p.prefix)&&c.facts_fingerprint===p.facts_fingerprint&&a.input_fingerprint===p.source_fingerprint;
 return c.status===(bound?'evidence_current':'stale')&&(!bound||a.source_count===p.sources.length);
}
export function validAdjudicationPage(p:AdjudicationPage,account:string,before:string|null,seen:(string|null)[]):boolean{return !!p&&Array.isArray(p.rows)&&p.rows.length<=30&&p.rows.every(i=>validAdjudicationItem(i,account))&&new Set(p.rows.map(i=>i.receipt.id)).size===p.rows.length&&(p.next_before===null||id(p.next_before)&&p.rows.length===30&&p.next_before===p.rows.at(-1)?.receipt.id&&p.next_before!==before&&!seen.includes(p.next_before))}
