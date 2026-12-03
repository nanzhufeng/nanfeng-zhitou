import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

// UI lifecycle fixtures only: no financial calculation, persistence or network.
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FundAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const accounts=[{id:'A',label:'甲渠道'},{id:'B',label:'乙渠道'}];
const reading=(extra={})=>({tab:'资产情况',period:'全部',from:'',to:'',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0,benchmarks:[],...extra});
const response=op=>({fund_account_analysis:{version:'fund-account-analysis-v2',accounts:op.accounts,rows:op.accounts.map(account=>({account,conid:account,symbol:account,name:account==='A'?'甲基金':'乙基金',currency:'CNY',category:'FUND',closed:false,profit:null,realized:null,unrealized_change:null,dividends:null,fees:null,taxes:null,value:'100',quantity:null,capital:null,purchases:null,rate:null,issues:[],records:[]})),from_date:null,to_date:null,risk:{sampling:'trading_sessions',samples:20,from_ms:null,to_ms:null,interval_ms:null,annualized:false,volatility:null,sharpe:null,beta:[],reference:op.risk_reference,issues:[]}}});
const mixedSummary={fingerprint:'confirmed-mixed-scope',query:{at_ms:Date.UTC(2026,0,6),currency:'CNY'},rows:[{account:'cash-S',label:'已确认证券账户',currency:'CNY'}],fund_portfolio:{scope:{groups:[{account:'A'},{account:'B'}],cash_accounts:['cash-S']}}};
const mixedResponse=op=>{const r=response(op);r.fund_account_analysis.rows.push({...r.fund_account_analysis.rows[0],account:'cash-S',category:'STK',conid:'security-S',symbol:'SYN_STK',name:'已确认范围证券',channel:'已确认证券账户',profit:'-1',realized:'-1'});return r};
function fixture(extra={},ledgerSummary){
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),ops=[];
 cache.set('analysis:fund:private:A:B:reading',reading(extra));
 let transport=async op=>response(op);
 const render=(scope='private',allowed=true,currentSummary=ledgerSummary)=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope,account:'A:B',accounts,ledgerSummary:currentSummary,initialTab:'资产情况',request:allowed?op=>{ops.push(op);return transport(op)}:undefined,masked:false,onBack:()=>{},benchmarkRead:async()=>{throw Error('No external sources in lifecycle test')}}))));
 const click=text=>act(async()=>{const b=[...node.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(b,text);b.click()});
 const input=label=>node.querySelector(`[aria-label="${label}"]`);
 const change=(label,value)=>act(async()=>{const e=input(label);assert.ok(e,label);if(e.tagName==='INPUT')Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,value);else e.value=value;e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))});
 // Before the fix, reach the old profit-only selector to expose state leakage too.
 const channel=async id=>{if(input('基金渠道'))return change('基金渠道',id);await click('基金盈亏');await change('资产类别',id?'channel:'+id:'');await click('资产情况')};
 return {node,root,cache,ops,render,click,input,change,channel,setTransport:f=>transport=f,close:async()=>{await act(async()=>root.unmount());node.remove()}};
}
test('full confirmed fund scope accepts source-owned securities and retains their loss detail and share',async()=>{
 const f=fixture({},mixedSummary);try{
  f.setTransport(async op=>mixedResponse(op));await f.render();await f.click('基金盈亏');
  assert.equal(f.node.querySelectorAll('.analysis-profit-row').length,3,'two funds plus the source-confirmed security must remain readable');
  const security=[...f.node.querySelectorAll('.analysis-profit-row')].find(b=>b.textContent.includes('已确认范围证券'));assert.ok(security);await act(async()=>security.click());
  assert.match(f.node.querySelector('[aria-label="证券盈亏详情"]').textContent,/已确认证券账户/);assert.match(f.node.querySelector('[aria-label="证券盈亏详情"]').textContent,/-1/);
  await act(async()=>f.input('返回基金盈亏').click());await act(async()=>f.input('分享账户分析').click());await act(async()=>f.input('查看文字摘要').click());assert.match(f.input('账户分析分享文本').value,/已确认范围证券/);
 }finally{await f.close()}
});
test('mixed securities cannot enter a single fund channel or escape the confirmed cash-account scope',async()=>{
 const f=fixture({},mixedSummary);try{
  f.setTransport(async op=>mixedResponse(op));await f.render();await f.channel('A');await f.click('基金盈亏');
  assert.match(f.node.textContent,/账户分析读取失败/);assert.equal(f.node.querySelectorAll('.analysis-profit-row').length,0);assert.equal(f.input('分享账户分析').disabled,true);
  for(const account of ['outside-scope','']){
   f.setTransport(async op=>{const r=mixedResponse(op);r.fund_account_analysis.rows.at(-1).account=account;return r});await f.channel('');await f.click('重试');
   assert.match(f.node.textContent,/账户分析读取失败/);assert.equal(f.node.querySelectorAll('.analysis-profit-row').length,0);
  }
 }finally{await f.close()}
});
test('channel selection is available once on every analysis tab and requests only that scope',async()=>{
 const f=fixture();try{
  await f.render();
  for(const tab of ['资产情况','收益情况','基金盈亏']){
   await f.click(tab);assert.equal(f.node.querySelectorAll('[aria-label="基金渠道"]').length,1,tab);
   await f.channel('A');assert.deepEqual(f.ops.at(-1).accounts,['A']);
   await f.channel('B');assert.deepEqual(f.ops.at(-1).accounts,['B']);
   await f.channel('');assert.deepEqual(f.ops.at(-1).accounts,['A','B']);
  }
 }finally{await f.close()}
});
test('channel risk draft and applied reference never cross scopes and survive session remount',async()=>{
 const f=fixture();try{
  await f.render();await f.change('每区间无风险参考收益','0.0001');await f.change('无风险参考来源','全渠道参考');await f.click('应用参考收益');
  await f.channel('A');await f.click('资产情况');
  assert.equal(f.input('无风险参考来源').value,'','aggregate reference must not become channel A reference');assert.equal(f.ops.at(-1).risk_reference,null);
  await f.change('每区间无风险参考收益','0.0002');await f.change('无风险参考来源','甲渠道参考');await f.click('应用参考收益');
  await f.change('无风险参考来源','甲渠道未应用草稿');
  await f.channel('B');await f.click('资产情况');assert.equal(f.input('无风险参考来源').value,'');assert.equal(f.ops.at(-1).risk_reference,null);
  await f.change('无风险参考来源','乙渠道未应用草稿');
  await f.channel('A');assert.equal(f.input('无风险参考来源').value,'甲渠道未应用草稿');assert.equal(f.ops.at(-1).risk_reference.source,'甲渠道参考');
  await act(async()=>f.root.render(null));await f.render();assert.equal(f.input('基金渠道').value,'A');assert.equal(f.input('无风险参考来源').value,'甲渠道未应用草稿');
  await f.channel('');assert.equal(f.input('无风险参考来源').value,'全渠道参考');assert.equal(f.ops.at(-1).risk_reference.source,'全渠道参考');
  await f.render('other-identity');assert.equal(f.input('基金渠道').value,'');assert.equal(f.input('无风险参考来源').value,'');
 }finally{await f.close()}
});
test('channel methods filters detail and dates restore independently; old replies and access loss stay isolated',async()=>{
 const f=fixture();try{
  await f.render();await f.channel('A');await f.click('收益情况');await f.click('资金加权');await f.click('本月');
  await f.click('基金盈亏');await f.change('搜索名称或代码','甲基金');await f.change('盈亏排序','profit_asc');
  await act(async()=>f.node.querySelector('.analysis-profit-row').click());assert.ok(f.node.querySelector('[aria-label="基金盈亏详情"]'));
  await f.channel('B');assert.equal(f.node.querySelector('[aria-label="基金盈亏详情"]'),null);await f.click('基金盈亏');assert.equal(f.input('搜索名称或代码').value,'');
  await f.channel('A');assert.ok(f.node.querySelector('[aria-label="基金盈亏详情"]'));await act(async()=>f.input('返回基金盈亏').click());assert.equal(f.input('搜索名称或代码').value,'甲基金');assert.equal(f.input('盈亏排序').value,'profit_asc');
  await f.click('收益情况');assert.equal([...f.node.querySelectorAll('[aria-label="收益率方法"] button')].find(b=>b.textContent==='资金加权').getAttribute('aria-pressed'),'true');assert.equal([...f.node.querySelectorAll('[aria-label="分析时间"] button')].find(b=>b.textContent==='本月').getAttribute('aria-pressed'),'true');
  let release;f.setTransport(op=>op.accounts[0]==='B'?new Promise(resolve=>release=()=>resolve(response(op))):Promise.resolve(response(op)));
  await f.channel('B');assert.ok(release);await f.channel('A');await act(async()=>release());assert.equal(f.input('基金渠道').value,'A');
  await f.click('基金盈亏');assert.match(f.node.querySelector('.analysis-profit-list').textContent,/甲基金/);assert.doesNotMatch(f.node.querySelector('.analysis-profit-list').textContent,/乙基金/);
  await f.render('private',false);assert.equal(f.node.querySelectorAll('.analysis-profit-row').length,0);assert.match(f.node.textContent,/请先解锁/);
 }finally{await f.close()}
});
test('legacy channel reading migrates only to its own channel, preserving draft and selection',async()=>{
 const f=fixture({filter:{sign:'all',category:'channel:B',search:'',sort:'profit_desc'},riskReferenceDraft:{per_interval:'0.0003',source:'原乙渠道草稿'}});try{
  await f.render();assert.deepEqual(f.ops.at(-1).accounts,['B']);assert.equal(f.input('基金渠道').value,'B');assert.equal(f.input('无风险参考来源').value,'原乙渠道草稿');
  await f.channel('');await f.click('资产情况');assert.equal(f.input('无风险参考来源').value,'');
  await f.channel('B');assert.equal(f.input('无风险参考来源').value,'原乙渠道草稿');
 }finally{await f.close()}
});
test('switching channels keeps amount privacy and a first visit stays on the current tab',async()=>{
 const f=fixture();try{
  f.setTransport(async op=>{
   const reply=response(op);
   for(const row of reply.fund_account_analysis.rows)row.profit='21.50';
   return reply;
  });
  await f.render();await f.click('收益情况');await act(async()=>f.input('隐藏分析金额').click());
  await f.channel('A');assert.equal(f.node.querySelector('.analysis-main-tabs [aria-pressed="true"]').textContent,'收益情况');assert.ok(f.input('显示分析金额'));
  await f.click('基金盈亏');assert.equal(f.node.querySelector('.analysis-profit-row > span:last-child strong').textContent,'••••');
  await f.channel('B');assert.ok(f.input('显示分析金额'));assert.equal(f.input('无风险参考来源'),null);
  await act(async()=>f.input('显示分析金额').click());await f.channel('A');assert.ok(f.input('隐藏分析金额'));
 }finally{await f.close()}
});
test('a classification draft blocks channel changes until explicitly cleared without issuing a financial write',async()=>{
 const f=fixture();try{
  f.setTransport(async op=>{assert.equal(op.action,'fund_account_analysis');const r=response(op);r.fund_account_analysis.allocation={at_ms:Date.UTC(2026,0,6),currency:'CNY',complete:true,net_assets:'100',holdings:'100',cash:'0',financing:'0',exposure:null,top_five:null,entries:[{id:op.accounts[0],name:'当前基金',kind:'fund',currency:'CNY',channel:'甲渠道',source_date:Date.UTC(2026,0,6),disclosure_date:null,value:'100',weight:null}],dimensions:{},issues:[],classifications:[]};return r});
  await f.render();await f.change('分类市场','尚未保存的市场');const before=f.ops.length;
  await f.channel('B');assert.equal(f.input('基金渠道').value,'');assert.equal(f.ops.length,before);assert.equal(f.input('分类市场').value,'尚未保存的市场');assert.match(f.node.textContent,/请先完成或清空分类草稿/);
  await f.click('清空分类草稿');await f.channel('B');assert.deepEqual(f.ops.at(-1).accounts,['B']);assert.equal(f.input('分类市场').value,'');
 }finally{await f.close()}
});
test('a confirmed classification keeps its refreshed source when another channel is opened and returned',async()=>{
 const at=Date.UTC(2026,0,6),summary={fingerprint:'original-source',query:{at_ms:at,known_ms:at},rows:accounts.map(a=>({account:a.id}))},f=fixture({},summary);let record;
 try{
  f.setTransport(async op=>{
   if(op.action==='asset_classification_record'){record=op.observation;return {asset_classification_id:record.id}}
   if(op.action==='summary_read')return {summary:{...summary,query:op.query,fingerprint:'classified-source'}};
   assert.equal(op.action,'fund_ledger_account_analysis');const r=response(op);r.fund_account_analysis.allocation={at_ms:at,currency:'CNY',complete:true,net_assets:'100',holdings:'100',cash:'0',financing:'0',exposure:null,top_five:null,entries:[{id:op.accounts[0],name:'当前基金',kind:'fund',currency:'CNY',channel:'当前渠道',source_date:at,disclosure_date:null,value:'100',weight:null}],dimensions:{},issues:[],classifications:record?[record]:[]};return r;
  });
  await f.render();await f.channel('A');
  for(const [label,value] of [['分类日期','2026-01-02'],['分类市场','全球市场'],['分类行业','信息技术'],['分类资料与依据','隔离分类来源'],['分类来源指纹','c'.repeat(64)],['分类公告时间','2026-01-03T09:00'],['分类采集时间','2026-01-04T10:00']])await f.change(label,value);
  await act(async()=>f.node.querySelector('.analysis-classification-form input[type="checkbox"]').click());await f.click('确认分类来源');
  assert.equal(f.ops.at(-1).summary.fingerprint,'classified-source');assert.equal(record.account,'A');
  await f.channel('B');assert.equal(f.ops.at(-1).summary.fingerprint,'classified-source');
  await f.channel('A');assert.equal(f.ops.at(-1).summary.fingerprint,'classified-source');
  assert.equal(f.ops.filter(op=>op.action==='asset_classification_record').length,1,'channel changes never repeat the write');
  await f.render('private',true,{...summary,fingerprint:'new-import-source'});assert.equal(f.ops.at(-1).summary.fingerprint,'new-import-source','new imported source invalidates the cached classification refresh');
 }finally{await f.close()}
});

test('selected fund channel rejects foreign or unscoped rows even when the reply header matches; retry restores only current-channel data',async()=>{
 const f=fixture();try{
  await f.render();await f.click('基金盈亏');await f.channel('A');
  assert.match(f.node.textContent,/甲基金/);
  for(const account of ['B',undefined]){
   f.setTransport(async op=>{const r=response(op);r.fund_account_analysis.rows[0]={...r.fund_account_analysis.rows[0],account,name:'错属渠道基金',profit:'987654.32'};return r});
   await f.channel('B');await f.channel('A');
   assert.equal(f.node.querySelectorAll('.analysis-profit-row').length,0,'foreign or missing row account must not appear under the selected channel');
   assert.match(f.node.textContent,/账户分析读取失败/);
   assert.equal(f.input('分享账户分析').disabled,true);
   f.setTransport(async op=>response(op));await f.click('重试');
   assert.match(f.node.textContent,/甲基金/);assert.doesNotMatch(f.node.textContent,/错属渠道基金|987654/);
   await act(async()=>f.input('分享账户分析').click());await act(async()=>f.input('查看文字摘要').click());assert.doesNotMatch(f.node.querySelector('textarea').value,/乙基金|错属渠道基金|987654/);
   await act(async()=>f.input('返回图片预览').click());await act(async()=>f.input('关闭分享内容').click());
  }
 }finally{await f.close()}
});
