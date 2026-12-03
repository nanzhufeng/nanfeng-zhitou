import {useContext,useEffect,useRef,useState} from 'react';
import {PrivateDraftContext} from './PrivateCandidateCheckpoint';
import {OrdinaryResearchDraftContext} from './OrdinaryResearchDraft';
import {exact,validateQuestionSnapshot,type QuestionInput,type QuestionScope,type QuestionSnapshot,type QuestionReceipt} from './questionDraft';
export type QuestionCheckpoint={verifySaved:()=>Promise<void>;discardUncommitted:()=>Promise<void>};
export function useQuestionCheckpoint(scope:QuestionScope,input:QuestionInput,restore:(s:QuestionSnapshot)=>void,kind:'private'|'ordinary'){
 const privateClient=useContext(PrivateDraftContext),ordinary=useContext(OrdinaryResearchDraftContext),client=kind==='ordinary'?ordinary:privateClient;
 const key=JSON.stringify([client?.scope,scope]),inputKey=JSON.stringify(input),latest=useRef({key,input,restore,client});latest.current={key,input,restore,client};
 const alive=useRef(true),epoch=useRef(0),revision=useRef(0),pending=useRef<Record<string,any>|null>(null),queue=useRef(Promise.resolve()),last=useRef(''),suppressed=useRef(''),loaded=useRef(''),failed=useRef(false);
 const [state,setState]=useState({key,ready:!client,error:''});
 const current=(generation:number)=>epoch.current===generation&&latest.current.key===key;
 function check(r:QuestionReceipt){if(!r||!exact(r.scope,scope)||!Number.isSafeInteger(r.revision)||r.revision<0)throw Error('问题草稿回执范围或版本不匹配。');validateQuestionSnapshot(r.snapshot,scope);return r;}
 useEffect(()=>{
  alive.current=true;const generation=++epoch.current;loaded.current='';failed.current=false;revision.current=0;pending.current=null;last.current='';suppressed.current='';queue.current=Promise.resolve();setState({key,ready:!client,error:''});
  if(client)void(async()=>{if(!client.questionRequest)throw Error('问题草稿恢复入口不可用。');const r=check(await client.questionRequest({action:'read_question',scope}));if(!current(generation))return;revision.current=r.revision;last.current=JSON.stringify(r.snapshot);pending.current=r.snapshot?.pending??null;if(r.snapshot)latest.current.restore(structuredClone(r.snapshot));loaded.current=key;setState({key,ready:true,error:''});})().catch(e=>{if(current(generation))setState({key,ready:false,error:`问题草稿未能读取：${String(e)}`});});
  return()=>{alive.current=false;epoch.current++};
 },[key]);
 async function persist(snapshot:QuestionSnapshot|null){
  if(!client)return;const generation=epoch.current;
  const task=queue.current.then(async()=>{if(!current(generation)||loaded.current!==key)throw Error('问题草稿范围或保存状态未核实。');
   if(failed.current){const recovered=check(await client.questionRequest!({action:'read_question',scope}));if(!current(generation)||recovered.revision<revision.current||!([last.current,JSON.stringify(snapshot),JSON.stringify({version:1,input:latest.current.input,pending:pending.current})].includes(JSON.stringify(recovered.snapshot))))throw Error('问题草稿内容已变化，未清除原记录。');revision.current=recovered.revision;last.current=JSON.stringify(recovered.snapshot);failed.current=false;}
   const r=check(await client.questionRequest!({action:'save_question',scope,expected_revision:revision.current,snapshot}));if(!current(generation))throw Error('问题草稿回包已过期。');if(r.revision<=revision.current||kind==='private'&&r.revision!==revision.current+1||!exact(r.snapshot,snapshot))throw Error('问题草稿保存回执不匹配。');revision.current=r.revision;last.current=JSON.stringify(snapshot);setState({key,ready:true,error:''});}).catch(e=>{if(current(generation)){failed.current=true;setState({key,ready:false,error:`问题草稿尚未保存：${String(e)}`});}throw e;});queue.current=task.catch(()=>{});await task;
 }
 useEffect(()=>{
  if(!client||!state.ready||state.key!==key||loaded.current!==key||suppressed.current===inputKey)return;
  const snapshot:QuestionSnapshot|null=input.body||input.source||input.original||pending.current?{version:1,input:structuredClone(input),pending:pending.current}:null;
  if(JSON.stringify(snapshot)===last.current)return;
  void persist(snapshot).catch(()=>{});
 },[inputKey,state.ready,state.key,key]);
 return {ready:!client||state.ready&&state.key===key,error:state.key===key?state.error:'',isCurrent:()=>alive.current&&latest.current.key===key&&(!client||loaded.current===key),
  verifySaved:async()=>{if(!client||loaded.current!==key||pending.current)throw Error('问题草稿尚未核实，未切换。');const generation=epoch.current,savedInput=structuredClone(latest.current.input);await queue.current;if(!current(generation)||failed.current||pending.current||!exact(savedInput,latest.current.input))throw Error('问题草稿正在变化，未切换。');const r=check(await client.questionRequest!({action:'read_question',scope}));if(!current(generation)||r.revision!==revision.current||JSON.stringify(r.snapshot)!==last.current||!exact(savedInput,latest.current.input))throw Error('问题草稿未精确读回，未切换。');},
  discardUncommitted:async()=>{if(pending.current||client&&(!state.ready||loaded.current!==key))throw Error('问题保存状态待核对，未丢弃。');await persist(null);pending.current=null;suppressed.current=JSON.stringify(latest.current.input);},
  markPending:async(p:Record<string,any>)=>{if(client&&(!state.ready||loaded.current!==key))throw Error('问题草稿尚未读取。');pending.current=structuredClone(p);await persist({version:1,input:structuredClone(latest.current.input),pending:pending.current});},
  clear:async()=>{await persist(null);pending.current=null;suppressed.current=JSON.stringify(latest.current.input);},
  uncommitted:async()=>{await persist({version:1,input:structuredClone(latest.current.input),pending:null});pending.current=null;},
 };
}
