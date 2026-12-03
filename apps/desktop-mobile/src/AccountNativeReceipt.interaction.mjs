import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// This integration contract requires a fresh, separately generated Native receipt.
const receipt=JSON.parse(await readFile(process.env.NANFENG_ACCOUNT_NATIVE_RECEIPT,'utf8'));
assert.equal(receipt.native_single_net_lifecycle.length,4);
assert.equal(receipt.native_mixed_sessions.length,4);
const channelReceipt=process.env.NANFENG_ACCOUNT_CHANNEL_RECEIPT?JSON.parse(await readFile(process.env.NANFENG_ACCOUNT_CHANNEL_RECEIPT,'utf8')):receipt;
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {AccountRiskPanel}=await server.ssrLoadModule('/src/AccountRiskPanel.tsx');
const {profitRows,analysisShareText}=await server.ssrLoadModule('/src/accountAnalysis.ts');
after(async()=>{await server.close();await browser.happyDOM.close()});
test('Native single-net lifecycle preserves unknowns, exact corrected losses and private sharing at the UI seam',()=>{
 const filter={sign:'all',category:'',search:'',sort:'profit_desc'};
 for(const c of receipt.native_single_net_lifecycle){
  const before=profitRows(c.before.rows,filter);assert.equal(before[0].profit,null);
  assert.equal(profitRows(c.paid.rows,{...filter,sign:'gain'}).length,1);
  const expected=c.reverse?(c.first_source?'-1':null):'7.75';assert.equal(c.current.rows[0].profit,expected);
  assert.equal(profitRows(c.current.rows,{...filter,sign:'loss'}).length,expected==='-1'?1:0);
  const shared=analysisShareText(c.paid.rows,true,'合成正式账户',null,null);
  assert.ok(!shared.includes('7.75'));assert.ok(!shared.includes('8.75'));
 }
});
test('Native mixed market evidence reaches risk disclosure and missing/conflicting calendars retain unknown statistics',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 try{
  for(const [n,r] of receipt.native_mixed_sessions.entries()){
   await act(async()=>root.render(h(AccountRiskPanel,{value:r.risk,masked:false,onReference:()=>{}})));
   assert.match(node.textContent,/至少20个/);
   assert.equal(r.risk.volatility,null,'a single certified interval still cannot manufacture normal risk');
   const summary=[...node.querySelectorAll('summary')].find(e=>e.textContent==='交易日历来源');
   if(n===2){assert.match(node.textContent,/每个交易区间/);assert.ok(summary);assert.match(summary.parentElement.textContent,/Native market 0 closure/);assert.match(summary.parentElement.textContent,/Native market 1 closure/);}
   else {assert.doesNotMatch(node.textContent,/每个交易区间/);assert.equal(summary,undefined);}
   await act(async()=>root.render(h(AccountRiskPanel,{value:r.risk,masked:true,onReference:()=>{}})));
   assert.equal(node.querySelector('[aria-label="每区间无风险参考收益"]'),null);
   assert.match(node.textContent,/••••/);
  }
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('Native five-channel full scope preserves fourteen separate positions and one shared cash owner in the workspace',async()=>{
 const {FundAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
 const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
 const value=channelReceipt.native_five_channels.current;
 for(const child of channelReceipt.native_five_channels.children){assert.equal(child.principal_return.principal,null);assert.ok(child.allocation.entries.every(e=>e.kind!=='cash'),'a partial channel cannot reuse full-scope cash');}
assert.equal(value.rows.length,14);assert.equal(value.allocation.cash,'1000');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();
 const render=masked=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'native-five-channel',account:value.accounts.join(':'),accounts:value.accounts.map((id,n)=>({id,label:'合成渠道'+n})),request:async()=>({fund_account_analysis:value}),masked,initialTab:'资产情况',onBack(){}})));
 try{
  await act(async()=>render(false));
  const allocation=node.querySelector('[aria-label="同日资产配置"]');assert.ok(allocation);assert.match(allocation.textContent,/2,?540\.00/);assert.match(allocation.textContent,/1,?000\.00/);
  const profit=[...node.querySelectorAll('button')].find(b=>b.textContent==='基金盈亏');assert.ok(profit);await act(async()=>profit.click());
  assert.equal(node.querySelectorAll('.analysis-profit-row').length,14);
  await act(async()=>render(true));assert.doesNotMatch(node.textContent,/2,?540\.00/);assert.doesNotMatch(node.textContent,/1,?000\.00/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
