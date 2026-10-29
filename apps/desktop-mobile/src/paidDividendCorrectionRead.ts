import {add, neg, exact, equal, same} from './mixedFactorsRead';

export const DECLARED_CORRECTION_VERSION='frozen-declared-paid-dividend-correction-v2';
export const ADDITIVE_CORRECTION_VERSION='frozen-security-cash-additive-v3-paid-dividend-correction';
export type PaidDividendCorrection={version:string;frozen_id:string;owner:string;from_ms:number;to_ms:number;report_currency:string;cash_event_id:string;cash_at_ms:number;account:string;currency:string;cash_token:string;cash_root:string;source_ref:string;original_paid_token:string;original_net:string;negative_total_scope:string;cumulative_negative_native_amount:string;paid_receipt:unknown;correction_receipt:unknown;cash_record:unknown};
export type CorrectionCash={id:string;account:string;currency:string;at_ms:number;amount:string;source?:string;source_ref?:string;kind:string};
const fail=():never=>{throw Error('分红现金更正与所选冻结的完整来源证明不一致');};
const object=(v:unknown):Record<string,unknown>=>{if(!v||typeof v!=='object'||Array.isArray(v))fail();return v as Record<string,unknown>;};
const array=(v:unknown):unknown[]=>{if(!Array.isArray(v))fail();return v as unknown[];};
const nonempty=(v:unknown):v is string=>typeof v==='string'&&v.length>0;
const ms=(v:unknown):bigint=>{if(typeof v==='number'&&Number.isSafeInteger(v)&&v>=0)return BigInt(v);if(typeof v==='string'&&/^\d+$/.test(v))return BigInt(v);return fail();};
const negative=(v:unknown)=>exact(v).n<0n;
const token=(v:unknown):v is string=>typeof v==='string'&&/^[0-9a-f]{64}$/.test(v);

// Validate against the selected immutable Frozen, never against current live
// history. Amount arithmetic here checks evidence equality, not portfolio return.
export function validatePaidDividendCorrections(selected:unknown,version:string,proofs:PaidDividendCorrection[]|undefined,cash:CorrectionCash[]):void{
 const modern=version===DECLARED_CORRECTION_VERSION||version===ADDITIVE_CORRECTION_VERSION;
 const ps=proofs??[];
 if(!Array.isArray(ps)||(!modern&&ps.length!==0)||cash.some(c=>c.kind==='Interest'&&negative(c.amount)))fail();
 const negativeCash=cash.filter(c=>c.kind==='Dividend'&&negative(c.amount));
 if(!modern){if(negativeCash.length)fail();return;}
 if(!ps.length||ps.length!==negativeCash.length)fail();
 const f=object(selected),r=object(f.report),d=object(r.draft),q=object(d.query),summary=object(q.summary),sources=object(r.sources);
 if(!nonempty(f.owner))fail();
 const flows=array(sources.flows).map(object),choices=array(d.choices).map(object),ids=new Set<string>();
 const totals=new Map<string,ReturnType<typeof exact>>(),originals=new Map<string,unknown>();
 for(const p of ps){
  if(!p||ids.has(p.cash_event_id))fail();ids.add(p.cash_event_id);
  const matched=negativeCash.filter(c=>c.id===p.cash_event_id),fs=flows.filter(flow=>flow.id===p.cash_event_id),cs=choices.filter(choice=>choice.id===p.cash_event_id);
  if(matched.length!==1||fs.length!==1||cs.length!==1)fail();
  const c=matched[0],flow=fs[0],choice=object(cs[0].kind);
  if(p.version!=='frozen-source-bound-paid-dividend-correction-v1'||p.frozen_id!==f.id||p.owner!==f.owner||p.from_ms!==q.from_ms||p.to_ms!==summary.at_ms||p.report_currency!==summary.currency
   ||p.account!==c.account||p.currency!==c.currency||p.cash_at_ms!==c.at_ms||!Number.isSafeInteger(c.at_ms)||c.at_ms<=Number(q.from_ms)||c.at_ms>Number(summary.at_ms)
   ||p.negative_total_scope!=='selected_frozen_period'||!token(p.cash_token)||!token(p.original_paid_token)||p.cash_root!==p.cash_token.slice(0,32)||p.source_ref!==p.cash_token
   ||flow.owner!==p.owner||flow.account!==c.account||flow.currency!==c.currency||flow.at_ms!==c.at_ms||!equal(exact(flow.amount),exact(c.amount))||flow.fixed_external!==false||flow.proof!==p.source_ref
   ||choice.kind!=='within'||choice.category!=='dividend'||choice.not_transfer_confirmed!==true||choice.source_ref!==p.source_ref||c.source_ref!==undefined&&c.source_ref!==p.source_ref
   ||c.source!==undefined&&c.source!==`${p.source_ref}:${flow.source}`)fail();
  let frozenRecord:unknown;try{frozenRecord=JSON.parse(String(flow.source));}catch{fail();}
  if(!same(p.cash_record,frozenRecord))fail();
  const record=object(p.cash_record),event=object(record.event),evidence=object(event.evidence),action=object(event.action),fact=object(action.fact);
  const raw=array(evidence.raw);if(raw.length>4*1024*1024||raw.some(b=>!Number.isInteger(b)||Number(b)<0||Number(b)>255))fail();
  let embedded:unknown;try{embedded=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(new Uint8Array(raw as number[])));}catch{fail();}
  if(!same(p.correction_receipt,embedded))fail();
  const receipt=object(p.correction_receipt),draft=object(receipt.draft),provenance=object(receipt.provenance),mapping=object(draft.mapping),security=object(mapping.security),source=object(provenance.record),money=object(source.money);
  const paid=object(p.paid_receipt),request=object(paid.request),scope=object(request.scope),context=object(scope.context),mode=object(object(draft.cash_mode).correction_of_paid_receipt);
  if(!same(receipt.association,p.paid_receipt)||receipt.token!==p.cash_token||mode.receipt_token!==p.original_paid_token||!same(mapping,provenance.mapping)
   ||paid.dividend_income_confirmed!==true||!nonempty(paid.entitlement_fingerprint)||!nonempty(paid.evidence)||!nonempty(paid.application_id)||!nonempty(paid.cash_root)
   ||context.owner!==p.owner||context.account!==p.account||context.currency!==p.currency||mapping.account!==p.account
   ||scope.catalog!==security.catalog||scope.instrument!==security.instrument||scope.listing!==security.listing||scope.listing_revision!==security.revision
   ||draft.application_id!==paid.application_id||draft.cash_root!==paid.cash_root||draft.financial_values_reviewed!==true
   ||!nonempty(provenance.raw_id)||!token(provenance.raw_sha256)||draft.raw_id!==provenance.raw_id||draft.stable_id!==source.stable_id||!nonempty(source.stable_id)
   ||provenance.kind!=='dividend'||source.source_type!=='Dividends'||!nonempty(source.conid)||source.symbol!==security.symbol||money.currency!==p.currency
   ||!equal(exact(draft.net),exact(c.amount))||!equal(exact(money.amount),exact(c.amount))||!equal(exact(p.original_net),add(exact(draft.gross),neg(exact(draft.tax))))||exact(p.original_net).n<=0n
   ||provenance.effective_ms!==p.cash_at_ms||ms(record.recorded_ms)<ms(p.cash_at_ms)||ms(paid.recorded_ms)>ms(record.recorded_ms)
   ||record.revision!==1||record.root!==p.cash_root||event.id!==p.cash_root||record.root_source!=='ibkr-flex-dividend-receipt-v1'||record.root_key!==`ibkr-flex:${source.stable_id}`
   ||evidence.source!==record.root_source||evidence.version!=='v3-paid-receipt-correction'||evidence.natural_key!==record.root_key||action.kind!=='Record'
   ||fact.currency!==p.currency||!equal(exact(fact.amount),exact(c.amount))||ms(fact.effective_ms)!==ms(p.cash_at_ms)
   ||(receipt.cash_legs!==undefined&&array(receipt.cash_legs).length!==0)||(draft.cash_legs!==undefined&&array(draft.cash_legs).length!==0)||(paid.cash_roots!==undefined&&array(paid.cash_roots).length!==0))fail();
  const original=originals.get(p.original_paid_token);if(original!==undefined&&!same(original,p.paid_receipt))fail();originals.set(p.original_paid_token,p.paid_receipt);
  totals.set(p.original_paid_token,add(totals.get(p.original_paid_token)??exact('0'),exact(c.amount)));
 }
 for(const p of ps){const total=totals.get(p.original_paid_token)!;
  if(!equal(total,exact(p.cumulative_negative_native_amount))||add(total,exact(p.original_net)).n<0n)fail();
 }
}

// The declared-v2 display is a read of frozen converted amounts, not a new FX
// calculation. Positive human declarations retain their original source_ref.
export function validateCorrectionDividendItems(selected:unknown,value:unknown):void{
 const report=object(value);if(report.version!==DECLARED_CORRECTION_VERSION)return;
 if(report.status!=='proven_cash_declarations'||report.issue!=null)fail();
 const f=object(selected),r=object(f.report),d=object(r.draft),q=object(d.query),summary=object(q.summary);
 const flows=array(object(r.sources).flows).map(object),choices=array(d.choices).map(object),items=array(report.items).map(object),ids=new Set<unknown>();
 let total=exact('0');
 const selectedDividends=choices.filter(c=>{const kind=object(c.kind);return kind.kind==='within'&&kind.category==='dividend';});
 if(items.length!==selectedDividends.length)fail();
 for(const item of items){
  if(!nonempty(item.cash_event_id)||ids.has(item.cash_event_id))fail();ids.add(item.cash_event_id);
  const matched=flows.filter(flow=>flow.id===item.cash_event_id),cs=selectedDividends.filter(c=>c.id===item.cash_event_id);
  if(matched.length!==1||cs.length!==1)fail();
  const flow=matched[0],choice=object(cs[0].kind);
  if(flow.owner!==f.owner||flow.account!==item.account||flow.currency!==item.native_currency||flow.at_ms!==item.at_ms||!Number.isSafeInteger(item.at_ms)
   ||Number(item.at_ms)<=Number(q.from_ms)||Number(item.at_ms)>Number(summary.at_ms)||choice.not_transfer_confirmed!==true||!nonempty(choice.source_ref)||choice.source_ref!==item.source_ref
   ||item.report_currency!==summary.currency||!equal(exact(item.native_amount),exact(flow.amount))||!equal(exact(item.amount),exact(flow.converted)))fail();
  total=add(total,exact(item.amount));
 }
 if(!equal(total,exact(report.total)))fail();
}

// Core legitimately emits v3 + issue without serialized proofs or factor
// amounts. Retain that unavailable result; do not grant a proven money claim.
export function validateUnavailablePaidDividendCorrections(selected:unknown,value:unknown):void{
 const report=object(value);if(report.version!==ADDITIVE_CORRECTION_VERSION)return;
 if(!nonempty(report.issue)||['price','dividend','interest','fee','tax','fx','total','payment_in_lieu'].some(k=>report[k]!=null)
  ||report.paid_dividend_corrections!==undefined&&array(report.paid_dividend_corrections).length!==0)fail();
 const f=object(selected),r=object(f.report),q=object(object(r.draft).query),summary=object(q.summary);
 const flows=array(object(r.sources).flows).map(object),choices=array(object(r.draft).choices).map(object);
 for(const cash of array(report.cash).map(object)){
  if(cash.kind==='Interest'&&negative(cash.amount))fail();
  if(cash.kind!=='Dividend'||!negative(cash.amount))continue;
  const fs=flows.filter(flow=>flow.id===cash.id),cs=choices.filter(choice=>choice.id===cash.id);if(fs.length!==1||cs.length!==1)fail();
  const flow=fs[0],choice=object(cs[0].kind);
  if(!nonempty(f.owner)||flow.owner!==f.owner||flow.account!==cash.account||flow.currency!==cash.currency||flow.at_ms!==cash.at_ms||!equal(exact(flow.amount),exact(cash.amount))
   ||Number(cash.at_ms)<=Number(q.from_ms)||Number(cash.at_ms)>Number(summary.at_ms)||flow.fixed_external!==false||flow.proof!==choice.source_ref
   ||choice.kind!=='within'||choice.category!=='dividend'||choice.not_transfer_confirmed!==true||cash.source!==`${choice.source_ref}:${flow.source}`)fail();
 }
}
export function validatePaidCorrectionContributionMoney(selected:unknown,value:unknown):void{
 const report=object(value),f=object(selected);
 if(report.status==='not_available'){if(report.total_money_contribution!=null)fail();return;}
 if(report.status!=='certified')fail();
 const result=object(object(f.report).result);if(result.money_pnl==null)fail();
 const total=exact(report.total_money_contribution);
 const components=array(report.components).map(object).reduce<ReturnType<typeof exact>>((sum,c)=>add(sum,exact(c.money_contribution)),exact('0'));
 if(!equal(total,exact(result.money_pnl))||!equal(components,total))fail();
}
