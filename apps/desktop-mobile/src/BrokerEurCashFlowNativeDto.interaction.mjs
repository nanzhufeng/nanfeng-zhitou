import assert from 'node:assert/strict';
import {test} from 'node:test';
import {after} from 'node:test';
import {readFileSync} from 'node:fs';
const path=process.env.NF_EUR_CASHFLOW_NATIVE_DTO;
const dto=JSON.parse(readFileSync(path,'utf8'));
assert.match(dto.source_layer,/actual public Runtime wire.*cold EUR cashflow/);
assert.equal(dto.cases.length,2);
// The original source card/checkpoint consumer receives this NEW actual DTO.
// No USD fixture field is edited or substituted to manufacture EUR evidence.
process.env.NF_CASHFLOW_NATIVE_DTO=path;
await import('./BrokerCashFlowNativeDto.interaction.mjs');
const {createServer}=await import('vite');
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const coldServer=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {BrokerMonthEconomicSource}=await coldServer.ssrLoadModule('/src/BrokerMonthEconomicSource.tsx');
const {useEconomicPendingCheckpoint}=await coldServer.ssrLoadModule('/src/EconomicPendingCheckpoint.ts');
after(async()=>coldServer.close());
for(const [i,c] of dto.cases.entries())test('actual EUR cold pending '+i+' renders EUR and reads original receipt with fresh source lease',async()=>{
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container),calls=[];
 let state=structuredClone(c.cold_pending);
 const client={scope:'actual-EUR-cold',economicRequest:async op=>{
  if(op.action==='save_economic_pending'){assert.equal(op.expected_revision,state.revision);assert.equal(op.pending,null);state={owner:dto.owner,revision:state.revision+1,pending:null}}
  else assert.equal(op.action,'read_economic_pending');
  return structuredClone(state);
 }};
 function Host(){
  const checkpoint=useEconomicPendingCheckpoint(client,dto.owner,true);
  return h(BrokerMonthEconomicSource,{kind:'capital_flow',parsed:dto.parsed,source:dto.source,channel:{
   owner:dto.owner,accounts:dto.accounts,securities:[],pendingRecovery:checkpoint.pending,
   checkpoint:{ready:checkpoint.ready,write:checkpoint.write,reload:checkpoint.reload},
   onCommitted:async receipt=>assert.deepEqual(receipt,c.cold_receipt),
   request:async op=>{calls.push(op);assert.equal(op.action,'broker_economic_receipt');assert.equal(op.source,dto.source);assert.equal(op.event_id,c.receipt.event_id);return{broker_economic_receipt:c.cold_receipt}}
  }});
 }
 try{
  await act(async()=>{root.render(h(Host));await new Promise(r=>setTimeout(r,0))});
  assert.match(container.textContent,/EUR/);
  const read=[...container.querySelectorAll('button')].find(b=>b.textContent==='核对本次资本流回执');
  assert.ok(read);assert.equal(read.disabled,false);
  await act(async()=>{read.click();await new Promise(r=>setTimeout(r,0))});
  assert.equal(calls.length,1);assert.equal(state.pending,null);
  assert.match(container.textContent,/已记录资本流/);
 }finally{await act(async()=>root.unmount());container.remove()}
});
const normalized=value=>{const {as_of_ms,...persisted}=value;return persisted};
test('actual EUR currency, independent cash constants, unchanged USD and exact cold wire remain bound',()=>{
 assert.equal(dto.fx_generated,false);
 assert.deepEqual(dto.accounts.map(a=>a.currency).sort(),['EUR','USD']);
 assert.equal(dto.parsed.source.account,'U_SYN_EUR');
 assert.equal(dto.parsed.raw_sha256,dto.raw[0].sha256);
 for(const [i,c] of dto.cases.entries()){
  const record=c.cash_preview.provenance.record;
  assert.equal(record.money.currency,'EUR');
  assert.equal(record.money.amount,['25.5','-4.25'][i]);
  assert.equal(c.before.account.currency,'EUR');
  assert.equal(c.before.view.cash,['10','35.5'][i]);
  assert.equal(c.after.view.cash,['35.5','31.25'][i]);
  assert.equal(c.after.cash_events.length,c.before.cash_events.length+1);
  assert.equal(c.cash_preview.provenance.mapping.boundary,'external');
  assert.equal(c.cash_preview.provenance.effective_ms,[1788955200000,1789041600000][i]);
  assert.equal(c.receipt.provenance.raw_id,dto.parsed.raw_id);
  assert.equal(c.receipt.provenance.raw_sha256,dto.raw[0].sha256);
  assert.deepEqual(c.receipt.provenance.record,record);
  assert.equal(c.pending_checkpoint.pending.owner,dto.owner);
  // The preserved marker belongs to the original preview scope. A reopened
  // Runtime issues a fresh broker source lease; it must not rewrite the marker.
  assert.equal(c.pending_checkpoint.pending.source,c.cold_pending.pending.source);
  assert.deepEqual(c.cold_receipt,c.receipt);
  assert.deepEqual(c.cold_pending.pending,c.pending_checkpoint.pending);
  assert.deepEqual(normalized(c.cold_after),normalized(c.after));
  assert.deepEqual(c.usd_after,c.usd_before);
  assert.equal(c.usd_after.account.currency,'USD');
  assert.equal(c.usd_after.view.cash,'1000');
  assert.equal(c.cancelled_financial_exact,true);
 }
 assert.ok(document.body,'original real source-card consumer ran in its browser fixture');
});
