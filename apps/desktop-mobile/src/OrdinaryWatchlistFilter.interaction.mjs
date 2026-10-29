import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://filter-fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,ws:false},appType:'custom'});
const {OrdinaryWatchlist}=await server.ssrLoadModule('/src/OrdinaryWatchlist.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
const view={revision:7,entries:[{id:'US:SYNUSA:USD:stock',symbol:'SYNUSA',name:'Synthetic US fixture',venue:'US',currency:'USD',kind:'stock',changed_ms:1},{id:'HK:SYNHK:HKD:etf',symbol:'SYNHK',name:'Synthetic HK fixture',venue:'HK',currency:'HKD',kind:'etf',changed_ms:2}]};
let follows=0;const watchlist={state:{view,busy:false,error:'',notice:''},readonly:false,refresh(){},async setFollowed(){follows++;return true;}};
async function mount(namespace='guest',overrides={}){
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 await act(async()=>root.render(h(OrdinaryWatchlist,{namespace,watchlist,onResearch(){},...overrides})));
 if(!host.querySelector('input[aria-label="搜索自选证券"]'))await act(async()=>[...host.querySelectorAll('button')].find(button=>button.textContent==='管理').click());
 return {host,root,async close(){await act(async()=>root.unmount());host.remove();}};
}
const field=app=>app.host.querySelector('input[aria-label="搜索自选证券"]');
async function search(app,value){await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(field(app),value);field(app).dispatchEvent(new Event('input',{bubbles:true}));});}
test('normal watchlist search survives component reconstruction without changing followed facts',async()=>{
 window.localStorage.clear();const before=structuredClone(view);let app=await mount();
 try{
  await search(app,'HK');assert.equal(app.host.querySelectorAll('[aria-label="已关注证券"] article').length,1);
  await app.close();app=await mount();assert.equal(field(app).value,'HK');assert.equal(app.host.querySelectorAll('[aria-label="已关注证券"] article').length,1);
  assert.deepEqual(view,before);assert.equal(follows,0);
 }finally{await app.close();}
});

test('in-place ordinary namespace changes preserve each filter and never change watched facts',async()=>{
 window.localStorage.clear();const raw=JSON.stringify({version:1,...view});window.localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',raw);
 const app=await mount();
 try{
  await search(app,'HK');await act(async()=>app.root.render(h(OrdinaryWatchlist,{namespace:'account:second-fixture',watchlist,onResearch(){}})));assert.equal(field(app).value,'');
  await search(app,'US');await act(async()=>app.root.render(h(OrdinaryWatchlist,{namespace:'guest',watchlist,onResearch(){}})));assert.equal(field(app).value,'HK');
  assert.equal(window.localStorage.getItem('nanfeng.ordinary-watchlist.v1:guest'),raw);assert.equal(follows,0);
 }finally{await app.close();}
});

test('invalid filter data falls back to the full list without overwriting followed securities',async()=>{
 for(const value of ['not-json',JSON.stringify({version:2,query:'HK'}),JSON.stringify({version:1,query:'HK',revision:99}),JSON.stringify({version:1,query:'x'.repeat(257)}),'x'.repeat(2049)]){
  window.localStorage.clear();window.localStorage.setItem('nanfeng.ordinary-watchlist-filter.v1:guest',value);
  const app=await mount();try{assert.equal(field(app).value,'');assert.equal(app.host.querySelectorAll('[aria-label="已关注证券"] article').length,2);assert.equal(follows,0);}finally{await app.close();}
 }
});

test('a readonly ordinary source still allows its display filter without changing its revision',async()=>{
 window.localStorage.clear();const before=structuredClone(view);let app=await mount('guest',{watchlist:{...watchlist,readonly:true}});
 try{
  await search(app,'HK');assert.equal(app.host.querySelector('button[type="submit"]').disabled,true);await app.close();app=await mount('guest',{watchlist:{...watchlist,readonly:true}});
  assert.equal(field(app).value,'HK');assert.deepEqual(view,before);assert.equal(follows,0);
 }finally{await app.close();}
});

test('own filter storage failure preserves live searching and never calls the followed writer',async()=>{
 window.localStorage.clear();const storage=window.localStorage,get=storage.getItem.bind(storage),set=storage.setItem.bind(storage);
 Object.defineProperty(storage,'getItem',{configurable:true,value:key=>{if(key.startsWith('nanfeng.ordinary-watchlist-filter.v1:'))throw Error('fixture storage unavailable');return get(key);}});
 Object.defineProperty(storage,'setItem',{configurable:true,value:(key,value)=>{if(key.startsWith('nanfeng.ordinary-watchlist-filter.v1:'))throw Error('fixture storage unavailable');return set(key,value);}});
 const app=await mount();try{await search(app,'HK');assert.equal(field(app).value,'HK');assert.equal(app.host.querySelectorAll('[aria-label="已关注证券"] article').length,1);assert.equal(follows,0);}
 finally{await app.close();Object.defineProperty(storage,'getItem',{configurable:true,value:get});Object.defineProperty(storage,'setItem',{configurable:true,value:set});}
});

test('clearing the normal filter keeps the complete list after reconstruction',async()=>{
 window.localStorage.clear();const before=structuredClone(view);let app=await mount();
 try{
  await search(app,'HK');await search(app,'');assert.equal(app.host.querySelectorAll('[aria-label="已关注证券"] article').length,2);
  await app.close();app=await mount();assert.equal(field(app).value,'');assert.equal(app.host.querySelectorAll('[aria-label="已关注证券"] article').length,2);assert.deepEqual(view,before);assert.equal(follows,0);
 }finally{await app.close();}
});


test('removed stock/fund entrances leave all followed kinds available and only market filtering',async()=>{
 window.localStorage.clear();const before=structuredClone(view),calls=follows,app=await mount();
 try{
  assert.equal(app.host.querySelector('nav[aria-label="自选类别"]'),null);
  const market=app.host.querySelector('nav[aria-label="自选市场"]');
  assert.deepEqual([...market.querySelectorAll('button')].map(e=>e.textContent),['全部','港股','美股','A股']);
  const rows=()=>[...app.host.querySelectorAll('[data-security-id]')].map(e=>e.dataset.securityId);
  assert.deepEqual(rows(),view.entries.map(e=>e.id));
  await act(async()=>[...market.querySelectorAll('button')].find(e=>e.textContent==='港股').click());assert.deepEqual(rows(),[view.entries[1].id]);
  await act(async()=>[...market.querySelectorAll('button')].find(e=>e.textContent==='全部').click());assert.deepEqual(rows(),view.entries.map(e=>e.id));
  assert.deepEqual(view,before);assert.equal(follows,calls);
 }finally{await app.close();}
});
