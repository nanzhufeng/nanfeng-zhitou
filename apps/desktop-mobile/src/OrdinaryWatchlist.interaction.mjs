import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window = new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','KeyboardEvent','Node'])globalThis[key]=key==='window'?window:window[key];
const locks={request:async(_key,fn)=>fn()};
Object.defineProperty(globalThis,'navigator',{value:{locks,userAgent:'fixture'},configurable:true});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const {readOrdinaryWatchlist,writeOrdinaryWatchlist,ordinaryWatchlistKey}=await server.ssrLoadModule('/src/ordinaryWatchlistStore.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const props={guest:true,profile:{username:'alice',email:'alice@local.invalid',device_id:'fixture'},busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){}};
async function fixture(run){window.localStorage.clear();const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>root.render(h(InvestmentWorkspace,props)));await run(host,root)}finally{await act(async()=>root.unmount());host.remove();}}
async function press(button){assert.ok(button);await act(async()=>button.click())}
async function input(host,label,value){await act(async()=>{const e=host.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}))})}
const route=(host,name)=>[...host.querySelector('[aria-label="常用功能导航"]').querySelectorAll('button')].find(b=>b.textContent===name);
async function add(host){await input(host,'自选证券代码','SAME');await input(host,'自选证券名称','本地公司');await act(async()=>host.querySelector('form[aria-label="添加本地自选"]').dispatchEvent(new window.Event('submit',{bubbles:true,cancelable:true})))}
test('guest adds without finance access, home shares list, restart persists and removal persists',async()=>fixture(async(host,root)=>{
  await press(route(host,'自选'));await add(host);assert.equal(readOrdinaryWatchlist(window.localStorage,'guest').entries.length,1);
  await press(route(host,'首页'));assert.equal(host.querySelectorAll('[aria-label="我的关注"] .home-followed-row').length,1);assert.match(host.querySelector('[aria-label="我的关注"] .home-company-open').textContent,/本地公司.*SAME/);
  await act(async()=>root.render(null));await act(async()=>root.render(h(InvestmentWorkspace,props)));
  assert.equal(host.querySelectorAll('[aria-label="我的关注"] .home-followed-row').length,1);
  await press(route(host,'资产'));const asset=host.querySelector('[aria-label="访客模块工作区"]');assert.ok(asset);assert.match(asset.textContent,/私人资料未解锁/);assert.equal(asset.querySelector('[aria-label="添加本地自选"]'),null);assert.doesNotMatch(asset.textContent,/SAME|本地公司/);
  await press(route(host,'自选'));await press(host.querySelector('.watchlist-toolbar-actions > button:nth-child(2)'));await press(host.querySelector('[aria-label="已关注证券"] .ordinary-watchlist-remove'));assert.equal(readOrdinaryWatchlist(window.localStorage,'guest').entries.length,0);
}));
test('ordinary watchlist stays usable with financial privacy hidden and accounts do not inherit guest entries',async()=>fixture(async(host,root)=>{
  await press(route(host,'自选'));await add(host);
  await act(async()=>root.render(h(InvestmentWorkspace,{...props,guest:false,preferences:{revision:1,feature_review:{},hide_financial_data:true},ledger:()=>h('div',{},'PRIVATE-ASSET-SECRET')})));
  assert.equal(host.querySelector('[aria-label="已关注证券"]').querySelectorAll('article').length,0);assert.doesNotMatch(host.textContent,/PRIVATE-ASSET-SECRET/);
  await add(host);assert.equal(readOrdinaryWatchlist(window.localStorage,'account:alice').entries.length,1);
  await act(async()=>root.render(h(InvestmentWorkspace,{...props,guest:false,profile:{...props.profile,username:'bob'}})));
  assert.equal(host.querySelector('[aria-label="已关注证券"]').querySelectorAll('article').length,0);
  assert.equal(readOrdinaryWatchlist(window.localStorage,'guest').entries.length,1);
}));
test('storage rejects damaged records, preserves them, rejects stale revisions and strips extra inputs',()=>{
  const data=new Map(),storage={getItem:key=>data.get(key)??null,setItem:(key,value)=>data.set(key,value)};
  const s={id:'US:SAME:USD:stock',symbol:'SAME',name:'company',venue:'US',currency:'USD',kind:'stock',api_key:'must-not-store'};
  writeOrdinaryWatchlist(storage,'guest',0,s,true,1);assert.doesNotMatch(storage.getItem(ordinaryWatchlistKey('guest')),/api_key|must-not-store/);
  assert.throws(()=>writeOrdinaryWatchlist(storage,'guest',0,s,false,2),/其他窗口/);
  assert.equal(writeOrdinaryWatchlist(storage,'guest',1,s,true,3).revision,1);
  data.set(ordinaryWatchlistKey('guest'),'damaged');assert.throws(()=>readOrdinaryWatchlist(storage,'guest'));assert.throws(()=>writeOrdinaryWatchlist(storage,'guest',1,s,false));assert.equal(storage.getItem(ordinaryWatchlistKey('guest')),'damaged');
});
test('failed persistence never claims success and refresh is required before another mutation',async()=>fixture(async host=>{
  const original=locks.request;locks.request=async()=>{throw Error('quota fixture')};
  try{await press(route(host,'自选'));await add(host);assert.match(host.querySelector('[role="alert"]').textContent,/保存结果未核实/);assert.equal(readOrdinaryWatchlist(window.localStorage,'guest').entries.length,0);assert.equal(host.querySelector('button[type="submit"]').disabled,true)}finally{locks.request=original}
  await press([...host.querySelectorAll('button')].find(b=>b.textContent==='管理自选'));await press([...host.querySelectorAll('button')].find(b=>b.textContent==='刷新自选'));await add(host);assert.equal(readOrdinaryWatchlist(window.localStorage,'guest').entries.length,1);
}));
test('queued mutation from an old identity cannot write after guest-account-guest switching',async()=>fixture(async(host,root)=>{
  const original=locks.request;let execute,finish;
  locks.request=(_key,fn)=>new Promise(resolve=>{execute=fn;finish=resolve});
  try{
    await press(route(host,'自选'));await input(host,'自选证券代码','SAME');await input(host,'自选证券名称','公司');
    await act(async()=>{host.querySelector('form[aria-label="添加本地自选"]').dispatchEvent(new window.Event('submit',{bubbles:true,cancelable:true}));});
    await act(async()=>root.render(h(InvestmentWorkspace,{...props,guest:false})));
    await act(async()=>root.render(h(InvestmentWorkspace,props)));
    await act(async()=>{assert.throws(execute,/身份已切换/);finish(undefined)});
    assert.equal(readOrdinaryWatchlist(window.localStorage,'guest').entries.length,0);
    assert.equal(readOrdinaryWatchlist(window.localStorage,'account:alice').entries.length,0);
    assert.equal(host.querySelector('[role="alert"]'),null);
  }finally{locks.request=original}
}));
test('storage quota error preserves previous data and never overwrites another owner',()=>{
  const previous=JSON.stringify({version:1,revision:0,entries:[]});
  const storage={getItem:()=>previous,setItem:()=>{throw Error('quota')}};
  const s={id:'HK:SAME:HKD:stock',symbol:'SAME',name:'company',venue:'HK',currency:'HKD',kind:'stock'};
  assert.throws(()=>writeOrdinaryWatchlist(storage,'guest',0,s,true,1),/quota/);
  assert.equal(storage.getItem(),previous);
});

test('unsaved watchlist addition survives navigation and participates in the existing close guard',async()=>fixture(async(host,root)=>{
 let closeRequest,prevented=false,exits=0;
 const windowLifecycle={onCloseRequested:async callback=>{closeRequest=callback;return()=>{};},exit:async()=>{exits++;}};
 await act(async()=>root.render(h(InvestmentWorkspace,{...props,windowLifecycle})));
 await press(route(host,'自选'));await input(host,'自选证券代码','SYN-DRAFT');await input(host,'自选证券名称','尚未保存的合成证券');
 await press(route(host,'市场'));await act(async()=>closeRequest({preventDefault(){prevented=true;}}));
 assert.equal(prevented,true);assert.equal(exits,0);assert.match(host.querySelector('[aria-label="退出南枫智投"]').textContent,/自选添加输入尚未保存/);
 await press([...host.querySelectorAll('button')].find(b=>b.textContent==='继续编辑'));await press(route(host,'自选'));
 assert.equal(host.querySelector('[aria-label="自选证券代码"]').value,'SYN-DRAFT');assert.equal(host.querySelector('[aria-label="自选证券名称"]').value,'尚未保存的合成证券');
 assert.equal(readOrdinaryWatchlist(window.localStorage,'guest').entries.length,0);
}));
