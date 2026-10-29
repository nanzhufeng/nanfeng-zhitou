import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {ResearchDecisionBody} from './ResearchDecisionHistory';
import {decisionStageLabel} from './researchDecisionRead';
import {useState} from 'react';
import type {ResearchView} from './ResearchPanel';
import {ResearchDocumentBody} from './ResearchDocumentPreview';
import {ResearchCandidateBody} from './ResearchCandidateBody';
import {ResearchPublicationBody} from './ResearchPublicationBody';
import {ResearchPublicationSources} from './ResearchStudySources';
import {researchBranch,researchTime,researchSource} from './researchPresentation';
import {WorkspaceIcon} from './WorkspaceIcon';
import './research-archive-list.css';

type Entry=ResearchView['facts'][number];
const categories=[['original','原文'],['evidence','证据'],['candidate','候选'],['publication','正式版本'],['decision','决策记录']] as const;
function title(entry:Entry,index:number){
 const f=entry.fact;
 if(typeof f.title==='string'&&f.title.trim())return f.title;
 if(typeof f.frozen_candidate?.title==='string')return f.frozen_candidate.title;
 if(entry.kind==='original')return `原文 ${index+1} · ${researchSource(f.canonical_source)}`;
 if(entry.kind==='decision')return decisionStageLabel(f.stage);
 return `${categories.find(c=>c[0]===entry.kind)?.[1]??'归档记录'} ${index+1}`;
}
function ArchiveItem({entry,index,view}:{entry:Entry;index:number;view:ResearchView}){
 const [open,setOpen]=useState(false),f=entry.fact;
 const time=entry.kind==='decision'?f.recorded_ms:f.confirmed_ms??f.created_ms??f.collected_ms;
 return <details className="research-archive-item" data-kind={entry.kind} onToggle={event=>{if(event.target===event.currentTarget)setOpen(event.currentTarget.open)}}>
  <summary><span>{title(entry,index)}</span><small>{researchTime(time)}{(entry.kind==='candidate'||entry.kind==='publication')&&<> · {researchBranch(f.branch??f.frozen_candidate?.branch)}</>}{entry.kind==='publication'&&<> · 版本 {f.version}</>}</small><WorkspaceIcon name="arrow"/></summary>
  {open&&<div className="research-archive-content">
   {(entry.kind==='original'||entry.kind==='evidence')&&<ResearchDocumentBody reading showHeading={false} detailsAfterBody kind={entry.kind} fact={f}/>}
   {entry.kind==='candidate'&&<ResearchCandidateBody fact={f} showHeading={false}/>}
   {entry.kind==='publication'&&<><ResearchPublicationBody publication={f}/><ResearchPublicationSources publication={f} facts={view.facts} fingerprints={view.evidence_fingerprints}/></>}
   {entry.kind==='decision'&&<ResearchDecisionBody decision={f} view={view} showHeading={false} showRecord={false}/>}
   <details className="research-archive-record"><WorkspaceDisclosureSummary>完整归档记录</WorkspaceDisclosureSummary><pre>{JSON.stringify(f,null,2)}</pre></details>
  </div>}
 </details>;
}
export function ResearchArchiveList({view}:{view:ResearchView}){
 const [open,setOpen]=useState(false);
 const known=new Set<string>(categories.map(c=>c[0]));
 const groups=[...categories.map(([kind,label])=>({label,entries:view.facts.filter(f=>f.kind===kind)})),{label:'其他归档',entries:view.facts.filter(f=>!known.has(f.kind))}].filter(g=>g.entries.length);
 return <details className="research-archive-list" aria-label="当前证券研究档案" onToggle={event=>{if(event.target===event.currentTarget)setOpen(event.currentTarget.open)}}>
  <summary><span>研究档案</span><small>{view.facts.length} 条</small><WorkspaceIcon name="arrow"/></summary>
  {open&&<div className="research-archive-groups">{!groups.length&&<p>当前证券尚无已归档研究资料。</p>}{groups.map(g=><section key={g.label} aria-label={`归档${g.label}`}><h3>{g.label}<small>{g.entries.length} 条</small></h3>{g.entries.map((entry,index)=><ArchiveItem key={`${entry.kind}:${entry.fact.id}`} entry={entry} index={index} view={view}/>)}</section>)}</div>}
 </details>;
}
