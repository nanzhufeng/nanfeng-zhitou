import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual={},inputs={};
for(const line of readFileSync(new URL('../../../.runtime/g18-normal-native-01.log',import.meta.url),'utf8').split(/\r?\n/)){
 for(const [marker,target] of [['G18_MATURED_WIRE_',actual],['G18_MATURED_INPUT_',inputs]])if(line.includes(marker)){
  const raw=line.split(marker)[1],at=raw.indexOf('=');assert.equal(Object.hasOwn(target,raw.slice(0,at)),false);target[raw.slice(0,at)]=JSON.parse(raw.slice(at+1));
 }
}
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {TermDepositPanel}=await server.ssrLoadModule('/src/TermDepositPanel.tsx');
const {FrozenContribution}=await server.ssrLoadModule('/src/FrozenContribution.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
function button(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);return b}
async function click(c,text){const b=button(c,text);assert.equal(b.disabled,false,text);await act(async()=>b.click())}
async function set(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`)??[...c.querySelectorAll('label')].find(e=>e.textContent.startsWith(label))?.querySelector('input,select');assert.ok(el,label);await act(async()=>{Object.getOwnPropertyDescriptor(el.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(el,value);el.dispatchEvent(new Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function confirm(c,text){const box=c.querySelector('input[type=checkbox]');assert.ok(box);assert.equal(box.checked,false);assert.equal(button(c,text).disabled,true);await act(async()=>box.click());await click(c,text)}
const date=ms=>new Date(ms).toISOString().slice(0,19);
const utf8=e=>new TextDecoder().decode(Uint8Array.from(e.raw));
function history(c,row){
 for(const v of [row.terms.id,row.funding_cash.id,row.receipt_cash?.id,utf8(row.terms.evidence),utf8(row.settlement.evidence)])assert.ok(c.textContent.includes(v),v);
 for(const r of row.settled_cash_corrections){for(const v of [r.id,r.previous_funding_cash_root,r.funding_cash_root,r.previous_receipt_cash_root,r.receipt_cash_root,utf8(r.evidence)])assert.ok(c.textContent.includes(v),v);for(const ms of [r.previous_opened_ms,r.opened_ms,r.previous_settled_ms,r.settled_ms,r.recorded_ms])assert.ok(c.textContent.includes(new Date(Number(ms)).toISOString().replace('T',' ').replace('Z','')+' UTC'))}
}
test('normal term form binds actual JSON inputs, independent confirmations, both archived sources and readonly history',async()=>{
 const account=actual.funded_read.snapshot.account,host=document.createElement('div');document.body.append(host);let root=createRoot(host);
 let stage='funded_read',readonly=false;const calls=[],errors=[];
 const request=async op=>{calls.push(op);try{
  if(op.action==='term_deposit_read'){assert.deepEqual(op,{action:'term_deposit_read',account:account.id});return actual[stage]}
  assert.equal(readonly,false);const next={term_deposit_open:'opened',term_deposit_settle:'settled',term_deposit_imported_settlement_correction_preview:'correction_preview',term_deposit_imported_settlement_correction_confirm:'corrected'}[op.action];assert.ok(next,op.action);assert.deepEqual(op,inputs[next]);if(next!=='correction_preview')stage=next;return actual[next];
 }catch(e){errors.push(e);throw e}};
 try{
  await act(async()=>root.render(h(TermDepositPanel,{account,readonly:false,request})));
  let c=[...host.querySelectorAll('details')].find(d=>d.querySelector('summary')?.textContent==='登记定期存款');assert.ok(c,'open form');
  await set(c,'已有现金支出',inputs.opened.funding_cash_root);await set(c,'合同到期日（UTC 日期时间）',date(inputs.opened.maturity_ms));await set(c,'存款凭证或来源依据',inputs.opened.evidence);await confirm(c,'确认登记');
  assert.equal(stage,'opened');assert.ok(host.textContent.includes(actual.opened.term_deposits[0].terms.id));
  stage='before_settle_read';await act(async()=>root.unmount());root=createRoot(host);await act(async()=>root.render(h(TermDepositPanel,{account,readonly:false,request})));
  c=host.querySelector('[aria-label="核对到期或提前支取"]');await set(c,'待结清存款',inputs.settled.deposit_id);await set(c,'结清类型','matured');await set(c,'已有现金入账',inputs.settled.receipt_cash_root);
  await set(c,'实际利息','3');await set(c,'税额','1');await set(c,'提前支取扣费','0');await set(c,'结清凭证或来源依据',inputs.settled.evidence);await confirm(c,'确认结清');
  assert.equal(stage,'settled');
  c=host.querySelector('[aria-label="更正已结清定存导入现金来源"]');const d=inputs.correction_preview.draft;
  await set(c,'待更正含导入根定存',d.base.deposit_id);await set(c,'含导入根更正本金',d.base.principal);await set(c,'含导入根更正开户时间',date(d.base.opened_ms));await set(c,'含导入根更正结清时间',date(d.base.settled_ms));
  await set(c,'含导入根开户排序',String(d.base.funding_order));await set(c,'含导入根到账排序',String(d.base.receipt_order));
  for(const [label,s] of [['开户',d.funding_source],['到账',d.receipt_source]]){await set(c,`已结清替代${label}文件 ID`,s.file_id);await set(c,`已结清替代${label}原文行`,String(s.source_line));await set(c,`已结清替代${label}偏移`,String(s.offset_minutes));await set(c,`已结清替代${label}映射依据`,s.mapping_evidence)}
  await set(c,'已结清导入纠错依据',d.base.evidence);await click(c,'预览已结清导入来源两端更正');
  const preview=actual.correction_preview.term_imported_settlement_correction_preview;
  for(const s of [preview.original_funding_source,preview.funding_source,preview.original_receipt_source,preview.receipt_source])for(const v of [s.file_id,s.raw_sha256,String(s.source_line),s.source_account,s.settlement_date,s.amount])assert.ok(c.textContent.includes(v),v);
  assert.equal(stage,'settled');await confirm(c.querySelector('[aria-label="已结清导入来源两端纠错预览"]'),'确认已结清导入来源更正');assert.equal(stage,'corrected');history(host,actual.corrected.term_deposits[0]);
  assert.deepEqual(calls.filter(x=>x.action!=='term_deposit_read'),[inputs.opened,inputs.settled,inputs.correction_preview,inputs.corrected]);assert.deepEqual(errors,[]);
  readonly=true;for(const s of ['reopened','readonly','readonly_reopened']){stage=s;await act(async()=>root.unmount());root=createRoot(host);await act(async()=>root.render(h(TermDepositPanel,{account,readonly:true,request})));history(host,actual.corrected.term_deposits[0]);assert.equal(host.querySelector('input,select'),null);assert.deepEqual(actual[s].term_deposits,actual.corrected.term_deposits)}
  assert.deepEqual(errors,[]);
 }finally{await act(async()=>root.unmount());host.remove()}
});
test('normal frozen contribution shows actual term endpoint sources and full corrections across recovered reads',async()=>{
 const frozen=actual.return_frozen.portfolio_return_frozen,host=document.createElement('div');document.body.append(host);let root=createRoot(host);
 try{for(const stage of ['return_contribution','reopened_return_contribution','readonly_return_contribution','readonly_reopened_return_contribution']){
  const calls=[];await act(async()=>root.render(h(FrozenContribution,{source:frozen,request:async op=>{calls.push(op);assert.deepEqual(op,{action:'portfolio_return_contribution',id:frozen.id});return actual[stage]}})));
  const b=[...host.querySelectorAll('button')].find(b=>b.textContent.includes('金额贡献'));assert.ok(b);await act(async()=>b.click());assert.equal(calls.length,1);
  const c=host.querySelector('[aria-label="冻结一般混合因素"]');assert.ok(c);assert.match(c.textContent,/毛利息 3；费用 0；税款 -1；汇率 0；合计 2 USD/);history(c,actual.corrected.term_deposits[0]);
  for(const raw of actual[stage].portfolio_return_contribution.general_mixed_factors.term_sources){const t=JSON.parse(raw);assert.ok(c.textContent.includes(t.account));assert.ok(c.textContent.includes(new Date(t.at_ms).toISOString()))}
  await act(async()=>root.unmount());root=createRoot(host);
 }}finally{await act(async()=>root.unmount());host.remove()}
});
