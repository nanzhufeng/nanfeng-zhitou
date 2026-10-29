import {MeetingPeriodView} from './MeetingPeriodView';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspacePreviewPanel,useWorkspacePreviewReturn} from './WorkspacePreviewPanel';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {ResearchSelect} from './ResearchSelect';
import './investment-review-layout.css';
import {useEffect,useLayoutEffect,useRef,useState} from "react";
import type {LedgerResponse,Security} from "./Ledger";
import {MeetingWorkflow} from "./MeetingWorkflow";
import type {PortfolioScope,ScopeInventory} from "./FundPortfolioScopePanel";
import {InvestmentReviewBodyView,InvestmentReviewSourceView,type ReviewFrozen} from "./InvestmentReviewPanel";
type Spec={frequency:"monthly"|"quarterly";start_month:string;offset_minutes:number};
type PlanDraft={label:string;scope_id:string;currency:string;calendar:Spec;reason:string};
export type MeetingPlan={id:string;preview_token?:string|null;created_ms:number;algorithm:string;draft:PlanDraft;scope:PortfolioScope;revision?:{parent:string;root:string;version:number}};
type Plan=MeetingPlan;
export type MeetingPeriod={index:number;label:string;calendar_start_ms:number;from_ms:number;to_ms:number;due_ms:number};
type Period=MeetingPeriod;
type ArchiveDraft={plan_id:string;index:number;parent:string|null;review_id:string;summary:string};
type Archive={id:string;preview_token?:string|null;candidate_id:string;version:number;created_ms:number;draft:ArchiveDraft;period:Period;review:ReviewFrozen};
type Candidate={id:string;period:Period;status:string;backfilled:boolean;archive_id:string|null};
type PlanState={plan_id:string;root:string;head:string;version:number;status:"active"|"superseded"|"cancelled"};
type Cancellation={id:string;preview_token?:string|null;created_ms:number;parent:string;root:string;version:number;plan_id:string;reason:string};
export type MeetingView={now_ms:number;plans:Plan[];plan_states:PlanState[];cancellations:Cancellation[];archives:Archive[];selection:{plan_id:string;total:number;due:number;start:number;next:number|null;candidates:Candidate[]}|null};
export type MeetingPreview={token:string;prepared_ms:number;prepared:{kind:"plan";value:{draft:PlanDraft;scope:PortfolioScope}}|{kind:"plan_revision";value:{parent:string;draft:PlanDraft;scope:PortfolioScope}}|{kind:"cancel";value:{parent:string;reason:string;plan:Plan}}|{kind:"archive";value:{draft:ArchiveDraft;period:Period;review:ReviewFrozen}}};
type MeetingSaved={kind:"plan"|"cancelled"|"archive";value:{id:string;preview_token?:string|null}};
function matchesMeetingSave(p:MeetingPreview,s:Plan|Cancellation|Archive){
 if(s.preview_token!==p.token||s.created_ms<p.prepared_ms)return false;
 if(p.prepared.kind==="archive")return "review" in s&&sameJournalValue(s.draft,p.prepared.value.draft)&&sameJournalValue(s.period,p.prepared.value.period)&&sameJournalValue(s.review,p.prepared.value.review);
 if(p.prepared.kind==="cancel"){const v=p.prepared.value;return "plan_id" in s&&"reason" in s&&s.parent===v.parent&&s.reason===v.reason&&s.plan_id===v.plan.id&&s.root===(v.plan.revision?.root??v.plan.id)}
 return "scope" in s&&sameJournalValue(s.draft,p.prepared.value.draft)&&sameJournalValue(s.scope,p.prepared.value.scope)&&(p.prepared.kind!=="plan_revision"||s.revision?.parent===p.prepared.value.parent);
}
const time=(n:number)=>new Date(n).toISOString();
const empty=():PlanDraft=>({label:"",scope_id:"",currency:"CNY",calendar:{frequency:"monthly",start_month:"",offset_minutes:0},reason:""});
function ScopeDetails({scope}:{scope:PortfolioScope}){return <section className="meeting-frozen-source"><p>范围 {scope.label} · 精确ID {scope.id} · 形成于 {time(scope.confirmed_ms)}</p><p>现金/证券账户：{scope.cash_accounts.join("、")||"无"}</p><p>基金组：{scope.groups.map(g=>`${g.label} [${g.id}] · 账户 ${g.account}`).join("；")||"无"}</p></section>}
function PlanDetails({draft,scope}:{draft:PlanDraft;scope:PortfolioScope}){return <section className="meeting-frozen-source"><p>{draft.label} · {draft.calendar.frequency==="monthly"?"自然月":"日历季度"} · 起始 {draft.calendar.start_month} · 报告币种 {draft.currency}</p><p>固定UTC时差 {draft.calendar.offset_minutes} 分钟，不自动调整夏令时。周期结束后的本地00:00到期；历史补列不表示当时已通知。</p><ScopeDetails scope={scope}/><p>计划说明：{draft.reason}</p></section>}
function PeriodDetails({period,calendar}:{period:Period;calendar?:Spec}){return <div className="meeting-period-reading"><MeetingPeriodView calendar={calendar} period={period}/><p>收益查询不含期初端点、包含期末端点；相邻期间连续。</p></div>}

function ArchiveDetails({draft,period,review,request,calendar}:{draft:ArchiveDraft;period:Period;review:ReviewFrozen;calendar?:Spec;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>}){return <section className="meeting-frozen-source"><p>本人会议摘要：{draft.summary}</p><PeriodDetails period={period} calendar={calendar}/><p>引用原复盘第 {review.version} 版；归档保留原缺口和验证状态。</p><details className="investment-review-disclosure"><WorkspaceDisclosureSummary>精确复盘定位</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["复盘标识",review.id]]}/></details><InvestmentReviewBodyView body={review.draft.body}/><InvestmentReviewSourceView sources={review.sources} request={request}/></section>}
function PreviewDetails({prepared,request,calendar}:{prepared:MeetingPreview["prepared"];calendar?:Spec;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>}){if(prepared.kind==="archive")return <ArchiveDetails {...prepared.value} request={request} calendar={calendar}/>;if(prepared.kind==="cancel")return <section className="meeting-frozen-source"><h4>撤销当前会议计划</h4><PlanDetails draft={prepared.value.plan.draft} scope={prepared.value.plan.scope}/><p>父状态 {prepared.value.parent}；理由：{prepared.value.reason}</p><p>停止新增初次归档，已有计划、候选与归档保留，历史归档仍可追加纠错。恢复需要确认新版本。</p></section>;return <section className="meeting-frozen-source">{prepared.kind==="plan_revision"&&<p>追加新计划版本，父状态 {prepared.value.parent}。原日期、范围与已确认归档保留；新候选不自动承接旧归档为已完成。</p>}<PlanDetails draft={prepared.value.draft} scope={prepared.value.scope}/></section>}
import {useJournalDraft} from "./JournalDraftState";
import {sameJournalValue} from "./journalSaveReceipt";
export function MeetingCalendarPanel({readonly,securities,request,targetCandidateId,targetPlanId,targetPeriodIndex,targetRevision}:{readonly:boolean;securities:Security[];request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;targetCandidateId?:string|null;targetPlanId?:string|null;targetPeriodIndex?:number|null;targetRevision?:number}){
 const savedId=useRef<string|null>(null);
 const [view,setView]=useState<MeetingView|null>(null),[inventory,setInventory]=useState<ScopeInventory|null>(null),[draft,setDraft]=useState<PlanDraft>(empty),[offset,setOffset]=useState(""),[archive,setArchive]=useState<ArchiveDraft|null>(null),[reviews,setReviews]=useState<ReviewFrozen[]>([]),[preview,setPreview]=useState<MeetingPreview|null>(null),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[uncertainToken,setUncertainToken]=useState<string|null>(null),[message,setMessage]=useState("");const queue=useRef<Promise<unknown>>(Promise.resolve()),pending=useRef(0);
 async function run(o:Record<string,unknown>){
  if(['meeting_plan_prepare','meeting_plan_revision_prepare','meeting_plan_cancel_prepare','meeting_archive_prepare'].includes(String(o.action)))rememberMeetingPreviewOrigin();
  if(uncertainToken){setMessage("原会议写入结果未确定，请先按原令牌核对，禁止继续修改会议。");return null}
  pending.current++;setBusy(true);
  const task=queue.current.then(async()=>{
   setMessage("");
   try{
    const r=await request(o);
    if(o.action==="meeting_finish"&&o.publish){
     const saved=(r as LedgerResponse&{meeting_saved?:MeetingSaved|null}).meeting_saved;
     if(!saved||saved.value.preview_token!==o.token||!preview)throw new Error("会议确认回包缺精确令牌事实，请重新读取历史核对");
     savedId.current=saved.value.id;
     const read=await request({action:"meeting_view",plan_id:null,start:null});if(!read.meeting_view)throw Error("会议历史未返回");
     const recorded=[...read.meeting_view.plans,...read.meeting_view.cancellations,...read.meeting_view.archives].find(s=>s.id===saved.value.id);
     if(!recorded||!sameJournalValue(recorded,saved.value)||!matchesMeetingSave(preview,recorded))throw Error("会议精确令牌内容不符");r.meeting_view=read.meeting_view;
    }
    if(r.meeting_view&&!(o.action==="meeting_finish"&&!o.publish))setView(r.meeting_view);
    if(r.summary_scope_inventory)setInventory(r.summary_scope_inventory);
    if(r.investment_review_view)setReviews(r.investment_review_view.history);
    if(r.meeting_preview){setPreview(r.meeting_preview);setConfirmed(false)}
    if(o.action==="meeting_finish"){
     setPreview(null);setConfirmed(false);
     if(o.publish){if(preview)clearSavedMeeting(preview);setMessage("会议记录已保存，原期间复盘与金融事实保持不变。")}else setMessage("已取消，未保存会议记录。")
    }
    return r
   }catch(e){
    if(o.action==="meeting_finish"&&o.publish){setUncertainToken(String(o.token));setMessage(`会议写入结果未确定；请按原令牌核对，勿再次提交：${String(e)}`)}
    else{setPreview(null);setConfirmed(false);setMessage(String(e))}
    return null
   }finally{pending.current--;setBusy(pending.current>0)}
  });queue.current=task.then(()=>undefined,()=>undefined);return task
 }
 async function recover(){
  if(!uncertainToken)return;
  setBusy(true);setMessage("");
  try{
   const r=await request({action:"meeting_view",plan_id:null,start:null});
   if(!r.meeting_view)throw new Error("会议完整历史未返回");
   setView(r.meeting_view);
   const token=uncertainToken;
   const facts=[...r.meeting_view.plans,...r.meeting_view.cancellations,...r.meeting_view.archives];
   const matches=facts.filter(s=>s.preview_token===token);
   const found=matches[0];setConfirmed(false);
   if(matches.length||savedId.current){
    if(matches.length!==1||!preview||!found||savedId.current&&found.id!==savedId.current||!matchesMeetingSave(preview,found)){setMessage("原令牌、保存标识或内容不符，或存在多个匹配记录；保留草稿并禁止重提。");return}
    clearSavedMeeting(preview);setMessage(`已核对原令牌 ${token}：会议记录已保存。`)
   }else{savedId.current=null;setUncertainToken(null);setPreview(null);setMessage(`已完整读取当前身份会议历史，未找到原令牌 ${token}。草稿保留，请重新预览并确认，不要复用旧预览。`)}
  }catch(e){setMessage(`原令牌核对失败，仍禁止再次写入：${String(e)}`)}
  finally{setBusy(false)}
 }
 useEffect(()=>{if(targetCandidateId&&targetPlanId&&targetPeriodIndex!==null&&targetPeriodIndex!==undefined)void run({action:"meeting_view",plan_id:targetPlanId,start:targetPeriodIndex})},[targetCandidateId,targetPlanId,targetPeriodIndex,targetRevision]);
 useEffect(()=>{const selection=view?.selection;if(!targetCandidateId||!selection||selection.plan_id!==targetPlanId||!selection.candidates.some(item=>item.id===targetCandidateId))return;const candidate=[...document.querySelectorAll<HTMLDetailsElement>('details[aria-label^="会议候选 "]')].find(item=>item.getAttribute('aria-label')===`会议候选 ${targetCandidateId}`);const panel=candidate?.closest<HTMLDetailsElement>('details[aria-label="月季投资会议"]');if(panel&&candidate){panel.open=true;candidate.open=true;candidate.scrollIntoView?.({block:"nearest"})}},[targetCandidateId,targetPlanId,targetRevision,view]);
 function clear(){if(preview)void run({action:"meeting_finish",token:preview.token,publish:false,confirmed:false});setPreview(null);setConfirmed(false)}
 function edit(d:PlanDraft){clear();setDraft(d)}
 const [revisionParent,setRevisionParent]=useState<string|null>(null),[cancelReason,setCancelReason]=useState("");
 const calendarRoot=useRef<HTMLDetailsElement>(null),workflowOrigin=useRef<{scroll:number;focus:HTMLElement;candidate:string}|null>(null),returnFromWorkflow=useRef(false);
 const focusArchive=useRef(false);const rememberMeetingPreviewOrigin=useWorkspacePreviewReturn(Boolean(preview),true,calendarRoot,busy||Boolean(uncertainToken),true,'panel');
 const [workflow,setWorkflow]=useState<{plan:Plan;candidate:Candidate}|null>(null);
 useJournalDraft(JSON.stringify(draft)!==JSON.stringify(empty())||Boolean(offset||archive||preview||uncertainToken||revisionParent||cancelReason||workflow),Boolean(uncertainToken));
 function clearSavedMeeting(p:MeetingPreview){savedId.current=null;setUncertainToken(null);setPreview(null);if(p.prepared.kind==="archive")setArchive(null);else if(p.prepared.kind==="cancel")setCancelReason("");else{setDraft(empty());setOffset("");setRevisionParent(null)}}
 const blocked=busy||!!workflow||!!uncertainToken;
 useLayoutEffect(()=>{if(workflow||!returnFromWorkflow.current)return;returnFromWorkflow.current=false;const origin=workflowOrigin.current;workflowOrigin.current=null;const root=calendarRoot.current;if(!origin||!root)return;const main=root.closest('.investment-main');if(main)main.scrollTop=origin.scroll;const focus=root.contains(origin.focus)&&!origin.focus.closest('[hidden]')?origin.focus:[...root.querySelectorAll<HTMLButtonElement>('button[data-meeting-workflow]')].find(button=>button.dataset.meetingWorkflow===origin.candidate);focus?.focus({preventScroll:true})},[workflow]);
 const selected=view?.plans.find(p=>p.id===view.selection?.plan_id),period=view?.selection?.candidates.find(c=>c.period.index===archive?.index)?.period;
 const selectedState=view?.plan_states.find(s=>s.plan_id===selected?.id);
 function revisePlan(){if(!selected||!selectedState)return;clear();setArchive(null);setRevisionParent(selectedState.head);setDraft({...selected.draft,reason:""});setOffset(String(selected.draft.calendar.offset_minutes));void run({action:"summary_scope_view"})}
 function newPlan(){clear();setRevisionParent(null);setDraft(empty());setOffset("")}
 const matches=reviews.filter(r=>{const q=r.sources.returns.report.draft.query;return selected&&period&&q.from_ms===period.from_ms&&q.summary.at_ms===period.to_ms&&q.summary.currency===selected.draft.currency&&q.summary.fund_scope?.id===selected.draft.scope_id});
 useLayoutEffect(()=>{if(workflow||!archive||!focusArchive.current)return;focusArchive.current=false;const root=calendarRoot.current,heading=root?.querySelector<HTMLElement>('.meeting-calendar-form:has([aria-label="会议复盘ID"]) h4'),main=root?.closest('.investment-main');if(main&&heading){const top=main.querySelector('.investment-topbar')?.getBoundingClientRect().bottom??main.getBoundingClientRect().top;main.scrollTop+=heading.getBoundingClientRect().top-top-16;heading.tabIndex=-1;heading.focus({preventScroll:true})}},[workflow,archive]);
 async function openWorkflow(c:Candidate,trigger:HTMLButtonElement){if(preview)await run({action:"meeting_finish",token:preview.token,publish:false,confirmed:false});setArchive(null);workflowOrigin.current={scroll:calendarRoot.current?.closest('.investment-main')?.scrollTop??0,focus:trigger,candidate:c.id};returnFromWorkflow.current=false;setWorkflow({plan:selected!,candidate:c})}
 function openArchive(c:Candidate){focusArchive.current=true;clear();const old=view?.archives.find(a=>a.id===c.archive_id);setArchive({plan_id:selected!.id,index:c.period.index,parent:old?.id??null,review_id:old?.draft.review_id??"",summary:""})}
 const previewPlanId=preview?.prepared.kind==="archive"?preview.prepared.value.draft.plan_id:undefined;const previewCalendar=view?.plans.find(plan=>plan.id===previewPlanId)?.draft.calendar;
 return <details ref={calendarRoot} className="meeting-calendar-workspace workspace-form-layout" aria-label="月季投资会议"><WorkspaceDisclosureSummary>月度／季度投资会议 · 日历与复盘归档</WorkspaceDisclosureSummary><div hidden={Boolean(workflow||preview)}>{uncertainToken&&<p role="alert">原令牌 {uncertainToken} 的会议写入结果未确定。核对完成前，已锁定会议操作。<WorkspaceFormActions><button type="button" disabled={busy} onClick={()=>void recover()}>按原令牌核对会议历史</button></WorkspaceFormActions></p>}<p>读取时补列到期候选，默认从最早未归档期间开始，可翻页查看全部期间。未运行后台通知；候选不等同于已确认会议。</p><WorkspaceFormActions><button disabled={blocked} onClick={()=>void run({action:"meeting_view",plan_id:null,start:null})}>读取会议日历</button></WorkspaceFormActions>{readonly&&<p>恢复工作区只读：可以查看日历和原归档，不能保存。</p>}
 {view&&!readonly&&<fieldset className="meeting-calendar-form" disabled={blocked}><legend>{revisionParent?"追加会议计划新版本":"建立月季日历计划"}</legend><WorkspaceFormSection title="会议计划">{revisionParent&&<><p>基于父状态 {revisionParent}；请填写本次修订理由，旧版本保留。</p><WorkspaceFormActions><button onClick={newPlan}>放弃本次修订，建立新计划</button></WorkspaceFormActions></>}<label>计划名称<input aria-label="会议计划名称" value={draft.label} onChange={e=>edit({...draft,label:e.target.value})}/></label><WorkspaceFormActions><button onClick={()=>void run({action:"summary_scope_view"})}>读取会议组合范围</button></WorkspaceFormActions><label>精确组合范围<ResearchSelect label="会议组合范围" value={draft.scope_id} onValueChange={value=>edit({...draft,scope_id:value})}><option value="">请选择已有明确范围</option>{inventory?.scopes.map(s=><option key={s.id} value={s.id}>{s.label} · {s.id}</option>)}</ResearchSelect></label><label>报告币种<input aria-label="会议报告币种" maxLength={3} value={draft.currency} onChange={e=>edit({...draft,currency:e.target.value.toUpperCase()})}/></label><label>会议频率<ResearchSelect label="会议频率" value={draft.calendar.frequency} onValueChange={value=>edit({...draft,calendar:{...draft.calendar,frequency:value as Spec["frequency"]}})}><option value="monthly">自然月</option><option value="quarterly">日历季度（1/4/7/10月起）</option></ResearchSelect></label><label>起始年月<input aria-label="会议起始年月" type="month" value={draft.calendar.start_month} onChange={e=>edit({...draft,calendar:{...draft.calendar,start_month:e.target.value}})}/></label><label>固定UTC时差（分钟）<input aria-label="会议固定时差" type="number" min={-840} max={840} value={offset} onChange={e=>{clear();setOffset(e.target.value)}}/></label><label>计划说明<textarea aria-label="会议计划说明" value={draft.reason} onChange={e=>edit({...draft,reason:e.target.value})}/></label><WorkspaceFormActions><button disabled={!draft.scope_id||offset.trim()===""||!Number.isInteger(Number(offset))} onClick={()=>void run({action:revisionParent?"meeting_plan_revision_prepare":"meeting_plan_prepare",...(revisionParent?{parent:revisionParent}:{}),draft:{...draft,calendar:{...draft.calendar,offset_minutes:Number(offset)}}})}>预览会议日历计划</button></WorkspaceFormActions></WorkspaceFormSection></fieldset>}
 {view&&<section className="meeting-calendar-section" aria-label="会议候选列表"><label>查看日历<ResearchSelect label="查看会议日历" value={view.selection?.plan_id??""} disabled={blocked} onValueChange={value=>{newPlan();setCancelReason("");setArchive(null);void run({action:"meeting_view",plan_id:value,start:null})}}><option value="">暂无计划</option>{view.plans.map(p=><option key={p.id} value={p.id}>{p.draft.label} · 第 {p.revision?.version??1} 版 · {p.draft.currency} · {p.id}</option>)}</ResearchSelect></label>{selected&&<><PlanDetails draft={selected.draft} scope={selected.scope}/>{selectedState&&<section className="meeting-calendar-section" aria-label="会议计划版本状态"><p>计划第 {selected.revision?.version??1} 版 · {selectedState.status==="active"?"当前有效":selectedState.status==="cancelled"?"已撤销":"历史已替代"} · 原链 {selectedState.root} · 当前状态版本 {selectedState.version}</p>{selectedState.status!=="active"&&<p>此版本不接收新的初次归档；已确认的历史归档仍可按原期间追加纠错。</p>}{!readonly&&selectedState.status!=="superseded"&&<WorkspaceFormActions><button disabled={blocked} onClick={revisePlan}>{selectedState.status==="cancelled"?"恢复为新计划版本":"修订会议计划"}</button></WorkspaceFormActions>}{!readonly&&selectedState.status==="active"&&<fieldset className="meeting-calendar-form" disabled={blocked}><legend>撤销当前计划，保留历史</legend><WorkspaceFormSection title="撤销当前计划"><label>撤销理由<textarea aria-label="会议计划撤销理由" value={cancelReason} onChange={e=>{clear();setCancelReason(e.target.value)}}/></label><WorkspaceFormActions><button disabled={!cancelReason.trim()} onClick={()=>void run({action:"meeting_plan_cancel_prepare",parent:selectedState.head,reason:cancelReason})}>预览撤销会议计划</button></WorkspaceFormActions></WorkspaceFormSection></fieldset>}{view.cancellations.filter(c=>c.root===selectedState.root).map(c=><details key={c.id} aria-label={`计划撤销 ${c.id}`}><WorkspaceDisclosureSummary>撤销记录 · 状态第 {c.version} 版 · {time(c.created_ms)}</WorkspaceDisclosureSummary><p>{c.reason} · 原计划 {c.plan_id} · 原父状态 {c.parent}。后续恢复不会删除此记录。</p></details>)}</section>}<p>计划创建于 {time(selected.created_ms)}。状态截至 {time(view.now_ms)}；总期间 {view.selection!.total}，已到期 {view.selection!.due}，本页从第 {view.selection!.start+1} 期开始。</p><WorkspaceFormActions><button disabled={blocked} onClick={()=>{clear();setArchive(null);void run({action:"meeting_view",plan_id:selected.id,start:0})}}>从起始期间读取</button></WorkspaceFormActions><WorkspaceFormActions><button disabled={blocked||view.selection!.start===0} onClick={()=>{clear();setArchive(null);void run({action:"meeting_view",plan_id:selected.id,start:Math.max(0,view.selection!.start-24)})}}>上一页期间</button></WorkspaceFormActions><WorkspaceFormActions><button disabled={blocked||view.selection!.next===null} onClick={()=>{clear();setArchive(null);void run({action:"meeting_view",plan_id:selected.id,start:view.selection!.next})}}>下一页期间</button></WorkspaceFormActions>{view.selection!.candidates.map(c=><details key={c.id} aria-label={`会议候选 ${c.id}`}><WorkspaceDisclosureSummary>{c.period.label} · {c.status==="pending"?"期间尚未结束":c.status==="due"?"已到期，待本人归档":"已有归档"}</WorkspaceDisclosureSummary><PeriodDetails period={c.period} calendar={selected.draft.calendar}/><p>候选 {c.id} · {c.backfilled?"计划创建后历史补列，未在当时通知":"按已保存日历计算"}</p><p>从本候选开始可自动携带范围、币种和期间完成收益与本人复盘；已有完全匹配的复盘也可直接归档。</p>{!readonly&&<><WorkspaceFormActions><button disabled={blocked||c.status==="pending"||(selectedState?.status!=="active"&&!c.archive_id)} data-meeting-workflow={c.id} onClick={event=>void openWorkflow(c,event.currentTarget)}>开始本期复盘流程</button></WorkspaceFormActions><WorkspaceFormActions><button disabled={blocked||c.status==="pending"||(selectedState?.status!=="active"&&!c.archive_id)} onClick={()=>openArchive(c)}>{c.archive_id?"追加本期会议修订":"填写本期会议归档"}</button></WorkspaceFormActions></>}</details>)}</>}</section>}
 </div>
 {workflow&&!readonly&&<MeetingWorkflow key={workflow.candidate.id} plan={workflow.plan} period={workflow.candidate.period} securities={securities} request={request} onExit={async()=>{const r=await run({action:"meeting_view",plan_id:workflow.plan.id,start:workflow.candidate.period.index});if(r){returnFromWorkflow.current=true;setWorkflow(null)}}} onReview={r=>{setReviews(v=>[...v.filter(x=>x.id!==r.id),r]);focusArchive.current=true;setArchive({plan_id:workflow.plan.id,index:workflow.candidate.period.index,parent:workflow.candidate.archive_id,review_id:r.id,summary:""});workflowOrigin.current=null;returnFromWorkflow.current=false;setWorkflow(null);setMessage("本期复盘已确认并回填，请核对会议摘要后单独预览归档。")}}/>}
 {archive&&!readonly&&<fieldset hidden={Boolean(preview)} className="meeting-calendar-form" disabled={blocked}><legend>归档已有本人期间复盘</legend><WorkspaceFormSection title="会议归档"><WorkspaceFormActions><button onClick={()=>void run({action:"investment_review_view"})}>读取匹配期间复盘</button></WorkspaceFormActions><label>匹配复盘<ResearchSelect label="会议匹配复盘" value={archive.review_id} onValueChange={value=>{clear();setArchive({...archive,review_id:value})}}><option value="">选择完全匹配的已确认复盘</option>{matches.map(r=><option key={r.id} value={r.id}>{r.draft.body.title} · 第 {r.version} 版 · {r.id}</option>)}</ResearchSelect></label><label>精确复盘ID<input aria-label="会议复盘ID" value={archive.review_id} onChange={e=>{clear();setArchive({...archive,review_id:e.target.value.trim()})}}/></label><label>本人会议摘要<textarea aria-label="本人会议摘要" value={archive.summary} onChange={e=>{clear();setArchive({...archive,summary:e.target.value})}}/></label><WorkspaceFormActions><button disabled={!archive.review_id} onClick={()=>void run({action:"meeting_archive_prepare",draft:archive})}>预览本期会议归档</button></WorkspaceFormActions></WorkspaceFormSection></fieldset>}
 {preview&&!readonly&&<WorkspacePreviewPanel label="会议记录预览" title="会议记录预览" confirmation={<label><input type="checkbox" aria-label="确认会议记录" disabled={blocked} checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>我已核对范围、币种、期间边界及原复盘</label>} actions={<><button disabled={blocked||!confirmed} onClick={()=>void run({action:"meeting_finish",token:preview.token,publish:true,confirmed})}>确认保存会议记录</button><button disabled={blocked} onClick={()=>void run({action:"meeting_finish",token:preview.token,publish:false,confirmed:false})}>取消会议预览</button></>}> <PreviewDetails prepared={preview.prepared} request={request} calendar={previewCalendar}/></WorkspacePreviewPanel>}
 {view&&<section className="meeting-calendar-section" hidden={Boolean(workflow||preview)} aria-label="会议归档历史">{view.archives.filter(a=>!selected||a.draft.plan_id===selected.id).map(a=><details key={a.id} aria-label={`会议归档 ${a.id}`}><WorkspaceDisclosureSummary>{a.period.label} · 归档第 {a.version} 版 · {a.id}</WorkspaceDisclosureSummary><p>本人归档于 {time(a.created_ms)} · 候选 {a.candidate_id}</p><ArchiveDetails draft={a.draft} period={a.period} review={a.review} request={request} calendar={view.plans.find(plan=>plan.id===a.draft.plan_id)?.draft.calendar}/></details>)}</section>}{message&&<p role="status">{message}</p>}</details>
}
