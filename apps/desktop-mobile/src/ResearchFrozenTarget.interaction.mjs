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
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const visible=e=>!e.closest('[hidden]');
async function click(host,label){const rows=[...host.querySelectorAll('button')].filter(e=>visible(e)&&(e.getAttribute('aria-label')===label||e.textContent===label));assert.equal(rows.length,1,label);assert.equal(rows[0].disabled,false,label+' enabled');await act(async()=>{rows[0].click();await new Promise(r=>setTimeout(r,10))})}
function seed(kind){const publication=record.sources.research.find(row=>row.kind==='publication').fact;return {catalog:record.draft.catalog,instrument:record.draft.instrument,publicationId:publication.id,...(kind==='research'?{}:{kind}),...(kind==='opportunity'?{observationId:'a'.repeat(32)}:{})}}
const native=JSON.parse(readFileSync(new URL('../tests/fixtures/research-publications-native60.json',import.meta.url),'utf8')).response;
const publications=native.research_view.report.publications;
const target=(publication=publications[0])=>({catalog:publication.frozen_candidate.scope.catalog,entity:publication.frozen_candidate.scope.entity,thesisId:publication.frozen_candidate.thesis_id,branch:publication.frozen_candidate.branch,publicationId:publication.id});
async function setup(response=native,extraProps={}){
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 const props={storageKind:'ordinary',readonly:false,securities:native.securities,request:async op=>{calls.push(structuredClone(op));if(op.action==='research_view')return structuredClone(response);throw Error('Synthetic lost/absent receipt; no persistent write') },...extraProps};
 const render=async(request,extra={})=>act(async()=>{root.render(h(ResearchPanel,{...props,frozenResearchRequest:request,...extra}));await new Promise(r=>setTimeout(r,15))});
 await render(null);return {host,root,props,calls,render,close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
async function input(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}))});return e}
for(const publication of publications)test(`frozen Native60 v${publication.version} stages then opens its exact body and supports a repeat visit`,async()=>{
 const c=await setup();try{
  for(const revision of [1,2]){
   const n=c.calls.length;await c.render({target:target(publication),revision});assert.equal(c.calls.length,n,'staging must not read or save');
   await click(c.host,'读取此冻结研究版本');
   const body=[...c.host.querySelectorAll(`[aria-label="正式研究正文 ${publication.id}"]`)].find(visible);assert.ok(body,'exact frozen publication is opened');assert.ok(body.textContent.includes(publication.frozen_candidate.body));
   assert.deepEqual(c.calls.at(-1),{action:'research_view',selection:{catalog:target().catalog,entity:target().entity,thesis_id:target().thesisId,branch:target().branch}});
   await click(c.host,'返回正文列表');
  }
 }finally{await c.close()}
});
for(const failure of ['missing','wrong-owner','wrong-branch'])test(`unavailable frozen publication (${failure}) never opens a substitute`,async()=>{
 const response=structuredClone(native);
 if(failure==='missing')response.research_view.report.publications=response.research_view.report.publications.slice(1);
 else response.research_view.report.publications[0].frozen_candidate[failure==='wrong-owner'?'scope':'branch']=failure==='wrong-owner'?{...response.research_view.scope,owner:'f'.repeat(32)}:'other-branch';
 const c=await setup(response);try{
  await c.render({target:target(),revision:1});await click(c.host,'读取此冻结研究版本');
  assert.match([...c.host.querySelectorAll('[role="status"]')].filter(visible).map(e=>e.textContent).join(' '),/指定冻结正式版本未找到或范围不符/);
  assert.equal([...c.host.querySelectorAll('[aria-label="正文单条阅读"]')].filter(visible).length,0);assert.ok(c.calls.every(op=>op.action==='research_view'));
 }finally{await c.close()}
});
for(const field of ['catalog','publicationId'])test(`invalid frozen target ${field} leaves current research intact`,async()=>{
 const c=await setup();try{await c.render({target:{...target(),[field]:'invalid'},revision:1});assert.equal(c.calls.length,0);assert.equal(c.host.querySelector('[aria-label="冻结研究版本交接"]'),null);assert.match(c.host.textContent,/冻结研究的证券范围或研究标识不可用/)}finally{await c.close()}
});
test('frozen-version handoff preserves a research draft until its existing replacement decision',async()=>{
 const c=await setup();try{
  await c.render({target:target(),revision:1});await click(c.host,'读取此冻结研究版本');await click(c.host,'按需编辑');
  const raw=await input(c.host,'研究事实 JSON','保留这份未提交研究输入');const n=c.calls.length;
  await c.render({target:target(publications[1]),revision:2});await click(c.host,'读取此冻结研究版本');
  assert.equal(c.calls.length,n);assert.equal(raw.value,'保留这份未提交研究输入');assert.ok(c.host.querySelector('[aria-label="研究草稿替换确认"]'));
  await click(c.host,'继续编辑当前研究');assert.equal(raw.value,'保留这份未提交研究输入');assert.equal(c.calls.length,n);
  await click(c.host,'读取此冻结研究版本');await click(c.host,'丢弃研究草稿并读取');assert.equal(c.calls.length,n+1);assert.equal(c.host.querySelector('[aria-label="研究事实 JSON"]').value,'');assert.ok([...c.host.querySelectorAll(`[aria-label="正式研究正文 ${publications[1].id}"]`)].some(visible));
 }finally{await c.close()}
});
test('pending research save blocks a frozen-version replacement and preserves its payload',async()=>{
 const c=await setup();try{
  await c.render({target:target(),revision:1});await click(c.host,'读取此冻结研究版本');await click(c.host,'按需编辑');
  const payload=JSON.stringify({kind:'test-boundary-only',fact:{id:'e'.repeat(32),scope:native.research_view.scope}});const raw=await input(c.host,'研究事实 JSON',payload);
  const authorization=[...c.host.querySelectorAll('input[type=checkbox]')].find(e=>e.closest('label')?.textContent.includes('确认有本地存储展示权限'));assert.ok(authorization);await act(async()=>authorization.click());
  await click(c.host,'保存研究事实');assert.ok(c.calls.some(op=>op.action==='research_save'));const n=c.calls.length;
  await c.render({target:target(publications[1]),revision:2});await click(c.host,'读取此冻结研究版本');
  assert.equal(c.calls.length,n);assert.equal(raw.value,payload);assert.ok(c.host.textContent.includes('研究保存状态待核对'),'pending save blocks replacement');assert.equal(c.host.querySelector('[aria-label="研究草稿替换确认"]'),null);
 }finally{await c.close()}
});
test('a new frozen target cancels an older draft-replacement decision without clearing inputs',async()=>{
 const c=await setup();try{
  await c.render({target:target(),revision:1});await click(c.host,'读取此冻结研究版本');await click(c.host,'按需编辑');await input(c.host,'研究事实 JSON','保留输入');
  await c.render({target:target(publications[1]),revision:2});await click(c.host,'读取此冻结研究版本');assert.ok(c.host.querySelector('[aria-label="研究草稿替换确认"]'));
  const n=c.calls.length;await c.render({target:target(),revision:3});assert.equal(c.host.querySelector('[aria-label="研究草稿替换确认"]'),null);assert.equal(c.host.querySelector('[aria-label="研究事实 JSON"]').value,'保留输入');assert.equal(c.calls.length,n);
 }finally{await c.close()}
});
test('an invalid later target removes a stale staged publication action',async()=>{
 const c=await setup();try{await c.render({target:target(),revision:1});assert.ok(c.host.querySelector('[aria-label="冻结研究版本交接"]'));await c.render({target:{...target(),catalog:'invalid'},revision:2});assert.equal(c.host.querySelector('[aria-label="冻结研究版本交接"]'),null);assert.equal(c.calls.length,0)}finally{await c.close()}
});

for(const editing of [false,true])test(`private journal round trip preserves ${editing?'editing input':'the exact open publication'}`,async()=>{
 const c=await setup(native,{storageKind:'private'});try{
  await c.render({target:target(),revision:1});await click(c.host,'读取此冻结研究版本');
  if(editing){await click(c.host,'按需编辑');await input(c.host,'研究事实 JSON','private unsaved research input');}
  await c.render(null,{journal:true});await c.render(null,{journal:false});
  if(editing){const raw=c.host.querySelector('[aria-label="研究事实 JSON"]');assert.equal(raw.value,'private unsaved research input');assert.ok(visible(raw));}
  else assert.ok([...c.host.querySelectorAll(`[aria-label="正式研究正文 ${publications[0].id}"]`)].some(visible));
  assert.ok(c.calls.every(op=>!['research_save','typed_decision_save','research_prepare','research_finish'].includes(op.action)));
 }finally{await c.close()}
});
