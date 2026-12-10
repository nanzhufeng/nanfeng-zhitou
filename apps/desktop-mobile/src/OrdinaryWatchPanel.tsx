import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {OrdinaryTaskDirectory} from './OrdinaryTaskDirectory';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {watchStateLabel} from './watchPresentation';
import {researchTime} from './researchPresentation';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import {ResearchSelect} from './ResearchSelect';
import {WorkspaceListToolbar,WorkspaceListEmpty} from './WorkspaceListLayout';
import './ordinary-watch-workspace.css';
import {useEffect,useId,useRef,useState} from 'react';
import {WatchNotificationHandlingHistory} from './WatchNotificationHandlingHistory';
import type {LedgerResponse,Security} from './Ledger';
import type {WatchPreview,WatchView,WatchNotificationTarget} from './WatchPanel';
import {WatchNotificationAction,WatchResearchRoots,WatchOpportunityAnchor} from './WatchPanel';
import type {ValuationView} from './ValuationPanel';
import {useJournalDraft} from './JournalDraftState';
import {readOrdinaryWatchSelection,writeOrdinaryWatchSelection,clearOrdinaryWatchSelection} from './ordinaryWatchSelection';

const canonical=(value:any):string=>JSON.stringify(value,(_key,item)=>item&&typeof item==='object'&&!Array.isArray(item)?Object.fromEntries(Object.keys(item).sort().map(k=>[k,item[k]])):item);
const Json=({value}:{value:unknown})=><pre className="opportunity-report">{JSON.stringify(value,null,2)}</pre>;

// The normal public presentation consumes the original Core/storage job, run and inbox DTOs.
export function OrdinaryWatchPanel({readonly=false,securities,request,displayScope,inbox=false,active=true,notificationTarget}:{notificationTarget?:WatchNotificationTarget|null;inbox?:boolean;active?:boolean;readonly?:boolean;securities:Security[];request:(operation:Record<string,unknown>)=>Promise<LedgerResponse>;displayScope?:string}){
 const noticeReading=useWorkspaceSourceReading<{jobId:string;notificationId?:string},HTMLElement>({active,scope:JSON.stringify([displayScope,inbox])});
 const root=noticeReading.root,noticeDetail=noticeReading.reader,noticeDetailOpen=noticeReading.reading!==null;
 const [taskFilter,setTaskFilter]=useState('');
 const [creating,setCreating]=useState(false);
 const createPanel=useId();
 const closeNotice=noticeReading.close;
 function openNotice(id:string,notificationId:string|undefined,trigger:HTMLElement){
  if(!active)return false;
  const matches=view?.reports.filter(item=>item.job.id===id)??[];
  if(matches.length!==1||(notificationId!==undefined&&matches[0].notifications.filter((item:any)=>item.id===notificationId&&item.job_id===id).length!==1)){setError('提醒与当前任务不匹配，请重新读取本地记录。');return false;}
  chooseTask(id);noticeReading.open({jobId:id,notificationId},trigger);return true;
 }
 useEffect(()=>setTaskFilter(''),[displayScope,inbox]);
 const readonlyRef=useRef(readonly);readonlyRef.current=readonly;
 const [view,setView]=useState<WatchView|null>(null),[entity,setEntity]=useState(''),[values,setValues]=useState<ValuationView|null>(null),[valuation,setValuation]=useState(''),[observation,setObservation]=useState(''),[taskKey,setTaskKey]=useState('公开资料本地跟踪'),[interval,setInterval]=useState('60000'),[allowed,setAllowed]=useState(false),[sourceDecision,setSourceDecision]=useState(''),[decisions,setDecisions]=useState<any[]>([]),[selected,setSelected]=useState(()=>readOrdinaryWatchSelection(displayScope)),[reason,setReason]=useState(''),[preview,setPreview]=useState<WatchPreview|null>(null),[checked,setChecked]=useState(false),[busy,setBusy]=useState(false),[uncertain,setUncertain]=useState(false),[error,setError]=useState('');
 const [baseline,setBaseline]=useState(JSON.stringify(['','','','','公开资料本地跟踪','60000',false,'']));
 const signature=JSON.stringify([entity,valuation,observation,sourceDecision,taskKey,interval,allowed,reason]);
 useJournalDraft(!readonly&&(!!preview||signature!==baseline),!readonly&&uncertain,'公开资料跟踪草稿',preview?.command.kind==='handle_notification'?'alerts':'tasks');
 useEffect(()=>{if(readonly){setPreview(null);setChecked(false);setUncertain(false);}},[readonly]);
 const readGeneration=useRef(0);
 const [loadedNotificationTarget,setLoadedNotificationTarget]=useState<WatchNotificationTarget|null>(null),appliedNotificationTarget=useRef<WatchNotificationTarget|null>(null);
 const report=view?.reports.find(r=>r.job.id===(noticeReading.reading?.jobId??selected));
 const notificationMatches=report?.notifications.filter((item:any)=>item.id===noticeReading.reading?.notificationId&&item.job_id===report.job.id)??[];
 const selectedNotification=notificationMatches.length===1?notificationMatches[0]:null;
 const sourceKey=JSON.stringify([displayScope,noticeReading.reading?.jobId,noticeReading.reading?.notificationId]);
 const sourceGeneration=useRef(0),sourceContext=useRef({sourceKey,active});sourceContext.current={sourceKey,active};
 const [noticeSource,setNoticeSource]=useState<{key:string;view:ValuationView}|null>(null);
 useEffect(()=>{sourceGeneration.current++;setNoticeSource(null);return()=>{sourceGeneration.current++;}},[sourceKey,active]);
 async function readNoticeSource(){
  if(!active||!report)return;
  const key=sourceKey,scope=report.job.scope,issued=++sourceGeneration.current;
  setNoticeSource(null);
  let response:LedgerResponse;
  try{response=await request({action:'valuation_view',selection:{catalog:scope.catalog,entity:scope.entity}});}catch(error){
   if(issued!==sourceGeneration.current||sourceContext.current.sourceKey!==key||!sourceContext.current.active)return;
   throw error;
  }
  if(issued!==sourceGeneration.current||sourceContext.current.sourceKey!==key||!sourceContext.current.active)return;
  const value=response.valuation_view;
  if(!value||value.scope.owner!==scope.owner||value.scope.catalog!==scope.catalog||value.scope.entity!==scope.entity)throw Error('提醒研究来源范围无法核实，请重新读取原记录。');
  setNoticeSource({key,view:value});
 }
 const currentNoticeSource=noticeSource?.key===sourceKey?noticeSource.view:null;
 const filteredReports=view?.reports.filter(item=>!taskFilter||item.job.id===taskFilter)??[];
 useEffect(()=>{if(view&&taskFilter&&!view.reports.some(item=>item.job.id===taskFilter))setTaskFilter('')},[view,taskFilter]);
 function chooseTask(id:string){setSelected(id);if(!id)clearOrdinaryWatchSelection(displayScope);}
 useEffect(()=>{if(report)writeOrdinaryWatchSelection(displayScope,report.job.id);},[displayScope,report]);
 async function read(){const issued=++readGeneration.current;const response=await request({action:'watch_view'});if(issued!==readGeneration.current)throw Error('本地跟踪读取已被较新的读取替换，未采用旧回包。');if(!response.watch_view)throw Error('本地跟踪读取缺少回执。');setView(response.watch_view);return response.watch_view;}
 async function act(action:()=>Promise<void>){if(busy)return;setBusy(true);setError('');try{await action();}catch(e){setError(e instanceof Error?e.message:String(e));}finally{setBusy(false);}}
 useEffect(()=>{if(!active)return;setError('');setLoadedNotificationTarget(null);let disposed=false;const issued=++readGeneration.current;void request({action:'watch_view'}).then(r=>{if(!disposed&&issued===readGeneration.current){if(r.watch_view){setView(r.watch_view);setLoadedNotificationTarget(notificationTarget??null);}else setError('本地提醒读取缺少回执。');}}).catch(e=>{if(!disposed&&issued===readGeneration.current)setError(e instanceof Error?e.message:String(e));});return()=>{disposed=true;readGeneration.current++;};},[request,active,notificationTarget]);
 useEffect(()=>{
  if(!notificationTarget){appliedNotificationTarget.current=null;return;}
  if(!active||!inbox||loadedNotificationTarget!==notificationTarget||appliedNotificationTarget.current===notificationTarget||!root.current)return;
  appliedNotificationTarget.current=notificationTarget;
  openNotice(notificationTarget.job_id,notificationTarget.notification_id,root.current);
 },[notificationTarget,loadedNotificationTarget,view,active,inbox]);
 async function prepare(command:Record<string,unknown>){if(readonlyRef.current)throw Error('只读恢复资料不能创建观察动作。');const r=await request({action:'watch_prepare',command});if(readonlyRef.current)return;if(!r.watch_preview)throw Error('本地跟踪预览缺少回执。');setPreview(r.watch_preview);setChecked(false);}
 async function finish(publish:boolean){
  if(!preview||readonlyRef.current)return;const p=preview;
  if(publish)setUncertain(true);
  const response=await request({action:'watch_confirm',token:p.token,publish,confirmed:publish&&checked});
  if(publish){if((response as any).watch_saved_job_id!==p.report.job.id||(response as any).watch_saved_review_fingerprint!==p.review_fingerprint)throw Error('保存回执无法精确核实，请读取保存结果。');chooseTask(p.report.job.id);}
  else if((response as any).watch_cancelled_token!==p.token)throw Error('取消回执不匹配，预览保留。');
  setPreview(null);setChecked(false);setUncertain(false);if(publish){setReason('');setAllowed(false);setBaseline(JSON.stringify([entity,valuation,observation,sourceDecision,taskKey,interval,false,'']));}await read();
 }
 async function recover(){
  if(!preview)return;const current=await read();const expected=(preview as any).additions as any[];const handling=(preview as any).handling;
  const complete=handling?current.handling?.some(h=>canonical(h)===canonical(handling)):expected?.length>0&&expected.every(f=>current.facts.some(v=>canonical(v)===canonical(f)));
  if(!complete)throw Error('尚未读取到全部精确保存事实；保留结果未知，不重发保存。');
  chooseTask(preview.report.job.id);setPreview(null);setChecked(false);setUncertain(false);setReason('');setAllowed(false);setBaseline(JSON.stringify([entity,valuation,observation,sourceDecision,taskKey,interval,false,'']));
 }
 return <section ref={root} className="ordinary-watch-workspace workspace-form-layout" data-watch-mode={inbox?'inbox':'tasks'} aria-label="公开资料本地跟踪">
  {inbox?<WorkspaceContentHeading hidden={noticeDetailOpen} icon="bell" title="提醒记录" description="已保存的本地提醒与处理记录。"/>:
   <header hidden={noticeDetailOpen} className="background-task-toolbar">
    <h2>观察任务</h2>
    <div className="background-task-actions">
     <button type="button" className="background-task-icon" aria-label="刷新观察任务" title="刷新观察任务" disabled={busy||uncertain||!!preview} onClick={()=>void act(async()=>{await read();})}><WorkspaceIcon name="sync"/></button>
     {!readonly&&<button type="button" className="background-task-create" aria-expanded={creating} aria-controls={createPanel} disabled={busy||uncertain||!!preview} onClick={()=>setCreating(value=>!value)}><WorkspaceIcon name={creating?'close':'plus'}/>{creating?'收起表单':'新建任务'}</button>}
    </div>
   </header>}
  {readonly&&<p role="status">只读恢复资料，可查看任务及原提醒记录。</p>}
  {error&&<p role="alert">{error}</p>}
  {busy&&<p role="status">正在核对本地跟踪…</p>}
  {inbox&&<div hidden={noticeDetailOpen}><WorkspaceListToolbar className="ordinary-watch-list-toolbar">
   <label>相关任务<ResearchSelect label="公开跟踪任务" value={taskFilter} disabled={busy||!!preview||uncertain} onValueChange={setTaskFilter}><option value="">全部任务</option>{view?.reports.map(item=><option key={item.job.id} value={item.job.id}>{item.job.task_key}</option>)}</ResearchSelect></label>
   <div><button disabled={busy} onClick={()=>void act(async()=>{await read();})}>读取任务与提醒</button></div>
  </WorkspaceListToolbar></div>}
  {!inbox&&!readonly&&<div id={createPanel} className="ordinary-watch-create background-task-form" hidden={!creating||noticeDetailOpen}>
   <h3>新建观察任务</h3>
   {securities.length===0&&<p>暂无可选证券。请先在自选中添加证券。</p>}
   <WorkspaceFormSection title="资料范围"><label>公开证券<select aria-label="公开跟踪证券" disabled={busy||!!preview||uncertain} value={entity} onChange={e=>{setEntity(e.target.value);setValues(null);setValuation('');setObservation('');setSourceDecision('');setDecisions([]);}}><option value="">选择证券</option>{securities.map(s=><option key={s.instrument} value={s.instrument}>{s.symbol} · {s.name}</option>)}</select></label>
   </WorkspaceFormSection><WorkspaceFormActions><button disabled={busy||!entity||!!preview||uncertain} onClick={()=>void act(async()=>{const security=securities.find(s=>s.instrument===entity)!;const r=await request({action:'valuation_view',selection:{catalog:security.catalog,entity}});if(!r.valuation_view||r.valuation_view.scope.entity!==entity)throw Error('公开估值来源范围无法核实。');const d=await request({action:'typed_decision_view'});setDecisions(d.typed_decision_view?.decisions.filter(d=>d.draft.instrument===entity&&d.draft.valuation_ids.length===1)??[]);setValues(r.valuation_view);})}>读取正式估值与观察</button></WorkspaceFormActions>
   {values&&<><WorkspaceFormSection title="跟踪来源"><label>本人决定来源（可选）<select aria-label="公开跟踪本人决定" disabled={busy||!!preview||uncertain} value={sourceDecision} onChange={e=>{const d=decisions.find(d=>d.id===e.target.value);setSourceDecision(e.target.value);if(d){setValuation(d.draft.valuation_ids[0]);setObservation(d.draft.opportunity_id??'');}}}><option value="">从所选公开观察建立</option>{decisions.map(d=><option key={d.id} value={d.id}>{d.draft.body.title} · v{d.version}</option>)}</select></label><label>正式估值<select aria-label="公开跟踪估值" disabled={busy||!!preview||uncertain||!!sourceDecision} value={valuation} onChange={e=>{setValuation(e.target.value);setObservation('');}}><option value="">选择发布版本</option>{values.facts.filter(f=>f.kind==='publication').map(f=><option key={f.value.id} value={f.value.id}>{f.value.id}</option>)}</select></label>
   <label>精确观察<select aria-label="公开跟踪观察" disabled={busy||!valuation||!!preview||uncertain||!!sourceDecision} value={observation} onChange={e=>setObservation(e.target.value)}><option value="">不绑定观察</option>{values.reports.filter(r=>r.valuation.id===valuation).map(r=><option key={r.observation.id} value={r.observation.id}>{r.observation.id} · {r.status}</option>)}</select></label>
   </WorkspaceFormSection><WorkspaceFormSection title="执行设置"><label>任务名称<input aria-label="公开跟踪任务键" disabled={busy||!!preview||uncertain} value={taskKey} onChange={e=>setTaskKey(e.target.value)}/></label><label>间隔（毫秒）<input aria-label="公开跟踪间隔" disabled={busy||!!preview||uncertain} value={interval} onChange={e=>setInterval(e.target.value)}/></label>
   <p>设备休眠或应用关闭时，观察任务可能暂停。</p>
   </WorkspaceFormSection><label><input type="checkbox" aria-label="同意公开资料本地评估" disabled={busy||!!preview||uncertain} checked={allowed} onChange={e=>setAllowed(e.target.checked)}/>同意比较所选本机公开资料，外部费用为零</label>
   <WorkspaceFormActions><button disabled={busy||!valuation||!allowed||!!preview||uncertain} onClick={()=>void act(()=>prepare(sourceDecision?{kind:'create_from_decision',decision_id:sourceDecision,task_key:taskKey,interval_ms:Number(interval)}:{kind:'create',valuation_id:valuation,opportunity_observation:observation||null,task_key:taskKey,interval_ms:Number(interval),utc_offset_minutes:0,budget:'0',reservation:'0',allow_evaluation:true}))}>预览建立本地跟踪</button></WorkspaceFormActions></>}
  </div>}
  {!noticeDetailOpen&&!inbox&&!view&&!busy&&!error&&<WorkspaceListEmpty className="background-task-empty" icon="note"><p>正在读取观察任务…</p></WorkspaceListEmpty>}
  {!noticeDetailOpen&&view&&!inbox&&!view.reports.length&&!creating&&<WorkspaceListEmpty className="background-task-empty" icon="note"><p>暂无观察任务</p></WorkspaceListEmpty>}
  {view&&!inbox&&view.reports.length>0&&<div hidden={noticeDetailOpen}><OrdinaryTaskDirectory view={view} selected={selected} blocked={busy||!!preview||uncertain} onOpen={(id,trigger)=>openNotice(id,undefined,trigger)}/></div>}
  {view&&<>
  <section hidden={!inbox||noticeDetailOpen} aria-label="本地提醒收件箱">
   {!filteredReports.some(item=>item.notifications.length)&&<WorkspaceListEmpty className="ordinary-reminder-empty" icon="note"><p>{taskFilter?'当前任务没有本地观察提醒。':'当前没有本地观察提醒。'}</p></WorkspaceListEmpty>}
   {filteredReports.flatMap(r=>r.notifications.map((n:any)=><article key={JSON.stringify([r.job.id,n.id])} className="ordinary-reminder-row"><div><h4>{n.title}</h4><p>{r.job.task_key}</p></div><p className="ordinary-reminder-cutoff"><small>数据截止</small><span>{researchTime(n.data_cutoff_ms)}</span></p><WorkspaceFormActions><button disabled={busy||!!preview||uncertain} onClick={event=>openNotice(r.job.id,n.id,event.currentTarget)}>查看冻结详情</button><button disabled={readonly||busy||!!preview||uncertain} onClick={event=>{if(openNotice(r.job.id,n.id,event.currentTarget))void act(()=>prepare({kind:'handle_notification',job_id:r.job.id,notification_id:n.id,handling_kind:'acknowledge',snoozed_until_ms:null,reason:''}))}}>预览确认已读</button></WorkspaceFormActions></article>))}
  </section>
  <section ref={noticeDetail} hidden={!noticeDetailOpen} aria-label="本地跟踪详情"><WorkspaceSectionHeading title={inbox?selectedNotification?.title??'提醒详情':report?.job.task_key??'任务详情'} onBack={closeNotice} backLabel={inbox?'返回提醒记录':'返回任务记录'}/>
   {report&&(!inbox||selectedNotification)?<>
   <WorkspaceRecordFields rows={inbox?[["相关任务",report.job.task_key],["数据截止",researchTime(selectedNotification.data_cutoff_ms)],["任务状态",watchStateLabel(report.state)],["下次检查",researchTime(report.next_due_ms)]]:[["状态",watchStateLabel(report.state)],["下次检查",researchTime(report.next_due_ms)],["本人决定引用",report.job.source_decision?'已记录引用':'未绑定'],["精确观察引用",report.job.opportunity_observation?'已记录引用':'未绑定']]}/>
   {!inbox&&<p>当前价格和私人资产资料不足时保持未知；完整标识在来源记录中核对。</p>}
   <details><summary>{inbox?'当前提醒与冻结来源':'任务、冻结运行与提醒来源'}</summary><Json value={inbox?{notification:selectedNotification,job:report.job,runs:(report.runs??[]).filter((item:any)=>item.run?.id===selectedNotification.run_id)}:report}/></details>
   <WatchNotificationHandlingHistory view={view} selected={report.job.id} notificationId={inbox?noticeReading.reading?.notificationId:undefined}/>
   {inbox&&selectedNotification&&<>
    <WatchNotificationAction compact notification={selectedNotification} job={report.job} report={report} view={currentNoticeSource} onRead={()=>void act(readNoticeSource)} busy={busy}/>
    {currentNoticeSource&&<details><summary>研究原件与机会记录</summary><WatchResearchRoots job={report.job} view={currentNoticeSource}/><WatchOpportunityAnchor job={report.job} view={currentNoticeSource}/></details>}
   </>}
   <div hidden={inbox}><WorkspaceFormActions><button disabled={readonly||busy||!!preview||uncertain} onClick={()=>void act(()=>prepare({kind:'open',job_id:report.job.id}))}>预览执行本次本地跟踪</button></WorkspaceFormActions>
   <WorkspaceFormSection title="取消跟踪"><label>取消理由<input aria-label="公开跟踪取消理由" disabled={readonly||busy||!!preview||uncertain} value={reason} onChange={e=>setReason(e.target.value)}/></label></WorkspaceFormSection><WorkspaceFormActions><button disabled={readonly||busy||!reason.trim()||!!preview||uncertain} onClick={()=>void act(()=>prepare({kind:'cancel',job_id:report.job.id,reason:reason.trim()}))}>预览取消跟踪任务</button></WorkspaceFormActions></div>
  </>:<p role="status">原记录已不在当前读取结果中，请返回列表重新核对。</p>}</section></>}
  {!readonly&&preview&&<section aria-label="观察动作预览"><h3>冻结观察动作预览 · 尚未写入</h3><p>请核对本次操作与冻结来源。</p><details><summary>动作与来源记录</summary><Json value={preview}/></details><label><input type="checkbox" aria-label="确认冻结观察动作" disabled={busy||uncertain} checked={checked} onChange={e=>setChecked(e.target.checked)}/>本人已核对来源与动作后果</label><button disabled={busy||!checked||uncertain} onClick={()=>void act(()=>finish(true))}>确认本地观察动作</button><button disabled={busy||uncertain} onClick={()=>void act(()=>finish(false))}>取消观察预览</button></section>}
  {uncertain&&<section aria-label="观察保存结果未知"><p>保存结果未知，禁止盲目重发；先读取原事实确认。</p><button disabled={busy} onClick={()=>void act(recover)}>读取保存结果</button></section>}
 </section>;
}
