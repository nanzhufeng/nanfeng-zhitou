import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://scheduler-scope.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});const {SessionSchedulerSettings}=await server.ssrLoadModule('/src/SessionSchedulerSettings.tsx');after(async()=>{await server.close();await window.happyDOM.close()});
const receipt=(owner,job,platform='windows')=>({watch_scheduler:{owner,platform,session_only:true,poll_ms:5000,maximum_jobs:32,last_poll_ms:100,jobs:{[job]:{enabled:true,authorized_ms:1,checked_ms:2,error:null}}}});
const deferred=()=>{let resolve,reject;const promise=new Promise((a,b)=>{resolve=a;reject=b});return {promise,resolve,reject}};
async function fixture(work){const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];let props;
 const render=async next=>{props={...props,...next};await act(async()=>root.render(h(SessionSchedulerSettings,props)))};
 const click=async text=>{const button=[...host.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(button,text);assert.equal(button.disabled,false,text);await act(async()=>button.click())};
 try{await work({host,render,click,calls})}finally{await act(async()=>root.unmount());host.remove()}}
test('an already read scheduler snapshot cannot remain under a different current owner',async()=>{
 await fixture(async({host,render,click})=>{await render({owner:'old-owner',request:async()=>receipt('old-owner','OLD-SAVED-TASK')});await click('读取本次会话全部调度状态');assert.ok(host.textContent.includes('OLD-SAVED-TASK'));await render({owner:'new-owner',request:async()=>receipt('new-owner','NEW-TASK')});assert.equal(host.textContent.includes('OLD-SAVED-TASK'),false,'new identity must not see the previous identity scheduler snapshot');assert.equal([...host.querySelectorAll('button')].some(b=>b.textContent==='停止本次会话全部本地跟踪'),false);await click('读取本次会话全部调度状态');assert.ok(host.textContent.includes('NEW-TASK'))});
});
test('a late old-owner scheduler receipt cannot refill the current owner while its own read is pending',async()=>{
 await fixture(async({host,render,click,calls})=>{const old=deferred(),current=deferred();await render({owner:'old-owner',request:async op=>{calls.push(['old',op]);return old.promise}});await click('读取本次会话全部调度状态');await render({owner:'new-owner',request:async op=>{calls.push(['new',op]);return current.promise}});await click('读取本次会话全部调度状态');await act(async()=>old.resolve(receipt('old-owner','OLD-LATE-TASK')));assert.equal(host.textContent.includes('OLD-LATE-TASK'),false);const read=[...host.querySelectorAll('button')].find(b=>b.textContent==='读取本次会话全部调度状态');assert.equal(read.disabled,true,'old finally cannot release a newer pending read');await act(async()=>current.resolve(receipt('new-owner','NEW-CURRENT-TASK')));assert.ok(host.textContent.includes('NEW-CURRENT-TASK'));assert.deepEqual(calls.map(x=>x[0]),['old','new'])});
});
test('a late old-owner failure cannot replace a newer snapshot or its pending-state guard',async()=>{
 await fixture(async({host,render,click})=>{const old=deferred();await render({owner:'old-owner',request:async()=>old.promise});await click('读取本次会话全部调度状态');await render({owner:'new-owner',request:async()=>receipt('new-owner','NEW-READ-TASK')});await click('读取本次会话全部调度状态');await act(async()=>old.reject(Error('OLD-PRIVATE-FAILURE')));assert.equal(host.textContent.includes('OLD-PRIVATE-FAILURE'),false);assert.ok(host.textContent.includes('NEW-READ-TASK'));assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='读取本次会话全部调度状态').disabled,false)});
});
test('owner A to B to A does not revive a receipt from the earlier A session',async()=>{
 await fixture(async({host,render,click})=>{const old=deferred();await render({owner:'owner-A',request:async()=>old.promise});await click('读取本次会话全部调度状态');await render({owner:'owner-B',request:async()=>receipt('owner-B','B-TASK')});await render({owner:'owner-A',request:async()=>receipt('owner-A','CURRENT-A-TASK')});await click('读取本次会话全部调度状态');await act(async()=>old.resolve(receipt('owner-A','EARLIER-A-TASK')));assert.equal(host.textContent.includes('EARLIER-A-TASK'),false);assert.ok(host.textContent.includes('CURRENT-A-TASK'))});
});
test('platform changes invalidate an old read and allow only the current explicit platform read',async()=>{
 await fixture(async({host,render,click})=>{const old=deferred();await render({owner:'owner',platform:'windows',request:async()=>old.promise});await click('读取本次会话全部调度状态');await render({platform:'android',request:async()=>receipt('owner','ANDROID-TASK','android')});await click('读取本次会话全部调度状态');await act(async()=>old.resolve(receipt('owner','WINDOWS-TASK')));assert.equal(host.textContent.includes('WINDOWS-TASK'),false);assert.ok(host.textContent.includes('ANDROID-TASK'))});
});
test('a late old-owner stop receipt cannot report the new owner stopped or replace its tasks',async()=>{
 await fixture(async({host,render,click})=>{const stop=deferred();await render({owner:'old-owner',request:async op=>op.action==='watch_scheduler_stop_all'?stop.promise:receipt('old-owner','OLD-STOP-TASK')});await click('读取本次会话全部调度状态');await click('停止本次会话全部本地跟踪');await render({owner:'new-owner',request:async()=>receipt('new-owner','NEW-ACTIVE-TASK')});await click('读取本次会话全部调度状态');const stopped=receipt('old-owner','OLD-STOP-TASK');stopped.watch_scheduler.jobs['OLD-STOP-TASK'].enabled=false;await act(async()=>stop.resolve(stopped));assert.ok(host.textContent.includes('NEW-ACTIVE-TASK'));assert.equal(host.textContent.includes('OLD-STOP-TASK'),false);assert.equal(host.textContent.includes('全部自动跟踪已停止'),false);assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='停止本次会话全部本地跟踪').disabled,false)});
});
