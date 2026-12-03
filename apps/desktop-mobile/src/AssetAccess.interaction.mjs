import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window = new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for (const key of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node']) globalThis[key] = key === 'window' ? window : window[key];
Object.defineProperty(globalThis,'navigator',{value:{locks:{request:async(_key,fn)=>fn()},userAgent:'fixture'},configurable:true});
globalThis.MutationObserver=window.MutationObserver;
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
globalThis.cancelAnimationFrame=window.cancelAnimationFrame.bind(window);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
const {createElement:h,act} = await import('react');
const {createRoot} = await import('react-dom/client');
const server = await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {InvestmentWorkspace} = await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const {validateAssetAccessStatus} = await server.ssrLoadModule('/src/useAssetAccess.ts');
after(async()=>{await server.close();await window.happyDOM.close();});
const props={profile:{username:'alice',email:'alice@example.invalid',device_id:'device-a',verified_ms:1},busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){},onRevoke(){},sample:'',onSampleChange(){},onSaveSample(){},sampleEnabled:false,windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}},ledger:()=>h('div',{'data-sensitive':true},'PRIVATE-ASSET-SECRET')};
const locked = (generation='1') => ({supported:true,deviceSecure:true,unlocked:false,generation,scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'});
const press = async button => {assert.ok(button);await act(async()=>button.dispatchEvent(new window.MouseEvent('click',{bubbles:true})));};
const drain = async()=>{await act(async()=>{await Promise.resolve();await Promise.resolve();});};
const visible=element=>!element.closest('[hidden],[inert]');
async function openSettings(host){
 await press(host.querySelector('button.investment-settings'));
}
async function group(host,label){
 if(host.querySelector('.investment-workspace').dataset.settingsGroup!=='index')await press(host.querySelector('.confirmed-settings-page > .workspace-page-heading > button'));
 await press([...host.querySelectorAll('.settings-index button')].find(b=>visible(b)&&(b.textContent===label||b.querySelector('span')?.textContent===label)));
}
async function protect(host,label){
 await group(host,'账号与安全');await press(host.querySelector('.security-unlock-row'));await drain();
}

async function fixture(run,initialStatus=locked(),initialRoute=null){
  // Each isolated test selects its own restored route; restoration never authenticates.
  window.localStorage.removeItem('nanfeng.workspace-navigation.v1:account:alice:device-a');
  window.localStorage.removeItem('nanfeng.workspace-navigation.v1:account:bob:device-a');
  if(initialRoute)window.localStorage.setItem('nanfeng.workspace-navigation.v1:account:alice:device-a',JSON.stringify({version:1,view:initialRoute}));
  let status=initialStatus;let deferUnlock=null;let deferStatus=null;const calls=[];
  globalThis.isTauri=true;
  window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
    if(command==='build_capabilities')return {platform:'android',assetAccess:true};
    if(command==='ordinary_research_action'){calls.push(command);assert.equal(args.request.operation.action,'accounts');return {ordinary_securities:[]};}
    if(command!=='asset_access_action')throw new Error('unexpected command '+command);
    const request=args.request;calls.push(request.action);
    if(request.action==='status'&&deferStatus)return deferStatus();
    if(request.action==='unlock'&&deferUnlock)return deferUnlock();
    if(request.action==='lock')status=locked(String(Number(status.generation)+1));
    if(request.action==='unlock')status={...status,unlocked:status.deviceSecure,reason:status.deviceSecure?'authenticated':'device_not_secure'};
    return {...status};
  }};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const errors=[];const capture=event=>errors.push(event.error?.message??event.message);window.addEventListener('error',capture);
  try{
    await act(async()=>root.render(h(InvestmentWorkspace,props)));await drain();
    await run({host,root,calls,setStatus:v=>{status=v},defer:fn=>{deferUnlock=fn},deferStatus:fn=>{deferStatus=fn}});assert.deepEqual(errors,[],'current routes must not throw runtime errors');
  }finally{await act(async()=>root.unmount());host.remove();window.removeEventListener('error',capture);delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
}
test('locked native assets do not mount sensitive aliases; ordinary watchlist remains available', {timeout:10000}, async()=>fixture(async({host,calls})=>{
  assert.equal(Boolean(host.querySelector('[data-sensitive]')),false);assert.ok(calls.includes('status'));assert.ok(calls.includes('acknowledge'));
  await press(host.querySelector('.mobile-bottom-nav [aria-label="自选"]'));
  assert.ok(host.querySelector('[aria-label="搜索添加自选"]'));assert.doesNotMatch(host.textContent,/PRIVATE-ASSET-SECRET/);
  await press(host.querySelector('.mobile-bottom-nav [aria-label="资产"]'));
  assert.equal(calls.filter(c=>c==='unlock').length,1,'entering assets prompts exactly once');await drain();
  assert.ok(host.querySelector('[data-sensitive]'));
}));
test('locked AI settings do not expose cached personal permission or enable its save action', {timeout:10000}, async()=>fixture(async({host,root})=>{
  let writes=0;
  await act(async()=>root.render(h(InvestmentWorkspace,{...props,sampleEnabled:true,preferences:{revision:9,feature_review:{},hide_financial_data:false,report_currency:null,ai_execution_enabled:true},onSavePreferences:async()=>{writes++;throw Error('must not save while locked')}})));await drain();
  await openSettings(host);await group(host,'AI与服务');
  let panel=host.querySelector('[aria-label="AI使用许可"]');assert.ok(panel);
  assert.ok(!panel.textContent.includes('候选动作已允许'));assert.equal(panel.querySelector('[role="switch"]')?.disabled,true);assert.equal(panel.querySelector('[role="switch"]')?.getAttribute('aria-checked'),'false');assert.equal(writes,0);
  await protect(host,'验证系统资产访问');await group(host,'AI与服务');panel=host.querySelector('[aria-label="AI使用许可"]');
  assert.equal(panel.querySelector('[role="switch"]')?.getAttribute('aria-checked'),'true');
  await protect(host,'锁定私人资料');await group(host,'AI与服务');panel=host.querySelector('[aria-label="AI使用许可"]');assert.equal(panel.querySelector('[role="switch"]')?.disabled,true);assert.equal(panel.querySelector('[role="switch"]')?.getAttribute('aria-checked'),'false');assert.equal(writes,0);
}));
test('ordinary research remains visible with native assets locked and never mounts private ledger', {timeout:10000}, async()=>fixture(async({host,calls})=>{
  await press(host.querySelector('.mobile-bottom-nav [aria-label="研究"]'));
  assert.ok(host.querySelector('[aria-label="普通本地研究"]'));
  assert.equal(Boolean(host.querySelector('[aria-label="系统资产保护"]')),false);
  assert.equal(Boolean(host.querySelector('[data-sensitive]')),false);
  assert.doesNotMatch(host.textContent,/PRIVATE-ASSET-SECRET/);
  assert.ok(!calls.includes('unlock'));
}));
test('ordinary valuation remains available while native assets are locked', {timeout:10000}, async()=>fixture(async({host,calls})=>{
  await press(host.querySelector('.mobile-bottom-nav [aria-label="研究"]'));
  await press([...host.querySelectorAll('.confirmed-research-heading button')].find(b=>visible(b)&&b.textContent==='估值'));
  assert.ok(host.querySelector('[aria-label="普通本地估值"]'));assert.equal(Boolean(host.querySelector('[data-sensitive]')),false);
  assert.equal(host.querySelector('[aria-label="身份私有估值档案"]'),null);
  assert.ok(calls.includes('ordinary_research_action'));
}));
test('background and lock remove financial content; returning locked status does not restore it', {timeout:10000}, async()=>fixture(async({host,setStatus,defer})=>{
  await press(host.querySelector('.mobile-bottom-nav [aria-label="资产"]'));
  assert.ok(host.querySelector('[data-sensitive]'));defer(()=>new Promise(()=>{}));
  setStatus(locked('99'));await act(async()=>window.dispatchEvent(new window.Event('blur')));
  assert.equal(Boolean(host.querySelector('[data-sensitive]')),false);
  await act(async()=>window.dispatchEvent(new window.Event('focus')));await drain();assert.equal(Boolean(host.querySelector('[data-sensitive]')),false);
}));
test('old identity authentication response cannot reopen the new identity finance tree', {timeout:10000}, async()=>fixture(async({host,root,defer})=>{
  let resolve;defer(()=>new Promise(done=>{resolve=done}));
  await press(host.querySelector('.mobile-bottom-nav [aria-label="资产"]'));
  await act(async()=>root.render(h(InvestmentWorkspace,{...props,profile:{...props.profile,username:'bob'}})));await drain();
  await act(async()=>resolve({...locked(),unlocked:true,reason:'authenticated'}));await drain();
  assert.equal(Boolean(host.querySelector('[data-sensitive]')),false);
}));
test('insecure device and invalid native receipt stay locked', {timeout:10000}, async()=>fixture(async({host,setStatus})=>{
  setStatus({...locked(),deviceSecure:false});await act(async()=>window.dispatchEvent(new window.Event('focus')));await drain();
  await press(host.querySelector('.mobile-bottom-nav [aria-label="资产"]'));
  assert.match(host.textContent,/请先设置手机屏幕锁/);assert.equal(Boolean(host.querySelector('[data-sensitive]')),false);
  assert.throws(()=>validateAssetAccessStatus({...locked(),deviceSecure:false,unlocked:true}));
  assert.throws(()=>validateAssetAccessStatus({...locked(),generation:1}));
  assert.throws(()=>validateAssetAccessStatus({...locked(),scopeGeneration:null}));
}));
test('explicit engineering previews mount only after verification and unmount on lock', {timeout:10000}, async()=>fixture(async({host,root})=>{
  await act(async()=>root.render(h(InvestmentWorkspace,{...props,engineering:h('div',{'data-private-engineering':true},'PRIVATE-OCR-PREVIEW'),sample:'PRIVATE-SAMPLE-TEXT'})));await drain();
  await openSettings(host);
  assert.equal(Boolean(host.querySelector('[data-private-engineering]')),false);
  assert.doesNotMatch(host.textContent,/PRIVATE-OCR-PREVIEW|PRIVATE-SAMPLE-TEXT/);
  await protect(host,'验证系统资产访问');
  assert.ok(host.querySelector('[data-private-engineering]'));
  await act(async()=>window.dispatchEvent(new window.Event('blur')));
  assert.equal(Boolean(host.querySelector('[data-private-engineering]')),false);
}));

test('short return reuses native authorization without a second system prompt', {timeout:10000}, async()=>fixture(async({host,calls})=>{
 await press(host.querySelector('.mobile-bottom-nav [aria-label="资产"]'));await drain();assert.ok(host.querySelector('[data-sensitive]'));const before=calls.filter(c=>c==='unlock').length;
 await act(async()=>window.dispatchEvent(new window.Event('blur')));assert.equal(Boolean(host.querySelector('[data-sensitive]')),false);
 await act(async()=>window.dispatchEvent(new window.Event('focus')));await drain();assert.ok(host.querySelector('[data-sensitive]'));assert.equal(calls.filter(c=>c==='unlock').length,before);
}));

test('rebuilding an already authenticated workspace preserves the native lease without locking or prompting again', {timeout:10000}, async()=>fixture(async({host,root,calls})=>{
 assert.equal(calls.includes('lock'),false,'a render must never revoke a completed system verification');
 await press(host.querySelector('.mobile-bottom-nav [aria-label="资产"]'));await drain();
 assert.ok(host.querySelector('[data-sensitive]'));assert.equal(calls.filter(c=>c==='unlock').length,0);
 await act(async()=>root.render(h(InvestmentWorkspace,{...props,profile:{...props.profile,username:'alice'}})));await drain();
 assert.ok(host.querySelector('[data-sensitive]'));assert.equal(calls.filter(c=>c==='unlock').length,0);
}, {...locked(),unlocked:true,reason:'authenticated'}));

test('malformed native asset receipts cannot authorize an insecure or unknown device',()=>{
 assert.throws(()=>validateAssetAccessStatus({...locked(),deviceSecure:false,unlocked:true}));
 assert.throws(()=>validateAssetAccessStatus({...locked(),generation:1}));
 assert.throws(()=>validateAssetAccessStatus({...locked(),scopeGeneration:null}));
 for(const remainingMs of [-1,NaN,Infinity,86_400_001,0.5])assert.throws(()=>validateAssetAccessStatus({...locked(),remainingMs}));
 assert.equal(validateAssetAccessStatus(locked()).unlocked,false);
});

test('the native fixed deadline hides foreground assets before a new system verification completes', {timeout:10000}, async()=>fixture(async({host,calls,setStatus,defer})=>{
 await press(host.querySelector('.mobile-bottom-nav [aria-label="资产"]'));await drain();
 assert.ok(host.querySelector('[data-sensitive]'));
 defer(()=>new Promise(()=>{}));setStatus({...locked('2'),remainingMs:0});
 await act(async()=>{await new Promise(resolve=>window.setTimeout(resolve,1100));});await drain();
 assert.equal(host.querySelector('[data-sensitive]'),null,'foreground expiry must hide cached private content');
 assert.ok(calls.filter(action=>action==='unlock').length<=1,'expiry must not duplicate native verification');
},{...locked(),unlocked:true,reason:'authenticated',remainingMs:1000}));

for(const route of ['portfolio','funds'])test(`restoring ${route} uses one native unlock and a short focus return never duplicates it`,async()=>fixture(async({host,calls})=>{
 assert.equal(calls.filter(c=>c==='unlock').length,1,'restored asset entry invokes the required native verification exactly once');
 assert.ok(host.querySelector('[data-sensitive]'));
 await act(async()=>window.dispatchEvent(new window.Event('blur')));assert.equal(host.querySelector('[data-sensitive]'),null);
 await act(async()=>window.dispatchEvent(new window.Event('focus')));await drain();
 assert.equal(calls.filter(c=>c==='unlock').length,1);assert.ok(host.querySelector('[data-sensitive]'));
},locked(),route));

test('returning to assets after lease expiry verifies once and leaves no pending prompt on home',async()=>fixture(async({host,calls,setStatus})=>{
 await press(host.querySelector('.mobile-bottom-nav [aria-label="资产"]'));await drain();
 assert.ok(host.querySelector('[data-sensitive]'));assert.equal(calls.filter(c=>c==='unlock').length,0);
 setStatus(locked('2'));await act(async()=>window.dispatchEvent(new window.Event('blur')));assert.equal(host.querySelector('[data-sensitive]'),null);
 await act(async()=>window.dispatchEvent(new window.Event('focus')));await drain();
 assert.equal(calls.filter(c=>c==='unlock').length,1,'expired lease is reverified by the native gate before assets return');assert.ok(host.querySelector('[data-sensitive]'));
 await press(host.querySelector('.mobile-bottom-nav [aria-label="首页"]'));await drain();
 assert.ok(host.querySelector('.mobile-home'));assert.equal(calls.filter(c=>c==='unlock').length,1);
},{...locked(),unlocked:true,reason:'authenticated'}));

test('late status after leaving assets cannot prompt on home',async()=>fixture(async({host,calls,deferStatus})=>{
 let finishStatus;deferStatus(()=>new Promise(resolve=>{finishStatus=resolve}));
 await act(async()=>window.dispatchEvent(new window.Event('blur')));
 await act(async()=>window.dispatchEvent(new window.Event('focus')));
 await press(host.querySelector('.mobile-bottom-nav [aria-label="资产"]'));
 await press(host.querySelector('.mobile-bottom-nav [aria-label="首页"]'));
 await act(async()=>finishStatus(locked()));await drain();
 assert.equal(calls.filter(c=>c==='unlock').length,0);assert.ok(host.querySelector('.mobile-home'));assert.equal(host.querySelector('.asset-entry-gate'),null);
}));

test('an old account AI permission save cannot set the replacement account switch', {timeout:10000}, async()=>fixture(async({host,root})=>{
 let finish;const preferences={revision:4,feature_review:{},hide_financial_data:false,report_currency:null,ai_execution_enabled:false};
 await act(async()=>root.render(h(InvestmentWorkspace,{...props,preferences,onSavePreferences:()=>new Promise(resolve=>{finish=resolve})})));await drain();
 await openSettings(host);await group(host,'AI与服务');await press(host.querySelector('[aria-label="允许 AI 分析"]'));assert.ok(finish);
 await act(async()=>root.render(h(InvestmentWorkspace,{...props,profile:{...props.profile,username:'bob'},preferences:{...preferences,revision:1},onSavePreferences:async value=>({...value,revision:2})})));await drain();
 await act(async()=>finish({...preferences,ai_execution_enabled:true,revision:5}));await drain();
 await openSettings(host);await group(host,'AI与服务');const toggle=host.querySelector('[aria-label="允许 AI 分析"]');assert.equal(toggle.getAttribute('aria-checked'),'false');
}, {...locked(),unlocked:true,reason:'authenticated'}));
