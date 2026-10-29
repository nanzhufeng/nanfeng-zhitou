import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {readStageCandidate} from './aiStageCandidateRead.ts';
const original=JSON.parse(readFileSync('../../.runtime/g20-normal-ai-actual-01.json','utf8')).reopened.ai_view.tasks[0];
const index=original.stages.findIndex(stage=>stage.completed),stage=report=>report.stages[index];
test('canonical persisted candidate keeps its original attempt fingerprint after the report history advances',()=>{
 const before=JSON.stringify(original),result=readStageCandidate(original,stage(original));assert.ok(result);
 assert.notEqual(original.input_fingerprint,stage(original).completed.input_fingerprint);
 assert.equal(result.inputFingerprint,stage(original).attempts[0].input_fingerprint);
 assert.equal(result.content.thesis,stage(original).completed.candidate.content.thesis);assert.deepEqual(result.citations,stage(original).completed.candidate.citations);assert.equal(JSON.stringify(original),before);
});
const corruptions={
 'foreign task':r=>stage(r).completed.task_id='f'.repeat(32),
 'wrong stage':r=>stage(r).completed.stage_index+=1,
 'unknown attempt':r=>stage(r).completed.attempt_id='e'.repeat(32),
 'changed attempt fingerprint':r=>stage(r).attempts[0].input_fingerprint='a'.repeat(64),
 'foreign provider binding':r=>stage(r).provider.model_id='another-model',
 'unfrozen evidence':r=>stage(r).completed.candidate.citations[0].fingerprint='b'.repeat(64),
 'changed completion copy':r=>r.completed_stages[0].candidate.content.thesis='another result',
 'duplicate completion':r=>r.completed_stages.push(structuredClone(r.completed_stages[0])),
 'duplicate attempt':r=>stage(r).attempts.push(structuredClone(stage(r).attempts[0])),
 'duplicate stage':r=>r.stages.push(structuredClone(stage(r))),
 'formal result flag':r=>stage(r).completed.candidate_only=false,
 'unknown schema':r=>stage(r).completed.candidate.schema_version='future-version',
};
for(const [name,change] of Object.entries(corruptions))test(`candidate reading rejects ${name} without selecting another result`,()=>{const report=structuredClone(original);change(report);assert.throws(()=>readStageCandidate(report,stage(report)),/无法核实/);});
function body(report,content,claims=[]){const a=stage(report).completed,b=report.completed_stages.find(item=>item.id===a.id);a.candidate.content=structuredClone(content);a.candidate.numeric_claims=structuredClone(claims);b.candidate=structuredClone(a.candidate);}
test('all canonical content shapes remain literal, including exact decimals and quoted source text',()=>{
 const report=structuredClone(original),citation=stage(report).completed.candidate.citations[0],value='1234567890123.000000001';
 body(report,{kind:'evidence_summary',summary:'<b>原始摘要</b>'},[{value,unit:'CNY',citation,source_excerpt:'原文数值 '+value}]);let result=readStageCandidate(report,stage(report));assert.equal(result.content.summary,'<b>原始摘要</b>');assert.equal(result.numericClaims[0].value,value);assert.equal(result.numericClaims[0].source_excerpt,'原文数值 '+value);
 body(report,{kind:'review',agreements:['一致原文'],disputes:['分歧原文'],omitted_risks:['风险原文'],number_corrections:['数字原文'],confidence_explanation:'置信原文'});result=readStageCandidate(report,stage(report));assert.deepEqual(result.content,{kind:'review',agreements:['一致原文'],disputes:['分歧原文'],omitted_risks:['风险原文'],number_corrections:['数字原文'],confidence_explanation:'置信原文'});
});
test('a stage without its completion does not borrow the report completed result',()=>{const report=structuredClone(original),unfinished={...structuredClone(stage(report)),completed:null};assert.ok(report.completed_stages.length);assert.equal(readStageCandidate(report,unfinished),null);});
