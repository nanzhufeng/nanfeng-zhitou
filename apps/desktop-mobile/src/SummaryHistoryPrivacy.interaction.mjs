import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g16-summary-actual-01.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {CurrencySummaryPanel}=await server.ssrLoadModule('/src/CurrencySummaryPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('actual frozen net worth and FX human draft survive explicit history reread rejection',async()=>{
 const operation=actual.requests[0],error=actual.errors[0],frozen=actual.normal.summary_history[0];
 assert.match(error,/第\d+行，第\d+列/);assert.doesNotMatch(error,/synthetic-private|C:\/private|token-account/);
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];
 const request=async input=>{assert.deepEqual(input,operation);calls.push(input);if(calls.length===1)return actual.normal;throw error};
 const button=()=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent==='读取冻结汇总历史');assert.ok(b);return b};
 try{
  await act(async()=>root.render(createElement(CurrencySummaryPanel,{owner:frozen.owner,readonly:false,revision:1,reportCurrency:'USD',accounts:[],request})));
  await act(async()=>button().click());assert.equal(calls.length,1);
  const history=host.querySelector('[aria-label="冻结净资产历史"]');assert.ok(history);assert.ok(history.textContent.includes(frozen.id));assert.ok(history.textContent.includes(frozen.net_worth.version));
  const input=host.querySelector('[aria-label="FX归档理由"]');assert.ok(input);
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'Retain human FX draft');input.dispatchEvent(new window.Event('input',{bubbles:true}))});
  for(let i=0;i<2;i++){
   assert.equal(button().disabled,false);await act(async()=>button().click());
   assert.ok([...host.querySelectorAll('[role="status"]')].some(e=>e.textContent===error));assert.equal(input.value,'Retain human FX draft');
   assert.ok(host.querySelector('[aria-label="冻结净资产历史"]').textContent.includes(frozen.id));assert.doesNotMatch(host.textContent,/synthetic-private|C:\/private|token-account/);
   assert.equal([...host.querySelectorAll('button')].some(b=>b.textContent==='确认冻结汇总'&&!b.disabled),false);
  }
  assert.deepEqual(calls,[operation,operation,operation]);assert.equal(actual.allOriginalTableValuesPreserved,true);assert.equal(actual.originalAndBadSnapshotBytesPreserved,true);
 }finally{await act(async()=>root.unmount());host.remove()}
});
