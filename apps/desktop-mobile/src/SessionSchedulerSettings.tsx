import {WorkspaceFormActions} from './WorkspaceFormActions';
import './session-settings-layout.css';
import {useLayoutEffect,useRef,useState} from "react";
import type {LedgerResponse} from "./Ledger";
import {SessionNotificationControl} from "./SessionNotificationControl";
type SchedulerReceipt={owner:string;platform?:string;session_only:true;poll_ms:number;maximum_jobs:number;last_poll_ms:number;jobs:Record<string,{enabled:boolean;authorized_ms:number;checked_ms:number;error:string|null}>};
export function SessionSchedulerSettings({owner,request,platform="windows"}:{owner?:string;platform?:"windows"|"android";request:(operation:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const [state,setState]=useState<SchedulerReceipt|null>(null),[readAt,setReadAt]=useState(0),[busy,setBusy]=useState(false),[message,setMessage]=useState("");
 const running=useRef(false);
 const generation=useRef(0);
 useLayoutEffect(()=>{
  generation.current++;running.current=false;setState(null);setReadAt(0);setBusy(false);setMessage("");
  return()=>{generation.current++;running.current=false};
 },[owner,platform]);
 async function send(stop=false){
  if(running.current)return;const ticket=generation.current;running.current=true;setBusy(true);setState(null);setMessage("");
  try{
   if(!owner)throw Error("当前身份未核实，不能读取会话调度");
   const response=await request({action:stop?"watch_scheduler_stop_all":"watch_scheduler_state"}) as LedgerResponse&{watch_scheduler?:SchedulerReceipt};
   if(ticket!==generation.current)return;
   const next=response.watch_scheduler;
   if(platform==="android"&&next?.platform!=="android")throw Error("Android调度平台回执无法核实，请重新读取");
   if(!next||next.owner!==owner||next.session_only!==true||next.poll_ms!==5000||next.maximum_jobs!==32||!Number.isSafeInteger(next.last_poll_ms)||next.last_poll_ms<0||!next.jobs||typeof next.jobs!=="object"||Array.isArray(next.jobs))throw Error("调度回执身份或字段缺失，请重新读取");
   if(Object.values(next.jobs).some(entry=>typeof entry.enabled!=="boolean"||!Number.isSafeInteger(entry.authorized_ms)||!Number.isSafeInteger(entry.checked_ms)||entry.error!==null&&typeof entry.error!=="string"))throw Error("调度任务状态无法核实，请重新读取");
   if(stop&&Object.values(next.jobs).some(entry=>entry.enabled))throw Error("集中停止尚未核实，先重新读取状态");
   setState(next);setReadAt(Date.now());if(stop)setMessage("当前身份本次会话的全部自动跟踪已停止；历史保留，恢复须在原任务再次明确授权。");
  }catch(value){if(ticket===generation.current)setMessage(`${stop?"集中停止结果尚未核实，请先重新读取状态。":""}${value instanceof Error?value.message:String(value)}`)}finally{if(ticket===generation.current){running.current=false;setBusy(false)}}
 }
 const entries=Object.entries(state?.jobs??{}),enabled=entries.filter(([,entry])=>entry.enabled).length;
 return <details className="session-scheduler-settings workspace-form-layout" aria-label="自动化与通知实际状态"><summary>本次会话自动观察</summary>
  <p>仅在本次应用会话比较本地已归档资料。应用关闭后不会运行；离开应用、锁屏或身份锁定会停止授权，不保证后台准点。重新进入后须本人再次授权。</p>
  <WorkspaceFormActions><button type="button" disabled={busy||!owner} onClick={()=>void send()}>读取本次会话全部调度状态</button></WorkspaceFormActions>
  {state?<>
    <p role="status">本次读取：已授权自动跟踪 {enabled} 项，已停止或失败 {entries.length-enabled} 项；最多 {state.maximum_jobs} 项。</p>
    <p>读取时点 {new Date(readAt).toLocaleString("zh-CN",{hour12:false})}；其他页面操作后须重新读取。</p>
    <p>{state.last_poll_ms?`最近检查 ${new Date(state.last_poll_ms).toLocaleString("zh-CN",{hour12:false})}`:"尚未收到检查记录，不能据此确认自动观察正在运行。"}</p>
    <WorkspaceFormActions><button type="button" disabled={busy||enabled===0} onClick={()=>void send(true)}>停止本次会话全部本地跟踪</button></WorkspaceFormActions>
    {entries.length===0&&<p>本次会话没有授权任务。持久运行历史请在提醒中心核对；重登不会自动恢复授权。</p>}
    <div className="session-observation-list">{entries.map(([id,entry])=><article key={id}><h4>观察任务</h4><p>{entry.enabled?"本次会话已授权自动比较":"本次会话已停止"}</p>{entry.error&&<details><summary>失败原因</summary><p>{entry.error}</p></details>}<p>授权时点 {new Date(entry.authorized_ms).toLocaleString("zh-CN",{hour12:false})}；{entry.checked_ms?`最近检查 ${new Date(entry.checked_ms).toLocaleString("zh-CN",{hour12:false})}`:"尚未检查"}</p><details><summary>任务标识与恢复</summary><p>{id}</p><p>请在提醒中心选择此任务，核对运行与失败来源后重新授权。本入口不会恢复未知结果或外部调用。</p></details></article>)}</div>
  </>:<p role="status">尚未取得当前身份的完整调度回执。</p>}
  {message&&<p role="alert">{message}</p>}
  <SessionNotificationControl platform={platform} owner={owner} request={request}/>
 </details>;
}
