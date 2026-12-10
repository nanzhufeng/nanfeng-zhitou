import {useOrdinaryResearchCompany} from './OrdinaryResearchCompanyContext';
import type {JournalRelatedScope} from './JournalPageWorkspace';
import type {WatchNotificationTarget} from './WatchPanel';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {MarketObservationHandoff} from './MarketObservationHandoff';
import type {MarketInsight} from './MarketInsightPanel';
import {useMobileBack} from './mobileBack';
import {JournalPageWorkspace} from './JournalPageWorkspace';
import {ResearchPageHeading} from './ResearchPageLayout';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import type {WorkspaceView} from './workspaceNavigation';
import {WatchPanel} from './WatchPanel';
import {useCallback,useEffect,useLayoutEffect,useMemo,useRef,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import {ResearchPanel} from './ResearchPanel';
import {ResearchCompanyDirectory} from './ResearchCompanyDirectory';
import {ValuationPanel} from './ValuationPanel';
import type {LedgerResponse,Security} from './Ledger';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {JournalDraftContext,type JournalDraftState} from './JournalDraftState';
import {TypedDecisionPanel,type DecisionReferenceSeed} from './TypedDecisionPanel';
import {OrdinaryReviewPanel} from './OrdinaryReviewPanel';
import {OrdinaryResearchNavigationContext} from './OrdinaryResearchResume';
import {OrdinaryResearchDraftContext,ordinaryResearchDraftClient} from './OrdinaryResearchDraft';
import {OrdinaryResearchMaterialContext,ordinaryResearchMaterialClient} from './OrdinaryResearchMaterialDraft';
import {ordinarySecurityDeclaration as declaration,checkedOrdinarySecurity} from './ordinarySecurityIdentity';

export function OrdinaryResearch({active=true,embedded=false,resumeDraftRevision,journalReturn,journalTarget,frozenResearchRequest,onOpenResearch,onJournal,onWorkspaceNavigate,onTasks,notificationTarget,namespace,entries,onDraftChange,onUncertainChange,onWatchRecoveryPage,onWatchlist,mode='research',decisionSeed,onDecisionHandoff,readonly=false,displaySource='current',watchlistTarget,targetReturn,marketInsightHandoff,onMarketReturn,onMarketDismiss}:{active?:boolean;embedded?:boolean;resumeDraftRevision?:number;journalReturn?:()=>void;journalTarget?:JournalRelatedScope;frozenResearchRequest?:{target:import("./TypedDecisionPanel").FrozenResearchTarget;revision:number}|null;onOpenResearch?:(target:import("./TypedDecisionPanel").FrozenResearchTarget)=>void;onJournal?:(trigger:HTMLButtonElement,scope:JournalRelatedScope)=>void;notificationTarget?:WatchNotificationTarget|null;marketInsightHandoff?:{insight:MarketInsight;revision:number}|null;onMarketReturn?:()=>void;onMarketDismiss?:()=>void;onWorkspaceNavigate?:(view:WorkspaceView)=>void;onTasks?:(trigger:HTMLButtonElement)=>void;namespace:string;entries:OrdinarySecurity[];watchlistTarget?:{security:OrdinarySecurity;revision:number;origin?:'home'|'watchlist'|'security'}|null;targetReturn?:{label:string;onReturn:()=>void};onDraftChange:(dirty:boolean)=>void;onUncertainChange?:(uncertain:boolean)=>void;onWatchRecoveryPage?:(page:'alerts'|'tasks')=>void;onWatchlist:()=>void;decisionSeed?:DecisionReferenceSeed|null;onDecisionHandoff?:(seed:DecisionReferenceSeed,trigger?:HTMLButtonElement,securityName?:string)=>void;readonly?:boolean;displaySource?:string;mode?:'research'|'valuation'|'opportunities'|'journal'|'alerts'|'tasks'}){
 const sharedCompany=useOrdinaryResearchCompany(),sharedCompanyRef=useRef(sharedCompany);sharedCompanyRef.current=sharedCompany;
 const readerActive=active&&(mode==='research'||mode==='valuation'||mode==='opportunities');
 const readerEpoch=useRef({active:readerActive,mode,value:0});
 if(readerEpoch.current.active!==readerActive||readerEpoch.current.mode!==mode)readerEpoch.current={active:readerActive,mode,value:readerEpoch.current.value+1};
 const [indexOpen,setIndexOpen]=useState(true),[directoryTarget,setDirectoryTarget]=useState<{instrument:string;catalog:string;revision:number;origin:"directory"}|null>(null);
 useEffect(()=>{if(sharedCompany?.target)setDirectoryTarget(null)},[sharedCompany?.target]);
 // Reset the namespace before applying explicit entry requests from this render.
 useEffect(()=>{setIndexOpen(true);setDirectoryTarget(null)},[namespace]);
 const handledFrozenRequest=useRef<number|undefined>(undefined);
 useEffect(()=>{if(!active||mode!=='research'||!frozenResearchRequest||handledFrozenRequest.current===frozenResearchRequest.revision)return;handledFrozenRequest.current=frozenResearchRequest.revision;setIndexOpen(false)},[active,mode,frozenResearchRequest]);
 const handledDraftResume=useRef<number|undefined>(undefined);
 useEffect(()=>{if(!active||mode!=='research'||!resumeDraftRevision||handledDraftResume.current===resumeDraftRevision)return;handledDraftResume.current=resumeDraftRevision;setIndexOpen(false)},[active,mode,resumeDraftRevision]);
 const directoryOrigin=useRef<{scope:string;main:HTMLElement|null;focus:HTMLButtonElement;scroll:number}|null>(null),directoryReturning=useRef(false);
 const directoryScope=JSON.stringify([namespace,displaySource,entries.map(declaration)]);
 function openDirectoryResearch(security:Security|null,focus?:HTMLButtonElement){
  const main=focus?.closest<HTMLElement>('.investment-main')??null;
  directoryOrigin.current=focus?{scope:directoryScope,main,focus,scroll:main?.scrollTop??0}:null;directoryReturning.current=false;
  setIndexOpen(false);if(security)setDirectoryTarget(previous=>({instrument:security.instrument,catalog:security.catalog,origin:'directory',revision:Math.max(Date.now(),(previous?.revision??0)+1)}));
 }
 function returnToDirectory(){directoryReturning.current=true;setIndexOpen(true)}
 useLayoutEffect(()=>{
  const origin=directoryOrigin.current;
  if(!active||origin&&origin.scope!==directoryScope){directoryOrigin.current=null;directoryReturning.current=false;return;}
  if(!indexOpen||!directoryReturning.current)return;directoryReturning.current=false;directoryOrigin.current=null;
  if(origin?.main?.isConnected)origin.main.scrollTop=origin.scroll;
  if(origin?.focus.isConnected&&!origin.focus.closest('[hidden]'))origin.focus.focus({preventScroll:true});
 },[active,directoryScope,indexOpen]);

 useEffect(()=>{if(watchlistTarget){directoryOrigin.current=null;directoryReturning.current=false;setIndexOpen(false);setDirectoryTarget(null)}},[watchlistTarget]);
 useEffect(()=>{if(marketInsightHandoff&&mode==='research')setIndexOpen(true)},[marketInsightHandoff?.revision,mode]);
 useMobileBack(active&&mode==='research'&&!indexOpen,returnToDirectory,20);
 const watchMode=mode==='alerts'||mode==='tasks';
 const valuationMode=mode==='valuation'||mode==='opportunities';
 const ordinaryDraftClient=useMemo(()=>ordinaryResearchDraftClient(namespace),[namespace]);
 const materialDraftClient=useMemo(()=>ordinaryResearchMaterialClient(namespace),[namespace]);
 const [loaded,setLoaded]=useState<{namespace:string;securities:Security[];mapping:Map<string,OrdinarySecurity>}|null>(null),[error,setError]=useState('');
 const [catalogReadRevision,setCatalogReadRevision]=useState(0);
 const generation=useRef(0),current=useRef(namespace);current.current=namespace;
 const valuationDraftChanged=useCallback((state:JournalDraftState)=>{onDraftChange(state.dirty||state.uncertain);onUncertainChange?.(state.uncertain);},[onDraftChange,onUncertainChange]);
 const [drafts,setDrafts]=useState<Record<string,JournalDraftState>>({});
 const [reviewSeed,setReviewSeed]=useState<{decisionId:string;revision:number}|null>(null);
 const reviewTokenEntities=useRef(new Map<string,string>());
 const registerDraft=useCallback((id:string,state:JournalDraftState|null)=>setDrafts(current=>{const next={...current};if(state)next[id]=state;else delete next[id];return next}),[]);
 const journalDirty=Object.values(drafts).some(s=>s.dirty),journalUncertain=Object.values(drafts).some(s=>s.uncertain);
 useEffect(()=>{if(mode==='journal'||watchMode){onDraftChange(journalDirty||journalUncertain);onUncertainChange?.(journalUncertain);}},[mode,journalDirty,journalUncertain,onDraftChange,onUncertainChange]);
 const watchRecovery=Object.values(drafts).find(s=>s.uncertain)?.page??Object.values(drafts).find(s=>s.dirty)?.page;
 useEffect(()=>{if(watchMode)onWatchRecoveryPage?.(watchRecovery==='alerts'?'alerts':'tasks')},[watchMode,watchRecovery,onWatchRecoveryPage]);
 const entryKey=JSON.stringify(entries.map(declaration));
 // A public search can register a company after this retained workspace mounted.
 // Re-read the ordinary catalog; never add the navigation target to the watchlist.
 const targetReadKey=JSON.stringify(watchlistTarget?[declaration(watchlistTarget.security),watchlistTarget.revision]:null);
 useEffect(()=>{
  const issued=++generation.current;setError('');setLoaded(previous=>previous?.namespace===namespace?previous:null);
  void(async()=>{
   try{
    if(!isTauri()){if(!entries.length){setLoaded({namespace,securities:[],mapping:new Map()});return;}throw Error('普通研究原生存储尚未就绪；原资料保持，未读取私人库。');}
    const stored=await invoke<{ordinary_securities:OrdinarySecurity[]}>('ordinary_research_action',{request:{namespace,security:null,operation:{action:'accounts'}}});
    if(issued!==generation.current||current.current!==namespace)return;
    const declarations=new Map(stored.ordinary_securities.map(entry=>[entry.id,entry]));
    for(const entry of entries)if(!declarations.has(entry.id))declarations.set(entry.id,entry);
    const securities:Security[]=[],mapping=new Map<string,OrdinarySecurity>();
    for(const entry of declarations.values()){
     const response=await invoke<LedgerResponse>('ordinary_research_action',{request:{namespace,security:declaration(entry),operation:{action:'accounts'}}});
     if(issued!==generation.current||current.current!==namespace)return;
     const security=checkedOrdinarySecurity(entry,response.securities);
     securities.push(security);mapping.set(security.instrument,entry);
    }
    setLoaded({namespace,securities,mapping});
   }catch(e){if(issued===generation.current)setError(e instanceof Error?e.message:String(e));}
  })();
  return()=>{generation.current++;};
 },[namespace,entryKey,targetReadKey,catalogReadRevision]);
 const request=useMemo(()=>async(operation:Record<string,unknown>):Promise<LedgerResponse>=>{
  if(!loaded||loaded.namespace!==namespace)throw Error('普通研究范围尚未读取。');
  if(!isTauri())throw Error('当前环境无法读取本机资料，请在应用内重试。');
  if(operation.action==='typed_decision_view'||operation.action==='watch_view'||operation.action==='ordinary_review_view'){const issued=generation.current;const response=await invoke<LedgerResponse>('ordinary_research_action',{request:{namespace,security:null,operation}});if(current.current!==namespace||issued!==generation.current)throw Error('普通日志范围已变化，旧回包未采用。');if(response.watch_view)for(const r of response.watch_view.reports)watchEntities.current.set(r.job.id,r.job.scope.entity);return response;}
  const draft=operation.draft as {instrument?:string;scope?:{entity?:string}}|undefined;
  const selection=operation.selection as {entity?:string}|undefined;
  const fact=operation.fact as {fact?:{scope?:{entity?:string}}}|undefined;
  const candidate=operation.candidate as {scope?:{entity?:string}}|undefined;
  // Prepare/finish keep the most recently selected native scope in this panel.
  const command=operation.command as {job_id?:string}|undefined;
  const reviewEntity=operation.action==='ordinary_review_finish'?reviewTokenEntities.current.get(String(operation.token)):undefined;
  if(operation.action==='ordinary_review_finish'&&!reviewEntity)throw Error('公共复盘原预览范围未核实，请先读取核对。');
  const entity=reviewEntity??(command?.job_id?watchEntities.current.get(command.job_id):undefined)??draft?.instrument??draft?.scope?.entity??selection?.entity??fact?.fact?.scope?.entity??candidate?.scope?.entity??selected.current;
  const entry=entity?loaded.mapping.get(entity):undefined;
  if(!entry)throw Error('普通研究证券范围无法核实。');
  selected.current=entity;
  const issued=generation.current,companyAtRequest=sharedCompanyRef.current,readerAtRequest=readerEpoch.current.value;
  const response=await invoke<LedgerResponse>('ordinary_research_action',{request:{namespace,security:declaration(entry),operation}});
  if(current.current!==namespace||issued!==generation.current)throw Error('普通研究范围已变化，旧回包未采用。');
  if(response.research_view?.scope.entity&&response.research_view.scope.entity!==entity)throw Error('普通研究读回范围不一致。');
  if(response.valuation_view?.scope.entity&&response.valuation_view.scope.entity!==entity)throw Error('普通估值读回范围不一致。');
  if(operation.action==='research_view'||operation.action==='valuation_view'){
   const security=loaded.securities.find(s=>s.instrument===entity),scope=response.research_view?.scope??response.valuation_view?.scope;
   if(!security||!scope||scope.catalog!==security.catalog||scope.entity!==security.instrument)throw Error('公司资料读回范围不一致。');
   const currentCompany=sharedCompanyRef.current;
   if(readerEpoch.current.active&&readerAtRequest===readerEpoch.current.value&&companyAtRequest?.scope===currentCompany?.scope&&companyAtRequest?.target?.revision===currentCompany?.target?.revision)currentCompany?.publish(security);
  }
  const reviewPreview=(response as LedgerResponse&{ordinary_review_preview?:{token:string;sources:{scope:{entity:string}}}}).ordinary_review_preview;
  if(reviewPreview){if(reviewPreview.sources.scope.entity!==entity)throw Error('公共复盘预览读回范围不一致。');reviewTokenEntities.current.set(reviewPreview.token,entity!);}
  return response;
 },[loaded,namespace]);
 const targetEntry=watchlistTarget?.security;
 const targetMapping=!error&&loaded?.namespace===namespace&&targetEntry?[...loaded.mapping].find(([,entry])=>JSON.stringify(declaration(entry))===JSON.stringify(declaration(targetEntry))):undefined;
 const mappedTarget=targetMapping&&watchlistTarget?{instrument:targetMapping[0],catalog:loaded!.securities.find(s=>s.instrument===targetMapping[0])!.catalog,revision:watchlistTarget.revision,...(watchlistTarget.origin==='security'?{origin:'directory' as const}:{})}:null;
 const selected=useRef<string|undefined>(undefined);
 const watchEntities=useRef(new Map<string,string>());
 const marketRequest=useCallback(async(operation:Record<string,unknown>)=>{
  if(!loaded||loaded.namespace!==namespace)throw Error('普通原文关联仅使用当前本机资料。');
  if(operation.action!=='market_insight_list'&&(readonly||displaySource!=='current'))throw Error('恢复原文关联只读，请返回当前资料后编辑。');
  const scope=operation.scope as {owner?:string;catalog?:string;entity?:string}|undefined;
  const entry=scope?.entity?loaded.mapping.get(scope.entity):undefined;
  const security=loaded.securities.find(s=>s.instrument===scope?.entity&&s.catalog===scope?.catalog);
  if(!entry||!security||!scope?.owner)throw Error('原文关联证券范围尚未核对。');
  const issued=generation.current;
  const {scope:target,...rest}=operation;
  const result=await invoke('ordinary_market_action',{request:{namespace,operation:{...rest,security:declaration(entry),...(operation.action==='market_insight_link_original'?{scope:target,confirmed:true}:{})}}});
  if(current.current!==namespace||generation.current!==issued)throw Error('普通关联范围已变化，旧回包未采用。');
  return result;
 },[loaded,namespace,readonly,displaySource]);

 return <section data-navigation-depth={mode==='research'&&!indexOpen?'detail':undefined} className={embedded?"research-page-content":"workspace-page workspace-ordinary-page"} aria-label={watchMode?(mode==='tasks'?'普通后台任务':'普通本地提醒'):mode==='journal'?'普通投资日志':mode==='opportunities'?'普通本地机会观察':mode==='valuation'?'普通本地估值':'普通本地研究'}>
  {mode==='research'&&indexOpen&&marketInsightHandoff&&<MarketObservationHandoff insight={marketInsightHandoff.insight} active={active} onReturn={onMarketReturn} onDismiss={onMarketDismiss}/>}
  <header hidden={embedded} className="workspace-page-head"><div><h1>{watchMode?(mode==='tasks'?'后台任务':'提醒中心'):mode==='journal'?'投资日志':mode==='opportunities'?'机会观察':mode==='valuation'?'透明估值':'公司研究'}</h1><p>{watchMode?'公开资料本地跟踪沿原任务、运行与提醒事实；无需身份或资产解锁。':mode==='journal'?'公共研究、正式估值与精确观察可形成本人计划或决定；私人金融来源及执行关联另行授权。':mode==='opportunities'?'核对公开研究、已确认估值与价格观察的原条件；私人现金、仓位等缺少授权来源时保持Unknown，不构成交易许可。':mode==='valuation'?'选择普通研究的正式版本和原证据，填写明确假设，核对程序计算后人工发布；无需登录或资产解锁。':'普通研究使用本机独立资料库，无需登录或资产解锁。原证据、支持与反证、候选和人工发布沿同一研究规则。'}</p></div></header>
  {targetEntry&&<section className="ordinary-research-target" aria-label={watchlistTarget?.origin==='home'?'来自首页的查询上下文':watchlistTarget?.origin==='security'?'来自证券详情的查询上下文':'来自自选的查询上下文'}><WorkspaceSectionHeading title={`${targetEntry.symbol} · ${targetEntry.name}`} onBack={targetReturn?.onReturn??onWatchlist} backLabel={targetReturn?.label??'返回自选'}/><p>{({US:'美股',HK:'港股',CN:'A股'} as Record<string,string>)[targetEntry.venue]??targetEntry.venue} · {targetEntry.currency} · {targetEntry.kind==='etf'?'ETF':'股票'} · 本地填写，未核验</p>{!mappedTarget&&<p>{watchlistTarget?.origin!=='security'?'证券查询上下文已保留；本地研究映射尚未核实，未替换当前研究。':'公司资料尚未匹配，请返回证券详情后重试。'}</p>}</section>}
  {loaded?.namespace!==namespace&&onWorkspaceNavigate&&(mode==='valuation'||mode==='opportunities'||mode==='journal')&&<ResearchPageHeading active={mode} onNavigate={onWorkspaceNavigate}/>}
  {error&&<div className="workspace-form-layout"><p role="alert">{error}</p><WorkspaceFormActions><button type="button" onClick={()=>setCatalogReadRevision(value=>value+1)}>重新读取研究目录</button></WorkspaceFormActions></div>}
  {loaded?.namespace===namespace&&!loaded.securities.length&&mode!=='research'&&mode!=='valuation'&&mode!=='opportunities'&&mode!=='journal'&&!watchMode&&<p>先在普通自选中声明证券，再从此处建立研究。<button type="button" onClick={onWatchlist}>打开自选</button></p>}
  {!loaded&&!error&&<p role="status">{watchMode?'正在读取任务…':'正在读取普通研究证券范围…'}</p>}
  {loaded?.namespace===namespace&&(loaded.securities.length>0||mode==='research'||mode==='valuation'||mode==='opportunities'||mode==='journal'||watchMode)&&<div className={mode==='valuation'||mode==='opportunities'||mode==='journal'?"ordinary-valuation-layout":mode==='research'&&indexOpen?"research-index-workspace":"ledger-shell ordinary-research-shell"}>{watchMode?<JournalDraftContext.Provider value={registerDraft}><WatchPanel notificationTarget={notificationTarget} active={active} storageKind="ordinary" displayScope={`${namespace}:${displaySource}`} readonly={readonly} securities={loaded.securities} request={request} inbox={mode==='alerts'}/></JournalDraftContext.Provider>:mode==='journal'?<JournalDraftContext.Provider value={registerDraft}><JournalPageWorkspace onOpenResearch={onOpenResearch} related={journalTarget??(journalReturn?undefined:sharedCompany?.target??undefined)} key={namespace} active={active} heading={<>{onWorkspaceNavigate?<ResearchPageHeading active="journal" onNavigate={onWorkspaceNavigate}/>:<h1>日志与会议</h1>}{journalReturn&&<section className="watchlist-notes-context" aria-label={journalTarget?"来自研究的关联日志":"来自自选的关注笔记"}><WorkspaceSectionHeading title={journalTarget?"关联日志":"关注笔记"} onBack={journalReturn} backLabel={journalTarget?"返回研究":"返回自选"}/><p>{journalTarget?`${journalTarget.name}的日志、复盘与会议。已有草稿保留，列表按当前证券筛选。`:"在日志中记录关注理由，并保留当时的判断与来源。"}</p></section>}</>} readonly={readonly} securities={loaded.securities} request={request} seed={decisionSeed} reviewSeed={reviewSeed} onStartReview={decisionId=>setReviewSeed(previous=>({decisionId,revision:Math.max(Date.now(),(previous?.revision??0)+1)}))} onChooseSecurity={onWatchlist}/></JournalDraftContext.Provider>:valuationMode?<ValuationPanel attributionNamespace={namespace} attributionSecurities={loaded.mapping} ordinaryDraftNamespace={readonly?undefined:namespace} selectableSecurities={loaded.securities} active={active} opportunityLayout={mode==='opportunities'} onChooseSecurity={onWatchlist} confirmedLayout={mode==='valuation'} confirmedHeading={(mode==='valuation'||mode==='opportunities')&&onWorkspaceNavigate?<ResearchPageHeading active={mode} onNavigate={onWorkspaceNavigate}/>:undefined} key={namespace} ordinarySecurityTarget={sharedCompany?.target??mappedTarget} storageKind="ordinary" readonly={readonly} securities={loaded.securities} request={request} onDecisionHandoff={onDecisionHandoff} onDraftStateChange={valuationDraftChanged}/>:<><div hidden={!indexOpen}><ResearchCompanyDirectory onTasks={onTasks} namespace={namespace} securities={loaded.securities} mapping={loaded.mapping} active={active&&indexOpen} onOpen={openDirectoryResearch}/></div><div hidden={indexOpen}><OrdinaryResearchMaterialContext.Provider value={readonly?null:materialDraftClient}><OrdinaryResearchDraftContext.Provider value={readonly?null:ordinaryDraftClient}><OrdinaryResearchNavigationContext.Provider value={readonly?undefined:namespace}><ResearchPanel frozenResearchRequest={active?frozenResearchRequest:null} resumeEditRevision={resumeDraftRevision} onJournal={onJournal} onDirectoryBack={returnToDirectory} marketInsightSeed={marketInsightHandoff?.insight} marketInsightLinkRequest={marketRequest} resumeActive={active&&!indexOpen} key={namespace} ordinaryResearchTarget={active&&!indexOpen?(directoryTarget??sharedCompany?.target??mappedTarget):null} storageKind="ordinary" readonly={readonly} securities={loaded.securities} request={request} onDraftChange={onDraftChange} onUncertainChange={onUncertainChange} onDecisionHandoff={onDecisionHandoff}/></OrdinaryResearchNavigationContext.Provider></OrdinaryResearchDraftContext.Provider></OrdinaryResearchMaterialContext.Provider></div></>}</div>}
 </section>;
}
