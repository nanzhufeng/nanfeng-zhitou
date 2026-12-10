import {useEffect,useRef,useState,type ReactNode} from 'react';
import type {SavedService} from './AiServiceConfiguration';
export type ConnectionView={current_session:boolean;receipt:{version:number;settings_revision:number;service:SavedService;session_hash:string;attempt_id:string;started_ms:number;elapsed_ms:number;status:string;actual_model:string|null;usage:{input_tokens:number|null;output_tokens:number|null;kind:string};cost:unknown}};
export type ConnectionStore={supported?:boolean;read:()=>Promise<ConnectionView[]>;test:(revision:number,service:SavedService,confirmed:boolean,retryAck:boolean)=>Promise<ConnectionView[]>};
const statuses:Record<string,string>={response_verified:'本次响应已核验',result_unknown:'结果未知；可能已发送或收费',timeout_unknown:'超时 · 结果未知；可能已发送或收费',authentication:'鉴权失败',balance:'供应商余额或支付状态拒绝',rate_limited:'限流',provider_failure:'服务端失败',redirect_refused:'拒绝重定向',invalid_output:'响应格式无效',model_id_missing:'响应未报告实际模型',model_mismatch:'返回模型与配置不符',response_too_large:'响应超出读取上限',not_sent:'未发送'};
function sameService(a:SavedService,b:SavedService){
 return a.role===b.role&&a.display_model===b.display_model&&a.provider.provider===b.provider.provider
  &&a.provider.endpoint===b.provider.endpoint&&a.provider.model_id===b.provider.model_id
  &&a.provider.verification===b.provider.verification&&a.credential.owner===b.credential.owner
  &&a.credential.provider===b.credential.provider&&a.credential.id===b.credential.id&&a.credential.version===b.credential.version;
}
export function AiConnectionTest({store,scope,revision,service,enabled,compact=false,actions,onBusyChange}:{store?:ConnectionStore;scope:string;revision:number;service:SavedService|null;enabled:boolean;compact?:boolean;actions?:ReactNode;onBusyChange?:(busy:boolean)=>void}) {
 const [history,setHistory]=useState<ConnectionView[]>([]),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 const [uncertain,setUncertain]=useState<string|null>(null);
 enabled=enabled&&store?.supported!==false;
 const fingerprint=JSON.stringify([scope,revision,service,enabled]);const current=useRef(fingerprint);const generation=useRef(0);
 if(current.current!==fingerprint){generation.current++;current.current=fingerprint}
 const mounted=useRef(true);const pending=useRef(false);const latest=useRef(store);latest.current=store;
 const readVersion=useRef(0);
 const busyObserver=useRef(onBusyChange);busyObserver.current=onBusyChange;
 useEffect(()=>{mounted.current=true;return()=>{mounted.current=false;busyObserver.current?.(false)}},[]);
 useEffect(()=>{
  const version=++readVersion.current;
  setHistory([]);setMessage('');
  if(latest.current)void latest.current.read().then(v=>{if(version===readVersion.current)setHistory(v)})
   .catch(()=>{if(version===readVersion.current)setMessage('无法读取测试记录。')});
  return()=>{readVersion.current++};
 },[fingerprint]);

 const exactRecord=service?history.find(v=>sameService(v.receipt.service,service)):undefined;
 const record=exactRecord??(!compact&&service?history.find(v=>v.receipt.service.role===service.role&&v.receipt.service.display_model===service.display_model):undefined);
 const exact=exactRecord?.current_session&&exactRecord.receipt.settings_revision===revision;
 const unknown=uncertain===fingerprint||!!exactRecord&&['result_unknown','timeout_unknown'].includes(exactRecord.receipt.status);
 const status=record&&(compact&&record.receipt.status==='response_verified'?'连接成功':statuses[record.receipt.status]??'未知状态');

 async function sendTest(){
  if(!store||!service||!enabled||pending.current)return;
  readVersion.current++;
  const expectedGeneration=generation.current;
  const isCurrent=()=>mounted.current&&current.current===fingerprint&&generation.current===expectedGeneration;
  pending.current=true;setBusy(true);busyObserver.current?.(true);setMessage('测试中…');
  try {
   const views=await store.test(revision,service,true,unknown);
   if(isCurrent()){setHistory(views);setUncertain(null);setMessage('');}
  } catch {
   if(isCurrent()){
    setUncertain(fingerprint);setMessage('测试结果未知，可能已产生费用。');
    try{const views=await store.read();if(isCurrent())setHistory(views)}catch{}
   }
  } finally {
   pending.current=false;if(mounted.current){setBusy(false);busyObserver.current?.(false)}
  }
 }

 return <section className={compact?'ai-connection-compact':undefined} aria-label="安全连接测试">
  <div className={compact?'ai-connection-actions':undefined}><button type="button" disabled={!store||!service||!enabled||busy}
   onClick={()=>void sendTest()}>{unknown?'确认重试（可能重复收费）':'测试连接'}</button>{actions}</div>
  {message?<p role="status">{message}</p>:record&&(!compact||exact||unknown)?<p role="status">{compact?status:`${exact?'':'历史回执 · 当前配置或会话未核验 · '}${status}；费用未知。`}</p>:null}
  {store?.supported===false&&<p>当前平台尚未接通连接测试。</p>}
  {!compact&&record&&<p>测试时间 {new Date(record.receipt.started_ms).toLocaleString()}；耗时 {record.receipt.elapsed_ms} ms；实际模型 {record.receipt.actual_model??'未知'}；输入/输出 token {record.receipt.usage.input_tokens??'未知'} / {record.receipt.usage.output_tokens??'未知'}。历史响应不保证现在可调用或凭据当前可读。</p>}
 </section>;
}
