import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Existing isolated Android receipts; never regenerate or publish fixture records here.
const actual=JSON.parse(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread60/native-final.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const view=actual.valuation.valuation_view;
const security=actual.journal.securities.find(s=>s.instrument===view.scope.entity);
test('independent version-one publications have distinct choices and retain their exact frozen values',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{
  await act(async()=>root.render(h(ValuationPanel,{confirmedLayout:true,readonly:true,securities:[security],storageKind:'ordinary',ordinarySecurityTarget:{catalog:security.catalog,instrument:security.instrument,revision:1,origin:'directory'},request:async o=>{assert.equal(o.action,'valuation_view');return actual.valuation}})));
  const select=c.querySelector('select[aria-label="显示的估值版本"]');assert.ok(select);
  const publications=[...select.options].filter(o=>o.textContent.startsWith('已确认'));
  assert.equal(publications.length,2);assert.notEqual(publications[0].textContent,publications[1].textContent);
  for(const option of publications){
   await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(select,option.value);select.dispatchEvent(new window.Event('change',{bubbles:true}))});
   const publication=view.facts.find(f=>f.kind==='publication'&&option.value.endsWith(f.value.id)).value;
   const values=[...c.querySelectorAll('.valuation-scenarios strong')].map(e=>e.textContent);
   assert.deepEqual(values,publication.calculation.status.details.scenarios);
  }
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('a frozen journal opportunity uses readable Chinese conditions while preserving the original report',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const decision=actual.journal.typed_decision_view.decisions.at(-1);
 try{
  await act(async()=>root.render(h(TypedDecisionPanel,{readonly:true,journal:true,journalTask:'read',targetId:decision.id,storageKind:'ordinary',securities:actual.journal.securities,request:async o=>{assert.equal(o.action,'typed_decision_view');return actual.journal}})));
  const report=c.querySelector(`[aria-label="决定版本 ${decision.id}"] [aria-label="决定冻结机会报告"]`);assert.ok(report);
  const visible=report.cloneNode(true);visible.querySelectorAll('details').forEach(e=>e.remove());
  assert.match(visible.textContent,/信息不足/);assert.match(visible.textContent,/现金与预留 · 未知/);
  assert.doesNotMatch(visible.textContent,/version_review|investable cash|\bunknown\b/);
  const raw=JSON.parse(report.querySelector('pre').textContent);assert.deepEqual(raw,decision.sources.opportunity);
 }finally{await act(async()=>root.unmount());c.remove()}
});
