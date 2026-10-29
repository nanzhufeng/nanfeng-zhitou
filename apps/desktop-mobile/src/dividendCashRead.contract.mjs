import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {readFrozenDividendCash}=await server.ssrLoadModule('/src/dividendCashRead.ts');
const {readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
after(async()=>server.close());

const source={id:'frozen-a',report:{draft:{query:{from_ms:100,summary:{at_ms:200,currency:'CNY'}}}}};
const report={version:'frozen-declared-dividend-cash-v1',frozen_id:'frozen-a',from_ms:100,to_ms:200,report_currency:'CNY',status:'proven_cash_declarations',total:'3',items:[{cash_event_id:'cash-a',account:'account-a',at_ms:150,source_ref:'original-row-a',native_currency:'CNY',native_amount:'3',report_currency:'CNY',amount:'3',fx_observation_ids:[],fx_context_ids:[]}]};
test('legacy declared dividend cash keeps exact source and Unknown boundaries',async()=>{
const calls=[];
assert.deepEqual(await readFrozenDividendCash(source,async operation=>{calls.push(operation);return {portfolio_return_declared_dividend_cash:report};}),report);
assert.deepEqual(calls,[{action:'portfolio_return_declared_dividend_cash',id:'frozen-a'}]);
for(const patch of [{version:'other'},{frozen_id:'other'},{to_ms:201},{report_currency:'USD'},{status:'unknown',total:'3',items:[]}]){
 await assert.rejects(()=>readFrozenDividendCash(source,async()=>({portfolio_return_declared_dividend_cash:{...report,...patch}})),/不一致/);
}
const unknown={...report,status:'unknown',items:[],issue:'declared_dividend_proof_missing'};delete unknown.total;
assert.deepEqual(await readFrozenDividendCash(source,async()=>({portfolio_return_declared_dividend_cash:unknown})),unknown);
await assert.rejects(()=>readFrozenDividendCash(source,async()=>null),/未返回/);
});

if(process.env.NANFENG_M3_DIVIDEND_WIRE){
 const producer=process.env.NANFENG_M3_DIVIDEND_WIRE_PRODUCER??'storage-ledger-sdk';
 assert.ok(['storage-ledger-sdk','mobile-runtime'].includes(producer));
 test(`${producer} frozen paid correction is read without replacing its proof or scope`,async()=>{
  const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8'));
  assert.equal(wire.producer,producer);
  assert.equal(wire.declared.total,'0');assert.equal(wire.declared.items.length,2);
  assert.equal(wire.declared.paid_dividend_corrections.length,1);
  assert.equal(wire.declared.paid_dividend_corrections[0].negative_total_scope,'selected_frozen_period');
  const original=structuredClone(wire);
  const result=await readFrozenDividendCash(wire.frozen,async operation=>{
   assert.deepEqual(operation,{action:'portfolio_return_declared_dividend_cash',id:wire.frozen.id});
   return {portfolio_return_declared_dividend_cash:wire.declared};
  });
  assert.deepEqual(result,original.declared);assert.deepEqual(wire,original);
 });
 test(`${producer} contribution preserves the complete paid correction proof`,async()=>{
  const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8'));
  const original=structuredClone(wire);
  const result=await readFrozenContribution(wire.frozen,async operation=>{
   assert.deepEqual(operation,{action:'portfolio_return_contribution',id:wire.frozen.id});
   return {portfolio_return_contribution:wire.contribution};
  });
  assert.deepEqual(result,original.contribution);assert.deepEqual(wire,original);
 });
 const changes={
  missing:r=>delete r.paid_dividend_corrections,
  duplicate:r=>r.paid_dividend_corrections.push(structuredClone(r.paid_dividend_corrections[0])),
  wrongOwner:r=>r.paid_dividend_corrections[0].owner='other-owner',
  wrongAccount:r=>r.paid_dividend_corrections[0].account='other-account',
  wrongCurrency:r=>r.paid_dividend_corrections[0].currency='EUR',
  wrongPeriod:r=>r.paid_dividend_corrections[0].from_ms+=1,
  wrongFreeze:r=>r.paid_dividend_corrections[0].frozen_id='other-freeze',
  wrongReportCurrency:r=>r.paid_dividend_corrections[0].report_currency='EUR',
  cashToken:r=>r.paid_dividend_corrections[0].cash_token='a'.repeat(64),
  cashRoot:r=>r.paid_dividend_corrections[0].cash_root='a'.repeat(32),
  cashTime:r=>r.paid_dividend_corrections[0].cash_at_ms+=1,
  sourceRef:r=>r.paid_dividend_corrections[0].source_ref='a'.repeat(64),
  originalToken:r=>r.paid_dividend_corrections[0].original_paid_token='a'.repeat(64),
  originalNet:r=>r.paid_dividend_corrections[0].original_net='999',
  allHistoryScope:r=>r.paid_dividend_corrections[0].negative_total_scope='all_history',
  selectedTotal:r=>r.paid_dividend_corrections[0].cumulative_negative_native_amount='-0.00000000000000000001',
  originalRecordedTime:r=>r.paid_dividend_corrections[0].paid_receipt.recorded_ms+=1,
  association:r=>r.paid_dividend_corrections[0].correction_receipt.association.evidence='replacement',
  record:r=>r.paid_dividend_corrections[0].cash_record.recorded_ms='0',
  legacyWithProof:r=>r.version=r.items?'frozen-declared-dividend-cash-v1':'frozen-security-cash-additive-v1',
 };
 if(producer==='mobile-runtime'){
  test('Actual Runtime missing FX keeps the frozen contribution and dividend cash Unknown',async()=>{
   const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8'));
   const unknown=wire.unknown_native;assert.equal(unknown.declared.status,'unknown');assert.equal(unknown.contribution.status,'not_available');
   assert.equal(unknown.declared.total,undefined);assert.deepEqual(unknown.declared.items,[]);
   assert.deepEqual(await readFrozenDividendCash(unknown.frozen,async()=>({portfolio_return_declared_dividend_cash:unknown.declared})),unknown.declared);
   assert.deepEqual(await readFrozenContribution(unknown.frozen,async()=>({portfolio_return_contribution:unknown.contribution})),unknown.contribution);
  });
  test('Core-produced declared-v2 Unknown keeps no proof or declared money',async()=>{
   const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8'));
   assert.equal(wire.core_unknown_declared_producer,'nanfeng_core::contribution_attribution::declared_dividend_cash_with_paid_corrections');
   const report=wire.core_unknown_declared;assert.equal(report.version,'frozen-declared-paid-dividend-correction-v2');assert.equal(report.status,'unknown');
   assert.equal(report.total,undefined);assert.deepEqual(report.items,[]);assert.equal(report.paid_dividend_corrections,undefined);
   assert.deepEqual(await readFrozenDividendCash(wire.frozen,async()=>({portfolio_return_declared_dividend_cash:report})),report);
   for(const patch of [{total:'0'},{items:wire.declared.items},{paid_dividend_corrections:wire.declared.paid_dividend_corrections}]){
    await assert.rejects(()=>readFrozenDividendCash(wire.frozen,async()=>({portfolio_return_declared_dividend_cash:{...report,...patch}})),/不一致/);
   }
  });
  test('Core-produced v3 unavailable attribution retains no declared amount on its actual Native frozen context',async()=>{
   const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8'));
   assert.equal(wire.core_unknown_producer,'nanfeng_core::security_attribution::calculate_with_paid_dividend_corrections');
   const report={...wire.contribution,security_attribution:wire.core_unknown_attribution};
   assert.ok(report.security_attribution.issue);assert.equal(report.security_attribution.total,null);assert.equal(report.security_attribution.paid_dividend_corrections,undefined);
   assert.deepEqual(await readFrozenContribution(wire.frozen,async()=>({portfolio_return_contribution:report})),report);
   for(const field of ['price','dividend','interest','fee','tax','fx','total','payment_in_lieu']){
    const invalid=structuredClone(report);invalid.security_attribution[field]='0';
    await assert.rejects(()=>readFrozenContribution(wire.frozen,async()=>({portfolio_return_contribution:invalid})),/不一致/);
   }
   const wrongTotal=structuredClone(report);wrongTotal.total_money_contribution='0';
   await assert.rejects(()=>readFrozenContribution(wire.frozen,async()=>({portfolio_return_contribution:wrongTotal})),/不一致/);
   const wrongComponent=structuredClone(report);wrongComponent.components[0].money_contribution='0';
   await assert.rejects(()=>readFrozenContribution(wire.frozen,async()=>({portfolio_return_contribution:wrongComponent})),/不一致/);
  });
 }
 for(const [name,change] of Object.entries({
  reportingAmount:r=>r.items.find(i=>i.native_amount.startsWith('-')).amount='-999',
  rowReportCurrency:r=>r.items[0].report_currency='EUR',
  reportTotal:r=>r.total='999',
  duplicatePositive:r=>r.items.push(structuredClone(r.items.find(i=>!i.native_amount.startsWith('-')))),
  extraPositive:r=>{const item=structuredClone(r.items.find(i=>!i.native_amount.startsWith('-')));item.cash_event_id='extra';r.items.push(item);},
 } ))test(`Actual Storage declared report rejects altered ${name}`,async()=>{
  const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8')),declared=structuredClone(wire.declared);
  change(declared);
  await assert.rejects(()=>readFrozenDividendCash(wire.frozen,async()=>({portfolio_return_declared_dividend_cash:declared})),/不一致/);
 });
 for(const [name,change] of Object.entries(changes))test(`Actual Storage wire rejects altered ${name} at both public readers`,async()=>{
  const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8'));
  const declared=structuredClone(wire.declared),contribution=structuredClone(wire.contribution);
  change(declared);change(contribution.security_attribution);
  await assert.rejects(()=>readFrozenDividendCash(wire.frozen,async()=>({portfolio_return_declared_dividend_cash:declared})),/不一致/);
  await assert.rejects(()=>readFrozenContribution(wire.frozen,async()=>({portfolio_return_contribution:contribution})),/不一致/);
 });
 test('Unproven negative Dividend and Interest remain refused by legacy and current readers',async()=>{
  const wire=JSON.parse(readFileSync(process.env.NANFENG_M3_DIVIDEND_WIRE,'utf8'));
  for(const version of ['frozen-security-cash-additive-v1','frozen-security-cash-additive-v2-pil','frozen-security-cash-additive-v3-paid-dividend-correction']){
   const contribution=structuredClone(wire.contribution);contribution.security_attribution.version=version;
   contribution.security_attribution.paid_dividend_corrections=[];
   await assert.rejects(()=>readFrozenContribution(wire.frozen,async()=>({portfolio_return_contribution:contribution})),/不一致/);
   contribution.security_attribution.cash.find(c=>c.kind==='Dividend'&&c.amount.startsWith('-')).kind='Interest';
   await assert.rejects(()=>readFrozenContribution(wire.frozen,async()=>({portfolio_return_contribution:contribution})),/不一致/);
  }
 });
}
