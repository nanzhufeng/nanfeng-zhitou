import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g16-fund-link-actual-01.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('actual fund association history and human draft survive explicit reread rejection',async()=>{
 const normal=actual.normalDecision,decision=normal.typed_decision_view.decisions[0],operation={action:'typed_decision_view'};
 const error=actual.errors[actual.requests.findIndex(request=>request.action===operation.action)];
 assert.match(error,/第\d+行，第\d+列/);assert.doesNotMatch(error,/synthetic-private|C:\/private|token-account/);
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 const request=async input=>{assert.deepEqual(input,operation);calls.push(input);if(calls.length===1)return normal;throw error};
 try{
  await act(async()=>root.render(createElement(TypedDecisionPanel,{readonly:false,securities:normal.securities,request,targetId:decision.id,targetRevision:1,journal:true})));
  assert.deepEqual(calls,[operation]);assert.ok(c.querySelector(`[aria-label="决定版本 ${decision.id}"]`));
  assert.match(c.textContent,/基金确认执行关联/);
  const input=c.querySelector('[aria-label="决定标题"]');assert.ok(input);
  await act(async()=>{const proto=input.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(input,'Retain current fund human draft');input.dispatchEvent(new window.Event('input',{bubbles:true}))});
  for(let i=0;i<2;i++){
   const button=[...c.querySelectorAll('button')].find(b=>b.textContent==='读取决定与执行关联');assert.ok(button);assert.equal(button.disabled,false);
   await act(async()=>{button.click();await new Promise(resolve=>setTimeout(resolve,20))});
   assert.ok([...c.querySelectorAll('[role="status"]')].some(e=>e.textContent===error));
   assert.equal(input.value,'Retain current fund human draft');assert.equal(c.querySelectorAll('[aria-label^="决定版本 "]').length,1);
   assert.doesNotMatch(c.textContent,/synthetic-private|C:\/private|token-account/);
   assert.equal(c.querySelector('[aria-label="确认基金执行关联"]')?.checked??false,false);
   assert.equal([...c.querySelectorAll('button')].some(b=>b.textContent==='确认保存基金关联'&&!b.disabled),false);
  }
  assert.deepEqual(calls,[operation,operation,operation]);assert.equal(actual.allOriginalTableValuesPreserved,true);assert.equal(actual.originalAndBadLinkBytesPreserved,true);
 }finally{await act(async()=>root.unmount());c.remove()}
});
