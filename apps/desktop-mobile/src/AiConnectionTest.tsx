import {useEffect,useRef,useState,type ReactNode} from 'react';
import type {SavedService} from './AiServiceConfiguration';
export type ConnectionView={current_session:boolean;receipt:{version:number;settings_revision:number;service:SavedService;session_hash:string;attempt_id:string;started_ms:number;elapsed_ms:number;status:string;actual_model:string|null;usage:{input_tokens:number|null;output_tokens:number|null;kind:string};cost:unknown}};
export type ConnectionStore={supported?:boolean;read:()=>Promise<ConnectionView[]>;test:(revision:number,service:SavedService,confirmed:boolean,retryAck:boolean)=>Promise<ConnectionView[]>};
const statuses:Record<string,string>={response_verified:'本次响应已核验',result_unknown:'结果未知；可能已发送或收费',timeout_unknown:'超时 · 结果未知；可能已发送或收费',authentication:'鉴权失败',balance:'供应商余额或支付状态拒绝',rate_limited:'限流',provider_failure:'服务端失败',redirect_refused:'拒绝重定向',invalid_output:'响应格式无效',model_id_missing:'响应未报告实际模型',model_mismatch:'返回模型与配置不符',response_too_large:'响应超出读取上限',not_sent:'未发送'};
export function AiConnectionTest({store,scope,revision,service,enabled,compact=false,actions,onBusyChange}:{store?:ConnectionStore;scope:string;revision:number;service:SavedService|null;enabled:boolean;compact?:boolean;actions?:ReactNode;onBusyChange?:(busy:boolean)=>void}) {
 const [history,setHistory]=useState<ConnectionView[]>([]),[open,setOpen]=useState(false),[confirmed,setConfirmed]=useState(false),[retryAck,setRetryAck]=useState(false),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 enabled=enabled&&store?.supported!==false;
 const fingerprint=JSON.stringify([scope,revision,service,enabled]);const current=useRef(fingerprint);const generation=useRef(0);
 if(current.current!==fingerprint){generation.current++;current.current=fingerprint}
 const mounted=useRef(true);const pending=useRef(false);const latest=useRef(store);latest.current=store;
 const busyObserver=useRef(onBusyChange);busyObserver.current=onBusyChange;
 useEffect(()=>{mounted.current=true;return()=>{mounted.current=false;busyObserver.current?.(false)}},[]);
 useEffect(()=>{let active=true;setOpen(false);setConfirmed(false);setRetryAck(false);setHistory([]);setMessage('');
  if(latest.current)void latest.current.read().then(v=>{if(active)setHistory(v)}).catch(()=>{if(active)setMessage('连接回执读取失败；当前核验状态未知。')});
  return()=>{active=false};
 },[fingerprint]);
 async function test(){if(!store||!service||!confirmed||!enabled||pending.current||(unknown&&!retryAck))return;const expected=fingerprint,expectedGeneration=generation.current;pending.current=true;setBusy(true);busyObserver.current?.(true);setConfirmed(false);setMessage('单次测试进行中；费用未知，请勿重复提交。');
  try{const views=await store.test(revision,service,true,retryAck);if(!mounted.current||current.current!==expected||generation.current!==expectedGeneration)return;setHistory(views);setOpen(false);setMessage('测试结束；请查看安全回执。费用仍未知。');}
  catch{if(mounted.current&&current.current===expected&&generation.current===expectedGeneration){setOpen(false);setMessage('未取得可应用的测试回执；可能未发送，也可能已收费。请重新读取安全记录核对，禁止盲重试。');try{const views=await store.read();if(mounted.current&&current.current===expected&&generation.current===expectedGeneration)setHistory(views)}catch{}}}
  finally{pending.current=false;if(mounted.current){setBusy(false);busyObserver.current?.(false)}}
 }
 const record=service?history.find(v=>v.receipt.service.role===service.role&&v.receipt.service.display_model===service.display_model):undefined;
 const exact=record?.current_session&&record.receipt.settings_revision===revision&&JSON.stringify(record.receipt.service)===JSON.stringify(service);
 const unknown=!!record&&['result_unknown','timeout_unknown'].includes(record.receipt.status)&&JSON.stringify(record.receipt.service)===JSON.stringify(service);
 return <section className={compact?'ai-connection-compact':undefined} aria-label="安全连接测试">{(!compact||record)&&<p>{record?`${exact?'':'历史回执 · 当前配置或会话未核验 · '}${statuses[record.receipt.status]??'未知状态'}；费用未知。`:'尚无连接测试回执 · 已配置不代表已连接。'}</p>}{store?.supported===false&&<p>当前平台尚未接通连接测试；仅可读取原安全回执，不发送请求。</p>}
  {record&&<p>测试时间 {new Date(record.receipt.started_ms).toLocaleString()}；耗时 {record.receipt.elapsed_ms} ms；实际模型 {record.receipt.actual_model??'未知'}；输入/输出 token {record.receipt.usage.input_tokens??'未知'} / {record.receipt.usage.output_tokens??'未知'}。历史响应不保证现在可调用或凭据当前可读。</p>}
  <div className={compact?'ai-connection-actions':undefined}><button type="button" disabled={!store||!service||!enabled||busy} onClick={()=>{setConfirmed(false);setRetryAck(false);setOpen(true)}}>{compact?'测试连接':'审阅单次连接测试'}</button>{actions}</div>
  {open&&service&&<div aria-label="连接测试外发审阅"><p>发送给 {service.provider.provider} · {service.provider.model_id} · {service.provider.endpoint}；设置版本 {revision}，凭据版本 {service.credential.version}。</p>
   <p>仅发送固定合成内容：Synthetic connection test only. Return exactly {'{"ok":true}'}. 系统指令只要求返回该 JSON；不含个人资料或金融档案。请求输出上限 32 token，服务可能不支持；这不是费用上限。可能产生费用，金额未知；每次重试可能重复收费。</p>
   <label><input type="checkbox" aria-label="授权本次连接测试" checked={confirmed} disabled={busy} onChange={e=>setConfirmed(e.target.checked)}/>我确认上述固定合成资料、服务与版本，并授权本次可能收费的单次测试</label>
   {unknown&&<label><input type="checkbox" aria-label="确认未知测试可能重复计费" checked={retryAck} disabled={busy} onChange={e=>setRetryAck(e.target.checked)}/>前次测试结果未知，可能已经计费；我另外授权本次重试及可能重复费用</label>}
   <button type="button" disabled={!confirmed||busy||!enabled||(unknown&&!retryAck)} onClick={()=>void test()}>发送本次连接测试</button>
   <button type="button" disabled={busy} onClick={()=>{setOpen(false);setConfirmed(false)}}>取消连接测试</button></div>}
  {(!compact||message)&&<p role="status">{message}</p>}</section>;
}
