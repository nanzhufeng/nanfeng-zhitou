import assert from 'node:assert/strict';
import {readFrozenTermInterest} from './termInterestRead.ts';

const source={id:'frozen-a',report:{draft:{query:{from_ms:100,summary:{at_ms:200,currency:'CNY'}}}}};
const report={version:'frozen-settled-term-net-interest-v1',frozen_id:'frozen-a',from_ms:100,to_ms:200,report_currency:'CNY',status:'proven_settlements',total:'2',items:[{deposit_id:'deposit-a',settlement_id:'settlement-a',account:'account-a',settled_ms:150,native_currency:'CNY',native_interest:'3',native_tax:'1',native_penalty:'0',native_net_interest:'2',report_currency:'CNY',amount:'2',fx_observation_ids:[],fx_context_ids:[]}]};
const calls=[];
assert.deepEqual(await readFrozenTermInterest(source,async operation=>{calls.push(operation);return {portfolio_return_settled_term_interest:report};}),report);
assert.deepEqual(calls,[{action:'portfolio_return_settled_term_interest',id:'frozen-a'}]);
for(const patch of [{version:'other'},{frozen_id:'other'},{to_ms:201},{report_currency:'USD'},{status:'unknown',total:'2',items:[]}]){
 await assert.rejects(()=>readFrozenTermInterest(source,async()=>({portfolio_return_settled_term_interest:{...report,...patch}})),/不一致/);
}
const unknown={...report,status:'unknown',items:[],issue:'term_interest_proof_missing'};delete unknown.total;
assert.deepEqual(await readFrozenTermInterest(source,async()=>({portfolio_return_settled_term_interest:unknown})),unknown);
await assert.rejects(()=>readFrozenTermInterest(source,async()=>null),/未返回/);
console.log('frozen settled term net interest read contract passed');
