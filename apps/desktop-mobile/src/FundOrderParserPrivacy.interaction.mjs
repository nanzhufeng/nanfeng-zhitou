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
const {FundOrderPanel}=await server.ssrLoadModule('/src/FundOrderPanel.tsx');
const {FundSettlementPanel}=await server.ssrLoadModule('/src/FundSettlementPanel.tsx');
const actual=JSON.parse(readFileSync('../../.runtime/g16-order-parser-actual-02.json','utf8'));
after(async()=>{await server.close();await window.happyDOM.close()});
for(const [index,entry] of actual.orders.entries())test(`normal order history uses actual safe parser feedback ${index}`,async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[];
 const request=async o=>{calls.push(o);assert.ok(['fund_view','fund_orders_view'].includes(o.action));assert.deepEqual(o,{action:o.action});return entry.response};
 try{
  await act(async()=>{root.render(h(FundOrderPanel,{readonly:false,request}));});
  const button=[...host.querySelectorAll('button')].find(e=>e.textContent==='读取基金候选与投影');assert.ok(button);
  await act(async()=>{button.click();await new Promise(r=>setTimeout(r,30))});
  assert.deepEqual(calls,[{action:'fund_view'},{action:'fund_orders_view'}]);
  const facts=entry.response.fund_orders_view.facts.filter(f=>f.kind==='file'||f.kind==='termination_file');
  for(const {file} of facts){
   assert.equal(file.wire,null);assert.ok(file.issues.length);
   const feedback=[...host.querySelectorAll('p')].find(e=>e.textContent.includes(file.issues[0]));assert.ok(feedback);
   assert.doesNotMatch(feedback.textContent,/synthetic-private|C:\/private|account-456/);assert.match(feedback.textContent,/第\d+行，第\d+列/);
   const sourcePanel=[...host.querySelectorAll('details')].find(e=>e.getAttribute('aria-label')===('基金确认资料 '+file.id)||e.getAttribute('aria-label')===('基金终止资料 '+file.id));assert.ok(sourcePanel);
   const read=[...sourcePanel.querySelectorAll('button')].find(e=>['查看独立确认原文','查看终止原文'].includes(e.textContent));assert.ok(read);await act(async()=>read.click());
   assert.ok([...host.querySelectorAll('pre')].some(e=>e.textContent===new TextDecoder().decode(new Uint8Array(file.raw))));
   const back=[...host.querySelectorAll('button')].find(e=>e.textContent==='返回基金订单');assert.ok(back);await act(async()=>back.click());
  }
  assert.equal([...host.querySelectorAll('button')].filter(e=>['预览独立基金确认','预览来源终止事实'].includes(e.textContent)).length,0);
 }finally{await act(async()=>root.unmount());host.remove()}
});
test('normal settlement history uses actual safe parser feedback and keeps evidence',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[];
 const response=actual.settlement.response;
 const request=async o=>{calls.push(o);assert.deepEqual(o,{action:o.action});assert.ok(['fund_orders_view','fund_settlement_view'].includes(o.action));return response};
 try{
  await act(async()=>root.render(h(FundSettlementPanel,{readonly:false,request})));
  const button=[...host.querySelectorAll('button')].find(e=>e.textContent==='读取基金结算与现金');assert.ok(button);
  await act(async()=>{button.click();await new Promise(r=>setTimeout(r,30))});
  assert.deepEqual(calls,[{action:'fund_orders_view'},{action:'fund_settlement_view'}]);
  const file=response.fund_settlement_view.files[0];assert.equal(file.wire,null);
  const feedback=[...host.querySelectorAll('p')].find(e=>e.textContent.includes(file.issues[0]));assert.ok(feedback);
  assert.doesNotMatch(feedback.textContent,/synthetic-private|C:\/private|account-789/);assert.match(feedback.textContent,/第\d+行，第\d+列/);
  const read=[...host.querySelectorAll('button')].find(e=>e.textContent==='查看结算原件');assert.ok(read);await act(async()=>read.click());
  assert.ok([...host.querySelectorAll('pre')].some(e=>e.textContent===new TextDecoder().decode(new Uint8Array(file.raw))));
  const back=[...host.querySelectorAll('button')].find(e=>e.textContent==='返回基金结算');assert.ok(back);await act(async()=>back.click());
  assert.equal([...host.querySelectorAll('button')].filter(e=>e.textContent==='选择此结算来源').length,0);
 }finally{await act(async()=>root.unmount());host.remove()}
});
