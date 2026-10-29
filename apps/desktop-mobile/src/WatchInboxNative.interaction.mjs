import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync(new URL('../../../.runtime/g17-inbox-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {WatchPanel}=await server.ssrLoadModule('/src/WatchPanel.tsx');
const realNow=Date.now;
after(async()=>{Date.now=realNow;await server.close();await window.happyDOM.close()});
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,false,text);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,15))})}
async function input(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(el,value);el.dispatchEvent(new Event('input',{bubbles:true}))});if(el.type==='datetime-local')assert.equal(new Date(el.value).getTime(),new Date(value).getTime());else assert.equal(el.value,value)}
function localDate(ms){const d=new Date(ms),pad=(v,n=2)=>String(v).padStart(n,'0');return `${d.getFullYear()}-${pad(d.getMonth()+1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}.${pad(d.getMilliseconds(),3)}`}
test('normal inbox uses actual source-change notice and exact explicit handling through readonly reopened history',async()=>{
 const original=actual.unread.watch_view,report=original.reports[0],notice=report.notifications[0];
 assert.equal(report.runs[2].outcome,'changed');assert.equal(report.notifications.length,1);
 assert.equal(notice.run_id,report.runs[2].run.id);assert.equal(notice.source_fingerprint,report.runs[2].run.source_fingerprint);
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);
 const errors=[],calls=[];let phase='unread',pending=null,readonly=false,reads=0,writes=0;
 const request=async o=>{try{calls.push(structuredClone(o));let response;
  if(o.action==='watch_view'){
   assert.deepEqual(o,{action:'watch_view'});
   response=readonly?(reads++===0?actual.readonly:actual.readonly_reopened):actual[phase];
  }else if(o.action==='watch_prepare'){
   assert.equal(readonly,false);assert.equal(pending,null);
   const stages={unread:['ack_preview','acknowledged'],acknowledged:['snooze_preview','snoozed'],expired:['close_preview','closed']};
   const pair=stages[phase];assert.ok(pair,phase);pending=pair;
   assert.deepEqual(o,{action:'watch_prepare',command:actual[pair[0]].watch_preview.command});response=actual[pair[0]];
  }else if(o.action==='watch_confirm'){
   assert.equal(readonly,false);assert.ok(pending);
   assert.deepEqual(o,{action:'watch_confirm',token:actual[pending[0]].watch_preview.token,publish:true,confirmed:true});
   phase=pending[1];response=actual[phase];pending=null;writes++;
  }else throw new Error(`Unexpected action ${o.action}`);
  assert.ok(response);return structuredClone(response);
 }catch(e){errors.push(e);throw e}};
 const mount=async()=>{await act(async()=>{root.render(h(WatchPanel,{readonly,securities:actual.unread.securities,inbox:true,request}));await new Promise(resolve=>setTimeout(resolve,20))});assert.deepEqual(errors,[])};
 Date.now=()=>actual.ack_preview.watch_preview.prepared_ms;
 await mount();assert.deepEqual(calls,[{action:'watch_view'}]);
 const inbox=()=>host.querySelector('[aria-label="本地提醒收件箱"]');
 assert.match(inbox().textContent,/未读/);
 await click(inbox(),'查看冻结详情');
 assert.equal(host.querySelector('[aria-label="观察任务选择"]').value,report.job.id);
 assert.equal(host.querySelector('[aria-label="本地观察与提醒"]').open,true);
 assert.match(host.querySelector(`[aria-label="提醒冻结运行 ${notice.id}"]`).textContent,/提醒、运行来源指纹、数据截止、完成记录与尝试均精确相连/);
 const frozen=()=>[...host.querySelectorAll('pre')].map(el=>JSON.parse(el.textContent));
 const expected=()=>[...(readonly?actual.readonly:actual[phase]).watch_view.handling,report.job,original.facts.filter(item=>item.value.job_id===report.job.id||item.kind==='job'&&item.value.id===report.job.id),notice];
 assert.deepEqual(frozen(),expected());
 async function approve(label,previewStage){
  const before=writes;await click(inbox(),label);assert.equal(writes,before);
  assert.deepEqual(calls.at(-1).command,actual[previewStage].watch_preview.command);
  const box=host.querySelector('[aria-label="确认冻结提醒处理"]');assert.ok(box);assert.equal(box.checked,false);
  const button=[...host.querySelectorAll('button')].find(el=>el.textContent==='确认本地提醒处理');assert.ok(button);assert.equal(button.disabled,true);
  await act(async()=>box.click());await click(host,'确认本地提醒处理');
  assert.equal(writes,before+1);assert.deepEqual(errors,[]);
  assert.deepEqual(calls.slice(-2).map(o=>o.action),['watch_confirm','watch_view']);
  assert.deepEqual(frozen(),expected());
 }
 await approve('预览确认','ack_preview');assert.match(inbox().textContent,/已确认/);
 Date.now=()=>actual.snooze_preview.watch_preview.prepared_ms;
 await input(host,'提醒延后截止',localDate(actual.snooze_preview.watch_preview.command.snoozed_until_ms));
 assert.equal(new Date(host.querySelector('[aria-label="提醒延后截止"]').value).getTime(),actual.snooze_preview.watch_preview.command.snoozed_until_ms);
 await approve('预览延后','snooze_preview');assert.match(inbox().textContent,/延后至/);
 Date.now=()=>actual.close_preview.watch_preview.prepared_ms;phase='expired';
 await click(inbox(),'刷新提醒');assert.match(inbox().textContent,/延后已到期 · 未读/);
 await input(host,'提醒关闭理由',actual.close_preview.watch_preview.command.reason);
 await approve('预览关闭','close_preview');assert.match(inbox().textContent,/已关闭/);
 assert.equal(inbox().querySelectorAll('article button').length,1);assert.equal(writes,3);
 const history=host.querySelector('[aria-label="提醒人工处理历史"]');assert.ok(history);
 assert.equal(history.querySelectorAll('article').length,3);
 for(const item of actual.closed.watch_view.handling){assert.ok(history.textContent.includes(String(item.handled_ms)));assert.ok(history.textContent.includes(item.handled_by));if(item.reason)assert.ok(history.textContent.includes(item.reason));if(item.snoozed_until_ms)assert.ok(history.textContent.includes(String(item.snoozed_until_ms)))}
 assert.deepEqual(actual.closed.watch_view,actual.reopened.watch_view);
 assert.deepEqual(actual.closed.watch_view,actual.readonly.watch_view);
 assert.deepEqual(actual.closed.watch_view,actual.readonly_reopened.watch_view);
 await act(async()=>root.unmount());readonly=true;root=createRoot(host);await mount();
 assert.match(inbox().textContent,/已关闭/);assert.equal(inbox().querySelectorAll('article button').length,1);
 await click(inbox(),'查看冻结详情');assert.deepEqual(frozen(),expected());
 await click(inbox(),'刷新提醒');assert.equal(reads,2);assert.deepEqual(frozen(),expected());
 assert.equal(host.querySelector('[aria-label="确认冻结提醒处理"]'),null);
 assert.deepEqual(errors,[]);assert.equal(writes,3);
 await act(async()=>root.unmount());host.remove();
});
