import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchQuestions}=await server.ssrLoadModule('/src/ResearchQuestions.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const original={kind:'original',fact:{id:'4'.repeat(32),scope,canonical_source:{archive:'synthetic-report.txt'}}};
const base={scope,facts:[original],questions:[]};
async function change(container,label,value){const field=container.querySelector(`[aria-label="${label}"]`);assert.ok(field,label);await act(async()=>{const proto=field.tagName==='SELECT'?window.HTMLSelectElement.prototype:field.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(field,value);field.dispatchEvent(new window.Event(field.tagName==='SELECT'?'change':'input',{bubbles:true}))})}

test('discarding a normal question clears only the draft and never sends a save',async()=>{
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);let calls=0;
 try{
  await act(async()=>root.render(createElement(ResearchQuestions,{view:base,thesisId:'0'.repeat(32),branch:'main',readonly:false,request:async()=>{calls++;return{}},onRead(){}})));
  await change(container,'研究问题正文','暂不保存的问题');await change(container,'研究问题来源',original.fact.id);
  await act(async()=>container.querySelector('[aria-label="确认保存研究问题"]').click());
  const cancel=[...container.querySelectorAll('button')].find(b=>b.textContent==='取消研究问题');assert.ok(cancel);
  await act(async()=>cancel.click());
  assert.equal(calls,0);assert.equal(container.querySelector('[aria-label="研究问题正文"]').value,'');assert.equal(container.querySelector('[aria-label="研究问题来源"]').value,'');assert.equal(container.querySelector('[role="status"]'),null);
 }finally{await act(async()=>root.unmount());container.remove()}
});

test('normal research page saves a sourced question, rereads exact identity and filters it',async()=>{
 let view=base;const calls=[];const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 const request=async command=>{calls.push(command);if(command.action==='research_question_save'){view={...view,questions:[{...command.draft}]};return {research_question:{...command.draft}}}return {research_view:view}};
 try{
  await act(async()=>root.render(createElement(ResearchQuestions,{view,thesisId:"0".repeat(32),branch:"main",readonly:false,request,onRead:next=>{view=next;root.render(createElement(ResearchQuestions,{view,thesisId:"0".repeat(32),branch:"main",readonly:false,request,onRead:()=>{}}))}})));
  assert.match(container.textContent,/尚未保存研究问题/);
  await change(container,'研究问题正文','成本上升是否侵蚀收入增长？');
  await change(container,'研究问题来源',original.fact.id);
  await act(async()=>container.querySelector('[aria-label="确认保存研究问题"]').click());
  await act(async()=>{container.querySelector('button:nth-of-type(1)').click();await new Promise(resolve=>setTimeout(resolve,20))});
  assert.equal(calls[0].action,'research_question_save');
  assert.equal(calls[0].draft.source_fact_id,original.fact.id);
  assert.equal(calls[0].draft.scope.owner,scope.owner);
  assert.equal(calls[1].action,'research_view');
  assert.match(container.textContent,/成本上升是否侵蚀收入增长/);
  assert.equal(container.querySelector('[aria-label="研究问题正文"]').value,'');
  assert.equal(container.querySelector('[role="status"]'),null);
  assert.match(container.textContent,/synthetic-report.txt/);
  await change(container,'筛选研究问题','没有的词');
  assert.match(container.textContent,/没有匹配的已保存问题/);
 }finally{await act(async()=>root.unmount());container.remove()}
});

test('lost save receipt blocks another write until the same question is read back',async()=>{
 let view=base;let writes=0;const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 const request=async command=>{if(command.action==='research_question_save'){writes++;view={...view,questions:[{...command.draft}]};throw new Error('receipt lost')}return {research_view:view}};
 try{
  await act(async()=>root.render(createElement(ResearchQuestions,{view,thesisId:'0'.repeat(32),branch:'main',readonly:false,request,onRead:next=>{view=next;root.render(createElement(ResearchQuestions,{view,thesisId:'0'.repeat(32),branch:'main',readonly:false,request,onRead:()=>{}}))}})));
  await change(container,'研究问题正文','为什么成本上升？');
  await act(async()=>container.querySelector('[aria-label="确认保存研究问题"]').click());
  await act(async()=>{[...container.querySelectorAll('button')].find(b=>b.textContent==='保存研究问题').click();await new Promise(resolve=>setTimeout(resolve,15))});
  assert.equal(writes,1);
  assert.equal([...container.querySelectorAll('button')].find(b=>b.textContent==='保存研究问题').disabled,true);
  assert.match(container.textContent,/保存状态待核对/);
  await act(async()=>{[...container.querySelectorAll('button')].find(b=>b.textContent==='核对保存状态').click();await new Promise(resolve=>setTimeout(resolve,15))});
  assert.equal(writes,1);
  assert.ok([...container.querySelectorAll('.research-question-body')].some(row=>row.textContent==='为什么成本上升？'));
  assert.equal(container.querySelector('[aria-label="研究问题正文"]').value,'');
  assert.equal(container.querySelector('[role="status"]'),null);
 }finally{await act(async()=>root.unmount());container.remove()}
});


test('a synchronous save burst owns one stable question and one pending receipt',async()=>{
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);const writes=[];let release;
 const request=async op=>{if(op.action==='research_question_save'){writes.push(op);await new Promise(resolve=>{release=resolve});return {research_question:op.draft}}return {research_view:{...base,questions:[writes[0].draft]}}};
 try{await act(async()=>root.render(createElement(ResearchQuestions,{view:base,thesisId:'0'.repeat(32),branch:'main',readonly:false,request,onRead(){}})));
  await change(container,'研究问题正文','一次保存一个合成问题');await act(async()=>container.querySelector('[aria-label="确认保存研究问题"]').click());
  const save=[...container.querySelectorAll('button')].find(b=>b.textContent==='保存研究问题');await act(async()=>{save.click();save.click()});assert.equal(writes.length,1);await act(async()=>release());assert.equal(container.querySelector('[aria-label="研究问题正文"]').value,'');
 }finally{if(release)await act(async()=>release());await act(async()=>root.unmount());container.remove()}
});
