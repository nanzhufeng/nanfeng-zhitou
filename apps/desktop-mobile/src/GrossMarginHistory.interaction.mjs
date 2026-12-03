import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
import {Window} from 'happy-dom';
const browser=new Window({url:'http://eps-history.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.fetch=async()=>{throw Error('No network in original receipt replay')};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {GrossMarginHistory}=await server.ssrLoadModule('/src/GrossMarginHistory.tsx');
const {GrossMarginValue}=await server.ssrLoadModule('/src/GrossMarginValue.tsx');
const replay=JSON.parse(readFileSync(process.env.NANFENG_GROSS_REPLAY,'utf8'));
after(async()=>{await server.close();await browser.happyDOM.close()});
async function render(element,body){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(()=>root.render(element));await body(host)}finally{await act(()=>root.unmount());host.remove()}}
test('original Alibaba Core history displays three known percentages and both ranges',async()=>{
 await render(h(GrossMarginHistory,replay),async host=>{assert.equal(host.querySelectorAll('circle').length,3);assert.match(host.textContent,/39.81107193%/);assert.match(host.textContent,/39.95214519%/);assert.match(host.textContent,/37.70262057%/);assert.match(host.textContent,/营业成本/);const five=[...host.querySelectorAll('button')].find(b=>b.textContent==='5年');await act(()=>five.click());assert.equal(host.querySelectorAll('circle').length,3);assert.ok(host.querySelectorAll('tbody tr').length>=3)});
});
test('single-period missing and conflict states never display a zero percentage',async()=>{
 for(const status of ['missing','non_positive_revenue','conflicting_profit','invalid_cost','overflow'])await render(h(GrossMarginValue,{value:{status,basis:null,percent:null}}),host=>{assert.doesNotMatch(host.textContent,/%/)});
 await render(h(GrossMarginValue,{value:{status:'available',basis:'disclosed_profit',percent:'-25'}}),host=>{assert.match(host.textContent,/-25%/);assert.match(host.textContent,/原件毛利润/)});
});

test('gross receipt provenance rejects foreign basis, malformed and unavailable values',async()=>{
 const {checkedReportedFinancials}=await server.ssrLoadModule('/src/reportedFinancialsRead.ts');
 const archive=JSON.parse(readFileSync('../../crates/core/tests/fixtures/gross-margin-alibaba.json','utf8'));
 const result=replay.history.points.find(p=>p.result?.gross_margin?.status==='available').result;
 const query={series:result.snapshot.series,kind:result.snapshot.period.kind,period_end:result.snapshot.period.end,as_of_ms:1794012860136,known_ms:1794012860136};
 const data={cash:{snapshots:archive.parents},financial:{supplements:archive.supplements}};
 const check=r=>checkedReportedFinancials({reported_financials:{query,result:r}},query,data);
 assert.equal(check(result).gross_margin.status,'available');
 const old=structuredClone(result);delete old.gross_margin;assert.equal(check(old).gross_margin,undefined);
 for(const margin of [{status:'available',basis:'disclosed_profit',percent:'20'},{status:'missing',basis:null,percent:'0'},{status:'available',basis:'revenue_less_cost',percent:'NaN'}])assert.throws(()=>check({...result,gross_margin:margin}));
});

test('independent financial history validates without any cash metric settings',async()=>{
 const {checkedFinancialHistory}=await server.ssrLoadModule('/src/financialHistoryRead.ts');
 const archive=JSON.parse(readFileSync('../../crates/core/tests/fixtures/gross-margin-alibaba.json','utf8'));
 const result=replay.history.points.at(-1).result;
 const query={series:result.snapshot.series,kind:'annual',period_end:result.snapshot.period.end,as_of_ms:1794012860136,known_ms:1794012860136};
 const data={cash:{snapshots:archive.parents},financial:{supplements:archive.supplements}};
 const check=history=>checkedFinancialHistory({reported_financials:{query,history}},query,data);
 assert.equal(check(replay.history).points.length,5);
 const dropped=structuredClone(replay.history);dropped.points.splice(1,1);assert.throws(()=>check(dropped));
 const moved=structuredClone(replay.history);moved.points.at(-1).result.snapshot.series.currency='USD';assert.throws(()=>check(moved));
});
