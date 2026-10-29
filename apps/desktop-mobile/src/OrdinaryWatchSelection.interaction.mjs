import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false}});
for(const key of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {WatchPanel}=await server.ssrLoadModule('/src/WatchPanel.tsx');
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
const first='1'.repeat(32),second='2'.repeat(32);
const job=id=>({job:{id,scope:{owner:'3'.repeat(32),catalog:'c'.repeat(32),entity:'f'.repeat(32)},task_key:id===first?'第一份已保存公开跟踪':'第二份已保存公开跟踪',source_decision:null,opportunity_observation:null},state:'result_unknown',next_due_ms:1234,notifications:[],runs:[]});
const view={reports:[job(first),job(second)],facts:[],handling:[]};
const calls=[];const request=async operation=>{calls.push(operation.action);assert.equal(operation.action,'watch_view','selection restoration must only read existing facts');return {watch_view:structuredClone(view)};};
async function mounted(scope,run,readonly=false,read=request){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>root.render(h(WatchPanel,{storageKind:'ordinary',displayScope:scope,readonly,securities:[],request:read,inbox:true})));await run(host,root);}finally{await act(async()=>root.unmount());host.remove();}}
async function choose(host,value){const select=host.querySelector('[aria-label="公开跟踪任务"]');assert.ok(select);await act(async()=>{select.value=value;select.dispatchEvent(new Event('change',{bubbles:true}));});}
test('normal ordinary task selection survives remount and stays readonly without restoring an action',async()=>{
 await mounted('ordinary:guest',async host=>{await choose(host,second);assert.match(host.querySelector('[aria-label="本地跟踪详情"]').textContent,/第二份已保存公开跟踪/);});
 await mounted('ordinary:guest',async host=>{
  assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,second);
  assert.match(host.querySelector('[aria-label="本地跟踪详情"]').textContent,/第二份已保存公开跟踪/);
  assert.equal(host.querySelector('[aria-label="观察动作预览"]'),null);assert.equal(host.querySelector('[aria-label="同意公开资料本地评估"]'),null);
  assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='预览执行本次本地跟踪').disabled,true);
 },true);
 assert.ok(calls.every(action=>action==='watch_view'));
});
test('another ordinary namespace and a missing task cannot inherit a selected task',async()=>{
 await mounted('ordinary:owner-a',host=>choose(host,first));
 await mounted('ordinary:owner-b',async host=>{assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,'');assert.equal(host.querySelector('[aria-label="本地跟踪详情"]'),null);});
 await mounted('ordinary:owner-a',async host=>{assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,'');assert.equal(host.querySelector('[aria-label="本地跟踪详情"]'),null);},false,async op=>{assert.equal(op.action,'watch_view');return {watch_view:{...view,reports:[job(second)]}};});
});
test('explicit empty choice stays empty after remount',async()=>{
 await mounted('ordinary:clear',host=>choose(host,second));await mounted('ordinary:clear',host=>choose(host,''));
 await mounted('ordinary:clear',async host=>assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,''));
});
test('cancelled saved task remains readable on restore without gaining execution permission',async()=>{
 await mounted('ordinary:cancelled',host=>choose(host,second));
 await mounted('ordinary:cancelled',async host=>{assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,second);assert.ok(host.querySelector('[aria-label="本地跟踪详情"]'));assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='预览执行本次本地跟踪').disabled,true);},true,async op=>{assert.equal(op.action,'watch_view');return {watch_view:{...view,reports:[job(first),{...job(second),state:'cancelled'}]}};});
});
test('late initial source read cannot replace a newer read and the chosen task',async()=>{
 const scope='ordinary:late';let release;let requests=0;const read=async op=>{assert.equal(op.action,'watch_view');if(++requests===1)return new Promise(resolve=>{release=()=>resolve({watch_view:{...view,reports:[job(first)]}})});return {watch_view:view};};
 await mounted(scope,async host=>{
  try{await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent==='读取任务与提醒').click());await choose(host,second);await act(async()=>release());assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,second);assert.match(host.querySelector('[aria-label="本地跟踪详情"]').textContent,/第二份/);}
  finally{release?.();}
 },false,read);
});
test('normal reminder consumer partitions selection by namespace and restored source',async()=>{
 const entry={id:'f'.repeat(32),symbol:'SYNWATCH',name:'普通公开夹具',venue:'XNAS',currency:'USD',kind:'stock'};const security={...entry,instrument:entry.id,catalog:'c'.repeat(32)};
 const before=window.__TAURI_INTERNALS__,wasTauri=globalThis.isTauri;globalThis.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,{request:r})=>{assert.equal(command,'ordinary_research_action');if(r.operation.action==='accounts')return r.security?{securities:[security]}:{ordinary_securities:[entry]};assert.equal(r.operation.action,'watch_view');return {watch_view:view};}};
 async function consumer(namespace,displaySource,run){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>root.render(h(OrdinaryResearch,{mode:'alerts',namespace,displaySource,entries:[entry],onDraftChange(){},onUncertainChange(){},onWatchlist(){}})));assert.ok(host.querySelector('[aria-label="公开跟踪任务"]'),host.querySelector('[role=alert]')?.textContent??host.textContent.slice(0,250));await run(host);}finally{await act(async()=>root.unmount());host.remove();}}
 try{await consumer('guest','current',host=>choose(host,second));await consumer('guest','current',async host=>assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,second));await consumer('guest','readonly-source',async host=>assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,''));await consumer('account:other','current',async host=>assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,''));}
 finally{window.__TAURI_INTERNALS__=before;globalThis.isTauri=wasTauri;}
});
test('display storage stays minimal and rejects malformed or expanded selection records',async()=>{
 await mounted('ordinary:metadata',host=>choose(host,second));const key='nanfeng.ordinary-watch-selection.v1:ordinary:metadata';assert.deepEqual(JSON.parse(window.localStorage.getItem(key)),{version:1,jobId:second});
 const invalid=['{',JSON.stringify({version:2,jobId:second}),JSON.stringify({version:1,jobId:second,confirmed:true}),'x'.repeat(129)];
 for(let i=0;i<invalid.length;i++){const scope='ordinary:invalid-'+i;window.localStorage.setItem('nanfeng.ordinary-watch-selection.v1:'+scope,invalid[i]);await mounted(scope,async host=>{assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,'');assert.equal(host.querySelector('[aria-label="本地跟踪详情"]'),null);});}
});
test('display storage failure leaves manual ordinary task reading usable',async()=>{
 const storage=window.localStorage,get=storage.getItem.bind(storage),set=storage.setItem.bind(storage),remove=storage.removeItem.bind(storage);
 Object.defineProperty(storage,'getItem',{configurable:true,value:key=>{if(key.startsWith('nanfeng.ordinary-watch-selection.'))throw Error('isolated read failure');return get(key)}});
 Object.defineProperty(storage,'setItem',{configurable:true,value:(key,value)=>{if(key.startsWith('nanfeng.ordinary-watch-selection.'))throw Error('isolated write failure');return set(key,value)}});
 Object.defineProperty(storage,'removeItem',{configurable:true,value:key=>{if(key.startsWith('nanfeng.ordinary-watch-selection.'))throw Error('isolated reset failure');return remove(key)}});
 try{await mounted('ordinary:storage-failure',async host=>{await choose(host,second);assert.ok(host.querySelector('[aria-label="本地跟踪详情"]'));await choose(host,'');assert.equal(host.querySelector('[aria-label="本地跟踪详情"]'),null);});}
 finally{Object.defineProperty(storage,'getItem',{configurable:true,value:get});Object.defineProperty(storage,'setItem',{configurable:true,value:set});Object.defineProperty(storage,'removeItem',{configurable:true,value:remove});}
});
test('same mounted consumer switches source without exposing or adopting the old pending view',async()=>{
 await mounted('ordinary:switch-old',host=>choose(host,second));let release;
 const oldRead=async op=>{assert.equal(op.action,'watch_view');return new Promise(resolve=>{release=()=>resolve({watch_view:view})})};
 await mounted('ordinary:switch-old',async(host,root)=>{
  try{await act(async()=>root.render(h(WatchPanel,{storageKind:'ordinary',displayScope:'ordinary:switch-new',readonly:true,securities:[],request,inbox:true})));assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,'');assert.equal(host.querySelector('[aria-label="本地跟踪详情"]'),null);await choose(host,first);await act(async()=>release());assert.equal(host.querySelector('[aria-label="公开跟踪任务"]').value,first);assert.match(host.querySelector('[aria-label="本地跟踪详情"]').textContent,/第一份/);}
  finally{release?.();}
 },false,oldRead);
});
