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
const native92=JSON.parse(readFileSync(new URL('../tests/fixtures/journal-review-native92.json',import.meta.url),'utf8'));
async function setup(archivedReview=false){
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 const props={active:true,heading:h('h1',null,'日志与会议'),readonly:false,securities:fixture.securities,request:async op=>{calls.push(op);if(op.action==='typed_decision_view')return structuredClone(archivedReview?native92.typed:fixture.response);if(op.action==='ordinary_review_view')return archivedReview?structuredClone(native92.review):{ordinary_review_view:{history:[]}};throw Error('Original reference receipt unavailable; no write')},onStartReview(){},onChooseSecurity(){}};
 await act(async()=>root.render(h(JournalPageWorkspace,props)));
 return {host,root,props,calls,close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
test('saved ordinary journal exposes its frozen publication at the current journal entry',async()=>{
 const c=await setup(),targets=[];
 try{
  await act(async()=>c.root.render(h(JournalPageWorkspace,{...c.props,onOpenResearch:target=>targets.push(target)})));
  await click(c.host,'读取记录');await click(c.host,'查看'+record.draft.body.title);
  const publication=record.sources.research.find(row=>row.kind==='publication').fact;
  await click(c.host,'在公司研究打开此正式版本');
  assert.deepEqual(targets,[{catalog:publication.frozen_candidate.scope.catalog,entity:publication.frozen_candidate.scope.entity,thesisId:publication.frozen_candidate.thesis_id,branch:publication.frozen_candidate.branch,publicationId:publication.id}]);
  assert.ok(c.calls.every(op=>['typed_decision_view','ordinary_review_view'].includes(op.action)));
 }finally{await c.close()}
});
for(const review of native92.review.ordinary_review_view.history)test(`ordinary review/meeting ${review.id} retains the exact research return at the current journal entry`,async()=>{
 const c=await setup(true),targets=[];
 try{
  await act(async()=>c.root.render(h(JournalPageWorkspace,{...c.props,onOpenResearch:target=>targets.push(target)})));
  await click(c.host,'读取记录');const row=[...c.host.querySelectorAll('.journal-index-row')].find(e=>e.textContent.includes(review.draft.body.title)&&e.textContent.includes('第'+review.version+'版'));assert.ok(row,'original saved review row');await act(async()=>row.click());
  const publication=review.sources.decisions[0].sources.research.find(row=>row.kind==='publication').fact;
  await click(c.host,'在公司研究打开此正式版本');assert.deepEqual(targets,[{catalog:publication.frozen_candidate.scope.catalog,entity:publication.frozen_candidate.scope.entity,thesisId:publication.frozen_candidate.thesis_id,branch:publication.frozen_candidate.branch,publicationId:publication.id}]);
  assert.ok(c.calls.every(op=>['typed_decision_view','ordinary_review_view'].includes(op.action)));
 }finally{await c.close()}
});
