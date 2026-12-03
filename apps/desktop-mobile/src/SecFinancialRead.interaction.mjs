import assert from 'node:assert/strict';
import {readFileSync,mkdtempSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {execFileSync} from 'node:child_process';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const temp=mkdtempSync(join(tmpdir(),'nanfeng-sec-read-')),output=process.env.NANFENG_SEC_STORE_RESULT??join(temp,'store.json');
if(!process.env.NANFENG_SEC_STORE_RESULT)execFileSync('cargo',['test','-p','nanfeng-storage','--test','sec_financial_capture_contract'],{cwd:resolve('../..'),env:{...process.env,NANFENG_SEC_STORE_RESULT:output},maxBuffer:65536});
const fixture=JSON.parse(readFileSync(output,'utf8'));
const browser=new Window({url:'http://sec-financial-fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node'])globalThis[name]=name==='window'?browser:browser[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts'),{useReportedFinancials}=await server.ssrLoadModule('/src/useReportedFinancials.ts'),{useCashQuality}=await server.ssrLoadModule('/src/useCashQuality.ts'),{CompanyFinancialReports,CompanyFinancialMetrics}=await server.ssrLoadModule('/src/CompanyFinancials.tsx');
const {reportAmountPresentation}=await server.ssrLoadModule('/src/cashAmountPresentation.ts');
const {ReportedFinancialMetrics}=await server.ssrLoadModule('/src/ReportedFinancialMetrics.tsx');
after(async()=>{await server.close();await browser.happyDOM.close();rmSync(temp,{recursive:true,force:true})});
const entry=fixture.security,raw=fixture.response;
// Select only the official series for these reading tests; the Rust test separately preserves the manual record.
raw.cash_view.snapshots=raw.cash_view.snapshots.filter(p=>p.series.provider==='SEC EDGAR · CIK0000789019');
const data=checkedOrdinaryOverview('guest',entry,raw);assert.ok(data.cash&&data.financial);
const calls=[];window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{calls.push({command,request});assert.equal(command,'ordinary_security_overview');
 if(fixture.native_queries){
  const kind=request.financial_query?.kind??(request.cash_query?.window==='quarter'?'independent_quarter':'annual');
  const results=fixture.native_queries[kind];assert.ok(results,'query has an exact Native receipt');
  if(request.cash_query)assert.deepEqual(request.cash_query,results.cash_quality.query);
  if(request.financial_query)assert.deepEqual(request.financial_query,results.reported_financials.query);
  return {...raw,...results};
 }
 const reply=structuredClone(raw);if(request.cash_query)reply.cash_quality.query=request.cash_query;if(request.financial_query)reply.reported_financials.query=request.financial_query;return reply;}};
async function mount(Component,body){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>{root.render(h(Component));await new Promise(r=>setTimeout(r,20));});await body(host);}finally{await act(async()=>root.unmount());host.remove();}}
test('a selected real stored annual report reads its disclosed metrics without a second read click',async()=>{
 function Probe(){const v=useReportedFinancials('guest',entry,data,true);return h('output',null,v.saved?.result.supplement?.draft.values.operating_income??'no result');}
 await mount(Probe,async host=>assert.match(host.textContent,/155237000000/));
});
test('the real stored SEC cash series produces the per-share result on entering its annual page',async()=>{
 function Probe(){const v=useCashQuality('guest',entry,data,true,'年度');return h('output',null,v.display?.perShare??'no result');}
 await mount(Probe,async host=>assert.match(host.textContent,/8\.98792433/));
});
test('the financial report page exposes the actual stored period and source',async()=>{
 await mount(()=>h(CompanyFinancialReports,{data,entry,namespace:'guest',active:true,onSources(){},onReload(){}}),async host=>{assert.match(host.textContent,/2025-07-01 至 2026-06-30/);assert.match(host.textContent,/SEC EDGAR/);});
});
test('the disclosed metrics page displays stored balance-sheet and EPS fields through its automatic read',async()=>{
 await mount(()=>h(ReportedFinancialMetrics,{data,entry,namespace:'guest',active:true}),async host=>{assert.match(host.textContent,/17\.95/);assert.match(host.querySelector('.is-metrics').textContent,/7583\.76 亿USD/);assert.match(host.querySelector('.is-metrics').textContent,/1552\.37 亿USD/);assert.doesNotMatch(host.textContent,/已核对原件披露字段/);assert.match(host.textContent,/758376000000/);});
});
if(fixture.native_queries)test('Native independent-quarter receipts drive cash and metrics with the exact UI query',async()=>{
 function Probe(){const cash=useCashQuality('guest',entry,data,true,'季度');return h('output',null,cash.outcome?.values?.free_cash??cash.display?.perShare??'no result');}
 await mount(Probe,async host=>{assert.doesNotMatch(host.textContent,/no result/);assert.ok(calls.some(c=>c.request.cash_query?.window==='quarter'));});
 await mount(()=>h(ReportedFinancialMetrics,{data,entry,namespace:'guest',active:true}),async host=>{
  const tab=[...host.querySelectorAll('button')].find(b=>b.textContent==='独立季度');assert.ok(tab);
  await act(async()=>{tab.click();await new Promise(r=>setTimeout(r,20));});
  assert.match(host.querySelector('.is-metrics').textContent,/4\.92/);assert.match(host.querySelector('.is-metrics').textContent,/459\.15 亿USD/);assert.match(host.textContent,/45915000000/);
  assert.ok(calls.some(c=>c.request.financial_query?.kind==='independent_quarter'));
 });
});

test('report display keeps exact values through source scales, negative amounts, tiny decimals and missing fields',()=>{
 assert.deepEqual(reportAmountPresentation({a:'758376',b:'-0.000001',c:null},'millions','USD'),{unit:'亿USD',values:{a:'7583.76',b:'-0.00000001',c:null}});
 assert.deepEqual(reportAmountPresentation({a:'12345678901234567890.12345678'},'units','HKD'),{unit:'亿HKD',values:{a:'123456789012.3456789012345678'}});
 assert.deepEqual(reportAmountPresentation({a:'1.2345'},'thousands','股'),{unit:'股',values:{a:'1234.5'}});
 assert.deepEqual(reportAmountPresentation({a:'0',b:undefined},'billions','USD'),{unit:'USD',values:{a:'0',b:null}});
});

if(fixture.native_queries)test('financial metrics keeps cash ratios on the selected report period and clears unsupported cumulative selection',async()=>{
 function Probe(){const cash=useCashQuality('guest',entry,data,true,'年度');return h(CompanyFinancialMetrics,{cash,data,entry,namespace:'guest',active:true,onSources(){}});}
 await mount(Probe,async host=>{
  assert.match(host.querySelector('.company-financial-metrics').textContent,/8\.98792433/);
  await act(async()=>{[...host.querySelectorAll('button')].find(b=>b.textContent==='独立季度').click();await new Promise(r=>setTimeout(r,20));});
  const expected=fixture.native_queries.independent_quarter.cash_quality.outcome.values.per_share.value;
  assert.match(host.querySelector('.reported-financial-result').textContent,/4\.92/);
  assert.ok(host.querySelector('.company-financial-metrics').textContent.includes(expected),'cash per share must use the exact selected quarter receipt');
  assert.doesNotMatch(host.querySelector('.company-financial-metrics').textContent,/8\.98792433/);
  await act(async()=>{[...host.querySelectorAll('button')].find(b=>b.textContent==='累计期间').click();await new Promise(r=>setTimeout(r,20));});
  assert.ok(!host.querySelector('.company-financial-metrics').textContent.includes(expected),'unsupported period must not retain quarter ratios');
 });
});
