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
const {FileFlow}=await server.ssrLoadModule('/src/FileFlow.tsx');
const actual=JSON.parse(readFileSync('../../.runtime/g16-broker-actual-01.json','utf8'));
after(async()=>{await server.close();await window.happyDOM.close()});
for(const kind of ['source','receipt'])test(`normal broker ${kind} feedback uses actual native rejection`,async()=>{
 const record=actual.find(r=>r.kind===kind),file=record.sourceResponse.file;
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[];
 const id=kind==='source'?'eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee':file.id;
 const expected={action:kind==='source'?'file_source':'file_receipt',file_id:id};
 const request=async operation=>{calls.push(operation);assert.deepEqual(operation,expected);throw record.error};
 const props={accounts:[],securities:[],files:kind==='receipt'?[file]:[],request};
 try{
  await act(async()=>{root.render(h(FileFlow,{...props,...(kind==='source'?{requestedFile:{id,revision:1}}:{})}));await new Promise(r=>setTimeout(r,20))});
  if(kind==='receipt')await act(async()=>{const select=host.querySelector('[aria-label="已保存来源"]');assert.ok(select);select.value=id;select.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,20))});
  assert.deepEqual(calls,[expected]);
  const alert=[...host.querySelectorAll('[role="alert"]')].find(e=>e.textContent===record.error);assert.ok(alert);
  assert.doesNotMatch(alert.textContent,/synthetic-private|C:\/private|token-account/);
  assert.match(alert.textContent,/第\d+行，第\d+列/);
  assert.equal(calls.length,1,'failure must not write or automatically retry');
  assert.ok(![...host.querySelectorAll('button')].some(b=>b.textContent.includes('确认整文件写入')&&!b.disabled));
  if(kind==='source'){
   await act(async()=>{root.render(h(FileFlow,{...props,requestedFile:{id,revision:2}}));await new Promise(r=>setTimeout(r,20))});
   assert.deepEqual(calls,[expected,expected],'explicit source navigation may retry only its original read');
  }
 }finally{await act(async()=>root.unmount());host.remove()}
});
