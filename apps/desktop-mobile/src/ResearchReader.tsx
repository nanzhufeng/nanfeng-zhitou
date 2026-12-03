import {researchOriginalTitle} from './secArchivePresentation';
import './research-readable-content.css';
import {ResearchReadingCollection} from './ResearchReadingCollection';
import {ResearchDecisionBody} from './ResearchDecisionHistory';
import {decisionStageLabel,resolveDecisionPublication} from './researchDecisionRead';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {useEffect,useState} from 'react';
import {ResearchCandidateBody} from './ResearchCandidateBody';
import type {ResearchView} from './ResearchPanel';
import {ResearchDocumentBody} from './ResearchDocumentPreview';
import {ResearchPublicationBody} from './ResearchPublicationBody';
import {ResearchPublicationSources} from './ResearchStudySources';
import {researchBranch,researchTime,researchSource} from './researchPresentation';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {researchQuestionSource} from './researchQuestionSources';

const tabs=['正文','原文','证据','候选','问题','日志'] as const;
export function ResearchReader({view,onEdit,onDecision,notice,readonly=false,onJournal,publicationRequest,onPublicationOpen}:{view:ResearchView|null;onPublicationOpen?:(id:string)=>void;publicationRequest?:{id:string;revision:number}|null;readonly?:boolean;onEdit:(trigger:HTMLButtonElement,section?:'questions'|'journal')=>void;onJournal?:(trigger:HTMLButtonElement)=>void;onDecision?:(id:string,trigger:HTMLButtonElement)=>void;notice?:string}){
 const [tab,setTab]=useState<typeof tabs[number]>('正文');
 useEffect(()=>{if(publicationRequest)setTab('正文')},[publicationRequest]);
 const scope=JSON.stringify(view?.scope??null);
 const originals=view?.facts.filter(f=>f.kind==='original')??[],evidence=view?.facts.filter(f=>f.kind==='evidence')??[],candidates=view?.facts.filter(f=>f.kind==='candidate')??[];
 const publications=view?.report.publications??[];
 return <section className="research-reader" aria-label="研究阅读">
  <WorkspaceSectionTabs label="研究阅读章节" items={tabs} value={tab} disabled={!view} secondary className="research-reading-tabs" onChange={name=>setTab(name as typeof tabs[number])}/>
  {notice&&<p role="status" className="research-reading-notice">{notice}</p>}
  {!view&&<p>从目录选择证券，读取本机已保存的研究资料。</p>}
  {view&&<>
  <div className="research-reading-pane" hidden={tab!=='正文'} aria-label="研究正文阅读">
   <ResearchReadingCollection onOpenRecord={onPublicationOpen} openRecord={publicationRequest} label="正文" scope={`${scope}:正文`} active={tab==='正文'} emptyMessage="尚未发布正式版本，可切换查看原文、证据和候选。" records={publications.map(p=>({id:p.id,title:p.frozen_candidate.title||'未命名正式研究',description:`正式版本 ${p.version} · ${researchBranch(p.frozen_candidate.branch)} · ${researchTime(p.confirmed_ms)}`}))}>{id=>{const p=publications.find(p=>p.id===id);return p?<><ResearchPublicationBody publication={p} showHeading={false}/><ResearchPublicationSources publication={p} facts={view.facts} fingerprints={view.evidence_fingerprints}/>{onDecision&&<WorkspaceFormActions><button type="button" className="research-reading-action" onClick={event=>onDecision(p.id,event.currentTarget)}>引用此正式版本写入投资日志</button></WorkspaceFormActions>}</>:null}}</ResearchReadingCollection>
  </div>
  {(['原文','证据'] as const).map(name=><div key={name} className="research-reading-pane" hidden={tab!==name} aria-label={`${name}阅读`}>
   <ResearchReadingCollection label={name} scope={`${scope}:${name}`} active={tab===name} records={(name==='原文'?originals:evidence).map((f,index)=>({id:f.fact.id,title:name==='原文'?researchOriginalTitle(f.fact,index+1):f.fact.title||'未命名证据',description:`${researchSource(name==='原文'?f.fact.canonical_source:f.fact.source)} · ${researchTime(f.fact.collected_ms)}`}))}>{id=>{const rows=name==='原文'?originals:evidence,index=rows.findIndex(f=>f.fact.id===id),f=rows[index];return f?<ResearchDocumentBody reading showHeading={false} detailsAfterBody ordinal={index+1} kind={f.kind} fact={f.fact}/>:null}}</ResearchReadingCollection>
  </div>)}
  <div className="research-reading-pane" hidden={tab!=='候选'} aria-label="研究候选阅读"><ResearchReadingCollection label="候选" scope={`${scope}:候选`} active={tab==='候选'} records={candidates.map(f=>({id:f.fact.id,title:f.fact.title||'未命名候选',description:`${researchBranch(f.fact.branch)} · ${researchTime(f.fact.created_ms??f.fact.recorded_ms)}`}))}>{id=>{const f=candidates.find(f=>f.fact.id===id);return f?<ResearchCandidateBody fact={f.fact} showHeading={false}/>:null}}</ResearchReadingCollection></div>
  <div className="research-reading-pane" hidden={tab!=='问题'} aria-label="研究问题阅读">
   <ResearchReadingCollection label="问题" scope={`${scope}:问题`} active={tab==='问题'} records={view.questions.map((q,index)=>({id:q.id,title:`问题 ${index+1}`,description:`${Array.from(q.body).slice(0,72).join('')}${Array.from(q.body).length>72?'…':''} · ${researchTime(q.created_ms)}`}))}>{id=>{const q=view.questions.find(q=>q.id===id);if(!q)return null;const source=researchQuestionSource(q,view);return <><p className="research-reading-text">{q.body}</p><WorkspaceRecordFields rows={[["记录时间",researchTime(q.created_ms)],["引用来源",!q.source_fact_id?'未关联来源':source?source.fact.title||(source.kind==='original'?'原文':'证据'):'待核对']]}/>{q.source_fact_id&&(source?<ResearchDocumentBody reading detailsAfterBody kind={source.kind} fact={source.fact}/>:<p role="status">引用来源暂无法核对，原问题保留。</p>)}</>}}</ResearchReadingCollection>
   <WorkspaceFormActions><button type="button" className="research-reading-action" onClick={event=>onEdit(event.currentTarget,'questions')}>{readonly?'查看研究问题':'编辑研究问题'}</button></WorkspaceFormActions>
  </div>
  <div className="research-reading-pane" hidden={tab!=='日志'} aria-label="研究日志阅读">
   <ResearchReadingCollection label="日志" scope={`${scope}:日志`} active={tab==='日志'} emptyMessage="当前研究没有已保存决策快照。" records={view.report.decisions.map(decision=>{const publication=resolveDecisionPublication(decision,view);return {id:decision.id,title:decisionStageLabel(decision.stage),description:`${researchTime(decision.recorded_ms)} · ${publication?`正式版本 ${publication.version}`:'引用版本待核对'}`}})}>{id=>{const decision=view.report.decisions.find(d=>d.id===id);return decision?<ResearchDecisionBody decision={decision} view={view} showHeading={false}/>:null}}</ResearchReadingCollection>
   <WorkspaceFormActions><button type="button" className="research-reading-action" onClick={event=>onJournal?onJournal(event.currentTarget):onEdit(event.currentTarget,'journal')}>{readonly||onJournal?'查看关联日志':'查看关联日志与编辑'}</button></WorkspaceFormActions>
  </div>
 </>}
 </section>;
}
