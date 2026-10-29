import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','navigator','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])Object.defineProperty(globalThis,name,{configurable:true,value:name==='window'?window:window[name]});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({plugins:[{name:'isolated-ledger-read-probe',enforce:'pre',load(id){if(id.replace(/\?.*$/,'').replaceAll('\\','/').endsWith('/src/Ledger.tsx'))return "import {useEffect} from 'react';export function Ledger({page,transport}){useEffect(()=>{if(page==='settings')void transport({action:'accounts'}).catch(()=>{});},[page]);return null}"}}],server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
after(async()=>{await server.close();await window.happyDOM.close()});
const {Identity}=await server.ssrLoadModule('/src/Identity.tsx');
test('normal settings configuration status survives concurrent original ledger read without discarding either receipt',async()=>{
 const profile={authority:'a'.repeat(32),user_id:'b'.repeat(32),username:'queue_fixture',email:'queue@example.invalid',device_id:'c'.repeat(32),verified_ms:1,expires_ms:200};
 const preferences={revision:0,feature_review:{},hide_financial_data:false,report_currency:null,ai_execution_enabled:false};
 const signed={profile,preferences,profiles:[],devices:[],access_id:'d'.repeat(32),finance:null,sample:null,mode:'offline',message:'',error:null};const calls=[];
 const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
  if(command==='build_capabilities')return {platform:'windows',identity:true,foundationProbe:false};if(command==='identity_service_status')return 'ready';assert.equal(command,'identity_action');const r=args.request;calls.push(r.action);if(r.action==='boot')return signed;
  assert.equal(r.key,profile.authority+'-'+profile.user_id);assert.equal(r.access_id,signed.access_id);
  if(r.action==='finance'){assert.deepEqual(r.operation,{action:'accounts'});await new Promise(resolve=>setTimeout(resolve,10));return {...signed,finance:{}}}
  assert.equal(r.action,'configuration_backup');assert.deepEqual(r.operation,{action:'status'});await new Promise(resolve=>setTimeout(resolve,80));return {...signed,configuration:{current:{version:1,authority:profile.authority,principal:profile.user_id,preferences,ai:{revision:0,services:[]}},current_pending_bindings:[],packages:[],unknown_exports:[],workspaces:[],active:null,pending:false,apply_pending:false}};
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(resolve=>setTimeout(resolve,30))});await act(async()=>{const b=[...host.querySelectorAll('button')].find(e=>e.getAttribute('aria-label')==='设置');assert.ok(b);b.click();await new Promise(resolve=>setTimeout(resolve,250))});
  const panel=host.querySelector('[aria-label="偏好与 AI 配置备份恢复"]');assert.ok(panel);assert.match(panel.textContent,/当前偏好版本 0/);assert.doesNotMatch(panel.textContent,/配置结果未核实/);assert.equal([...panel.querySelectorAll('button')].find(e=>e.textContent==='创建配置备份').disabled,false);assert.deepEqual(calls.filter(c=>c!=='boot').sort(),['configuration_backup','finance']);
 }finally{await act(async()=>root.unmount());host.remove()}
});
