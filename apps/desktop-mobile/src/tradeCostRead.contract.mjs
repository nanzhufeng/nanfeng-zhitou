import assert from 'node:assert/strict';
import {readFrozenTradeCost} from './tradeCostRead.ts';

const source={id:'frozen-a',report:{draft:{query:{from_ms:100,summary:{at_ms:200,currency:'EUR'}}}}};
const report={version:'frozen-confirmed-trade-fee-tax-v1',frozen_id:'frozen-a',from_ms:100,to_ms:200,report_currency:'EUR',status:'proven_trades',total:'-4.5',items:[{trade_id:'trade-a',account:'account-a',at_ms:150,native_currency:'USD',native_fee:'2',native_tax:'3',report_currency:'EUR',amount:'-4.5',fx_observation_ids:['fx-1'],fx_context_ids:['context-1']}]};
const calls=[];
assert.deepEqual(await readFrozenTradeCost(source,async operation=>{calls.push(operation);return {portfolio_return_trade_fee_tax_cost:report};}),report);
assert.deepEqual(calls,[{action:'portfolio_return_trade_fee_tax_cost',id:'frozen-a'}]);
for(const patch of [{version:'other'},{frozen_id:'other'},{to_ms:201},{report_currency:'USD'},{status:'unknown',total:'-4.5',items:[]}]){
 await assert.rejects(()=>readFrozenTradeCost(source,async()=>({portfolio_return_trade_fee_tax_cost:{...report,...patch}})),/不一致/);
}
const unknown={...report,status:'unknown',items:[],issue:'trade_cost_proof_missing'};delete unknown.total;
assert.deepEqual(await readFrozenTradeCost(source,async()=>({portfolio_return_trade_fee_tax_cost:unknown})),unknown);
await assert.rejects(()=>readFrozenTradeCost(source,async()=>null),/未返回/);
console.log('frozen trade fee tax read contract passed');
