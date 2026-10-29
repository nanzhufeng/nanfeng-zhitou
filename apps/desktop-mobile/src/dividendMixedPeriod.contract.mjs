import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenDividendCash}=await server.ssrLoadModule('/src/dividendCashRead.ts');
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
after(async()=>server.close());
const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8'));
assert.equal(wire.producer,'mobile-runtime');
const matrix=wire.mixed_period_matrix;
const general=wire.general_paid_period===true;
for(const name of ['old','first','full','narrow'])test(`Actual Runtime ${name} frozen mixed cash is read without mutation`,async()=>{
 const row=matrix[name],before=structuredClone(row);
 assert.deepEqual(await readFrozenDividendCash(row.frozen,async()=>({portfolio_return_declared_dividend_cash:row.declared})),row.declared);
 assert.deepEqual(await readFrozenContribution(row.frozen,async()=>({portfolio_return_contribution:row.contribution})),row.contribution);
 assert.deepEqual(row,before);
});
test('Actual Runtime selected-period declaration and independent PIL amounts remain disjoint',()=>{
 assert.equal(matrix.first.declared.total,'5.5');assert.equal(matrix.full.declared.total,'0');assert.equal(matrix.narrow.declared.total,'-5.5');
 assert.equal(matrix.narrow.contribution.status,'not_available');assert.equal(matrix.narrow.frozen.report.result.money_pnl,null);
 assert.equal(wire.writer_all_history_excess_refused,true);
 for(const name of ['first','full']){
  const a=general?matrix[name].contribution.general_mixed_factors.accounts:matrix[name].contribution.security_attribution;
  assert.equal(a.version,'frozen-security-cash-additive-v3-paid-dividend-correction');
  if(!general){assert.equal(a.payment_in_lieu,'10.25');assert.equal(a.payment_in_lieu_items.length,2);assert.equal(a.total,name==='first'?'14.75':'9.25');}
 }
});
for(const [name,mutate] of Object.entries({
 selectedTotal:r=>r.declared.paid_dividend_corrections[0].cumulative_negative_native_amount='-8.75',
 fractionalAmount:r=>r.declared.items[0].native_amount='-5.50000000000000000001',
 originalWholeReceipt:r=>r.declared.paid_dividend_corrections[0].paid_receipt.recorded_ms+=1
}))test(`Actual Runtime narrow declaration refuses ${name}`,async()=>{
 const row=structuredClone(matrix.narrow);mutate(row);
 await assert.rejects(()=>readFrozenDividendCash(row.frozen,async()=>({portfolio_return_declared_dividend_cash:row.declared})));
});
if(!general)for(const [name,mutate] of Object.entries({
 amount:r=>r.contribution.security_attribution.payment_in_lieu='0',
 omitted:r=>delete r.contribution.security_attribution.payment_in_lieu,
 source:r=>r.contribution.security_attribution.cash.find(c=>c.kind==='PaymentInLieu').source='replacement',
 convertedItem:r=>r.contribution.security_attribution.payment_in_lieu_items[0].amount='12.50000000000000000001',
 coordinatedNative:r=>{const a=r.contribution.security_attribution,c=a.cash.find(c=>c.kind==='PaymentInLieu'),i=a.payment_in_lieu_items.find(i=>i.cash_event_id===c.id);c.amount='12.6';i.native_amount='12.6';i.amount='12.6';a.payment_in_lieu='10.35';}
}))test(`Actual Runtime v3 refuses altered independent PIL ${name}`,async()=>{
 const row=structuredClone(matrix.full);mutate(row);
 await assert.rejects(()=>readFrozenContribution(row.frozen,async()=>({portfolio_return_contribution:row.contribution})));
});
if(general)test('Actual Runtime general accounts preserve successful paid-correction v3 producer and consumer',async()=>{
 const row=matrix.full,g=row.contribution.general_mixed_factors;
 assert.equal(g.issue,null);assert.equal(g.accounts.version,'frozen-security-cash-additive-v3-paid-dividend-correction');assert.equal(g.total,'-1');
 const bad=structuredClone(row);bad.contribution.general_mixed_factors.accounts.paid_dividend_corrections[0].paid_receipt.recorded_ms+=1;
 await assert.rejects(()=>readFrozenContribution(bad.frozen,async()=>({portfolio_return_contribution:bad.contribution})));
});
if(general)for(const [name,mutate] of Object.entries({
 zeroPrice:r=>r.contribution.security_pnl.items[0].opening.price='0',
 zeroQuote:r=>r.contribution.security_pnl.items[0].opening.market_ids=['replacement'],
 heldPriceMissing:r=>r.contribution.security_pnl.items[0].closing.price=null
}))test(`Actual Runtime general factors refuse ${name} on the frozen position`,async()=>{
 const row=structuredClone(matrix.full);mutate(row);
 await assert.rejects(()=>readFrozenContribution(row.frozen,async()=>({portfolio_return_contribution:row.contribution})));
});
if(!general)for(const field of ['raw_id','raw_sha256','stable_id','catalog','instrument','listing','listing_revision','symbol'])test(`Actual Runtime rejects coordinated PIL security ${field} replacement`,async()=>{
 const row=structuredClone(matrix.full),a=row.contribution.security_attribution,c=a.cash.find(c=>c.kind==='PaymentInLieu'),item=a.payment_in_lieu_items.find(i=>i.cash_event_id===c.id);
 const replacement=field==='listing_revision'?c.security[field]+1:field==='raw_sha256'?'a'.repeat(64):`replacement-${field}`;
 c.security[field]=replacement;item.security[field]=replacement;
 await assert.rejects(()=>readFrozenContribution(row.frozen,async()=>({portfolio_return_contribution:row.contribution})));
});
