import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://navigation-fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
const browserGlobals=['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node','innerWidth','innerHeight'];
for(const name of browserGlobals)globalThis[name]=name==='window'?window:window[name];
globalThis.MutationObserver=window.MutationObserver;
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
globalThis.cancelAnimationFrame=window.cancelAnimationFrame.bind(window);
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
// Navigation restoration is independent of public market availability.
globalThis.fetch=window.fetch=async()=>{throw Error('Offline navigation fixture')};
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
const props={profile:{username:'navigation-fixture',email:'fixture@local.invalid',device_id:'fixture-device',verified_ms:1},guest:true,busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){}};
async function mount(overrides={},Component=InvestmentWorkspace){
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 await act(async()=>{root.render(h(Component,{...props,...overrides}));await new Promise(resolve=>setTimeout(resolve,0));});
 return {host,root,async close(){await act(async()=>root.unmount());host.remove();}};
}
async function clickNav(app,label){const button=app.host.querySelector(`.mobile-bottom-nav button[aria-label="${label}"]`);assert.ok(button);await act(async()=>button.dispatchEvent(new MouseEvent('click',{bubbles:true})));}
const selected=app=>app.host.querySelector('.mobile-bottom-nav [aria-current="page"]')?.getAttribute('aria-label');

test('normal public navigation returns to the same module after renderer reconstruction',async()=>{
 window.localStorage.clear();
 let app=await mount();
 try{
  assert.equal(selected(app),'首页');await clickNav(app,'自选');assert.equal(selected(app),'自选');
  await app.close();app=await mount();assert.equal(selected(app),'自选','reconstruction must keep the explicitly selected public module');
 }finally{await app.close();}
});

test('guest and account navigation remain separate through an in-place identity change',async()=>{
 window.localStorage.clear();const app=await mount();
 const accountProps={...props,guest:false,profile:{...props.profile,username:'second-fixture'}};
 try{
  await clickNav(app,'自选');
  await act(async()=>app.root.render(h(InvestmentWorkspace,accountProps)));assert.equal(selected(app),'首页');
  await clickNav(app,'市场');assert.equal(selected(app),'市场');
  await act(async()=>app.root.render(h(InvestmentWorkspace,props)));assert.equal(selected(app),'自选');
  await app.close();const account=await mount(accountProps);
  try{assert.equal(selected(account),'市场');}finally{await account.close();}
 }finally{if(app.host.isConnected)await app.close();}
});

test('unsupported or malformed navigation records cannot restore an arbitrary route',async()=>{
 for(const value of [JSON.stringify({version:2,view:'watchlist'}),JSON.stringify({version:1,view:'not-a-route'}),JSON.stringify({version:1,view:'watchlist',access_id:'untrusted'}),'not-json','x'.repeat(513)]){
  window.localStorage.clear();window.localStorage.setItem('nanfeng.workspace-navigation.v1:guest',value);
  const app=await mount();try{assert.equal(selected(app),'首页');await clickNav(app,'自选');assert.equal(selected(app),'自选');}finally{await app.close();}
 }
});

test('asset module restoration retains the Android lock gate after device authentication is cancelled',async()=>{
 window.localStorage.clear();let app=await mount();
 const accountProps={guest:false,windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}}};const calls=[];
 try{
  await app.close();app=await mount(accountProps);await clickNav(app,'资产');assert.equal(selected(app),'资产');await app.close();
  globalThis.isTauri=true;
  window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
   calls.push({command,action:args?.request?.action});
   if(command==='build_capabilities')return {platform:'android',assetAccess:true};
   if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'device_credential',reason:args?.request?.action==='unlock'?'native_auto_cancelled':'locked'};
   if(command==='ordinary_research_action')return {ordinary_securities:[]};
   throw Error('Unsupported fixture command');
  }};
  app=await mount({...accountProps,ledger:()=>h('div',{'data-sensitive':'true'},'PRIVATE CONTENT MUST STAY LOCKED')});
  assert.equal(selected(app),'资产');assert.ok(app.host.querySelector('[aria-label="资产访问入口"]'));assert.equal(app.host.querySelector('[data-sensitive]'),null);
  assert.equal(calls.filter(row=>row.command==='asset_access_action'&&row.action==='unlock').length,1,'system authentication is offered once');
  assert.ok(!calls.some(row=>row.command==='identity_action'||row.action==='lock'));
  assert.ok(calls.some(row=>row.command==='asset_access_action'&&row.action==='status'));
 }finally{if(app.host.isConnected)await app.close();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});

test('settings module restores without a pending logout or confirmation',async()=>{
 window.localStorage.clear();let app=await mount();
 try{
  await clickNav(app,'资产');
  const avatar=app.host.querySelector('button[aria-label="打开个人中心"]');
  assert.ok(avatar);await act(async()=>avatar.click());
  const settings=[...app.host.querySelectorAll('button')].find(button=>!button.closest('[hidden],[inert]')&&button.textContent.trim()==='设置');
  assert.ok(settings);await act(async()=>settings.click());
  assert.deepEqual(JSON.parse(window.localStorage.getItem('nanfeng.workspace-navigation.v1:guest')),{version:1,view:'settings'});
  await app.close();app=await mount();assert.equal(selected(app),undefined);
  assert.equal(app.host.querySelector('.settings-reference-page .workspace-page-heading h1')?.textContent,'设置');
  assert.equal(Boolean(app.host.querySelector('.workspace-logout-confirm')),false);
  assert.equal(Boolean(app.host.querySelector('dialog[open], [role="alertdialog"]:not([hidden])')),false);
 }finally{await app.close();}
});

test('navigation remains usable when its own local storage is unavailable',async()=>{
 window.localStorage.clear();const storage=window.localStorage;
 const get=storage.getItem.bind(storage),set=storage.setItem.bind(storage);
 Object.defineProperty(storage,'getItem',{configurable:true,value:key=>{if(key.startsWith('nanfeng.workspace-navigation.v1:'))throw Error('fixture storage unavailable');return get(key);}});
 Object.defineProperty(storage,'setItem',{configurable:true,value:(key,value)=>{if(key.startsWith('nanfeng.workspace-navigation.v1:'))throw Error('fixture storage unavailable');return set(key,value);}});
 const app=await mount();
 try{assert.equal(selected(app),'首页');await clickNav(app,'自选');assert.equal(selected(app),'自选');assert.equal(get('nanfeng.workspace-navigation.v1:guest'),null);}
 finally{await app.close();Object.defineProperty(storage,'getItem',{configurable:true,value:get});Object.defineProperty(storage,'setItem',{configurable:true,value:set});}
});

test('a separate DOM window and independently loaded module restore only the saved module record',async()=>{
 window.localStorage.clear();const original=await mount();let record;
 try{await clickNav(original,'自选');record=window.localStorage.getItem('nanfeng.workspace-navigation.v1:guest');assert.deepEqual(JSON.parse(record),{version:1,view:'watchlist'});}finally{await original.close();}
 const freshWindow=new Window({url:'http://navigation-fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
 const bind=current=>{for(const name of browserGlobals)globalThis[name]=name==='window'?current:current[name];};
 let freshServer,fresh;
 try{
  bind(freshWindow);freshWindow.localStorage.setItem('nanfeng.workspace-navigation.v1:guest',record);
  freshServer=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
  const module=await freshServer.ssrLoadModule('/src/InvestmentWorkspace.tsx');fresh=await mount({},module.InvestmentWorkspace);
  assert.equal(selected(fresh),'自选');assert.equal(fresh.host.ownerDocument,freshWindow.document);assert.equal(freshWindow.__TAURI_INTERNALS__,undefined);
 }finally{if(fresh)await fresh.close();if(freshServer)await freshServer.close();await freshWindow.happyDOM.close();bind(window);}
});

test('asset broker and fund peer sources share the current reading position',async()=>{
 const app=await mount({guest:false,ledger:()=>h('div',null,'ASSET FIXTURE')});try{
  await clickNav(app,'资产');const main=app.host.querySelector('.investment-main');
  const source=async label=>{
   const select=app.host.querySelector('button[aria-label="资产平台"]');assert.ok(select);
   await act(async()=>select.click());
   const option=[...app.host.querySelectorAll('[role="option"]')].find(item=>item.textContent.trim()===label);
   assert.ok(option);await act(async()=>option.click());
  };
  main.scrollTop=173;await source('基金');assert.equal(app.host.querySelector('.investment-workspace').dataset.page,'funds');assert.equal(main.scrollTop,173);assert.equal(app.host.querySelector('.investment-workspace').dataset.bottomNavigation,'visible');
  main.scrollTop=249;await source('东方财富');assert.equal(app.host.querySelector('.investment-workspace').dataset.page,'portfolio');assert.equal(main.scrollTop,249);
  await source('盈透');assert.equal(main.scrollTop,249);await source('基金');assert.equal(main.scrollTop,249);
 }finally{await app.close()}
});
