import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {readFile} from 'node:fs/promises';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {WatchSchedulerControl}=await server.ssrLoadModule('/src/WatchSchedulerControl.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('local scheduling requires a current receipt and explicit authorization; stop and resume preserve boundaries',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[];let enabled=false;
 const request=async o=>{calls.push(o);if(o.action==='watch_scheduler')enabled=o.enabled;return {watch_scheduler:{jobs:{job:{enabled,authorized_ms:1,checked_ms:2,error:null}},session_only:true}}};
 await act(async()=>root.render(h(WatchSchedulerControl,{jobId:'job',readonly:false,request})));
 const button=text=>[...host.querySelectorAll('button')].find(b=>b.textContent===text);
 assert.ok(button('开启或恢复本地跟踪').disabled);
 await act(async()=>button('读取调度状态与运行历史').click());
 assert.ok(button('开启或恢复本地跟踪').disabled);
 const checkbox=host.querySelector('input');await act(async()=>checkbox.click());
 await act(async()=>button('开启或恢复本地跟踪').click());
 assert.deepEqual(calls.at(-1),{action:'watch_scheduler',job_id:'job',enabled:true,confirmed:true});
 assert.match(host.textContent,/已开启本地调度/);assert.equal(checkbox.checked,false);
 await act(async()=>button('停止本地跟踪').click());
 assert.deepEqual(calls.at(-1),{action:'watch_scheduler',job_id:'job',enabled:false,confirmed:false});
 assert.ok(button('开启或恢复本地跟踪').disabled);
 await act(async()=>checkbox.click());await act(async()=>button('开启或恢复本地跟踪').click());
 assert.equal(calls.filter(c=>c.enabled===true).length,2);
 await act(async()=>root.unmount());host.remove();
});
test('missing scheduler receipt stays unknown and cannot enable',async()=>{
 const host=document.createElement('div');const root=createRoot(host);await act(async()=>root.render(h(WatchSchedulerControl,{jobId:'job',readonly:false,request:async()=>({})})));
 await act(async()=>host.querySelector('button').click());assert.match(host.textContent,/缺少会话回执/);assert.ok([...host.querySelectorAll('button')].find(b=>b.textContent==='开启或恢复本地跟踪').disabled);
 await act(async()=>root.unmount());
});
test('actual Native clock rollback receipt is stopped and requires explicit resume in the original control',async()=>{
 const native=JSON.parse(await readFile(new URL('../../../.runtime/g21-clock-native-actual-01.json',import.meta.url),'utf8'));
 const jobId=native.job_id,calls=[];
 assert.equal(native.stopped.jobs[jobId].enabled,false);
 assert.equal(native.resumed.jobs[jobId].enabled,true);
 assert.equal(native.resumed.jobs[jobId].error,null);
 const request=async operation=>{calls.push(operation);if(operation.action==='watch_scheduler'){
   assert.equal(operation.job_id,jobId);assert.equal(operation.enabled,true);assert.equal(operation.confirmed,true);
   return {watch_scheduler:native.resumed};
 }return {watch_scheduler:native.stopped};};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(WatchSchedulerControl,{jobId,readonly:false,request})));
  const button=text=>[...host.querySelectorAll('button')].find(b=>b.textContent===text);
  await act(async()=>button('读取调度状态与运行历史').click());
  assert.match(host.querySelector('[role="status"]').textContent,/已停止：系统时钟回拨/);
  assert.ok(button('停止本地跟踪').disabled);assert.ok(button('开启或恢复本地跟踪').disabled);
  assert.equal(calls.filter(c=>c.action==='watch_scheduler').length,0);
  await act(async()=>host.querySelector('input').click());
  await act(async()=>button('开启或恢复本地跟踪').click());
  assert.equal(calls.filter(c=>c.action==='watch_scheduler').length,1);
  assert.match(host.querySelector('[role="status"]').textContent,/已开启本地调度/);
  assert.equal(host.querySelector('input').checked,false);
 }finally{await act(async()=>root.unmount());host.remove();}
});
