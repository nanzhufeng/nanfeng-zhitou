import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ValuationVersionComparison}=await server.ssrLoadModule('/src/ValuationVersionComparison.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const publication=(id,version,thesis,evidence,fair,assumption)=>({id,version,frozen_candidate:{model:'price_earnings',as_of_ms:1700000000000,valid_until_ms:1800000000000,thesis:{id:thesis},financial_evidence:[{evidence_id:evidence}],assumptions:[assumption],risks:['利润率回落']},calculation:{status:{status:'computed',details:{currency:'USD',scenarios:[fair[0],fair[1],fair[2]],fair_range:[fair[0],fair[2]],ideal_range:['8','16'],attractive_price:'7'}}}});
const first=publication('a'.repeat(32),1,'1'.repeat(32),'2'.repeat(32),['10','15','20'],'原材料成本稳定');
const second=publication('b'.repeat(32),2,'3'.repeat(32),'4'.repeat(32),['12','17','22'],'产品毛利率改善');

test('two exact valuation publications reveal changed source anchors, assumptions and frozen values',async()=>{
 const container=window.document.createElement('div');window.document.body.append(container);const root=createRoot(container);
 try{
  await act(async()=>root.render(createElement(ValuationVersionComparison,{publications:[first,second]})));
  assert.equal(container.querySelector('[aria-label="估值版本差异表"]'),null);
  for(const [label,id] of [['比较估值左版',first.id],['比较估值右版',second.id]])await act(async()=>{const field=container.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(field,id);field.dispatchEvent(new window.Event('change',{bubbles:true}))});
  const table=container.querySelector('[aria-label="估值版本差异表"]');
  assert.ok(table);
  assert.match(table.textContent,new RegExp(first.id));
  assert.match(table.textContent,new RegExp(second.id));
  assert.match(table.textContent,new RegExp('2'.repeat(32)));
  assert.match(table.textContent,new RegExp('4'.repeat(32)));
  assert.match(table.textContent,/原材料成本稳定/);
  assert.match(table.textContent,/产品毛利率改善/);
  assert.match(table.textContent,/10 — 20 USD／股/);
  assert.match(table.textContent,/12 — 22 USD／股/);
  assert.ok(table.querySelectorAll('[aria-label$="发生变化"]').length>=4);
 }finally{await act(async()=>root.unmount());container.remove()}
});
