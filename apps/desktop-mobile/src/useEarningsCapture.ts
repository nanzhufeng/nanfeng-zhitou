import {readOrdinaryOverview} from './ordinaryOverviewTransport';
import {useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {ordinaryOverviewKey,checkedOrdinaryOverview,type OrdinaryOverviewData} from './ordinaryOverviewRead';
import {buildEstimateCapture,checkedEstimateCapture,emptyEstimateCapture,sameEstimateCapture,type EstimateCaptureDraft,type EstimateCaptureFields} from './earningsCapture';
type CaptureState={key:string;fields:EstimateCaptureFields;draft:EstimateCaptureDraft|null;stage:'edit'|'preview'|'unknown'|'saved';message:string;confirmed:boolean};
export function useEarningsCapture(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,active:boolean,onSaved:()=>void){
 const key=ordinaryOverviewKey(namespace,entry),fresh=():CaptureState=>({key,fields:emptyEstimateCapture(),draft:null,stage:'edit',message:'',confirmed:false});
 const [state,setState]=useState<CaptureState>(fresh),[busy,setBusy]=useState(false),pending=useRef(false),current=useRef({key,active}),alive=useRef(true);current.current={key,active};
 useEffect(()=>{alive.current=true;return()=>{alive.current=false}},[]);
 const value=state.key===key?state:fresh();
 const valid=(issued:string)=>alive.current&&current.current.key===issued;
 const update=(patch:Partial<CaptureState>)=>setState(old=>({...((old.key===key)?old:fresh()),...patch}));
 const setFields=(patch:Partial<EstimateCaptureFields>)=>{if(!pending.current&&value.stage==='edit')update({fields:{...value.fields,...patch},message:''})};
 async function prepare(){if(pending.current||!active||value.stage!=='edit')return;pending.current=true;setBusy(true);try{const draft=await buildEstimateCapture(data,value.fields,Date.now());if(valid(key)&&current.current.active)update({draft,stage:'preview',confirmed:false,message:''});}catch(e){if(valid(key))update({message:e instanceof Error?e.message:'请核对原文与字段。'});}finally{pending.current=false;if(alive.current)setBusy(false)}}
 async function save(){if(pending.current||!active||!data.estimateCaptureAllowed||data.loading||!value.draft||!value.confirmed||!['preview','unknown'].includes(value.stage))return;const draft=value.draft;pending.current=true;setBusy(true);update({stage:'unknown',message:'正在保存已确认记录…'});try{
  const response=await invoke('ordinary_estimate_capture',{request:{namespace,security:ordinarySecurityDeclaration(entry),draft,confirmed:true}});
  checkedEstimateCapture(namespace,entry,data,draft,response);
  if(valid(key)){update({stage:'saved',message:'已保存并核对同一条快照。'});onSaved();}
 }catch{if(valid(key))update({stage:'unknown',message:'保存结果尚未核实。请先读取结果；重试会沿用同一记录。'});}finally{pending.current=false;if(alive.current)setBusy(false)}}
 async function lookup(){if(pending.current||!active||!value.draft||value.stage!=='unknown')return;pending.current=true;setBusy(true);try{const reply=await readOrdinaryOverview({request:{namespace,security:ordinarySecurityDeclaration(entry)}}),checked=checkedOrdinaryOverview(namespace,entry,reply);if(!checked.estimates)throw Error();const point=checked.estimates.snapshots.find(p=>p.id===value.draft!.id);if(!point){if(valid(key))update({message:'尚未读到同一记录，可重试已确认的原内容。'});return;}if(!sameEstimateCapture(point,value.draft))throw Error();if(valid(key)){update({stage:'saved',message:'已读回并核对同一条快照。'});onSaved();}}catch{if(valid(key))update({message:'保存结果仍无法核对，已确认内容保留。'});}finally{pending.current=false;if(alive.current)setBusy(false)}}
 return {...value,busy,setFields,prepare,save,lookup,setConfirmed:(confirmed:boolean)=>update({confirmed}),cancel:()=>{if(!pending.current&&value.stage==='preview')update({draft:null,stage:'edit',confirmed:false,message:''})},next:()=>{if(!pending.current&&value.stage==='saved')setState(fresh())}};
}
