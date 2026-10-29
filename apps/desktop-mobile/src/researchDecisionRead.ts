import type {ResearchView} from './ResearchPanel';
type Fact=Record<string,any>;
const sameScope=(a:Fact|undefined,b:Fact|undefined)=>Boolean(a&&b&&['owner','catalog','entity'].every(key=>typeof a[key]==='string'&&a[key].length>0&&a[key]===b[key]));
const ownDecision=(decision:Fact,view:ResearchView)=>sameScope(decision.scope,view.scope)&&decision.recorded_by===decision.scope?.owner;
export function decisionStageLabel(stage:unknown){return stage==='plan'?'计划':stage==='decision'?'决策':stage==='execution_fact'?'执行事实':'阶段待核对';}
export function resolveDecisionPublication(decision:Fact,view:ResearchView):Fact|null{
 if(!ownDecision(decision,view)||typeof decision.publication_fingerprint!=='string'||!decision.publication_fingerprint)return null;
 const publication=view.report.publications.find(p=>p.id===decision.publication_id&&sameScope(p.frozen_candidate?.scope,decision.scope));
 return publication&&view.publication_fingerprints?.[publication.id]===decision.publication_fingerprint?publication:null;
}
export function resolveExecutionEvidence(decision:Fact,view:ResearchView):Fact|null{
 const anchor=decision.execution_evidence;
 if(!ownDecision(decision,view)||decision.stage!=='execution_fact'||!anchor||typeof anchor.fingerprint!=='string'||!anchor.fingerprint)return null;
 return view.facts.find(row=>row.kind==='evidence'&&row.fact.id===anchor.evidence_id&&row.fact.kind==='public_fact'&&sameScope(row.fact.scope,decision.scope)&&view.evidence_fingerprints?.[row.fact.id]===anchor.fingerprint)?.fact??null;
}
