import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/valuation-contract.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
function visible(e){if(e.closest('[hidden]'))return false;for(let p=e.parentElement;p;p=p.parentElement)if(p.tagName==='DETAILS'&&!p.open&&!p.querySelector('summary')?.contains(e))return false;return true;}
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);assert.equal(visible(e),true,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,10));});}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>visible(b)&&b.textContent.replaceAll('›','').trim()===text);assert.ok(b,text+' visible: '+JSON.stringify([...c.querySelectorAll('button')].filter(visible).slice(0,25).map(e=>e.textContent)));assert.equal(b.disabled,false);b.focus();await act(async()=>{b.click();await new Promise(r=>setTimeout(r,10));});}
async function openCandidate(c){const id=actual.preview.valuation_preview.publication.frozen_candidate.id;const details=[...c.querySelectorAll('[data-valuation-candidate]')].find(e=>e.dataset.valuationCandidate===id);assert.ok(details);assert.equal(visible(details.querySelector('summary')),true);if(!details.open)await act(async()=>details.querySelector('summary').click());assert.equal(details.open,true);}
test('ordinary valuation uses exact Native research, retains mismatched cancellation and freezes/reopens without private requests',async()=>{
 const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host),finished=false,writes=0,cancels=0,badCancel=true;const calls=[];
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');const op=args.request.operation;calls.push(op.action);
  if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};
  if(op.action==='valuation_view')return finished?actual.reopened:actual.canceled;
  if(op.action==='valuation_prepare')return actual.preview;
  if(op.action==='valuation_finish'){
   assert.equal(op.token,actual.preview.valuation_preview.token);
   if(!op.publish){cancels++;return {valuation_cancelled_token:badCancel?'wrong':op.token};}
   assert.equal(op.confirmed,true);finished=true;writes++;return actual.published;
  }
  throw Error('Unexpected public request '+op.action);
 }};
 const render=()=>act(async()=>{root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],mode:'valuation',onDraftChange:()=>{},onWatchlist:()=>{}}));await new Promise(r=>setTimeout(r,30));});
 try{
  await render();await click(host,'切换公司');await change(host,'估值证券',actual.canceled.valuation_view.scope.entity);await click(host,'读取估值与机会');await click(host,'编辑假设');
  assert.ok(host.querySelector('[aria-label="人工估值候选表单"]'));assert.equal(host.querySelector('[aria-label="冻结组合来源"]'),null);
  assert.equal(host.querySelector('[aria-label="估值输入 JSON"]'),null);
  await click(host,'返回估值概览');await click(host,'确认版本');await change(host,'当前估值版本','candidate:'+actual.preview.valuation_preview.publication.frozen_candidate.id);await change(host,'估值发布理由','本人核对合成 EPS 与明确证据');await openCandidate(host);await click(host,'预览人工估值发布');
  await click(host,'取消估值发布');assert.ok(host.querySelector('[aria-label="估值发布预览"]'));assert.match(host.textContent,/取消回执未精确匹配/);assert.equal(writes,0);
  badCancel=false;await click(host,'取消估值发布');assert.equal(host.querySelector('[aria-label="估值发布预览"]'),null);assert.equal(cancels,2);
  await click(host,'预览人工估值发布');await act(async()=>host.querySelector('[aria-label="确认人工估值发布"]').click());await click(host,'确认发布估值版本');
  assert.equal(writes,1);assert.match(host.textContent,/保存结果已精确重读/);assert.match(host.textContent,/正式估值 v1/);
  await act(async()=>root.unmount());root=createRoot(host);await render();await click(host,'切换公司');await change(host,'估值证券',actual.canceled.valuation_view.scope.entity);await click(host,'读取估值与机会');
  assert.match(host.textContent,/正式估值 v1/);assert.equal(writes,1);assert.ok(!calls.some(a=>/identity|summary|portfolio/.test(a)));
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
test('an unknown ordinary publication reaches the real window-close guard and returns to its receipt',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let closeRequested,rejectFinish,unknown=false,prevented=false;
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='ordinary_backup_action'){assert.deepEqual(args.request,{action:'status',namespace:'guest'});return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:[],source_blocked:false};}
  if(command==='build_capabilities')return {platform:'android',assetAccess:true};
  if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');const op=args.request.operation;
  if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[{id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'}]};
  if(op.action==='valuation_view'){if(unknown)throw Error('Uncertain read transport');return actual.canceled;}
  if(op.action==='valuation_prepare')return actual.preview;
  if(op.action==='valuation_finish'){return await new Promise((resolve,reject)=>{rejectFinish=()=>{unknown=true;reject(Error('Confirmation response lost'));};});}
  throw Error('Unexpected ordinary action '+op.action);
 }};
 const props={guest:true,profile:{username:'guest',email:'',device_id:'',verified_ms:0},busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){},onRevoke(){},sample:'',onSampleChange(){},onSaveSample(){},sampleEnabled:false,windowLifecycle:{onCloseRequested:async callback=>{closeRequested=callback;return()=>{};},destroy:async()=>{throw Error('Must not destroy unknown save');}}};
 try{
  await act(async()=>{root.render(h(InvestmentWorkspace,props));await new Promise(r=>setTimeout(r,30));});
  await act(async()=>{host.querySelector('.mobile-bottom-nav [aria-label="研究"]').click();});await click(host,'估值');
  const panel=host.querySelector('[aria-label="普通本地估值"]');await click(panel,'切换公司');await change(panel,'估值证券',actual.canceled.valuation_view.scope.entity);await click(panel,'读取估值与机会');await click(panel,'确认版本');await change(panel,'当前估值版本','candidate:'+actual.preview.valuation_preview.publication.frozen_candidate.id);await change(panel,'估值发布理由','核对普通合成版本');await openCandidate(panel);await click(panel,'预览人工估值发布');
  await act(async()=>panel.querySelector('[aria-label="确认人工估值发布"]').click());await click(panel,'确认发布估值版本');
  assert.equal(typeof rejectFinish,'function');
  await act(async()=>closeRequested({preventDefault(){prevented=true;}}));assert.equal(prevented,true);
  assert.ok([...host.querySelectorAll('button')].some(b=>visible(b)&&b.textContent==='返回核对回执'),'pending write must already reach receipt guard');
  await click(host,'返回核对回执');await act(async()=>{rejectFinish();await new Promise(r=>setTimeout(r,15));});
  assert.match(panel.textContent,/保存结果尚未确认/);
  await act(async()=>closeRequested({preventDefault(){prevented=true;}}));assert.equal(prevented,true);
  assert.ok([...host.querySelectorAll('button')].some(b=>b.textContent==='返回核对回执'));
  assert.ok([...host.querySelectorAll('button')].some(b=>b.textContent==='退出，稍后核对回执'));
  await click(host,'返回核对回执');assert.ok(panel.querySelector('button')&&[...panel.querySelectorAll('button')].some(b=>b.textContent==='核对估值与机会保存状态'));
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
