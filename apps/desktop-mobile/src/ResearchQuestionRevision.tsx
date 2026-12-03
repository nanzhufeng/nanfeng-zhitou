import {useQuestionCheckpoint,type QuestionCheckpoint} from './useQuestionCheckpoint';
import {exact} from './questionDraft';
import {useEffect,useRef,useState} from 'react';
import type {LedgerResponse} from './Ledger';
import type {ResearchView} from './ResearchPanel';
import type {ResearchQuestion} from './ResearchQuestions';
import {WorkspaceFormActions} from './WorkspaceFormActions';
export type QuestionRevision={id:string;scope:ResearchView['scope'];question_id:string;previous_id:string;body:string;answer:string;action:string;action_status:'none'|'planned'|'completed';reason:string;created_ms:number};
const sameScope=(a:ResearchView['scope'],b:ResearchView['scope'])=>a.owner===b.owner&&a.catalog===b.catalog&&a.entity===b.entity;
const equal=(a:QuestionRevision,b:QuestionRevision)=>sameScope(a.scope,b.scope)&&(['id','question_id','previous_id','body','answer','action','action_status','reason','created_ms'] as const).every(k=>a[k]===b[k]);
export function ResearchQuestionRevision({question,thesisId,branch,readonly,request,onRead,onClose,onDirty,onUncertain,storageKind='private',onCheckpoint}:{onCheckpoint?:(checkpoint:QuestionCheckpoint|null)=>void;storageKind?:'private'|'ordinary';question:ResearchQuestion;thesisId:string;branch:string;readonly:boolean;request:(op:Record<string,unknown>)=>Promise<LedgerResponse>;onRead:(v:ResearchView)=>void;onClose:()=>void;onDirty:(v:boolean)=>void;onUncertain:(v:boolean)=>void}){
 const latest=question.revisions?.at(-1),base=useRef(latest?.id??question.id);
 const [body,setBody]=useState(latest?.body??question.body),[answer,setAnswer]=useState(latest?.answer??''),[action,setAction]=useState(latest?.action??''),[status,setStatus]=useState<QuestionRevision['action_status']>(latest?.action_status??'none'),[reason,setReason]=useState(''),[authorized,setAuthorized]=useState(false),[busy,setBusy]=useState(false),[pending,setPending]=useState<QuestionRevision|null>(null),[notice,setNotice]=useState('');
 const inFlight=useRef(false),active=useRef(true);
 const original=useRef({id:question.id,scope:question.scope,body:question.body,source_fact_id:question.source_fact_id,created_ms:question.created_ms});
 const checkpoint=useQuestionCheckpoint({...question.scope,thesis_id:thesisId,branch,question_id:question.id},{body,source:question.source_fact_id??'',answer,action,action_status:status,reason,base_id:base.current,original:original.current},s=>{
  if(!exact(s.input.original,original.current))throw Error('原问题或来源已变化，未恢复修订草稿。');
  base.current=s.input.base_id;setBody(s.input.body);setAnswer(s.input.answer);setAction(s.input.action);setStatus(s.input.action_status as QuestionRevision['action_status']);setReason(s.input.reason);setAuthorized(false);setPending(s.pending as QuestionRevision|null);
 },storageKind);
 useEffect(()=>{active.current=true;return()=>{active.current=false}},[]);
 useEffect(()=>{onDirty(true);return()=>onDirty(false)},[onDirty]);
 useEffect(()=>{onUncertain(Boolean(pending)||busy);return()=>onUncertain(false)},[pending,busy,onUncertain]);
 useEffect(()=>{onCheckpoint?.(checkpoint);return()=>onCheckpoint?.(null)},[onCheckpoint,checkpoint]);
 const blocked=!checkpoint.ready||readonly||busy||Boolean(pending),stale=(latest?.id??question.id)!==base.current;
 async function readBack(draft:QuestionRevision){
  const r=await request({action:'research_view',selection:{catalog:draft.scope.catalog,entity:draft.scope.entity,thesis_id:thesisId,branch}});
  if(!active.current||!checkpoint.isCurrent())throw Error('研究问题已离开，未采用旧回包');
  const view=r.research_view;
  if(!view||!sameScope(view.scope,draft.scope)||!Array.isArray(view.questions))throw Error('读取的研究问题范围不匹配');
  const q=view.questions.find(q=>q.id===draft.question_id);
  if(!q||!sameScope(q.scope,draft.scope)||q.body!==question.body||q.source_fact_id!==question.source_fact_id||q.created_ms!==question.created_ms)throw Error('原问题或来源无法精确核对');
  const saved=q.revisions?.find(v=>v.id===draft.id);
  if(saved&&!equal(saved,draft))throw Error('同标识修订内容不匹配');
  onRead(view);return Boolean(saved);
 }
 async function save(){
  if(blocked||inFlight.current||stale||!authorized||!body.trim()||!reason.trim()||Boolean(action.trim())!==(status!=='none'))return;
  inFlight.current=true;setBusy(true);setNotice('');
  const draft:QuestionRevision={id:crypto.randomUUID().replaceAll('-',''),scope:question.scope,question_id:question.id,previous_id:base.current,body:body.trim(),answer:answer.trim(),action:action.trim(),action_status:status,reason:reason.trim(),created_ms:Date.now()};
  setPending(draft);
  try{await checkpoint.markPending(draft);if(!active.current||!checkpoint.isCurrent())return;const r=await request({action:'research_question_revision_save',draft,authorized:true});if(!active.current||!checkpoint.isCurrent())return;if(!r.research_question_revision||!equal(r.research_question_revision,draft))throw Error('修订保存回执不匹配');if(!await readBack(draft))throw Error('未读回同一修订');await checkpoint.clear();if(!active.current||!checkpoint.isCurrent())return;setPending(null);onClose();}
  catch(e){if(active.current)setNotice(`修订保存状态待核对：${String(e)}。请先核对原记录。`)}
  finally{inFlight.current=false;if(active.current)setBusy(false)}
 }
 async function reconcile(){
  if(readonly||busy||inFlight.current||!pending)return;inFlight.current=true;setBusy(true);
  try{const found=await readBack(pending);if(found)await checkpoint.clear();else await checkpoint.uncommitted();if(!active.current||!checkpoint.isCurrent())return;setPending(null);setAuthorized(false);if(found)onClose();else setNotice('尚未找到本次修订；请核对当前版本并重新确认。');}
  catch(e){if(active.current)setNotice(`仍无法核对：${String(e)}`)}finally{inFlight.current=false;if(active.current)setBusy(false)}
 }
 return <section aria-label="研究问题修订" className="research-question-composer workspace-form-layout"><h4>修订问题与回答</h4>
  <label>问题<textarea aria-label="修订研究问题" value={body} maxLength={4096} disabled={blocked} onChange={e=>{setBody(e.target.value);setAuthorized(false)}}/></label>
  <label>回答<textarea aria-label="研究问题回答" value={answer} maxLength={4096} disabled={blocked} onChange={e=>{setAnswer(e.target.value);setAuthorized(false)}}/></label>
  <label>后续行动<textarea aria-label="研究问题行动" value={action} maxLength={4096} disabled={blocked} onChange={e=>{setAction(e.target.value);setStatus(e.target.value.trim()?'planned':'none');setAuthorized(false)}}/></label>
  <label>行动状态<select aria-label="研究问题行动状态" value={status} disabled={blocked} onChange={e=>{setStatus(e.target.value as QuestionRevision['action_status']);setAuthorized(false)}}><option value="none">无后续行动</option><option value="planned">待完成</option><option value="completed">已完成</option></select></label>
  <label>本次修订原因<textarea aria-label="研究问题修订原因" value={reason} maxLength={4096} disabled={blocked} onChange={e=>{setReason(e.target.value);setAuthorized(false)}}/></label>
  {stale&&<p role="status">问题已有更新版本，请取消本次编辑后重新读取最新版本。</p>}
  <label><input type="checkbox" aria-label="确认研究问题修订" checked={authorized} disabled={blocked||stale} onChange={e=>setAuthorized(e.target.checked)}/>确认保存此版问题、回答与行动</label>
  <WorkspaceFormActions><button type="button" onClick={()=>void save()} disabled={blocked||stale||!authorized||!body.trim()||!reason.trim()||Boolean(action.trim())!==(status!=='none')}>保存问题修订</button><button type="button" disabled={blocked} onClick={()=>void checkpoint.clear().then(()=>{if(active.current&&checkpoint.isCurrent())onClose()}).catch(e=>setNotice(String(e)))}>取消问题修订</button>{pending&&<button type="button" disabled={busy||readonly} onClick={()=>void reconcile()}>核对问题修订</button>}</WorkspaceFormActions>
  {checkpoint.error&&<p role="status">{checkpoint.error}</p>}{notice&&<p role="status">{notice}</p>}
 </section>;
}
