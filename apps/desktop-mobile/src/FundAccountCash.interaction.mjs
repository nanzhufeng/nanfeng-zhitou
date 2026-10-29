import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act,useState}=await import('react'),{createRoot}=await import('react-dom/client');
const loader=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundPanel}=await loader.ssrLoadModule('/src/FundPanel.tsx');
const {Ledger}=await loader.ssrLoadModule('/src/Ledger.tsx');
const native=JSON.parse(readFileSync('../../.runtime/g09-account-cash-native.json','utf8'));
after(async()=>{await loader.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false);await act(async()=>e.click())}
async function mount(request,props={}){const c=document.createElement('div');document.body.append(c);const root=createRoot(c);await act(async()=>root.render(h(FundPanel,{readonly:false,request,...props})));return {c,close:async()=>{await act(async()=>root.unmount());c.remove()}}}
function sourceRequest(extra){const d=native.preview.draft,view=fixture();return async o=>{
 if(o.action==='fund_view'||o.action==='fund_cancel')return {fund_view:view};
 if(o.action==='accounts')return {accounts:[{id:d.cash_account,currency:d.currency,label:'synthetic cash'}]};
 if(o.action==='fund_originals')return {fund_originals:{rows:[{id:native.original.id,sha256:native.original.document_sha256,label:'cash-native.txt'}],next_offset:null}};
 if(o.action==='fund_original_candidate')return {fund_account_original:native.original};
 return extra(o);
}}
async function fill(c){const d=native.preview.draft;await change(c,'本地基金账户',d.account_reference);await click(c,'读取现金账户与原件');await change(c,'现金来源原件',native.original.id);await change(c,'对应现金账户',d.cash_account);await change(c,'来源已结算现金',d.amount);await change(c,'现金业务截止（UTC）',new Date(Number(d.cutoff_ms)).toISOString().slice(0,-1));await change(c,'现金原文定位',d.locator);await change(c,'现金账户对应理由',d.mapping_reason)}
function fixture(){const d=native.preview.draft;return {accounts:[{account:{id:d.account_reference,platform:'southern',label:'synthetic source',created_ms:1},profile:{id:d.profile_id,account_reference:d.account_reference,capabilities:['manual_confirmation'],enabled:true,recorded_ms:1,source_summary:'synthetic'}}],platforms:[],files:[]}}
test('normal FundPanel cash review uses Native DTO, revokes review, and reconciles lost confirmation by exact ID',async()=>{
 const calls=[];let lost=false,look='incomplete';const view=fixture(),d=native.preview.draft;
 const request=async o=>{calls.push(o);switch(o.action){
  case 'fund_view':case 'fund_cancel':return {fund_view:view};
  case 'accounts':return {accounts:[{id:d.cash_account,currency:d.currency,label:'synthetic cash'}]};
  case 'fund_originals':return {fund_originals:{rows:[{id:native.original.id,sha256:native.original.document_sha256,label:'cash-native.txt'}],next_offset:null}};
  case 'fund_original_candidate':return {fund_account_original:native.original};
  case 'fund_account_cash_prepare':return {fund_account_cash_preview:native.preview};
  case 'fund_account_cash_confirm':lost=true;throw Error('response lost after commit');
  case 'fund_account_cash_by_id':return {fund_account_cash_lookup:look==='incomplete'?{item:null}:look==='wrong'?{complete:true,item:{...native.page.rows[0],frozen:{...native.preview,id:'wrong'}}}:{complete:true,item:native.page.rows[0]}};
  case 'fund_account_cash_page':return {fund_account_cash_page:native.page};
  default:throw Error('unexpected '+o.action);
 }};
 const {c,close}=await mount(request);try{
  await change(c,'本地基金账户',d.account_reference);
  assert.ok(c.querySelector('[aria-label="账户原件现金审阅"]'),'normal parent must expose low-frequency cash review');
  await click(c,'读取现金账户与原件');await change(c,'现金来源原件',native.original.id);
  await change(c,'对应现金账户',d.cash_account);await change(c,'来源已结算现金',d.amount);
  await change(c,'现金业务截止（UTC）',new Date(Number(d.cutoff_ms)).toISOString().slice(0,-1));
  await change(c,'现金原文定位',d.locator);await change(c,'现金账户对应理由',d.mapping_reason);
  await click(c,'预览账户现金来源');assert.match(c.textContent,/差额（本地减来源）0.5/);
  const check=c.querySelector('[aria-label="明确核对现金来源"]');await act(async()=>check.click());
  await change(c,'来源已结算现金','998');assert.equal(c.querySelector('[aria-label="现金来源确认预览"]'),null);
  await change(c,'来源已结算现金',d.amount);await click(c,'预览账户现金来源');assert.equal(c.querySelector('[aria-label="明确核对现金来源"]').checked,false);await act(async()=>c.querySelector('[aria-label="明确核对现金来源"]').click());
  await click(c,'明确确认账户现金来源');assert.ok(lost);assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,d.amount);
  await click(c,'核对本次现金来源写入');assert.match(c.textContent,/继续锁定/);
  look='wrong';await click(c,'核对本次现金来源写入');assert.match(c.textContent,/继续锁定/);
  look='exact';await click(c,'核对本次现金来源写入');assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,'');
  assert.equal(calls.filter(o=>o.action==='fund_account_cash_confirm').length,1);
  assert.equal(calls.filter(o=>o.action==='fund_account_cash_by_id').length,3);
  assert.match(c.textContent,/当时账本指纹/);assert.match(c.textContent,/当前账本指纹/);
  assert.equal(calls.filter(o=>o.action==='confirm').length,0,'source confirmation must not post cash');
 }finally{await close()}
});
test('prepare failure preserves input, successful confirmation clears only cash form, and independent cash review has no automatic posting',async()=>{
 let fail=true,posted=0,navigated;const request=sourceRequest(async o=>{
  if(o.action==='fund_account_cash_prepare'){if(fail)throw Error('configuration changed');return {fund_account_cash_preview:native.preview}}
  if(o.action==='fund_account_cash_confirm'){posted++;return {fund_account_cash_receipt:native.receipt}}
  throw Error('unexpected '+o.action);
 });const {c,close}=await mount(request,{onReviewCash:a=>navigated=a});try{
  await fill(c);await click(c,'预览账户现金来源');assert.match(c.textContent,/预览失败，输入保留/);assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,native.preview.draft.amount);
  await change(c,'本地基金账户','new');assert.ok(c.querySelector('[aria-label="基金草稿替换确认"]'));await click(c,'继续编辑当前基金草稿');assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,native.preview.draft.amount);
  fail=false;await click(c,'预览账户现金来源');await act(async()=>c.querySelector('[aria-label="明确核对现金来源"]').click());await click(c,'明确确认账户现金来源');
  assert.equal(posted,1);assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,'');assert.equal(c.querySelector('[aria-label="现金原文定位"]').value,'');
  await click(c,'进入既有现金事实审阅');assert.equal(navigated,native.preview.draft.cash_account);assert.equal(posted,1);
 }finally{await close()}
});
test('complete exact absence unlocks without retry or losing input',async()=>{
 let writes=0;const request=sourceRequest(async o=>{
  if(o.action==='fund_account_cash_prepare')return {fund_account_cash_preview:native.preview};
  if(o.action==='fund_account_cash_confirm'){writes++;throw Error('unknown')}
  if(o.action==='fund_account_cash_by_id')return {fund_account_cash_lookup:{complete:true,item:null}};
  throw Error('unexpected '+o.action);
 });const {c,close}=await mount(request);try{
  await fill(c);await click(c,'预览账户现金来源');await act(async()=>c.querySelector('[aria-label="明确核对现金来源"]').click());await click(c,'明确确认账户现金来源');
  assert.equal(c.querySelector('[aria-label="本地基金账户"]').disabled,true);
  await click(c,'核对本次现金来源写入');assert.equal(writes,1);assert.equal(c.querySelector('[aria-label="来源已结算现金"]').value,native.preview.draft.amount);assert.equal(c.querySelector('[aria-label="现金来源确认预览"]'),null);assert.equal(c.querySelector('[aria-label="本地基金账户"]').disabled,false);
 }finally{await close()}
});
test('readonly normal parent reads cursor history and exposes no cash writes',async()=>{
 const calls=[];const request=sourceRequest(async o=>{calls.push(o);if(o.action==='fund_account_cash_page')return {fund_account_cash_page:o.before?{rows:[],next_before:null}:{...native.page,next_before:native.receipt.id}};throw Error('unexpected '+o.action)});
 const {c,close}=await mount(request,{readonly:true});try{
  await click(c,'读取现金账户与原件');await change(c,'对应现金账户',native.preview.draft.cash_account);await click(c,'读取账户现金来源历史');await click(c,'读取更早现金来源');assert.equal(calls.at(-1).before,native.receipt.id);await click(c,'返回较新现金来源');assert.equal(calls.at(-1).before,null);
  assert.equal(c.querySelector('[aria-label="来源已结算现金"]'),null);assert.equal(calls.some(o=>o.action==='fund_account_cash_confirm'||o.action==='fund_account_cash_prepare'),false);
 }finally{await close()}
});
test('normal Ledger parent opens the existing independent cash form for the precise account without filling a difference',async()=>{
 assert.ok(native.finance?.snapshot,'actual Native ledger DTO required');
 const calls=[],c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const request=sourceRequest(async()=>({}));
 const transport=async o=>{calls.push(o);return {...structuredClone(native.finance),snapshot:o.action==='read'?structuredClone(native.finance.snapshot):null,...await request(o)}};
 let page='funds';function App(){const [active,setActive]=useState('funds');return h(Ledger,{identity:'synthetic current owner',identityOwner:native.preview.owner,page:active,transport,onNavigate:p=>{page=p;setActive(p)}})}
 try{
  await act(async()=>root.render(h(App)));await click(c,'对账');await change(c,'本地基金账户',native.preview.draft.account_reference);await click(c,'读取现金账户与原件');await change(c,'对应现金账户',native.preview.draft.cash_account);
  await click(c,'进入既有现金事实审阅');assert.equal(page,'holdings');assert.equal(c.querySelector('[aria-label="当前账户"]').value,native.preview.draft.cash_account);assert.equal(c.querySelector('[aria-label="事件类型"]').value,'cash');
  const form=c.querySelector('form');assert.ok(form);assert.equal([...form.querySelectorAll('label')].find(l=>l.textContent.includes('来源依据')).querySelector('input').value,'');
  assert.equal(form.querySelector('input[inputmode="decimal"]').value,'');
  assert.equal([...form.querySelectorAll('input')].filter(i=>i.value==='0.5'||i.value==='-0.5').length,0);
  assert.equal(calls.some(o=>o.action==='preview'||o.action==='confirm'),false);
 }finally{await act(async()=>root.unmount());c.remove()}
});
