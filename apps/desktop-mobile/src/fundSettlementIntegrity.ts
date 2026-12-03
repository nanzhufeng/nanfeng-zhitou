import {sameFundDraft} from './fundDraftReceipt';
import type {SettlementPreview,SettlementView} from './FundSettlementPanel';

const object=(v:unknown):v is Record<string,unknown>=>Boolean(v)&&typeof v==='object'&&!Array.isArray(v);
const text=(v:unknown):v is string=>typeof v==='string'&&v.length>0;
const bytes=(v:unknown)=>Array.isArray(v)&&v.length<=16384&&v.every(n=>Number.isInteger(n)&&n>=0&&n<=255);
const decimal=(v:unknown)=>typeof v==='string'&&/^-?\d+(?:\.\d+)?$/.test(v);
function validPreview(v:unknown):v is SettlementPreview{
 if(!object(v)||!text(v.id)||!object(v.file)||!text(v.file.id)||!text(v.file.order_id)||!text(v.file.name)||!bytes(v.file.raw)||!object(v.context)||!text(v.context.account)||!text(v.context.currency)||!object(v.draft)||!object(v.draft.choice)||!text(v.draft.reason)||!object(v.amounts))return false;
 const a=v.amounts,c=v.draft.choice;
 return (c.mode==='create'&&Number.isInteger(c.business_order)&&Number(c.business_order)>=0&&text(c.order_domain)||c.mode==='link'&&text(c.cash_event_id))&&
  ['confirmed_amount','actual_amount','cash_amount','difference_from_confirmation'].every(k=>decimal(a[k]))&&
  ['fee_amount','unexplained_difference'].every(k=>a[k]===null||decimal(a[k]))&&
  ['settlement_ms','confirmation_ms'].every(k=>Number.isSafeInteger(a[k]))&&Number.isSafeInteger(v.prepared_ms);
}
function consistentLegs<T extends Record<string,unknown>>(rows:SettlementView['receipts'],leg:(r:SettlementView['receipts'][number])=>T|null|undefined,index:string,count:string,extra:()=>boolean){
 const first=leg(rows[0]);if(!first)return false;
 const total=first[count],seen=new Set<unknown>();
 return Number.isSafeInteger(total)&&Number(total)>0&&rows.length<=Number(total)&&rows.every(row=>{
  const current=leg(row);if(!current||!Number.isSafeInteger(current[index])||Number(current[index])<1||Number(current[index])>Number(total)||seen.has(current[index]))return false;
  seen.add(current[index]);
  const {[index]:_first,...basis}=first,{[index]:_current,...other}=current;
  return sameFundDraft(basis,other);
 })&&extra();
}
/** Checks evidence topology only; money arithmetic remains owned by storage. */
export function checkedFundSettlementHistory(value:unknown):SettlementView{
 const bad=()=>new Error('结算历史内容或分笔、合并现金关联不一致，保留原有效历史。');
 if(!object(value)||!Array.isArray(value.files)||!Array.isArray(value.receipts))throw bad();
 const fileIds=new Set<string>(),receiptIds=new Set<string>();
 for(const f of value.files){if(!object(f)||!text(f.id)||fileIds.has(f.id)||!text(f.order_id)||!text(f.name)||!bytes(f.raw)||!Array.isArray(f.issues)||!f.issues.every(i=>typeof i==='string'))throw bad();fileIds.add(f.id)}
 for(const r of value.receipts){
  if(!object(r)||!object(r.receipt)||!validPreview(r.receipt.preview)||!object(r.receipt.cash_record)||!object(r.receipt.cash_record.event)||!text(r.receipt.cash_record.event.id)||!Number.isSafeInteger(r.receipt.recorded_ms)||!text(r.cash_status))throw bad();
  if(receiptIds.has(r.receipt.preview.id))throw bad();receiptIds.add(r.receipt.preview.id);
 }
 const history=value as SettlementView;
 const byOrder=new Map<string,SettlementView['receipts']>(),byMerge=new Map<string,SettlementView['receipts']>();
 for(const r of history.receipts){
  const f=r.receipt.preview.file;byOrder.set(f.order_id,[...(byOrder.get(f.order_id)??[]),r]);
  const m=f.wire?.merge;if(m){if(!text(m.cash_source)||!text(m.cash_source_ref))throw bad();const key=JSON.stringify([m.cash_source,m.cash_source_ref]);byMerge.set(key,[...(byMerge.get(key)??[]),r])}
 }
 for(const rows of byOrder.values())if(rows.some(r=>r.receipt.preview.file.wire?.split)&&!consistentLegs(rows,r=>r.receipt.preview.file.wire?.split,'part_index','part_count',()=>{
  const first=rows[0].receipt.preview;return rows.every(r=>sameFundDraft(r.receipt.preview.context,first.context));
 }))throw bad();
 for(const rows of byMerge.values())if(!consistentLegs(rows,r=>r.receipt.preview.file.wire?.merge,'allocation_index','allocation_count',()=>{
  const first=rows[0].receipt;return new Set(rows.map(r=>r.receipt.preview.file.order_id)).size===rows.length&&rows.every(r=>r.receipt.cash_record.event.id===first.cash_record.event.id&&sameFundDraft(r.receipt.preview.context,first.preview.context));
 }))throw bad();
 return history;
}
export function checkedFundSettlementPreview(value:unknown,draft:unknown,history:SettlementView|null):SettlementPreview{
 if(!validPreview(value)||!object(draft)||!sameFundDraft(value.draft,draft)||value.file.id!==draft.file_id||value.context.account!==draft.cash_account||value.context.currency!==value.file.wire?.currency||!text(value.owner)||value.owner!==value.file.owner||value.context.owner!==value.owner||!history||history.files.filter(f=>f.id===value.file.id&&sameFundDraft(f,value.file)).length!==1)throw new Error('结算预览与当前账户、草稿或原文不一致，请保留输入重新核对。');
 return value;
}
