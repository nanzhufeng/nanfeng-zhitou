import assert from 'node:assert/strict';
import {readFrozenFeeTaxCash} from './feeTaxCashRead.ts';

const source={id:'frozen-a',report:{draft:{query:{from_ms:100,summary:{at_ms:200,currency:'CNY'}}}}};
const report={version:'frozen-declared-fee-tax-cash-v1',frozen_id:'frozen-a',from_ms:100,to_ms:200,report_currency:'CNY',status:'proven_cash_declarations',total:'-3',items:[
 {cash_event_id:'fee-a',account:'account-a',at_ms:150,category:'fee',source_ref:'original-fee-row',native_currency:'CNY',native_amount:'-2',report_currency:'CNY',amount:'-2',fx_observation_ids:[],fx_context_ids:[]},
 {cash_event_id:'tax-b',account:'account-a',at_ms:160,category:'tax',source_ref:'original-tax-row',native_currency:'CNY',native_amount:'-1',report_currency:'CNY',amount:'-1',fx_observation_ids:[],fx_context_ids:[]},
]};
const calls=[];
assert.deepEqual(await readFrozenFeeTaxCash(source,async operation=>{calls.push(operation);return {portfolio_return_declared_fee_tax_cash:report};}),report);
assert.deepEqual(calls,[{action:'portfolio_return_declared_fee_tax_cash',id:'frozen-a'}]);
for(const patch of [{version:'other'},{frozen_id:'other'},{to_ms:201},{report_currency:'USD'},{status:'unknown',total:'-3',items:[]},{total:'3'}]){
 await assert.rejects(()=>readFrozenFeeTaxCash(source,async()=>({portfolio_return_declared_fee_tax_cash:{...report,...patch}})),/不一致/);
}
for(const item of [{category:'dividend'},{native_amount:'2'},{amount:'-4'},{cash_event_id:'fee-a'}]){
 const changed={...report,items:[report.items[0],{...report.items[1],...item}]};
 await assert.rejects(()=>readFrozenFeeTaxCash(source,async()=>({portfolio_return_declared_fee_tax_cash:changed})),/不一致/);
}
const sameValue={...report,items:[{...report.items[0],amount:'-2.00'},report.items[1]]};
assert.deepEqual(await readFrozenFeeTaxCash(source,async()=>({portfolio_return_declared_fee_tax_cash:sameValue})),sameValue);
const crossWithoutFx={...report,items:[{...report.items[0],native_currency:'USD'},report.items[1]]};
await assert.rejects(()=>readFrozenFeeTaxCash(source,async()=>({portfolio_return_declared_fee_tax_cash:crossWithoutFx})),/不一致/);
const unknown={...report,status:'unknown',items:[],issue:'declared_fee_tax_proof_missing'};delete unknown.total;
assert.deepEqual(await readFrozenFeeTaxCash(source,async()=>({portfolio_return_declared_fee_tax_cash:unknown})),unknown);
await assert.rejects(()=>readFrozenFeeTaxCash(source,async()=>null),/未返回/);
