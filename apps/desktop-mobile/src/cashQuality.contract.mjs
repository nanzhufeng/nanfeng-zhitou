import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
import React from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
const fixture=JSON.parse(readFileSync('../../.runtime/ui-implementation-20261014/cash-quality-runtime-contract.json','utf8'));
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});after(()=>server.close());
const read=await server.ssrLoadModule('/src/cashQualityRead.ts'),overview=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
const entry=fixture.request.security,data=()=>overview.checkedOrdinaryOverview('guest',entry,structuredClone(fixture.overview));
const original=JSON.stringify(fixture);
test('cash comparison keeps exact amounts and independent shares history, with no source mutation',async()=>{
 const corpus=JSON.parse(readFileSync('../../.runtime/ui-implementation-20261014/cash-history-runtime-contract.json','utf8')),h=corpus.response.cash_history.history,before=JSON.stringify(h),{cashHistoryPresentation:project}=await server.ssrLoadModule('/src/cashHistoryPresentation.ts');
 const five=project(h,'5年');assert.equal(five.rows.length,4);assert.deepEqual(five.amounts.map(p=>p.values),[['2200','2000','500'],['100','-100','500'],[null,null,'500'],['1200','1000','500']]);assert.deepEqual(five.shares.map(p=>[p.gapBefore,p.values[0]]),[[false,'100'],[true,'100'],[false,'100'],[false,'100']]);assert.equal(project(h,'3年').rows.length,3);
 const incomparable=structuredClone(h);for(const p of incomparable.points)p.outcome.series.income_comparable=false;
 assert.ok(project(incomparable,'5年').rows.every(r=>r.income===null&&!r.incomeComparable));assert.equal(JSON.stringify(h),before);assert.deepEqual(project(null,'3年').rows,[]);
});
test('shared plot distinguishes a real zero from missing and preserves negative bars',async()=>{
 const {FinancialHistoryPlot:Plot}=await server.ssrLoadModule('/src/FinancialHistoryPlot.tsx');
 const html=renderToStaticMarkup(React.createElement(Plot,{points:[{date:'2024-12-31',gapBefore:false,values:['0',null,'-1']}],series:[{label:'现金流',tone:'teal'},{label:'缺失',tone:'gray'},{label:'自由现金流',tone:'purple'}],from:'2021-12-31',to:'2024-12-31',unit:'USD',label:'实际金额',mode:'bar'}));
 assert.equal((html.match(/class="financial-history-bar is-zero"/g)??[]).length,1);assert.equal((html.match(/<rect/g)??[]).length,1);assert.ok(html.includes('现金流：0 USD'));assert.ok(html.includes('自由现金流：-1 USD'));assert.ok(!html.includes('缺失：0'));
});
test('history checks actual Runtime periods, PIT frame, gaps and unchanged sources',()=>{
 const corpus=JSON.parse(readFileSync('../../.runtime/ui-implementation-20261014/cash-history-runtime-contract.json','utf8')),reply=corpus.response,view=overview.checkedOrdinaryOverview('guest',corpus.security,reply).cash,q=reply.cash_quality.query;
 const h=read.checkedCashHistory(reply,q,view);assert.deepEqual(h.points.map(p=>p.outcome.period_end),['2020-12-31','2022-12-31','2023-12-31','2024-12-31']);assert.equal(h.points[1].outcome.values.per_share.value,'-1');assert.equal(h.points[1].gap_before,true);assert.equal(h.points[3].gap_before,true);
 for(const mutate of [r=>r.cash_history.history.points.pop(),r=>r.cash_history.history.points[1].gap_before=false,r=>r.cash_history.history.three_year_from='2020-12-31',r=>r.cash_history.query.known_ms--,r=>r.cash_history.history.points[0].outcome.inputs[0].document_sha256='f'.repeat(64),r=>r.cash_history.history.points[0].outcome.period_end='2021-12-31']){const changed=structuredClone(reply);mutate(changed);assert.throws(()=>read.checkedCashHistory(changed,q,view));}
 assert.equal(JSON.stringify(fixture),original);
});
test('real Runtime source, core result and reporting currency are accepted without client recalculation',()=>{
 const d=data();assert.equal(d.cashCaptureAllowed,true);assert.equal(d.cash.snapshots.length,1);const out=read.checkedCashOutcome(fixture.overview,fixture.overview.cash_quality.query,d.cash);assert.equal(out.values.per_share.value,'10');assert.equal(out.values.cfo_to_income.value,'2.4');assert.equal(out.series.currency,'USD');assert.equal(JSON.stringify(fixture),original);
});
test('broken cash ownership, originals, schema, time and duplicate rows remain unknown',()=>{
 for(const mutate of [r=>r.cash_view.scope.owner='f'.repeat(32),r=>r.cash_view.snapshots[0].series.currency='usd',r=>r.cash_view.snapshots[0].source_record='e'.repeat(32),r=>r.cash_view.snapshots[0].document_sha256='c'.repeat(64),r=>r.cash_view.snapshots[0].period.end='2024-02-30',r=>r.cash_view.snapshots[0].diluted_shares='0',r=>r.cash_view.snapshots[0].cash_capex='-1',r=>r.cash_view.snapshots[0].recorded_ms=r.cash_view.checked_ms+1,r=>r.cash_view.snapshots.push(structuredClone(r.cash_view.snapshots[0]))]){const r=structuredClone(fixture.overview);mutate(r);const d=overview.checkedOrdinaryOverview('guest',entry,r);assert.equal(d.cash,null);assert.equal(d.cashCaptureAllowed,false);assert.ok(d.research);assert.ok(d.cashError);}
});
test('query scope, threshold and frozen result must match exactly',()=>{
 const d=data(),q=fixture.overview.cash_quality.query;assert.deepEqual(read.makeCashQuery(d.cash,q.series,q.window,q.period_end,q.as_of_ms,q.known_ms,q.near_zero,q.applicability),q);
 for(const zero of ['0','-1','NaN'])assert.throws(()=>read.makeCashQuery(d.cash,q.series,q.window,q.period_end,q.as_of_ms,q.known_ms,zero,q.applicability));
 for(const mutate of [r=>r.cash_quality.query.period_end='2023-12-31',r=>r.cash_quality.outcome.algorithm='unapproved',r=>r.cash_quality.outcome.inputs[0].source_record='d'.repeat(32),r=>r.cash_quality.outcome.values.per_share.value='NaN',r=>{r.cash_quality.outcome.values.per_share.state='missing';},r=>r.cash_quality.outcome.series.scope.owner='b'.repeat(32)]){const r=structuredClone(fixture.overview);mutate(r);assert.throws(()=>read.checkedCashOutcome(r,q,d.cash));}
});
export function captureFields(){const d=fixture.request.draft,utc=n=>new Date(n).toISOString().slice(0,23);return {source:d.source_record,year:d.period.fiscal_year,start:d.period.start,end:d.period.end,kind:d.period.kind,definition:d.series.fiscal_definition,currency:d.series.currency,accounting:d.series.accounting_basis,shares:d.series.share_basis,provider:d.series.provider,incomeComparable:d.series.income_comparable,amountScale:d.amount_scale,shareScale:d.share_scale,observed:utc(d.observed_ms),published:utc(d.published_ms),operating:'001200.00',cashCapex:d.cash_capex,dilutedShares:d.diluted_shares,shareCompensation:d.share_compensation,netIncome:d.net_income,revenue:d.revenue,quality:d.quality};}
test('manual capture canonical identity agrees with actual Rust receipt and never backdates local knowledge',async()=>{
 const c=await server.ssrLoadModule('/src/cashCapture.ts'),d=data(),fields=captureFields();const built=await c.buildCashCapture(d,fields,fixture.now_ms);
 assert.equal(built.id,fixture.request.draft.id);assert.deepEqual(built,fixture.request.draft);assert.equal('recorded_ms' in built,false);
 const foreignCurrency=await c.buildCashCapture(d,{...fields,currency:'HKD'},fixture.now_ms);assert.equal(foreignCurrency.series.currency,'HKD');assert.notEqual(foreignCurrency.id,built.id);
 const missing=await c.buildCashCapture(d,{...fields,cashCapex:''},fixture.now_ms);assert.equal(missing.cash_capex,null);
 assert.deepEqual(c.checkedCashCapture(d,built,fixture.response,fixture.now_ms),fixture.response.cash_capture.snapshot);
});
test('manual period, source, positivity, permissions and exact receipt are guarded',async()=>{
 const c=await server.ssrLoadModule('/src/cashCapture.ts'),d=data(),fields=captureFields();
 for(const patch of [{start:'2024-12-31'},{end:'2024-02-30'},{cashCapex:'-1'},{dilutedShares:'0'},{operating:'1e10'},{source:'e'.repeat(32)},{currency:'usd'},{observed:'2099-01-01T00:00'},{published:'2099-01-01T00:00'}])await assert.rejects(()=>c.buildCashCapture(d,{...fields,...patch},fixture.now_ms));
 await assert.rejects(()=>c.buildCashCapture({...d,cashCaptureAllowed:false},fields,fixture.now_ms));const built=await c.buildCashCapture(d,fields,fixture.now_ms);
 for(const mutate of [r=>r.cash_capture.snapshot.operating='999',r=>r.cash_capture.snapshot.id='0'.repeat(32),r=>r.cash_capture.snapshot.series.scope.owner='f'.repeat(32),r=>r.cash_capture.snapshot.document_sha256='f'.repeat(64),r=>r.cash_capture.snapshot.recorded_ms=fixture.now_ms+1,r=>r.cash_capture.inserted='yes']){const r=structuredClone(fixture.response);mutate(r);assert.throws(()=>c.checkedCashCapture(d,built,r,fixture.now_ms));}
});
