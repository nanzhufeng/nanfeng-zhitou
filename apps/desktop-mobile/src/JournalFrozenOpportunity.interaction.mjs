import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync(new URL('../tests/fixtures/private-frozen-valuation151.json',import.meta.url),'utf8'));
const window=new Window({url:'http://frozen-valuation.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node','MutationObserver'])globalThis[key]=key==='window'?window:window[key];
globalThis.getComputedStyle=window.getComputedStyle.bind(window);globalThis.IS_REACT_ACT_ENVIRONMENT=true;
window.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({optimizeDeps:{noDiscovery:true,include:[]},server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const visible=e=>!e.closest('[hidden]');
async function click(host,name){const buttons=[...host.querySelectorAll('button')].filter(e=>visible(e)&&(e.textContent===name||e.getAttribute('aria-label')===name));assert.equal(buttons.length,1,name);assert.equal(buttons[0].disabled,false,name);await act(async()=>{buttons[0].click();await new Promise(r=>setTimeout(r,10))})}
async function setup(){
 const view=structuredClone(actual.valuation_view),old=view.facts.find(f=>f.kind==='publication').value;
 const newer={...structuredClone(old),id:'a'.repeat(32),version:old.version+1};view.facts.push({kind:'publication',value:newer});
 const target={owner:view.scope.owner,catalog:view.scope.catalog,instrument:view.scope.entity,publicationId:old.id,decisionId:'b'.repeat(32)};
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];let response={valuation_view:view},returned=0;
 const props={active:true,confirmedLayout:true,readonly:false,securities:actual.securities,request:async op=>{calls.push(op);if(response instanceof Error)throw response;return response;},frozenValuationRequest:{target,revision:1},onReturnToJournal:()=>returned++};
 const render=async()=>{await act(async()=>root.render(h(ValuationPanel,props)))};await render();
 return {host,root,view,old,newer,target,props,calls,render,setResponse:r=>{response=r},returned:()=>returned,close:async()=>{await act(async()=>root.unmount());host.remove()}};
}

for(const failure of ['none','missing','changed','valuation','foreign','network'])test(`exact opportunity original ${failure}`,async()=>{
 const c=await setup();try{
  const report=structuredClone(c.view.reports[0]);assert.ok(report);
  report.status='unknown';report.input_fingerprint='original-journal-fingerprint';report.request.as_of_ms=100;
  c.props.frozenValuationRequest={target:{...c.target,publicationId:report.valuation.id,opportunity:report},revision:2};
  const response=structuredClone(c.view);
  if(failure==='missing')response.reports=[];
  if(failure==='changed')response.reports[0].observation.assessment_reason='changed';
  if(failure==='valuation')response.reports[0].valuation.id='wrong';
  if(failure==='foreign')response.scope.owner='foreign';
  c.setResponse(failure==='network'?Error('isolated unavailable'):{valuation_view:response});await c.render();
  await click(c.host,'读取此机会原观察');
  if(failure!=='none')assert.equal(c.host.querySelector('[aria-label="日志引用的机会原观察"]'),null);
  else {const original=c.host.querySelector('[aria-label="日志引用的机会原观察"]');assert.ok(original);assert.ok(original.textContent.includes('original-journal-fingerprint'));await click(c.host,'返回原投资日志');assert.equal(c.returned(),1);}
  assert.ok(c.calls.every(x=>x.action==='valuation_view'));
 }finally{await c.close()}
});

test('late opportunity lookup cannot replace a later valuation target',async()=>{
 const c=await setup();try{
  const report=structuredClone(c.view.reports[0]);c.props.frozenValuationRequest={target:{...c.target,publicationId:report.valuation.id,opportunity:report},revision:2};
  let release;c.props.request=()=>new Promise(resolve=>release=resolve);await c.render();
  const button=[...c.host.querySelectorAll('button')].find(x=>x.textContent==='读取此机会原观察');await act(async()=>button.click());
  c.props.frozenValuationRequest={target:{...c.target,publicationId:c.newer.id},revision:3};await c.render();
  await act(async()=>release({valuation_view:c.view}));assert.equal(c.host.querySelector('[aria-label="日志引用的机会原观察"]'),null);
  c.props.request=async()=>({valuation_view:c.view});await c.render();await click(c.host,'读取此冻结估值版本');assert.equal(visible(c.host.querySelector(`[data-valuation-publication="${c.newer.id}"]`)),true);
 }finally{await c.close()}
});
