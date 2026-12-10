import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window = new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node','MutationObserver','ResizeObserver']) globalThis[key]=key==='window'?window:window[key];
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
globalThis.cancelAnimationFrame=window.cancelAnimationFrame.bind(window);
const browserErrors=[];
window.addEventListener('error',event=>browserErrors.push(String(event.error??event.message)));
Object.defineProperty(globalThis,'navigator',{value:{locks:{request:async(_key,fn)=>fn()},userAgent:'fixture'},configurable:true});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
const status={supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
const press=async(host,label)=>{const button=[...host.querySelectorAll('button')].find(b=>b.textContent.trim()===label||b.getAttribute('aria-label')===label);assert.ok(button,label);await act(async()=>button.click());};
for(const guest of [true,false]) test(`${guest?'guest':'asset locked identity'} normal settings omits feature review without changing saved preferences`,{timeout:10000},async()=>{
  const calls=[],ruleReads=[];browserErrors.length=0;let saves=0,accessStatus={...status};
  globalThis.isTauri=true;
  window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
    calls.push(command);
    if(command==='build_capabilities')return {platform:'android',assetAccess:true};
    if(command==='asset_access_action')return {...accessStatus};
    if(command==='ordinary_research_action'){assert.equal(args.request.operation.action,'accounts');return {ordinary_securities:[]};}
    if(command==='ordinary_backup_action'){assert.deepEqual(args.request,{action:'status',namespace:guest?'guest':'account:fixture'});return {namespace:args.request.namespace,readonly:false,active:null,pending:false,workspaces:[]};}
    if(command==='public_market_request')throw new Error('Public market intentionally offline in this fixture');
    if(command==='monitoring_rules_action'){ruleReads.push(args.request);throw new Error('Ordinary rules intentionally unavailable in this fixture');}
    throw new Error('Unexpected private request: '+command);
  }};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const props={guest,profile:{username:'fixture',email:'fixture@local.invalid',device_id:'fixture'},busy:false,devices:[],sample:'',sampleEnabled:true,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){},windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}},preferences:{revision:7,feature_review:{funds:'defer',research:'adjust_entry'}},onSavePreferences:async value=>{saves++;return {...value,revision:8};},ledger:()=>h('p',null,'PRIVATE-ASSET-SECRET')};
  try{
    await act(async()=>root.render(h(InvestmentWorkspace,props)));
    await press(host,'资产');
    await press(host,'打开个人中心');
    await press(host.querySelector('[aria-label="个人中心"]'),'设置');
    assert.equal([...host.querySelectorAll('button')].filter(b=>!b.closest('[hidden],[inert]')&&b.textContent.includes('功能审阅')).length,0);
    await press(host,'关于');
    const about=host.querySelector('section[aria-label="关于南枫智投"]');
    assert.ok(about);
    assert.equal(about.querySelectorAll('button').length,1);
    assert.equal(host.querySelector('[aria-label="功能审阅"],[aria-label="本机诊断"]'),null);
    await press(host,'返回设置');
    assert.doesNotMatch(host.textContent,/PRIVATE-ASSET-SECRET/);
    assert.equal(saves,0);
    assert.ok(ruleReads.every(request=>request.namespace===(guest?'guest':'account:fixture')&&JSON.stringify(request.operation)==='{"action":"read"}'));
    assert.deepEqual(browserErrors,[],'normal settings navigation must not raise browser errors');
  }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
