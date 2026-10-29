import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenDividendCash}=await server.ssrLoadModule('/src/dividendCashRead.ts');
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
after(async()=>server.close());
const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8'));
assert.equal(wire.producer,'storage-ledger-sdk');
test('Actual cross-Raw partial corrections retain exact selected-period totals and original paid receipt',async()=>{
 assert.equal(wire.first.declared.total,'5.5');assert.equal(wire.full.declared.total,'0');assert.equal(wire.narrow.declared.total,'-5.5');
 assert.equal(wire.first.declared.paid_dividend_corrections[0].cumulative_negative_native_amount,'-3.25');
 for(const p of wire.full.declared.paid_dividend_corrections)assert.equal(p.cumulative_negative_native_amount,'-8.75');
 assert.equal(wire.narrow.declared.paid_dividend_corrections[0].cumulative_negative_native_amount,'-5.5');
 assert.equal(wire.narrow.declared.paid_dividend_corrections[0].original_net,'8.75');
 assert.deepEqual(wire.narrow.declared.paid_dividend_corrections[0].paid_receipt,wire.first.declared.paid_dividend_corrections[0].paid_receipt);
 assert.equal(wire.writer_all_history_excess_refused,true);
 const before=structuredClone(wire);
 for(const name of ['first','full','narrow']){
  const row=wire[name];assert.deepEqual(await readFrozenDividendCash(row.frozen,async()=>({portfolio_return_declared_dividend_cash:row.declared})),row.declared);
  assert.deepEqual(await readFrozenContribution(row.frozen,async()=>({portfolio_return_contribution:row.contribution})),row.contribution);
 }
 assert.deepEqual(wire,before);
});
test('Actual narrow report keeps missing opening valuation unavailable while cash declaration remains known',async()=>{
 assert.equal(wire.narrow.contribution.status,'not_available');assert.equal(wire.narrow.frozen.report.result.money_pnl,null);
 assert.equal(wire.narrow.declared.total,'-5.5');
 assert.deepEqual(await readFrozenContribution(wire.narrow.frozen,async()=>({portfolio_return_contribution:wire.narrow.contribution})),wire.narrow.contribution);
});
test('Readers refuse all-history substitution and a fractional amount change in a narrow frozen period',async()=>{
 for(const edit of [r=>r.paid_dividend_corrections[0].cumulative_negative_native_amount='-8.75',r=>r.paid_dividend_corrections[0].negative_total_scope='all_history',r=>r.items[0].amount='-5.50000000000000000001']){
  const report=structuredClone(wire.narrow.declared);edit(report);
  await assert.rejects(()=>readFrozenDividendCash(wire.narrow.frozen,async()=>({portfolio_return_declared_dividend_cash:report})),/不一致/);
 }
 const full=structuredClone(wire.full.contribution);full.security_attribution.paid_dividend_corrections[0].cumulative_negative_native_amount='-5.5';
 await assert.rejects(()=>readFrozenContribution(wire.full.frozen,async()=>({portfolio_return_contribution:full})),/不一致/);
});
