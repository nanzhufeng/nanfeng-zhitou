import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.requestAnimationFrame=callback=>window.requestAnimationFrame(callback);globalThis.IS_REACT_ACT_ENVIRONMENT=true;window.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act,useState}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {JournalPageWorkspace}=await server.ssrLoadModule('/src/JournalPageWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const visible=e=>!e.closest('[hidden]');
async function click(host,text){const es=[...host.querySelectorAll('button')].filter(e=>visible(e)&&(e.getAttribute('aria-label')===text||e.textContent===text||e.querySelector('strong')?.textContent===text));assert.equal(es.length,1,text);assert.equal(es[0].disabled,false);es[0].focus();await act(async()=>{es[0].click();await new Promise(r=>setTimeout(r,15))});return es[0]}
test('returning from an ordinary journal revision can resume the exact unsaved draft without replacing its frozen source',async()=>{
 const fixture=JSON.parse(readFileSync(new URL('../tests/fixtures/ordinary-decision-resume-native92.json',import.meta.url),'utf8')),record=fixture.response.typed_decision_view.decisions[0],frozen=JSON.stringify(record),calls=[];
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host);
 const request=async operation=>{calls.push(operation.action);if(operation.action==='typed_decision_view')return structuredClone(fixture.response);if(operation.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};throw Error('No business writes allowed')};
 try{
  await act(async()=>root.render(h(JournalPageWorkspace,{active:true,heading:h('header',null,h('h1',null,'研究')),readonly:false,securities:fixture.securities,request,onStartReview(){},onChooseSecurity(){}})));
  await click(host,'读取记录');await click(host,'查看'+record.draft.body.title);host.scrollTop=208;await click(host,'基于此版修订决定');
  const title=host.querySelector('[aria-label="决定标题"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(title,'保留未提交的日志修订');title.dispatchEvent(new Event('input',{bubbles:true}))});
  await click(host,'返回原日志');assert.equal(visible(title),false);assert.equal(title.value,'保留未提交的日志修订');
  await click(host,'基于此版修订决定');await click(host,'保留当前草稿');assert.equal(visible(title),false,'cancelling a replacement stays at the original reader');
  await click(host,'继续编辑日志');assert.equal(visible(title),true,'pending draft must be reachable without discarding it');assert.equal(title.value,'保留未提交的日志修订');assert.equal(host.querySelector('.workspace-section-heading h2').textContent,'修订投资日志');
  await click(host,'返回原日志');await click(host,'基于此版修订决定');await click(host,'确认放弃草稿并继续');assert.equal(title.value,record.draft.body.title);
  assert.equal(JSON.stringify(record),frozen);assert.ok(calls.every(action=>['typed_decision_view','ordinary_review_view'].includes(action)));
 }finally{await act(async()=>root.unmount());host.remove()}
});
