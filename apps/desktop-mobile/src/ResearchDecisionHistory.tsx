import {useState} from 'react';
import type {ResearchView} from './ResearchPanel';
import {ResearchPublicationBody} from './ResearchPublicationBody';
import {ResearchPublicationSources} from './ResearchStudySources';
import {ResearchDocumentBody} from './ResearchDocumentPreview';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {researchBranch,researchTime} from './researchPresentation';
import {decisionStageLabel,resolveDecisionPublication,resolveExecutionEvidence} from './researchDecisionRead';
import './research-decision-history.css';
type Decision=Record<string,any>;
function PublicationReference({decision,view}:{decision:Decision;view:ResearchView}){
 const [open,setOpen]=useState(false),publication=resolveDecisionPublication(decision,view);
 if(!publication)return <p role="status">引用正式版本待核对，未显示其他版本内容。</p>;
 return <details className="research-decision-reference" aria-label={`决策引用正式版本 ${decision.id}`} onToggle={e=>{if(e.target===e.currentTarget)setOpen(e.currentTarget.open)}}><WorkspaceDisclosureSummary>引用正式版本 {publication.version} · {publication.frozen_candidate.title}</WorkspaceDisclosureSummary>{open&&<><ResearchPublicationBody publication={publication}/><ResearchPublicationSources publication={publication} facts={view.facts} fingerprints={view.evidence_fingerprints}/></>}</details>;
}
export function ResearchDecisionBody({decision,view,showHeading=true,showRecord=true}:{decision:Decision;view:ResearchView;showHeading?:boolean;showRecord?:boolean}){
 const publication=resolveDecisionPublication(decision,view),execution=resolveExecutionEvidence(decision,view);
 return <article className="research-decision-body" aria-label={`研究决策快照 ${decision.id}`}>
  {showHeading&&<h3>{decisionStageLabel(decision.stage)}</h3>}
  <WorkspaceRecordFields rows={[["记录时间",researchTime(decision.recorded_ms)],["引用正式版本",publication?`版本 ${publication.version}`:'待核对'],["分支",publication?researchBranch(publication.frozen_candidate.branch):'待核对'],["记录类型",decisionStageLabel(decision.stage)]]}/>
  <div className="research-decision-narrative"><section><h4>当时理由</h4><p>{decision.rationale||'未提供'}</p></section><section><h4>当时上下文</h4><p>{decision.declared_context||'未提供'}</p></section></div>
  <PublicationReference decision={decision} view={view}/>
  {decision.stage==='execution_fact'&&<details className="research-decision-execution"><WorkspaceDisclosureSummary>执行依据{execution?` · ${execution.title}`:'待核对'}</WorkspaceDisclosureSummary>{execution?<ResearchDocumentBody reading showHeading={false} detailsAfterBody kind="evidence" fact={execution}/>:<p role="status">执行依据的范围或冻结指纹无法核对，未替换为其他证据。</p>}</details>}
  {showRecord&&<details className="research-decision-technical"><WorkspaceDisclosureSummary>完整决策记录</WorkspaceDisclosureSummary><pre>{JSON.stringify(decision,null,2)}</pre></details>}
 </article>;
}
function DecisionItem({decision,view}:{decision:Decision;view:ResearchView}){
 const [open,setOpen]=useState(false),publication=resolveDecisionPublication(decision,view);
 return <details className="research-decision-item" data-record-id={decision.id} onToggle={e=>{if(e.target===e.currentTarget)setOpen(e.currentTarget.open)}}><WorkspaceDisclosureSummary><strong>{decisionStageLabel(decision.stage)}</strong><small>{researchTime(decision.recorded_ms)} · {publication?`版本 ${publication.version}`:'引用版本待核对'}</small></WorkspaceDisclosureSummary>{open&&<ResearchDecisionBody decision={decision} view={view} showHeading={false}/>}</details>;
}
export function ResearchDecisionHistory({view}:{view:ResearchView}){
 return <section className="research-decision-history" aria-label="研究决策历史">{view.report.decisions.length?view.report.decisions.map(decision=><DecisionItem key={decision.id} decision={decision} view={view}/>):<p className="research-decision-empty">当前研究没有已保存决策快照。</p>}</section>;
}
