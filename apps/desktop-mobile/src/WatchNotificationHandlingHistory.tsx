import type {WatchView} from './WatchPanel';
import {researchTime} from './researchPresentation';

export function WatchNotificationHandlingHistory({view,selected,notificationId}:{view:WatchView|null;selected:string;notificationId?:string}){
 const report=view?.reports.find(item=>item.job.id===selected);
 if(!report)return null;
 return <section aria-label="提醒人工处理历史">{report.notifications.filter((notification:{id:string})=>notificationId===undefined||notification.id===notificationId).map((notification:{id:string;title:string})=>{
  const history=(view?.handling??[]).filter(item=>item.job_id===report.job.id&&item.notification_id===notification.id&&item.handled_by===report.job.scope.owner);
  return <details key={notification.id}><summary>{notification.title} · 人工处理历史（{history.length}）</summary><p>仅显示当前任务与同一提醒的本人处理记录；原提醒、来源和金融事实保持不变。</p>{history.length===0?<p>尚无人工处理记录。</p>:history.map(item=><article key={item.id}><p>{item.kind==='acknowledge'?'确认已读':item.kind==='snooze'?'延后':item.kind==='close'?'关闭':'未知处理'} · {researchTime(item.handled_ms)} · 本人处理</p>{item.snoozed_until_ms!==null&&item.snoozed_until_ms!==undefined&&<p>延后截止 {researchTime(item.snoozed_until_ms)}</p>}<p>理由：{item.reason||'此处理未填写理由'}</p><details><summary>原处理记录</summary><pre className="opportunity-report">{JSON.stringify(item,null,2)}</pre></details></article>)}</details>
 })}</section>
}
