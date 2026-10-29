import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchCandidateForm}=await server.ssrLoadModule('/src/ResearchCandidateForm.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const evidence=Object.fromEntries(Object.entries({id:'4'.repeat(32),scope,title:'合成财务证据',collected_ms:1}).reverse());
async function change(container,label,value){const field=container.querySelector(`[aria-label="${label}"]`);assert.ok(field,label);await act(async()=>{const proto=field.tagName==='SELECT'?window.HTMLSelectElement.prototype:field.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(field,value);field.dispatchEvent(new window.Event(field.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
for(const hasReceipt of [true,false])test(`normal research candidate form ${hasReceipt?'uses domain receipt with reordered evidence':'preserves input and blocks missing receipt'}`,async()=>{
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);const prepared=[];
 try{
  await act(async()=>root.render(createElement(ResearchCandidateForm,{scope,thesisId:'5'.repeat(32),branch:'main',facts:[{kind:'evidence',fact:evidence}],fingerprints:hasReceipt?{[evidence.id]:'a'.repeat(64)}:undefined,disabled:false,onPrepared:value=>prepared.push(value),onEdit(){}})));
  for(const label of ['研究标题','研究正文','研究时间范围','价值驱动','关键假设','风险','失效条件','催化剂','监控指标'])await change(container,'候选'+label,'本人合成输入');
  await change(container,'候选证据立场 '+evidence.id,'counter');
  await act(async()=>[...container.querySelectorAll('button')].find(button=>button.textContent==='生成研究候选待核对内容').click());
  assert.equal(prepared.length,hasReceipt?1:0);
  if(hasReceipt)assert.deepEqual(prepared[0].fact.evidence,[{anchor:{evidence_id:evidence.id,fingerprint:'a'.repeat(64)},stance:'counter'}]);
  else{assert.match(container.textContent,/领域指纹回执缺失/);assert.equal(container.querySelector('[aria-label="候选研究正文"]').value,'本人合成输入')}
 }finally{await act(async()=>root.unmount());container.remove()}
});
