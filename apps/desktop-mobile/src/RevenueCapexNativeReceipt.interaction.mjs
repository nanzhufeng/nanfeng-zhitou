import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
import {Window} from 'happy-dom';
const browser=new Window({url:'http://eps-history.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.fetch=async()=>{throw Error('No network in original receipt replay')};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
const {checkedCashRead}=await server.ssrLoadModule('/src/checkedCashRead.ts');
const {CashHistoryView}=await server.ssrLoadModule('/src/CashHistoryView.tsx');
const {CashHistoryComparisons}=await server.ssrLoadModule('/src/CashHistoryComparisons.tsx');
const {readOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewTransport.ts');
const receipts=await Promise.all(JSON.parse(readFileSync(process.env.NANFENG_CASH_RECEIPTS,'utf8')).map(async r=>({...r,reply:await readOrdinaryOverview({},async()=>structuredClone(r.reply))})));
after(async()=>{await server.close();await browser.happyDOM.close()});
function read(r){const data=checkedOrdinaryOverview('guest',r.request.security,r.reply);return checkedCashRead(r.reply,r.request.cash_query,data.cash,data)}
async function render(element,body){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(()=>root.render(element));await body(host)}finally{await act(()=>root.unmount());host.remove()}}

const coverage=receipts.map(r=>{const v=read(r);assert.ok(v.history);return {window:r.request.cash_query.window,provider:r.request.cash_query.series.provider,points:v.history.points.length,revenue:v.history.points.filter(p=>p.outcome.values?.revenue!=null).length,capex:v.history.points.filter(p=>p.outcome.values?.cash_capex!=null).length}});
if(process.env.NANFENG_COVERAGE_OUT)writeFileSync(process.env.NANFENG_COVERAGE_OUT,JSON.stringify(coverage,null,2));
test('original Native revenue and cash CapEx reach 3/5 year production graphs and exact source rows',async()=>{
 for(const r of receipts){const v=read(r);for(const years of ['3年','5年'])await render(h(CashHistoryComparisons,{history:v.history,years,onYears(){},error:''}),host=>{
  const section=host.querySelector('[aria-label="营收与现金资本支出历史"]');assert.ok(section,'missing production revenue/CapEx history');
  const points=v.history.points.filter(p=>p.outcome.period_end>(years==='3年'?v.history.three_year_from:v.history.from));
  const expected=points.flatMap(p=>[['营收',p.outcome.values?.revenue],['现金资本支出',p.outcome.values?.cash_capex]].filter(([,v])=>v!=null).map(([label,value])=>`${p.outcome.period_end} ${label}：${value} ${p.outcome.series.currency}`));
  const titles=[...section.querySelectorAll('title')].map(t=>t.textContent);assert.deepEqual(titles.sort(),expected.sort());
  const raw=host.querySelector('.cash-comparison-data');for(const p of points.slice(0,20))for(const field of ['revenue','cash_capex'])if(p.outcome.values?.[field]!=null)assert.ok(raw.textContent.includes(p.outcome.values[field]));
  assert.equal(section.querySelectorAll('rect').length,expected.length);assert.doesNotMatch([...host.querySelectorAll('svg text')].map(x=>x.textContent).join(' '),/e\+[0-9]/);
 })}
});
test('presentation preserves negative, missing, conflict and gaps without changing any source values',async()=>{
 const {cashHistoryPresentation}=await server.ssrLoadModule('/src/cashHistoryPresentation.ts');
 const v=read(receipts[0]),history=structuredClone(v.history);history.points[0].outcome.values.revenue='-123456789.123456789123456789';history.points[1].outcome.values.revenue=null;history.points[2].outcome.values=null;history.points[2].outcome.status='source_conflict';
 const before=JSON.stringify(history),data=cashHistoryPresentation(history,'5年');assert.equal(data.rows[0].revenue,'-123456789.123456789123456789');assert.equal(data.rows[1].revenue,null);assert.deepEqual(data.revenueCapex[2].values,[null,null]);assert.equal(JSON.stringify(history),before);
 await render(h(CashHistoryComparisons,{history,years:'5年',onYears(){},error:''}),host=>{const section=host.querySelector('[aria-label="营收与现金资本支出历史"]');assert.match(section.textContent,/-123456789\.123456789123456789/);assert.equal(section.querySelectorAll('rect').length,7);assert.match(host.querySelector('.cash-comparison-data').textContent,/来源冲突/)});
});
test('shared ticks keep units separate, small values visible and coordinates linear',async()=>{
 const {financialTick,FinancialHistoryPlot}=await server.ssrLoadModule('/src/FinancialHistoryPlot.tsx');assert.equal(financialTick(0),'0');assert.match(financialTick(183000000000),/亿/);assert.match(financialTick(-12345),/^-.*万/);assert.equal(financialTick(17.95),'17.95');assert.notEqual(financialTick(.00000001),'0');
 await render(h(FinancialHistoryPlot,{points:[{date:'2025-01-01',gapBefore:false,values:['100000000','200000000']}],series:[{label:'营收',tone:'teal'},{label:'现金资本支出',tone:'purple'}],from:'2024-01-01',to:'2025-01-01',unit:'USD',label:'金额',mode:'bar'}),host=>{const bars=host.querySelectorAll('rect');assert.equal(+bars[1].getAttribute('height'),2*+bars[0].getAttribute('height'));assert.match(host.querySelector('title').textContent,/100000000 USD/)})
});
