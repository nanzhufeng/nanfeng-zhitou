import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/valuation-contract.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('frozen result precedes optional editing; exact values and unavailable opportunity gates remain readable without writes',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];
 const view=structuredClone(actual.reopened.valuation_view),pub=view.facts.find(f=>f.kind==='publication').value;
 view.reports=[{observation:{id:'reading-observation',observed_ms:1700000000000,valid_until_ms:1700003600000},valuation:{id:pub.id},thesis:{id:'thesis'},status:'unknown',input_fingerprint:'f'.repeat(64),gates:[{name:'cash',state:'unknown',reason:'现金来源缺失'},{name:'position',state:'fail',reason:'仓位超过上限'},{name:'thesis',state:'pass',reason:'原条件通过'}]}];
 const request=async op=>{calls.push(op.action);assert.equal(op.action,'valuation_view');return {valuation_view:view};};
 try{
  await act(async()=>root.render(h(ValuationPanel,{readonly:false,securities:actual.boot.securities,request,storageKind:'ordinary'})));
  await act(async()=>{const e=host.querySelector('[aria-label="估值证券"]');Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(e,view.scope.entity);e.dispatchEvent(new window.Event('change',{bubbles:true}));});
  await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent==='读取估值与机会').click());
  const results=host.querySelector('[aria-label="估值结果与机会条件"]'),editor=host.querySelector('[aria-label="估值假设编辑"]');
  assert.ok(results,'readable frozen results');assert.ok(editor,'optional mounted editor');assert.equal(editor.open,false);assert.ok(results.compareDocumentPosition(editor)&window.Node.DOCUMENT_POSITION_FOLLOWING);
  assert.match(results.textContent,/公允价值区间 10 — 60 USD/);assert.match(results.textContent,/极具吸引力价格 6 USD/);assert.match(results.textContent,/现金来源缺失/);assert.match(results.textContent,/仓位超过上限/);
  assert.ok(results.querySelector('[aria-label="估值敏感性表，可横向滚动"]'));assert.ok(results.querySelector('[aria-label="机会限制 reading-observation"]'));
  for(const pre of results.querySelectorAll('pre'))assert.ok(pre.closest('details:not([open])'),'technical payload is optional');
  await act(async()=>{editor.open=true;});const input=host.querySelector('[aria-label="估值发布理由"]');
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'保留未保存理由');input.dispatchEvent(new window.Event('input',{bubbles:true}));});
  await act(async()=>{editor.open=false;editor.open=true;});assert.equal(input.value,'保留未保存理由');assert.deepEqual(calls,['valuation_view']);
 }finally{await act(async()=>root.unmount());host.remove();}
});
