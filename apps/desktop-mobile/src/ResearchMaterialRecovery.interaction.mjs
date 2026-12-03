import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Explicit synthetic transport, not a Runtime/Android receipt or real research.
const window=new Window({url:'http://material-recovery.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.innerWidth=412;globalThis.innerHeight=1000;globalThis.getComputedStyle=window.getComputedStyle.bind(window);
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
const {OrdinaryResearchMaterialContext,ordinaryResearchMaterialClient}=await server.ssrLoadModule('/src/OrdinaryResearchMaterialDraft.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const body='第一段：收入10，成本8。\n第二段：原字节与证据关联必须保留。';
const empty=()=>({scope:structuredClone(scope),facts:[],questions:[],evidence_fingerprints:{},report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[]}});
async function flush(fn){await act(async()=>{await fn?.();await new Promise(r=>setTimeout(r,20))})}
async function input(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await flush(()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(host,label){const e=[...host.querySelectorAll('button')].find(e=>e.textContent===label||e.getAttribute('aria-label')===label);assert.ok(e,label);assert.equal(e.disabled,false,label);await flush(()=>e.click())}
async function authorize(host){const e=[...host.querySelectorAll('label')].find(e=>e.textContent.includes('确认有本地存储展示权限'))?.querySelector('input');assert.ok(e);await flush(()=>e.click())}
async function source(host,id,label='证据原报告'){await flush(()=>host.querySelector(`[aria-label="${label}"]`).click());const e=document.querySelector(`[role="option"][value="${id}"]`);assert.ok(e,'source option');await flush(()=>e.click())}
async function mount(storageKind){
 window.localStorage.clear();const view=empty(),writes=[];let response=null,loseReceipt=false,uncertain=false,commit=true;
 const request=async op=>{if(op.action==='research_view')return {research_view:structuredClone(response??view)};assert.equal(op.action,'research_save');assert.equal(op.authorized,true);writes.push(structuredClone(op.fact));if(commit)view.facts.push(structuredClone(op.fact));if(loseReceipt)throw Error('Synthetic lost save receipt');return {}};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);
 const open=async()=>{await flush(()=>root.render(h(OrdinaryResearchMaterialContext.Provider,{value:storageKind==='ordinary'?ordinaryResearchMaterialClient('material-recovery'):null},h(ResearchPanel,{storageKind,readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'SYN',name:'合成资料恢复公司'}],request,onUncertainChange:v=>{uncertain=v}}))));
 await input(host,'研究证券',scope.entity);await click(host,'新建研究');await flush();};await open();
 return {host,view,writes,uncertain:()=>uncertain,response:v=>{response=v},lose:(committed=true)=>{loseReceipt=true;commit=committed},rebuild:async()=>{await flush(()=>root.unmount());root=createRoot(host);await open()},close:async()=>{await flush(()=>root.unmount());host.remove();window.localStorage.clear()}};
}
async function prepareOriginal(host){await input(host,'原报告来源','明确合成的本地报告');await input(host,'原报告UTC发布时间','2026-11-01T01:30');await input(host,'原报告正文',body);await click(host,'生成原报告待核对内容');await authorize(host)}
for(const kind of ['ordinary','private']){
 test(`${kind}: normal original archive and evidence preserve exact source bytes`,async()=>{
  const x=await mount(kind);try{
   await prepareOriginal(x.host);await click(x.host,'保存研究事实');assert.equal(x.writes.length,1);assert.equal(x.uncertain(),false);
   const original=x.writes[0].fact;assert.equal(new TextDecoder().decode(Uint8Array.from(original.document)),body);assert.deepEqual(original.scope,scope);
   await source(x.host,original.id);await click(x.host,'采用原报告全文');await input(x.host,'证据标题','完整原文的人工证据');await input(x.host,'证据作者','合成核对者');await click(x.host,'生成证据待核对内容');await authorize(x.host);await click(x.host,'保存研究事实');
   assert.equal(x.writes.length,2);assert.equal(x.uncertain(),false);const evidence=x.writes[1].fact;assert.equal(evidence.original_report_id,original.id);assert.deepEqual(evidence.document,original.document);assert.equal(evidence.document_sha256,original.document_sha256);assert.deepEqual(evidence.locator,{label:'原报告全文',byte_start:0,byte_end:original.document.length});
   const originalSnapshot=structuredClone(x.view.facts);await source(x.host,evidence.id,'被纠错证据');await source(x.host,original.id);await click(x.host,'采用原报告全文');await input(x.host,'证据标题','人工纠错后的完整证据');await input(x.host,'证据作者','合成核对者');await click(x.host,'生成证据待核对内容');await authorize(x.host);await click(x.host,'保存研究事实');const correction=x.writes[2].fact;assert.equal(correction.supersedes,evidence.id);assert.notEqual(correction.id,evidence.id);assert.equal(correction.original_report_id,original.id);assert.deepEqual(correction.document,original.document);assert.deepEqual(x.view.facts.slice(0,2),originalSnapshot,'correction cannot overwrite the original or prior evidence');
  }finally{await x.close()}
 });
 for(const material of ['original','evidence'])test(`${kind}: foreign research readback cannot clear pending ${material} or replace current input`,async()=>{
  const x=await mount(kind);try{
   if(material==='evidence'){await prepareOriginal(x.host);await click(x.host,'保存研究事实');await source(x.host,x.writes[0].fact.id);await click(x.host,'采用原报告全文');await input(x.host,'证据标题','待核对证据');await input(x.host,'证据作者','合成核对者');await click(x.host,'生成证据待核对内容');await authorize(x.host);}else await prepareOriginal(x.host);
   x.lose();await click(x.host,'保存研究事实');assert.equal(x.uncertain(),true);const writeCount=x.writes.length;const label=material==='original'?'原报告正文':'证据标题',expectedInput=material==='original'?body:'待核对证据';
   for(const field of ['owner','catalog','entity'])for(const hasFact of [true,false]){
    const foreign=structuredClone(x.view);foreign.scope={...scope,[field]:'9'.repeat(32)};if(!hasFact)foreign.facts=[];x.response(foreign);
    await click(x.host,'核对研究事实保存状态');assert.equal(x.uncertain(),true,`${field} foreign scope must remain uncertain`);assert.equal(x.host.querySelector(`[aria-label="${label}"]`).value,expectedInput,'current input remains on screen');assert.equal(x.writes.length,writeCount);
    if(kind==='ordinary')assert.ok((await ordinaryResearchMaterialClient('material-recovery').request(scope,material)).snapshot?.pending,'foreign readback cannot clear the exact local pending draft');
   }
   x.response(null);await click(x.host,'核对研究事实保存状态');assert.equal(x.uncertain(),false);assert.equal(x.writes.length,writeCount,'reconciliation never replays a save');
  }finally{await x.close()}
 });
}

for(const material of ['original','evidence'])for(const committed of [true,false])test(`ordinary ${material}: rebuild reconciles ${committed?'committed':'absent'} exact fact without replay`,async()=>{
 const x=await mount('ordinary');try{
  if(material==='evidence'){await prepareOriginal(x.host);await click(x.host,'保存研究事实');await source(x.host,x.writes[0].fact.id);await click(x.host,'采用原报告全文');await input(x.host,'证据标题','重建保留的证据');await input(x.host,'证据作者','合成核对者');await click(x.host,'生成证据待核对内容');await authorize(x.host);}else await prepareOriginal(x.host);
  x.lose(committed);await click(x.host,'保存研究事实');const writeCount=x.writes.length,saved=x.writes.at(-1).fact;assert.equal(x.uncertain(),true);
  await x.rebuild();assert.equal(x.uncertain(),true);assert.equal(x.writes.length,writeCount);const label=material==='original'?'原报告正文':'证据标题';assert.equal(x.host.querySelector(`[aria-label="${label}"]`).value,material==='original'?body:'重建保留的证据');
  await click(x.host,'核对研究事实保存状态');assert.equal(x.uncertain(),false);assert.equal(x.writes.length,writeCount);
  const receipt=await ordinaryResearchMaterialClient('material-recovery').request(scope,material);
  if(committed)assert.equal(receipt.snapshot,null);else{
   assert.equal(receipt.snapshot.pending,null);assert.equal(receipt.snapshot.retry_id,saved.id);
   await click(x.host,material==='original'?'生成原报告待核对内容':'生成证据待核对内容');const next=JSON.parse(x.host.querySelector('[aria-label="研究事实 JSON"]').value).fact;assert.equal(next.id,saved.id);assert.deepEqual(next.document,saved.document);if(material==='evidence')assert.equal(next.original_report_id,saved.original_report_id);
   await click(x.host,material==='original'?'丢弃普通原件草稿':'丢弃普通证据草稿');assert.equal((await ordinaryResearchMaterialClient('material-recovery').request(scope,material)).snapshot,null);
  }
 }finally{await x.close()}
});

for(const kind of ['ordinary','private'])test(`${kind}: explicit report reread cannot replace current owner or unsaved material`,async()=>{
 const x=await mount(kind);try{
  await input(x.host,'原报告来源','本人未保存的来源');await input(x.host,'原报告正文',body);
  const foreign=structuredClone(x.view);foreign.scope={...scope,owner:'9'.repeat(32)};x.response(foreign);
  await click(x.host,'读取研究报告');assert.equal(x.host.querySelector('[aria-label="原报告正文"]').value,body);assert.equal(x.host.querySelector('[aria-label="原报告来源"]').value,'本人未保存的来源');assert.equal(x.writes.length,0);
  x.response(null);await click(x.host,'读取研究报告');assert.equal(x.host.querySelector('[aria-label="原报告正文"]').value,body);assert.equal(x.writes.length,0);
 }finally{await x.close()}
});
