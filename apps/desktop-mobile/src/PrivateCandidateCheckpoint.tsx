import {createContext,useContext,useEffect,useRef,useState} from 'react';
import type {CandidateInput} from './researchCandidateDraft';
import {OrdinaryResearchDraftContext} from './OrdinaryResearchDraft';
export type DraftScope={owner:string;catalog:string;entity:string;thesis_id:string;branch:string};
export type DraftSnapshot={version:1;input:CandidateInput;pending_fact:Record<string,any>|null};
export type DraftReceipt={scope:DraftScope;revision:number;snapshot:DraftSnapshot|null};
export type CandidateCheckpoint={markPending:(fact:Record<string,any>,reviewedInput?:CandidateInput)=>Promise<void>;clearConfirmed:()=>Promise<void>;clearUncommitted?:()=>Promise<void>;verifySaved?:()=>Promise<void>;discardUncommitted?:()=>Promise<void>};
export type DraftRef={scope:DraftScope;revision:number;title:string;pending:boolean};
export type PrivateDraftClient={scope:string;owner?:string;list?:()=>Promise<DraftRef[]>;request:(operation:Record<string,unknown>)=>Promise<DraftReceipt>;questionRequest?:(operation:Record<string,unknown>)=>Promise<import('./questionDraft').QuestionReceipt>;valuationRequest?:(operation:Record<string,unknown>)=>Promise<import('./PrivateValuationCheckpoint').ValuationDraftReceipt>;economicRequest?:(operation:Record<string,unknown>)=>Promise<import('./EconomicPendingCheckpoint').EconomicPendingReceipt>};
export const PrivateDraftContext=createContext<PrivateDraftClient|null>(null);
const exact=(a:unknown,b:unknown):boolean=>{if(a===b)return true;if(!a||!b||typeof a!=='object'||typeof b!=='object'||Array.isArray(a)!==Array.isArray(b))return false;const ak=Object.keys(a),bk=Object.keys(b);return ak.length===bk.length&&ak.every(k=>Object.hasOwn(b,k)&&exact((a as any)[k],(b as any)[k]));};
const hasInput=(input:CandidateInput)=>input.links.length>0||Object.entries(input).some(([k,v])=>k!=='links'&&Boolean(v));
export function usePrivateCandidateCheckpoint(scope:DraftScope,input:CandidateInput,restore:(input:CandidateInput)=>void,onPending:(fact:Record<string,any>)=>void,storageKind:'private'|'ordinary'='private'){
 const privateClient=useContext(PrivateDraftContext),ordinaryClient=useContext(OrdinaryResearchDraftContext),inheritedClient=storageKind==='ordinary'?ordinaryClient:privateClient,scopeKey=JSON.stringify(scope);
 const storageLabel=storageKind==='ordinary'?'本机普通研究':'当前身份加密库';
 const validScope=[scope.owner,scope.catalog,scope.entity,scope.thesis_id].every(v=>/^[0-9a-f]{32}$/.test(v))&&Boolean(scope.branch.trim());
 const client=validScope?inheritedClient:null,latest=useRef({client,input,restore,onPending,scopeKey});latest.current={client,input,restore,onPending,scopeKey};
 const [state,setState]=useState({ready:!client,notice:''});const revision=useRef(0),pending=useRef<Record<string,any>|null>(null),last=useRef(''),queue=useRef(Promise.resolve()),active=useRef(false);
 const session=client?.scope,epoch=useRef(0),loaded=useRef<string|null>(null),failure=useRef<{generation:number;error:unknown}|null>(null),[retry,setRetry]=useState(0);
 const loadKey=`${session}:${scopeKey}`;
 async function refreshFailedOrdinary(target:DraftSnapshot|null){
  if(storageKind!=='ordinary'||!client||failure.current?.generation!==epoch.current)return;
  const generation=epoch.current,issued=session,key=scopeKey,priorRevision=revision.current,priorSnapshot=last.current;
  const result=await client.request({action:'read',scope});
  if(!active.current||epoch.current!==generation||latest.current.client?.scope!==issued||latest.current.scopeKey!==key)throw Error('普通草稿范围已变化，未恢复旧核对。');
  if(!exact(result.scope,scope)||!Number.isSafeInteger(result.revision)||result.revision<priorRevision||!(result.revision===priorRevision?exact(result.snapshot,JSON.parse(priorSnapshot)):exact(result.snapshot,target)||exact(result.snapshot,{version:1,input:latest.current.input,pending_fact:pending.current})))throw Error('普通草稿版本或正文已变化，保留原记录，未清除未决状态。');
  revision.current=result.revision;last.current=JSON.stringify(result.snapshot);failure.current=null;
 }
 async function persist(snapshot:DraftSnapshot|null){
  if(!client)return;const issued=session,key=scopeKey,generation=epoch.current;
  const current=()=>active.current&&epoch.current===generation&&latest.current.client?.scope===issued&&latest.current.scopeKey===key;
  const task=queue.current.then(async()=>{
   if(!current())throw Error('草稿身份或研究范围已变化，未保存旧输入。');
   if(failure.current?.generation===generation)throw failure.current.error;
   const result=await latest.current.client!.request({action:'save',scope,expected_revision:revision.current,snapshot});
   if(!current())throw Error('草稿回包身份或研究范围已变化，未采用。');
   if(!exact(result.scope,scope)||!Number.isSafeInteger(result.revision)||(storageKind==='ordinary'?result.revision<=revision.current:result.revision!==revision.current+1)||!exact(result.snapshot,snapshot))throw Error('草稿保存回执不匹配，请重新读取核对。');
   revision.current=result.revision;last.current=JSON.stringify(snapshot);
   const desired=hasInput(latest.current.input)||pending.current?{version:1,input:latest.current.input,pending_fact:pending.current}:null;
   setState({ready:true,notice:exact(snapshot,desired)?snapshot?storageKind==='ordinary'?'草稿已保存在本机，继续编辑后请重新核对和确认。':`未提交草稿已保存在${storageLabel}；确认和预览令牌不会恢复。`:'本次研究保存已核对，旧草稿检查点已清除。':`正在保存较新的${storageLabel}编辑检查点…`});
  }).catch(error=>{if(current())failure.current={generation,error};throw error;});queue.current=task.catch(()=>{});return task;
 }
 useEffect(()=>{
  const generation=++epoch.current;loaded.current=null;failure.current=null;active.current=true;pending.current=null;last.current='';revision.current=0;
  if(!client){setState({ready:true,notice:''});return()=>{active.current=false};}
  setState({ready:false,notice:`正在读取${storageLabel}编辑检查点…`});
  const issued=client.scope;
  void client.request({action:'read',scope}).then(result=>{
   if(!active.current||epoch.current!==generation||latest.current.scopeKey!==scopeKey||latest.current.client?.scope!==issued)return;
   if(!exact(result.scope,scope)||!Number.isSafeInteger(result.revision)||result.revision<0)throw Error('草稿读取范围或版本不匹配。');
   revision.current=result.revision;last.current=JSON.stringify(result.snapshot);
   if(result.snapshot){
    if(result.snapshot.version!==1)throw Error('草稿版本不受支持，未回填。');pending.current=result.snapshot.pending_fact;
    if(storageKind==='private'){latest.current.restore(structuredClone(result.snapshot.input));if(pending.current)latest.current.onPending(structuredClone(pending.current));}
    else{if(pending.current)latest.current.onPending(structuredClone(pending.current));if(!hasInput(latest.current.input)||exact(latest.current.input,result.snapshot.input))latest.current.restore(structuredClone(result.snapshot.input));}
   }
   loaded.current=loadKey;setState({ready:true,notice:result.snapshot?.pending_fact?'已恢复上次未决标识；须先核对原记录，未重发保存或AI调用。':result.snapshot?'已恢复未提交草稿；引用与正式发布仍需重新核对。':''});
  }).catch(error=>{if(active.current&&epoch.current===generation&&latest.current.scopeKey===scopeKey&&latest.current.client?.scope===issued)setState({ready:false,notice:`编辑检查点未核实：${String(error)}；未覆盖旧草稿。`});});
  return()=>{active.current=false};
 },[session,scopeKey,retry]);
 useEffect(()=>{
  if(!client||!state.ready||loaded.current!==loadKey)return;const snapshot=hasInput(input)||pending.current?{version:1 as const,input:structuredClone(input),pending_fact:pending.current}:null;
  if(JSON.stringify(snapshot)===last.current)return;
  // Each edit is queued immediately; the UI reports durability only after its receipt.
  setState(current=>({...current,notice:`正在保存${storageLabel}编辑检查点…`}));
  const generation=epoch.current;
  void persist(snapshot).catch(error=>{if(active.current&&epoch.current===generation&&latest.current.scopeKey===scopeKey&&latest.current.client?.scope===session)setState({ready:false,notice:`草稿尚未核实保存：${String(error)}；业务保存不会自动重发。`});});
 },[input,state.ready,session,scopeKey]);
 const checkpoint:CandidateCheckpoint={
  verifySaved:async()=>{
   if(storageKind!=='ordinary'||!client||!state.ready||loaded.current!==loadKey||pending.current)throw Error('普通候选检查点或保存结果尚未核实，未切换。');
   const generation=epoch.current,key=scopeKey,issued=session,savedInput=structuredClone(latest.current.input);
   const target=hasInput(savedInput)?{version:1,input:savedInput,pending_fact:null}:null;
   await queue.current;
   const current=()=>active.current&&epoch.current===generation&&latest.current.scopeKey===key&&latest.current.client?.scope===issued&&exact(latest.current.input,savedInput)&&!pending.current&&!failure.current;
   if(!current())throw Error('普通候选输入或范围已变化，未切换。');
   const receipt=await client.request({action:'read',scope});
   if(!current()||!exact(receipt.scope,scope)||receipt.revision!==revision.current||!exact(receipt.snapshot,target)||!last.current||!exact(JSON.parse(last.current),target))throw Error('普通候选未精确读回，未切换。');
  },
  markPending:async(fact,reviewedInput)=>{if(client&&(!state.ready||loaded.current!==loadKey))throw Error('编辑检查点仍在读取，未发送研究保存。');if(reviewedInput&&storageKind!=='ordinary')throw Error('私人草稿不接收普通JSON输入。');pending.current=structuredClone(fact);const savedInput=structuredClone(reviewedInput??latest.current.input);if(reviewedInput)latest.current.restore(savedInput);await persist({version:1,input:savedInput,pending_fact:pending.current});},
  clearConfirmed:async()=>{const generation=epoch.current,key=scopeKey,issued=session;await refreshFailedOrdinary(null);await persist(null);if(!active.current||epoch.current!==generation||latest.current.scopeKey!==key||latest.current.client?.scope!==issued)throw Error('研究范围已变化，未清除新范围的检查点。');pending.current=null;setState({ready:true,notice:'本次研究保存已核对，旧草稿检查点已清除。'});},
  clearUncommitted:async()=>{const target={version:1 as const,input:structuredClone(latest.current.input),pending_fact:null};await refreshFailedOrdinary(target);const previous=pending.current;pending.current=null;try{await persist(target);}catch(error){pending.current=previous;throw error;}},
 };
 return {...state,ready:!client||state.ready&&loaded.current===loadKey,checkpoint,retry:()=>setRetry(v=>v+1),discard:async()=>{if(pending.current)throw Error('候选保存状态待核对，请先读取原标识。');if(client&&(!state.ready||loaded.current!==loadKey))throw Error('候选草稿尚未核实，未丢弃。');await checkpoint.clearConfirmed();}};
}
