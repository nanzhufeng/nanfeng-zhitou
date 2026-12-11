import {meetingPeriodLabel} from './meetingPeriodRead';
import {formatWorkspaceTime} from './workspaceTime';
import {useCallback,useEffect,useLayoutEffect,useRef,useState,type ReactNode} from 'react';
import type {LedgerResponse,Security} from './Ledger';
import {TypedDecisionPanel,type DecisionReferenceSeed,type FrozenResearchTarget} from './TypedDecisionPanel';
import {OrdinaryReviewPanel} from './OrdinaryReviewPanel';
import {JournalPageView,type JournalIndexRecord,type JournalIndexStatus,type JournalRecordKind} from './JournalPageView';
import {useResearchWorkspaceTools} from './ResearchWorkspaceTools';
import {useMobileBack} from './mobileBack';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import './WorkspaceResearchDetail.css';
import './workspace-form-layout.css';
export type JournalRelatedScope=Pick<Security,'catalog'|'instrument'|'name'>;
export function JournalPageWorkspace({active,heading,readonly,securities,request,seed,reviewSeed,onStartReview,onChooseSecurity,related,entryRevision,onOpenResearch}:{active:boolean;heading:ReactNode;related?:JournalRelatedScope;entryRevision?:number;onOpenResearch?:(target:FrozenResearchTarget)=>void;readonly:boolean;securities:Security[];request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;seed?:DecisionReferenceSeed|null;reviewSeed?:{decisionId:string;revision:number}|null;onStartReview:(id:string)=>void;onChooseSecurity:()=>void}){
 const redesigned=Boolean(useResearchWorkspaceTools());
 const [reviewKind,setReviewKind]=useState<{kind:'review'|'meeting'}|null>(null);
 const [allSecurities,setAllSecurities]=useState(false);
 const [logTask,setLogTask]=useState<'edit'|'read'>('edit'),[reviewTask,setReviewTask]=useState<'edit'|'read'>('edit');
 const [editOrigin,setEditOrigin]=useState<{main:HTMLElement|null;scroll:number;focus:HTMLElement|null}|null>(null),[editKind,setEditKind]=useState<'new'|'revision'|'reference'>('new'),[editRevision,setEditRevision]=useState(0);
 const returningToRead=useRef(false),returningFromReview=useRef(false);
 const reviewOrigin=useRef<{page:'log'|'review';main:HTMLElement|null;scroll:number;focus:HTMLElement|null}|null>(null);
 const [page,setPage]=useState<'index'|'log'|'review'>('index'),[filter,setFilter]=useState('all'),[query,setQuery]=useState(''),[readRevision,setReadRevision]=useState(0);
 const [logs,setLogs]=useState<JournalIndexRecord[]|null>(null),[reviews,setReviews]=useState<JournalIndexRecord[]|null>(null);
 const [logStatus,setLogStatus]=useState<JournalIndexStatus>({busy:false,message:''}),[reviewStatus,setReviewStatus]=useState<JournalIndexStatus>({busy:false,message:''});
 const [decisionTarget,setDecisionTarget]=useState<{id:string;revision:number}|null>(null);
 const index=useRef<HTMLDivElement>(null),workbench=useRef<HTMLDivElement>(null),origin=useRef<{main:HTMLElement|null;scroll:number;focus:HTMLElement|null}|null>(null),readingTarget=useRef<string|undefined>(undefined);
 const receiveLogs=useCallback((rows:JournalIndexRecord[])=>setLogs(rows),[]),receiveReviews=useCallback((rows:JournalIndexRecord[])=>setReviews(rows),[]);
 const receiveLogStatus=useCallback((status:JournalIndexStatus)=>setLogStatus(status),[]),receiveReviewStatus=useCallback((status:JournalIndexStatus)=>setReviewStatus(status),[]);
 function back(){if(page==='review'&&reviewOrigin.current){returningFromReview.current=true;setPage(reviewOrigin.current.page);if(reviewOrigin.current.page==='review')setReviewTask('read');return;}if(page==='log'&&logTask==='edit'&&editOrigin){returningToRead.current=true;setLogTask('read');return;}setEditOrigin(null);setPage('index')}
 function beginLogEdit(previous?:{focus:HTMLElement|null;scroll:number}|null,kind:'new'|'revision'|'reference'='reference'){
  if(kind==='new')setEditOrigin(null);
  else if(logTask==='read'){const main=workbench.current?.closest<HTMLElement>('.investment-main')??null;setEditOrigin({main,scroll:previous?.scroll??main?.scrollTop??0,focus:previous?.focus?.isConnected?previous.focus:document.activeElement instanceof HTMLElement?document.activeElement:null});}
  setEditKind(kind);setLogTask('edit');setEditRevision(n=>n+1);
 }
 function startReview(id:string){setReviewKind(null);const main=workbench.current?.closest<HTMLElement>('.investment-main')??null;reviewOrigin.current={page:'log',main,scroll:main?.scrollTop??0,focus:document.activeElement instanceof HTMLElement?document.activeElement:null};onStartReview(id);setReviewTask('edit');setPage('review')}
 function beginReviewEdit(){if(page==='review'&&reviewTask==='read'){const main=workbench.current?.closest<HTMLElement>('.investment-main')??null;reviewOrigin.current={page:'review',main,scroll:main?.scrollTop??0,focus:document.activeElement instanceof HTMLElement?document.activeElement:null};}setReviewTask('edit');setEditRevision(n=>n+1)}
 function readSavedLog(id:string){setEditOrigin(null);returningToRead.current=false;setDecisionTarget(previous=>({id,revision:(previous?.revision??0)+1}));setLogTask('read');setEditRevision(n=>n+1)}
 function readSavedReview(id:string){readingTarget.current=id;if(reviewOrigin.current?.page==='review')reviewOrigin.current=null;setReviewTask('read');setEditRevision(n=>n+1)}
 useMobileBack(active&&page!=='index',back,40);
 function open(kind:'log'|'review',id?:string,trigger?:HTMLElement|null){
  if(page==='index'){const main=index.current?.closest<HTMLElement>('.investment-main')??null;origin.current={main,scroll:main?.scrollTop??0,focus:trigger??(document.activeElement instanceof HTMLElement?document.activeElement:null)};}
  reviewOrigin.current=null;returningFromReview.current=false;readingTarget.current=id;setEditOrigin(null);returningToRead.current=false;if(kind==='log'){setEditKind('new');setLogTask(id?'read':'edit');}else setReviewTask(id?'read':'edit');setPage(kind);if(kind==='log'&&id)setDecisionTarget(previous=>({id,revision:(previous?.revision??0)+1}));
 }
 function newRecord(kind:JournalRecordKind,trigger:HTMLElement|null){
  if(kind!=='log')setReviewKind({kind});
  open(kind==='log'?'log':'review',undefined,trigger);
 }
 const displayedStep=useRef('');
 useLayoutEffect(()=>{
  if(!active)return;
  const signature=JSON.stringify([page,logTask,reviewTask,editRevision]);
  if(displayedStep.current===signature)return;
  displayedStep.current=signature;
  if(returningFromReview.current&&page===reviewOrigin.current?.page){returningFromReview.current=false;const previous=reviewOrigin.current;reviewOrigin.current=null;if(previous?.main?.isConnected)previous.main.scrollTop=previous.scroll;const focus=previous?.focus?.isConnected&&!previous.focus.matches(':disabled')?previous.focus:(page==='review'?workbench.current?.querySelector<HTMLElement>('[data-journal-resume-review]:not([hidden]):not(:disabled)'):null)??workbench.current?.querySelector<HTMLElement>(`[data-journal-kind="${page}"] .workspace-version-nav [aria-pressed="true"]`);focus?.focus({preventScroll:true});return;}
  if(page==='index'){const previous=origin.current;origin.current=null;if(previous?.main?.isConnected)previous.main.scrollTop=previous.scroll;if(previous?.focus?.isConnected)previous.focus.focus({preventScroll:true});return;}
  if(page==='log'&&logTask==='read'&&returningToRead.current){returningToRead.current=false;if(editOrigin?.main?.isConnected)editOrigin.main.scrollTop=editOrigin.scroll;if(editOrigin?.focus?.isConnected)editOrigin.focus.focus({preventScroll:true});return;}
  const root=workbench.current;if(!root)return;const selected=root.querySelector<HTMLElement>(`[data-journal-kind="${page}"]`),id=readingTarget.current;
  const target=id&&page==='review'?[...selected?.querySelectorAll<HTMLElement>('[data-journal-record]')??[]].find(e=>e.dataset.journalRecord===id):selected?.querySelector<HTMLElement>(page==='log'?'[aria-label="投资决定编辑"]':'[data-journal-editor="review"]');
  let details=target?.closest('details');while(details){details.open=true;details=details.parentElement?.closest('details')??null;}
  const main=root.closest<HTMLElement>('.investment-main');if(main)main.scrollTop=0;root.querySelector<HTMLElement>('.workspace-section-heading h2')?.focus({preventScroll:true});
 },[active,page,logTask,reviewTask,editRevision]);
 useEffect(()=>{if(seed){setEditOrigin(null);returningToRead.current=false;setEditKind('reference');setLogTask('edit');setPage('log')}},[seed]);
 useEffect(()=>{if(reviewSeed){setReviewTask('edit');setPage('review')}},[reviewSeed]);
 // A related-record visit starts at the original list; mounted drafts remain intact.
 const openedRelated=useRef<string|null>(null);
 useLayoutEffect(()=>{
  if(!active)return;
  if(!related){openedRelated.current=null;return;}
  const key=JSON.stringify([related.catalog,related.instrument,entryRevision]);
  if(openedRelated.current===key)return;
  openedRelated.current=key;
  setAllSecurities(false);origin.current=null;reviewOrigin.current=null;returningFromReview.current=false;returningToRead.current=false;setPage('index');setReadRevision(n=>n+1);
 },[active,related?.catalog,related?.instrument,entryRevision]);
 useEffect(()=>{if(redesigned&&active&&page==='index'&&readRevision===0)setReadRevision(1)},[redesigned,active,page,readRevision]);
 const relatedFilter=allSecurities?undefined:related;
 const rows=[...(logs??[]),...(reviews??[])].map(row=>{const security=securities.find(s=>s.instrument===row.instrument&&s.catalog===row.catalog);return {...row,name:security?.name??'研究对象待核对',symbol:security?.symbol??'—',rawPeriod:row.period,period:row.period?meetingPeriodLabel(row.period):undefined,time:formatWorkspaceTime(row.createdMs,true)}}).filter(row=>(!relatedFilter||row.catalog===relatedFilter.catalog&&row.instrument===relatedFilter.instrument)&&(filter==='all'||row.kind===filter)&&(!query.trim()||[row.title,row.name,row.symbol,row.period??'',row.rawPeriod??''].some(t=>t.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())))).sort((a,b)=>b.createdMs-a.createdMs);
 return <><div ref={index} hidden={page!=='index'}><JournalPageView heading={heading} filter={filter} onFilter={setFilter} query={query} onQuery={setQuery} rows={rows} onRead={()=>setReadRevision(n=>n+1)} onNewLog={()=>open('log')} onNewReview={()=>open('review')} onNewRecord={newRecord} relatedName={relatedFilter?.name} onClearRelated={relatedFilter?()=>setAllSecurities(true):undefined} onOpen={row=>open(row.kind==='log'?'log':'review',row.id)} onChooseSecurity={!securities.length?onChooseSecurity:undefined} busy={logStatus.busy||reviewStatus.busy} readonly={readonly} status={<>{logStatus.message&&<p role="status">{logStatus.message}</p>}{reviewStatus.message&&<p role="status">{reviewStatus.message}</p>}{logs!==null&&reviews===null?<p className="journal-history-note">复盘与会议尚未读取。</p>:reviews!==null&&logs===null?<p className="journal-history-note">日志尚未读取。</p>:null}</>}/></div>
  <div ref={workbench} data-navigation-depth="detail" className="journal-original-workspace workspace-research-detail workspace-form-layout" hidden={page==='index'}>{heading}<WorkspaceSectionHeading title={page==='review'?reviewTask==='edit'&&reviewKind?(reviewKind.kind==='meeting'?'新建会议':'新建复盘'):'复盘与会议':logTask==='edit'&&editKind==='revision'?'修订投资日志':'投资日志'} onBack={back} backLabel={page==='review'&&reviewOrigin.current&&(reviewTask==='edit'||reviewOrigin.current.page==='log')?(reviewOrigin.current.page==='log'?'返回原日志':'返回原复盘'):page==='log'&&logTask==='edit'&&editOrigin?'返回原日志':'返回日志与会议'}/><div className="workspace-research-content ledger-shell ordinary-research-shell" data-journal-kind="log" hidden={page!=='log'}><TypedDecisionPanel onOpenResearch={onOpenResearch} journalTask={active&&page==='log'?logTask:undefined} onJournalEdit={beginLogEdit} onJournalSaved={readSavedLog} storageKind="ordinary" readonly={readonly} securities={securities} request={request} seed={seed} journal targetId={decisionTarget?.id} targetRevision={decisionTarget?.revision} indexReadRevision={readRevision} onIndexRows={receiveLogs} onIndexStatus={receiveLogStatus} onStartReview={startReview}/></div><div className="workspace-research-content ledger-shell ordinary-research-shell" data-journal-kind="review" hidden={page!=='review'}><OrdinaryReviewPanel recordKind={reviewKind} onOpenResearch={onOpenResearch} active={active&&page==='review'} journalTask={active&&page==='review'?reviewTask:undefined} targetId={page==='review'&&reviewTask==='read'?readingTarget.current:undefined} onReviewEdit={beginReviewEdit} onReviewSaved={readSavedReview} readonly={readonly} securities={securities} request={request} seed={reviewSeed} indexReadRevision={readRevision} onIndexRows={receiveReviews} onIndexStatus={receiveReviewStatus}/></div></div>
 </>;
}
