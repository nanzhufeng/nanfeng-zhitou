import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

// Native90 synthetic research receipts are immutable. Questions and wrong-scope
// variants below exist only in memory; this is not a Native question-save test.
const originalBytes=readFileSync('tests/fixtures/research-ordinary-native.json','utf8');
const native=JSON.parse(originalBytes).reopened.research_view;
const evidence=native.facts.find(row=>row.kind==='evidence');
const original=native.facts.find(row=>row.kind==='original'&&row.fact.id===evidence.fact.original_report_id);
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
window.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchReader}=await server.ssrLoadModule('/src/ResearchReader.tsx');
const {ResearchQuestions}=await server.ssrLoadModule('/src/ResearchQuestions.tsx');
after(async()=>{assert.equal(readFileSync('tests/fixtures/research-ordinary-native.json','utf8'),originalBytes);await server.close();await window.happyDOM.close()});
const question=source=>({id:'9'.repeat(32),scope:{...native.scope},body:'内存合成问题：核对原始来源',source_fact_id:source,created_ms:1794000000000});
async function mount(component,view,extra={}){
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const props=component===ResearchReader?{view,readonly:true,onEdit(){}}:{view,thesisId:'8'.repeat(32),branch:'main',readonly:true,request:async()=>{throw Error('Unexpected write')},onRead(){}};
 await act(async()=>root.render(h(component,{...props,...extra})));
 if(component===ResearchReader){await click(host,'问题');await act(async()=>host.querySelector('[aria-label="问题记录"] .research-reading-record').click());}
 if(component===ResearchQuestions){await act(async()=>{for(const d of host.querySelectorAll('.research-question-list details'))d.open=true;await new Promise(r=>setTimeout(r,10))});}
 return {host,root,props,close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
async function click(host,label){const e=[...host.querySelectorAll('button,input[type="checkbox"]')].find(e=>e.getAttribute('aria-label')===label||e.textContent===label);assert.ok(e,label);await act(async()=>e.click())}
async function fill(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLTextAreaElement.prototype;await act(async()=>{Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}

for(const component of [ResearchReader,ResearchQuestions]){
 for(const source of [original,evidence])test(`${component.name} preserves matching ${source.kind} question source`,async()=>{
  const view={...native,questions:[question(source.fact.id)]};const c=await mount(component,view);
  try{assert.ok(c.host.textContent.includes(source.fact.title||source.fact.canonical_source?.archive),'exact original/evidence remains readable')}finally{await c.close()}
 });
 for(const field of ['owner','catalog','entity'])test(`${component.name} rejects a same-ID source from another ${field}`,async()=>{
  const view=structuredClone(native);view.questions=[question(original.fact.id)];view.facts.find(row=>row.fact.id===original.fact.id).fact.scope[field]='f'.repeat(32);
  const c=await mount(component,view);
  try{assert.equal(c.host.querySelectorAll('[aria-label^="研究正文内容 "]').length,0,'foreign source must not be rendered');assert.match(c.host.textContent,/来源.*核对|来源未能定位/)}finally{await c.close()}
 });
 test(`${component.name} rejects candidate facts as question source`,async()=>{
  const candidate=native.facts.find(row=>row.kind==='candidate');const view={...native,questions:[question(candidate.fact.id)]};const c=await mount(component,view);
  try{assert.equal(c.host.querySelectorAll('[aria-label^="研究正文内容 "]').length,0);assert.match(c.host.textContent,/来源.*核对|来源未能定位/)}finally{await c.close()}
 });
 test(`${component.name} does not link a foreign question to current-company evidence`,async()=>{
  const q=question(evidence.fact.id);q.scope={...q.scope,entity:'f'.repeat(32)};const c=await mount(component,{...native,questions:[q]});
  try{assert.equal(c.host.querySelectorAll('[aria-label^="研究正文内容 "]').length,0);assert.match(c.host.textContent,/来源.*核对|来源未能定位/)}finally{await c.close()}
 });
 test(`${component.name} keeps a question without a source readable`,async()=>{
  const c=await mount(component,{...native,questions:[question(null)]});
  try{assert.ok(c.host.textContent.includes('内存合成问题：核对原始来源'));assert.match(c.host.textContent,/未关联来源|未关联原文或证据/);assert.equal(c.host.querySelectorAll('[aria-label^="研究正文内容 "]').length,0)}finally{await c.close()}
 });
 test(`${component.name} rejects a source with missing or blank ownership`,async()=>{
  for(const scope of [undefined,{...native.scope,owner:''}]){
   const view=structuredClone(native);view.questions=[question(original.fact.id)];view.facts.find(row=>row.fact.id===original.fact.id).fact.scope=scope;
   const c=await mount(component,view);
   try{assert.equal(c.host.querySelectorAll('[aria-label^="研究正文内容 "]').length,0);assert.match(c.host.textContent,/来源.*核对|来源未能定位/)}finally{await c.close()}
  }
 });
}
test('question source picker excludes foreign facts and non-source kinds',async()=>{
 const view=structuredClone(native);view.facts.find(row=>row.fact.id===evidence.fact.id).fact.scope.owner='f'.repeat(32);
 const c=await mount(ResearchQuestions,view,{readonly:false});
 try{const ids=[...c.host.querySelector('[aria-label="研究问题来源"]').options].map(e=>e.value);assert.ok(ids.includes(original.fact.id));assert.ok(!ids.includes(evidence.fact.id));assert.ok(!ids.includes(native.facts.find(row=>row.kind==='candidate').fact.id))}finally{await c.close()}
});
test('a source that becomes unavailable blocks saving, preserves the question draft and allows explicit reselection',async()=>{
 const calls=[];const c=await mount(ResearchQuestions,native,{readonly:false,request:async op=>{calls.push(op);throw Error('Unexpected write')}});
 try{
  await fill(c.host,'研究问题正文','保留未提交问题');await fill(c.host,'研究问题来源',original.fact.id);await click(c.host,'确认保存研究问题');
  const next=structuredClone(native);next.facts.find(row=>row.fact.id===original.fact.id).fact.scope.catalog='f'.repeat(32);
  await act(async()=>c.root.render(h(ResearchQuestions,{...c.props,view:next,readonly:false,request:async op=>{calls.push(op);throw Error('Unexpected write')}})));
  const save=()=>[...c.host.querySelectorAll('button')].find(e=>e.textContent==='保存研究问题');
  assert.equal(save().disabled,true,'no write with a source that no longer belongs to the company');assert.equal(c.host.querySelector('[aria-label="研究问题正文"]').value,'保留未提交问题');assert.match(c.host.textContent,/所选来源.*重新选择/);assert.equal(calls.length,0);
  await fill(c.host,'研究问题来源',evidence.fact.id);await click(c.host,'确认保存研究问题');assert.equal(save().disabled,false);assert.equal(calls.length,0);
 }finally{await c.close()}
});
