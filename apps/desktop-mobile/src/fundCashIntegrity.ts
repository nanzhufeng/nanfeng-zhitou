import {sameFundDraft} from './fundDraftReceipt';
import type {CashPreview,Comparison,CashReceipt,CashItem,CashPage} from './FundAccountCash';

const SOURCE='fund-account-settled-cash-v1',ALGORITHM='cash-balance-v1+local-ledger-view-v1';
function record(v:unknown):v is Record<string,unknown>{return typeof v==='object'&&v!==null&&!Array.isArray(v)}
function text(v:unknown):v is string{return typeof v==='string'&&!!v.trim()}
function decimal(v:unknown):v is string{return typeof v==='string'&&/^-?(0|[1-9]\d*)(\.\d+)?$/.test(v)}
function integer(v:unknown):v is string{return typeof v==='string'&&/^(0|[1-9]\d*)$/.test(v)}
function time(v:unknown):v is string{return integer(v)&&Number.isSafeInteger(Number(v))&&Number(v)<=253402300799999}
function fingerprint(v:unknown):v is string{return typeof v==='string'&&/^[a-f0-9]{64}$/.test(v)}
function comparison(v:unknown,amount:string):v is Comparison{
 if(!record(v))return false;
 if(v.status==='unknown')return text(v.reason);
 if(v.status==='matched')return decimal(v.derived);
 return v.status==='difference'&&decimal(v.derived)&&v.stated===amount&&decimal(v.difference);
}
export function checkedCashPreview(value:unknown):CashPreview{
 if(!record(value)||!record(value.draft))throw Error('现金预览未完整返回');
 const d=value.draft;
 if(!text(value.id)||!text(value.owner)||!['profile_id','account_reference','original_id','cash_account','currency','locator','mapping_reason'].every(k=>text(d[k]))||!fingerprint(d.original_sha256)||!decimal(d.amount)||!time(d.cutoff_ms)||d.basis!=='settled_cash'||!time(value.reviewed_ms)||Number(d.cutoff_ms)>Number(value.reviewed_ms)||!integer(value.cash_known_seq)||!integer(value.trade_known_rowid)||!fingerprint(value.ledger_fingerprint)||value.algorithm!==ALGORITHM||!comparison(value.comparison,d.amount))throw Error('现金预览身份、口径、时点或核对结果无效');
 return value as CashPreview;
}
export function cashReceiptMatches(value:unknown,preview:CashPreview):value is CashReceipt{
 try{
  const p=checkedCashPreview(preview);
  if(!record(value)||!record(value.context)||!record(value.evidence))return false;
  const r=value,e=r.evidence as Record<string,unknown>,c=r.context as Record<string,unknown>;
  return r.id===p.id&&c.owner===p.owner&&c.account===p.draft.cash_account&&c.currency===p.draft.currency&&r.amount===p.draft.amount&&r.effective_ms===p.draft.cutoff_ms&&time(r.recorded_ms)&&Number(r.recorded_ms)>=Number(p.reviewed_ms)&&r.confidence==='confirmed'&&e.source===SOURCE&&e.natural_key===p.id&&e.version===SOURCE&&Array.isArray(e.raw)&&e.raw.length>0&&e.raw.every(v=>Number.isInteger(v)&&v>=0&&v<=255)&&sameFundDraft(JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(new Uint8Array(e.raw))),p);
 }catch{return false}
}
export function checkedCashItem(value:unknown,account:string,currency:string):CashItem{
 if(!record(value))throw Error('现金历史记录未完整返回');
 const p=checkedCashPreview(value.frozen);
 if(p.draft.cash_account!==account||p.draft.currency!==currency||!cashReceiptMatches(value.receipt,p)||!comparison(value.current,p.draft.amount)||!fingerprint(value.current_ledger_fingerprint))throw Error('现金历史回执、冻结来源或当前核对结果不一致');
 return value as CashItem;
}
// Validate the whole reply before replacing visible evidence or advancing a cursor.
export function checkedCashPage(value:unknown,account:string,currency:string,previousIds:string[]=[]):CashPage{
 if(!record(value)||!Array.isArray(value.rows)||value.rows.length>30||!(value.next_before===null||text(value.next_before)))throw Error('现金历史分页未完整返回');
 const ids=new Set<string>();
 for(const row of value.rows){const item=checkedCashItem(row,account,currency),id=item.receipt.id;if(ids.has(id)||previousIds.includes(id))throw Error('现金历史分页重复或交叠');ids.add(id)}
 if(value.next_before!==null&&(value.rows.length===0||value.next_before!==(value.rows.at(-1) as CashItem).receipt.id))throw Error('现金历史游标不属于本页末条记录');
 return value as CashPage;
}
