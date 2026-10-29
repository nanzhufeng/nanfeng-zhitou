import {useEffect,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import type {LedgerResponse} from './Ledger';
import type {HomeResearchSource} from './HomeResearchRecords';
import type {WatchNotificationTarget,WatchView} from './WatchPanel';
import {HomeReminderRows} from './HomePageView';
import {isActiveReminder} from './reminderPresentation';

type Item={target:WatchNotificationTarget;title:string;createdMs:number};
function records(view:WatchView,now:number):Item[]{
 if(!Array.isArray(view.reports)||!Array.isArray(view.handling))throw Error('提醒读取缺少完整记录。');
 const jobs=new Set<string>(),notifications=new Set<string>(),result:Item[]=[];
 for(const report of view.reports){
  const job=report.job;
  if(!job?.id||!job.scope?.owner||jobs.has(job.id)||!Array.isArray(report.notifications))throw Error('提醒任务范围无法核实。');
  jobs.add(job.id);
  for(const n of report.notifications){
   const id=JSON.stringify([job.id,n.id]);
   if(typeof n.id!=='string'||!n.id||notifications.has(id)||n.job_id!==job.id||typeof n.title!=='string'||!Number.isSafeInteger(n.created_ms))throw Error('提醒与任务归属无法核实。');
   notifications.add(id);
   const latest=view.handling.filter(h=>h.job_id===job.id&&h.notification_id===n.id&&h.handled_by===job.scope.owner).at(-1);
   if(isActiveReminder(latest?{choice:latest.kind,snoozed_until_ms:latest.snoozed_until_ms}:undefined,now))result.push({target:{job_id:job.id,notification_id:n.id},title:n.title,createdMs:n.created_ms});
  }
 }
 return result.sort((a,b)=>b.createdMs-a.createdMs||JSON.stringify(a.target).localeCompare(JSON.stringify(b.target))).slice(0,2);
}
export function HomeReminderRecords({source,onOpen}:{source:Pick<HomeResearchSource,'namespace'|'sourceId'|'known'|'active'>;onOpen:(target:WatchNotificationTarget)=>void}){
 const key=JSON.stringify([source.namespace,source.sourceId,source.known]);
 const [state,setState]=useState<{key:string;items:Item[];loading:boolean;failed:boolean}>({key,items:[],loading:true,failed:false});
 useEffect(()=>{
  if(source.active===false)return;
  let current=true;
  setState(old=>({key,items:old.key===key?old.items:[],loading:true,failed:false}));
  void(async()=>{
   try{
    if(!source.known||!isTauri())throw Error('普通提醒来源尚未核实。');
    const response=await invoke<LedgerResponse>('ordinary_research_action',{request:{namespace:source.namespace,security:null,operation:{action:'watch_view'}}});
    if(!current)return;
    if(!response.watch_view)throw Error('提醒读取缺少回执。');
    const items=records(response.watch_view,Date.now());
    if(current)setState({key,items,loading:false,failed:false});
   }catch{if(current)setState(old=>({key,items:old.key===key?old.items:[],loading:false,failed:true}));}
  })();
  return()=>{current=false};
 },[key,source.active]);
 const items=state.key===key?state.items:[],loading=state.key!==key||state.loading;
 return <div className="home-reminder-records" aria-busy={loading}>
  <HomeReminderRows items={items.map(item=>({id:JSON.stringify(item.target),title:item.title,icon:'file',onOpen:()=>onOpen(item.target)}))}/>
  {loading&&!items.length?<p className="home-unavailable" role="status">正在读取提醒…</p>:state.key===key&&state.failed?<p className="home-unavailable" role="status">提醒读取失败{items.length?'，显示上次读取的记录。':'，请进入全部提醒重试。'}</p>:!items.length?<p className="home-unavailable">当前没有本地观察提醒。</p>:null}
 </div>;
}
