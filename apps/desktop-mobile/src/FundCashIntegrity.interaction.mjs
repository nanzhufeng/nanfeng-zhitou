import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {cashDraft as d,cashPreview,cashOriginal,cashItem,cashFundView} from './testFixtures/fund-cash-local.mjs';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundPanel}=await loader.ssrLoadModule('/src/FundPanel.tsx');
after(async()=>{await loader.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);await act(async()=>e.click())}
async function mount(extra){const calls=[],c=document.createElement('div');document.body.append(c);const root=createRoot(c);const request=async o=>{
 calls.push(o);
 if(o.action==='fund_view'||o.action==='fund_cancel')return {fund_view:cashFundView};
 if(o.action==='accounts')return {accounts:[{id:d.cash_account,currency:d.currency,label:'本地现金账户'}]};
 if(o.action==='fund_originals')return {fund_originals:{rows:[{id:cashOriginal.id,sha256:cashOriginal.document_sha256,label:'本地现金原件'}],next_offset:null}};
 if(o.action==='fund_original_candidate')return {fund_account_original:cashOriginal};
 return extra(o);
 };await act(async()=>root.render(h(FundPanel,{readonly:false,request})));await change(c,'本地基金账户',d.account_reference);await click(c,'读取现金账户与原件');await change(c,'对应现金账户',d.cash_account);
 return {c,calls,close:async()=>{await act(async()=>root.unmount());c.remove()}};
}
async function fill(c){await change(c,'现金来源原件',cashOriginal.id);await change(c,'来源已结算现金',d.amount);await change(c,'现金业务截止（UTC）',new Date(Number(d.cutoff_ms)).toISOString().slice(0,-1));await change(c,'现金原文定位',d.locator);await change(c,'现金账户对应理由',d.mapping_reason);await click(c,'预览账户现金来源');await act(async()=>c.querySelector('[aria-label="明确核对现金来源"]').click());}
test('cash exact lookup with missing item cannot be mistaken for confirmed absence',async()=>{
 let valid=false;const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_account_cash_prepare')return {fund_account_cash_preview:cashPreview};
  if(o.action==='fund_account_cash_confirm')throw Error('lost reply');
  if(o.action==='fund_account_cash_by_id')return {fund_account_cash_lookup:valid?{complete:true,item:cashItem()}:{complete:true}};
  throw Error(o.action);
 });try{await fill(c);await click(c,'明确确认账户现金来源');await click(c,'核对本次现金来源写入');
  assert.equal(c.querySelector('[aria-label="来源已结算现金"]').disabled,true,'incomplete lookup must keep unresolved protection');
  assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,d.amount);
  valid=true;await click(c,'核对本次现金来源写入');assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,'');assert.equal(calls.filter(o=>o.action==='fund_account_cash_confirm').length,1);
 }finally{await close()}
});
for(const fault of ['duplicate','overlap','wrong-frozen','missing-time','invalid-comparison','invalid-cursor'])test(`cash history ${fault} retains the last valid page and allows a read-only retry`,async()=>{
 let valid=false;const first=cashItem('local-first'),older=cashItem('local-older');
 const {c,calls,close}=await mount(async o=>{
  if(o.action!=='fund_account_cash_page')throw Error(o.action);
  if(!o.before)return {fund_account_cash_page:{rows:[first],next_before:first.receipt.id}};
  let rows=[structuredClone(older)],next_before=null;
  if(!valid){
   if(fault==='duplicate')rows.push(structuredClone(older));
   if(fault==='overlap')rows.push(first);
   if(fault==='wrong-frozen')rows[0].frozen.draft.original_id='foreign-original';
   if(fault==='missing-time')delete rows[0].receipt.recorded_ms;
   if(fault==='invalid-comparison')rows[0].current={status:'matched',derived:123};
   if(fault==='invalid-cursor')next_before='not-last-row';
  }
  return {fund_account_cash_page:{rows,next_before}};
 });try{await click(c,'读取账户现金来源历史');const history=()=>c.querySelector('[aria-label="现金来源历史"]');assert.match(history().textContent,/local-first/);
  await click(c,'读取更早现金来源');assert.match(c.textContent,/现金历史读取失败/,'reject bad page');assert.match(history().textContent,/local-first/,'last valid evidence stays');assert.doesNotMatch(history().textContent,/local-older/);
  valid=true;await click(c,'读取更早现金来源');assert.match(history().textContent,/local-older/);assert.doesNotMatch(history().textContent,/local-first/);await click(c,'返回较新现金来源');assert.match(history().textContent,/local-first/);
  assert.equal(calls.some(o=>/confirm|prepare/.test(o.action)),false);
 }finally{await close()}
});
for(const fault of ['false-item','invalid-current','missing-recorded-time','foreign-receipt'])test(`cash uncertain write rejects ${fault} without losing the original draft`,async()=>{
 let valid=false;const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_account_cash_prepare')return {fund_account_cash_preview:cashPreview};
  if(o.action==='fund_account_cash_confirm')throw Error('lost reply');
  if(o.action==='fund_account_cash_by_id'){
   let item=cashItem();if(!valid){if(fault==='false-item')item=false;if(fault==='invalid-current')delete item.current;if(fault==='missing-recorded-time')delete item.receipt.recorded_ms;if(fault==='foreign-receipt')item.receipt.context.owner='other-owner'}
   return {fund_account_cash_lookup:{complete:true,item}};
  }throw Error(o.action);
 });try{await fill(c);await click(c,'明确确认账户现金来源');await click(c,'核对本次现金来源写入');assert.equal(c.querySelector('[aria-label="来源已结算现金"]').disabled,true);assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,d.amount);
  valid=true;await click(c,'核对本次现金来源写入');assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,'');assert.equal(calls.filter(o=>o.action==='fund_account_cash_confirm').length,1);
 }finally{await close()}
});
test('cash incomplete preview is rejected before it can be reviewed, preserving exact amount',async()=>{
 const {c,calls,close}=await mount(async o=>{if(o.action==='fund_account_cash_prepare'){const p=structuredClone(cashPreview);delete p.owner;return {fund_account_cash_preview:p}}throw Error(o.action)});
 try{await change(c,'现金来源原件',cashOriginal.id);await change(c,'来源已结算现金',d.amount);await change(c,'现金业务截止（UTC）',new Date(Number(d.cutoff_ms)).toISOString().slice(0,-1));await change(c,'现金原文定位',d.locator);await change(c,'现金账户对应理由',d.mapping_reason);await click(c,'预览账户现金来源');
  assert.ok(!c.querySelector('[aria-label="现金来源确认预览"]'),'incomplete preview must not become reviewable');assert.match(c.textContent,/预览失败/);assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,d.amount);assert.equal(calls.some(o=>o.action==='fund_account_cash_confirm'),false);
 }finally{await close()}
});
test('explicit complete absence preserves inputs, revokes review and never retries a cash write',async()=>{
 const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_account_cash_prepare')return {fund_account_cash_preview:cashPreview};
  if(o.action==='fund_account_cash_confirm')throw Error('lost reply');
  if(o.action==='fund_account_cash_by_id')return {fund_account_cash_lookup:{complete:true,item:null}};
  throw Error(o.action);
 });try{await fill(c);await click(c,'明确确认账户现金来源');await click(c,'核对本次现金来源写入');assert.equal(c.querySelector('[aria-label="来源已结算现金"]').disabled,false);assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,d.amount);assert.ok(!c.querySelector('[aria-label="现金来源确认预览"]'));assert.equal(calls.filter(o=>o.action==='fund_account_cash_confirm').length,1);assert.equal(calls.some(o=>o.action==='confirm'||o.action==='preview'),false);
 }finally{await close()}
});
test('exact cash confirmation preserves decimal text and current unknown remains unknown in history',async()=>{
 const {c,calls,close}=await mount(async o=>{
  if(o.action==='fund_account_cash_prepare'){assert.deepEqual(o.draft,d);return {fund_account_cash_preview:cashPreview}}
  if(o.action==='fund_account_cash_confirm'){assert.deepEqual(o.preview,cashPreview);return {fund_account_cash_receipt:cashItem().receipt}}
  if(o.action==='fund_account_cash_page')return {fund_account_cash_page:{rows:[cashItem()],next_before:null}};
  throw Error(o.action);
 });try{await fill(c);assert.match(c.textContent,/9007199254740993\.125/);await click(c,'明确确认账户现金来源');assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,'');await click(c,'读取账户现金来源历史');const h=c.querySelector('[aria-label="现金来源历史"]');assert.match(h.textContent,/9007199254740993\.625/);assert.match(h.textContent,/差额（本地减来源）0\.5/);assert.match(h.querySelector('[aria-label="当前核对"]').textContent,/本地已结算现金未知/);assert.equal(calls.filter(o=>o.action==='fund_account_cash_confirm').length,1);assert.equal(calls.some(o=>o.action==='confirm'),false);
 }finally{await close()}
});
test('cash preview cannot switch the original document owner while retaining the same draft',async()=>{
 const {c,close}=await mount(async o=>{if(o.action==='fund_account_cash_prepare')return {fund_account_cash_preview:{...cashPreview,owner:'other-owner'}};throw Error(o.action)});
 try{await change(c,'现金来源原件',cashOriginal.id);await change(c,'来源已结算现金',d.amount);await change(c,'现金业务截止（UTC）',new Date(Number(d.cutoff_ms)).toISOString().slice(0,-1));await change(c,'现金原文定位',d.locator);await change(c,'现金账户对应理由',d.mapping_reason);await click(c,'预览账户现金来源');assert.ok(!c.querySelector('[aria-label="现金来源确认预览"]'),'foreign owner must not become reviewable');assert.match(c.textContent,/预览失败/);assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,d.amount)}finally{await close()}
});
