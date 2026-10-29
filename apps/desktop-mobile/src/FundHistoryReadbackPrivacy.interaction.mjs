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
const feedback=JSON.parse(readFileSync('../../.runtime/g16-readback-actual-01.json','utf8'));
const prior=JSON.parse(readFileSync('../../.runtime/g16-order-parser-actual-02.json','utf8'));
after(async()=>{await server.close();await window.happyDOM.close()});
for(const kind of ['order','settlement'])test(`normal ${kind} read failure shows the actual safe native error`,async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[];
 const error=feedback.find(e=>e.kind===kind).error;
 const actions=kind==='order'?['fund_view','fund_orders_view']:['fund_orders_view','fund_settlement_view'];
 const response=kind==='order'?prior.orders[0].response:prior.settlement.response;
 const request=async o=>{calls.push(o);assert.deepEqual(o,{action:actions[calls.length-1]});if(calls.length===2)throw error;return response};
 try{
  await act(async()=>root.render(h(kind==='order'?FundOrderPanel:FundSettlementPanel,{readonly:false,request})));
  const label=kind==='order'?'读取基金候选与投影':'读取基金结算与现金';
  const button=[...host.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(button);
  await act(async()=>{button.click();await new Promise(r=>setTimeout(r,30))});
  assert.deepEqual(calls,actions.map(action=>({action})));
  const message=[...host.querySelectorAll('[role="status"]')].find(e=>e.textContent.includes(error));assert.ok(message);
  assert.doesNotMatch(message.textContent,/synthetic-private|C:\/private|token-account/);
  assert.match(message.textContent,/第\d+行，第\d+列/);
  assert.equal(button.disabled,false,'failed read must allow an explicit retry');
  assert.equal(calls.length,2,'failure must not issue a write or automatic retry');
 }finally{await act(async()=>root.unmount());host.remove()}
});
