import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://checkpoint.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act,useState,useEffect}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {PrivateDraftContext,usePrivateCandidateCheckpoint}=await server.ssrLoadModule('/src/PrivateCandidateCheckpoint.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const scope=entity=>({owner:'1'.repeat(32),catalog:'2'.repeat(32),entity,thesis_id:'4'.repeat(32),branch:'main'});
const input=title=>({title,body:'Unsubmitted local synthetic text',timeHorizon:'30 days',valueDrivers:'',assumptions:'',risks:'',invalidationConditions:'',catalysts:'',monitoringMetrics:'',links:[]});
const empty=()=>({...input(''),body:'',timeHorizon:''});
const snapshot=title=>({version:1,input:input(title),pending_fact:null});
async function tick(){await act(async()=>{await new Promise(r=>setTimeout(r,0))})}
function Harness({selected,client,onPending=()=>{},expose=()=>{}}){
 const [value,setValue]=useState(empty);const key=JSON.stringify(selected);
 useEffect(()=>setValue(empty()),[key]);
 const state=usePrivateCandidateCheckpoint(selected,value,setValue,onPending);expose({...state,edit:title=>setValue(input(title))});
 return h('div',{},h('input',{'aria-label':'checkpoint title',value:value.title,readOnly:true}),h('button',{onClick:()=>setValue(input('fresh typed text')),disabled:!state.ready},'edit'),h('span',{'data-ready':String(state.ready)},state.notice));
}
function fixture(){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);return{host,root,async close(){await act(async()=>root.unmount());host.remove()}}}
function render(f,selected,client,extra={}){f.root.render(h(PrivateDraftContext.Provider,{value:client},h(Harness,{selected,client,...extra})))}
test('encrypted checkpoint consumer remount restores input and pending identity without executing research',async()=>{
 const f=fixture(),s=scope('3'.repeat(32));let revision=0,stored=null,handle;const calls=[];
 const client={scope:'authenticated-session',request:async op=>{calls.push(op.action);assert.deepEqual(op.scope,s);if(op.action==='save'){assert.equal(op.expected_revision,revision);revision++;stored=structuredClone(op.snapshot);}else assert.equal(op.action,'read');return{scope:s,revision,snapshot:structuredClone(stored)}}};
 try{
  await act(async()=>render(f,s,client,{expose:x=>handle=x}));await tick();
  await act(async()=>f.host.querySelector('button').dispatchEvent(new MouseEvent('click',{bubbles:true})));await tick();assert.equal(stored.input.title,'fresh typed text');
  const pending={kind:'candidate',fact:{id:'5'.repeat(32),scope:{owner:s.owner,catalog:s.catalog,entity:s.entity}}};await act(async()=>handle.checkpoint.markPending(pending));
  await act(async()=>f.root.render(null));let recovered;
  await act(async()=>render(f,s,client,{expose:x=>handle=x,onPending:x=>recovered=x}));await tick();assert.equal(f.host.querySelector('input').value,'fresh typed text');assert.deepEqual(recovered,pending);
  await act(async()=>handle.checkpoint.clearConfirmed());await act(async()=>f.root.render(null));await act(async()=>render(f,s,client));await tick();assert.equal(f.host.querySelector('input').value,'');assert.equal(stored,null);
  assert.ok(calls.every(action=>['read','save'].includes(action)),'No business research/AI action is part of recovery');assert.equal(window.localStorage.length,0);assert.equal(window.sessionStorage.length,0);
 }finally{await f.close()}
});
test('late scope A read cannot restore into scope B or damage its ready state',async()=>{
 const f=fixture(),a=scope('a'.repeat(32)),b=scope('b'.repeat(32));let finishA;const client={scope:'same-owner-session',request:op=>op.scope.entity===a.entity?new Promise(resolve=>finishA=resolve):Promise.resolve({scope:b,revision:7,snapshot:snapshot('B only')})};
 try{await act(async()=>render(f,a,client));await act(async()=>render(f,b,client));await tick();assert.equal(f.host.querySelector('input').value,'B only');await act(async()=>finishA({scope:a,revision:99,snapshot:snapshot('A private stale')}));await tick();assert.equal(f.host.querySelector('input').value,'B only');assert.equal(f.host.querySelector('[data-ready]').dataset.ready,'true');}finally{await f.close()}
});
test('late scope A save and failure cannot update B revision or disable B',async()=>{
 const f=fixture(),a=scope('a'.repeat(32)),b=scope('b'.repeat(32));let finishSave;const requests=[];
 const client={scope:'same-owner-session',request:op=>{requests.push(op);if(op.action==='save'&&op.scope.entity===a.entity)return new Promise(resolve=>finishSave=resolve);return Promise.resolve({scope:op.scope,revision:op.scope.entity===b.entity?4:0,snapshot:op.scope.entity===b.entity?snapshot('B preserved'):null})}};
 try{await act(async()=>render(f,a,client));await tick();await act(async()=>f.host.querySelector('button').dispatchEvent(new MouseEvent('click',{bubbles:true})));await tick();assert.equal(typeof finishSave,'function');await act(async()=>render(f,b,client));await tick();await act(async()=>finishSave({scope:a,revision:1,snapshot:snapshot('fresh typed text')}));await tick();assert.equal(f.host.querySelector('input').value,'B preserved');assert.equal(f.host.querySelector('[data-ready]').dataset.ready,'true');assert.ok(!requests.some(r=>r.action==='save'&&r.scope.entity===b.entity));}finally{await f.close()}
});
test('identity switch drops a late prior owner read',async()=>{
 const f=fixture(),s=scope('3'.repeat(32));let finish;const old={scope:'prior-authorized-session',request:()=>new Promise(resolve=>finish=resolve)},next={scope:'new-authorized-session',request:async()=>({scope:s,revision:2,snapshot:snapshot('new session text')})};
 try{await act(async()=>render(f,s,old));await act(async()=>render(f,s,next));await tick();await act(async()=>finish({scope:s,revision:20,snapshot:snapshot('prior session secret')}));await tick();assert.equal(f.host.querySelector('input').value,'new session text');assert.equal(f.host.querySelector('[data-ready]').dataset.ready,'true');}finally{await f.close()}
});

test('older edit receipt does not claim that the newer pending edit is durable',async()=>{
 const f=fixture(),s=scope('3'.repeat(32));let handle;const saves=[];
 const client={scope:'ordered-edit-session',request:op=>op.action==='read'?Promise.resolve({scope:s,revision:0,snapshot:null}):new Promise(resolve=>saves.push({op,resolve}))};
 try{
  await act(async()=>render(f,s,client,{expose:x=>handle=x}));await tick();
  await act(async()=>handle.edit('first edit'));await tick();assert.equal(saves.length,1);
  await act(async()=>handle.edit('newer edit'));await tick();
  await act(async()=>saves[0].resolve({scope:s,revision:1,snapshot:saves[0].op.snapshot}));await tick();assert.equal(saves.length,2);
  assert.doesNotMatch(f.host.querySelector('span').textContent,/未提交草稿已保存在/,'Newest typed input is still awaiting its receipt');
  await act(async()=>saves[1].resolve({scope:s,revision:2,snapshot:saves[1].op.snapshot}));await tick();
  assert.equal(saves[1].op.snapshot.input.title,'newer edit');assert.match(f.host.querySelector('span').textContent,/未提交草稿已保存在/);
 }finally{for(const [i,save] of saves.entries())save.resolve({scope:s,revision:i+1,snapshot:save.op.snapshot});await f.close()}
});

test('a real checkpoint conflict stops already queued edits without declaring them saved',async()=>{
 const f=fixture(),s=scope('3'.repeat(32));let handle,rejectFirst;const saves=[];
 const client={scope:'conflicting-edit-session',request:op=>{if(op.action==='read')return Promise.resolve({scope:s,revision:0,snapshot:null});saves.push(op);if(saves.length===1)return new Promise((_,reject)=>rejectFirst=reject);return Promise.resolve({scope:s,revision:1,snapshot:op.snapshot})}};
 try{
  await act(async()=>render(f,s,client,{expose:x=>handle=x}));await tick();
  await act(async()=>handle.edit('first edit'));await tick();await act(async()=>handle.edit('queued newer edit'));await tick();
  await act(async()=>rejectFirst(Error('PRIVATE_DRAFT_CONFLICT')));await tick();
  assert.equal(saves.length,1,'Unresolved conflict must not be swallowed to continue the queue');
  assert.equal(f.host.querySelector('[data-ready]').dataset.ready,'false');assert.doesNotMatch(f.host.querySelector('span').textContent,/未提交草稿已保存在/);
 }finally{await f.close()}
});
