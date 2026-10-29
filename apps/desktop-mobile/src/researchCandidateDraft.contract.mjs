import assert from 'node:assert/strict';
import {test} from 'node:test';
import {prepareCandidateDraft} from './researchCandidateDraft.ts';
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const evidence={id:'4'.repeat(32),scope,title:'成本',collected_ms:1000,reference_fingerprint:'a'.repeat(64)};
const context={scope,thesisId:'5'.repeat(32),branch:'main',basePublication:null,evidence:[evidence]};
const input={title:'经营研究',body:'原文与成本需一起复核。',timeHorizon:'一年',valueDrivers:'收入\n需求',assumptions:'口径一致',risks:'成本上升',invalidationConditions:'利润下降',catalysts:'下一份报告',monitoringMetrics:'收入\n成本',links:[{id:evidence.id,stance:'counter'}]};
test('manual candidate creates exact native envelope with explicit evidence stance and human author',async()=>{
 const result=await prepareCandidateDraft(input,context,'6'.repeat(32),2000);
 assert.deepEqual(result,{kind:'candidate',fact:{id:'6'.repeat(32),scope,thesis_id:context.thesisId,branch:'main',base_publication:null,title:input.title,body:input.body,time_horizon:'一年',value_drivers:['收入','需求'],assumptions:['口径一致'],risks:['成本上升'],invalidation_conditions:['利润下降'],catalysts:['下一份报告'],monitoring_metrics:['收入','成本'],evidence:[{anchor:{evidence_id:evidence.id,fingerprint:evidence.reference_fingerprint},stance:'counter'}],author:{kind:'human',user_id:scope.owner},created_ms:2000}});
});
test('missing, duplicate, wrong-scope, future or unclassified evidence cannot enter a candidate',async()=>{
 for(const links of [[],[...input.links,...input.links],[{id:'7'.repeat(32),stance:'support'}],[{id:evidence.id,stance:''}]])await assert.rejects(()=>prepareCandidateDraft({...input,links},context,'6'.repeat(32),2000));
 for(const changed of [{...evidence,scope:{...scope,owner:'8'.repeat(32)}},{...evidence,collected_ms:3000}])await assert.rejects(()=>prepareCandidateDraft(input,{...context,evidence:[changed]},'6'.repeat(32),2000));
 await assert.rejects(()=>prepareCandidateDraft({...input,risks:'\n'},context,'6'.repeat(32),2000));
 await assert.rejects(()=>prepareCandidateDraft(input,{...context,thesisId:'bad'},'6'.repeat(32),2000));
});
test('generation snapshots inputs before hashing; canonical evidence ID order is stable',async()=>{
 const second={...evidence,id:'9'.repeat(32)};
 const mutable=structuredClone(input),ctx=structuredClone({...context,evidence:[second,evidence]});
 mutable.links=[{id:second.id,stance:'support'},...mutable.links];
 const pending=prepareCandidateDraft(mutable,ctx,'6'.repeat(32),2000);
 mutable.title='changed';ctx.evidence[1].title='changed';
 const result=await pending;
 assert.equal(result.fact.title,input.title);
 assert.deepEqual(result.fact.evidence.map(x=>x.anchor.evidence_id),[evidence.id,second.id]);
 assert.equal(result.fact.evidence[0].anchor.fingerprint,evidence.reference_fingerprint);
});
test('reordered IPC evidence uses the domain receipt; missing receipts remain unknown',async()=>{
 const reordered=Object.fromEntries(Object.entries(evidence).reverse());
 const result=await prepareCandidateDraft(input,{...context,evidence:[reordered]},'6'.repeat(32),2000);
 assert.equal(result.fact.evidence[0].anchor.fingerprint,evidence.reference_fingerprint);
 for(const reference_fingerprint of [undefined,'','invalid'])await assert.rejects(()=>prepareCandidateDraft(input,{...context,evidence:[{...reordered,reference_fingerprint}]},'6'.repeat(32),2000),/领域指纹回执/);
});
