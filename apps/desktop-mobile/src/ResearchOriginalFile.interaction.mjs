import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test,after} from 'node:test';
import {File} from 'node:buffer';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Native90 itself used synthetic acceptance text, not a company report.
const original=JSON.parse(readFileSync('tests/fixtures/research-ordinary-native.json','utf8')).reopened.research_view.facts.find(r=>r.kind==='original').fact;
const bytes=Uint8Array.from(original.document),text='Isolated Android version acceptance only.';
assert.equal(bytes.length,41);assert.equal(new TextDecoder().decode(bytes),text);
const window=new Window({url:'http://original-file.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const k of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[k]=k==='window'?window:window[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx');
const {OrdinaryResearchMaterialContext,ordinaryResearchMaterialClient,materialBytes}=await server.ssrLoadModule('/src/OrdinaryResearchMaterialDraft.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const tick=async()=>act(async()=>{await new Promise(r=>setTimeout(r,15))});
async function until(f){for(let n=0;n<120;n++){if(f())return;await tick()}assert.ok(f(),'condition did not settle')}
async function change(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`),p=e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;await act(async()=>{Object.getOwnPropertyDescriptor(p,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}))});await tick()}
async function click(host,label){const b=[...host.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false);await act(async()=>b.click());await tick()}
async function select(host,file){const e=host.querySelector('[aria-label="选择本地原报告文件"]');Object.defineProperty(e,'files',{value:[file],configurable:true});await act(async()=>e.dispatchEvent(new Event('change',{bubbles:true})));await tick()}
async function fixture(ordinaryDraft=false){
 window.localStorage.clear();const host=document.createElement('div');document.body.append(host);let root=createRoot(host),prepared=null,scope=original.scope;
 const client=ordinaryResearchMaterialClient('original-file-lifecycle-synthetic');
 const render=()=>root.render(h(OrdinaryResearchMaterialContext.Provider,{value:client},h(ResearchOriginalForm,{scope,ordinaryDraft,disabled:false,onEdit:()=>{prepared=null},onPrepared:f=>{prepared=f}})));
 await act(async()=>render());await tick();await tick();
 return {host,client,get prepared(){return prepared},rebuild:async()=>{await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick()},scope:async value=>{scope=value;await act(async()=>render());await tick()},close:async()=>{await act(async()=>root.unmount());host.remove();window.localStorage.clear()}};
}
test('Native90 actual File input preserves exact source and prepared bytes; editing revokes preview',async()=>{
 const f=await fixture();try{
  await change(f.host,'原报告UTC发布时间','2026-10-01T12:00');await select(f.host,new File([bytes],'native90-synthetic.txt'));await until(()=>!f.host.querySelector('fieldset').disabled);
  assert.equal(f.host.querySelector('[aria-label="原报告正文"]').value,text);
  const source=`本地文件 native90-synthetic.txt · SHA-256 ${original.document_sha256}`;assert.equal(f.host.querySelector('[aria-label="原报告来源"]').value,source);
  await click(f.host,'生成原报告待核对内容');await until(()=>f.prepared!==null);
  assert.deepEqual(f.prepared.fact.document,original.document);assert.equal(f.prepared.fact.document_sha256,original.document_sha256);assert.deepEqual(f.prepared.fact.canonical_source,{archive:source});
  await change(f.host,'原报告正文','本人后续编辑');assert.equal(f.prepared,null);
 }finally{await f.close()}
});
test('ordinary File bytes survive rebuild and require explicit reread before preparing',async()=>{
 const f=await fixture(true);try{
  await change(f.host,'原报告UTC发布时间','2026-10-01T12:00');await select(f.host,new File([bytes],'native90-synthetic.txt'));await until(()=>!f.host.querySelector('fieldset').disabled&&f.host.querySelector('[aria-label="原报告正文"]').value===text);
  await tick();await tick();await f.rebuild();await until(()=>f.host.textContent.includes('重新读取恢复的原件'));
  assert.equal(f.host.querySelector('[aria-label="原报告正文"]').value,text);const stored=await f.client.request(original.scope,'original');assert.deepEqual(Array.from(materialBytes(stored.snapshot.input.attachment)),original.document);
  await click(f.host,'生成原报告待核对内容');assert.equal(f.prepared,null);assert.match(f.host.textContent,/请先明确重新读取恢复的原件/);
  await click(f.host,'重新读取恢复的原件');await until(()=>!f.host.querySelector('fieldset').disabled);await click(f.host,'生成原报告待核对内容');await until(()=>f.prepared!==null);assert.deepEqual(f.prepared.fact.document,original.document);assert.equal(f.prepared.fact.document_sha256,original.document_sha256);
 }finally{await f.close()}
});
test('synthetically delayed File cannot restore old bytes after scope change or unmount',async()=>{
 const f=await fixture();let finish;try{
  const file=new File([bytes],'native90-synthetic.txt');file.arrayBuffer=()=>new Promise(r=>{finish=r});await select(f.host,file);assert.equal(f.host.querySelector('fieldset').disabled,true);
  await f.scope({...original.scope,entity:'f'.repeat(32)});await act(async()=>finish(bytes.buffer));await tick();assert.equal(f.host.querySelector('[aria-label="原报告正文"]').value,'');assert.equal(f.host.querySelector('[aria-label="原报告来源"]').value,'');assert.equal(f.prepared,null);
  await select(f.host,file);await f.rebuild();await act(async()=>finish(bytes.buffer));await tick();assert.equal(f.host.querySelector('[aria-label="原报告正文"]').value,'');assert.equal(f.prepared,null);
 }finally{await f.close()}
});
