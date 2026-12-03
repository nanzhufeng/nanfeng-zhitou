import {sameFundDraft} from './fundDraftReceipt';
export type PendingDraft={profile_id:string;account:string;account_reference:string;original_id:string;original_sha256:string;currency:string;amount:string|null;cutoff_ms:string|null;basis:string;locator:string;mapping_reason:string};
export type PendingComparison={basis:string;algorithm:string;cutoff_ms:string|null;known_ms:string;knowledge_end:string;pending_order_ids:string[];input_fingerprint:string;comparison:{status:'matched';derived:string}|{status:'difference';derived:string;stated:string;difference:string}|{status:'unknown';reason:string}};
export type PendingPreview={id:string;owner:string;draft:PendingDraft;reviewed_ms:string;boundary:{facts:string;orders:string;confirmations:string;terminations:string};facts_fingerprint:string;profile_fingerprint:string;comparison:PendingComparison};
export type PendingReceipt={id:string;source:string;recorded_ms:string;frozen:PendingPreview};
export type PendingAmountSource={amount:string;source_count:number;profile_id:string;receipt_id:string;original_id:string;original_sha256:string};
export type PendingAgreement={status:'consistent'|'conflict'|'unknown';account:string;currency:string;basis:string;cutoff_ms:string|null;known_ms:string;source_count:number;missing_amount_count:number;amount_count:number;amounts:PendingAmountSource[];omitted_amount_count:number;input_fingerprint:string};
export type PendingItem={receipt:PendingReceipt;current:PendingComparison;current_agreement:PendingAgreement};
export type PendingPage={rows:PendingItem[];next_before:string|null};
export type PendingProfile={profile_id:string;account:string;configured_ms:string;last_reviewed_ms:string;review_count:number};
export type PendingProfiles={rows:PendingProfile[];next_before:string|null};
export function validPendingProfiles(page:PendingProfiles,account:string,before:string|null):boolean{
 return !!page&&Array.isArray(page.rows)&&page.rows.length<=30&&page.rows.every(p=>!!p&&/^[a-f0-9]{32}$/.test(p.profile_id)&&p.account===account&&pendingInteger(p.configured_ms)&&pendingInteger(p.last_reviewed_ms)&&BigInt(p.last_reviewed_ms)>=BigInt(p.configured_ms)&&Number.isSafeInteger(p.review_count)&&p.review_count>0)&&new Set(page.rows.map(p=>p.profile_id)).size===page.rows.length&&(page.next_before===null||page.rows.length===30&&page.next_before===page.rows.at(-1)?.profile_id&&page.next_before!==before);
}
export const pendingBasis='pending_subscribe_requested_amount';
const algorithm='fund-pending-subscribe-source-v1',source='fund-pending-subscribe-reviewed-source-v1';
// Validate JSON text without coercing through JS Number, including values above 2^53.
export function pendingInteger(value:unknown):value is string{return typeof value==='string'&&/^(0|[1-9]\d*)$/.test(value)&&value.length<=19&&BigInt(value)<=9223372036854775807n}
export function pendingTime(value:string):string{return pendingInteger(value)&&BigInt(value)<=8640000000000000n?new Date(Number(value)).toISOString().replace('T',' ').replace('Z',' UTC'):`${value} UTC毫秒（超出日历显示范围）`}
const text=(v:unknown):v is string=>typeof v==='string'&&v.trim().length>0;
const hash=(v:unknown):v is string=>typeof v==='string'&&/^[0-9a-f]{64}$/i.test(v);
const decimal=(v:unknown):v is string=>typeof v==='string'&&/^-?\d+(\.\d+)?$/.test(v);
export function pendingAmount(value:string):string|null{if(value==='')return null;if(!/^\d+(\.\d+)?$/.test(value))throw Error('申请金额须为非负十进制文本；缺失时留空，不填零');return value}
export function pendingCutoff(value:string):string|null{if(value==='')return null;if(!pendingInteger(value))throw Error('业务截止须为精确UTC毫秒整数文本（0至9223372036854775807）；缺失时留空');return value}
export function validPendingComparison(c:PendingComparison):boolean{
 if(!c||c.basis!==pendingBasis||c.algorithm!==algorithm||!pendingInteger(c.known_ms)||!pendingInteger(c.knowledge_end)||(c.cutoff_ms!==null&&!pendingInteger(c.cutoff_ms))||!hash(c.input_fingerprint)||!Array.isArray(c.pending_order_ids)||!c.pending_order_ids.every(text)||new Set(c.pending_order_ids).size!==c.pending_order_ids.length)return false;
 const r=c.comparison;return !!r&&(r.status==='unknown'?text(r.reason):r.status==='matched'?decimal(r.derived):r.status==='difference'&&decimal(r.derived)&&decimal(r.stated)&&decimal(r.difference));
}
export function validPendingPreview(p:PendingPreview):boolean{
 const d=p?.draft;return !!d&&text(p.id)&&text(p.owner)&&pendingInteger(p.reviewed_ms)&&!!p.boundary&&['facts','orders','confirmations','terminations'].every(k=>pendingInteger(p.boundary[k as keyof typeof p.boundary]))&&hash(p.facts_fingerprint)&&hash(p.profile_fingerprint)&&validPendingComparison(p.comparison)&&p.comparison.known_ms===p.reviewed_ms&&p.comparison.knowledge_end===p.boundary.facts&&p.comparison.cutoff_ms===d.cutoff_ms&&d.basis===pendingBasis&&text(d.profile_id)&&text(d.account)&&d.account===d.account_reference&&text(d.original_id)&&hash(d.original_sha256)&&/^[A-Z]{3}$/.test(d.currency)&&text(d.locator)&&text(d.mapping_reason)&&(d.amount===null||typeof d.amount==='string'&&/^\d+(\.\d+)?$/.test(d.amount))&&(d.cutoff_ms===null||pendingInteger(d.cutoff_ms));
}
export function pendingReceiptMatches(r:PendingReceipt,p:PendingPreview):boolean{return !!r&&r.id===p.id&&r.source===source&&pendingInteger(r.recorded_ms)&&validPendingPreview(r.frozen)&&sameFundDraft(r.frozen,p)&&BigInt(r.recorded_ms)>=BigInt(p.reviewed_ms)&&BigInt(r.recorded_ms)-BigInt(p.reviewed_ms)<=300000n}
export function validPendingAgreement(a:PendingAgreement,d:PendingDraft,known:string):boolean{
 const count=(v:unknown)=>typeof v==='number'&&Number.isSafeInteger(v)&&v>=0&&v<=4294967295;
 const id=(v:unknown)=>typeof v==='string'&&/^[a-f0-9]{32}$/.test(v);
 if(!a||a.account!==d.account||a.currency!==d.currency||a.basis!==d.basis||a.cutoff_ms!==d.cutoff_ms||!pendingInteger(a.known_ms)||a.known_ms!==known||!hash(a.input_fingerprint)||![a.source_count,a.missing_amount_count,a.amount_count,a.omitted_amount_count].every(count)||a.source_count<1||a.missing_amount_count>a.source_count||a.amount_count>a.source_count-a.missing_amount_count||!Array.isArray(a.amounts)||a.amounts.length!==Math.min(a.amount_count,30)||a.omitted_amount_count!==Math.max(a.amount_count-30,0))return false;
 if(a.amounts.some(x=>!x||typeof x.amount!=='string'||!/^(0|[1-9]\d*)(\.\d*[1-9])?$/.test(x.amount)||!count(x.source_count)||x.source_count<1||!id(x.profile_id)||!id(x.receipt_id)||!id(x.original_id)||!hash(x.original_sha256))||new Set(a.amounts.map(x=>x.amount)).size!==a.amounts.length||new Set(a.amounts.map(x=>x.receipt_id)).size!==a.amounts.length)return false;
 const covered=a.amounts.reduce((n,x)=>n+x.source_count,0)+a.missing_amount_count;
 if(covered>a.source_count||a.omitted_amount_count===0&&covered!==a.source_count)return false;
 const expected=d.cutoff_ms===null?'unknown':a.amount_count>1?'conflict':a.missing_amount_count>0||a.amount_count===0?'unknown':'consistent';
 return a.status===expected&&(d.cutoff_ms!==null||a.source_count===1);
}
export function validPendingItem(i:PendingItem,account:string,profileId:string):boolean{return !!i&&validPendingPreview(i.receipt?.frozen)&&i.receipt.frozen.draft.account===account&&i.receipt.frozen.draft.profile_id===profileId&&pendingReceiptMatches(i.receipt,i.receipt.frozen)&&validPendingComparison(i.current)&&BigInt(i.current.known_ms)>=BigInt(i.receipt.frozen.reviewed_ms)&&i.current.cutoff_ms===i.receipt.frozen.draft.cutoff_ms&&validPendingAgreement(i.current_agreement,i.receipt.frozen.draft,i.current.known_ms)}
export function validPendingPage(p:PendingPage,account:string,profile:string,before:string|null,cursors:(string|null)[]):boolean{
 return !!p&&Array.isArray(p.rows)&&p.rows.length<=30&&p.rows.every(i=>validPendingItem(i,account,profile))&&new Set(p.rows.map(i=>i.receipt.id)).size===p.rows.length&&(p.next_before===null||p.rows.length===30&&p.next_before===p.rows.at(-1)?.receipt.id&&p.next_before!==before&&!cursors.includes(p.next_before));
}
export function pendingAgreementText(a:PendingAgreement):string{return a.status==='conflict'?`来源声明冲突 · ${a.amount_count} 个不同金额 · ${a.source_count} 条来源；待本人裁决，不自动选权威`:a.status==='unknown'?`来源一致性未知 · 缺金额 ${a.missing_amount_count} 条${a.cutoff_ms===null?' · 业务截止缺失':''}；不补零`:`来源声明一致 · ${a.source_count} 条来源；不证明外部真实性或订单已确认`}
const reasons:Record<string,string>={pending_source_amount_missing:'来源缺少明确申请金额',pending_source_cutoff_missing:'来源缺少业务截止',pending_evidence_incomplete:'订单事实范围不完整',pending_requested_amount_missing:'待确认请求缺少申请金额'};
export function pendingComparisonText(c:PendingComparison):string{const r=c.comparison;return r.status==='matched'?`已匹配 · 本地 ${r.derived}`:r.status==='difference'?`本地 ${r.derived} · 来源 ${r.stated} · 差额（本地减来源）${r.difference}`:`未知 · ${reasons[r.reason]??"比较原因待核对"}；不补零`}
