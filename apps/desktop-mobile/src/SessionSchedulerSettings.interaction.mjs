import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {SessionSchedulerSettings}=await server.ssrLoadModule('/src/SessionSchedulerSettings.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const receipt=(owner='owner',enabled=true)=>({owner,session_only:true,poll_ms:5000,maximum_jobs:32,last_poll_ms:100,jobs:{job:{enabled,authorized_ms:1,checked_ms:2,error:null},failed:{enabled:false,authorized_ms:1,checked_ms:3,error:'source unavailable'}}});
test('settings reads actual session state, stops all once and rereads after a lost response without restoring authorization',async()=>{
 const host=document.createElement('div'),root=createRoot(host);document.body.append(host);let enabled=true,lost=true;const calls=[];
 const request=async o=>{calls.push(o.action);if(o.action==='watch_scheduler_stop_all'){enabled=false;if(lost)throw Error('lost result')}return {watch_scheduler:receipt('owner',enabled)}};
 try{
  await act(async()=>root.render(h(SessionSchedulerSettings,{owner:'owner',request})));const button=text=>[...host.querySelectorAll('button')].find(v=>v.textContent===text);
  assert.equal(button('停止本次会话全部本地跟踪'),undefined);await act(async()=>button('读取本次会话全部调度状态').click());
  assert.match(host.textContent,/已授权自动跟踪 1 项/);assert.match(host.textContent,/source unavailable/);
  await act(async()=>{button('停止本次会话全部本地跟踪').click();button('停止本次会话全部本地跟踪').click()});
  assert.equal(calls.filter(v=>v==='watch_scheduler_stop_all').length,1);assert.equal(button('停止本次会话全部本地跟踪'),undefined);assert.match(host.textContent,/结果尚未核实/);
  await act(async()=>button('读取本次会话全部调度状态').click());assert.match(host.textContent,/已授权自动跟踪 0 项/);assert.equal(button('停止本次会话全部本地跟踪').disabled,true);assert.equal(calls.some(v=>v==='watch_scheduler'),false);
 }finally{await act(async()=>root.unmount());host.remove()}
});
test('settings refuses self-consistent foreign ownership, missing fields and a false stop acknowledgement',async()=>{
 const host=document.createElement('div'),root=createRoot(host);let response={watch_scheduler:receipt('foreign')};
 try{
  await act(async()=>root.render(h(SessionSchedulerSettings,{owner:'owner',request:async()=>response})));const read=host.querySelector('button');await act(async()=>read.click());assert.match(host.textContent,/身份或字段缺失/);assert.doesNotMatch(host.textContent,/已授权自动跟踪/);
  response={};await act(async()=>read.click());assert.match(host.textContent,/身份或字段缺失/);
  response={watch_scheduler:receipt()};await act(async()=>read.click());const stop=[...host.querySelectorAll('button')].find(v=>v.textContent==='停止本次会话全部本地跟踪');await act(async()=>stop.click());assert.match(host.textContent,/集中停止尚未核实/);assert.doesNotMatch(host.textContent,/已授权自动跟踪/);
 }finally{await act(async()=>root.unmount())}
});
