import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Explicit synthetic Native boundary: no real account, database, market or private assets.
const browser=new Window({url:'http://research-workspace.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node','ResizeObserver','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.innerWidth=browser.innerWidth;globalThis.innerHeight=browser.innerHeight;globalThis.getComputedStyle=browser.getComputedStyle.bind(browser);globalThis.requestAnimationFrame=callback=>browser.requestAnimationFrame(callback);globalThis.IS_REACT_ACT_ENVIRONMENT=true;
browser.HTMLElement.prototype.scrollIntoView=function(){};
const{createElement:h,act}=await import('react');const{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const{InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const props={guest:true,profile:{username:'访客',email:'',device_id:''},busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){}};
async function click(host,label){const buttons=[...host.querySelectorAll('button')].filter(e=>!e.closest('[hidden]')&&(e.getAttribute('aria-label')===label||e.textContent.trim()===label));assert.equal(buttons.length,1,'one visible '+label);assert.ok(!buttons[0].disabled);await act(async()=>{buttons[0].click();await new Promise(r=>setTimeout(r,25))});}
test('source pending hides Add; topbar search survives source resolution and ready Add stays stable',async()=>{
 browser.localStorage.clear();globalThis.isTauri=true;browser.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener(){}};
 let release;const status=new Promise(r=>release=r);
 browser.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback(){return 1},invoke:async(command,args)=>{
  if(command.startsWith('plugin:event|'))return 1;
  if(command==='ordinary_backup_action')return status;
  throw Error('Synthetic boundary excludes '+command);
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>{root.render(h(InvestmentWorkspace,props));await new Promise(r=>setTimeout(r,30))});
  await click(host.querySelector('.mobile-bottom-nav'),'自选');
  assert.equal([...host.querySelectorAll('button')].filter(e=>!e.closest('[hidden]')&&e.textContent.trim()==='添加自选').length,0,'Add is unavailable until source ready');
  await click(host.querySelector('.mobile-bottom-nav'),'首页');
  await click(host,'打开证券搜索');
  assert.ok(host.querySelector('.security-search-add:not([hidden])'));
  assert.match(host.textContent,/普通来源未核实/);
  await act(async()=>{release({namespace:'guest',readonly:false,active:null,pending:false,workspaces:[]});await new Promise(r=>setTimeout(r,30))});
  assert.ok(host.querySelector('.security-search-add:not([hidden])'),'topbar search intent is reapplied after source resolution');
  assert.doesNotMatch(host.textContent,/普通来源未核实/);
  await click(host,'返回自选');
  assert.equal(host.querySelector('.investment-workspace').dataset.page,'overview','topbar search returns to its actual origin');
  await click(host.querySelector('.mobile-bottom-nav'),'自选');await click(host,'添加自选');
  await act(async()=>{await new Promise(r=>setTimeout(r,50))});
  assert.ok(host.querySelector('.security-search-add:not([hidden])'),'ready search remains open');
 }finally{release({namespace:'guest',readonly:false,active:null,pending:false,workspaces:[]});await act(async()=>root.unmount());host.remove();delete browser.__TAURI_INTERNALS__;delete browser.__TAURI_EVENT_PLUGIN_INTERNALS__;delete globalThis.isTauri;}
});
test('security detail exposes report, metrics and cash tabs through the financial primary page',async()=>{
 browser.localStorage.clear();globalThis.isTauri=true;browser.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener(){}};
 browser.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback(){return 1},invoke:async(command,args)=>{
  if(command.startsWith('plugin:event|'))return 1;
  if(command==='ordinary_backup_action')return {namespace:args.request.namespace,readonly:false,active:null,pending:false,workspaces:[]};
  throw Error('Synthetic route-only boundary excludes '+command);
 }};
 const {writeOrdinaryWatchlist}=await server.ssrLoadModule('/src/ordinaryWatchlistStore.ts');
 writeOrdinaryWatchlist(browser.localStorage,'guest',0,{id:'US:MSFT:USD:stock',symbol:'MSFT',name:'微软',venue:'US',currency:'USD',kind:'stock'},true);
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>{root.render(h(InvestmentWorkspace,props));await new Promise(r=>setTimeout(r,30))});
  await click(host.querySelector('.mobile-bottom-nav'),'自选');
  const row=host.querySelector('.watchlist-quote-row');assert.ok(row);await act(async()=>{row.click();await new Promise(r=>setTimeout(r,30))});
  assert.equal([...host.querySelectorAll('button')].filter(e=>!e.closest('[hidden]')&&e.textContent.trim()==='财务报表').length,0,'financial tabs are absent on overview');
  await click(host,'财务');await click(host,'财务报表');assert.ok(host.querySelector('.security-overview'));
  await click(host,'财务指标');await click(host,'每股现金质量');assert.ok(host.querySelector('[aria-label="每股现金质量"]'));
 }finally{await act(async()=>root.unmount());host.remove();delete browser.__TAURI_INTERNALS__;delete browser.__TAURI_EVENT_PLUGIN_INTERNALS__;delete globalThis.isTauri;}
});
