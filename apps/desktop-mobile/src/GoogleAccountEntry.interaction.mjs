import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid/?workspace-preview', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'HTMLInputElement', 'HTMLSelectElement', 'HTMLTextAreaElement', 'Event', 'MouseEvent', 'Node','ResizeObserver']) {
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
    await click('资产');await click('打开个人中心');await click('设置');await click('账号与安全');await click('登录设备');await click('登录与账号管理');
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



test('verified Google avatar reaches actual asset topbar and updated identity removes the account image',async()=>{
 const photo='data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aZ9sAAAAASUVORK5CYII=';
 const profile={authority:'a'.repeat(32),user_id:'b'.repeat(32),username:'头像甲',email:'avatar@example.invalid',device_id:'c'.repeat(32),verified_ms:1,expires_ms:9999999999999};
 const base={mode:'online',profile,profiles:[],google_account:true,google_avatar:photo,sample:null,preferences:null,devices:[],message:'已读取当前身份加密账本。',error:null,access_id:'fixture',finance:null};
 let current=base;const calls=[];
 const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
  if(command==='build_capabilities')return {identity:true,platform:'android',foundationProbe:false};
  if(command==='identity_service_status')return 'ready';
  if(command==='asset_access_action')return {unlocked:false};
  if(command==='identity_action'){calls.push(args.request.action);return current;}
  throw Error('Unexpected invocation: '+command);
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(resolve=>setTimeout(resolve,40));});
  const click=async label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(e=>!e.closest('[hidden],[inert]')&&(e.textContent===label||e.getAttribute('aria-label')===label||[...e.querySelectorAll('span')].some(s=>s.textContent===label)));assert.ok(b,label);b.click();await new Promise(r=>setTimeout(r,10));});
  await click('资产');
  assert.equal(host.querySelector('.mobile-avatar img')?.getAttribute('src'),photo);
  assert.equal(Boolean(host.querySelector('img[src="/design/avatar.png"]')),false);
  assert.equal(host.textContent.includes('已读取当前身份加密账本。'),false,'internal read-success text is never displayed');
  assert.equal(Boolean(host.querySelector('.workspace-session-status')),false,'normal verified session has no explanatory status strip');
  await click('打开个人中心');await click('账号管理');
  assert.equal(host.querySelector('.google-account-avatar img')?.getAttribute('src'),photo);
  current={...base,google_avatar:null};await click('检查连接');await click('资产');
  assert.equal(Boolean(host.querySelector('.mobile-avatar img')),false);assert.ok(host.querySelector('.mobile-avatar').textContent.includes('头'));
  await click('打开个人中心');await click('账号管理');current={...base,error:'连接失败，请重试。'};await click('检查连接');assert.ok(host.querySelector('.workspace-feedback [role="alert"]')?.textContent.includes('连接失败，请重试。'));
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
     await click('资产');await click('打开个人中心');await click('账号管理');await click('检查连接');
     assert.equal(Boolean(host.querySelector('.investment-workspace.is-guest')),false,'asset authorization loss must not sign out a remembered Google account');
     assert.equal(Boolean(host.querySelector('.workspace-ledger')),false);
     assert.equal(Boolean(host.querySelector('.workspace-operation-feedback')),false,'asset expiry is handled by the asset entry, without a global process banner');
     assert.equal(window.localStorage.getItem(storageKey),saved);
    }

   }finally{await act(async()=>root.unmount());host.remove();}
  }
  assert.deepEqual(calls.filter(action=>action!=='configuration_backup'),['boot','check','boot']);
 }finally{if(previous===null)window.localStorage.removeItem(storageKey);else window.localStorage.setItem(storageKey,previous);}
});
