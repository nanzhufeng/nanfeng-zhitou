import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
globalThis.cancelAnimationFrame=window.cancelAnimationFrame.bind(window);
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AiTaskRecords}=await server.ssrLoadModule('/src/AiTaskRecords.tsx');
const original=JSON.parse(readFileSync('../../.runtime/g20-normal-ai-actual-01.json','utf8')).reopened.ai_view;
const owner=original.tasks[0].task.scope.owner;
after(async()=>{await server.close();await window.happyDOM.close()});
const click=async host=>act(async()=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent==='读取当前身份任务');assert.ok(b);b.click();await Promise.resolve();});
test('archived stage candidate can be read and closed before leaving the original task',async()=>{
 const host=document.createElement('div'),root=createRoot(host);document.body.append(host);const calls=[];
 const stage=original.tasks[0].stages.find(stage=>stage.completed);assert.ok(stage);
 try{
  await act(async()=>root.render(h(AiTaskRecords,{owner,scope:'candidate-reading',request:async operation=>{calls.push(operation);return {ai_view:structuredClone(original)}}})));await click(host);
  const row=host.querySelector('.ai-task-record-list > button');await act(async()=>row.click());
  const candidate=host.querySelector('details[aria-label="阶段候选"]');assert.ok(candidate,'an archived stage result must expose its candidate reading');
  await act(async()=>{candidate.open=true;candidate.dispatchEvent(new Event('toggle'));});
  assert.ok(candidate.textContent.includes(stage.completed.candidate.content.thesis));
  await act(async()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
  assert.equal(candidate.open,false);assert.ok(host.querySelector('[aria-label="当前身份AI任务详情"]'));assert.equal(document.activeElement,candidate.querySelector('summary'));
  await act(async()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
  await new Promise(resolve=>window.requestAnimationFrame(resolve));
  assert.equal(host.querySelector('[aria-label="当前身份AI任务详情"]'),null);assert.equal(document.activeElement,row);assert.deepEqual(calls,[{action:'ai_view'}]);
 }finally{await act(async()=>root.unmount());host.remove();}
});
test('new lease ignores a late old AI record read and only asks the original read operation',async()=>{
 const host=document.createElement('div'),root=createRoot(host);document.body.append(host);let finish;const calls=[];
 try{
  await act(async()=>root.render(h(AiTaskRecords,{owner,scope:'lease-a',request:async o=>{calls.push(o);return new Promise(resolve=>finish=resolve)}})));await click(host);
  await act(async()=>root.render(h(AiTaskRecords,{owner,scope:'lease-b',request:async o=>{calls.push(o);return {ai_view:structuredClone(original)}}})));await click(host);
  const late=structuredClone(original);late.tasks[0].task.purpose='late-old-lease-record';await act(async()=>{finish({ai_view:late});await Promise.resolve();});
  assert.equal(host.textContent.includes('late-old-lease-record'),false);assert.ok(host.textContent.includes(original.tasks[0].task.purpose));assert.deepEqual(calls,[{action:'ai_view'},{action:'ai_view'}]);
 }finally{await act(async()=>root.unmount());host.remove()}
});
test('invalid candidate references leave task metadata readable and never display the foreign body',async()=>{
 const host=document.createElement('div'),root=createRoot(host);document.body.append(host);const broken=structuredClone(original),stage=broken.tasks[0].stages.find(stage=>stage.completed);stage.completed.candidate.content.thesis='FOREIGN-CANDIDATE-BODY';stage.completed.input_fingerprint='f'.repeat(64);
 try{
  await act(async()=>root.render(h(AiTaskRecords,{owner,scope:'bad-candidate',request:async()=>({ai_view:broken})})));await click(host);await act(async()=>host.querySelector('.ai-task-record-list > button').click());
  assert.ok(host.querySelector('[aria-label="当前身份AI任务详情"]'));assert.ok(host.querySelector('.ai-stage-candidate-error'));assert.equal(host.querySelector('details[aria-label="阶段候选"]'),null);assert.equal(host.textContent.includes('FOREIGN-CANDIDATE-BODY'),false);assert.ok(host.textContent.includes(original.tasks[0].task.purpose));
 }finally{await act(async()=>root.unmount());host.remove();}
});
test('missing and foreign AI views remain unknown and retain the previous verified record',async()=>{
 const host=document.createElement('div'),root=createRoot(host);document.body.append(host);let response={ai_view:structuredClone(original)};
 try{
  await act(async()=>root.render(h(AiTaskRecords,{owner,scope:'lease',request:async()=>response})));await click(host);response={};await click(host);assert.match(host.textContent,/回执缺失/);assert.ok(host.textContent.includes(original.tasks[0].task.purpose));
  response={ai_view:structuredClone(original)};response.ai_view.tasks[0].task.scope.owner='foreign-owner';await click(host);assert.match(host.textContent,/身份或记录字段无法核实/);assert.ok(host.textContent.includes(original.tasks[0].task.purpose));assert.equal(host.textContent.includes('foreign-owner'),false);
 }finally{await act(async()=>root.unmount());host.remove()}
});
test('ordinary history validates namespace and full catalog scope, preserving the last successful records',async()=>{
 const host=document.createElement('div'),root=createRoot(host);document.body.append(host);
 const publicView=structuredClone(original);for(const r of publicView.tasks)r.task.privacy.allow_private=false;
 let response={ai_view:publicView,ordinary_ai_namespace:'guest',ordinary_ai_scopes:publicView.tasks.map(r=>r.task.scope)};
 const read=async()=>act(async()=>{[...host.querySelectorAll('button')].find(b=>b.textContent==='读取任务记录').click();await Promise.resolve()});
 try{
  await act(async()=>root.render(h(AiTaskRecords,{ordinaryNamespace:'guest',scope:'guest:current',request:async operation=>{assert.deepEqual(operation,{action:'ai_view'});return response}})));
  assert.ok(host.textContent.includes(publicView.tasks[0].task.purpose));
  response={...response,ordinary_ai_namespace:'account:other'};await read();assert.match(host.textContent,/范围无法核实/);assert.ok(host.textContent.includes(publicView.tasks[0].task.purpose));
  response={...response,ordinary_ai_namespace:'guest',ordinary_ai_scopes:[]};await read();assert.match(host.textContent,/身份或记录字段无法核实/);assert.ok(host.textContent.includes(publicView.tasks[0].task.purpose));
 }finally{await act(async()=>root.unmount());host.remove()}
});
