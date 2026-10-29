import assert from 'node:assert/strict';
import {test} from 'node:test';
import {researchTemplates,applyResearchTemplate} from './researchTemplates.ts';
const blank={title:'',body:'',timeHorizon:'',valueDrivers:'',assumptions:'',risks:'',invalidationConditions:'',catalysts:'',monitoringMetrics:'',links:[]};
test('the seven required companies expose metric structures without stance or values',()=>{
 assert.deepEqual(researchTemplates.map(t=>t.company),['Microsoft','NVIDIA','Alphabet','Amazon','TSMC','Apple','Tesla']);
 for(const template of researchTemplates){
  assert(template.metrics.length>=8);
  assert.equal(new Set(template.metrics).size,template.metrics.length);
  for(const metric of template.metrics){
   assert(metric.trim()===metric&&metric.length>1);
   assert.doesNotMatch(metric,/\d|%|\$|看多|看空|买入|卖出|持有|目标价|公允价值|高估|低估|利好|利空|strengthening|weakening|bull|bear|buy|sell|hold/i);
  }
 }
});
test('explicit apply fills only monitoring metrics and preserves every decision field',()=>{
 const source={...blank,title:'本人标题',body:'本人正文',timeHorizon:'三年',valueDrivers:'本人驱动',assumptions:'本人假设',risks:'本人风险',invalidationConditions:'本人失效条件',catalysts:'本人催化剂',links:[{id:'4'.repeat(32),stance:'counter'}]};
 const result=applyResearchTemplate(source,'microsoft');
 assert.notEqual(result,source);
 assert.equal(result.monitoringMetrics,researchTemplates[0].metrics.join('\n'));
 assert.deepEqual({...result,monitoringMetrics:''},source);
 assert.equal(source.monitoringMetrics,'');
});
test('unknown template and nonempty user metrics are never silently replaced',()=>{
 assert.throws(()=>applyResearchTemplate(blank,'unknown'));
 assert.throws(()=>applyResearchTemplate({...blank,monitoringMetrics:'本人已有指标'},'apple'));
});
