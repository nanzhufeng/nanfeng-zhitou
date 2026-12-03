import {useQuestionCheckpoint,type QuestionCheckpoint} from './useQuestionCheckpoint';
import {PrivateDraftContext} from './PrivateCandidateCheckpoint';
import {OrdinaryResearchDraftContext} from './OrdinaryResearchDraft';
import {ResearchQuestionRevision,type QuestionRevision} from './ResearchQuestionRevision';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {formatWorkspaceTime} from './workspaceTime';
import './research-questions.css';
import {useContext,useEffect,useRef,useState} from "react";
import type {LedgerResponse} from "./Ledger";
import type {ResearchView} from "./ResearchPanel";
import {ResearchDocumentPreview} from "./ResearchDocumentPreview";
import {researchQuestionSource,researchQuestionSources} from './researchQuestionSources';

export type ResearchQuestion = {id:string;scope:ResearchView["scope"];body:string;source_fact_id:string|null;created_ms:number;revisions?:QuestionRevision[]};

export function ResearchQuestions(props:Parameters<typeof ResearchQuestionsEditor>[0]){
 const privateClient=useContext(PrivateDraftContext),ordinary=useContext(OrdinaryResearchDraftContext),client=props.storageKind==='ordinary'?ordinary:privateClient;
 return <ResearchQuestionsEditor key={JSON.stringify([client?.scope,props.view.scope,props.thesisId,props.branch])} {...props}/>;
}

function ResearchQuestionsEditor({view,thesisId,branch,readonly,request,onRead,onDraftChange,onUncertainChange,storageKind="private",onCheckpoint}:{view:ResearchView;thesisId:string;branch:string;readonly:boolean;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;onRead:(view:ResearchView)=>void;onDraftChange?:(dirty:boolean)=>void;onUncertainChange?:(uncertain:boolean)=>void;onCheckpoint?:(checkpoint:QuestionCheckpoint|null)=>void;storageKind?:"private"|"ordinary"}){
 const [body,setBody]=useState(""),[source,setSource]=useState(""),[query,setQuery]=useState(""),[authorized,setAuthorized]=useState(false),[pendingId,setPendingId]=useState(""),[pendingCreatedMs,setPendingCreatedMs]=useState(0),[uncertain,setUncertain]=useState(false),[busy,setBusy]=useState(false),[notice,setNotice]=useState("");
 const inFlight=useRef(false);
 const [editing,setEditing]=useState<string|null>(null),[revisionDirty,setRevisionDirty]=useState(false),[revisionUncertain,setRevisionUncertain]=useState(false);
 const checkpoint=useQuestionCheckpoint({...view.scope,thesis_id:thesisId,branch,question_id:null},{body,source,answer:'',action:'',action_status:'none',reason:'',base_id:'',original:null},snapshot=>{setBody(snapshot.input.body);setSource(snapshot.input.source);setAuthorized(false);setPendingId(snapshot.pending?.id??'');setPendingCreatedMs(snapshot.pending?.created_ms??0);setUncertain(Boolean(snapshot.pending));},storageKind);
 const revisionCheckpoint=useRef<QuestionCheckpoint|null>(null);
 useEffect(()=>{onCheckpoint?.({verifySaved:async()=>{if(body||source)await checkpoint.verifySaved();if(editing){if(!revisionCheckpoint.current)throw Error('修订草稿尚未读取。');await revisionCheckpoint.current.verifySaved();}},discardUncommitted:async()=>{await checkpoint.discardUncommitted();if(editing){if(!revisionCheckpoint.current)throw Error('修订草稿尚未读取。');await revisionCheckpoint.current.discardUncommitted();}if(checkpoint.isCurrent()){setBody('');setSource('');setAuthorized(false);setEditing(null);}}});return()=>onCheckpoint?.(null)},[onCheckpoint,checkpoint,editing,body,source]);
 const sources=researchQuestionSources(view);
 const sourceUnavailable=Boolean(source&&!sources.some(row=>row.fact.id===source));
 const dirty=Boolean(body||source||authorized||pendingId||uncertain||busy||revisionDirty);
 useEffect(()=>{onDraftChange?.(dirty)},[dirty,onDraftChange]);
 useEffect(()=>()=>{onDraftChange?.(false)},[onDraftChange]);
 useEffect(()=>{onUncertainChange?.(uncertain||busy||revisionUncertain)},[uncertain,busy,revisionUncertain,onUncertainChange]);
 useEffect(()=>()=>{onUncertainChange?.(false)},[onUncertainChange]);
 const visible=(view.questions??[]).filter(q=>!query.trim()||[q.body,...(q.revisions??[]).flatMap(v=>[v.body,v.answer,v.action])].some(v=>v.includes(query.trim()))||q.id.includes(query.trim()));
 async function readBack(id:string,createdMs=pendingCreatedMs){
  const response=await request({action:"research_view",selection:{catalog:view.scope.catalog,entity:view.scope.entity,thesis_id:thesisId,branch}});
  if(!checkpoint.isCurrent())throw Error("研究范围已离开，未采用旧回包");
  if(!response.research_view)throw new Error("研究问题读取无回执");
  const scope=response.research_view.scope;
  if(scope.owner!==view.scope.owner||scope.catalog!==view.scope.catalog||scope.entity!==view.scope.entity)throw new Error("研究问题读取范围不匹配；保留草稿等待核对");
  const saved=response.research_view.questions.find(q=>q.id===id);
  if(!saved){onRead(response.research_view);return false;}
  if(saved.body!==body.trim()||saved.source_fact_id!==(source||null)||saved.created_ms!==createdMs||saved.scope.owner!==view.scope.owner||saved.scope.catalog!==view.scope.catalog||saved.scope.entity!==view.scope.entity)throw new Error("同标识问题内容或身份范围不匹配；保留草稿等待核对");
  onRead(response.research_view);return true;
 }
 async function save(){
  if(!checkpoint.ready||readonly||!body.trim()||!authorized||busy||inFlight.current||uncertain||sourceUnavailable)return;
  inFlight.current=true;
  const id=pendingId||crypto.randomUUID().replaceAll("-","");
  const createdMs=pendingCreatedMs||Date.now();
  setPendingId(id);setPendingCreatedMs(createdMs);setBusy(true);setNotice("");
  try{
   const draft={id,scope:view.scope,body:body.trim(),source_fact_id:source||null,created_ms:createdMs};
   await checkpoint.markPending(draft);if(!checkpoint.isCurrent())return;
   const response=await request({action:"research_question_save",draft,authorized:true});
   if(!checkpoint.isCurrent())return;
   const receipt=response.research_question;
   if(!receipt||receipt.id!==id||receipt.body!==body.trim()||receipt.source_fact_id!==(source||null)||receipt.created_ms!==createdMs||receipt.scope.owner!==view.scope.owner||receipt.scope.catalog!==view.scope.catalog||receipt.scope.entity!==view.scope.entity)throw new Error("保存回执不匹配");
   if(!await readBack(id,createdMs))throw new Error("保存后未能读回同一研究问题");
   await checkpoint.clear();if(!checkpoint.isCurrent())return;
   setBody("");setSource("");setAuthorized(false);setPendingId("");setPendingCreatedMs(0);setNotice("");
  }catch(e){if(!checkpoint.isCurrent())return;setUncertain(true);setNotice(`保存状态待核对：${String(e)}。请先读取当前身份记录，勿重新提交。`)}
  finally{inFlight.current=false;if(checkpoint.isCurrent())setBusy(false)}
 }
 async function reconcile(){
  if(readonly||!pendingId||busy||inFlight.current)return;
  inFlight.current=true;setBusy(true);
  try{
   if(await readBack(pendingId)){await checkpoint.clear();if(!checkpoint.isCurrent())return;setBody("");setSource("");setAuthorized(false);setPendingId("");setPendingCreatedMs(0);setNotice("")}
   else {await checkpoint.uncommitted();if(!checkpoint.isCurrent())return;setPendingId("");setPendingCreatedMs(0);setAuthorized(false);setNotice("尚未找到本次问题，请重新核对并确认保存。");}
   setUncertain(false);
  }catch(e){if(!checkpoint.isCurrent())return;setNotice(`仍无法核对：${String(e)}`)}
  finally{inFlight.current=false;if(checkpoint.isCurrent())setBusy(false)}
 }
 const sourceLabel=(fact:ResearchView['facts'][number])=>`${fact.kind==='original'?'原文':'证据'} · ${String(fact.fact.title??fact.fact.canonical_source?.archive??fact.fact.canonical_source?.url??fact.fact.id)}`;
 return <section className="research-questions workspace-form-layout" aria-label="本人研究问题"><h3 tabIndex={-1}>本人研究问题</h3><p>记录待核对的问题，可关联已有原文或证据。问题随当前证券保存在本机。</p>
  <label>筛选已保存问题<input aria-label="筛选研究问题" value={query} disabled={Boolean(editing)} onChange={e=>setQuery(e.target.value)}/></label>
  {visible.length?<ul className="research-question-list">{visible.map(q=>{const fact=researchQuestionSource(q,view);return <li key={q.id}><p className="research-question-body">{q.revisions?.at(-1)?.body??q.body}</p>{q.revisions?.at(-1)&&<><p className="research-question-body">回答：{q.revisions.at(-1)!.answer||"尚未填写"}</p><p className="research-question-body">后续行动：{q.revisions.at(-1)!.action||"无"}{q.revisions.at(-1)!.action_status!=="none"?` · ${q.revisions.at(-1)!.action_status==='completed'?'已完成':'待完成'}`:""}</p></>}<small>{formatWorkspaceTime(q.created_ms,true)} · {fact?(fact.kind==='original'?'关联原文':'关联证据'):q.source_fact_id?'来源待核对':'未关联来源'}</small><details><WorkspaceDisclosureSummary>来源与修订</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["问题标识",q.id],["记录时间",formatWorkspaceTime(q.created_ms)],["来源",fact?sourceLabel(fact):q.source_fact_id?'来源未能定位':'未关联原文或证据']]}/>{fact&&<ResearchDocumentPreview kind={fact.kind} fact={fact.fact}/>}{!readonly&&<WorkspaceFormActions><button type="button" disabled={!checkpoint.ready||dirty||Boolean(editing)} onClick={()=>setEditing(q.id)}>修订问题与回答</button></WorkspaceFormActions>}</details>{Boolean(q.revisions?.length)&&<details><WorkspaceDisclosureSummary>问题修订历史</WorkspaceDisclosureSummary><p className="research-question-body">最初问题：{q.body}</p>{q.revisions!.map((v,i)=><article key={v.id}><h4>第{i+1}次修订 · {formatWorkspaceTime(v.created_ms,true)}</h4><p className="research-question-body">{v.body}</p><p className="research-question-body">回答：{v.answer||"尚未填写"}</p><p className="research-question-body">后续行动：{v.action||"无"} · {v.action_status==='completed'?'已完成':v.action_status==='planned'?'待完成':'无后续行动'}</p><p className="research-question-body">修订原因：{v.reason}</p></article>)}</details>}</li>})}</ul>:<p>{query?'没有匹配的已保存问题。':'尚未保存研究问题。'}</p>}
  {editing&&view.questions.find(q=>q.id===editing)&&<ResearchQuestionRevision key={editing} question={view.questions.find(q=>q.id===editing)!} thesisId={thesisId} branch={branch} readonly={readonly} storageKind={storageKind} onCheckpoint={value=>{revisionCheckpoint.current=value}} request={request} onRead={onRead} onClose={()=>setEditing(null)} onDirty={setRevisionDirty} onUncertain={setRevisionUncertain}/>}
  {!readonly&&!editing&&<div className="research-question-composer"><h4 tabIndex={-1}>记录研究问题</h4><label>写下研究问题<textarea aria-label="研究问题正文" rows={3} maxLength={4096} value={body} disabled={!checkpoint.ready||busy||uncertain} onChange={e=>{setBody(e.target.value);setPendingId("");setPendingCreatedMs(0);setAuthorized(false)}}/></label>
   <label>关联已保存原文或证据<select aria-label="研究问题来源" value={source} disabled={!checkpoint.ready||busy||uncertain} onChange={e=>{setSource(e.target.value);setPendingId("");setPendingCreatedMs(0);setAuthorized(false)}}><option value="">暂不关联</option>{sourceUnavailable&&<option value={source} disabled>原选择待核对</option>}{sources.map(f=><option key={f.fact.id} value={f.fact.id}>{sourceLabel(f)}</option>)}</select></label>
   {sourceUnavailable&&<p role="status">所选来源已不属于当前公司或无法核对，请重新选择。</p>}
   <label><input type="checkbox" aria-label="确认保存研究问题" checked={authorized} disabled={!checkpoint.ready||busy||uncertain} onChange={e=>setAuthorized(e.target.checked)}/>确认这是本人研究问题并保存到当前资料范围</label>
   <WorkspaceFormActions><button type="button" disabled={!checkpoint.ready||busy||uncertain||sourceUnavailable||!authorized||!body.trim()} onClick={()=>void save()}>保存研究问题</button><button type="button" disabled={!checkpoint.ready||busy||uncertain||!dirty} onClick={()=>void checkpoint.clear().then(()=>{if(!checkpoint.isCurrent())return;setBody("");setSource("");setAuthorized(false);setPendingId("");setPendingCreatedMs(0);setNotice("")}).catch(e=>setNotice(String(e)))}>取消研究问题</button>{uncertain&&<button type="button" disabled={busy} onClick={()=>void reconcile()}>核对保存状态</button>}</WorkspaceFormActions>
  </div>}{checkpoint.error&&<p role="status">{checkpoint.error}</p>}{notice&&<p role="status">{notice}</p>}
 </section>;
}
