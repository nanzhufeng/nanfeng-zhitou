import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {contributionDetailLabel,contributionIssue,readFrozenContribution}=await server.ssrLoadModule('/src/contributionRead.ts');
after(async()=>server.close());
const source={id:'exact-frozen-id',report:{draft:{query:{from_ms:100,summary:{at_ms:200,currency:'EUR'}}}}};
const report={version:'frozen-money-contribution-v1',request:{from_ms:100,to_ms:200,report_currency:'EUR'},status:'certified',components:[{component_id:'account-a',money_contribution:'-4.5'}],total_money_contribution:'-4.5'};
test('missing sources have readable explanations without dropping unknown codes',()=>{
 assert.equal(contributionIssue('opening_snapshot_missing|closing_snapshot_missing'),'缺少完整期初估值；缺少完整期末估值');
 assert.equal(contributionIssue('future_issue'),'未识别的来源问题（future_issue）');
});
test('labels frozen return boundaries without implying unavailable dimensions are zero',()=>{
 assert.equal(contributionDetailLabel('external_cash_flow'),'外部资金流');
 assert.equal(contributionDetailLabel('realized'),'已实现');
 assert.equal(contributionIssue('frozen_return_not_certified'),'该收益冻结未形成完整金额收益');
 assert.equal(contributionIssue('frozen_return_dimension_not_preserved'),'该收益冻结未保留此维度的严格可加总来源');
});
test('uses the exact frozen id and preserves backend decimal strings',async()=>{
 const calls=[];const result=await readFrozenContribution(source,async operation=>{calls.push(operation);return {portfolio_return_contribution:report};});
 assert.deepEqual(calls,[{action:'portfolio_return_contribution',id:'exact-frozen-id'}]);
 assert.strictEqual(result,report);assert.equal(result.total_money_contribution,'-4.5');
});
test('rejects results from another period or report currency',async()=>{
 for(const patch of [{from_ms:99},{to_ms:201},{report_currency:'USD'}]){
  await assert.rejects(()=>readFrozenContribution(source,async()=>({portfolio_return_contribution:{...report,request:{...report.request,...patch}}})),/不一致/);
 }
});
test('unavailable remains unavailable instead of becoming zero',async()=>{
 const missing={...report,status:'not_available',components:[{component_id:'account-a',issue:'closing_snapshot_missing'}]};delete missing.total_money_contribution;
 assert.deepEqual(await readFrozenContribution(source,async()=>({portfolio_return_contribution:missing})),missing);
});
test('missing responses and backend errors are visible failures',async()=>{
 await assert.rejects(()=>readFrozenContribution(source,async()=>null),/未返回/);
 await assert.rejects(()=>readFrozenContribution(source,async()=>{throw new Error('只读来源不存在');}),/只读来源不存在/);
});
test('endpoint FX split must belong to the exact frozen id and report currency',async()=>{
 const split={version:'frozen-account-endpoint-fx-split-v1',frozen_id:source.id,items:[],native_change_at_closing_rate:'-4.5',fx_change:'0'};
 const result=await readFrozenContribution(source,async()=>({portfolio_return_contribution:{...report,account_fx_split:split}}));
 assert.equal(result.account_fx_split.fx_change,'0');
 for(const patch of [{frozen_id:'other-frozen'},{version:'unknown-version'},{items:[{source:{report_currency:'USD'}}]}]){
  await assert.rejects(()=>readFrozenContribution(source,async()=>({portfolio_return_contribution:{...report,account_fx_split:{...split,...patch}}})),/不属于所选收益冻结/);
 }
});
test('security PNL uses native decimal strings and rejects a foreign frozen endpoint',async()=>{
 const position={account:'a',catalog:'c',instrument:'i',currency:'USD',as_of_ms:100,input_fingerprint:'frozen-cost'};
 const item={account:'a',catalog:'c',instrument:'i',currency:'USD',opening:{position,market_ids:['quote-1']},closing:{position:{...position,as_of_ms:200},market_ids:['quote-2']},realized_change:'395',unrealized_change:'802',security_pnl:'1197'};
 const security={version:'frozen-native-security-pnl-v1',frozen_id:source.id,from_ms:100,to_ms:200,items:[item]};
 const read=security_pnl=>readFrozenContribution(source,async()=>({portfolio_return_contribution:{...report,security_pnl}}));
 assert.equal((await read(security)).security_pnl.items[0].security_pnl,'1197');
 for(const patch of [{frozen_id:'foreign'},{from_ms:99},{to_ms:201},{items:[{...item,closing:{...item.closing,position:{...item.closing.position,instrument:'foreign'}}}]}]){
  await assert.rejects(()=>read({...security,...patch}),/不属于所选冻结/);
 }
});

test('security reporting currency remains bound to native endpoints and frozen FX proof',async()=>{
 const position={account:'a',catalog:'c',instrument:'i',currency:'USD',as_of_ms:100,input_fingerprint:'frozen-cost'};
 const native={account:'a',catalog:'c',instrument:'i',currency:'USD',opening:{position,market_ids:['q1']},closing:{position:{...position,as_of_ms:200},market_ids:['q2']},realized_change:'395',unrealized_change:'802',security_pnl:'1197'};
 const proof={account:'a',native_currency:'USD',report_currency:'EUR',closing:{rate:'0.9'},fx_observation_ids:['frozen-fx'],fx_context_ids:['frozen-context']};
 const reporting={version:'frozen-security-closing-rate-pnl-v1',frozen_id:source.id,from_ms:100,to_ms:200,report_currency:'EUR',items:[{account:'a',catalog:'c',instrument:'i',source:proof,realized_change:'355.5',unrealized_change:'721.8',security_pnl:'1077.3'}]};
 const payload={...report,security_pnl:{version:'frozen-native-security-pnl-v1',frozen_id:source.id,from_ms:100,to_ms:200,items:[native]},account_fx_split:{version:'frozen-account-endpoint-fx-split-v1',frozen_id:source.id,from_ms:100,to_ms:200,items:[{source:proof}],native_change_at_closing_rate:'1077.3',fx_change:'0'},security_reporting:reporting};
 const read=value=>readFrozenContribution(source,async()=>({portfolio_return_contribution:value}));
 assert.equal((await read(payload)).security_reporting.items[0].security_pnl,'1077.3');
 const trade={id:'t',account:'a',catalog:'c',instrument:'i',currency:'USD',trade_ms:150,fee:'2',tax:'1',source:'frozen-file'};
 const attribution={version:'frozen-security-cash-additive-v1',frozen_id:source.id,from_ms:100,to_ms:200,currency:'EUR',
   trades:[trade],costs:[{...trade,at_ms:150}],cash:[],price:'1080',dividend:'0',interest:'0',fee:'-1.8',tax:'-0.9',fx:'0',total:'1077.3'};
 const additive={...payload,total_money_contribution:'1077.3',security_attribution:attribution};
 assert.equal((await read(additive)).security_attribution.total,'1077.3');
 for(const patch of [{frozen_id:'foreign'},{from_ms:99},{currency:'CNY'},{total:'1197'},{costs:[{...attribution.costs[0],fee:'20'}]}]) {
   await assert.rejects(()=>read({...additive,security_attribution:{...attribution,...patch}}),/可加总归因/);
 }
 const unknownAdditive={...attribution,price:null,dividend:null,interest:null,fee:null,tax:null,fx:null,total:null,issue:'unsupported_scope',costs:[],cash:[]};
 assert.equal((await read({...additive,security_attribution:unknownAdditive})).security_attribution.issue,'unsupported_scope');
 for(const patch of [{frozen_id:'foreign'},{from_ms:99},{report_currency:'CNY'},{items:[{...reporting.items[0],source:{...proof,closing:{rate:'1'}}}]}]){
  await assert.rejects(()=>read({...payload,security_reporting:{...reporting,...patch}}),/证券报告币视图/);
 }
 await assert.rejects(()=>read({...payload,account_fx_split:{...payload.account_fx_split,from_ms:99}}),/证券报告币视图/);
 const unknown={...reporting,items:[],issue:'security_reporting_native_source_missing'};
 assert.equal((await read({...payload,security_reporting:unknown})).security_reporting.items.length,0);
});
