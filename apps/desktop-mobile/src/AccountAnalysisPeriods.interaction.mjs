import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');
const {FundAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
const {analysisDateRange}=await server.ssrLoadModule('/src/accountAnalysis.ts');
after(async()=>{await server.close();await browser.happyDOM.close()});

test('return windows cover today, Monday-based week, year and lifetime without rolling into another month',()=>{
 for(const [period,end,from,to] of [
  ['当日','2026-11-07','2026-11-07','2026-11-07'],
  ['本周','2026-11-08','2026-11-02','2026-11-08'],
  ['本周','2026-11-09','2026-11-09','2026-11-09'],
  ['本周','2027-01-01','2026-12-28','2027-01-01'],
  ['今年','2026-11-07','2026-01-01','2026-11-07'],
  ['近一年','2024-02-29','2023-02-28','2024-02-29'],
  ['近1月','2026-03-31','2026-02-28','2026-03-31'],
  ['至今','2026-11-07',null,null],['全部','2026-11-07',null,null],
 ])assert.deepEqual(analysisDateRange(period,end),{from_date:from,to_date:to},period+' '+end);
});

test('principal comparison uses the selected historical window without mixing its later capital snapshot',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const oldAt=Date.UTC(2026,0,5),latestAt=Date.UTC(2026,1,5),bounds=n=>({lower:n,upper:n});
 const point={at_ms:oldAt,source:'isolated old window',net_assets:'1120',profit:'120',twr:{status:'not_available'},mwr_period:null,mwr_annualized:{status:{status:'not_available'}},external_flows:[],issues:[],principal_return:{principal:'1000',net_profit:'120',rate:bounds('0.12'),issue:null}};
 const benchmark={id:'csi300',currency:'CNY',timezone:'Asia/Shanghai',source:'isolated lifetime source',price_return:true,points:[],principal_points:[{at_ms:oldAt,origin_ms:oldAt-86400000,principal:"1000",quote_ms:oldAt,rate:bounds('0.08'),lead_pp:bounds('4')},{at_ms:latestAt,origin_ms:oldAt-86400000,principal:"1000",quote_ms:latestAt,rate:bounds('0.1'),lead_pp:bounds('3')}],issue:null};
 const render=(masked=false,rate=bounds('0.13'))=>root.render(h(AccountPerformancePanel,{performance:{account:'A',currency:'CNY',from_ms:oldAt-86400000,points:[point]},principal:{principal:'1000',net_profit:'130',rate,issue:null},principalDates:['2026-02-05'],benchmarks:[benchmark],benchmarkChoices:['csi300'],masked,method:'本金收益率',metric:'收益率',chartReading:{cursor_ms:oldAt},onMethod(){},onMetric(){}}));
 try{
  await act(async()=>render());
  assert.equal(node.querySelector('.analysis-performance-total>span').textContent,'12%');
  assert.equal(node.querySelector('.analysis-curve-legend > div:first-child strong').textContent,'12%');
  assert.equal(node.querySelector('.analysis-summary-benchmark strong').textContent,'8%');
  assert.equal(node.querySelector('.analysis-lead strong').textContent,'4%');
  assert.match(node.querySelector('[aria-label="收益同日读数"]').textContent,/12%/);
  await act(async()=>render(false,null));assert.equal(node.querySelector('.analysis-performance-total>span').textContent,'12%');
  await act(async()=>render(true));assert.doesNotMatch(node.querySelector('.analysis-return-summary-card').textContent,/13%|12%|10%/);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('principal view keeps actual index prices when a same-basis series is unavailable',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const first=Date.UTC(2026,0,5),next=Date.UTC(2026,0,6),bounds=v=>({lower:v,upper:v});
 const principal={principal:'1000',net_profit:'120',rate:bounds('0.12'),issue:null};
 const points=[first,next].map(at_ms=>({at_ms,source:'isolated receipt',net_assets:'1120',profit:'120',twr:{status:'not_available'},
  mwr_period:null,mwr_annualized:{status:{status:'not_available'}},external_flows:[],issues:[],principal_return:principal}));
 const benchmark={id:'sp500',currency:'USD',timezone:'America/New_York',source:'price history',points:[],principal_points:[],
  daily_points:[{at_ms:first,rate:bounds('0')},{at_ms:next,rate:bounds('0.042')}]};
 try{
  await act(async()=>root.render(h(AccountPerformancePanel,{performance:{account:'A',currency:'USD',from_ms:first,points},
   principal,method:'本金收益率',metric:'收益率',masked:false,benchmarks:[benchmark],benchmarkChoices:['sp500'],
   chartReading:{cursor_ms:next},onMethod(){},onMetric(){}})));
  assert.match(node.querySelector('path[data-benchmark="sp500"]').getAttribute('d'),/ L/);
  assert.match(node.querySelector('[aria-label="收益同日读数"]').textContent,/标普500.*4\.2%/);
  assert.equal(node.querySelector('.analysis-summary-benchmark strong').textContent,'4.2%');
  assert.doesNotMatch(node.querySelector('.analysis-summary-benchmark').textContent,/同期/);
  assert.equal(node.querySelector('.analysis-lead'),null);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('income controls send source-date ranges and preserve the selected range through details and tab switches',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),ops=[];
 cache.set('analysis:fund:scope:A:reading',{tab:'收益情况',period:'全部',from:'',to:'',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0,benchmarks:[]});
 const request=async op=>{ops.push(op);return {fund_account_analysis:{version:'fund-account-analysis-v2',accounts:['A'],rows:[],from_date:op.from_date,to_date:op.to_date}}};
 const click=async text=>act(async()=>{const b=[...node.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,'missing '+text);b.click()});
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'scope',account:'A',accounts:[{id:'A',label:'独立渠道'}],request,ledgerSummary:{fingerprint:'source',query:{at_ms:Date.UTC(2026,10,8,20),market_offset:480,valuation_policy:'fund_session_instant_v5'}},masked:false,onBack(){}}))));
  for(const [label,from,to] of [['当日','2026-11-09','2026-11-09'],['本周','2026-11-09','2026-11-09'],['今年','2026-01-01','2026-11-09'],['近一年','2025-11-09','2026-11-09'],['至今',null,null]]){
   await click(label);assert.equal(ops.at(-1).from_date,from);assert.equal(ops.at(-1).to_date,to);
  }
  await click('本周');await click('基金盈亏');
  assert.ok([...node.querySelectorAll('[aria-pressed=true]')].some(b=>b.textContent==='本周'));
  await click('收益情况');assert.equal(node.querySelector('.analysis-time-strip [aria-pressed=true]').textContent,'本周');
 }finally{await act(async()=>root.unmount());node.remove()}
});

// Frozen v4 statements retain UTC date ownership; v5 uses the account-day offset.
test('legacy statement day remains UTC while v5 shifts to the account calendar day',async()=>{
 for(const [policy,offset,day] of [['fund_entitlements_v4',480,'2026-09-30'],['fund_session_instant_v5',480,'2026-10-01'],['legacy_v1',-480,'2026-09-30']]){
  const node=document.createElement('div');document.body.append(node);const root=createRoot(node),ops=[];
  const request=async op=>{ops.push(op);return {fund_account_analysis:{version:'fund-account-analysis-v2',accounts:['A'],rows:[],from_date:op.from_date,to_date:op.to_date}}};
  try{await act(async()=>root.render(h(FundAccountAnalysis,{scope:'policy',account:'A',accounts:[{id:'A',label:'独立渠道'}],initialTab:'收益情况',request,ledgerSummary:{fingerprint:policy,query:{at_ms:Date.UTC(2026,8,30,23,59,59,999),market_offset:offset,valuation_policy:policy}},masked:false,onBack(){}})));
   await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='当日').click());
   assert.equal(ops.at(-1).from_date,day,policy);assert.equal(ops.at(-1).to_date,day,policy);
  }finally{await act(async()=>root.unmount());node.remove()}
 }
});
