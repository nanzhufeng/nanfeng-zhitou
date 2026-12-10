import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {SettingsManagementRow} from './SettingsManagementRow';
import './session-settings-layout.css';
import {useLayoutEffect,useRef,useState} from "react";
import type {LedgerResponse} from "./Ledger";
import {SessionNotificationControl} from "./SessionNotificationControl";
type SchedulerReceipt={owner:string;platform?:string;session_only:true;poll_ms:number;maximum_jobs:number;last_poll_ms:number;jobs:Record<string,{enabled:boolean;authorized_ms:number;checked_ms:number;error:string|null}>};
export function SessionSchedulerSettings({owner,request,platform="windows"}:{owner?:string;platform?:"windows"|"android";request:(operation:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const [state,setState]=useState<SchedulerReceipt|null>(null),[readAt,setReadAt]=useState(0),[busy,setBusy]=useState(false),[message,setMessage]=useState("");
 const [notificationRevision,setNotificationRevision]=useState(0);
 const running=useRef(false);
 const generation=useRef(0);
 useLayoutEffect(()=>{
  generation.current++;running.current=false;setState(null);setReadAt(0);setBusy(false);setMessage("");
  return()=>{generation.current++;running.current=false};
 },[owner,platform]);
 async function send(stop=false){
  if(running.current)return;const ticket=generation.current;running.current=true;setBusy(true);setState(null);setMessage("");
  if(stop)setNotificationRevision(value=>value+1);
  try{
   if(!owner)throw Error("当前身份未核实，不能读取会话调度");
   const response=await request({action:stop?"watch_scheduler_stop_all":"watch_scheduler_state"}) as LedgerResponse&{watch_scheduler?:SchedulerReceipt};
   if(ticket!==generation.current)return;
   const next=response.watch_scheduler;
   if(platform==="android"&&next?.platform!=="android")throw Error("Android调度平台回执无法核实，请重新读取");
   if(!next||next.owner!==owner||next.session_only!==true||next.poll_ms!==5000||next.maximum_jobs!==32||!Number.isSafeInteger(next.last_poll_ms)||next.last_poll_ms<0||!next.jobs||typeof next.jobs!=="object"||Array.isArray(next.jobs))throw Error("调度回执身份或字段缺失，请重新读取");
   if(Object.values(next.jobs).some(entry=>typeof entry.enabled!=="boolean"||!Number.isSafeInteger(entry.authorized_ms)||!Number.isSafeInteger(entry.checked_ms)||entry.error!==null&&typeof entry.error!=="string"))throw Error("调度任务状态无法核实，请重新读取");
   if(stop&&Object.values(next.jobs).some(entry=>entry.enabled))throw Error("集中停止尚未核实，先重新读取状态");
   setState(next);setReadAt(Date.now());
  }catch(value){if(ticket===generation.current)setMessage(`${stop?"集中停止结果尚未核实，请先重新读取状态。":""}${value instanceof Error?value.message:String(value)}`)}finally{if(ticket===generation.current){running.current=false;setBusy(false)}}
 }
 const entries=Object.entries(state?.jobs??{}),enabled=entries.filter(([,entry])=>entry.enabled).length;
 return <div className="settings-session-stack">
  <SessionNotificationControl key={notificationRevision} platform={platform} owner={owner} request={request}/>
  <details className="settings-management-card settings-management-disclosure session-scheduler-settings" aria-label="自动化与通知实际状态">
   <WorkspaceDisclosureSummary><SettingsManagementRow icon="clock" title="自动观察" description="查看或停止本次会话的跟踪"/></WorkspaceDisclosureSummary>
   <div className="settings-management-detail">
    <p>应用关闭、锁屏或身份锁定后停止。</p>
    {state&&<p role="status">已授权自动跟踪 {enabled} 项{entries.length>enabled&&` · 已停止或失败 ${entries.length-enabled} 项`}</p>}
    <WorkspaceFormActions className="settings-management-actions">
     <button type="button" disabled={busy||!owner} onClick={()=>void send()}>读取观察状态</button>
     {state&&<button type="button" disabled={busy||enabled===0} onClick={()=>void send(true)}>停止全部跟踪</button>}
    </WorkspaceFormActions>
    {message&&<p role="alert" className="settings-management-error">{message}</p>}
    {state&&<details className="session-observation-details">
     <WorkspaceDisclosureSummary>检查与任务记录</WorkspaceDisclosureSummary>
     <p>读取时点 {new Date(readAt).toLocaleString("zh-CN",{hour12:false})}。{state.last_poll_ms?`最近检查 ${new Date(state.last_poll_ms).toLocaleString("zh-CN",{hour12:false})}。`:"尚无检查记录。"}</p>
     {entries.length===0&&<p>本次会话没有授权任务。</p>}
     <div className="session-observation-list">{entries.map(([id,entry])=><article key={id}>
      <h3>观察任务</h3><p>{entry.enabled?"已授权":"已停止"} · {entry.checked_ms?`最近检查 ${new Date(entry.checked_ms).toLocaleString("zh-CN",{hour12:false})}`:"尚未检查"}</p>
      {entry.error&&<p role="alert">{entry.error}</p>}
      <details><WorkspaceDisclosureSummary>任务详情</WorkspaceDisclosureSummary><p>{id}</p><p>授权时间 {new Date(entry.authorized_ms).toLocaleString("zh-CN",{hour12:false})}</p></details>
     </article>)}</div>
    </details>}
   </div>
  </details>
 </div>;
}
