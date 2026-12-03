import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const receipt=JSON.parse(await readFile(process.env.NANFENG_ACCOUNT_FX_SECURITY_RECEIPT,'utf8'));
const value=receipt.security.current;
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FundAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
test('Native USD security allocation and profit retain their separate reporting and original units across detail and privacy',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'native-fx-security',account:value.accounts.join(':'),accounts:value.accounts.map(id=>({id,label:'合成渠道'})),ledgerSummary:receipt.security.summary,request:async op=>{assert.equal(op.action,'fund_ledger_account_analysis');assert.equal(op.summary.fingerprint,receipt.security.summary.fingerprint);return {fund_account_analysis:value}},masked:false,initialTab:'资产情况',onBack(){},benchmarkRead:async()=>{throw Error('local receipt only')}}))));
  const total=node.querySelector('[aria-label="同日资产配置"]');assert.match(total.textContent,/3,?254\.00/);assert.match(total.textContent,/1,?560\.00/);
  const allocation=[...node.querySelectorAll('.analysis-allocation-row')].find(e=>e.querySelector('strong')?.textContent==='独立美元证券');assert.ok(allocation);assert.match(allocation.textContent,/154\.00\s*元/);assert.match(allocation.textContent,/原币\s*美元/);
  await act(async()=>[...node.querySelectorAll('.analysis-main-tabs button')].find(e=>e.textContent==='基金盈亏').click());
  const stock=[...node.querySelectorAll('.analysis-profit-row')].find(e=>e.textContent.includes('独立美元证券'));assert.ok(stock);assert.match(stock.querySelector('.analysis-money').textContent,/美元$/,'native USD profit must not look like report-currency CNY');assert.match(stock.querySelector('strong:last-child')?.textContent??stock.textContent,/2\.00/);
  await act(async()=>stock.click());assert.match(node.querySelector('[aria-label="证券盈亏详情"]').textContent,/期间盈亏.*美元/);
  await act(async()=>node.querySelector('[aria-label="隐藏分析金额"]').click());assert.doesNotMatch(node.querySelector('[aria-label="证券盈亏详情"]').textContent,/2\.00|22\.00/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('Native mixed-scope sold stock keeps the closed-security label',async()=>{
 const value=receipt.security.sold;
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:new Map()},h(FundAccountAnalysis,{scope:'native-mixed-sold',account:value.accounts.join(':'),accounts:value.accounts.map(id=>({id,label:'合成渠道'})),ledgerSummary:receipt.security.sold_summary,request:async()=>({fund_account_analysis:value}),masked:false,initialTab:'基金盈亏',onBack(){},benchmarkRead:async()=>{throw Error('local receipt only')}}))));
  const security=value.rows.find(r=>r.category!=='FUND'&&r.closed);assert.ok(security);
  const row=[...node.querySelectorAll('.analysis-profit-row')].find(e=>e.textContent.includes(security.symbol));assert.ok(row);assert.equal(row.querySelector('.analysis-closed').textContent,'已清仓');
 }finally{await act(async()=>root.unmount());node.remove()}
});
