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
for(const guest of [true,false]) test(`${guest?'guest':'asset locked identity'} normal settings exposes public feature review without private decisions or writes`,{timeout:10000},async()=>{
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
    await press(host,'关于与功能审阅');
    await press(host,'功能审阅');
    const panel=host.querySelector('[aria-label="功能审阅"]');assert.ok(panel,'public feature catalog must be reachable');
    assert.match(panel.textContent,/基金/);assert.match(panel.textContent,/建议入口/);assert.match(panel.textContent,/只读/);
    assert.match(panel.textContent,/资产 → 盈透／东方财富 → 持仓详情/);
    assert.match(panel.textContent,/资产 → 定存与负债管理/);
    assert.doesNotMatch(panel.textContent,/组合 →|投资资产 →|独立资产可视化/,'public catalog must use the current asset entries');
    assert.ok(panel.querySelector('.feature-review-row select')===null,'private selections must not render while locked');
    assert.ok(panel.querySelector('button')===null,'public catalog has no preference save action');
    assert.doesNotMatch(host.textContent,/PRIVATE-ASSET-SECRET/);
    await press(host,'返回关于与功能审阅');await press(host,'关于南枫智投');await press(host,'返回关于与功能审阅');await press(host,'功能审阅');
    assert.ok(host.querySelector('[aria-label="功能审阅"]'));
    await press(host,'返回关于与功能审阅');await press(host,'返回设置');await press(host,'返回个人中心');await press(host,'返回上一页');await press(host,'研究');
    assert.equal(host.querySelector('[aria-label="功能审阅"]').closest('.workspace-domain-panel').hidden,true,'visited settings are retained hidden by the original WorkspacePanel');
    assert.equal(saves,0);assert.ok(calls.every(c=>['build_capabilities','asset_access_action','ordinary_research_action','ordinary_backup_action','public_market_request','monitoring_rules_action'].includes(c)),JSON.stringify([...new Set(calls)]));
    if(!guest){
      await press(host,'资产');
      await press(host,'打开个人中心');
      await press(host.querySelector('[aria-label="个人中心"]'),'设置');
      await press(host,'关于与功能审阅');
      await press(host,'功能审阅');
      accessStatus={...status,unlocked:true,reason:'authenticated'};
      await act(async()=>window.dispatchEvent(new window.Event('focus')));
      const choice=()=>host.querySelector('[aria-label="基金的审阅决定"]');
      assert.equal(choice()?.value,'defer','unlock reads the original identity preference');
      await act(async()=>{choice().value='keep';choice().dispatchEvent(new window.Event('change',{bubbles:true}));});
      await act(async()=>window.dispatchEvent(new window.Event('blur')));
      assert.ok(host.querySelector('[aria-label="功能审阅"] .feature-review-row select')===null,'lock removes the private draft');
      await act(async()=>window.dispatchEvent(new window.Event('focus')));
      assert.equal(choice()?.value,'defer','unlock cannot restore the discarded private draft');
      await act(async()=>{choice().value='keep';choice().dispatchEvent(new window.Event('change',{bubbles:true}));});
      await press(host,'保存功能审阅');
      assert.equal(saves,1);assert.match(host.querySelector('[aria-label="功能审阅"] [role="status"]').textContent,/已保存.*版本 8/);
    }
    assert.ok(ruleReads.every(request=>request.namespace===(guest?'guest':'account:fixture')&&JSON.stringify(request.operation)==='{"action":"read"}'));
    assert.deepEqual(browserErrors,[],'normal settings navigation must not raise browser errors');
  }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
