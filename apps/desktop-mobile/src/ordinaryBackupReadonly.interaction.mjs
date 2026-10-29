import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','navigator','HTMLElement','Event','Node'])Object.defineProperty(globalThis,name,{configurable:true,value:name==='window'?window:window[name]});
Object.defineProperty(navigator,'locks',{configurable:true,value:{request:async(_key,fn)=>fn()}});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {useOrdinaryWatchlist}=await server.ssrLoadModule('/src/useOrdinaryWatchlist.ts');
const {ordinaryWatchlistKey}=await server.ssrLoadModule('/src/ordinaryWatchlistStore.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
test('restored self-selected view and cold component never write original localStorage, unknown source stays unknown',async()=>{
 const original={version:1,revision:6,entries:[{id:'US:OLD:USD:stock',symbol:'OLD',name:'Original',venue:'US',currency:'USD',kind:'stock',changed_ms:123}]};
 const restored={version:1,revision:2,entries:[{id:'US:NEW:USD:stock',symbol:'NEW',name:'Restored',venue:'US',currency:'USD',kind:'stock',changed_ms:456}]};
 window.localStorage.setItem(ordinaryWatchlistKey('guest'),JSON.stringify(original));window.localStorage.setItem(ordinaryWatchlistKey('account:other'),'untouched other');
 const before=window.localStorage.getItem(ordinaryWatchlistKey('guest'));let current;
 function Harness({source}){current=useOrdinaryWatchlist('guest',source);return h('p',{},JSON.stringify(current.state.view))}
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);
 try {
  const source={known:true,readonly:true,view:restored,id:'a'.repeat(32)};
  await act(async()=>root.render(h(Harness,{source})));assert.deepEqual(current.state.view,restored);assert.equal(current.readonly,true);
  await act(async()=>{assert.equal(await current.setFollowed(restored.entries[0],false),false);current.refresh()});assert.equal(window.localStorage.getItem(ordinaryWatchlistKey('guest')),before);
  await act(async()=>root.unmount());root=createRoot(host);await act(async()=>root.render(h(Harness,{source})));assert.deepEqual(current.state.view,restored);
  await act(async()=>root.render(h(Harness,{source:{known:false,readonly:false,view:null,id:'unknown'}})));assert.equal(current.state.view,null);assert.match(current.state.error,/未核实/);
  await act(async()=>root.render(h(Harness,{source:{known:true,readonly:false,view:null,id:'current'}})));assert.deepEqual(current.state.view,original);
  assert.equal(window.localStorage.getItem(ordinaryWatchlistKey('account:other')),'untouched other');assert.equal(window.localStorage.getItem(ordinaryWatchlistKey('guest')),before);
 } finally {await act(async()=>root.unmount());host.remove()}
});
