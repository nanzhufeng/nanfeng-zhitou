import assert from 'node:assert/strict';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid'});for(const key of ['window','document','HTMLElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
try{const {useFundSnapshotAssetsLocal}=await server.ssrLoadModule('/src/useFundSnapshotAssets.ts');const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');let calls=[],view,scope='one',cache=new Map([['funds:one',{scope:'one',all:[],histories:{},loaded:true}]]),enabled=true;
const request=async op=>{calls.push(op.action);if(op.action==='fund_view')return{fund_view:{accounts:[]}};throw Error('unexpected '+op.action)};
function Probe(){view=useFundSnapshotAssetsLocal(enabled?request:undefined,false,scope);return h('p',null,view.loaded?'loaded':'loading')};async function render(){await act(async()=>{root.render(h(AssetDisplaySession.Provider,{value:cache},h(Probe)));await new Promise(r=>setTimeout(r,15))})}
await render();assert.equal(view.loaded,true);assert.deepEqual(calls,[],'verified same-grant bootstrap must not enqueue a duplicate full archive read');
await act(async()=>view.reload());assert.deepEqual(calls,['fund_view'],'explicit reread remains real');
scope='two';await render();assert.deepEqual(calls,['fund_view','fund_view'],'a new scope without a bootstrap reads its own source');assert.equal(view.loaded,true);
scope='mismatch';cache.set('funds:mismatch',{scope:'other-owner-scope',all:[{id:'wrong-scope-original'}],histories:{},loaded:true});await render();assert.equal(view.loaded,true,'a cache with the wrong embedded scope must recover automatically');assert.deepEqual(view.all,[]);assert.deepEqual(calls,['fund_view','fund_view','fund_view'],'the mismatched cache must cause a real source read without prior-record constraints');
enabled=false;await render();assert.equal(view.loaded,false);assert.deepEqual(view.all,[],'locking removes private display');console.log('PASS fund startup: authenticated bootstrap avoids duplicate archive requests, explicit reload, scope miss and lock remain correct');
}finally{await act(async()=>root.unmount());await server.close();await window.happyDOM.close()}
