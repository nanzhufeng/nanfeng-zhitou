import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';

const sha=raw=>createHash('sha256').update(raw).digest('hex');
// Independent constants: opening10 NAV2; two purchases5 NAV2 value10,
// each allocation11 fee1; one cash debit22. No expected values from production.
export function verifyMergedFundProvenance(s){
 assert.equal(s.orders.length,2);assert.equal(new Set(s.orders.map(x=>x.orderId)).size,2);
 assert.equal(new Set(s.orders.map(x=>x.receiptId)).size,2);
 const receipts=[];
 for(const [index,o] of s.orders.entries()){
  const candidates=s.orderFacts.filter(x=>x.kind==='candidate'&&x.preview.order.id===o.orderId);assert.equal(candidates.length,1);
  const order=candidates[0].preview.order;
  assert.equal(order.kind,'subscribe');assert.equal(order.requested_amount,'10');assert.equal(order.requested_shares,null);
  const confirmations=s.orderFacts.filter(x=>x.kind==='confirmed'&&x.preview.confirmation.id===o.confirmationId);assert.equal(confirmations.length,1);
  const confirmed=confirmations[0].preview;
  assert.equal(confirmed.confirmation.confirmed_shares,'5');assert.equal(confirmed.confirmation.confirmed_value,'10');assert.equal(confirmed.confirmation.confirmed_nav,'2');
  assert.equal(Buffer.from(confirmed.file.raw).toString('utf8'),o.confirmationRaw);assert.equal(confirmed.file.raw_sha256,sha(o.confirmationRaw));
  const rows=s.settlements.receipts.filter(x=>x.receipt.preview.id===o.receiptId);assert.equal(rows.length,1);
  const r=rows[0].receipt,p=r.preview;receipts.push(r);
  assert.deepEqual(p.order,order);assert.deepEqual(p.confirmation,confirmed.confirmation);
  assert.equal(Buffer.from(p.file.raw).toString('utf8'),o.settlementRaw);assert.equal(p.file.raw_sha256,sha(o.settlementRaw));
  assert.equal(p.owner,order.owner);assert.equal(p.context.owner,p.owner);assert.equal(p.file.owner,p.owner);assert.equal(p.context.account,s.account);assert.equal(p.context.currency,'CNY');
  assert.equal(p.amounts.confirmed_amount,'10');assert.equal(p.amounts.actual_amount,'11');assert.equal(p.amounts.fee_amount,'1');assert.equal(p.amounts.unexplained_difference,'0');assert.equal(p.amounts.settlement_ms,s.settlementAt);
  const merge=p.file.wire.merge;assert.equal(merge.allocation_index,index+1);assert.equal(merge.allocation_count,2);assert.equal(merge.total_actual_amount,'22');assert.equal(merge.total_fee_amount,'2');assert.equal(merge.cash_source,'synthetic-bank');assert.equal(merge.cash_source_ref,'one-debit');
  const cash=r.cash_record.event;assert.equal(cash.id,s.cashId);assert.equal(cash.action.fact.amount,'-22');assert.equal(cash.action.fact.currency,'CNY');assert.equal(cash.action.fact.effective_ms,String(s.settlementAt));assert.equal(cash.action.fact.order,1);
 }
 assert.deepEqual(receipts[0].cash_record,receipts[1].cash_record);assert.equal(receipts[0].preview.owner,receipts[1].preview.owner);
 for(const saved of s.freezes){
  const both=saved.contribution.request.components.length===2,f=saved.f;
  for(const [edge,shares,value] of [['opening','10','20'],['closing','20','40']]){
   const row=f.report.sources[edge].fund_portfolio.rows.find(x=>x.group.id===s.group);assert.equal(row.confirmed_shares,shares);assert.equal(row.value,value);assert.equal(row.currency,'CNY');assert.equal(row.nav.nav,'2');assert.equal(row.converted.amount,value);
  }
  assert.equal(f.report.sources.flows.length,1,'merged cash is counted once');
  const flow=f.report.sources.flows[0],r=receipts.find(x=>flow.proof.endsWith(x.preview.id));assert(r);
  assert.equal(flow.amount,both?'-22':'22');assert.equal(flow.converted,flow.amount);assert.equal(flow.currency,'CNY');assert.equal(flow.at_ms,s.settlementAt);assert.equal(flow.owner,r.preview.owner);assert.deepEqual(JSON.parse(flow.source),both?r.cash_record:r);
  assert.equal(f.report.result.external_total,both?'0':'22');assert.equal(f.report.result.money_pnl,'-2');assert.equal(saved.contribution.total_money_contribution,'-2');
  const fund=saved.contribution.request.components.find(x=>x.component_id==='fund:'+s.group);assert.equal(fund.external_flows.length,2);assert.deepEqual(fund.external_flows.map(x=>x.amount),['11','11']);
  for(const o of s.orders)assert(saved.body.includes(o.receiptId));
  if(both){const cash=saved.contribution.request.components.find(x=>x.component_id==='account:'+s.account);assert.equal(cash.external_flows.length,1);assert.equal(cash.external_flows[0].amount,'-22');}
 }
 console.log('G10 independent merged provenance verified: two requested10/confirmed5 NAV2 value10, two allocation11 fee1, one cash-22, opening10 to closing20 shares, exact source bytes/SHA/owner/time/order and unique frozen flow');
}
