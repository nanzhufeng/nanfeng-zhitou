import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g16-archive-actual-01.json','utf8'));
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FileFlow}=await server.ssrLoadModule('/src/FileFlow.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
for(const row of actual)test(`normal derived source survives ${row.kind} actual historical rejection`,async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];
 const normalRead={action:'file_source',file_id:row.fileId},receiptRead={action:'file_receipt',file_id:row.fileId};
 const request=async operation=>{
  calls.push(operation);
  if(calls.length===1){assert.deepEqual(operation,normalRead);return row.normal;}
  if(calls.length===2){assert.deepEqual(operation,receiptRead);return row.normalReceipt;}
  assert.deepEqual(operation,row.request);throw row.error;
 };
 const props={accounts:row.normal.accounts,securities:row.normal.securities,files:[],request};
 try{
  await act(async()=>{root.render(createElement(FileFlow,{...props,requestedFile:{id:row.fileId,revision:1}}));await new Promise(resolve=>setTimeout(resolve,20))});
  assert.deepEqual(calls,[normalRead,receiptRead]);
  assert.ok(host.textContent.includes(row.normal.file.name),'normal actual source visible');
  for(const revision of [2,3]){
   await act(async()=>{root.render(createElement(FileFlow,{...props,requestedFile:{id:row.request.file_id,revision}}));await new Promise(resolve=>setTimeout(resolve,20))});
   const alert=[...host.querySelectorAll('[role="alert"]')].find(node=>node.textContent===row.error);assert.ok(alert);
   assert.doesNotMatch(alert.textContent,/synthetic-private|token-account|C:\/private|第0行|第0列/);
   assert.ok(host.textContent.includes(row.normal.file.name),'failed navigation retains normal source');
  }
  assert.deepEqual(calls,[normalRead,receiptRead,row.request,row.request],'explicit retries only; no auto writes');
  assert.ok(![...host.querySelectorAll('button')].some(button=>button.textContent.includes('确认整文件写入')&&!button.disabled));
 }finally{await act(async()=>root.unmount());host.remove()}
});
