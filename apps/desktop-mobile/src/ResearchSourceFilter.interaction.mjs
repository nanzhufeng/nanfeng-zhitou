import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const original=readFileSync(new URL('../tests/fixtures/research-publications-native60.json',import.meta.url),'utf8');
const native=JSON.parse(original).response,publication=native.research_view.report.publications[0];
const window=new Window({url:'http://research-source.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;window.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();assert.equal(readFileSync(new URL('../tests/fixtures/research-publications-native60.json',import.meta.url),'utf8'),original)});
const visible=e=>!e.closest('[hidden]');
async function fixture(work,{readonly=false,response=native}={}){
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 const props={storageKind:'ordinary',readonly,securities:native.securities,request:async op=>{calls.push(structuredClone(op));assert.equal(op.action,'research_view','filtering is read-only');return structuredClone(response)},frozenResearchRequest:{revision:1,target:{catalog:publication.frozen_candidate.scope.catalog,entity:publication.frozen_candidate.scope.entity,thesisId:publication.frozen_candidate.thesis_id,branch:publication.frozen_candidate.branch,publicationId:publication.id}}};
 const click=async label=>{const b=[...host.querySelectorAll('button')].find(e=>visible(e)&&(e.getAttribute('aria-label')===label||e.textContent===label));assert.ok(b,label);assert.equal(b.disabled,false,label);await act(async()=>b.click())};
 const choose=async(label,value)=>{const e=host.querySelector(`select[aria-label="${label}"]`);assert.ok(e,`${label} must expose saved source choices, not require typing an internal key`);assert.equal(e.disabled,false);assert.ok([...e.options].some(o=>o.value===value),value);await act(async()=>{e.value=value;e.dispatchEvent(new Event('change',{bubbles:true}))})};
 try{await act(async()=>root.render(h(ResearchPanel,props)));await click('读取此冻结研究版本');await work({host,calls,click,choose,render:async next=>act(async()=>root.render(h(ResearchPanel,{...props,...next})))})}finally{await act(async()=>root.unmount());host.remove()}
}
test('ordinary production research selects its retained Native60 source by readable label and keeps the exact formal version',async()=>{
 await fixture(async({host,calls,choose})=>{
  const label='本地档案：隔离Android合成验收，不是公司财报',key='archive:隔离Android合成验收，不是公司财报';
  const selector=host.querySelector('select[aria-label="筛选研究来源"]');assert.ok(selector,'source filter must offer actual saved sources');assert.ok([...selector.options].some(o=>o.textContent===label&&o.value===key));
  const before=calls.length;await choose('筛选研究来源',key);assert.equal(calls.length,before,'source selection must not write, publish, or fetch');
  const studies=host.querySelector('select[aria-label="已有研究"]');assert.ok([...studies.options].some(o=>o.value===`${publication.frozen_candidate.thesis_id}:${publication.frozen_candidate.branch}`));
  assert.ok(host.querySelector(`[aria-label="正式研究正文 ${publication.id}"]`).textContent.includes(publication.frozen_candidate.body));
  await choose('筛选研究来源','');assert.equal(studies.value,`${publication.frozen_candidate.thesis_id}:${publication.frozen_candidate.branch}`);
 });
});
test('read-only recovered ordinary research offers its own frozen sources without enabling a writer',async()=>{
 await fixture(async({host,calls,choose})=>{await choose('筛选研究来源','archive:隔离Android合成验收，不是公司财报');assert.equal(host.querySelector('[aria-label="新建研究"]').disabled,true);assert.ok(calls.every(o=>o.action==='research_view'))},{readonly:true});
});
test('two explicitly synthetic research groups filter by their exact archive or URL source and combine with the title query',async()=>{
 const response=structuredClone(native),evidence=structuredClone(response.research_view.facts.find(f=>f.kind==='evidence')),candidate=structuredClone(response.research_view.facts.find(f=>f.kind==='candidate'));
 evidence.fact.id='d'.repeat(32);evidence.fact.source={url:'https://source.invalid/independent'};
 candidate.fact.id='e'.repeat(32);candidate.fact.thesis_id='f'.repeat(32);candidate.fact.title='独立来源合成研究';candidate.fact.evidence=[{anchor:{evidence_id:evidence.fact.id,fingerprint:'0'.repeat(64)},stance:'neutral'}];
 response.research_view.facts.push(evidence,candidate);
 await fixture(async({host,choose,calls})=>{
  await choose('筛选研究来源','url:https://source.invalid/independent');const studies=()=>[...host.querySelector('select[aria-label="已有研究"]').options].filter(o=>o.value).map(o=>o.textContent);
  assert.deepEqual(studies(),['独立来源合成研究 · 主线']);
  const field=host.querySelector('[aria-label="筛选已有研究"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(field,'不匹配的标题');field.dispatchEvent(new Event('input',{bubbles:true}))});assert.deepEqual(studies(),[]);
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(field,'独立来源');field.dispatchEvent(new Event('input',{bubbles:true}))});assert.equal(studies().length,1);assert.ok(calls.every(c=>c.action==='research_view'));
 },{response});
});
test('source filtering preserves a real unsaved editor input and never switches the current formal version',async()=>{
 await fixture(async({host,choose,click,calls})=>{
  await click('按需编辑');const field=host.querySelector('[aria-label="研究事实 JSON"]');assert.ok(field);
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(field,'保留这份未提交输入');field.dispatchEvent(new Event('input',{bubbles:true}))});
  const before=calls.length;await choose('筛选研究来源','archive:隔离Android合成验收，不是公司财报');assert.equal(field.value,'保留这份未提交输入');assert.equal(calls.length,before);assert.equal(host.querySelector('[aria-label="研究草稿替换确认"]'),null);
 });
});
test('a source removed by reread stays explicitly unresolved until the user clears the filter',async()=>{
 const response=structuredClone(native);
 await fixture(async({host,choose,click})=>{
  await choose('筛选研究来源','archive:隔离Android合成验收，不是公司财报');response.research_view.facts.find(f=>f.kind==='evidence').fact.source={archive:'合成重读后的独立来源'};await click('读取研究报告');
  const selector=host.querySelector('select[aria-label="筛选研究来源"]'),missing=[...selector.options].find(o=>o.selected);assert.equal(missing.textContent,'原来源当前未找到');assert.equal(missing.disabled,true);assert.notEqual(selector.value,'');
  await choose('筛选研究来源','');assert.equal(selector.value,'');await choose('筛选研究来源','archive:合成重读后的独立来源');
 },{response});
});
test('a known study with no saved evidence source exposes no invented source choices',async()=>{
 const response=structuredClone(native);response.research_view.facts=response.research_view.facts.filter(f=>f.kind!=='evidence');
 await fixture(async({host})=>{const selector=host.querySelector('select[aria-label="筛选研究来源"]');assert.ok(selector);assert.equal(selector.disabled,true);assert.deepEqual([...selector.options].map(o=>o.textContent),['全部来源'])},{response});
});
