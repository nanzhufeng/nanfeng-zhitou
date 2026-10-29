import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
const reply=JSON.parse(readFileSync('../../.runtime/ui-implementation-20261014/earnings-overview-contract.json','utf8'));
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {makeEarningsQuery,checkedEarningsBundle,canonicalEarningsDecimal}=await server.ssrLoadModule('/src/earningsRevisionRead.ts');
const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
after(()=>server.close());
const security=reply.securities[0],entry={id:`${security.venue}:${security.symbol}:${security.currency}:${security.kind}`,symbol:security.symbol,name:security.name,venue:security.venue,currency:security.currency,kind:security.kind};
const data=checkedOrdinaryOverview('guest',entry,reply),q=reply.estimate_revision.query;
test('one actual Rust read separates current value from the three comparison windows',()=>{
 const before=JSON.stringify(reply),query=makeEarningsQuery(data.estimates,q.series,q.as_of_ms,q.known_ms,'00.0100',q.thresholds),bundle=checkedEarningsBundle(reply,query,data.estimates);
 assert.equal(query.near_zero,'0.01');assert.equal(bundle.current.status,'available');assert.equal(bundle.current.detail.snapshot.value,'8.61');assert.equal(bundle.current.detail.date,'2025-03-31');assert.deepEqual(bundle.changes.map(r=>r.query.window_days),[7,30,90]);assert.equal(bundle.changes[1].outcome.detail.percent_change,'5');assert.equal(bundle.changes[0].outcome.detail,'history_insufficient');assert.equal(bundle.changes[2].outcome.detail,'history_insufficient');assert.equal(JSON.stringify(reply),before);
});
test('query fields require an explicit source-unit threshold and the known reading cutoff',()=>{
 for(const value of ['', 'NaN','-0.1'])assert.throws(()=>makeEarningsQuery(data.estimates,q.series,q.as_of_ms,q.known_ms,value,q.thresholds));
 assert.equal(canonicalEarningsDecimal('0.000'),'0');assert.throws(()=>makeEarningsQuery(data.estimates,q.series,q.known_ms+1,q.known_ms,'0.01',q.thresholds));assert.throws(()=>makeEarningsQuery(data.estimates,q.series,q.as_of_ms,data.estimates.checked_ms+1,'0.01',q.thresholds));assert.throws(()=>makeEarningsQuery(data.estimates,{...q.series,provider:'another-provider'},q.as_of_ms,q.known_ms,'0.01',q.thresholds));
});
test('foreign, partial or stale batches never replace the selected core result',()=>{
 for(const change of [r=>delete r.estimate_current,r=>r.estimate_current.query.near_zero='1',r=>r.estimate_current.outcome.detail.snapshot.document_sha256='0'.repeat(64),r=>r.estimate_current.outcome.detail.snapshot.value='0',r=>r.estimate_revisions.pop(),r=>r.estimate_revisions[0].query.window_days=30,r=>r.estimate_revisions[1].outcome.detail.current_date='2025-04-01',r=>r.estimate_revisions[1].outcome.detail.actual_interval_days=29,r=>r.estimate_revisions[1].outcome.detail.percent_change='NaN',r=>r.estimate_current.outcome={status:'unavailable',detail:'history_insufficient'}]){
  const source=structuredClone(reply);change(source);assert.throws(()=>checkedEarningsBundle(source,q,data.estimates));
 }
});
