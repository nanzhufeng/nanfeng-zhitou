import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://isolated.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
globalThis.localStorage=window.localStorage;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundSummaryPanel}=await server.ssrLoadModule('/src/FundSummaryPanel.tsx');
const {BrokerAssetWorkspace}=await server.ssrLoadModule('/src/BrokerAssetWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('a synchronous unavailable finance transport becomes a fund read error without blanking the app',async()=>{
 const host=document.createElement('div');document.body.append(host);const errors=[],root=createRoot(host,{onUncaughtError:e=>errors.push(e)});let calls=0;
 const props={request(){calls++;throw Error('Synthetic transport locked');},revision:0,active:false,owner:'synthetic',showSources:false,onBack(){},onManageScope(){}};
 try{
  await act(async()=>{root.render(h(FundSummaryPanel,props));});assert.equal(calls,0);
  await act(async()=>{root.render(h(FundSummaryPanel,{...props,active:true}));await new Promise(r=>setTimeout(r,20));});
  assert.equal(calls,1);assert.match(host.querySelector('[role=alert]').textContent,/统计范围读取失败/);assert.ok(host.querySelector('.asset-total-heading'));assert.deepEqual([...host.querySelectorAll('.confirmed-account-values strong')].map(e=>e.textContent),['—','—','—','—']);assert.deepEqual(errors,[]);
 }finally{await act(async()=>root.unmount());host.remove();}
});
test('a synchronous broker read failure preserves the source page and never presents another account snapshot',async()=>{
 const owner='synthetic-read-failure';window.localStorage.setItem(`nanfeng.asset-display-accounts.v1:${owner}`,JSON.stringify({ibkr:'account-one'}));
 const host=document.createElement('div');document.body.append(host);const errors=[],root=createRoot(host,{onUncaughtError:e=>errors.push(e)});let calls=0;
 try{
  await act(async()=>{root.render(h(BrokerAssetWorkspace,{source:'ibkr',owner,current:{fingerprint:'synthetic',query:{at_ms:0},rows:[{account:'account-one',currency:'USD',label:'SYNTHETIC',cash:'1',holdings:null,issues:[]}]},request(){calls++;throw Error('Synthetic transport locked');},assets:null,more:{current:null},onAnalysis(){}}));await new Promise(r=>setTimeout(r,20));});
  assert.match(host.querySelector('[role=alert]').textContent,/账户持仓读取失败/);assert.ok(host.querySelector('.confirmed-asset-holdings'));assert.equal(host.querySelectorAll('.confirmed-holdings-scroll tbody tr').length,0);assert.equal(calls,1);const retry=[...host.querySelectorAll('button')].find(button=>button.textContent==='重试读取持仓');assert.ok(retry);await act(async()=>{retry.click();await new Promise(r=>setTimeout(r,20));});assert.equal(calls,2);assert.match(host.querySelector('[role=alert]').textContent,/账户持仓读取失败/);assert.equal(host.querySelectorAll('.confirmed-holdings-scroll tbody tr').length,0);assert.deepEqual(errors,[]);
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.removeItem(`nanfeng.asset-display-accounts.v1:${owner}`);}
});
