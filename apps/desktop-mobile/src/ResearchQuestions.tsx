import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {formatWorkspaceTime} from './workspaceTime';
import './research-questions.css';
import {useEffect,useState} from "react";
import type {LedgerResponse} from "./Ledger";
import type {ResearchView} from "./ResearchPanel";
import {ResearchDocumentPreview} from "./ResearchDocumentPreview";

export type ResearchQuestion = {id:string;scope:ResearchView["scope"];body:string;source_fact_id:string|null;created_ms:number};

export function ResearchQuestions({view,thesisId,branch,readonly,request,onRead,onDraftChange,onUncertainChange,storageKind="private"}:{view:ResearchView;thesisId:string;branch:string;readonly:boolean;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;onRead:(view:ResearchView)=>void;onDraftChange?:(dirty:boolean)=>void;onUncertainChange?:(uncertain:boolean)=>void;storageKind?:"private"|"ordinary"}){
 const [body,setBody]=useState(""),[source,setSource]=useState(""),[query,setQuery]=useState(""),[authorized,setAuthorized]=useState(false),[pendingId,setPendingId]=useState(""),[pendingCreatedMs,setPendingCreatedMs]=useState(0),[uncertain,setUncertain]=useState(false),[busy,setBusy]=useState(false),[notice,setNotice]=useState("");
 const sources=view.facts.filter(f=>f.kind==="original"||f.kind==="evidence");
 const dirty=Boolean(body||source||authorized||pendingId||uncertain||busy);
 useEffect(()=>{onDraftChange?.(dirty)},[dirty,onDraftChange]);
 useEffect(()=>()=>{onDraftChange?.(false)},[onDraftChange]);
 useEffect(()=>{onUncertainChange?.(uncertain||busy)},[uncertain,busy,onUncertainChange]);
 useEffect(()=>()=>{onUncertainChange?.(false)},[onUncertainChange]);
 const visible=(view.questions??[]).filter(q=>!query.trim()||q.body.includes(query.trim())||q.id.includes(query.trim()));
 async function readBack(id:string,createdMs=pendingCreatedMs){
  const response=await request({action:"research_view",selection:{catalog:view.scope.catalog,entity:view.scope.entity,thesis_id:thesisId,branch}});
  if(!response.research_view)throw new Error("研究问题读取无回执");
  const scope=response.research_view.scope;
  if(scope.owner!==view.scope.owner||scope.catalog!==view.scope.catalog||scope.entity!==view.scope.entity)throw new Error("研究问题读取范围不匹配；保留草稿等待核对");
  const saved=response.research_view.questions.find(q=>q.id===id);
  if(!saved){onRead(response.research_view);return false;}
  if(saved.body!==body.trim()||saved.source_fact_id!==(source||null)||saved.created_ms!==createdMs||saved.scope.owner!==view.scope.owner||saved.scope.catalog!==view.scope.catalog||saved.scope.entity!==view.scope.entity)throw new Error("同标识问题内容或身份范围不匹配；保留草稿等待核对");
  onRead(response.research_view);return true;
 }
 async function save(){
  if(!body.trim()||!authorized||busy||uncertain)return;
  const id=pendingId||crypto.randomUUID().replaceAll("-","");
  const createdMs=pendingCreatedMs||Date.now();
  setPendingId(id);setPendingCreatedMs(createdMs);setBusy(true);setNotice("");
  try{
   const response=await request({action:"research_question_save",draft:{id,scope:view.scope,body:body.trim(),source_fact_id:source||null,created_ms:createdMs},authorized:true});
   const receipt=response.research_question;
   if(!receipt||receipt.id!==id||receipt.body!==body.trim()||receipt.source_fact_id!==(source||null)||receipt.created_ms!==createdMs||receipt.scope.owner!==view.scope.owner||receipt.scope.catalog!==view.scope.catalog||receipt.scope.entity!==view.scope.entity)throw new Error("保存回执不匹配");
   if(!await readBack(id,createdMs))throw new Error("保存后未能读回同一研究问题");
   setBody("");setSource("");setAuthorized(false);setPendingId("");setPendingCreatedMs(0);setNotice("研究问题已保存到当前资料范围并重新读取。");
  }catch(e){setUncertain(true);setNotice(`保存状态待核对：${String(e)}。请先读取当前身份记录，勿重新提交。`)}
  finally{setBusy(false)}
 }
 async function reconcile(){
  if(!pendingId)return;
  setBusy(true);
  try{
   if(await readBack(pendingId)){setBody("");setSource("");setAuthorized(false);setPendingId("");setPendingCreatedMs(0);setNotice("已读回同一研究问题，未重复保存。")}
   else setNotice("当前身份未找到该问题；可用同一标识重试保存。");
   setUncertain(false);
  }catch(e){setNotice(`仍无法核对：${String(e)}`)}
  finally{setBusy(false)}
 }
 const sourceLabel=(fact:ResearchView['facts'][number])=>`${fact.kind==='original'?'原文':'证据'} · ${String(fact.fact.title??fact.fact.canonical_source?.archive??fact.fact.canonical_source?.url??fact.fact.id)}`;
 return <section className="research-questions workspace-form-layout" aria-label="本人研究问题"><h3 tabIndex={-1}>本人研究问题</h3><p>记录待核对的问题，可关联已有原文或证据。问题随当前证券保存在本机。</p>
  <label>筛选已保存问题<input aria-label="筛选研究问题" value={query} onChange={e=>setQuery(e.target.value)}/></label>
  {visible.length?<ul className="research-question-list">{visible.map(q=>{const fact=view.facts.find(f=>f.fact.id===q.source_fact_id);return <li key={q.id}><p className="research-question-body">{q.body}</p><small>{formatWorkspaceTime(q.created_ms,true)} · {fact?(fact.kind==='original'?'关联原文':'关联证据'):q.source_fact_id?'来源待核对':'未关联来源'}</small><details><WorkspaceDisclosureSummary>记录与来源</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["问题标识",q.id],["记录时间",formatWorkspaceTime(q.created_ms)],["来源",fact?sourceLabel(fact):q.source_fact_id?'来源未能定位':'未关联原文或证据']]}/>{fact&&<ResearchDocumentPreview kind={fact.kind} fact={fact.fact}/>}</details></li>})}</ul>:<p>{query?'没有匹配的已保存问题。':'尚未保存研究问题。'}</p>}
  {!readonly&&<div className="research-question-composer"><h4 tabIndex={-1}>记录研究问题</h4><label>写下研究问题<textarea aria-label="研究问题正文" rows={3} maxLength={4096} value={body} disabled={busy||uncertain} onChange={e=>{setBody(e.target.value);setPendingId("");setPendingCreatedMs(0);setAuthorized(false)}}/></label>
   <label>关联已保存原文或证据<select aria-label="研究问题来源" value={source} disabled={busy||uncertain} onChange={e=>{setSource(e.target.value);setPendingId("");setPendingCreatedMs(0);setAuthorized(false)}}><option value="">暂不关联</option>{sources.map(f=><option key={f.fact.id} value={f.fact.id}>{sourceLabel(f)}</option>)}</select></label>
   <label><input type="checkbox" aria-label="确认保存研究问题" checked={authorized} disabled={busy||uncertain} onChange={e=>setAuthorized(e.target.checked)}/>确认这是本人研究问题并保存到当前资料范围</label>
   <WorkspaceFormActions><button type="button" disabled={busy||uncertain||!authorized||!body.trim()} onClick={()=>void save()}>保存研究问题</button><button type="button" disabled={busy||uncertain||!dirty} onClick={()=>{setBody("");setSource("");setAuthorized(false);setPendingId("");setPendingCreatedMs(0);setNotice("已取消研究问题，未写入资料库。")}}>取消研究问题</button>{uncertain&&<button type="button" disabled={busy} onClick={()=>void reconcile()}>核对保存状态</button>}</WorkspaceFormActions>
  </div>}{notice&&<p role="status">{notice}</p>}
 </section>;
}
