import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

// Replay an existing Native receipt; this test creates no ledger data or network requests.
const receipt=JSON.parse(await readFile(process.env.NANFENG_RISK_NATIVE_RECEIPT,'utf8'));
assert.equal(receipt.runtime_reopen_equal,true);
const reference=receipt.referenced.risk.reference;
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FundAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});

function fixture(){
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),requests=[];
 let transport=async op=>{
  assert.equal(op.action,'fund_ledger_account_analysis');
  assert.deepEqual(op.accounts,receipt.baseline.accounts);
  if(op.risk_reference)assert.deepEqual(op.risk_reference,reference);
  return {fund_account_analysis:op.risk_reference?receipt.referenced:receipt.baseline};
 };
 const render=(scope='reference-a')=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope,account:receipt.baseline.accounts.join(':'),accounts:receipt.accounts,ledgerSummary:receipt.summary,initialTab:'资产情况',masked:false,onBack:()=>{},request:op=>{requests.push(op);return transport(op)},benchmarkRead:async id=>{const r=receipt.histories.find(r=>r.id===id);assert.ok(r);return r}}))));
 const input=name=>node.querySelector(`[aria-label="${name}"]`);
 const fill=(name,value)=>act(async()=>{const e=input(name);assert.ok(e,name);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))});
 const click=text=>act(async()=>{const b=[...node.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);b.click()});
 return {node,root,cache,requests,render,input,fill,click,setTransport:fn=>transport=fn,close:async()=>{await act(async()=>root.unmount());node.remove()}};
}
test('unapplied risk reference survives tab and same-session remount, stays isolated by account scope',async()=>{
 const f=fixture();try{
  await f.render();const count=f.requests.length;
  await f.fill('每区间无风险参考收益',reference.per_interval);await f.fill('无风险参考来源',reference.source);
  assert.equal(f.requests.length,count,'editing a draft must not recalculate risk');
  await f.click('收益情况');await f.click('资产情况');
  assert.equal(f.input('无风险参考来源').value,reference.source);
  await act(async()=>f.root.render(null));await f.render();
  assert.equal(f.input('每区间无风险参考收益').value,reference.per_interval);
  assert.equal(f.input('无风险参考来源').value,reference.source);
  await f.render('reference-b');assert.equal(f.input('无风险参考来源').value,'');
  await f.render();assert.equal(f.input('无风险参考来源').value,reference.source);
  await act(async()=>f.node.querySelector('[aria-label="隐藏分析金额"]').click());
  assert.equal(f.input('无风险参考来源'),null);
  await act(async()=>f.node.querySelector('[aria-label="显示分析金额"]').click());
  assert.equal(f.input('无风险参考来源').value,reference.source);
  assert.ok(f.requests.every(r=>r.risk_reference===null));
 }finally{await f.close()}
});
test('failed reference read keeps the exact draft for retry; a late old read cannot replace the selected account',async()=>{
 const f=fixture();try{
  await f.render();await f.fill('每区间无风险参考收益',reference.per_interval);await f.fill('无风险参考来源',reference.source);
  let release;f.setTransport(op=>op.risk_reference?new Promise(resolve=>{release=resolve}):Promise.resolve({fund_account_analysis:receipt.baseline}));
  await f.click('应用参考收益');assert.ok(release);
  await f.render('reference-b');assert.equal(f.input('无风险参考来源').value,'');
  await act(async()=>release({fund_account_analysis:receipt.referenced}));
  assert.doesNotMatch(f.node.textContent,/0\.0886/);assert.equal(f.input('无风险参考来源').value,'');
  f.setTransport(async()=>{throw Error('isolated read failure')});await f.render();
  assert.match(f.node.textContent,/账户分析读取失败/);
  f.setTransport(async op=>{assert.deepEqual(op.risk_reference,reference);return {fund_account_analysis:receipt.referenced}});
  await f.click('重试');
  assert.equal(f.input('无风险参考来源').value,reference.source);assert.match(f.node.textContent,/0\.0886/);
 }finally{await f.close()}
});
test('apply uses exact Native reference; clearing an edited draft clears both fields and the applied calculation',async()=>{
 const f=fixture();try{
  await f.render();await f.fill('每区间无风险参考收益',reference.per_interval);await f.fill('无风险参考来源',reference.source);await f.click('应用参考收益');
  assert.deepEqual(f.requests.at(-1).risk_reference,reference);assert.match(f.node.textContent,/0\.0886/);
  await f.fill('无风险参考来源','尚未应用的不同假设');
  await f.click('清除参考收益');
  assert.equal(f.requests.at(-1).risk_reference,null);
  assert.equal(f.input('每区间无风险参考收益').value,'');assert.equal(f.input('无风险参考来源').value,'');
  assert.doesNotMatch(f.node.textContent,/0\.0886/);
  await f.fill('每区间无风险参考收益','0');await f.fill('无风险参考来源','另一个未应用草稿');
  await f.click('清除参考收益');
  assert.equal(f.input('每区间无风险参考收益').value,'');assert.equal(f.input('无风险参考来源').value,'');
 }finally{await f.close()}
});
