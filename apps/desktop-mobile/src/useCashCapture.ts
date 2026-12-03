import {readOrdinaryOverview} from './ordinaryOverviewTransport';
import {useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {ordinaryOverviewKey,checkedOrdinaryOverview,type OrdinaryOverviewData} from './ordinaryOverviewRead';
import {buildCashCapture,checkedCashCapture,checkedCashFields,emptyCashCapture,sameCashCapture,type CashCaptureDraft,type CashCaptureFields} from './cashCapture';
type Stage='edit'|'preview'|'unknown'|'saved'|'restoring';
type State={key:string;fields:CashCaptureFields;draft:CashCaptureDraft|null;stage:Stage;resume:'preview'|'unknown'|'saved';id:string;confirmed:boolean;message:string};
const checkpoint=(key:string)=>'nanfeng.cash-capture.v1:'+key;
function fresh(key:string):State{return {key,fields:emptyCashCapture(),draft:null,stage:'edit',resume:'preview',id:'',confirmed:false,message:''};}
function load(key:string):State{
 try{const raw=localStorage.getItem(checkpoint(key));if(!raw||raw.length>32768)return fresh(key);const v=JSON.parse(raw);
  if(v.version!==1||!checkedCashFields(v.fields)||!['edit','preview','unknown','saved'].includes(v.stage)||typeof v.confirmed!=='boolean'||typeof v.id!=='string'||v.stage!=='edit'&&!/^[a-f0-9]{32}$/.test(v.id))return {...fresh(key),message:'本机财报输入恢复点无法核对，请核对原文后继续。'};
  return {...fresh(key),fields:v.fields,stage:v.stage==='edit'?'edit':'restoring',resume:v.stage==='edit'?'preview':v.stage,id:v.id,confirmed:v.confirmed};
 }catch{return {...fresh(key),message:'本机财报输入恢复点暂不可读取。'};}
}
export function useCashCapture(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,active:boolean,onSaved:()=>void){
 const key=ordinaryOverviewKey(namespace,entry),[state,setState]=useState<State>(()=>load(key)),[working,setWorking]=useState(new Set<string>()),pending=useRef(new Set<string>()),alive=useRef(true),current=useRef({key,active});current.current={key,active};
 const value=state.key===key?state:load(key),busy=working.has(key);
 useEffect(()=>{alive.current=true;return()=>{alive.current=false}},[]);
 function commit(next:State){let retained=true;try{localStorage.setItem(checkpoint(next.key),JSON.stringify({version:1,fields:next.fields,stage:next.stage==='restoring'?next.resume:next.stage,id:next.draft?.id??next.id,confirmed:next.confirmed}));}catch{retained=false;next={...next,message:next.stage==='saved'?'保存结果已核对，但本机恢复点未能更新。':'本机恢复点未能更新，请保留当前输入与待核对记录。'};}
  if(alive.current&&current.current.key===next.key)setState(next);return retained;
 }
 function begin(){if(pending.current.has(key)||!active)return false;pending.current.add(key);setWorking(new Set(pending.current));return true;}
 function end(){pending.current.delete(key);if(alive.current)setWorking(new Set(pending.current));}
 async function restore(){if(value.stage!=='restoring'||data.loading||!data.cash||!data.research||!begin())return;try{const draft=await buildCashCapture(data,value.fields,Date.now(),false);if(draft.id!==value.id)throw Error();const missingSaved=value.resume==='saved'&&!data.cash.snapshots.some(p=>sameCashCapture(p,draft));commit({...value,draft,stage:missingSaved?'unknown':value.resume,message:missingSaved?'当前来源尚未读到原保存记录，请核对资料库范围。':'已恢复原口径，请核对后继续。'});}catch{commit({...value,message:'待恢复内容与当前原文尚不能核对，请重读来源后再试。'});}finally{end();}}
 useEffect(()=>{if(value.stage==='restoring'&&active&&!data.loading&&data.cash&&data.research)void restore()},[key,active,data.loading,data.cash,value.stage]);
 async function prepare(){if(value.stage!=='edit'||!begin())return;try{const draft=await buildCashCapture(data,value.fields,Date.now());if(current.current.key===key&&current.current.active)commit({...value,draft,id:draft.id,stage:'preview',confirmed:false,message:''});}catch(e){commit({...value,message:e instanceof Error?e.message:'请核对原文与期间。'});}finally{end();}}
 async function save(){if(!value.draft||!value.confirmed||!['preview','unknown'].includes(value.stage)||data.loading||!data.cashCaptureAllowed||!begin())return;
  const draft=value.draft,uncertain={...value,stage:'unknown' as const,message:'正在保存已确认记录…'};
  try{const checked=await buildCashCapture(data,value.fields,Date.now());if(checked.id!==draft.id)throw Error('已确认内容变化，请核对原记录。');if(!commit(uncertain))return;
   const result=await invoke('ordinary_cash_capture',{request:{namespace,security:ordinarySecurityDeclaration(entry),draft,confirmed:true}});checkedCashCapture(data,draft,result,Date.now());commit({...uncertain,stage:'saved',message:'已保存并核对同一条财报快照。'});if(alive.current&&current.current.key===key)onSaved();
  }catch{commit({...uncertain,message:'保存结果尚未核实。请先读取结果；重试沿用同一记录。'});}finally{end();}
 }
 async function lookup(){if(value.stage!=='unknown'||!value.draft||!begin())return;try{
  const checkedDraft=await buildCashCapture(data,value.fields,Date.now(),false);if(checkedDraft.id!==value.draft.id)throw Error();
  const response=await readOrdinaryOverview({request:{namespace,security:ordinarySecurityDeclaration(entry)}}),checked=checkedOrdinaryOverview(namespace,entry,response);if(!checked.cash)throw Error();const point=checked.cash.snapshots.find(p=>p.id===value.draft!.id);
  if(!point){commit({...value,message:'尚未读到同一记录，可重试已确认的原内容。'});return;}
  if(!sameCashCapture(point,value.draft))throw Error();commit({...value,stage:'saved',message:'已读回并核对同一条财报快照。'});if(alive.current&&current.current.key===key)onSaved();
 }catch{commit({...value,message:'结果仍无法核对，原确认内容保留。'});}finally{end();}}
 return {...value,busy,setFields:(patch:Partial<CashCaptureFields>)=>{if(value.stage==='edit'&&!pending.current.has(key))commit({...value,fields:{...value.fields,...patch},message:''})},setConfirmed:(confirmed:boolean)=>{if(!pending.current.has(key))commit({...value,confirmed})},prepare,save,lookup,restore,cancel:()=>{if(value.stage==='preview'&&!pending.current.has(key))commit({...value,stage:'edit',draft:null,id:'',confirmed:false,message:''})},next:()=>{if(value.stage==='saved'&&!pending.current.has(key))commit(fresh(key))}};
}
