import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false}});
for(const key of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AssetOverview}=await server.ssrLoadModule('/src/AssetOverview.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
const current={query:{currency:'USD',at_ms:1000,known_ms:1000},fingerprint:'source',rows:[{account:'a',label:'账户A',currency:'USD'}]};
const snapshot={account:{id:'a',label:'账户A',currency:'USD'},as_of_ms:1001,securities:[{instrument:'i',symbol:'TEST'}],view:{cash:'12.5',cash_fact_balance:'12.5',positions:[{instrument:'i',settled_quantity:'2',unsettled_quantity:'1',book_cost:'40',average_cost:'20',realized_pnl:'7'}]}};
async function fixture(request,run){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const props={current,owner:'owner',revision:1,assets:null,netAssets:null,liabilities:null,sourceStatus:'来源已核验',request};try{await act(async()=>root.render(h(AssetOverview,props)));await run(host,root,props);}finally{await act(async()=>root.unmount());host.remove();}}
test('asset page reads per-account positions through the existing native snapshot and Figures',async()=>{
 const operations=[];await fixture(async r=>{operations.push(r);return {snapshot};},async host=>{
  assert.deepEqual(operations,[{action:'read',account:'a'}]);
  const area=host.querySelector('[aria-label="资产持仓"]');assert.ok(area);assert.match(area.textContent,/TEST/);assert.match(area.textContent,/已交收数量/);assert.match(area.textContent,/未交收数量/);assert.match(area.textContent,/账面成本 USD/);assert.match(area.textContent,/计算截至/);
 });
});
test('mismatched native account receipt cannot display another account position',async()=>{
 await fixture(async()=>({snapshot:{...snapshot,account:{...snapshot.account,id:'other'}}}),async host=>{assert.doesNotMatch(host.textContent,/TEST/);assert.match(host.textContent,/持仓读取未完成/);});
});
test('locking while native position read is pending discards its response',async()=>{
 let release;const pending=new Promise(r=>{release=r;});await fixture(async()=>pending,async(host,root,props)=>{
  await act(async()=>root.render(h(AssetOverview,{...props,current:null})));
  await act(async()=>release({snapshot}));assert.doesNotMatch(host.textContent,/TEST/);
 });
});
