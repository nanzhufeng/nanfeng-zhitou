import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/questions-final-facts.json','utf8')).research;
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,5))});}
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));});}
test('normal all-functions opportunity entry reads the same ordinary conditions and shares valuation form state without private requests',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[];
 const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='build_capabilities')return {platform:'android',assetAccess:true};
  if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
  if(command==='ordinary_backup_action')return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:null};
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');const op=args.request.operation;calls.push(op.action);
  if(op.action==='accounts')return args.request.security?{securities:[{catalog:actual.scope.catalog,instrument:actual.scope.entity,...security}]}:{ordinary_securities:[security]};
  if(op.action==='watch_view')return {watch_view:{reports:[],facts:[],handling:[]}};
  if(op.action==='valuation_view')return {valuation_view:actual};
  throw Error('Unexpected ordinary action '+op.action);
 }};
 const props={guest:true,profile:{username:'guest',email:'',device_id:'',verified_ms:0},busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){},onRevoke(){},sample:'',onSampleChange(){},onSaveSample(){},sampleEnabled:false,windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}}};
 const navigate=async label=>{await act(async()=>host.querySelector('[aria-label="打开个人菜单"]').click());await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent.startsWith('全部功能')).click());await click(host.querySelector('[aria-label="全部功能"]'),label);};
 try{
  await act(async()=>{root.render(h(InvestmentWorkspace,props));await new Promise(r=>setTimeout(r,25))});await navigate('机会观察');
  const panel=host.querySelector('[aria-label="普通本地机会观察"]');assert.ok(panel,'ordinary opportunity page must be independent of asset access');
  await change(panel,'估值证券',actual.scope.entity);await click(panel,'读取估值与机会');
  assert.match(panel.textContent,/Review/);assert.match(panel.textContent,/cash · unknown/);assert.match(panel.textContent,/concentration · unknown/);
  assert.equal(host.querySelector('.workspace-ledger-container,.private-research-workbench'),null);
  await change(panel,'估值发布理由','跨入口保留原表单');await navigate('估值');
  const shared=host.querySelector('[aria-label="普通本地估值"]');assert.ok(shared);assert.equal(shared.querySelector('[aria-label="估值证券"]').value,actual.scope.entity);assert.equal(shared.querySelector('[aria-label="估值发布理由"]').value,'跨入口保留原表单');
  await navigate('机会观察');assert.equal(host.querySelector('[aria-label="普通本地机会观察"] [aria-label="估值发布理由"]').value,'跨入口保留原表单');
  assert.ok(calls.includes('valuation_view'));assert.ok(!calls.some(action=>/prepare|finish|identity|financial|summary/.test(action)));
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
