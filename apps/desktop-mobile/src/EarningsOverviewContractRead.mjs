import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
// Produced by the targeted ordinary_research Runtime contract, never by a live account.
const reply=JSON.parse(readFileSync('../../.runtime/ui-implementation-20261014/earnings-overview-contract.json','utf8'));
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
try{
 const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
 const security=reply.securities[0],entry={id:`${security.venue}:${security.symbol}:${security.currency}:${security.kind}`,symbol:security.symbol,name:security.name,venue:security.venue,currency:security.currency,kind:security.kind};
 const hash=value=>createHash('sha256').update(JSON.stringify(value)).digest('hex'),before=hash(reply),data=checkedOrdinaryOverview('guest',entry,reply);
 assert.ok(data.research);assert.equal(data.estimateError,'');assert.equal(data.estimates.snapshots.length,2);assert.deepEqual(data.estimates.snapshots.map(p=>p.value),reply.estimate_view.snapshots.map(p=>p.value));assert.deepEqual(data.estimates.snapshots.map(p=>p.value),['8.2','8.61']);assert.match(Buffer.from(data.research.facts.find(f=>f.kind==='original').fact.document).toString('utf8'),/8\.20/);assert.deepEqual(data.estimates.scope,reply.research_view.scope);assert.deepEqual(reply.estimate_revision.query.series.scope,data.estimates.scope);assert.equal(reply.estimate_revision.outcome.status,'comparable');assert.equal(reply.estimate_revision.outcome.detail.percent_change,'5');assert.equal(hash(reply),before);
 const corrupt=structuredClone(reply);corrupt.estimate_view.snapshots[0].document_sha256='0'.repeat(64);const rejected=checkedOrdinaryOverview('guest',entry,corrupt);assert.equal(rejected.estimates,null);assert.ok(rejected.research);assert.match(rejected.estimateError,/保持未知/);
 console.log('PASS actual Rust Runtime estimate receipt -> original ordinary overview reader: exact source scope, original decimals, source SHA validation and 30-day core result; isolated contract replay, no live Native account');
}finally{await server.close();}
