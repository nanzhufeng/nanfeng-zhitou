import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Preserved synthetic Android acceptance body; IPC and namespace here are isolated.
const native=JSON.parse(readFileSync(new URL('../tests/fixtures/research-publications-native60.json',import.meta.url),'utf8')).response;
const security=native.securities.find(s=>s.instrument===native.research_view.scope.entity);
const entry={id:`${security.venue}:${security.symbol}:${security.currency}:${security.kind}`,...Object.fromEntries(['symbol','name','venue','currency','kind'].map(k=>[k,security[k]]))};
const publication=native.research_view.report.publications[0];
const target={catalog:security.catalog,entity:security.instrument,thesisId:publication.frozen_candidate.thesis_id,branch:publication.frozen_candidate.branch,publicationId:publication.id};
const window=new Window({url:'http://frozen-entry.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;window.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const visible=e=>!e.closest('[hidden]');
async function setup(props={}){
 window.localStorage.clear();const calls=[];
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='ordinary_security_overview')return structuredClone(native);
  const op=args.request.operation;calls.push({command,namespace:args.request.namespace,operation:structuredClone(op)});
  assert.equal(command,'ordinary_research_action');
  if(op.action==='accounts')return args.request.security?{securities:[security]}:{ordinary_securities:[entry]};
  assert.equal(op.action,'research_view','opening a frozen version is read-only');return structuredClone(native);
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const base={namespace:'frozen-entry-isolated',entries:[],onDraftChange(){},onWatchlist(){},...props};
 const render=async(next={})=>act(async()=>{root.render(h(OrdinaryResearch,{...base,...next}));await new Promise(r=>setTimeout(r,25))});
 return {host,calls,render,close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
async function click(host,label){const button=[...host.querySelectorAll('button')].find(e=>visible(e)&&(e.textContent===label||e.getAttribute('aria-label')===label));assert.ok(button,label+' is visible');assert.equal(button.disabled,false);await act(async()=>{button.click();await new Promise(r=>setTimeout(r,20))})}
test('a frozen research request present on first ordinary mount exposes the exact-version handoff before any research read',async()=>{
 const c=await setup({frozenResearchRequest:{target,revision:1}});try{
  await c.render();assert.equal(c.calls.filter(x=>x.operation.action==='research_view').length,0,'staging cannot read automatically');
  const handoff=c.host.querySelector('[aria-label="冻结研究版本交接"]');assert.ok(handoff&&visible(handoff),'initial directory reset must not hide the incoming exact-version handoff');
  await click(c.host,'读取此冻结研究版本');
  const body=[...c.host.querySelectorAll(`[aria-label="正式研究正文 ${publication.id}"]`)].find(visible);assert.ok(body);assert.ok(body.textContent.includes(publication.frozen_candidate.body));
  assert.deepEqual(c.calls.filter(x=>x.operation.action==='research_view').map(x=>x.operation),[{action:'research_view',selection:{catalog:target.catalog,entity:target.entity,thesis_id:target.thesisId,branch:target.branch}}]);
 }finally{await c.close()}
});
test('an edit-resume request on first ordinary mount exposes the detail instead of leaving it behind the directory',async()=>{
 const c=await setup({resumeDraftRevision:1});try{
  await c.render();const panel=c.host.querySelector('[aria-label="本地研究证据链"]');assert.ok(panel&&visible(panel),'explicit draft resume must win over the initial directory reset');
  assert.equal(c.calls.filter(x=>x.operation.action==='research_view').length,0,'opening the editor does not invent a research read');
 }finally{await c.close()}
});
test('a normal first entry stays in the company directory without a research read',async()=>{
 const c=await setup();try{
  await c.render();const panel=c.host.querySelector('[aria-label="本地研究证据链"]');assert.ok(panel&&!visible(panel));
  assert.equal(c.host.firstElementChild.dataset.navigationDepth,undefined);assert.equal(c.calls.filter(x=>x.operation.action==='research_view').length,0);
 }finally{await c.close()}
});
test('an inactive first entry waits for activation before exposing its frozen request',async()=>{
 const c=await setup({frozenResearchRequest:{target,revision:1}});try{
  await c.render({active:false});assert.equal(c.host.querySelector('[aria-label="冻结研究版本交接"]'),null);
  await c.render({active:true});const handoff=c.host.querySelector('[aria-label="冻结研究版本交接"]');assert.ok(handoff&&visible(handoff));
  assert.equal(c.calls.filter(x=>x.operation.action==='research_view').length,0);
 }finally{await c.close()}
});
