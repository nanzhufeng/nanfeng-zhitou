import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/questions-ordinary-native.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));});}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>b.click());}

test('ordinary research uses actual Native question DTOs, keeps uncertain saves, locates the source and restores without another write',async()=>{
 const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
 const scope=actual.before.research_view.scope;const question=actual.saved.research_question;
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host),view=actual.before.research_view,uncertain=false,writes=0;
 const calls=[];
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');
  const op=args.request.operation;calls.push(op.action);
  if(op.action==='accounts')return args.request.security?{securities:[{catalog:scope.catalog,instrument:scope.entity,...security}]}:{ordinary_securities:[security]};
  if(op.action==='research_view')return {research_view:view};
  if(op.action==='research_question_save'){
   assert.equal(op.authorized,true);assert.deepEqual(op.draft.scope,scope);assert.equal(op.draft.body,question.body);assert.equal(op.draft.source_fact_id,question.source_fact_id);writes++;
   view={...actual.reopened.research_view,questions:[{...question,id:op.draft.id,created_ms:op.draft.created_ms}]};
   throw Error('save delivered, response lost');
  }
  throw Error('Unexpected ordinary action '+op.action);
 }};
 const render=async()=>{await act(async()=>{root.render(h(OrdinaryResearch,{namespace:'guest',entries:[],onDraftChange(){},onUncertainChange:value=>{uncertain=value},onWatchlist(){}}));await new Promise(r=>setTimeout(r,20));});};
 try{
  await render();await change(host,'研究证券',scope.entity);
  await change(host,'研究问题正文','取消的草稿');await click(host,'取消研究问题');assert.equal(writes,0);
  await change(host,'研究问题正文',question.body);await change(host,'研究问题来源',question.source_fact_id);
  await act(async()=>host.querySelector('[aria-label="确认保存研究问题"]').click());await click(host,'保存研究问题');
  assert.equal(writes,1);assert.equal(uncertain,true);
  assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='取消研究问题').disabled,true);
  await change(host,'研究证券','');assert.equal(host.querySelector('[aria-label="研究证券"]').value,scope.entity);
  assert.match(host.textContent,/保存状态待核对/);assert.equal(host.querySelector('[aria-label="研究草稿替换确认"]'),null);
  await click(host,'核对保存状态');assert.equal(writes,1);assert.equal(uncertain,false);assert.match(host.textContent,/未重复保存/);
  await change(host,'筛选研究问题','does not match');assert.match(host.textContent,/没有匹配的已保存问题/);
  await change(host,'筛选研究问题',question.body);assert.match(host.textContent,/synthetic-question-source.txt/);
  const detail=[...host.querySelectorAll('details')].find(d=>d.querySelector('summary')?.textContent==='记录与来源');assert.ok(detail);detail.open=true;
  const body=detail.querySelector('[aria-label^="研究正文 "]');assert.ok(body);
  await act(async()=>{body.open=true;body.dispatchEvent(new window.Event('toggle'));});assert.match(detail.textContent,/Revenue10 Costs15/);
  await act(async()=>root.unmount());root=createRoot(host);await render();await change(host,'研究证券',scope.entity);
  assert.match(host.textContent,/Does cost growth exceed revenue growth/);assert.equal(writes,1);
  assert.ok(!calls.some(action=>/identity|financial|summary/.test(action)));
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});

test('unknown question save reaches the normal window close guard and returns to exact readback without resending',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let closeRequested,prevented=false,writes=0,view=actual.before.research_view;
 const scope=view.scope,security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='build_capabilities')return {platform:'android',assetAccess:true};
  if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
  if(command==='ordinary_backup_action'){assert.deepEqual(args.request,{action:'status',namespace:'guest'});return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:[],source_blocked:false,workspaces_error:null};}
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');const op=args.request.operation;
  if(op.action==='accounts')return args.request.security?{securities:[{catalog:scope.catalog,instrument:scope.entity,...security}]}:{ordinary_securities:[security]};
  if(op.action==='watch_view')return {watch_view:{reports:[],facts:[],handling:[]}};
  if(op.action==='research_view')return {research_view:view};
  if(op.action==='research_question_save'){writes++;view={...view,questions:[{...op.draft}]};throw Error('Delivered question, lost receipt');}
  throw Error('Unexpected ordinary action '+op.action);
 }};
 const props={guest:true,profile:{username:'guest',email:'',device_id:'',verified_ms:0},busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){},onRevoke(){},sample:'',onSampleChange(){},onSaveSample(){},sampleEnabled:false,windowLifecycle:{onCloseRequested:async callback=>{closeRequested=callback;return()=>{}},destroy:async()=>{throw Error('Must not close unknown save');}}};
 try{
  await act(async()=>{root.render(h(InvestmentWorkspace,props));await new Promise(r=>setTimeout(r,30));});
  await act(async()=>host.querySelector('[aria-label="打开个人中心"]').click());
  await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent.startsWith('全部功能')).click());await click(host.querySelector('[aria-label="全部功能"]'),'公司研究');
  const panel=host.querySelector('[aria-label="普通本地研究"]');await change(panel,'研究证券',scope.entity);
  await change(panel,'研究问题正文','同一问题只读恢复');await act(async()=>panel.querySelector('[aria-label="确认保存研究问题"]').click());await click(panel,'保存研究问题');
  assert.equal(writes,1);await act(async()=>closeRequested({preventDefault(){prevented=true}}));assert.equal(prevented,true);
  assert.ok([...host.querySelectorAll('button')].some(b=>b.textContent==='返回核对回执'));
  await click(host,'返回核对回执');const editor=panel.querySelector('.research-editor-layer');assert.ok(editor);assert.equal(editor.closest('[hidden]'),null,'readback must open the actual research editor');assert.match(panel.textContent,/保存状态待核对/);await click(panel,'核对保存状态');
  assert.equal(writes,1);assert.ok([...panel.querySelectorAll('.research-question-body')].some(row=>row.textContent==='同一问题只读恢复'));assert.equal(panel.querySelector('[aria-label="研究问题正文"]').value,'');
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
