import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceListEmpty} from './WorkspaceListLayout';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {AiStageCandidate} from './AiStageCandidate';
import {useMobileBack} from './mobileBack';
import {useEffect,useRef,useState} from 'react';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {aiTaskStateNames} from './aiTaskStateNames';
import {researchTime} from './researchPresentation';
import type {LedgerResponse} from './Ledger';
import type {AiView} from './AiPanel';
import './ai-task-records.css';
const roles:Record<string,string>={background_evidence:'资料处理',preliminary:'初步分析',core_judgment:'核心判断',independent_review:'独立复核',extreme_review:'极致审阅',evidence_only:'证据整理'};
/** Shared read-only presentation; each caller supplies its original domain reader and scope. */
export function AiTaskRecords({owner,scope,request,ordinaryNamespace,active=true,workbench=false,expectedScope,backPriority=45}:{owner?:string;scope:string;ordinaryNamespace?:string;active?:boolean;workbench?:boolean;expectedScope?:{owner:string;catalog:string;entity:string};backPriority?:number;request:(operation:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const readKey=JSON.stringify([owner??null,scope,ordinaryNamespace??null,expectedScope??null]);
 const [loaded,setLoaded]=useState<{key:string;value:AiView}|null>(null),[selected,setSelected]=useState(''),[busy,setBusy]=useState(false),[error,setError]=useState('');
 const view=loaded?.key===readKey?loaded.value:null;
 const root=useRef<HTMLElement|null>(null);
 const sequence=useRef(0),current=useRef(scope),alive=useRef(true),requestRef=useRef(request),origin=useRef<{focus:HTMLElement;scroll:number}|null>(null);current.current=readKey;requestRef.current=request;
 useEffect(()=>{alive.current=true;sequence.current++;setLoaded(null);setSelected('');setBusy(false);setError('');return()=>{alive.current=false;sequence.current++}},[readKey]);
 useEffect(()=>{if(ordinaryNamespace&&active)void read();},[readKey,active]);
 async function read(){if(!active||busy||(!owner&&!ordinaryNamespace))return;const ticket=++sequence.current,issued=readKey;setBusy(true);setError('');try{
  const receipt=await requestRef.current({action:'ai_view'}) as LedgerResponse&{ordinary_ai_namespace?:string;ordinary_ai_scopes?:{owner:string;catalog:string;entity:string}[]};
  const result=receipt.ai_view;
  if(!alive.current||ticket!==sequence.current||current.current!==issued)return;
  if(!result||!Array.isArray(result.tasks)||!Array.isArray(result.facts))throw Error('AI任务回执缺失，不能当作没有记录。');
  const scopes=receipt.ordinary_ai_scopes;
  if(ordinaryNamespace&&(receipt.ordinary_ai_namespace!==ordinaryNamespace||!Array.isArray(scopes)||scopes.some(s=>!s||![s.owner,s.catalog,s.entity].every(value=>typeof value==='string'&&/^[0-9a-f]{32}$/.test(value)))||new Set(scopes.map(s=>s.owner)).size>1))throw Error('普通AI任务范围无法核实，原记录未替换。');
  if(expectedScope&&(!Array.isArray(scopes)||scopes.length!==1||!scopes.every(s=>s.owner===expectedScope.owner&&s.catalog===expectedScope.catalog&&s.entity===expectedScope.entity)))throw Error('分析记录与当前证券不匹配，原记录未替换。');
  const ids=new Set<string>();
  for(const record of result.tasks){const task=record?.task;if(!task||(ordinaryNamespace?!scopes?.some(s=>s.owner===task.scope?.owner&&s.catalog===task.scope?.catalog&&s.entity===task.scope?.entity)||task.privacy?.allow_private!==false:task.scope?.owner!==owner)||typeof task.scope.catalog!=='string'||typeof task.scope.entity!=='string'||typeof task.id!=='string'||! /^[0-9a-f]{32}$/.test(task.id)||ids.has(task.id)||typeof task.purpose!=='string'||!Number.isSafeInteger(task.created_ms)||task.created_ms<0||!Array.isArray(record.stages)||record.stages.some((stage:any)=>!stage||typeof stage.stage_id!=='string'||typeof stage.role!=='string'||!Array.isArray(stage.attempts)||!stage.provider)||typeof record.state!=='string'||typeof record.known_cost!=='string'||!Array.isArray(record.unknown_cost_attempts))throw Error('AI任务身份或记录字段无法核实，原记录未替换。');ids.add(task.id);}
  setLoaded({key:readKey,value:{tasks:result.tasks,facts:[]}});if(selected&&!ids.has(selected))setSelected('');
 }catch(value){if(alive.current&&ticket===sequence.current&&current.current===issued)setError(value instanceof Error?value.message:String(value));}finally{if(alive.current&&ticket===sequence.current&&current.current===issued)setBusy(false)}}
 const record=view?.tasks.find(item=>item.task.id===selected);
 function back(){setSelected('');requestAnimationFrame(()=>{const previous=origin.current,main=root.current?.closest<HTMLElement>('.investment-main');if(main&&previous)main.scrollTop=previous.scroll;if(previous?.focus.isConnected)previous.focus.focus({preventScroll:true});});}
 useMobileBack(active&&!!record,back,backPriority,()=>Boolean(root.current&&!root.current.closest('details:not([open]), [hidden]')));
 const Root=ordinaryNamespace?'section':'details';
 return <Root ref={element=>{root.current=element}} className={`ai-task-records workspace-form-layout${ordinaryNamespace?' ordinary-ai-records':''}`} aria-label={ordinaryNamespace?'普通研究AI任务记录':undefined}>
  {!ordinaryNamespace&&<><WorkspaceDisclosureSummary>当前身份历史任务</WorkspaceDisclosureSummary><p>只读取当前身份原已保存任务，不执行、重试或发送请求。历史状态不代表当前服务可用；它与普通资料记录分别保留。</p></>}
  {ordinaryNamespace&&!workbench&&<p className="ordinary-ai-records-note">研究任务的模型阶段、结果与费用记录。历史记录不代表当前服务可用。</p>}
  {workbench?<header className="background-task-toolbar" hidden={!!record}>
   <h2>任务历史</h2>
   <div className="background-task-actions"><button type="button" className="background-task-icon" aria-label="刷新 AI 任务记录" title="刷新 AI 任务记录" disabled={!active||busy} onClick={()=>void read()}><WorkspaceIcon name="sync"/></button></div>
  </header>:<WorkspaceFormActions><button type="button" disabled={!active||busy||(!owner&&!ordinaryNamespace)} onClick={()=>void read()}>{busy?'正在读取历史任务…':ordinaryNamespace?'读取任务记录':'读取当前身份任务'}</button></WorkspaceFormActions>}
  {workbench&&!view&&!error&&<WorkspaceListEmpty className="background-task-empty" icon="note"><p>正在读取任务记录…</p></WorkspaceListEmpty>}
  {error&&<p role="alert">{error}{view?' 下方保留上次成功读取的记录。':''}</p>}
  {view&&<div hidden={!!record} className="ai-task-record-list" aria-label={ordinaryNamespace?'普通研究AI任务列表':'当前身份AI任务列表'}>{view.tasks.length===0?workbench?<WorkspaceListEmpty className="background-task-empty" icon="note"><p>暂无 AI 任务记录</p></WorkspaceListEmpty>:<p role="status">{ordinaryNamespace?'当前普通资料没有已保存的AI任务。':'当前身份没有已保存的AI任务。'}</p>:view.tasks.map(item=><button key={item.task.id} type="button" disabled={busy} onClick={event=>{origin.current={focus:event.currentTarget,scroll:root.current?.closest<HTMLElement>('.investment-main')?.scrollTop??0};setSelected(item.task.id)}}><strong>{item.task.purpose}</strong><span>{aiTaskStateNames[item.state]??'状态未识别'}</span><small>{researchTime(item.task.created_ms)}</small>{workbench&&<WorkspaceIcon name="arrow"/>}</button>)}</div>}
  {record&&<section aria-label={ordinaryNamespace?'普通研究AI任务详情':'当前身份AI任务详情'}><div className="ai-task-summary"><WorkspaceSectionHeading title={record.task.purpose} onBack={back} backLabel="返回历史任务"/>
   <WorkspaceRecordFields rows={[["任务状态",aiTaskStateNames[record.state]??'状态未识别'],["建立时间",researchTime(record.task.created_ms)],["已记录费用",`${record.known_cost} USD`],["费用完整性",record.unknown_cost_attempts.length?'仍有费用待核对':'无未核对费用记录'],["费用口径",record.estimated_cost_included===true?'含估算费用':record.estimated_cost_included===false?'未含估算，不含未知费用':'未提供'],["任务范围",record.task.privacy?.local_only?'本地任务':'含外部服务配置'],["正式发布",'须另行本人确认，不由本页发布']]}/>
   </div><div className="ai-task-stage-records">{record.stages.map((stage:any)=><article key={stage.stage_id}><h4>{roles[stage.role]??'模型职责'}</h4><p>配置模型：{stage.provider?.model_id??'未提供'}</p><p>尝试记录 {stage.attempts?.length??'未提供'}；{stage.completed?'已有阶段结果，仍需核对候选':'尚无阶段完成记录'}</p><AiStageCandidate key={`${scope}:${record.task.id}:${stage.stage_id}:${stage.completed?.id??'pending'}`} report={record} stage={stage} backPriority={backPriority+10} active={active}/></article>)}</div>
   <details className="ai-task-provenance"><WorkspaceDisclosureSummary>任务标识与来源指纹</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["任务标识",record.task.id],["资料目录",record.task.scope.catalog],["证券标识",record.task.scope.entity],["输入指纹",record.input_fingerprint],["来源指纹",record.task.source_fingerprint]]}/></details>
  </section>}
 </Root>;
}
