import assert from 'node:assert/strict';
import {readFileSync,mkdtempSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {execFileSync} from 'node:child_process';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const temp=mkdtempSync(join(tmpdir(),'nanfeng-sec-read-')),output=process.env.NANFENG_SEC_QUARTER_STORE_RESULT??join(temp,'store.json');
if(!process.env.NANFENG_SEC_QUARTER_STORE_RESULT)execFileSync('cargo',['test','-p','nanfeng-storage','--test','sec_quarterly_capture_contract'],{cwd:resolve('../..'),env:{...process.env,NANFENG_SEC_QUARTER_STORE_RESULT:output},maxBuffer:65536});
const fixture=JSON.parse(readFileSync(output,'utf8'));
const browser=new Window({url:'http://sec-quarter-fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node'])globalThis[name]=name==='window'?browser:browser[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts'),{useReportedFinancials}=await server.ssrLoadModule('/src/useReportedFinancials.ts'),{useCashQuality}=await server.ssrLoadModule('/src/useCashQuality.ts'),{CompanyFinancialReports}=await server.ssrLoadModule('/src/CompanyFinancials.tsx');
const {ReportedFinancialMetrics}=await server.ssrLoadModule('/src/ReportedFinancialMetrics.tsx');
after(async()=>{await server.close();await browser.happyDOM.close();rmSync(temp,{recursive:true,force:true})});
const entry=fixture.security,raw=fixture.response;
// Select only the official series for these reading tests; the Rust test separately preserves the manual record.
raw.cash_view.snapshots=raw.cash_view.snapshots.filter(p=>p.series.provider==='SEC EDGAR · CIK0000789019');
const data=checkedOrdinaryOverview('guest',entry,raw);assert.ok(data.cash&&data.financial);
const calls=[];window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{calls.push({command,request});assert.equal(command,'ordinary_security_overview');const reply=structuredClone(raw);if(request.cash_query)reply.cash_quality.query=request.cash_query;if(request.financial_query){if(request.financial_query.kind==='annual')reply.reported_financials=structuredClone(raw.annual_reported_financials);else reply.reported_financials.query=request.financial_query;}return reply;}};
async function mount(Component,body){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>{root.render(h(Component));await new Promise(r=>setTimeout(r,20));});await body(host);}finally{await act(async()=>root.unmount());host.remove();}}
test('the real stored SEC cash series produces the per-share result on entering its quarter page',async()=>{
 function Probe(){const v=useCashQuality('guest',entry,data,true,'季度');return h('output',null,v.display?.perShare??'no result');}
 await mount(Probe,async host=>assert.match(host.textContent,/2\.50241741/));
});
test('the financial report page exposes the actual stored period and source',async()=>{
 await mount(()=>h(CompanyFinancialReports,{data,entry,namespace:'guest',active:true,onSources(){},onReload(){}}),async host=>{assert.match(host.textContent,/2026-07-01 至 2026-09-30/);assert.match(host.textContent,/SEC EDGAR/);});
});
test('the disclosed metrics page switches to the actual independent quarter and reads its stored EPS',async()=>{
 await mount(()=>h(ReportedFinancialMetrics,{data,entry,namespace:'guest',active:true}),async host=>{
  const button=[...host.querySelectorAll('button')].find(b=>b.textContent==='独立季度');assert.ok(button);
  await act(async()=>{button.click();await new Promise(r=>setTimeout(r,30));});
  assert.match(host.textContent,/4\.92/);assert.match(host.textContent,/45915000000/);assert.match(host.textContent,/2026-09-30/);
 });
});
