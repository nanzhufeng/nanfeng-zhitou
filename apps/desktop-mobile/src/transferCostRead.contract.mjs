import assert from 'node:assert/strict';
import {readFrozenTransferCost} from './transferCostRead.ts';

const source={id:'frozen-a',report:{draft:{query:{from_ms:100,summary:{at_ms:200,currency:'EUR'}}}}};
const report={version:'frozen-confirmed-transfer-fee-tax-v1',frozen_id:'frozen-a',from_ms:100,to_ms:200,report_currency:'EUR',status:'proven_pairs',total:'-4.5',items:[{debit_id:'debit-a',credit_id:'credit-a',at_ms:150,native_currency:'USD',native_fee:'-2',native_tax:'-3',report_currency:'EUR',amount:'-4.5',fx_observation_ids:['fx-1'],fx_context_ids:[]}]};
const calls=[];
assert.deepEqual(await readFrozenTransferCost(source,async operation=>{calls.push(operation);return {portfolio_return_transfer_fee_tax_cost:report};}),report);
assert.deepEqual(calls,[{action:'portfolio_return_transfer_fee_tax_cost',id:'frozen-a'}]);
for(const patch of [{frozen_id:'other'},{to_ms:201},{report_currency:'USD'},{status:'unknown',total:'-4.5',items:[]}]){
 await assert.rejects(()=>readFrozenTransferCost(source,async()=>({portfolio_return_transfer_fee_tax_cost:{...report,...patch}})),/不一致/);
}
const unknown={...report,status:'unknown',items:[],issue:'transfer_cost_proof_missing'};delete unknown.total;
assert.deepEqual(await readFrozenTransferCost(source,async()=>({portfolio_return_transfer_fee_tax_cost:unknown})),unknown);
await assert.rejects(()=>readFrozenTransferCost(source,async()=>null),/未返回/);
console.log('frozen transfer fee tax read contract passed');
