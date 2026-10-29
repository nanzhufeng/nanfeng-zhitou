import {useEffect,useState} from 'react';

type State={jobs:Record<string,{enabled:boolean;authorized_ms:number;checked_ms:number;error:string|null}>;session_only:boolean};
export function WatchSchedulerControl({jobId,readonly,request}:{jobId:string;readonly:boolean;request:(o:Record<string,unknown>)=>Promise<unknown>}){
 const [state,setState]=useState<State|null>(null),[checked,setChecked]=useState(false),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 useEffect(()=>{setState(null);setChecked(false);setMessage('');},[jobId]);
 const entry=state?.jobs[jobId];
 async function send(enabled?:boolean){setBusy(true);setMessage('');try{
   const response=await request(enabled===undefined?{action:'watch_view'}:{action:'watch_scheduler',job_id:jobId,enabled,confirmed:enabled&&checked}) as {watch_scheduler?:State};
   if(!response.watch_scheduler||response.watch_scheduler.session_only!==true)throw new Error('调度状态读取缺少会话回执；请重新读取');
   const next=response.watch_scheduler.jobs[jobId];
   if(enabled!==undefined&&!!next?.enabled!==enabled)throw new Error('调度回执未匹配本人动作；请重新读取');
   setState(response.watch_scheduler);setChecked(false);
 }catch(error){setState(null);setMessage(String(error));}finally{setBusy(false)}}
 return <section aria-label="本次会话本地调度"><h4>本次会话本地调度</h4>
 <p>每5秒检查一个任务，最多32个；仅比较本人库中已归档来源，不联网、不调用模型、不写正式账务。休眠或跳时后的执行仍受原任务间隔限制，不连续补跑过期时点；系统时钟回拨会停止会话调度和通知，核对后须本人重新授权。缺日历或资料保持未知。停止后可再次授权恢复，关闭程序、锁定或切换身份后须重新开启。</p>
 <p role="status">{state?(entry?.enabled?'已开启本地调度':entry?.error?`已停止：${entry.error}`:'本次会话未开启或已停止'):'尚未读取本次会话调度状态'}</p>
 {entry?.checked_ms? <p>最近检查：{new Date(entry.checked_ms).toLocaleString()}</p>:null}
 <button disabled={busy} onClick={()=>void send()}>读取调度状态与运行历史</button>
 {!readonly&&<><label><input aria-label="授权本次会话本地跟踪" type="checkbox" disabled={busy||!state||entry?.enabled} checked={checked} onChange={e=>setChecked(e.target.checked)}/>本人授权此任务在本次会话自动比较本地冻结资料</label>
 <button disabled={busy||!state||!checked||entry?.enabled} onClick={()=>void send(true)}>开启或恢复本地跟踪</button>
 <button disabled={busy||!state||!entry?.enabled} onClick={()=>void send(false)}>停止本地跟踪</button></>}
 {message&&<p role="alert">{message}</p>}</section>;
}
