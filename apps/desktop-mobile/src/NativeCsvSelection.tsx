import {useRef,useEffect,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
export const isAndroidFinancialFiles=()=>isTauri()&&/Android/i.test(navigator.userAgent);
type Kind='trade'|'activity'|'holding'|'fund_confirmation'|'fund_settlement'|'backup'|'broker_pdf'|'broker_daily'|'broker_flex_daily';
type Candidate={status:string;candidateId?:string;name?:string;raw?:number[]};
export function NativeCsvSelection({kind,label,disabled,dirty,onSelected,request=operation=>invoke<Candidate>('financial_file_action',{request:operation})}:{
 kind:Kind;label:string;disabled:boolean;dirty:boolean;onSelected:(file:File)=>Promise<void>|void;
 request?:(operation:{action:'choose'|'read';kind:Kind})=>Promise<Candidate>;
}){
 const [busy,setBusy]=useState(false),[message,setMessage]=useState('');
 const json=kind==='fund_confirmation'||kind==='fund_settlement',backup=kind==='backup',pdf=kind==='broker_pdf',xml=kind==='broker_flex_daily',extension=xml?'.xml':backup?'.nfzbkp':pdf?'.pdf':json?'.json':'.csv',limit=xml?32*1024*1024:backup?64*1024*1024:json?16384:2*1024*1024;
 const alive=useRef(true);useEffect(()=>{alive.current=true;return()=>{alive.current=false}},[]);
 async function run(action:'choose'|'read'){
  if(busy||disabled||action==='choose'&&dirty)return;
  setBusy(true);setMessage('');
  try{
   const result=await request({action,kind});
   if(!alive.current)return;
   if(action==='choose'){
    setMessage(result.status==='cancelled'?'已取消文件选择，未归档或入账。':'返回后请重新验证系统资产访问，再读取已选文件。');return;
   }
   if(result.status==='empty'){setMessage('没有同一身份、同类的可读取文件；候选五分钟后失效，请重新选择。');return;}
   if(result.status!=='ready'||!result.candidateId||!result.name?.toLowerCase().endsWith(extension)||!Array.isArray(result.raw)
    ||!result.raw.length||result.raw.length>limit||!result.raw.every(v=>Number.isInteger(v)&&v>=0&&v<=255))throw Error('invalid_candidate');
   await onSelected(new File([new Uint8Array(result.raw)],result.name,{type:xml?'application/xml':backup?'application/octet-stream':pdf?'application/pdf':json?'application/json':'text/csv'}));
   if(alive.current)setMessage(`已读取来源 ${result.name}（${result.raw.length} 字节）。${backup?'尚未恢复；请使用单独保管的恢复材料验证并预览。':json?'尚未归档或确认金融事实；请核对精确来源并授权归档。':'请按当前来源审阅流程核对原文与归档状态。'}`);
  }catch{if(alive.current)setMessage('文件选择或读取未完成；请回到前台验证同一身份，随后重读已选文件。');}
  finally{if(alive.current)setBusy(false);}
 }
 return <div className="ledger-receipt"><p>{label}</p>
  <button type="button" disabled={disabled||busy||dirty} onClick={()=>void run('choose')}>选择{label}</button>
  <button type="button" className="secondary" disabled={disabled||busy} onClick={()=>void run('read')}>读取已选{label}</button>
  <p className="hint">选择器会锁定私人资料。返回后重新验证，再读取同身份同用途候选并核对精确来源；仅支持{backup?'64MiB以内加密备份包':pdf?'2MiB以内PDF':json?'16KiB以内JSON':'2MiB以内CSV'}，候选仅在本机内存保留五分钟，重新选择会替换候选。{dirty&&'当前有审阅草稿，请先完成或取消后再打开选择器。'}</p>
  {message&&<p role="status">{message}</p>}
 </div>;
}
