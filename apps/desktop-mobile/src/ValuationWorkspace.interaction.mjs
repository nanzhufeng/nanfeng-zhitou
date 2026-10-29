import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/valuation-contract.json','utf8'));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.requestAnimationFrame=callback=>window.requestAnimationFrame(callback);globalThis.IS_REACT_ACT_ENVIRONMENT=true;
window.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const visible=e=>!e.closest('[hidden]');
async function click(host,text){const found=[...host.querySelectorAll('button')].filter(e=>visible(e)&&e.textContent.startsWith(text));assert.equal(found.length,1,text);assert.equal(found[0].disabled,false);found[0].focus();await act(async()=>{found[0].click();await new Promise(r=>setTimeout(r,15))});return found[0];}
test('company selection is a separate readable step and returns to the original valuation overview position',async()=>{
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host),calls=[];
 const request=async op=>{calls.push(op);assert.equal(op.action,'valuation_view');return actual.reopened};
 try{
  await act(async()=>root.render(h(ValuationPanel,{confirmedLayout:true,confirmedHeading:h('header',null,h('h1',null,'研究')),readonly:false,securities:actual.boot.securities,request,storageKind:'ordinary'})));
  host.scrollTop=160;const origin=await click(host,'切换公司');
  assert.ok(host.querySelector('.valuation-workbench-heading'),'shared workbench heading');assert.equal([...host.querySelectorAll('.valuation-confirmed-page')].filter(visible).length,0);
  const select=host.querySelector('[aria-label="估值证券"]');assert.equal(visible(select),true);await act(async()=>{select.value=actual.reopened.valuation_view.scope.entity;select.dispatchEvent(new Event('change',{bubbles:true}))});
  await click(host,'读取估值与机会');assert.equal(visible(select),false);assert.equal(host.scrollTop,160);assert.equal(document.activeElement===origin,true);assert.equal(calls.length,1);assert.ok(host.textContent.includes(actual.boot.securities[0].symbol));
  await click(host,'编辑假设');assert.equal(visible(host.querySelector('.valuation-results')),false,'editing must not show version results');assert.equal(visible(host.querySelector('.valuation-workbench-scope')),false,'editing must not move company selection into the form');await click(host,'返回估值概览');await click(host,'确认版本');const version=host.querySelector('[aria-label="当前估值版本"]');await act(async()=>{version.value='candidate:'+actual.preview.valuation_preview.publication.frozen_candidate.id;version.dispatchEvent(new Event('change',{bubbles:true}))});const reason=host.querySelector('[aria-label="估值发布理由"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(reason,'保留未提交的估值理由');reason.dispatchEvent(new Event('input',{bubbles:true}))});
  await click(host,'返回估值概览');await click(host,'确认版本');assert.equal(reason.value,'保留未提交的估值理由');assert.equal(calls.length,1);
 }finally{await act(async()=>root.unmount());host.remove()}
});
