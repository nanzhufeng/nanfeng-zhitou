import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {resolveDecisionPublication,resolveExecutionEvidence,decisionStageLabel} from './researchDecisionRead.ts';
const view=JSON.parse(readFileSync('../../.runtime/g11-publication-native-actual-01.json','utf8')).reopened;
test('archived decisions resolve the exact original frozen version and never fall back to the newest',()=>{
 const decision=view.report.decisions[0],original=view.report.publications.find(p=>p.id===decision.publication_id);
 assert.ok(original);assert.notEqual(original.id,view.report.latest_publication.id);
 assert.equal(resolveDecisionPublication(decision,view),original);
 for(const mutate of [v=>delete v.publication_fingerprints[original.id],v=>v.publication_fingerprints[original.id]='f'.repeat(64),v=>v.report.publications=v.report.publications.filter(p=>p.id!==original.id),v=>v.scope.owner='f'.repeat(32),v=>v.report.publications.find(p=>p.id===original.id).frozen_candidate.scope.entity='e'.repeat(32)]){
  const changed=structuredClone(view);mutate(changed);assert.equal(resolveDecisionPublication(decision,changed),null);
 }
 const foreign=structuredClone(decision);foreign.recorded_by='f'.repeat(32);assert.equal(resolveDecisionPublication(foreign,view),null);
});
test('execution anchors require the exact public fact scope and fingerprint; stage labels never imply execution',()=>{
 assert.equal(decisionStageLabel('plan'),'计划');assert.equal(decisionStageLabel('decision'),'决策');assert.equal(decisionStageLabel('execution_fact'),'执行事实');assert.equal(decisionStageLabel('other'),'阶段待核对');
 const evidence=view.facts.find(f=>f.kind==='evidence'&&f.fact.kind==='public_fact').fact;
 const decision={...structuredClone(view.report.decisions[0]),stage:'execution_fact',execution_evidence:{evidence_id:evidence.id,fingerprint:view.evidence_fingerprints[evidence.id]}};
 assert.equal(resolveExecutionEvidence(decision,view),evidence);
 const stale=structuredClone(decision);stale.execution_evidence.fingerprint='f'.repeat(64);assert.equal(resolveExecutionEvidence(stale,view),null);
 assert.equal(resolveExecutionEvidence({...decision,stage:'decision'},view),null);
 const wrongKind=structuredClone(view);wrongKind.facts.find(f=>f.fact.id===evidence.id).fact.kind='author_opinion';assert.equal(resolveExecutionEvidence(decision,wrongKind),null);
});
