import {useContext,useEffect} from 'react';
import {SettingsSourceHostContext} from './SettingsSourcePortal';
import {useRef,useState} from 'react';
export type ReviewCue={review_id:string;action_id:string;due_ms:number;cycle_id:string};
export function validReviewCue(value:unknown):value is ReviewCue {
 const x=value as ReviewCue|null;
 return !!x&&[x.review_id,x.action_id,x.cycle_id].every(id=>typeof id==='string'&&/^[0-9a-f]{32}$/.test(id))&&Number.isSafeInteger(x.due_ms)&&x.due_ms>=0&&x.due_ms<=253402300799999;
}
export type DecisionCue={decision_id:string;due_ms:number;cycle_id:string};
export function validDecisionCue(value:unknown):value is DecisionCue {
 const x=value as DecisionCue|null;
 return !!x&&typeof x.decision_id==='string'&&/^[0-9a-f]{32}$/.test(x.decision_id)&&typeof x.cycle_id==='string'&&/^[0-9a-f]{32}$/.test(x.cycle_id)&&Number.isSafeInteger(x.due_ms)&&x.due_ms>0;
}
export type SellCue={plan_id:string;candidate_id:string;months:number;due_ms:number;cycle_id:string};
export function validSellCue(value:unknown):value is SellCue {
 const x=value as SellCue|null;
 return !!x&&[x.plan_id,x.candidate_id,x.cycle_id].every(id=>typeof id==='string'&&/^[0-9a-f]{32}$/.test(id))&&[1,3,6,12].includes(x.months)&&Number.isSafeInteger(x.due_ms)&&x.due_ms>=0&&x.due_ms<=253402300799999;
}
function validDeliveryTarget(d:Delivery):boolean {
 if(d.sell!=null)return d.meeting==null&&d.decision==null&&d.review==null&&validSellCue(d.sell)&&d.job_id===''&&d.run_id===''&&d.completion_id==='';
 if(d.review!=null)return d.meeting==null&&d.decision==null&&validReviewCue(d.review)&&d.job_id===''&&d.run_id===''&&d.completion_id==='';
 if(d.decision!=null)return d.meeting==null&&validDecisionCue(d.decision)&&d.job_id===''&&d.run_id===''&&d.completion_id==='';
 if(d.meeting!=null)return validMeetingCue(d.meeting)&&d.job_id===''&&d.run_id===''&&d.completion_id==='';
 return typeof d.job_id==='string'&&!!d.job_id&&typeof d.run_id==='string'&&!!d.run_id&&typeof d.completion_id==='string'&&!!d.completion_id;
}
type Meeting = {plan_id:string;candidate_id:string;index:number;due_ms:number;cycle_id:string};
type Delivery={notification_id:string;job_id:string;run_id:string;completion_id:string;meeting?:Meeting|null;decision?:DecisionCue|null;review?:ReviewCue|null;sell?:SellCue|null;status:string;failed:string|null;activated:boolean;history:string;history_error?:string|null;activation_error?:string|null};
type Receipt={enabled:boolean;meeting_due?:boolean;decision_due?:boolean;review_due?:boolean;sell_due?:boolean;session_only:true;authorized_ms:number;permission:string;error:string|null;registration_probe?:{status:string;failed:string|null;activated?:boolean}|null;deliveries:Delivery[];maximum_deliveries:32;content:'generic_only'};
export function validMeetingCue(m: unknown): m is Meeting {
 const x=m as Meeting|null;
 return !!x&&typeof x.plan_id==='string'&&/^[0-9a-f]{32}$/.test(x.plan_id)&&typeof x.candidate_id==='string'&&/^[0-9a-f]{32}$/.test(x.candidate_id)&&typeof x.cycle_id==='string'&&/^[0-9a-f]{32}$/.test(x.cycle_id)&&Number.isSafeInteger(x.index)&&x.index>=0&&Number.isSafeInteger(x.due_ms)&&x.due_ms>=0;
}
export function SessionNotificationControl({owner,request,platform="windows"}:{owner?:string;platform?:"windows"|"android";request:(o:Record<string,unknown>)=>Promise<unknown>}){
 const projection=useContext(SettingsSourceHostContext);
 const system=platform==="android"?"Android":"Windows";
 const [state,setState]=useState<Receipt|null>(null),[checked,setChecked]=useState(false),[meetings,setMeetings]=useState(false),[decisions,setDecisions]=useState(false),[reviews,setReviews]=useState(false),[sells,setSells]=useState(false),[busy,setBusy]=useState(false),[error,setError]=useState('');const pending=useRef(false);
 const generation=useRef(0);
 useEffect(()=>{generation.current++;pending.current=false;setState(null);setBusy(false);setError('');setChecked(false);setMeetings(false);setDecisions(false);setReviews(false);setSells(false);projection?.onNotificationPermission?.('unknown');return()=>{generation.current++};},[owner,platform]);
 async function send(enabled?:boolean){
  if(pending.current)return;const ticket=generation.current;pending.current=true;setBusy(true);setState(null);setError('');projection?.onNotificationPermission?.('unknown');
  try{
   if(!owner)throw Error('当前身份未核实');
   const operation=enabled===undefined?{action:'watch_scheduler_state'}:{action:'watch_notification_control',enabled,confirmed:enabled===true&&checked,...(enabled&&meetings?{meeting_due:true}:{}),...(enabled&&decisions?{decision_due:true}:{}),...(enabled&&reviews?{review_due:true}:{}),...(enabled&&sells?{sell_due:true}:{})};
   const response=await request(operation) as {watch_scheduler?:{owner:string;notifications?:Receipt}};
   if(ticket!==generation.current)return;
   const receipt=response.watch_scheduler,n=receipt?.notifications;
   if(platform==="android"&&(n as Receipt&{platform?:string})?.platform!=="android")throw Error('Android通知平台回执无法核实，请重新读取');
   if(n?.registration_probe&&(!['attempted','submitted','removed'].includes(n.registration_probe.status)||n.registration_probe.failed!==null&&typeof n.registration_probe.failed!=='string'))throw Error('通知注册探针回执无法核实，请重新读取');
   if(receipt?.owner!==owner||!n||n.session_only!==true||typeof n.enabled!=='boolean'||!Number.isSafeInteger(n.authorized_ms)||n.maximum_deliveries!==32||n.content!=='generic_only'||typeof n.permission!=='string'||n.error!==null&&typeof n.error!=='string'||n.meeting_due!==undefined&&typeof n.meeting_due!=='boolean'||n.decision_due!==undefined&&typeof n.decision_due!=='boolean'||!Array.isArray(n.deliveries)||n.deliveries.some(d=>!d.notification_id||!validDeliveryTarget(d)||!['submitted','failed','unknown'].includes(d.status)||!['present','absent','unavailable'].includes(d.history)||typeof d.activated!=='boolean'||d.failed!==null&&typeof d.failed!=='string'))throw Error('本机通知回执身份或字段无法核实，请重新读取');
   if(n.review_due!==undefined&&typeof n.review_due!=='boolean'||n.sell_due!==undefined&&typeof n.sell_due!=='boolean')throw Error('本机通知回执字段无法核实，请重新读取');
   if(enabled!==undefined&&(n.enabled!==enabled||enabled&&(!!n.meeting_due!==meetings||!!n.decision_due!==decisions||!!n.review_due!==reviews||!!n.sell_due!==sells)))throw Error('本机通知结果未匹配本人动作，请重新读取');
   setState(n);projection?.onNotificationPermission?.(n.permission);setChecked(false);setMeetings(false);setDecisions(false);setReviews(false);setSells(false);
  }catch(value){if(ticket===generation.current)setError(value instanceof Error?value.message:String(value))}finally{if(ticket===generation.current){pending.current=false;setBusy(false)}}
 }
 return <section aria-label={`本次会话${system}通知`}><h4>{system} 本机通用提醒</h4>
 <p>通知只显示通用提醒，不含私人资料；启用须本人确认，锁定或退出后授权失效。</p><details className="session-notification-scope"><summary>通知范围与系统影响</summary> <p>{platform==="android"?"仅在本人身份及资产解锁、本应用在前台的授权会话内检查原本地事项，每5秒至多提交通用提醒。首次启用可请求Android系统通知权限；授权后仍须重新验证身份与资产，再本人开启。明确开启包含一条60秒过期的通用入口验证提示，无业务事实写入。系统通知及锁屏不含账户、金额、证券或原文。离开应用、锁屏、退出或集中停止即撤销；冷重开须重新授权，不保证后台准点。原结果未知不自动重发。":"本人启用后，仅为之后自动跟踪产生的新本地提醒提交通用提示；另行勾选可包含当前及之后到期的会议待办；另行勾选可包含计划与决定验证到期，无须创建观察任务。另行勾选可包含有效计划下未确认报告的卖后到期候选，无须创建观察任务。每5秒至多提交一条，同一原始事项及本人处理周期只尝试一次；已确认、关闭、归档或延后未到时点不再提交，延后到期或本人恢复提醒形成新的唤醒周期。默认不含账户、金额、证券、会议名称或原文。首次开启将建立本应用专属开始菜单快捷方式与当前用户通知身份登记；不会修改系统通知策略或其他应用。本人授权后若Windows尚未认识本应用，将仅尝试一次隐藏、15秒过期并立即撤回的通用注册探针，再读取实际权限；探针不含业务内容，失败或权限未知则不开启。锁定、退出或集中停止后撤销，重新登录须本人再次授权。"}</p></details>
 <button disabled={busy||!owner} onClick={()=>void send()}>读取本机通知实际状态</button><p className="hint">以下为本次读取快照；其他页面停止或锁定后须重新读取，不自动恢复授权。</p>
 <p role="status">{state? `${state.enabled?'本次会话已开启':'本次会话未开启或已停止'}；${system}权限：${state.permission==='allowed'?'已允许（授权时核对）':'未核实'}；会议到期：${state.meeting_due?'已授权':'未授权'}；决定验证到期：${state.decision_due?'已授权':'未授权'}；本次通知尝试回执 ${state.deliveries.length}/32`:'尚未读取本人本机通知状态'}</p>
 {state?.registration_probe&&<p>{platform==="android"?"通用入口验证提示":"通知身份注册探针"}：{state.registration_probe.status==='removed'?'已提交并撤回':state.registration_probe.status==='submitted'?'已提交；撤回尚未核实':'已登记尝试；提交尚未核实'}；不表示用户已看见。{state.registration_probe.activated&&"已取得本次原生点击回调。"}{state.registration_probe.failed&&<span role="alert">{state.registration_probe.failed}</span>}</p>}{state?.error&&<p role="alert">{state.error}</p>}
 <label><input aria-label={`授权本次会话${system}通知`} type="checkbox" checked={checked} disabled={busy||!state||state.enabled} onChange={e=>setChecked(e.target.checked)}/>本人允许本次会话向{system}提交不含业务内容的通用提醒{platform==="android"&&"，包含一条通用入口验证提示"}</label>
 <label><input aria-label="包含会议到期待办通知" type="checkbox" checked={meetings} disabled={busy||!state||state.enabled} onChange={e=>setMeetings(e.target.checked)}/>同时授权本次会话轮询会议到期待办（默认关闭，无网络调用）</label>
 <label><input aria-label="包含决定验证到期通知" type="checkbox" checked={decisions} disabled={busy||!state||state.enabled} onChange={e=>setDecisions(e.target.checked)}/>同时授权本次会话轮询计划与决定验证到期（默认关闭，无网络调用）</label>
 <label><input aria-label="包含复盘行动到期通知" type="checkbox" checked={reviews} disabled={busy||!state||state.enabled} onChange={e=>setReviews(e.target.checked)}/>同时授权本次会话轮询复盘行动到期（默认关闭，无网络调用，无须观察任务）</label>
 <label><input aria-label="包含卖后到期通知" type="checkbox" checked={sells} disabled={busy||!state||state.enabled} onChange={e=>setSells(e.target.checked)}/>同时授权本次会话轮询卖后到期候选（默认关闭，无网络调用，无须观察任务）</label>
 {state&&<p>卖后到期：{state.sell_due?'已授权':'未授权'}；仅提示有效计划下尚未确认报告的到期候选，处理提醒不生成报告。</p>}
 {state&&<p>复盘行动到期：{state.review_due?'已授权':'未授权'}；仅提示原最新复盘版本中仍计划执行的行动，处理提醒不等于完成行动。</p>}
 <button disabled={busy||!state||!checked||state.enabled} onClick={()=>void send(true)}>启用本次会话{system}通知</button><button disabled={busy||!state||!state.enabled&&(!state.registration_probe||state.registration_probe.status==='removed')} onClick={()=>void send(false)}>停止本次会话{system}通知</button>
 {state?.deliveries.map(d=><article key={d.notification_id}><p>提醒 {d.notification_id} · {d.sell?`卖后计划 ${d.sell.plan_id} · 候选 ${d.sell.candidate_id}`:d.review?`复盘版本 ${d.review.review_id} · 行动 ${d.review.action_id}`:d.decision?`决定版本 ${d.decision.decision_id}`:d.meeting? `会议期间 ${d.meeting.candidate_id}`:`任务 ${d.job_id}`}</p><p>{d.status==='submitted'?`已提交${system}；不能据此确认用户已看见`:d.status==='failed'?'提交或回调失败；不会自动重发':'提交结果未知；不会自动重发'}；{d.activated?'收到本次进程点击回调':'未取得点击回执'}；{d.history==='present'?'当前系统历史存在（不等于用户已看见）':d.history==='absent'?'当前系统历史不存在（不推定是否曾显示）':'系统历史无法核对'}</p>{d.failed&&<p role="alert">{d.failed}</p>}{d.activation_error&&<p role="alert">{d.activation_error}</p>}</article>)}{error&&<p role="alert">{error}</p>}</section>;
}
