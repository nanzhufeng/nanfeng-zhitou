import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://research-discard.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
const {OrdinaryResearchDraftContext,ordinaryResearchDraftClient}=await server.ssrLoadModule('/src/OrdinaryResearchDraft.ts');
const {OrdinaryResearchMaterialContext,ordinaryResearchMaterialClient}=await server.ssrLoadModule('/src/OrdinaryResearchMaterialDraft.tsx');
const {OrdinaryResearchNavigationContext}=await server.ssrLoadModule('/src/OrdinaryResearchResume.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const empty={scope,facts:[],questions:[],evidence_fingerprints:{},report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[],input_fingerprint:'a'.repeat(64)}};
async function settle(fn){await act(async()=>{await fn?.();await new Promise(r=>setTimeout(r,20))})}
async function click(host,text){const button=[...host.querySelectorAll('button')].find(e=>e.textContent===text||e.getAttribute('aria-label')===text);assert.ok(button,text);assert.equal(button.disabled,false,text);await settle(()=>button.click())}
async function change(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await settle(()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
test('cancel retains inputs; explicit range discard clears only current ordinary drafts and cannot resurrect them',async()=>{
 window.localStorage.clear();const candidate=ordinaryResearchDraftClient('discard-fixture'),material=ordinaryResearchMaterialClient('discard-fixture'),calls=[];
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);
 const request=async op=>{calls.push(structuredClone(op));assert.equal(op.action,'research_view','discard must never save or publish research');return {research_view:structuredClone(empty)}};
 const render=()=>root.render(h(OrdinaryResearchDraftContext.Provider,{value:candidate},h(OrdinaryResearchMaterialContext.Provider,{value:material},h(ResearchPanel,{storageKind:'ordinary',readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'SYNTHETIC',name:'Isolated test only'}],request}))));
 try{
  await settle(render);await change(host,'研究证券',scope.entity);await click(host,'新建研究');
  // These are disposable isolated inputs, never original documents or account data.
  await change(host,'候选研究标题','Isolated candidate to discard');await change(host,'候选研究正文','Disposable candidate body');
  await change(host,'原报告正文','Disposable original draft');await change(host,'证据标题','Disposable evidence draft');
  const refs=await candidate.list();assert.equal(refs.length,1);const originalScope=refs[0].scope;
  const unrelated={...originalScope,thesis_id:'4'.repeat(32)};
  const saved=await candidate.request({action:'read',scope:originalScope});await candidate.request({action:'save',scope:unrelated,expected_revision:saved.revision,snapshot:{...saved.snapshot,input:{...saved.snapshot.input,title:'Keep unrelated draft'}}});
  await click(host,'新建研究');await click(host,'继续编辑当前研究');
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Isolated candidate to discard');
  assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'Disposable original draft');
  await click(host,'新建研究');await click(host,'丢弃研究草稿并读取');
  assert.equal((await candidate.request({action:'read',scope:originalScope})).snapshot,null,'explicitly discarded candidate must not survive in storage');
  assert.equal((await material.request(scope,'original')).snapshot,null,'explicitly discarded original input must not survive in storage');
  assert.equal((await material.request(scope,'evidence')).snapshot,null,'explicitly discarded evidence input must not survive in storage');
  assert.equal((await candidate.request({action:'read',scope:unrelated})).snapshot.input.title,'Keep unrelated draft');
  assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'');
  assert.equal(host.querySelector('[aria-label="证据标题"]').value,'');
  await settle(()=>root.unmount());root=createRoot(host);await settle(render);await change(host,'研究证券',scope.entity);
  assert.equal((await candidate.request({action:'read',scope:originalScope})).snapshot,null);
  assert.deepEqual(empty.facts,[]);assert.ok(calls.length>0);
 }finally{await settle(()=>root.unmount());host.remove();window.localStorage.clear()}
});
test('a failed discard stays on the current study and retry clears only remaining uncommitted inputs',async()=>{
 window.localStorage.clear();const candidate=ordinaryResearchDraftClient('discard-failure'),storedMaterial=ordinaryResearchMaterialClient('discard-failure');let fail=true;
 const material={...storedMaterial,request:async(...args)=>{if(fail&&args[1]==='evidence'&&args[3]===null)throw Error('Isolated storage failure');return storedMaterial.request(...args)}};
 const calls=[],host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const request=async op=>{calls.push(structuredClone(op));assert.equal(op.action,'research_view');return {research_view:structuredClone(empty)}};
 try{
  await settle(()=>root.render(h(OrdinaryResearchDraftContext.Provider,{value:candidate},h(OrdinaryResearchMaterialContext.Provider,{value:material},h(ResearchPanel,{storageKind:'ordinary',readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'SYNTHETIC',name:'Isolated synthetic company'}],request})))));
  await change(host,'研究证券',scope.entity);await click(host,'新建研究');
  await change(host,'原报告正文','Explicitly discarded first input');await change(host,'证据标题','Retain after storage failure');await change(host,'候选研究标题','Retain until retry');
  const originalScope=(await candidate.list())[0].scope,reads=calls.length;
  await click(host,'新建研究');await click(host,'丢弃研究草稿并读取');
  assert.equal(calls.length,reads,'failed discard must not switch or request another study');
  assert.match(host.textContent,/未完成丢弃，仍留在当前研究/);
  assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'','already discarded input is shown as cleared');
  assert.equal(host.querySelector('[aria-label="证据标题"]').value,'Retain after storage failure');
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Retain until retry');
  assert.equal((await candidate.request({action:'read',scope:originalScope})).snapshot.input.title,'Retain until retry');
  fail=false;await click(host,'丢弃研究草稿并读取');
  assert.equal(calls.length,reads+1);
  assert.equal((await candidate.request({action:'read',scope:originalScope})).snapshot,null);
  assert.equal((await storedMaterial.request(scope,'evidence')).snapshot,null);
 }finally{await settle(()=>root.unmount());host.remove();window.localStorage.clear()}
});
test('company-switch cancellation retains edits; preserving and returning restores exact company and study drafts',async()=>{
 window.localStorage.clear();const candidate=ordinaryResearchDraftClient('company-return'),material=ordinaryResearchMaterialClient('company-return');
 const second={...scope,entity:'5'.repeat(32)},calls=[],host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const request=async op=>{calls.push(structuredClone(op));assert.equal(op.action,'research_view');return {research_view:{...structuredClone(empty),scope:op.selection.entity===second.entity?second:scope}}};
 try{
  await settle(()=>root.render(h(OrdinaryResearchNavigationContext.Provider,{value:'company-return'},h(OrdinaryResearchDraftContext.Provider,{value:candidate},h(OrdinaryResearchMaterialContext.Provider,{value:material},h(ResearchPanel,{storageKind:'ordinary',readonly:false,securities:[scope,second].map((s,i)=>({instrument:s.entity,catalog:s.catalog,symbol:'SYNTHETIC'+i,name:'Isolated synthetic company '+i})),request}))))));
  await change(host,'研究证券',scope.entity);await click(host,'新建研究');
  await change(host,'原报告正文','Company A original input');await change(host,'候选研究标题','Company A unpublished candidate');
  const firstScope=(await candidate.list())[0].scope;
  await change(host,'研究证券',second.entity);await click(host,'继续编辑当前研究');
  assert.equal(host.querySelector('[aria-label="研究证券"]').value,scope.entity);
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Company A unpublished candidate');
  await change(host,'研究证券',second.entity);await click(host,'保留草稿并读取');
  assert.equal(host.querySelector('[aria-label="研究证券"]').value,second.entity);
  await click(host,'新建研究');
  assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'');
  assert.equal(host.querySelector('[aria-label="候选研究标题"]')?.value??'','');
  await change(host,'研究证券',scope.entity);
  assert.ok([...host.querySelectorAll('[aria-label="已有研究"] option')].some(o=>o.value===`${firstScope.thesis_id}:${firstScope.branch}`),'preserved newly created draft must be selectable after returning to its company');
  await change(host,'已有研究',`${firstScope.thesis_id}:${firstScope.branch}`);
  if(host.querySelector('[aria-label="研究草稿替换确认"]'))await click(host,'保留草稿并读取');
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Company A unpublished candidate');
  assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'Company A original input');
  assert.equal((await material.request(second,'original')).snapshot,null,'no first-company body in the second-company store');
  assert.ok(calls.every(op=>op.action==='research_view'));
 }finally{await settle(()=>root.unmount());host.remove();window.localStorage.clear()}
});
