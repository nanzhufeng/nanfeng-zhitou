import assert from 'node:assert/strict';
import {readFileSync,mkdtempSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {execFileSync} from 'node:child_process';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const temp=mkdtempSync(join(tmpdir(),'nanfeng-alibaba-read-')),output=process.env.NANFENG_ALIBABA_STORE_RESULT??join(temp,'store.json');
if(!process.env.NANFENG_ALIBABA_STORE_RESULT)execFileSync('cargo',['test','-p','nanfeng-storage','--test','sec_alibaba_capture_contract'],{cwd:resolve('../..'),env:{...process.env,NANFENG_ALIBABA_STORE_RESULT:output},maxBuffer:65536});
const fixture=JSON.parse(readFileSync(output,'utf8'));
const browser=new Window({url:'http://sec-financial-fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node'])globalThis[name]=name==='window'?browser:browser[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts'),{useReportedFinancials}=await server.ssrLoadModule('/src/useReportedFinancials.ts'),{useCashQuality}=await server.ssrLoadModule('/src/useCashQuality.ts'),{CompanyFinancialReports}=await server.ssrLoadModule('/src/CompanyFinancials.tsx');
const {ReportedFinancialMetrics}=await server.ssrLoadModule('/src/ReportedFinancialMetrics.tsx');
after(async()=>{await server.close();await browser.happyDOM.close();rmSync(temp,{recursive:true,force:true})});
const entry=fixture.security,raw=fixture.response;
// Select only the official series for these reading tests; the Rust test separately preserves the manual record.
raw.cash_view.snapshots=raw.cash_view.snapshots.filter(p=>p.series.provider==='SEC EDGAR · CIK0001577552');
const data=checkedOrdinaryOverview('guest',entry,raw);assert.ok(data.cash&&data.financial);
const calls=[];window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{calls.push({command,request});assert.equal(command,'ordinary_security_overview');const reply=structuredClone(raw);if(request.cash_query)reply.cash_quality.query=request.cash_query;if(request.financial_query)reply.reported_financials.query=request.financial_query;return reply;}};
async function mount(Component,body){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>{root.render(h(Component));await new Promise(r=>setTimeout(r,20));});await body(host);}finally{await act(async()=>root.unmount());host.remove();}}
test('a selected real stored annual report reads its disclosed metrics without a second read click',async()=>{
 function Probe(){const v=useReportedFinancials('guest',entry,data,true);return h('output',null,v.saved?.result.supplement?.draft.values.operating_income??'no result');}
 await mount(Probe,async host=>assert.match(host.textContent,/50150000000/));
});
test('HK ordinary cash keeps unconfirmed industry parameters explicit, then reads a partial result without fabricated FCF',async()=>{
 function Probe(){const v=useCashQuality('guest',entry,data,true,'年度');return h('div',null,h('output',null,JSON.stringify({nearZero:v.values.nearZero,applicability:v.values.applicability,validation:v.validation,display:v.display})),h('button',{onClick:()=>v.setValues({nearZero:'0.000001',applicability:'applicable'})},'核对本次读取口径'));}
 await mount(Probe,async host=>{assert.match(host.textContent,/unknown/);assert.match(host.textContent,/近零阈值须为报告币单位的正数/);const button=host.querySelector('button');await act(async()=>{button.click();await new Promise(r=>setTimeout(r,20));});assert.equal(JSON.parse(host.querySelector('output').textContent).display.operating,'762.13');assert.equal(JSON.parse(host.querySelector('output').textContent).display.amountUnit,'CNY · 亿');assert.equal(raw.cash_view.snapshots.find(p=>p.period.end==='2026-03-31').operating,'76213000000');assert.match(host.textContent,/CNY/);assert.match(host.textContent,/"perShare":"—"/);assert.doesNotMatch(host.textContent,/"freeCash":/);assert.doesNotMatch(host.textContent,/8\.98792433/);});
});
test('the financial report page exposes the actual stored period and source',async()=>{
 await mount(()=>h(CompanyFinancialReports,{data,entry,namespace:'guest',active:true,onSources(){},onReload(){}}),async host=>{assert.match(host.textContent,/2025-04-01 至 2026-03-31/);assert.match(host.textContent,/SEC EDGAR/);});
});
test('the disclosed metrics page displays stored balance-sheet and EPS fields through its automatic read',async()=>{
 await mount(()=>h(ReportedFinancialMetrics,{data,entry,namespace:'guest',active:true}),async host=>{assert.match(host.textContent,/5\.5/);assert.match(host.textContent,/CNY/);assert.match(host.textContent,/1909570000000/);assert.match(host.textContent,/50150000000/);});
});
