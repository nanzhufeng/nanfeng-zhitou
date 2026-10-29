import assert from 'node:assert/strict';import {test,after} from 'node:test';import {readFileSync} from 'node:fs';import {createServer} from 'vite';
const fixture=JSON.parse(readFileSync('../../.runtime/ui-implementation-20261014/cash-growth-runtime-contract.json','utf8'));
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});after(()=>server.close());
const growth=await server.ssrLoadModule('/src/cashGrowthRead.ts'),cash=await server.ssrLoadModule('/src/cashQualityRead.ts'),overview=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
const checked=reply=>{const view=overview.checkedOrdinaryOverview('guest',fixture.security,reply).cash,q=reply.cash_quality.query,current=cash.checkedCashOutcome(reply,q,view);return growth.checkedCashGrowth(reply,q,view,current)};
test('compact percentages retain exact integers, sign and nonzero near-zero values',()=>{for(const [value,expected] of [['66.66666667','66.6667'],['-12.34565','-12.3457'],['100','100'],['0.00000001','0.00000001'],['-0.00000001','-0.00000001'],['9.99999999','10']])assert.equal(growth.compactGrowthPercent(value),expected);assert.throws(()=>growth.compactGrowthPercent('1e10'));});
test('actual Runtime positive, negative, PIT and readonly receipts remain source-bound',()=>{
 for(const mode of ['positive','negative','readonly']){const before=JSON.stringify(fixture[mode]),result=checked(fixture[mode]);assert.equal(result.algorithm,'cash-growth-v1');assert.equal(result.comparisons[2].shares.annual_percent,'20');assert.equal(JSON.stringify(fixture[mode]),before);}
 assert.equal(checked(fixture.positive).comparisons[2].per_share.annual_percent,'66.66666667');const neg=checked(fixture.negative).comparisons[0];assert.equal(neg.free_cash.transition,'turned_negative');assert.equal(neg.free_cash.absolute_change,'-16100');assert.equal(neg.free_cash.annual_percent,null);assert.equal(neg.shares.total_percent,'20');
});
test('growth rejects changed scope, knowledge, periods, source bytes and invented availability',()=>{
 for(const mutate of [r=>r.cash_growth.query.series.scope.owner='f'.repeat(32),r=>r.cash_growth.query.known_ms++,r=>r.cash_growth.growth.comparisons[0].points.pop(),r=>r.cash_growth.growth.comparisons[2].points[0].inputs[0].document_sha256='e'.repeat(64),r=>r.cash_growth.growth.comparisons[2].baseline_end='2018-12-31',r=>r.cash_growth.growth.comparisons[1].intermediate_missing=true,r=>r.cash_growth.growth.comparisons[0].shares.annual_percent=20,r=>r.cash_growth.growth.comparisons[0].status='period_gap']){const reply=structuredClone(fixture.positive);mutate(reply);assert.throws(()=>checked(reply));}
 const negative=structuredClone(fixture.negative);negative.cash_growth.growth.comparisons[0].free_cash.annual_percent='100';assert.throws(()=>checked(negative));
});
test('existing gapped and missing cash fields retain independent shares results',()=>{
 const corpus=JSON.parse(readFileSync('../../.runtime/ui-implementation-20261014/cash-history-runtime-contract.json','utf8')),reply=corpus.response,view=overview.checkedOrdinaryOverview('guest',corpus.security,reply).cash,q=reply.cash_quality.query,current=cash.checkedCashOutcome(reply,q,view),result=growth.checkedCashGrowth(reply,q,view,current);
 assert.equal(result.comparisons[0].free_cash.state,'missing');assert.equal(result.comparisons[0].free_cash.current,'1000');assert.equal(result.comparisons[0].shares.total_percent,'0');assert.equal(result.comparisons[1].status,'period_gap');assert.equal(result.comparisons[2].status,'insufficient_history');
});
