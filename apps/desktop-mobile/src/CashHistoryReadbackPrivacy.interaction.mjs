import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ActivityCashImport}=await server.ssrLoadModule('/src/ActivityCashImport.tsx');
const actual=JSON.parse(readFileSync('../../.runtime/g16-cash-actual-01.json','utf8'));
after(async()=>{await server.close();await window.happyDOM.close()});
for(const record of actual)test(`normal cash receipt retains safe native ${record.kind} rejection`,async()=>{
 const file=record.sourceResponse.file,calls=[];
 const initial=file.activity_source_account?[{action:'activity_cash_mapping',source_account:file.activity_source_account,currency:'USD'}]:[];
 const mapping={action:'activity_cash_mapping',source_account:file.activity_source_account,currency:'USD'};
 const receipt={action:'activity_cash_import_receipt',file_id:file.id,source_line:6};
 const request=async operation=>{
  calls.push(operation);
  if(operation.action==='activity_cash_mapping'){assert.deepEqual(operation,mapping);return {activity_cash_mapping:{source_account:file.activity_source_account,currency:'USD',account:null}}}
  assert.deepEqual(operation,receipt);throw record.error;
 };
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>{root.render(h(ActivityCashImport,{file,accounts:[],revision:1,request,initialLine:6}));await new Promise(r=>setTimeout(r,20))});
  assert.deepEqual(calls,initial);
  const button=[...host.querySelectorAll('button')].find(b=>b.textContent==='读取原文行入账回执');assert.ok(button);
  await act(async()=>{button.click();await new Promise(r=>setTimeout(r,20))});
  assert.deepEqual(calls,[...initial,receipt]);
  const alert=host.querySelector('[role="alert"]');assert.ok(alert);assert.equal(alert.textContent,record.error);
  assert.match(alert.textContent,/第\d+行，第\d+列/);assert.doesNotMatch(alert.textContent,/synthetic-private|C:\/private|token-account/);
  assert.equal(host.querySelector('[aria-label="存取款来源行"]').disabled,false);
  await act(async()=>{button.click();await new Promise(r=>setTimeout(r,20))});
  assert.deepEqual(calls,[...initial,receipt,receipt],'explicit retry only rereads the same receipt');
 }finally{await act(async()=>root.unmount());host.remove()}
});
