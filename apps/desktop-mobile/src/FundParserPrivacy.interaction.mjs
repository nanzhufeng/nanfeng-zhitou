import assert from 'node:assert/strict';
import { test, after } from 'node:test';
import { readFileSync } from 'node:fs';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window = new Window({ settings: { enableJavaScriptEvaluation:false, disableJavaScriptFileLoading:true, disableCSSFileLoading:true } });
for (const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node']) globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FundPanel}=await server.ssrLoadModule('/src/FundPanel.tsx');
const actual=JSON.parse(readFileSync('../../.runtime/g16-parser-actual-01.json','utf8')).response;
after(async()=>{await server.close();await window.happyDOM.close();});
test('normal fund history displays actual safe parse feedback and keeps explicit original evidence',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const calls=[];
 const request=async operation=>{calls.push(operation);assert.deepEqual(operation,{action:'fund_view'});return actual;};
 try{
  await act(async()=>{root.render(h(FundPanel,{readonly:true,request}));await new Promise(r=>setTimeout(r,30));});
  assert.equal(calls.length,1);
  const status=[...host.querySelectorAll('[role="status"]')].find(e=>e.textContent.startsWith('解析问题：'));
  assert.ok(status);assert.ok(status.textContent.includes(actual.fund_file.issues[0]));
  assert.doesNotMatch(status.textContent,/synthetic-private-token|C:\/private|account-123/);
  assert.match(status.textContent,/第1行，第\d+列/);
  assert.ok([...host.querySelectorAll('summary')].some(e=>e.textContent==='原始JSON证据'));
  assert.ok(host.querySelector('pre').textContent.includes('synthetic-private-token'));
  assert.equal([...host.querySelectorAll('button')].filter(e=>e.textContent==='预览此基金声明').length,0);
  assert.match(host.textContent,/未确认资料不参与对账/);
 }finally{await act(async()=>root.unmount());host.remove();}
});
