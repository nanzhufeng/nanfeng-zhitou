import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {settlementAccount as account,settlementDraft as draft,settlementPreview as preview,settlementReceipt as receipt,localSettlementView} from './testFixtures/fund-settlement-local.mjs';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundSettlementPanel}=await loader.ssrLoadModule('/src/FundSettlementPanel.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
const button=(c,text)=>{const b=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(b,text);return b};
async function click(c,text){const b=button(c,text);assert.equal(b.disabled||Boolean(b.closest('fieldset[disabled]')),false,text);await act(async()=>b.click())}
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function mount(extra){const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];const request=async o=>{calls.push(o);if(o.action==='fund_orders_view')return {fund_orders_view:{rows:[]},accounts:[account]};if(o.action==='read')return {accounts:[account]};return extra(o)};await act(async()=>root.render(h(FundSettlementPanel,{readonly:false,request})));await click(c,'读取基金结算与现金');return {c,calls,close:async()=>{await act(async()=>root.unmount());c.remove()}}}
async function prepare(c){await click(c,'选择此结算来源');await change(c,'结算现金账户',account.id);await change(c,'结算核对理由',draft.reason);await click(c,'预览基金现金衔接')}
test('settlement preview freezes competing form changes until cancellation, preserving the original draft',async()=>{
 const {c,close}=await mount(async o=>o.action==='fund_settlement_prepare'?{fund_settlement_preview:preview}:{fund_settlement_view:localSettlementView()});
 try{await prepare(c);const panel=c.querySelector('[aria-label="基金现金衔接方式"]');assert.ok([...panel.querySelectorAll('input,select,button')].every(e=>e.disabled),'existing preview cannot be discarded by a competing edit');assert.equal(button(c,'选择此结算来源').disabled,true);await click(c,'取消基金现金衔接预览');assert.equal(c.querySelector('[aria-label="结算核对理由"]').value,draft.reason);assert.equal(c.querySelector('[aria-label="结算现金账户"]').disabled,false)}finally{await close()}
});
for(const fault of ['foreign-account','changed-draft','changed-raw'])test(`settlement ${fault} preview cannot be offered for confirmation`,async()=>{
 const wrong=structuredClone(preview);if(fault==='foreign-account')wrong.context.account='other';if(fault==='changed-draft')wrong.draft.reason='other';if(fault==='changed-raw')wrong.file.raw=[91,93];
 const {c,close}=await mount(async o=>o.action==='fund_settlement_prepare'?{fund_settlement_preview:wrong}:{fund_settlement_view:localSettlementView()});
 try{await prepare(c);assert.equal(Boolean(c.querySelector('[aria-label="基金现金衔接预览"]')),false);assert.equal(c.querySelector('[aria-label="结算核对理由"]').value,draft.reason);assert.match(c.textContent,/预览.*不一致/)}finally{await close()}
});
for(const fault of ['duplicate-receipt','duplicate-split-index','merge-other-cash','merge-repeated-order'])test(`settlement history ${fault} preserves the last valid evidence`,async()=>{
 let invalid=false;const first=structuredClone(receipt),second=structuredClone(receipt);second.receipt.preview.id='second';second.receipt.preview.file.id='second-file';second.receipt.preview.file.order_id='other-order';
 if(fault==='duplicate-receipt')second.receipt.preview.id=first.receipt.preview.id;
 if(fault==='duplicate-split-index'){const split={part_count:2,part_index:1,total_actual_amount:'196.50',total_fee_amount:'3.50'};first.receipt.preview.file.wire.split=split;second.receipt.preview.file.wire.split={...split};second.receipt.preview.file.order_id=first.receipt.preview.file.order_id}
 if(fault.startsWith('merge')){const merge={allocation_count:2,allocation_index:1,total_actual_amount:'196.50',total_fee_amount:'3.50',cash_source:'local',cash_source_ref:'one-root'};first.receipt.preview.file.wire.merge=merge;second.receipt.preview.file.wire.merge={...merge,allocation_index:2};if(fault==='merge-other-cash')second.receipt.cash_record.event.id='other-cash';else second.receipt.preview.file.order_id=first.receipt.preview.file.order_id}
 const {c,close}=await mount(async()=>({fund_settlement_view:localSettlementView(invalid?[first,second]:[])}));
 try{invalid=true;await click(c,'读取基金结算与现金');assert.equal(c.querySelectorAll('[aria-label^="结算回执 "]').length,0,'invalid history cannot replace known valid history');assert.match(c.textContent,/结算历史.*不一致/);assert.doesNotMatch(c.textContent,/分笔已齐全|分配已齐全/)}finally{await close()}
});
test('settlement same-turn duplicate save cannot submit twice or replace history with an unrelated frozen receipt',async()=>{
 let attempted=false;const wrong=structuredClone(receipt);wrong.receipt.preview.draft.reason='其他冻结理由';
 const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_settlement_prepare')return {fund_settlement_preview:preview};
  if(o.action==='fund_settlement_finish'){attempted=true;throw Error('local lost reply')}
  return {fund_settlement_view:localSettlementView(attempted?[wrong]:[])};
 });
 try{
  await prepare(c);await act(async()=>c.querySelector('[aria-label="基金现金衔接预览"] input[type=checkbox]').click());
  const save=button(c,'明确保存基金现金衔接');await act(async()=>{save.click();save.click()});
  assert.equal(calls.filter(o=>o.action==='fund_settlement_finish').length,1,'exact save token must not be sent twice');
  await click(c,'按原令牌核对结算回执');assert.equal(c.querySelectorAll('[aria-label^="结算回执 "]').length,0,'mismatched frozen result cannot replace last valid history');
  assert.equal(c.querySelector('fieldset').disabled,true);assert.equal(c.querySelector('[aria-label="结算核对理由"]').value,draft.reason);
 }finally{await close()}
});
for(const fault of ['lost-reply','missing-view','published-conflict'])test(`settlement cancellation ${fault} retains its draft and blocks stale confirmation until reread`,async()=>{
 const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_settlement_prepare')return {fund_settlement_preview:preview};
  if(o.action==='fund_settlement_finish'){
   if(fault==='lost-reply')throw Error('local cancellation reply lost');
   return fault==='missing-view'?{}:{fund_settlement_view:localSettlementView([receipt])};
  }
  return {fund_settlement_view:localSettlementView()};
 });
 try{
  await prepare(c);await click(c,'取消基金现金衔接预览');
  assert.equal(Boolean(c.querySelector('[aria-label="基金现金衔接预览"]')),true,'unconfirmed cancellation must retain the precise preview');
  assert.equal(c.querySelector('fieldset').disabled,true,'old token cannot be published or cancelled again while outcome is uncertain');
  assert.equal(c.querySelector('[aria-label="结算核对理由"]').value,draft.reason);
  await click(c,'按原令牌核对结算回执');
  assert.equal(Boolean(c.querySelector('[aria-label="基金现金衔接预览"]')),false);assert.equal(c.querySelector('[aria-label="结算核对理由"]').value,draft.reason);
  assert.equal(calls.filter(o=>o.action==='fund_settlement_finish').length,1);
 }finally{await close()}
});
