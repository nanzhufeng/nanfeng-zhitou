import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g16-journal-actual-01.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
const {InvestmentReviewPanel}=await server.ssrLoadModule('/src/InvestmentReviewPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
for(const row of actual)test(`normal ${row.kind} history and draft survive actual safe native rejection with explicit reread only`,async()=>{
 const decision=row.kind==='decision',normal=decision?row.normalDecisionResponse:row.normalReviewResponse;
 const frozen=decision?normal.typed_decision_view.decisions[0]:normal.investment_review_view.history[0];
 const action=decision?'typed_decision_view':'investment_review_view';
 const label=decision?'决定标题':'复盘标题',buttonText=decision?'读取决定与执行关联':'读取复盘与收益来源';
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 const request=async operation=>{assert.deepEqual(operation,{action});calls.push(operation);if(calls.length===1)return normal;throw row.error};
 try{
  await act(async()=>root.render(createElement(decision?TypedDecisionPanel:InvestmentReviewPanel,{readonly:false,securities:normal.securities,request,targetId:frozen.id,targetRevision:1,journal:true})));
  assert.deepEqual(calls,[{action}]);
  assert.ok(c.querySelector(`[aria-label="${decision?'决定':'复盘'}版本 ${frozen.id}"]`));
  const input=c.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);
  await act(async()=>{const proto=input.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(input,'Retain current human draft');input.dispatchEvent(new window.Event('input',{bubbles:true}))});
  for(let i=0;i<2;i++){
   const button=[...c.querySelectorAll('button')].find(b=>b.textContent===buttonText);assert.ok(button);assert.equal(button.disabled,false);
   await act(async()=>{button.click();await new Promise(r=>setTimeout(r,20))});
   const feedback=[...c.querySelectorAll('[role="status"]')].find(e=>e.textContent===row.error);assert.ok(feedback,'original panel must display the exact native feedback');assert.equal(feedback.textContent,row.error);
   assert.match(row.error,/第\d+行，第\d+列/);assert.doesNotMatch(row.error,/synthetic-private|C:\/private|token-account/);
   assert.equal(input.value,'Retain current human draft');
   assert.equal(c.querySelectorAll(`[aria-label^="${decision?'决定':'复盘'}版本 "]`).length,1,'rejection must not adopt any damaged version');
   assert.equal(c.textContent.includes('ddddddddddddddddddddddddddddddde'),false);
  }
  assert.deepEqual(calls,[{action},{action},{action}]);
  assert.equal(row.allOriginalBytesPreserved,true);assert.equal(row.badHistoryBytesPreserved,true);
 }finally{await act(async()=>root.unmount());c.remove()}
});
