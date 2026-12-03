import {sameFundDraft as sameRecord} from './fundDraftReceipt';
import type {DepositView} from './TermDepositPanel';
import type {Snapshot} from './Ledger';

type History='funding_revisions'|'settled_cash_corrections';
const object=(v:unknown):v is Record<string,any>=>v!==null&&typeof v==='object'&&!Array.isArray(v);
const text=(v:unknown)=>typeof v==='string'&&v.length>0;
const evidence=(v:unknown)=>object(v)&&typeof v.source==='string'&&typeof v.natural_key==='string'&&(v.raw===undefined||Array.isArray(v.raw)&&v.raw.every((n:unknown)=>Number.isInteger(n)&&Number(n)>=0&&Number(n)<=255));
const cash=(v:unknown)=>object(v)&&text(v.id)&&text(v.amount)&&text(v.effective_ms);
// Validate before these rows replace the current reading model. Dynamic projection
// values may change with time; the immutable correction record must remain exact.
function deposit(v:unknown):v is DepositView{
 if(!object(v)||!object(v.terms)||!object(v.projection)||!cash(v.funding_cash))return false;
 const t=v.terms;
 if(!['id','principal','opened_ms','maturity_ms','funding_cash_root'].every(k=>text(t[k]))||!evidence(t.evidence))return false;
 if(!['active','matured_awaiting_receipt','closed_matured','closed_early'].includes(v.projection.status))return false;
 if(v.receipt_cash!==null&&!cash(v.receipt_cash))return false;
 if(v.settlement!==null&&(!object(v.settlement)||!['id','settled_ms','interest','tax','penalty','receipt_cash_root'].every(k=>text(v.settlement[k]))||!evidence(v.settlement.evidence)))return false;
 return ['funding_revisions','settled_cash_corrections','maturity_revisions','settlement_revisions'].every(k=>v[k]===undefined||Array.isArray(v[k])&&v[k].every((row:unknown)=>object(row)&&text(row.id)&&evidence(row.evidence)));
}
export function validateTermCorrectionReceipt(preview:{token:string;after:DepositView;cash_after:Snapshot},receipt:unknown,rows:unknown,snapshot:unknown,history:History):void{
 const fail=()=>{throw Error('定存更正确认回执与原令牌、账户或历史不一致；保留本次预览，请按原令牌重新核对。')};
 if(!object(receipt)||typeof receipt.already_confirmed!=='boolean'||!deposit(receipt.view)||!Array.isArray(rows)||!rows.every(deposit))return fail();
 const expected=preview.after[history]?.filter(row=>row.id===preview.token);
 if(expected?.length!==1)return fail();
 const account=preview.cash_after.account;
 const sameAccount=(s:unknown)=>object(s)&&object(s.account)&&s.account.id===account.id&&s.account.currency===account.currency&&object(s.view)&&typeof s.view.cash==='string'&&Array.isArray(s.cash_events)&&Array.isArray(s.reversible_cash_ids);
 if(!sameAccount(receipt.snapshot)||!sameAccount(snapshot))return fail();
 const matches=(view:DepositView)=>{
  if(view.terms.id!==preview.after.terms.id||!sameRecord(view.terms.context,preview.after.terms.context))return false;
  const records=view[history]?.filter(row=>row.id===preview.token);
  return records?.length===1&&sameRecord(records[0],expected[0]);
 };
 const current=rows.filter(row=>row.terms.id===preview.after.terms.id);
 if(!matches(receipt.view)||current.length!==1||!matches(current[0]))return fail();
}
