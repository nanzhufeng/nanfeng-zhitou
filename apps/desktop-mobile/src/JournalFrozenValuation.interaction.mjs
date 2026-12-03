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
test('saved journal opens its exact old valuation and returns without writing',async()=>{
 const c=await setup();try{await click(c.host,'读取此冻结估值版本');assert.equal(visible(c.host.querySelector(`[data-valuation-publication="${c.old.id}"]`)),true);assert.equal(visible(c.host.querySelector(`[data-valuation-publication="${c.newer.id}"]`)),false);await click(c.host,'返回原投资日志');assert.equal(c.returned(),1);assert.deepEqual(c.calls.map(x=>x.action),['valuation_view']);}finally{await c.close()}
});
for(const failure of ['missing','foreign','network'])test(`frozen valuation ${failure} keeps original target available for retry`,async()=>{
 const c=await setup();try{
  const bad=structuredClone(c.view);if(failure==='missing')bad.facts=bad.facts.filter(f=>f.value.id!==c.old.id);if(failure==='foreign')bad.facts.find(f=>f.value.id===c.old.id).value.frozen_candidate.scope.owner='foreign';c.setResponse(failure==='network'?Error('isolated read failure'):{valuation_view:bad});
  await click(c.host,'读取此冻结估值版本');assert.ok(c.host.querySelector('[aria-label="冻结估值版本交接"]'));assert.equal(c.host.querySelector(`[data-valuation-publication="${c.newer.id}"]`),null);
  c.setResponse({valuation_view:c.view});await click(c.host,'读取此冻结估值版本');assert.equal(visible(c.host.querySelector(`[data-valuation-publication="${c.old.id}"]`)),true);assert.ok(c.calls.every(x=>x.action==='valuation_view'));
 }finally{await c.close()}
});
test('late frozen read cannot consume a newer journal target',async()=>{
 const c=await setup();try{
  let release;const waiting=new Promise(resolve=>release=resolve);c.props.request=()=>waiting;await c.render();
  const button=[...c.host.querySelectorAll('button')].find(x=>x.textContent==='读取此冻结估值版本');await act(async()=>button.click());
  c.props.frozenValuationRequest={target:{...c.target,publicationId:c.newer.id},revision:2};await c.render();
  await act(async()=>release({valuation_view:c.view}));assert.ok(c.host.querySelector('[aria-label="冻结估值版本交接"]'));assert.equal(c.host.querySelector(`[data-valuation-publication="${c.old.id}"]`),null);
  c.props.request=async()=>({valuation_view:c.view});await c.render();await click(c.host,'读取此冻结估值版本');assert.equal(visible(c.host.querySelector(`[data-valuation-publication="${c.newer.id}"]`)),true);
 }finally{await c.close()}
});
test('same-company frozen reading preserves an existing estimate draft',async()=>{
 const c=await setup();try{
  await click(c.host,'读取此冻结估值版本');await click(c.host,'返回原投资日志');
  const input=c.host.querySelector('[aria-label="估值输入 JSON"]');assert.ok(input);
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(input,'original unsaved valuation');input.dispatchEvent(new Event('input',{bubbles:true}))});
  c.props.frozenValuationRequest={target:c.target,revision:2};await c.render();await click(c.host,'读取此冻结估值版本');assert.equal(input.value,'original unsaved valuation');assert.ok(c.calls.every(x=>x.action==='valuation_view'));
 }finally{await c.close()}
});
test('cross-company frozen reading requires explicit draft replacement and retains it on failure',async()=>{
 const c=await setup();try{
  await click(c.host,'读取此冻结估值版本');const input=c.host.querySelector('[aria-label="估值输入 JSON"]');
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(input,'original unsaved valuation');input.dispatchEvent(new Event('input',{bubbles:true}))});
  const other={...c.target,instrument:'d'.repeat(32)};c.props.securities=[...actual.securities,{...actual.securities[0],catalog:other.catalog,instrument:other.instrument,symbol:'SECOND'}];c.props.frozenValuationRequest={target:other,revision:2};await c.render();const count=c.calls.length;
  await click(c.host,'读取此冻结估值版本');assert.equal(c.calls.length,count);assert.equal(input.value,'original unsaved valuation');
  c.setResponse(Error('isolated failure'));await click(c.host,'放弃当前估值草稿并读取');assert.equal(input.value,'original unsaved valuation');assert.ok(c.host.querySelector('[aria-label="冻结估值版本交接"]'));
  await click(c.host,'留在当前估值');assert.equal(input.value,'original unsaved valuation');assert.ok(c.calls.every(x=>x.action==='valuation_view'));
 }finally{await c.close()}
});
