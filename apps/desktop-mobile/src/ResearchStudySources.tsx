import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useState} from 'react';
import {researchBranch,researchSource} from './researchPresentation';
import {ResearchDocumentBody} from './ResearchDocumentPreview';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import type {ResearchIndexFact,ResearchStudy} from './researchStudyIndex';
import './research-source-reading.css';

type SourceFact=ResearchIndexFact['fact'];
type SourceScope={owner:string;catalog:string;entity:string};
function sameSourceScope(fact:SourceFact,scope:SourceScope|undefined){
 return (['owner','catalog','entity'] as const).every(key=>typeof scope?.[key]==='string'&&scope[key].length>0&&fact.scope?.[key]===scope[key]);
}
type SourceEntry={id:string;evidence?:SourceFact;original?:SourceFact;stance?:string;fingerprint?:string;unavailable?:string};
function sourceLabel(value:unknown){
 if(!value||typeof value!=='object')return '来源未提供';
 const source=value as Record<string,unknown>;
 if(typeof source.archive==='string'&&source.archive.trim())return `本地档案：${source.archive}`;
 if(typeof source.url==='string'&&source.url.trim())return source.url;
 return '来源未提供';
}
function exactOriginal(evidence:SourceFact|undefined,original:SourceFact|undefined){
 if(!evidence||!original||evidence.original_report_id!==original.id)return undefined;
 if(!sameSourceScope(original,evidence.scope))return undefined;
 const reference=evidence.archive_text_reference;
 return !reference||typeof reference.original_sha256==='string'&&reference.original_sha256===original.document_sha256?original:undefined;
}
function OriginalBody({fact}:{fact:SourceFact}){
 const [open,setOpen]=useState(false);
 return <details className="research-source-original" aria-label={`引用原文 ${fact.id}`} onToggle={event=>{if(event.target===event.currentTarget)setOpen(event.currentTarget.open)}}><WorkspaceDisclosureSummary>查看原文</WorkspaceDisclosureSummary>{open&&<ResearchDocumentBody kind="original" fact={fact} reading showHeading={false} detailsAfterBody/>}</details>;
}
function SourceItem({entry,index}:{entry:SourceEntry;index:number}){
 const [open,setOpen]=useState(false),{evidence,original}=entry;
 const title=typeof evidence?.title==='string'&&evidence.title.trim()?evidence.title:`证据 ${index+1}`;
 const rows:[string,string][]=[['证据标识',entry.id]];
 if(entry.fingerprint)rows.push(['冻结指纹',entry.fingerprint]);
 if(evidence){
  rows.push(['证据来源',sourceLabel(evidence.source)],['证据定位',String(evidence.locator?.label??'未提供')],['关联原报告',String(evidence.original_report_id??'未提供')]);
  const derived=evidence.archive_text_reference;
  if(derived)rows.push(['提取版本',String(derived.parser_version)],['原件SHA-256',String(derived.original_sha256)],['来源定位',derived.positions.map((position:{number:number;byte_start:number;byte_end:number})=>`${derived.format==='pdf'?'PDF页':derived.format==='png'||derived.format==='jpeg'?'OCR行':'DOCX段落'} ${position.number} [${position.byte_start}, ${position.byte_end})`).join('、')]);
 }
 if(original)rows.push(['精确原报告',String(original.id)],['原文来源',sourceLabel(original.canonical_source)]);
 return <details className="research-source-item" aria-label={`研究引用证据 ${entry.id}`} onToggle={event=>{if(event.target===event.currentTarget)setOpen(event.currentTarget.open)}}>
  <summary><span>{title}</span><small>{entry.stance&&`${entry.stance} · `}{evidence?researchSource(evidence.source):'来源待核对'}</small><WorkspaceIcon name="arrow"/></summary>
  {!evidence&&<p role="status">{entry.unavailable??'引用证据不在当前证券事实中，来源未核对。'}</p>}
  {evidence&&!original&&<p role="status">原报告未在当前证券事实中找到，不以其他原文替代。</p>}
  {open&&evidence&&<div className="research-source-content"><ResearchDocumentBody kind="evidence" fact={evidence} reading showHeading={false} detailsAfterBody/>{original&&<OriginalBody fact={original}/>}</div>}
  <details className="research-source-reference-metadata"><WorkspaceDisclosureSummary>引用校验详情</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={rows}/></details>
 </details>;
}
function SourceGroup({label,title,meta,caption,entries}:{label:string;title:string;meta:string;caption:string;entries:SourceEntry[]}){
 const pending=entries.filter(entry=>!entry.evidence||!entry.original).length;
 return <section className="research-source-reading workspace-form-layout" aria-label={label}><details className="research-sources-group"><summary><span>{title}</span><span className="research-source-summary-meta"><small>{meta} · {entries.length}条引用{pending?` · ${pending}条待核对`:''}</small><WorkspaceIcon name="arrow"/></span></summary><p className="research-source-caption">{caption}</p>
  {!entries.length&&<p>此研究没有可定位的已保存证据引用。</p>}
  <div className="research-source-list">{entries.map((entry,index)=><SourceItem key={entry.id} entry={entry} index={index}/>)}</div>
 </details></section>;
}
export function ResearchStudySources({study,facts,scope}:{study:ResearchStudy;facts:ResearchIndexFact[];scope:SourceScope}){
 const evidenceById=new Map(facts.filter(row=>row.kind==='evidence'&&typeof row.fact.id==='string'&&sameSourceScope(row.fact,scope)).map(row=>[row.fact.id,row.fact]));
 const originalById=new Map(facts.filter(row=>row.kind==='original'&&typeof row.fact.id==='string'&&sameSourceScope(row.fact,scope)).map(row=>[row.fact.id,row.fact]));
 const entries=study.evidenceIds.map(id=>{const evidence=evidenceById.get(id);return {id,evidence,original:exactOriginal(evidence,typeof evidence?.original_report_id==='string'?originalById.get(evidence.original_report_id):undefined)}});
 return <SourceGroup label="已选研究引用来源" title="引用来源" meta={researchBranch(study.branch)} caption="本研究已保存的历史引用；正式版本以冻结来源为准。" entries={entries}/>;
}
export function ResearchPublicationSources({publication,facts,fingerprints}:{publication:Record<string,any>;facts:ResearchIndexFact[];fingerprints?:Record<string,string>}){
 const candidate=publication.frozen_candidate;
 const links:Array<{anchor:{evidence_id:string;fingerprint:string};stance:string}>=candidate.evidence;
 const sameScope=(fact:Record<string,any>)=>['owner','catalog','entity'].every(key=>typeof candidate.scope?.[key]==='string'&&fact.scope?.[key]===candidate.scope[key]);
 const matched=links.map(link=>({link,evidence:facts.find(row=>row.kind==='evidence'&&row.fact.id===link.anchor.evidence_id&&sameScope(row.fact)&&/^[0-9a-f]{64}$/.test(link.anchor.fingerprint)&&fingerprints?.[row.fact.id]===link.anchor.fingerprint)}));
 const verified=matched.filter(item=>item.evidence);
 const originals=facts.filter(row=>row.kind==='original'&&sameScope(row.fact)&&verified.some(item=>item.evidence!.fact.original_report_id===row.fact.id&&(!item.evidence!.fact.archive_text_reference||item.evidence!.fact.archive_text_reference.original_sha256===row.fact.document_sha256)));
 const stances:Record<string,string>={support:'支持',counter:'反证',neutral:'中性'};
 const entries=matched.map(({link,evidence})=>({id:link.anchor.evidence_id,evidence:evidence?.fact,original:exactOriginal(evidence?.fact,originals.find(row=>row.fact.id===evidence?.fact.original_report_id)?.fact),stance:stances[link.stance]??'未识别立场',fingerprint:link.anchor.fingerprint,unavailable:'证据范围或指纹未能核对，无法定位此版本来源。'}));
 return <SourceGroup label={`正式版本引用来源 ${publication.id}`} title="冻结来源" meta={`正式版本 ${publication.version}`} caption="按发布时的证据和指纹核对，后续纠错不改写这些引用。" entries={entries}/>;
}
