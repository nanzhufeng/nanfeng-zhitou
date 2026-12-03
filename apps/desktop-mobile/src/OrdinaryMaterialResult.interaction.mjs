import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const native=JSON.parse(readFileSync(new URL('../tests/fixtures/research-ordinary-native.json',import.meta.url),'utf8')).reopened.research_view;
const window=new Window({url:'http://material-result.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchOriginalForm}=await server.ssrLoadModule('/src/ResearchOriginalForm.tsx'),{ResearchEvidenceForm}=await server.ssrLoadModule('/src/ResearchEvidenceForm.tsx');
const {OrdinaryResearchMaterialContext,ordinaryResearchMaterialClient}=await server.ssrLoadModule('/src/OrdinaryResearchMaterialDraft.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function flush(fn){await act(async()=>{await fn?.();await new Promise(r=>setTimeout(r,20))})}
async function change(host,label,value){const input=host.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);await flush(()=>{Object.getOwnPropertyDescriptor(input.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new window.Event('input',{bubbles:true}))})}
for(const kind of ['original','evidence'])for(const fail of [false,true])test(`${kind} material keeps actual inputs and ${fail?'actionable storage failure':'no normal save notice or empty status'}`,async()=>{
 window.localStorage.clear();const stored=ordinaryResearchMaterialClient(`result-${kind}-${fail}`);
 const client=fail?{...stored,request:async(...args)=>{if(args[2]!==undefined)throw Error('Synthetic local storage denied');return stored.request(...args)}}:stored;
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host),prepared=0;
 const props={scope:native.scope,facts:native.facts,ordinaryDraft:true,disabled:false,onEdit(){},onPrepared(){prepared++}};
 const render=()=>root.render(h(OrdinaryResearchMaterialContext.Provider,{value:client},h(kind==='original'?ResearchOriginalForm:ResearchEvidenceForm,props)));
 const label=kind==='original'?'原报告正文':'证据标题',value='Explicitly synthetic unsubmitted material input';
 try{
  await flush(render);const hadEmptyStatus=[...host.querySelectorAll('[role="status"]')].some(e=>!e.textContent.trim());
  await change(host,label,value);assert.equal(host.querySelector(`[aria-label="${label}"]`).value,value);assert.equal(prepared,0);
  if(fail){assert.match(host.textContent,/本机草稿保存失败/);assert.match(host.textContent,/Synthetic local storage denied/);assert.equal((await stored.request(native.scope,kind)).snapshot,null)}
  else{
   assert.doesNotMatch(host.textContent,/草稿已精确保存|草稿已清除/,'normal success is represented by the actual inputs and stored draft');assert.equal(hadEmptyStatus,false,'there is no empty status surface before editing');
   const before=await stored.request(native.scope,kind);assert.equal(before.snapshot.input[kind==='original'?'text':'title'],value);
   await flush(()=>root.unmount());root=createRoot(host);await flush(render);assert.equal(host.querySelector(`[aria-label="${label}"]`).value,value);assert.deepEqual(await stored.request(native.scope,kind),before,'reading back does not write a new revision');
  }
 }finally{await flush(()=>root.unmount());host.remove();window.localStorage.clear()}
});
