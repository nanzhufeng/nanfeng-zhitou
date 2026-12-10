import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid/?workspace-preview', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node','ResizeObserver','MutationObserver']) {
  globalThis[name] = name === 'window' ? window : window[name];
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
globalThis.cancelAnimationFrame=window.cancelAnimationFrame.bind(window);
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
let storageQueue=Promise.resolve();
Object.defineProperty(window.navigator,'locks',{value:{request:(_name,callback)=>{const next=storageQueue.then(callback);storageQueue=next.catch(()=>{});return next;}}});
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { Identity } = await server.ssrLoadModule('/src/Identity.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('Android Google entry uses only the native picker; cancellation stays signed out', async()=>{
  const calls=[];
  const locked={mode:'locked',profile:null,profiles:[],sample:null,preferences:null,devices:[],message:'',error:null,access_id:'',finance:null};
  const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
    if(command==='build_capabilities')return {identity:true,platform:'android',foundationProbe:false};
    if(command==='identity_service_status')return 'offline';
    if(command==='identity_action'){
      calls.push(args.request);
      if(args.request.action==='boot')return locked;
      if(args.request.action==='google_login')return {...locked,error:'GOOGLE_LOGIN_CANCELLED'};
    }
    throw Error('Unexpected invocation: '+command);
  }};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try {
    await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(resolve=>setTimeout(resolve,30));});
    const click=async label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(e=>!e.closest('[hidden],[inert]')&&(e.textContent===label||e.getAttribute('aria-label')===label||[...e.querySelectorAll('span')].some(s=>s.textContent===label)));assert.ok(b,label);b.click();});
    await click('资产');await click('打开个人中心');await click('登录与账号管理');
    assert.ok(host.querySelector('.google-account-entry'));
    assert.equal(Boolean(host.querySelector('input[autocomplete="username"]')),false);
    assert.equal(Boolean(host.querySelector('input[type="password"]')),false);
    const button=host.querySelector('.google-account-button');assert.equal(button.disabled,false);
    await act(async()=>button.click());
    assert.deepEqual(calls.filter(c=>c.action!=='boot'),[{action:'google_login'}]);
    assert.ok(host.textContent.includes('已取消 Google 登录。'));
    assert.ok(host.querySelector('.investment-workspace.is-guest'));
  } finally {await act(async()=>root.unmount());host.remove();}
});

test('signed-in switch opens only the chooser, cancellation keeps the account, and logout never opens the chooser',async()=>{
 const profile=(id,name)=>({authority:'a'.repeat(32),user_id:id.repeat(32),username:name,email:id+'@example.invalid',device_id:'f'.repeat(32),verified_ms:1,expires_ms:9999999999999});
 const signed=(profile,lease)=>({mode:'online',profile,google_account:true,profiles:[],sample:null,preferences:null,devices:[],message:'',error:null,access_id:lease,finance:null});
 const guest={mode:'guest',profile:null,google_account:false,profiles:[],sample:null,preferences:null,devices:[],message:'',error:null,access_id:'',finance:null};
 const original=signed(profile('c','隔离账号甲'),'grant-a'),replacement=signed(profile('d','隔离账号乙'),'grant-b');
 let current=original,pickerCount=0;
 const calls=[];
 const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
  if(command==='build_capabilities')return {identity:true,platform:'android',foundationProbe:false};
  if(command==='identity_service_status')return 'ready';
  if(command==='asset_access_action')return {unlocked:false};
  if(command!=='identity_action')throw Error('Unexpected invocation: '+command);
  const action=args.request.action;calls.push(action);
  if(action==='google_login')return ++pickerCount===1?{...guest,error:'GOOGLE_LOGIN_CANCELLED'}:current=replacement;
  if(action==='logout')return current=guest;
  return current;
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=async label=>act(async()=>{
  const button=[...host.querySelectorAll('button')].find(e=>!e.closest('[hidden],[inert]')&&(e.getAttribute('aria-label')===label||e.textContent===label||[...e.querySelectorAll('span')].some(span=>span.textContent===label)));
  assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,10));
 });
 const openAccount=async()=>{await click('资产');await click('打开个人中心');await click('账号管理');};
 const actions=()=>calls.filter(action=>action==='google_login'||action==='logout');
 try{
  await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(resolve=>setTimeout(resolve,40));});
  await openAccount();assert.equal(calls.filter(action=>action==='check').length,1);
  await click('切换 Google 账号');assert.deepEqual(actions(),[]);
  await click('取消');assert.deepEqual(actions(),[]);
  await click('切换 Google 账号');await click('选择 Google 账号');
  assert.deepEqual(actions(),['google_login']);
  assert.match(host.querySelector('.google-account-details').textContent,/隔离账号甲/);
  assert.equal(host.querySelector('.workspace-ledger'),null);

  await click('切换 Google 账号');await click('选择 Google 账号');
  await openAccount();assert.match(host.querySelector('.google-account-details').textContent,/隔离账号乙/);
  assert.doesNotMatch(host.querySelector('.google-account-details').textContent,/隔离账号甲/);
  await click('退出登录');assert.deepEqual(actions(),['google_login','google_login']);
  await click('确认退出');assert.deepEqual(actions(),['google_login','google_login','logout']);
  assert.ok(host.querySelector('.investment-workspace.is-guest'));
 }finally{await act(async()=>root.unmount());host.remove()}
});


test('account details checks once on entry and renders the refreshed account details',async()=>{
 const profile={authority:'a'.repeat(32),user_id:'b'.repeat(32),username:'隔离账号',email:'original@example.invalid',device_id:'c'.repeat(32),verified_ms:1,expires_ms:9999999999999};
 const base={mode:'online',profile,profiles:[],google_account:true,sample:null,preferences:null,devices:[],message:'',error:null,access_id:'fixture',finance:null};
 const calls=[];
 let current=base;
 const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
  if(command==='build_capabilities')return {identity:true,platform:'android',foundationProbe:false};
  if(command==='identity_service_status')return 'ready';
  if(command==='asset_access_action')return {unlocked:false};
  if(command==='identity_action'){
   calls.push(args.request.action);
   if(args.request.action==='check')current={...base,profile:{...profile,email:'updated@example.invalid'}};
   return current;
  }
  throw Error('Unexpected invocation: '+command);
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(resolve=>setTimeout(resolve,40));});
  const click=async label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(e=>!e.closest('[hidden],[inert]')&&(e.textContent===label||e.getAttribute('aria-label')===label));assert.ok(b,label);b.click();await new Promise(resolve=>setTimeout(resolve,10));});
  await click('资产');await click('打开个人中心');await click('账号管理');
  assert.equal(calls.filter(action=>action==='check').length,1);
  assert.deepEqual([...host.querySelectorAll('.google-account-details button span')].map(e=>e.textContent),['切换 Google 账号','退出登录']);
  assert.equal(host.querySelector('.google-account-email').textContent,'updated@example.invalid');
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('remembered Google identity reopens the same saved watchlist after rebuilding and never opens private assets',async()=>{
 const {writeOrdinaryWatchlist,ordinaryWatchlistKey}=await server.ssrLoadModule('/src/ordinaryWatchlistStore.ts');
 const namespace='account:持久账号',storageKey=ordinaryWatchlistKey(namespace),previous=window.localStorage.getItem(storageKey);
 window.localStorage.removeItem(storageKey);
 writeOrdinaryWatchlist(window.localStorage,namespace,0,{id:'US:MSFT:USD:stock',name:'持久化测试自选',symbol:'MSFT',venue:'US',currency:'USD',kind:'stock'},true,1000);
 const saved=window.localStorage.getItem(storageKey),calls=[];
 const profile={authority:'a'.repeat(32),user_id:'e'.repeat(32),username:'持久账号',email:'persist@example.invalid',device_id:'f'.repeat(32),verified_ms:1000,expires_ms:9000000000000};
 const remembered={mode:'remembered',profile,google_account:true,profiles:[],sample:null,preferences:null,devices:[],message:'',error:null,access_id:'',finance:null};
 const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
  if(command==='build_capabilities')return {identity:true,platform:'android',foundationProbe:false};
  if(command==='identity_service_status')return 'offline';
  if(command==='identity_action'){calls.push(args.request.action);if(args.request.action==='check')throw Error('ASSET_ACCESS_LOCKED');if(args.request.action==='configuration_backup'){assert.equal(args.request.operation.action,'status');return {...remembered,profile:null,google_account:false,error:'ASSET_ACCESS_CHANGED'};}assert.equal(args.request.action,'boot');return remembered;}
  throw Error('unexpected command '+command);
 }};
 try{
  for(let rebuild=0;rebuild<2;rebuild++){
   if(rebuild===1)remembered.profile={...profile,username:'已修改显示姓名'};
   const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
   try{
    await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(r=>setTimeout(r,35));});
    await act(async()=>host.querySelector('.mobile-bottom-nav [aria-label="自选"]').click());
    assert.ok(host.querySelector('.watchlist-quotes-table')?.textContent.includes('持久化测试自选'));
    assert.equal(Boolean(host.querySelector('.workspace-ledger')),false,'remembering an account does not grant financial access');
    assert.equal(window.localStorage.getItem(storageKey),saved,'rebuilding never overwrites the saved list');
    assert.equal(host.textContent.includes('资产已锁定，请重新验证。'),false);
    if(rebuild===0){
     const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(e=>!e.closest('[hidden],[inert]')&&(e.getAttribute('aria-label')===label||e.textContent===label||[...e.querySelectorAll('span')].some(s=>s.textContent===label)));assert.ok(button,label);button.click();await new Promise(r=>setTimeout(r,10));});
     await click('资产');await click('打开个人中心');await click('账号管理');
     assert.equal(Boolean(host.querySelector('.investment-workspace.is-guest')),false,'asset authorization loss must not sign out a remembered Google account');
     assert.equal(Boolean(host.querySelector('.workspace-ledger')),false);
     assert.equal(Boolean(host.querySelector('.workspace-operation-feedback')),false,'asset expiry is handled by the asset entry, without a global process banner');
     assert.equal(window.localStorage.getItem(storageKey),saved);
    }

   }finally{await act(async()=>root.unmount());host.remove();}
  }
  assert.deepEqual(calls.filter(action=>action!=='configuration_backup'),['boot','boot']);
 }finally{if(previous===null)window.localStorage.removeItem(storageKey);else window.localStorage.setItem(storageKey,previous);}
});
