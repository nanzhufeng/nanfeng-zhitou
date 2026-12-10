import {useEffect,useRef,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceIcon} from './WorkspaceIcon';
import './public-background-tasks.css';
type Action='state'|'enable'|'disable';
type Row={id:string;name:string;checkedMs:number;fetchedMs:number;sourceTime:string;value:string;error:string};
type Receipt={platform:'android';enabled:boolean;scheduled:boolean;running:boolean;intervalMs:number;sources:Row[]};
const ids=['vix','vxn','csi300','sse','sp500','ndx'];
const native=(action:Action)=>invoke<unknown>('public_market_background',{action});
export function readBackgroundReceipt(value:unknown):Receipt {
 const r=value as Receipt;
 if(!r||r.platform!=='android'||typeof r.enabled!=='boolean'||typeof r.scheduled!=='boolean'||typeof r.running!=='boolean'||r.intervalMs!==900000||!Array.isArray(r.sources)||r.sources.length!==6||new Set(r.sources.map(x=>x?.id)).size!==6)throw Error('后台任务状态无法核对，请重新读取。');
 if(r.sources.some(x=>!x||!ids.includes(x.id)||typeof x.name!=='string'||!Number.isSafeInteger(x.checkedMs)||x.checkedMs<0||!Number.isSafeInteger(x.fetchedMs)||x.fetchedMs<0||typeof x.sourceTime!=='string'||typeof x.value!=='string'||typeof x.error!=='string'||x.value!==''&&(!Number.isFinite(Number(x.value))||Number(x.value)<=0||!x.sourceTime||!x.fetchedMs)))throw Error('公开行情记录不完整，请重新读取。');
 return r;
}
const time=(ms:number)=>ms?new Date(ms).toLocaleString('zh-CN',{hour12:false}):'尚无记录';
export function PublicBackgroundTasks({active,request=native,available=isTauri()&&/Android/i.test(navigator.userAgent)}:{active:boolean;request?:(action:Action)=>Promise<unknown>;available?:boolean}) {
 const [receipt,setReceipt]=useState<Receipt|null>(null),[error,setError]=useState(''),[busy,setBusy]=useState(false),[expanded,setExpanded]=useState(false);
 const generation=useRef(0),running=useRef(false);
 useEffect(()=>{
  generation.current++;running.current=false;setBusy(false);
  if(active&&available)void send('state');
  return()=>{generation.current++;running.current=false;};
 },[active,available,request]);
 async function send(action:Action) {
  if(!active||running.current)return;
  running.current=true;setBusy(true);setError('');const epoch=generation.current;
  try {
   const result=readBackgroundReceipt(await request(action));
   if(epoch!==generation.current)return;
   if(action==='disable'&&(result.enabled||result.scheduled||result.running))throw Error('停止结果尚未核实，请重新读取。');
   if(action==='enable'&&(!result.enabled||!result.scheduled))throw Error('系统尚未接受后台任务，请重新读取后重试。');
   setReceipt(result);
  }catch(e){if(epoch===generation.current){setReceipt(null);setError(e instanceof Error?e.message:String(e))}}
  finally{if(epoch===generation.current){running.current=false;setBusy(false)}}
 }
 if(!available)return null;
 const engaged=receipt?.enabled||receipt?.scheduled||receipt?.running;
 const scheduled=receipt?.scheduled&&receipt.enabled;
 const status=error?'状态待核对':scheduled?(receipt.running?'更新中':'已开启'):engaged?'调度待核对':receipt?'已关闭':'读取中…';
 return <section className="public-background-tasks workspace-form-layout" aria-label="公开行情后台更新">
  <details open={expanded} onToggle={event=>setExpanded(event.currentTarget.open)}><WorkspaceDisclosureSummary><strong>公开行情后台更新</strong><small>{status}</small></WorkspaceDisclosureSummary>
   <p>由手机系统检查公开行情。省电、断网或强行停止应用可能延后更新。</p>
   <WorkspaceFormActions>
    <button type="button" className="background-task-icon" disabled={busy||!active} aria-label="读取后台状态" title="刷新后台状态" onClick={()=>void send('state')}><WorkspaceIcon name="sync"/></button>
    {receipt&&<button disabled={busy||!active} onClick={()=>void send(engaged?'disable':'enable')}>{engaged?'停止公开行情更新':'开启公开行情更新'}</button>}
   </WorkspaceFormActions>
   {error&&<p role="alert">{error}</p>}
   {receipt&&engaged&&!scheduled&&<p role="status">系统调度状态待核对，可停止后重新开启。</p>}
   {receipt&&<div className="public-background-records">{receipt.sources.map(row=><article key={row.id}>
     <header><h3>{row.name}</h3><strong>{row.value?Number(row.value).toLocaleString('zh-CN',{maximumFractionDigits:4}):'—'}</strong></header>
     <p>来源时点 {row.sourceTime||'尚无资料'}</p><p>采集 {time(row.fetchedMs)} · 检查 {time(row.checkedMs)}</p>
     {row.error&&<p role="status">本次未更新，原资料保留；网络恢复后等待下一次检查。</p>}
    </article>)}</div>}
  </details>
 </section>;
}
