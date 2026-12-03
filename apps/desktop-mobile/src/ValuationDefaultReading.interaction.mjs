import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const receipt=JSON.parse(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread60/native-final.json','utf8'));
const browser=new Window({url:'http://valuation-default.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const k of ['window','document','HTMLElement','HTMLSelectElement','Event','Node'])globalThis[k]=k==='window'?browser:browser[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;browser.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const security=receipt.journal.securities[0],publications=receipt.valuation.valuation_view.facts.filter(f=>f.kind==='publication');
const latestId='publication:4ca8fd35f4176226b6c03807296ec970',olderId='publication:87c0f61f1a403b31dd8e7f13503591c5';
async function mounted(value,run){
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let reads=0;
 try{
  await act(async()=>{root.render(h(ValuationPanel,{confirmedLayout:true,readonly:true,storageKind:'ordinary',securities:[security],ordinarySecurityTarget:{catalog:security.catalog,instrument:security.instrument,revision:1,origin:'directory'},request:async o=>{assert.equal(o.action,'valuation_view');reads++;return value}}));await new Promise(r=>setTimeout(r,30));});
  const select=host.querySelector('select[aria-label="显示的估值版本"]');assert.ok(select);assert.equal(reads,1);
  const choose=async id=>act(async()=>{select.value=id;select.dispatchEvent(new Event('change',{bubbles:true}))});
  await run({host,select,choose});
 }finally{await act(async()=>root.unmount());host.remove()}
}
test('company valuation initially displays the latest confirmed Native archive, with the exact publication selected',async()=>{
 await mounted(receipt.valuation,async({host,select})=>{
  assert.equal(select.value,latestId);
  assert.deepEqual([...host.querySelectorAll('.valuation-confirmed-page .valuation-scenarios strong')].map(e=>e.textContent),['10','30','60']);
 });
});
test('explicit older publication and explicit empty selection override the automatic reading choice',async()=>{
 await mounted(receipt.valuation,async({host,select,choose})=>{
  await choose(olderId);assert.equal(select.value,olderId);
  await choose('');assert.equal(select.value,'');assert.deepEqual([...host.querySelectorAll('.valuation-confirmed-page .valuation-scenarios strong')].map(e=>e.textContent),['—','—','—']);
 });
});
test('newer unconfirmed candidates never become the default published reading',async()=>{
 const value=structuredClone(receipt.valuation);value.valuation_view.facts.reverse();
 await mounted(value,async({select})=>assert.equal(select.value,latestId,'Native confirmation time, not fact array order or candidate creation, chooses the default'));
});
test('a model with no publication and an ambiguous latest confirmation remain unselected',async()=>{
 const empty=structuredClone(receipt.valuation);empty.valuation_view.facts=empty.valuation_view.facts.filter(f=>f.kind!=='publication');
 await mounted(empty,async({select})=>assert.equal(select.value,''));
 const tied=structuredClone(receipt.valuation);for(const f of tied.valuation_view.facts)if(f.kind==='publication')f.value.confirmed_ms=publications[1].value.confirmed_ms;
 await mounted(tied,async({select})=>assert.equal(select.value,''));
});
test('foreign or unscoped publications cannot become the automatic company reading',async()=>{
 for(const fault of ['foreign','missing']){
  const value=structuredClone(receipt.valuation);
  for(const row of value.valuation_view.facts)if(row.kind==='publication'){
   if(fault==='foreign')row.value.frozen_candidate.scope.entity='other-company';
   else delete row.value.frozen_candidate.scope;
  }
  await mounted(value,async({select})=>assert.equal(select.value,''));
 }
});

test('read-only confirmed valuation retains sensitivity reading while editing and publication stay unavailable',async()=>{
 await mounted(receipt.valuation,async({host,choose})=>{
  const action=name=>[...host.querySelectorAll('.valuation-main-actions button')].find(b=>b.textContent.trim()===name);
  assert.equal(action('编辑假设').disabled,true);
  assert.equal(action('确认版本').disabled,true);
  assert.equal(action('敏感性').disabled,false,'read-only archives must allow reading the frozen matrix');
  await act(async()=>action('敏感性').click());
  const publication=host.querySelector('[data-valuation-publication="'+latestId.split(':')[1]+'"]');
  assert.equal(publication.hidden,false);
  assert.match(publication.textContent,/公允价值区间 10 — 60 USD/);
  assert.ok(publication.querySelector('[aria-label="估值敏感性表，可横向滚动"]'));
  await choose('');assert.equal(action('敏感性').disabled,true,'no selected calculation must not offer sensitivity');
 });
});
test('confirmed reading shows the frozen forecast interval instead of inventing a missing fiscal year',async()=>{
 const value=structuredClone(receipt.valuation);
 const publication=value.valuation_view.facts.find(f=>f.kind==='publication'&&'publication:'+f.value.id===latestId).value;
 publication.frozen_candidate.forecast_start_ms=Date.parse('2026-11-07T09:15:00Z');
 publication.frozen_candidate.forecast_end_ms=Date.parse('2029-11-06T09:15:00Z');
 await mounted(value,async({host})=>{
  const page=host.querySelector('.valuation-confirmed-page');
  assert.match(page.textContent,/预测期间/);
  assert.match(page.textContent,/2026-11-07.*2029-11-06/);
  assert.doesNotMatch(page.textContent,/财年待读取|目标财年/);
 });
});

test('missing, reversed or malformed forecast bounds remain unknown without borrowing confirmation dates',async()=>{
 for(const end of [undefined,null,"1825532382000",1]){
  const value=structuredClone(receipt.valuation);
  for(const row of value.valuation_view.facts)if(row.kind==='publication')row.value.frozen_candidate.forecast_end_ms=end;
  await mounted(value,async({host})=>{
   assert.match(host.querySelector('.valuation-confirmed-page').textContent,/预测期间未提供/);
   assert.equal(host.querySelector('.valuation-basis > div:nth-child(2) span').textContent,'未提供');
  });
 }
});
