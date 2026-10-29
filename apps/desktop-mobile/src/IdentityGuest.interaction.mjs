import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid/?workspace-preview', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node']) {
  globalThis[name] = name === 'window' ? window : window[name];
}
globalThis.MutationObserver=window.MutationObserver;
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
globalThis.cancelAnimationFrame=window.cancelAnimationFrame.bind(window);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { Identity } = await server.ssrLoadModule('/src/Identity.tsx');
const { InvestmentWorkspace } = await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

async function go(host,label){
 const button=host.querySelector(label==='设置'?'button.investment-settings':label==='自选'?'.mobile-bottom-nav button[aria-label="自选"]':`.investment-nav button[aria-label="${label}"]`);
 assert.ok(button,label);await act(async()=>button.click());
}



test('financial privacy and a missing private ledger never gate the four public workspaces', async()=>{
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const visible=e=>!e.closest('[hidden]');let accountChecks=0;
  try {
    await act(async()=>root.render(h(InvestmentWorkspace,{profile:{username:'public-boundary',email:'local@invalid',device_id:'test',verified_ms:0},guest:false,sessionMode:'offline',busy:false,devices:[],preferences:{revision:1,feature_review:{},hide_financial_data:true},onCheck:()=>accountChecks++,onDevices:()=>{},onLogout:()=>{},onRevoke:()=>{},sample:'',sampleEnabled:false,onSampleChange:()=>{},onSaveSample:()=>{}})));
    const go=async(label)=>{const button=host.querySelector(`.mobile-bottom-nav button[aria-label="${label}"]`);assert.ok(button);await act(async()=>button.click());};
    await go('资产');
    assert.ok([...host.querySelectorAll('.asset-entry-gate')].some(visible));
    for(const label of ['首页','市场','自选','研究']){
      await go(label);
      assert.equal([...host.querySelectorAll('.workspace-privacy-curtain,.workspace-locked-page,.asset-access-panel')].some(visible),false,`${label} must not inherit private account gates`);
      assert.equal([...host.querySelectorAll('.settings-group[aria-label="登录与账号管理"]')].some(visible),false);
      if(label==='首页')assert.ok([...host.querySelectorAll('.mobile-home')].some(visible));
    }
    for(const label of ['估值','机会观察','日志与会议']){
      const button=[...host.querySelectorAll('.confirmed-research-heading button')].find(e=>e.textContent===label);assert.ok(button);await act(async()=>button.click());
      assert.equal([...host.querySelectorAll('.workspace-privacy-curtain,.workspace-locked-page')].some(visible),false);
    }
    assert.equal(accountChecks,0,'public routes must not invoke account verification');
  } finally {await act(async()=>root.unmount());host.remove();}
});

test('routine identity notices stay absent on every route while real failures remain visible', async () => {
  const notice='本机私人身份保持系统锁定。';
  for(const nativeError of [null,'NETWORK_UNAVAILABLE']){
    const previousNavigation=window.localStorage.getItem('nanfeng.workspace-navigation.v1:guest');
    const calls=[];
    const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
      calls.push([command,args?.request?.action]);
      if(command==='build_capabilities')return {identity:true,platform:'android',foundationProbe:false};
      if(command==='identity_service_status')return 'offline';
      if(command==='identity_action'&&args.request.action==='boot')return {mode:'locked',profile:null,profiles:[],sample:null,preferences:null,devices:[],message:notice,error:nativeError,access_id:'',finance:null};
      throw Error('unexpected guest request');
    }};
    const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
    try{
      await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(resolve=>setTimeout(resolve,30));});
      for(const label of ['首页','市场观察台','自选','公司研究','估值','机会观察','投资日志与会议','提醒中心']){
        await go(host,label);
        const feedback=host.querySelector('.workspace-feedback');
        if(nativeError)assert.ok(feedback.querySelector('[role="alert"]'),'real network failure must remain visible');
        else assert.equal(feedback.textContent.includes(notice),false,`${label} must not promote ordinary private identity lock`);
        assert.equal(host.querySelector('[aria-label="当前身份状态"]'),null,'guest has no explanatory status strip');
        // Web fixtures may retain an empty private-entry details wrapper; its
        // presence does not establish a financial reader or private owner.
        assert.equal(Boolean(host.querySelector('.workspace-ledger')),false);
      }
      if(!nativeError){
        for(const label of ['资产','设置']){
          await go(host,label);
          assert.equal(host.querySelector('.workspace-feedback').textContent.includes(notice),false,`${label} must not display routine backend notices`);
        }
      }
      assert.equal(calls.some(([,action])=>action==='finance'),false);
    }finally{
      await act(async()=>root.unmount());host.remove();
      if(previousNavigation===null)window.localStorage.removeItem('nanfeng.workspace-navigation.v1:guest');
      else window.localStorage.setItem('nanfeng.workspace-navigation.v1:guest',previousNavigation);
    }
  }
});

test('cold guest launch and the old preview URL use the same approved shell with finance locked', async () => {
  const calls = [];
  const bridge = { isAvailable: () => true, invoke: async (command, args) => {
    calls.push([command, args?.request?.action]);
    if (command === 'build_capabilities') return { identity: true, foundationProbe: false, appVersion: '0.1.0', gitCommit: 'unavailable' };
    if (command === 'identity_service_status') return 'ready';
    if (command === 'identity_action' && args.request.action === 'boot') return {
      mode: 'locked', profile: null, profiles: [], sample: null, preferences: null,
      devices: [], message: '', error: null, access_id: '', finance: null,
    };
    throw new Error(`unexpected ${command}`);
  } };
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  try {
    await act(async () => { root.render(h(Identity, { bridge })); await new Promise(resolve => setTimeout(resolve, 30)); });
    assert.ok(host.querySelector('.investment-workspace'));
    assert.equal(host.querySelector('.identity-workspace'), null);
    assert.equal(host.querySelector('.workspace-ledger'), null);
    assert.match(host.textContent, /市场概览.*南枫研究工具台.*待办提醒/);
    assert.doesNotMatch(host.querySelector('main')?.textContent ?? '', /总资产金额|组合与净资产/);
    assert.doesNotMatch(host.textContent, /尚未解锁个人资料/);
    assert.doesNotMatch(host.textContent, /1,268,350|980,120|设计预览/);
    assert.deepEqual([...host.querySelectorAll('.mobile-bottom-nav button')].map(e=>e.getAttribute('aria-label')),['首页','市场','自选','研究','资产']);
    assert.doesNotMatch(host.querySelector('.personal-center-page')?.textContent??'',/基金中心/);
    for(const [module,route] of [['投资终端','holdings'],['基金','funds'],['资产','portfolio'],['市场观察台','market'],['公司研究','research'],['估值','valuation'],['机会观察','opportunities'],['投资日志与会议','journal'],['提醒中心','alerts']]){
      await go(host,module);assert.equal(host.querySelector('.investment-workspace').dataset.page,route,module+' must show its own route');
      assert.equal(host.querySelector('.workspace-locked-card'),null,'one generic lock card cannot stand in for each module');
    }
    await go(host,'设置');
    assert.ok(host.querySelector('#identity-entry'), 'login belongs to Settings');
    assert.ok(host.querySelector('input[autocomplete="username"]'));
    assert.equal(calls.filter(([command, action]) => command === 'identity_action' && action === 'finance').length, 0);
  } finally { await act(async () => root.unmount()); host.remove(); }
});

test('Android cached identities require explicit system verification without prompting on guest boot', async () => {
  const calls=[];
  const saved={key:'1'.repeat(32)+'-'+ '2'.repeat(32),offline_allowed:true,state:'verified',profile:{
    authority:'1'.repeat(32),user_id:'2'.repeat(32),username:'隔离安卓身份',email:'isolated@example.test',
    device_id:'3'.repeat(32),device_label:'Android',verified_ms:1000,expires_ms:9000000000000}};
  let unlocked=false;
  const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
    calls.push([command,args?.request?.action]);
    if(command==='build_capabilities')return {identity:true,platform:'android',foundationProbe:false};
    if(command==='identity_service_status')return 'offline';
    if(command==='asset_access_action'){assert.equal(args.request.action,'unlock');unlocked=true;return {unlocked:true};}
    if(command==='identity_action'){
      assert.equal(args.request.action,'boot');return {mode:'locked',profile:null,profiles:unlocked?[saved]:[],
        sample:null,preferences:null,devices:[],message:'保持锁定',error:null,access_id:'',finance:null};
    }
    throw new Error('unexpected command');
  }};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try {
    await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(resolve=>setTimeout(resolve,30));});
    assert.equal(calls.filter(([command])=>command==='asset_access_action').length,0);
    await act(async()=>host.querySelector('button[aria-label="设置"]').click());
    assert.doesNotMatch(host.textContent,/隔离安卓身份/);
    await act(async()=>host.querySelector('[data-settings-entry="security"]').click());
    const unlock=[...host.querySelectorAll('button')].find(b=>b.textContent==='解锁本机账号');assert.ok(unlock);
    await act(async()=>unlock.click());
    assert.match(host.textContent,/隔离安卓身份/);
    assert.equal(host.querySelector('.workspace-ledger'),null);
    assert.equal(calls.filter(([,action])=>action==='finance').length,0);
    assert.deepEqual(calls.slice(-2),[['asset_access_action','unlock'],['identity_action','boot']]);
  } finally {await act(async()=>root.unmount());host.remove();}
});


test('cold boot mounts only the resolved account route, never the saved guest asset page',async()=>{
 window.localStorage.clear();
 window.localStorage.setItem('nanfeng.workspace-navigation.v1:guest',JSON.stringify({version:1,view:'portfolio'}));
 window.localStorage.setItem('nanfeng.workspace-navigation.v1:account:startup-owner:startup-device',JSON.stringify({version:1,view:'overview'}));
 let finishBoot;const calls=[];
 const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
  calls.push([command,args?.request?.action]);
  if(command==='build_capabilities')return {identity:true,platform:'android',foundationProbe:false};
  if(command==='identity_service_status')return 'ready';
  if(command==='identity_action'&&args.request.action==='boot')return new Promise(resolve=>{finishBoot=resolve});
  throw Error('unexpected startup request');
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(Identity,{bridge})));
  assert.ok(finishBoot);assert.equal(host.querySelector('.investment-workspace'),null,'pending local identity must not mount a temporary guest route');
  await act(async()=>finishBoot({mode:'remembered',profile:{authority:'fixture',user_id:'startup-owner',username:'startup-owner',device_id:'startup-device',email:'fixture@invalid',verified_ms:1},profiles:[],devices:[],access_id:'',finance:null,sample:null,preferences:null,message:''}));
  assert.ok(host.querySelector('.mobile-home'));assert.equal(host.querySelector('.asset-entry-gate'),null);
  assert.equal(calls.some(([command,action])=>command==='asset_access_action'&&action==='unlock'),false);
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear();}
});

test('a native build without identity support still opens its guest workspace',async()=>{
 const bridge={isAvailable:()=>true,invoke:async()=>({identity:false,platform:'android',foundationProbe:false})};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{await act(async()=>root.render(h(Identity,{bridge})));assert.ok(host.querySelector('.investment-workspace'));}
 finally{await act(async()=>root.unmount());host.remove();}
});
