import {createContext,useContext,useEffect,useRef,useState} from 'react';
import {PrivateDraftContext,type DraftRef,type DraftScope} from './PrivateCandidateCheckpoint';
export const PrivateResearchResumeActiveContext=createContext(false);
const id=(value:unknown):value is string=>typeof value==='string'&&/^[0-9a-f]{32}$/.test(value);
function valid(ref:DraftRef,owner:string){
 const s=ref?.scope;
 return s&&s.owner===owner&&[s.owner,s.catalog,s.entity,s.thesis_id].every(id)&&typeof s.branch==='string'&&s.branch.trim()===s.branch&&s.branch.length>0&&new TextEncoder().encode(s.branch).length<=64&&!s.branch.includes('\0')&&Number.isSafeInteger(ref.revision)&&ref.revision>0&&typeof ref.title==='string'&&new TextEncoder().encode(ref.title).length<=32768&&typeof ref.pending==='boolean';
}
export function usePrivateResearchResume({active,untouched,directoryKey,knownScope,onResume}:{active:boolean;untouched:boolean;directoryKey:string;knownScope:(scope:DraftScope)=>boolean;onResume:(scope:DraftScope)=>void}){
 const client=useContext(PrivateDraftContext),latest=useRef({client,active,untouched,knownScope,onResume});latest.current={client,active,untouched,knownScope,onResume};
 const [state,setState]=useState<{session?:string;owner?:string;refs:DraftRef[];notice:string}>({refs:[],notice:''});
 const generation=useRef(0),session=client?.scope,owner=client?.owner;
 const handled=useRef('');
 useEffect(()=>{
  const current=++generation.current;setState({refs:[],notice:''});
  if(!active||!client?.list||!id(owner))return;
  let alive=true;
  void client.list().then(refs=>{
   if(!alive||generation.current!==current||latest.current.client?.scope!==session||!latest.current.active)return;
   if(!Array.isArray(refs)||refs.length>64||refs.some(ref=>!valid(ref,owner)))throw Error('未提交研究索引身份或格式不匹配。');
   const keys=refs.map(ref=>JSON.stringify(ref.scope));if(new Set(keys).size!==keys.length)throw Error('未提交研究索引包含重复范围。');
   setState({session,owner,refs,notice:''});
  }).catch(error=>{if(alive&&generation.current===current&&latest.current.client?.scope===session)setState({session,owner,refs:[],notice:`未提交研究索引未核实：${String(error)}；保留当前选择。`});});
  return()=>{alive=false};
 },[active,session,owner]);
 const visible=active&&state.session===session&&state.owner===owner&&id(owner);
 const refs=visible?state.refs.filter(ref=>knownScope(ref.scope)):[];
 useEffect(()=>{
  if(!visible||!untouched||state.refs.length!==1||refs.length!==1)return;
  const key=`${session}:${owner}:${JSON.stringify(refs[0].scope)}`;if(handled.current===key)return;handled.current=key;latest.current.onResume(refs[0].scope);
 },[visible,untouched,directoryKey,state,session,owner]);
 return {refs,notice:!visible?'':state.notice||(state.refs.length!==refs.length?'部分未提交研究的证券身份尚未核对，暂不替换当前任务。':refs.length>1?'存在多个未提交研究；请选择证券后在已有研究中继续。':refs.length===1?'发现一个未提交研究；正文以原加密检查点为准，确认和预览不会恢复。':'')};
}
