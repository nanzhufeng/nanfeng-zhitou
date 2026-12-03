import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const fixture=JSON.parse(readFileSync(new URL('../tests/fixtures/ordinary-decision-resume-native92.json',import.meta.url),'utf8'));
const record=fixture.response.typed_decision_view.decisions[0];
const window=new Window({url:'http://reference-entry.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;window.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {JournalPageWorkspace}=await server.ssrLoadModule('/src/JournalPageWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const visible=e=>!e.closest('[hidden]');
async function click(host,label){const rows=[...host.querySelectorAll('button')].filter(e=>visible(e)&&(e.getAttribute('aria-label')===label||e.textContent===label));assert.equal(rows.length,1,label);await act(async()=>{rows[0].click();await new Promise(r=>setTimeout(r,10))})}
function seed(kind){const publication=record.sources.research.find(row=>row.kind==='publication').fact;return {catalog:record.draft.catalog,instrument:record.draft.instrument,publicationId:publication.id,...(kind==='research'?{}:{kind}),...(kind==='opportunity'?{observationId:'a'.repeat(32)}:{})}}
async function setup(){
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 const props={active:true,heading:h('h1',null,'日志与会议'),readonly:false,securities:fixture.securities,request:async op=>{calls.push(op);if(op.action==='typed_decision_view')return structuredClone(fixture.response);if(op.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};throw Error('Original reference receipt unavailable; no write')},onStartReview(){},onChooseSecurity(){}};
 await act(async()=>root.render(h(JournalPageWorkspace,props)));
 return {host,root,props,calls,close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
for(const kind of ['research','valuation','opportunity'])test(`a ${kind} handoff after reading a saved journal shows the existing reference action`,async()=>{
 const c=await setup();
 try{
  await click(c.host,'读取记录');await click(c.host,'查看'+record.draft.body.title);
  await act(async()=>c.root.render(h(JournalPageWorkspace,{...c.props,seed:seed(kind)})));
  const label=kind==='research'?'正式研究进入投资日志':kind==='valuation'?'正式估值进入投资日志':'精确机会进入投资日志';
  const handoff=c.host.querySelector(`[aria-label="${label}"]`);assert.ok(handoff);assert.equal(visible(handoff),true,'source handoff cannot remain hidden behind an old read task');
  assert.equal(visible(c.host.querySelector('[aria-label="投资决定编辑"]')),true);assert.ok(c.calls.every(op=>['typed_decision_view','ordinary_review_view'].includes(op.action)),'entering a reference must not apply or save it automatically');
 }finally{await c.close()}
});
test('a new reference visit keeps the existing draft; an unavailable source does not replace or save it',async()=>{
 const c=await setup();
 try{
  await click(c.host,'记录日志');const title=c.host.querySelector('[aria-label="决定标题"]');
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(title,'保留原日志草稿');title.dispatchEvent(new window.Event('input',{bubbles:true}))});
  await click(c.host,'返回日志与会议');await click(c.host,'读取记录');await click(c.host,'查看'+record.draft.body.title);
  await act(async()=>c.root.render(h(JournalPageWorkspace,{...c.props,seed:seed('research')})));
  assert.equal(visible(title),true);assert.equal(title.value,'保留原日志草稿');await click(c.host,'放弃当前未提交草稿并引用此研究');
  assert.equal(title.value,'保留原日志草稿');assert.ok(c.calls.some(op=>op.action==='valuation_view'));assert.ok(!c.calls.some(op=>op.action.includes('prepare')||op.action.includes('finish')));
 }finally{await c.close()}
});
