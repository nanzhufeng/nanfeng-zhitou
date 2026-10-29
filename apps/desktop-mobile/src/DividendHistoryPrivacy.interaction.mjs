import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g16-dividend-actual-01.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {DividendReceiptPanel}=await server.ssrLoadModule('/src/DividendReceiptPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
for(const requestCase of [false,true])test(`actual dividend ${requestCase?'application request':'cash receipt'} rejection preserves owner selection and human draft`,async()=>{
 const a=actual.find(a=>a.requestCase===requestCase),v=a.normalView.dividend_receipt_view,p=a.normalPreview.dividend_receipt_preview,s=a.normalSaved.dividend_receipt_saved;
 const operation=a.requests[0],error=a.errors[0],calls=[];let views=0,reads=0;
 assert.doesNotMatch(error,/synthetic-private|C:\/private|token-account/);
 const request=async o=>{
  calls.push(o);
  if(o.action==='accounts'){assert.deepEqual(o,{action:'accounts'});return a.normalAccounts;}
  if(o.action==='dividend_receipt_view'){
   assert.deepEqual(o,{action:'dividend_receipt_view',account:v.account,business_ms:v.business_ms});
   if(++views>1&&requestCase){assert.deepEqual(o,operation);throw error;}return a.normalView;
  }
  if(o.action==='dividend_receipt_prepare'){
   assert.deepEqual(o,{action:'dividend_receipt_prepare',draft:{account:v.account,business_ms:v.business_ms,application_id:p.receipt.application_id,cash_root:p.receipt.cash_root,evidence:p.receipt.evidence}});return a.normalPreview;
  }
  if(o.action==='dividend_receipt_finish'){assert.deepEqual(o,{action:'dividend_receipt_finish',token:p.token,confirmed:true});return a.normalSaved;}
  assert.deepEqual(o,operation);reads++;throw error;
 };
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=async text=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>b.click());};
 const change=async(label,value)=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e);await act(async()=>{if(e.tagName==='SELECT')e.value=value;else Object.getOwnPropertyDescriptor(e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));});};
 try{
  await act(async()=>root.render(createElement(DividendReceiptPanel,{readonly:false,request})));
  await click('读取本人账户');await change('分红到账账户',v.account);await change('分红权益现金截止',new Date(v.business_ms).toISOString().slice(0,23));await click('读取已应用分红权益');
  await change('分红权益',p.receipt.application_id);await change('分红现金事实',p.receipt.cash_root);await change('分红到账核对依据',p.receipt.evidence);
  if(!requestCase){await click('预览分红到账关联');assert.ok(host.querySelector('[aria-label="分红到账关联预览"]'));await act(async()=>host.querySelector('input[type=checkbox]').click());await click('确认关联现有现金');assert.match(host.textContent,/到账关联已保存/);}
  const count=calls.length;
  for(let i=0;i<2;i++){
   await click(requestCase?'读取已应用分红权益':'核对本次到账回执');
   assert.equal(host.querySelector('[role="status"]').textContent,error);
   assert.equal(host.querySelector('[aria-label="分红到账核对依据"]').value,p.receipt.evidence);
   assert.equal(host.querySelector('[aria-label="分红权益"]').value,p.receipt.application_id);assert.equal(host.querySelector('[aria-label="分红现金事实"]').value,p.receipt.cash_root);
   assert.doesNotMatch(host.textContent,/synthetic-private|C:\/private|token-account/);
   if(!requestCase){assert.ok(host.querySelector('[aria-label="分红到账关联预览"]').textContent.includes(s.receipt.cash_root));assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='确认关联现有现金').disabled,true);}
  }
  assert.equal(calls.length,count+2);assert.deepEqual(calls.slice(count),[operation,operation]);assert.equal(requestCase?views:reads,requestCase?3:2);
  assert.equal(a.allOriginalTableValuesPreserved,true);assert.equal(a.newBadBytesAndHashPreserved,true);
 }finally{await act(async()=>root.unmount());host.remove();}
});
