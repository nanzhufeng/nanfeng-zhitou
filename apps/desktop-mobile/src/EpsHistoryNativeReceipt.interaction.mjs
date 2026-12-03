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
const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
const {checkedCashRead}=await server.ssrLoadModule('/src/checkedCashRead.ts');
const {CashHistoryView}=await server.ssrLoadModule('/src/CashHistoryView.tsx');
const {CashHistoryComparisons}=await server.ssrLoadModule('/src/CashHistoryComparisons.tsx');
const {readOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewTransport.ts');
const receipts=await Promise.all(JSON.parse(readFileSync(process.env.NANFENG_EPS_RECEIPTS,'utf8')).map(async r=>({...r,reply:await readOrdinaryOverview({},async()=>structuredClone(r.reply))})));
after(async()=>{await server.close();await browser.happyDOM.close()});
function read(r){const data=checkedOrdinaryOverview('guest',r.request.security,r.reply);return checkedCashRead(r.reply,r.request.cash_query,data.cash,data)}
async function render(element,body){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(()=>root.render(element));await body(host)}finally{await act(()=>root.unmount());host.remove()}}
test('original Native annual and quarter EPS receipts reach production graph and source table',async()=>{
 for(const [kind,count,last] of [['annual',5,'17.95'],['quarter',14,'4.92']]){const r=receipts.find(r=>r.request.cash_query.window===kind),v=read(r);assert.equal(v.epsHistoryError,'');assert.equal(v.epsHistory.points.length,count);
  for(const years of ['3年','5年'])await render(h(CashHistoryView,{history:v.history,epsHistory:v.epsHistory,years,metric:'EPS',error:''}),host=>{assert.match(host.textContent,new RegExp(last.replace('.','\\.')));assert.ok(host.querySelector('svg[aria-label^="实际稀释"]'));assert.equal(host.querySelectorAll('circle').length,v.epsHistory.points.filter(p=>p.period_end>(years==='5年'?v.history.from:v.history.three_year_from)).length);assert.ok(host.querySelector('table'));assert.doesNotMatch(host.textContent,/尚无可核对的实际稀释每股收益/)});
 }
});
test('same read supplies 3 and 5 year indexed EPS/cash comparison and exact raw values',async()=>{const v=read(receipts[0]);for(const years of ['3年','5年'])await render(h(CashHistoryComparisons,{history:v.history,epsHistory:v.epsHistory,years,onYears(){},error:''}),host=>{const section=host.querySelector('[aria-label="每股盈利与现金历史对照"]');assert.match(section.textContent,/17\.95/);assert.match(section.textContent,/8\.98792433/);assert.ok(section.querySelector('svg[aria-label^="每股盈利与现金同基期对照"]'));assert.match(section.textContent,/100/);assert.ok(section.querySelector('table'))})});
test('wrong query, changed original EPS and normalized unit tampering reject only EPS history',()=>{
 for(const change of [r=>r.reply.eps_history.query.known_ms--,r=>r.reply.eps_history.history.points[0].result.supplement.draft.values.diluted_eps='999',r=>r.reply.eps_history.history.points[0].value='999',r=>r.reply.eps_history.history.ranges[1].base_end='1970-01-01']){const r=structuredClone(receipts[0]);change(r);const v=read(r);assert.equal(v.epsHistory,null);assert.ok(v.epsHistoryError);assert.ok(v.history);assert.ok(v.outcome.values)}
});
