import {ValuationAttribution} from './ValuationAttribution';
import {sameJournalValue} from './journalSaveReceipt';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {valuationPublicationLabel} from './valuationPublicationLabel';
import {CompanyName} from './ResearchIndexView';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {useResearchWorkspaceTools} from './ResearchWorkspaceTools';
import {usePublicQuotes} from './usePublicMarket';
import {quoteKey} from './publicMarket';
import {formatWorkspaceTime} from './workspaceTime';
import {WorkspaceIcon} from './WorkspaceIcon';
import {OpportunityPageView} from './OpportunityPageView';
import {useMobileBack} from './mobileBack';
import {ValuationPageView,type ValuationPageData,type ValuationPageModel} from './ValuationPageView';
import {useState,useEffect,useLayoutEffect,useCallback,useRef,type ReactNode} from "react";
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {ResearchSelect} from './ResearchSelect';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import './workspace-form-layout.css';
import './WorkspaceResearchDetail.css';
import {JournalDraftContext,type JournalDraftState} from "./JournalDraftState";
import {sameValuationDraft} from "./valuationDraftReceipt";
import {ValuationCalculationView} from "./ValuationCalculationView";
import {ValuationPublicationSources} from "./ValuationPublicationSources";
import {valuationForecastPeriod,valuationModelNames,type ValuationDisplayCalculation} from "./valuationCalculationPresentation";
import {type PriceComparison} from "./ValuationPriceComparison";
import {OpportunityReportReading,opportunityStatusText,opportunityRestrictionText} from "./OpportunityReportReading";
import "./valuation-reading.css";
import {ValuationCandidateForm} from "./ValuationCandidateForm";
import {ValuationVersionComparison} from "./ValuationVersionComparison";
import {OpportunityObservationForm} from "./OpportunityObservationForm";
import type {LedgerResponse,Security} from "./Ledger";
import type {DecisionValuationSeed,DecisionOpportunitySeed,FrozenValuationTarget,OpportunityReport} from "./TypedDecisionPanel";
type RecordValue=Record<string,any>;
export type ValuationView={scope:{owner:string;catalog:string;entity:string};publication_fingerprints?:Record<string,string>;thesis_fingerprints?:Record<string,string>;evidence_fingerprints?:Record<string,string>;research:{kind:string;fact:RecordValue}[];facts:{kind:string;value:RecordValue}[];calculations:{candidate_id:string;calculation:ValuationDisplayCalculation}[];reports:RecordValue[];price_comparisons?:PriceComparison[]};
function latestConfirmedValuation(view:ValuationView){
 const scoped=view.facts.filter(fact=>{
  if(fact.kind!=='publication')return false;
  const {confirmed_ms:at,frozen_candidate:candidate}=fact.value;
  return Number.isSafeInteger(at)&&at>0&&candidate?.scope?.owner===view.scope.owner&&candidate.scope.catalog===view.scope.catalog&&candidate.scope.entity===view.scope.entity;
 }).map(fact=>fact.value);
 const latest=Math.max(0,...scoped.map(value=>value.confirmed_ms));
 const exact=scoped.filter(value=>value.confirmed_ms===latest);
 return exact.length===1?exact[0]:undefined;
}
export type ValuationPreview={token:string;prepared_ms:number;command:RecordValue;publication:RecordValue};
const uid=()=>crypto.randomUUID().replaceAll("-","");
const Json=({value}:{value:unknown})=><pre style={{whiteSpace:"pre-wrap",overflowWrap:"anywhere",maxHeight:420,overflow:"auto"}}>{JSON.stringify(value,null,2)}</pre>;
export function ValuationPanel({frozenValuationRequest,onReturnToJournal,active=true,opportunityLayout=false,confirmedLayout=false,confirmedHeading,onChooseSecurity,readonly,securities,selectableSecurities=securities,request,onDecisionHandoff,onDraftStateChange,ordinarySecurityTarget,storageKind='identity',ordinaryDraftNamespace,attributionNamespace,attributionSecurities}:{frozenValuationRequest?:{target:FrozenValuationTarget;revision:number}|null;onReturnToJournal?:()=>void;active?:boolean;opportunityLayout?:boolean;confirmedLayout?:boolean;confirmedHeading?:ReactNode;onChooseSecurity?:()=>void;readonly:boolean;securities:Security[];selectableSecurities?:Security[];request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;onDecisionHandoff?:(seed:DecisionValuationSeed|DecisionOpportunitySeed)=>void;onDraftStateChange?:(state:JournalDraftState)=>void;storageKind?:'identity'|'ordinary';attributionNamespace?:string;attributionSecurities?:Map<string,import("./ordinaryWatchlistStore").OrdinarySecurity>;ordinaryDraftNamespace?:string;ordinarySecurityTarget?:{catalog:string;instrument:string;revision:number;publicationId?:string;origin?:"directory"}|null}){
 const tools=useResearchWorkspaceTools();
 const redesigned=Boolean(tools)&&confirmedLayout;
 const toPageModel=(model:unknown):ValuationPageModel=>model==='price_earnings'?'PE':model==='fcff_dcf'?'DCF':'FCF';
 const [pendingFrozen,setPendingFrozen]=useState<FrozenValuationTarget|null>(null),[frozenOrigin,setFrozenOrigin]=useState(false);
 const [frozenOpportunity,setFrozenOpportunity]=useState<OpportunityReport|null>(null);
 const receivedFrozenRevision=useRef<number|undefined>(undefined),latestFrozenRevision=useRef<number|undefined>(undefined);latestFrozenRevision.current=frozenValuationRequest?.revision;
 useEffect(()=>{if(!active||!frozenValuationRequest||receivedFrozenRevision.current===frozenValuationRequest.revision)return;receivedFrozenRevision.current=frozenValuationRequest.revision;setPendingFrozen(frozenValuationRequest.target);setFrozenOrigin(false);setFrozenOpportunity(null);},[active,frozenValuationRequest]);
 async function readFrozenValuation(discard=false){
  const target=pendingFrozen;if(!target||busy||draftUncertain)return;
  const crossScope=entity!==target.instrument||view?.scope.catalog!==target.catalog;
  if(preview||observationPreview){setMessage('请先完成或取消当前预览，再读取日志引用版本。');return;}
  if(crossScope&&draftDirty&&!discard){setMessage('当前公司有未提交内容；请继续编辑，或明确放弃后读取原日志引用。');return;}
  if(!securities.some(s=>s.catalog===target.catalog&&s.instrument===target.instrument)){setMessage('原日志的证券范围不可用，未替换当前估值。');return;}
  setBusy(true);setMessage('');const issued=++companyRead.current,revision=receivedFrozenRevision.current;
  try{
   const response=await request({action:'valuation_view',selection:{catalog:target.catalog,entity:target.instrument}});if(issued!==companyRead.current||revision!==latestFrozenRevision.current)return;
   const next=response.valuation_view,record=next?.facts.find(f=>f.kind==='publication'&&f.value.id===target.publicationId)?.value,scope=record?.frozen_candidate?.scope;
   if(!next||next.scope.owner!==target.owner||next.scope.catalog!==target.catalog||next.scope.entity!==target.instrument||!record||scope?.owner!==target.owner||scope.catalog!==target.catalog||scope.entity!==target.instrument)throw Error('日志引用的正式估值版本未找到或范围不符；未代入其他版本。');
   if(target.opportunity){
    const frozen=target.opportunity;
    const original=next.reports.find(report=>report.observation.id===frozen.observation.id);
    if(frozen.valuation.id!==target.publicationId||!original||original.valuation.id!==target.publicationId||!sameJournalValue(original.observation,frozen.observation))throw Error('日志引用的机会原观察未找到或原字段不符；未代入当前报告。');
   }
   receivedSecurityRevision.current=ordinarySecurityTarget?.revision??0;
   if(crossScope)replaceEntity(target.instrument);
   setView(next);if(target.opportunity)setFrozenOpportunity(target.opportunity);else showSavedValuation('publication',record);setPendingFrozen(null);setFrozenOrigin(true);
  }catch(error){if(issued===companyRead.current&&revision===latestFrozenRevision.current)setMessage(String(error).replace(/^Error:\s*/,''));}finally{if(issued===companyRead.current)setBusy(false)}
 }
 const companyRead=useRef(0),[companyError,setCompanyError]=useState('');
 useEffect(()=>()=>{companyRead.current++},[]);
 async function selectCompany(value:string,confirmed=false){
  const target=securities.find(s=>s.instrument===value);if(!target||busy||draftUncertain)return;
  if(draftDirty&&!confirmed){chooseEntity(value);openWorkbench('switch');return;}
  replaceEntity(value);setCompanyError('');setBusy(true);const issued=++companyRead.current;
  try{const r=await request({action:'valuation_view',selection:{catalog:target.catalog,entity:value}});
   if(issued!==companyRead.current)return;
   if(!r.valuation_view||r.valuation_view.scope.catalog!==target.catalog||r.valuation_view.scope.entity!==value)throw Error('估值来源与所选公司不一致');
   setView(r.valuation_view);if(redesigned){const latest=latestConfirmedValuation(r.valuation_view);setPageModel(latest?toPageModel(latest.frozen_candidate.model):'PE');}if(confirmed&&(confirmedLayout||opportunityLayout))setWorkbenchOpen(false);
  }catch{if(issued===companyRead.current){setCompanyError('读取估值失败，请重试。');if(confirmed)setMessage('读取估值失败，请重试。')}}finally{if(issued===companyRead.current)setBusy(false)}
 }
 const [opportunityFilter,setOpportunityFilter]=useState('all'),[opportunityQuery,setOpportunityQuery]=useState(''),[selectedReportId,setSelectedReportId]=useState('');
 const reportOrigin=useRef<{scroll:number;focus:HTMLButtonElement}|null>(null);
 const reportReader=useRef<HTMLElement>(null),displayedReport=useRef('');
 function openReport(id:string,trigger?:HTMLButtonElement){
  if(trigger)reportOrigin.current={scroll:trigger.closest<HTMLElement>('.investment-main')?.scrollTop??0,focus:trigger};
  setSelectedReportId(id);
 }
 function closeReport(){setSelectedReportId('')}
 useMobileBack(active&&opportunityLayout&&!!selectedReportId,closeReport,30);
 useLayoutEffect(()=>{
  if(!active||!opportunityLayout||displayedReport.current===selectedReportId)return;
  displayedReport.current=selectedReportId;
  if(selectedReportId){
   const reader=reportReader.current;
   const main=reader?.closest<HTMLElement>('.investment-main');if(main)main.scrollTop=0;
   reader?.querySelector<HTMLElement>('h2')?.focus({preventScroll:true});
   return;
  }
  const previous=reportOrigin.current;reportOrigin.current=null;
  if(!previous?.focus.isConnected)return;
  const main=previous.focus.closest<HTMLElement>('.investment-main');if(main)main.scrollTop=previous.scroll;
  previous.focus.focus({preventScroll:true});
 },[active,opportunityLayout,selectedReportId]);
 const [pageModel,setPageModel]=useState<ValuationPageModel>('PE'),[displayIds,setDisplayIds]=useState<Partial<Record<ValuationPageModel,string>>>({}),[priceId,setPriceId]=useState(''),[workbenchOwner,setWorkbenchOwner]=useState<'valuation'|'opportunities'|null>(null);
 const workbenchTab=opportunityLayout?'opportunities':'valuation';
 const workbenchOpen=workbenchOwner===workbenchTab;
 function setWorkbenchOpen(open:boolean){setWorkbenchOwner(open?workbenchTab:null);}
 const originalWorkbench=useRef<HTMLDivElement>(null);
 const [workbenchAction,setWorkbenchAction]=useState('switch');
 const overviewRoot=useRef<HTMLDivElement>(null);
 const workbenchTarget=useRef<{kind:'preview'|'publication'|'candidate'|'report';id?:string}|null>(null);
 const displayedWorkbench=useRef('');
 const workbenchOrigin=useRef<{main:HTMLElement|null;scroll:number;focus:HTMLElement|null}|null>(null);
 const workbenchTitle:Record<string,string>={switch:'选择公司',edit:'编辑估值假设',sensitivity:'敏感性',versions:'版本对比',attribution:'估值归因',confirm:'确认估值版本',sources:'来源与口径',observe:'记录观察',report:'观察详情'};
 function closeWorkbench(){if(busy||draftUncertain){setMessage('操作尚未结束，请保留当前页面并核对保存状态。');return;}setWorkbenchOpen(false);}
 useMobileBack(active&&(confirmedLayout||opportunityLayout)&&workbenchOpen,closeWorkbench,50);
 const replacementReturnAction=useRef("edit");
 function openWorkbench(action:string){
  setFrozenOrigin(false);
  if(action==='switch'&&workbenchAction!=='switch')replacementReturnAction.current=workbenchOpen?workbenchAction:'edit';
  if(!workbenchOpen){
   const main=overviewRoot.current?.closest<HTMLElement>('.investment-main')??null;
   let focus=document.activeElement instanceof HTMLElement?document.activeElement:null;
   if(focus?.closest('.research-tools-dialog'))focus=tools?.trigger()??focus;
   if(focus?.closest('.workspace-entry-menu[data-menu-active="true"]'))focus=overviewRoot.current?.querySelector<HTMLElement>('.valuation-main-actions>button[data-action="more"]')??focus;
   const closed=focus?.closest<HTMLDetailsElement>('details:not([open])');if(closed)focus=closed.querySelector('summary');
   workbenchOrigin.current={main,scroll:main?.scrollTop??0,focus};
  }
  setWorkbenchAction(action);
  workbenchTarget.current=action==='report'?{kind:'report',id:selectedReportId}:(action==='sources'||action==='sensitivity')?(draftPublication?{kind:'preview'}:selectedSource?{kind:selectedSource.kind==='publication'?'publication':'candidate',id:selectedSource.value.id}:null):null;
  setWorkbenchOpen(true);
 }
 useLayoutEffect(()=>{
  if(!active)return;
  const signature=workbenchOpen?`${workbenchTab}:${workbenchAction}`:'';
  if(displayedWorkbench.current===signature)return;
  displayedWorkbench.current=signature;
  if(!workbenchOpen){const origin=workbenchOrigin.current;workbenchOrigin.current=null;if(origin?.main?.isConnected)origin.main.scrollTop=origin.scroll;if(origin?.focus?.isConnected)origin.focus.focus({preventScroll:true});return;}
  const root=originalWorkbench.current;if(!root)return;
  const selectors:Record<string,string>={observe:'[aria-label="机会条件编辑"]',switch:'[aria-label="估值证券"]',edit:'[aria-label="估值假设编辑"]',sensitivity:'[aria-label="程序估值与敏感性"]',versions:'[aria-label="估值正式版本比较"]',confirm:'[aria-label="估值发布预览"]',sources:'.valuation-reading-card'};
  const selection=workbenchTarget.current;
  const exact=selection?.kind==='preview'?root.querySelector<HTMLElement>('[aria-label="估值发布预览"]'):selection?[...root.querySelectorAll<HTMLElement>('[data-valuation-candidate],[data-valuation-publication],[data-opportunity-report]')].find(e=>selection.kind==='report'?e.dataset.opportunityReport===selection.id:selection.kind==='publication'?e.dataset.valuationPublication===selection.id:e.dataset.valuationCandidate===selection.id):null;
  const target=exact??root.querySelector<HTMLElement>(selectors[workbenchAction]??'h2')??root.querySelector<HTMLElement>('h2');
  let parent=target?.closest('details');while(parent){parent.open=true;parent=parent.parentElement?.closest('details')??null;}
  const main=root.closest<HTMLElement>('.investment-main');if(main)main.scrollTop=0;
  if(!(confirmedLayout||opportunityLayout)&&workbenchAction!=='switch')target?.scrollIntoView({block:'start'});
  const focusTarget=confirmedLayout||opportunityLayout?root.querySelector<HTMLElement>('.valuation-workbench-heading h2'):target?.matches('select,button,input,h2')?target:target?.querySelector<HTMLElement>('summary,button,input,select');focusTarget?.focus({preventScroll:true});
 },[workbenchOpen,workbenchAction,active]);
 const [pendingSecurityTarget,setPendingSecurityTarget]=useState<{catalog:string;instrument:string}|null>(null);
 const receivedSecurityRevision=useRef(0);
 const targetWasActive=useRef(active);
 useEffect(()=>{if(active&&!targetWasActive.current&&ordinarySecurityTarget?.origin==='directory')receivedSecurityRevision.current=0;targetWasActive.current=active},[active,ordinarySecurityTarget?.origin]);

 const [rawPending,setRawPending]=useState<RecordValue|null>(null),[rawUncertain,setRawUncertain]=useState(false);
 const [finishPending,setFinishPending]=useState<{kind:"publication"|"observation";expected:RecordValue;origin:"form"|"raw"}|null>(null),[finishUncertain,setFinishUncertain]=useState(false),[observationOrigin,setObservationOrigin]=useState<"form"|"raw">("form"),[observationSaved,setObservationSaved]=useState(0);
 const [drafts,setDrafts]=useState<Record<string,JournalDraftState>>({}),[pendingEntity,setPendingEntity]=useState<string|null>(null);
 const registerDraft=useCallback((id:string,state:JournalDraftState|null)=>setDrafts(current=>{const next={...current};if(state)next[id]=state;else delete next[id];return next}),[]);
 const [entity,setEntity]=useState(""),[view,setView]=useState<ValuationView|null>(null),[publication,setPublication]=useState(""),[raw,setRaw]=useState(""),[inputKind,setInputKind]=useState("candidate"),[authorized,setAuthorized]=useState(false),[reason,setReason]=useState(""),[preview,setPreview]=useState<ValuationPreview|null>(null),[observationPreview,setObservationPreview]=useState<RecordValue|null>(null),[observationChecked,setObservationChecked]=useState(false),[checked,setChecked]=useState(false),[busy,setBusy]=useState(false),[message,setMessage]=useState("");
 const [summaries,setSummaries]=useState<RecordValue[]>([]),[summaryId,setSummaryId]=useState(""),[portfolioSource,setPortfolioSource]=useState<RecordValue|null>(null),[concentrationInventory,setConcentrationInventory]=useState<RecordValue|null>(null),[categoryMappings,setCategoryMappings]=useState<Record<string,string>>({}),[useConcentration,setUseConcentration]=useState(false);
 const childDirty=Object.values(drafts).some(state=>state.dirty),childUncertain=Object.values(drafts).some(state=>state.uncertain);
 const draftDirty=childDirty||Boolean(raw||reason||publication||authorized||checked||observationChecked||useConcentration||Object.values(categoryMappings).some(value=>value.trim())||preview||observationPreview||finishPending),draftUncertain=childUncertain||finishUncertain||rawUncertain||Boolean(finishPending);
 useEffect(()=>{
  if(!ordinarySecurityTarget){setPendingSecurityTarget(null);return;}
  if(ordinarySecurityTarget.revision===receivedSecurityRevision.current||!securities.some(s=>s.catalog===ordinarySecurityTarget.catalog&&s.instrument===ordinarySecurityTarget.instrument))return;
  if(ordinarySecurityTarget.origin==='directory'&&(!active||busy||draftUncertain||pendingFrozen||frozenValuationRequest&&receivedFrozenRevision.current!==frozenValuationRequest.revision))return;
  receivedSecurityRevision.current=ordinarySecurityTarget.revision;
  if(ordinarySecurityTarget.origin==='directory'){setPendingSecurityTarget(null);if(entity!==ordinarySecurityTarget.instrument||view?.scope.catalog!==ordinarySecurityTarget.catalog||view?.scope.entity!==ordinarySecurityTarget.instrument)void selectCompany(ordinarySecurityTarget.instrument);}
  else setPendingSecurityTarget(ordinarySecurityTarget);
 },[ordinarySecurityTarget,securities,active,busy,draftUncertain,entity,view,pendingFrozen,frozenValuationRequest]);
 useEffect(()=>{onDraftStateChange?.({dirty:draftDirty,uncertain:draftUncertain})},[draftDirty,draftUncertain,onDraftStateChange]);
 useEffect(()=>()=>onDraftStateChange?.({dirty:false,uncertain:false}),[onDraftStateChange]);
 function replaceEntity(value:string){reportOrigin.current=null;setSelectedReportId('');setDisplayIds({});setPriceId('');setEntity(value);setView(null);setPreview(null);setObservationPreview(null);setRaw("");setAuthorized(false);setReason("");setPublication("");setSummaries([]);setSummaryId("");setPortfolioSource(null);setConcentrationInventory(null);setCategoryMappings({});setUseConcentration(false);setFinishPending(null);setFinishUncertain(false);setRawPending(null);setRawUncertain(false);setPendingEntity(null)}
 function chooseEntity(value:string){if(draftDirty)setPendingEntity(value);else replaceEntity(value)}
 async function checkFinished(pending:{kind:"publication"|"observation";expected:RecordValue;origin:"form"|"raw"}){
  if(!view)throw Error("原估值范围缺失，请保留草稿");
  const r=await request({action:"valuation_view",selection:{catalog:view.scope.catalog,entity:view.scope.entity}});
  if(!r.valuation_view||!sameValuationDraft(r.valuation_view.scope,view.scope))throw Error("重读范围不一致，请保留草稿");
  const records=pending.kind==="publication"?r.valuation_view.facts.filter(f=>f.kind==="publication").map(f=>f.value):r.valuation_view.reports.map(report=>report.observation);
  const matches=records.filter(value=>value?.id===pending.expected.id);
  if(matches.length&&(matches.length!==1||!sameValuationDraft(matches[0],pending.expected)))throw Error("同 ID 保存内容与原提交不一致，保留输入并锁定操作");
  setView(r.valuation_view);
  if(!matches.length)return false;
  if(pending.kind==="publication"){setPreview(null);setChecked(false);setReason("");showSavedValuation("publication",pending.expected)}
  else {setObservationPreview(null);setObservationChecked(false);setSelectedReportId(String(pending.expected.id));if(confirmedLayout||opportunityLayout)setWorkbenchOpen(false);if(pending.origin==="form")setObservationSaved(value=>value+1);else {setRaw("");setAuthorized(false)}}
  setFinishPending(null);setFinishUncertain(false);setMessage("");return true;
 }
 async function finishDraft(kind:"publication"|"observation"){
  const expected=kind==="publication"?preview?.publication:observationPreview?.observation;
  const token=kind==="publication"?preview?.token:observationPreview?.token;
  if(!expected||!token){setMessage("预览缺少完整领域内容，请重新预览");return}
  const pending={kind,expected,origin:observationOrigin};setFinishPending(pending);setBusy(true);setMessage("");
  try{await request({action:kind==="publication"?"valuation_finish":"valuation_observation_finish",token,publish:true,confirmed:true});if(!await checkFinished(pending))throw Error("正常读取尚未找到本次保存")}
  catch(error){setFinishUncertain(true);setMessage(`保存结果尚未确认，先核对保存状态：${String(error)}`)}finally{setBusy(false)}
 }
 async function verifyFinished(){if(!finishPending)return;setBusy(true);try{if(!await checkFinished(finishPending)){setFinishPending(null);setFinishUncertain(false);setPreview(null);setObservationPreview(null);setChecked(false);setObservationChecked(false);setMessage("重读未找到本次记录，原输入保留，请重新预览。")}}catch(error){setMessage(`核对失败：${String(error)}`)}finally{setBusy(false)}}
 const security=securities.find(s=>s.instrument===entity);const thesisVersions=view?.research.filter(f=>f.kind==="publication").map(f=>({...f.fact,reference_fingerprint:view.thesis_fingerprints?.[f.fact.id]}))??[];const publications=view?.facts.filter(f=>f.kind==="publication").map(f=>f.value)??[];
 async function perform(o:Record<string,unknown>){setBusy(true);setMessage("");try{const r=await request(o);if(r.valuation_view)setView(r.valuation_view);if(r.valuation_observation_preview){setObservationPreview(r.valuation_observation_preview);setObservationChecked(false)}if(o.action==="valuation_observation_finish"){if(o.publish===false&&storageKind==="ordinary"&&r.valuation_observation_cancelled_token!==o.token)throw Error("取消回执未精确匹配，原观察预览保留");setObservationPreview(null);setObservationChecked(false)}if(r.valuation_preview){setPreview(r.valuation_preview);setChecked(false)}if(o.action==="valuation_finish"){if(o.publish===false&&r.valuation_cancelled_token!==o.token)throw Error("取消回执未精确匹配，原预览保留");setPreview(null);setChecked(false);setMessage(o.publish?(r.valuation_publication?"人工估值版本已发布。":"发布结果未确认，请重读正式版本。"):"已取消，未发布估值。")}return r}catch(e){setMessage(String(e))}finally{setBusy(false)}}
 async function invalidateObservationPreview(){
  if(finishUncertain){setMessage("保存结果尚未确认，请先核对保存状态");return false}
  const token=observationPreview?.token;
  setObservationChecked(false);
  if(!token)return true;
  setBusy(true);
  try{const r=await request({action:"valuation_observation_finish",token,publish:false,confirmed:false});if(storageKind==="ordinary"&&r.valuation_observation_cancelled_token!==token)throw Error("取消回执未精确匹配，原观察预览保留");setObservationPreview(null);return true}
  catch(error){setMessage(`旧机会观察预览取消结果未确认；请重新预览。${String(error)}`);return false}
  finally{setBusy(false)}
 }
 async function refresh(){if(security&&pendingEntity===null){const response=await perform({action:"valuation_view",selection:{catalog:security.catalog,entity}});if(response?.valuation_view&&workbenchAction==='switch'&&(confirmedLayout||opportunityLayout))closeWorkbench();return response;}}
 function showSavedValuation(kind:"candidate"|"publication",value:Record<string,unknown>){
  const candidate=(kind==="publication"?value.frozen_candidate:value) as Record<string,unknown>;
  const model:ValuationPageModel=candidate.model==="price_earnings"?'PE':candidate.model==="fcff_dcf"?'DCF':'FCF';
  setPageModel(model);setDisplayIds(previous=>({...previous,[model]:`${kind}:${String(value.id)}`}));setPriceId('');
  if(confirmedLayout||opportunityLayout){setWorkbenchAction('sources');workbenchTarget.current={kind,id:String(value.id)};setWorkbenchOpen(true)}
 }
 async function saveValuationCandidate(candidate:Record<string,unknown>){
  if(!security||!view)throw Error("请先读取所选证券的估值来源");
  setBusy(true);setMessage("");
  try{
   const saved=await request({action:"valuation_candidate",candidate,confirmed:true});
   if(!saved.valuation_calculation)throw Error("保存结果缺少计算回执；请先重新读取估值，再检查是否已保存");
   const reread=await request({action:"valuation_view",selection:{catalog:security.catalog,entity}});
   if(!reread.valuation_view||!sameValuationDraft(reread.valuation_view.scope,candidate.scope))throw Error("候选重读范围不一致，保留草稿");
   const matches=reread.valuation_view?.facts.filter(f=>f.kind==="candidate"&&f.value.id===candidate.id)??[];
   if(matches.length!==1||!sameValuationDraft(matches[0].value,candidate))throw Error("保存结果尚未精确确认提交字段；请重新读取并核对候选状态");
   setView(reread.valuation_view);showSavedValuation("candidate",candidate);
  }finally{setBusy(false)}
 }
 async function verifyValuationCandidate(candidateId:string,candidate:Record<string,unknown>){
  if(!security)throw Error("请先选择证券");
  setBusy(true);
  try{
   const reread=await request({action:"valuation_view",selection:{catalog:security.catalog,entity}});
   if(!reread.valuation_view)throw Error("估值重读未返回结果");
   if(!sameValuationDraft(reread.valuation_view.scope,candidate.scope))throw Error("候选重读范围不一致，保留草稿");
   setView(reread.valuation_view);
   const matches=reread.valuation_view.facts.filter(f=>f.kind==="candidate"&&f.value.id===candidateId);
   if(matches.length&&(matches.length!==1||!sameValuationDraft(matches[0].value,candidate)))throw Error("同 ID 候选内容与原提交不一致，保留草稿并继续锁定");
   if(matches.length===1)showSavedValuation("candidate",candidate);
   return matches.length===1;
  }finally{setBusy(false)}
 }
 async function saveRawDraft(){
  try{const value=JSON.parse(raw);if(inputKind==="candidate"){setRawPending(value);try{await saveValuationCandidate(value);setRaw("");setAuthorized(false);setRawPending(null)}catch(error){setRawUncertain(true);throw error}}
  else {setObservationOrigin("raw");await perform({action:"valuation_observation_prepare",observation:value})}}
  catch(error){setMessage(String(error))}
 }
 async function verifyRawDraft(){if(!rawPending)return;try{if(await verifyValuationCandidate(String(rawPending.id),rawPending)){setRaw("");setAuthorized(false);setRawPending(null)}setRawUncertain(false)}catch(error){setMessage(`核对失败：${String(error)}`)}}
 async function readSummaries(){if(!await invalidateObservationPreview())return;const r=await perform({action:"summary_history"});setSummaries((r as any)?.summary_history??[]);setSummaryId("");setPortfolioSource(null);setConcentrationInventory(null);setCategoryMappings({});setUseConcentration(false)}
 async function readPortfolioSource(){if(!security||!summaryId)return;if(!await invalidateObservationPreview())return;const r=await perform({action:"valuation_portfolio_source",summary_id:summaryId,selection:{catalog:security.catalog,entity}});setPortfolioSource((r as any)?.valuation_portfolio_source??null);const inventory=await perform({action:"valuation_concentration_inventory",summary_id:summaryId,selection:{catalog:security.catalog,entity}});setConcentrationInventory((inventory as any)?.valuation_concentration_inventory??null);setCategoryMappings({});setUseConcentration(false)}
 async function prepareSourceObservation(observation?:RecordValue){if(storageKind==="ordinary"){if(!observation)return;setObservationOrigin("form");await perform({action:"valuation_observation_prepare",observation});return;}setObservationOrigin(observation?"form":"raw");if(!portfolioSource||!summaryId||!observation&&inputKind!=="observation"){setMessage("请先选择冻结总览、读取来源，并填写机会观察条件");return}try{const o=observation??JSON.parse(raw);const now=Date.now();o.recorded_ms=now;o.observed_ms=Number(portfolioSource.as_of_ms);o.valid_until_ms=observation?Number(o.valid_until_ms):Math.max(Number(o.valid_until_ms)||0,now+3600000);o.investable_cash=null;o.portfolio_value=null;o.position_value=null;o.concentration_value=null;delete o.portfolio_source;const mappings=useConcentration?(concentrationInventory?.positions??[]).map((position:RecordValue)=>({catalog:position.catalog,entity:position.entity,category:(categoryMappings[`${position.catalog}:${position.entity}`]??"").trim()})):null;if(useConcentration&&(!mappings?.length||mappings.some((mapping:RecordValue)=>!mapping.category))){setMessage("请为冻结组合中的每个证券明确类别，或取消使用分类映射");return}const r=await perform(mappings?{action:"valuation_observation_from_summary_concentration_prepare",observation:o,summary_id:summaryId,mappings}:{action:"valuation_observation_from_summary_prepare",observation:o,summary_id:summaryId});if(r)await refresh()}catch(e){setMessage(String(e))}}
 async function templateObservation(){if(!view)return;const v=publications.find(v=>v.id===publication);if(!v){setMessage("请选择明确的估值正式版本");return}if(!/^[0-9a-f]{64}$/.test(view.publication_fingerprints?.[v.id]??"")){setMessage("正式估值领域指纹回执缺失，请重新读取估值");return}const now=Date.now();const o={id:uid(),scope:view.scope,valuation:{id:v.id,fingerprint:view.publication_fingerprints?.[v.id]},recorded_ms:now,observed_ms:now,valid_until_ms:now+3600000,price:null,currency:v.frozen_candidate.currency,price_evidence:null,thesis_health:"unknown",evidence_quality:"unknown",latest_financials_processed:null,cooldown_elapsed:null,order_budget:null,investable_cash:null,minimum_cash_reserve:null,liquidity_capacity:null,portfolio_value:null,position_value:null,concentration_value:null,position_limit:null,concentration_limit:null,assessment_reason:"请明确填写人工合成价格来源及风险/仓位条件，空项保持Unknown",recorded_by:view.scope.owner};setRaw(JSON.stringify(o,null,2));setInputKind("observation");setAuthorized(false)}
 const sourceControls=view&&<details aria-label="冻结组合来源"><summary>冻结组合来源 · 可选的机会门禁条件</summary><p>只读取本人已冻结的汇总；程序重放冻结成交、行情与 FX。任何缺项不以零补齐，集中度在未有完整逐证券分类映射前保持 未知。</p><button disabled={busy||draftUncertain} onClick={()=>void readSummaries()}>读取本人冻结汇总</button>{summaries.length>0&&<label>冻结汇总<select aria-label="机会组合冻结汇总" value={summaryId} disabled={busy||draftUncertain} onChange={async e=>{const nextSummaryId=e.target.value;if(!await invalidateObservationPreview())return;setSummaryId(nextSummaryId);setPortfolioSource(null);setConcentrationInventory(null);setCategoryMappings({});setUseConcentration(false)}}><option value="">请选择</option>{summaries.map(s=><option key={s.id} value={s.id}>{s.id} · {new Date(Number(s.created_ms)).toLocaleString()}</option>)}</select></label>}<button disabled={busy||draftUncertain||!summaryId||!security} onClick={()=>void readPortfolioSource()}>读取所选证券的冻结组合来源</button>{portfolioSource&&<><p>报告币 {portfolioSource.report_currency} · 冻结时点 {portfolioSource.as_of_ms}；现金 {portfolioSource.investable_cash}，组合 {portfolioSource.portfolio_value}，所选仓位 {portfolioSource.position_value}。</p><details><summary>精确来源锚点</summary><Json value={portfolioSource}/></details>{!readonly&&concentrationInventory&&<details><summary>逐证券类别映射（可选）</summary><p>类别由本人确认；程序锁定证券身份和冻结市值。不开启时，集中度保持 未知。</p>{(concentrationInventory.positions??[]).map((position:RecordValue)=>{const key=`${position.catalog}:${position.entity}`,known=securities.find(s=>s.catalog===position.catalog&&s.instrument===position.entity);return <label key={key}>{known?.symbol??position.entity} · 冻结市值 {position.position_value} {concentrationInventory.report_currency}<input aria-label={`类别 ${known?.symbol??position.entity}`} value={categoryMappings[key]??""} disabled={busy||draftUncertain||!useConcentration} onChange={e=>setCategoryMappings({...categoryMappings,[key]:e.target.value})}/></label>})}<label className="review-check"><input type="checkbox" checked={useConcentration} disabled={busy||draftUncertain} onChange={e=>setUseConcentration(e.target.checked)}/>将上述完整类别映射用于集中度门禁</label></details>}{!readonly&&<button disabled={busy||draftUncertain||!authorized||!raw||inputKind!=="observation"} onClick={()=>void prepareSourceObservation()}>{useConcentration?"用冻结组合来源和类别映射预览机会观察":"用冻结组合来源预览机会观察"}</button>}</>}</details>;
 const displaySources=(view?.facts??[]).filter(f=>f.kind==='candidate'||f.kind==='publication').map(f=>({id:`${f.kind}:${f.value.id}`,kind:f.kind,value:f.value,candidate:f.kind==='publication'?f.value.frozen_candidate:f.value,calculation:f.kind==='publication'?f.value.calculation:view?.calculations.find(c=>c.candidate_id===f.value.id)?.calculation})).filter(f=>toPageModel(f.candidate?.model)===pageModel);
 // Reading a company should show its confirmed content immediately. An explicit
 // choice (including empty) wins; tied timestamps require an exact user choice.
 const confirmedSources=displaySources.filter(row=>row.kind==='publication'&&Number.isSafeInteger(row.value.confirmed_ms)&&row.value.confirmed_ms>0
  &&row.candidate?.scope?.owner===view?.scope.owner&&row.candidate?.scope?.catalog===view?.scope.catalog&&row.candidate?.scope?.entity===view?.scope.entity);
 const latestConfirmedMs=confirmedSources.reduce((latest,row)=>Math.max(latest,row.value.confirmed_ms),0);
 const latestConfirmed=confirmedSources.filter(row=>row.value.confirmed_ms===latestConfirmedMs);
 const selectedDisplayId=displayIds[pageModel]??(latestConfirmed.length===1?latestConfirmed[0].id:'');
 const selectedSource=displaySources.find(row=>row.id===selectedDisplayId);
 const draftPublication=preview?.publication&&toPageModel(preview.publication.frozen_candidate?.model)===pageModel?preview.publication:null;
 const shownCandidate=draftPublication?.frozen_candidate??selectedSource?.candidate;
 const shownCalculation:ValuationDisplayCalculation|undefined=draftPublication?.calculation??selectedSource?.calculation;
 const computed=shownCalculation?.status.status==='computed'?shownCalculation.status.details:null;
 const priceSources=selectedSource?.kind==='publication'?(view?.price_comparisons??[]).filter(c=>c.valuation.id===selectedSource.value.id&&c.valuation.fingerprint===view?.publication_fingerprints?.[selectedSource.value.id]):[];
 const comparison=priceSources.find(c=>c.observation_id===priceId);
 const priceDetails=!draftPublication&&comparison?.status.status==='computed'&&comparison.status.details.currency===computed?.currency?comparison.status.details:null;
 const scenarioNotes=shownCandidate?.per_share_scenarios?.map((row:RecordValue)=>`${pageModel==='PE'?'EPS':'FCF'} ${row.value??'—'} × ${row.multiple??'—'}倍`)??(shownCandidate?.model==='fcff_forward_multiple'?shownCandidate.scenarios?.map((row:RecordValue)=>`FCFF ${row.fcff??'—'} × ${row.multiple??'—'}倍`):shownCandidate?.model==='fcff_dcf'?shownCandidate.dcf?.scenarios?.map((row:RecordValue)=>`${row.annual_fcff?.length??'—'}年FCFF · WACC ${shownCandidate.dcf.discount_rate??'—'}`):undefined);
 const nativeUnit=({units:'原币单位',thousands:'千',millions:'百万'} as Record<string,string>)[shownCandidate?.monetary_unit??'']??'单位待核对';
 const basisValue=shownCandidate?.model==='equity_free_cash_flow_multiple'?`${shownCandidate.per_share_scenarios?.[1]?.value??'—'} ${computed?.currency??''}/股`:shownCandidate?.model==='fcff_forward_multiple'?`${shownCandidate.scenarios?.[1]?.fcff??'—'} ${computed?.currency??''}（${nativeUnit}）`:shownCandidate?.model==='fcff_dcf'?shownCandidate.dcf?.scenarios?.[1]?.annual_fcff?.join(' → '):undefined;
 const forecastPeriod=valuationForecastPeriod(shownCandidate);
 const pageData:ValuationPageData|undefined=computed?{forecastPeriod:forecastPeriod?`${forecastPeriod.start.slice(0,10)} — ${forecastPeriod.end.slice(0,10)}（UTC）`:undefined,currency:computed.currency,scenarios:computed.scenarios,fair:computed.fair_range,ideal:computed.ideal_range[0],idealCaption:'理想建仓区间下界',attractive:computed.attractive_price,scenarioNotes,eps:pageModel==='PE'?shownCandidate?.per_share_scenarios?.[1]?.value:undefined,price:priceDetails?.price,priceDate:priceDetails&&comparison?new Date(comparison.observed_ms).toISOString().slice(0,10):undefined,safety:priceDetails?.scenarios[1].safety_margin.percent,upside:priceDetails?.scenarios[1].price_change.percent,drawdown:priceDetails?.drawdown_to_bear.percent,basisLabel:pageModel==='PE'?'调整后EPS':shownCandidate?.model==='equity_free_cash_flow_multiple'?'基准每股股权FCF':shownCandidate?.model==='fcff_forward_multiple'?'基准FCFF':'基准FCFF路径',basisValue,basisNote:`${valuationModelNames[computed.model]} · 理想建仓区间 ${computed.ideal_range[0]}–${computed.ideal_range[1]} ${computed.currency}/股`}:undefined;
 const attributionEntry=attributionSecurities?.get(entity);
 const latestFormal=redesigned&&view?latestConfirmedValuation(view):undefined;
 const formalCalculation:ValuationDisplayCalculation|undefined=latestFormal?.calculation;
 const quoted=usePublicQuotes(redesigned&&attributionEntry?[attributionEntry]:[],redesigned&&active&&!workbenchOpen);
 const marketQuote=attributionEntry?quoted.quotes[quoteKey(attributionEntry)]:undefined;
 const regularQuote=marketQuote?.regular??(!marketQuote?.session||marketQuote.session==='regular'?marketQuote:undefined);
 const confirmedSummary=latestFormal&&formalCalculation?.status.status==='computed'?{
  fair:formalCalculation.status.details.fair_range,currency:formalCalculation.status.details.currency,
  date:formatWorkspaceTime(latestFormal.confirmed_ms,true),
 }:undefined;
 const marketPrice=regularQuote&&Number.isFinite(Number(regularQuote.price))&&Number(regularQuote.price)>0?{
  value:`${regularQuote.price} ${security?.currency??''}`,
  date:regularQuote.time,
 }:undefined;

 const layout=confirmedLayout&&<ValuationPageView confirmedSummary={confirmedSummary} marketPrice={marketPrice} loading={busy} onRead={()=>void refresh()} companyPicker={<ResearchSelect popupOnly label="选择估值公司" value={entity} disabled={busy||draftUncertain} onValueChange={value=>void selectCompany(value)} triggerContent={<>{security?<CompanyName name={security.name??security.symbol} symbol={security.symbol}/>:<span>未选择公司</span>}<WorkspaceIcon name="arrow"/></>}>{selectableSecurities.length?selectableSecurities.map(s=><option key={s.instrument} value={s.instrument}>{s.name??s.symbol} · {s.symbol}</option>):<option value="" disabled>暂无自选股票</option>}</ResearchSelect>} companyError={companyError?<div className="valuation-company-error" role="alert">{companyError}<button type="button" onClick={()=>void selectCompany(entity)} disabled={busy}>重试</button></div>:undefined} onChooseSecurity={onChooseSecurity} heading={confirmedHeading} name={security?.name} symbol={security?.symbol} model={pageModel} onModel={setPageModel} onSwitch={()=>openWorkbench('switch')} state={draftPublication?'待确认':selectedSource?.kind==='publication'?`已确认 v${selectedSource.value.version}`:selectedSource?'候选':'未选择版本'} data={pageData} canEdit={Boolean(security&&view)&&!readonly} canRead={Boolean(shownCalculation)} onAttribution={attributionNamespace&&attributionEntry?()=>openWorkbench("attribution"):undefined} onAction={openWorkbench} versionControls={<><label>估值版本<ResearchSelect label="显示的估值版本" value={selectedDisplayId} onValueChange={value=>{setDisplayIds(previous=>({...previous,[pageModel]:value}));setPriceId('')}}><option value="">选择精确版本</option>{displaySources.map((row,index)=><option key={row.id} value={row.id}>{row.kind==='publication'?valuationPublicationLabel(row.value,displaySources.filter(source=>source.kind==='publication').map(source=>source.value)):'候选记录 '+String(index+1)}</option>)}</ResearchSelect></label><label>价格观察<ResearchSelect label="显示的价格观察" value={priceId} onValueChange={setPriceId}><option value="">选择同版本价格来源</option>{priceSources.map((row,index)=><option key={row.observation_id} value={row.observation_id}>观察 {index+1} · {Number.isSafeInteger(row.observed_ms)&&Math.abs(row.observed_ms)<=8.64e15?new Date(row.observed_ms).toLocaleString('zh-CN'):'观察时间待核对'}</option>)}</ResearchSelect></label></>}/>;
 const mappedLayout=confirmedLayout||opportunityLayout;
 const taskVisible=(...actions:string[])=>!mappedLayout||actions.includes(workbenchAction);
 const readingTask=workbenchAction==='sources'||workbenchAction==='sensitivity';
 const selectedCandidateId=draftPublication?.frozen_candidate?.id??(selectedSource?.kind==='candidate'?selectedSource.value.id:undefined);
 const publicationReasonField=<label>人工估值发布理由<input aria-label="估值发布理由" value={reason} disabled={busy||draftUncertain} onChange={e=>setReason(e.target.value)}/></label>;
 const taskContext=mappedLayout&&view&&<div className="valuation-task-context" hidden={!taskVisible('sources','sensitivity','confirm')}><div className="valuation-task-security"><strong>{security?.name??'公司待核对'}</strong><span>{security?.symbol}</span></div><WorkspaceSectionTabs label="审阅估值模型" items={['PE','FCF','DCF']} value={pageModel} onChange={value=>{setPageModel(value as ValuationPageModel);setPriceId('')}} disabled={busy||draftUncertain}/><label>估值版本<ResearchSelect label="当前估值版本" value={selectedDisplayId} disabled={busy||draftUncertain||Boolean(preview)} onValueChange={value=>{setDisplayIds(previous=>({...previous,[pageModel]:value}));setPriceId('')}}><option value="">选择精确版本</option>{displaySources.map((row,index)=><option key={row.id} value={row.id}>{row.kind==='publication'?valuationPublicationLabel(row.value,displaySources.filter(source=>source.kind==='publication').map(source=>source.value)):'候选记录 '+String(index+1)}</option>)}</ResearchSelect></label>{!selectedSource&&!draftPublication&&<p role="status">请选择要{workbenchAction==='confirm'?'确认的候选':'查看的估值'}版本。</p>}{workbenchAction==='confirm'&&selectedSource?.kind==='publication'&&!preview&&<p role="status">此版本已确认。若需发布新版本，请先保存新的估值假设，再选择候选记录。</p>}</div>;
 const selectedReport=view?.reports.find(report=>report.observation?.id===selectedReportId);
 const opportunityRows=(view?.reports??[]).filter(report=>opportunityFilter==='all'||report.status===opportunityFilter).map(report=>{
  const stamp=report.observation?.observed_ms;
  const date=typeof stamp==='number'&&Number.isFinite(stamp)&&Math.abs(stamp)<=8.64e15?new Date(stamp).toISOString().slice(0,16).replace('T',' ')+' UTC':'时间待核对';
  const version=publications.find(p=>p.id===report.valuation?.id)?.version;
  return {id:String(report.observation?.id??''),name:security?.name??'证券名称待核对',symbol:security?.symbol??'—',state:report.status,stateLabel:opportunityStatusText(report.status),conditions:opportunityRestrictionText(report),version:version===undefined?'版本待核对':`v${version}`,time:date,onOpen:(trigger?:HTMLButtonElement)=>openReport(String(report.observation?.id??''),trigger)};
 }).filter(row=>!opportunityQuery.trim()||[row.name,row.symbol,row.conditions,row.stateLabel].some(text=>text.toLocaleLowerCase().includes(opportunityQuery.trim().toLocaleLowerCase())));
 const opportunityIndex=opportunityLayout&&<><div hidden={!!selectedReportId}><OpportunityPageView heading={confirmedHeading} entity={entity} onEntity={value=>{if(value)void selectCompany(value);else{chooseEntity(value);if(draftDirty)openWorkbench('switch')}}} securities={securities.map(s=>({id:s.instrument,name:s.name,symbol:s.symbol}))} onRead={()=>void refresh()} onNew={()=>openWorkbench('observe')} onChooseSecurity={onChooseSecurity} readDisabled={!security||busy||draftUncertain} newDisabled={!view||!publications.length||readonly||busy||draftUncertain} filter={opportunityFilter} onFilter={setOpportunityFilter} query={opportunityQuery} onQuery={setOpportunityQuery} rows={opportunityRows} status={busy?<p role="status">正在读取观察记录…</p>:message?<p role="status">{message}</p>:undefined}/></div>{selectedReportId&&<section data-navigation-depth="detail" ref={reportReader} className="opportunity-detail-page">{confirmedHeading}<WorkspaceSectionHeading title="机会观察" onBack={closeReport} backLabel="返回机会观察"/>{selectedReport?<><OpportunityReportReading report={selectedReport} research={view?.research??[]} comparisons={view?.price_comparisons}/><button type="button" onClick={()=>openWorkbench('report')}>查看版本与后续处理</button></>:<p role="status">当前范围未找到这份观察报告，请返回重新读取。</p>}</section>}</>;
 return <JournalDraftContext.Provider value={registerDraft}><div className={confirmedLayout||opportunityLayout?"valuation-confirmed-root":undefined}>{pendingFrozen&&<section className="workspace-form-layout" aria-label="冻结估值版本交接"><p>原日志保持冻结版本。读取失败时保留当前估值与输入。</p><WorkspaceFormActions><button type="button" disabled={busy||draftUncertain||Boolean(preview||observationPreview)} onClick={()=>void readFrozenValuation()}>{pendingFrozen.opportunity?'读取此机会原观察':'读取此冻结估值版本'}</button>{draftDirty&&(entity!==pendingFrozen.instrument||view?.scope.catalog!==pendingFrozen.catalog)&&<button type="button" disabled={busy||draftUncertain||Boolean(preview||observationPreview)} onClick={()=>void readFrozenValuation(true)}>放弃当前估值草稿并读取</button>}<button type="button" disabled={busy} onClick={()=>{receivedSecurityRevision.current=ordinarySecurityTarget?.revision??0;setPendingFrozen(null)}}>留在当前估值</button>{onReturnToJournal&&<button type="button" disabled={busy} onClick={()=>{setPendingFrozen(null);onReturnToJournal()}}>返回原投资日志</button>}</WorkspaceFormActions>{message&&<p role="status">{message}</p>}</section>}{frozenOpportunity&&<section className="opportunity-detail-page" aria-label="日志引用的机会原观察"><WorkspaceSectionHeading title="机会原观察" onBack={()=>{setFrozenOpportunity(null);onReturnToJournal?.()}} backLabel="返回原投资日志"/><OpportunityReportReading report={frozenOpportunity} research={[]}/><details><WorkspaceDisclosureSummary>日志冻结报告与原观察</WorkspaceDisclosureSummary><Json value={frozenOpportunity}/></details></section>}<div hidden={Boolean(frozenOpportunity)}><div ref={overviewRoot} hidden={(confirmedLayout||opportunityLayout)&&workbenchOpen}>{layout}{opportunityIndex}</div><div ref={originalWorkbench} data-navigation-depth={confirmedLayout||opportunityLayout?"detail":undefined} className={confirmedLayout||opportunityLayout?"valuation-workbench-page workspace-research-detail":undefined} data-task={workbenchAction} hidden={(confirmedLayout||opportunityLayout)&&!workbenchOpen}>{(confirmedLayout||opportunityLayout)&&<>{confirmedHeading}<WorkspaceSectionHeading className="valuation-workbench-heading" title={workbenchTitle[workbenchAction]??'估值审阅'} onBack={frozenOrigin&&onReturnToJournal?()=>{setFrozenOrigin(false);onReturnToJournal()}:closeWorkbench} disabled={busy||draftUncertain} backLabel={frozenOrigin&&onReturnToJournal?"返回原投资日志":opportunityLayout?'返回机会观察':'返回估值概览'}/></>}<div className={confirmedLayout||opportunityLayout?'valuation-workbench-content ledger-shell ordinary-research-shell':undefined}><details aria-label="透明估值与机会审阅" open><summary hidden={confirmedLayout||opportunityLayout}>透明估值与机会审阅 · 本地人工</summary>{!(confirmedLayout||opportunityLayout)&&<><p>人工估值候选须绑定正式研究与证据，计算和发布分别审阅。价格进入区间不等于可以买；报告仅供人工复核，不下单、不写账本。</p><p>FCFF 倍数、P/E、股权 P/FCF 与 FCFF DCF 各自冻结模型版本和输入；DCF 使用逐年 FCFF、WACC、永续增长和净现金桥。悲观、基准、乐观情景与模型内9格敏感性由程序计算。</p></>}{pendingSecurityTarget&&<section className="ordinary-research-target" aria-label="同证券估值交接"><p>来自个股概览：{securities.find(s=>s.instrument===pendingSecurityTarget.instrument)?.symbol}。选用后仍须核对原估值与机会来源，缺项保持未知。</p><button type="button" disabled={busy||draftUncertain} onClick={()=>{if(pendingSecurityTarget.instrument!==entity)chooseEntity(pendingSecurityTarget.instrument);setPendingSecurityTarget(null)}}>选用此证券核对估值与机会</button><button type="button" disabled={busy} onClick={()=>setPendingSecurityTarget(null)}>保留当前估值证券</button></section>}<div className="valuation-workbench-scope" hidden={!taskVisible('switch')}><label>公司<ResearchSelect label="估值证券" value={entity} disabled={busy||draftUncertain} onValueChange={chooseEntity}><option value="">选择公司</option>{securities.map(s=><option key={s.instrument} value={s.instrument}>{s.name??s.symbol} · {s.symbol}</option>)}</ResearchSelect></label><button disabled={busy||draftUncertain||!security||pendingEntity!==null} onClick={()=>void refresh()}>读取估值与机会</button></div>
 {pendingEntity!==null&&<section role="alert" className="workspace-form-layout valuation-company-replacement"><p>估值或机会草稿尚未保存。切换到{securities.find(item=>item.instrument===pendingEntity)?.name??"其他公司"}会丢弃当前输入。</p><WorkspaceFormActions><button disabled={busy||draftUncertain} onClick={()=>{setPendingEntity(null);if(confirmedLayout||opportunityLayout)openWorkbench(replacementReturnAction.current)}}>继续编辑估值与机会</button><button disabled={busy||draftUncertain} onClick={async()=>{if(!await invalidateObservationPreview())return;if(!pendingEntity){replaceEntity(pendingEntity);return;}await selectCompany(pendingEntity,true)}}>丢弃草稿并切换公司</button></WorkspaceFormActions></section>}
 {rawUncertain&&<button disabled={busy} onClick={()=>void verifyRawDraft()}>核对高级估值候选保存状态</button>}
 {finishUncertain&&<button disabled={busy} onClick={()=>void verifyFinished()}>核对估值与机会保存状态</button>}
 {taskContext}{view&&attributionNamespace&&attributionEntry&&taskVisible('attribution')&&<ValuationAttribution key={attributionNamespace+attributionEntry.id} namespace={attributionNamespace} entry={attributionEntry} readonly={readonly} originals={view.research.filter(r=>r.kind==='original').map(r=>r.fact as {id:string;title?:string;document_sha256:string})}/>}
 {view&&<section aria-label="估值结果与机会条件" className="valuation-results" hidden={!taskVisible('versions','sources','sensitivity','report')}><div hidden={mappedLayout}><h3>估值结果与机会条件</h3><p>正式估值 {publications.length} 版 · 历史观察 {view.reports.length} 条</p>{!publications.length&&<p>尚无正式估值，合理价格与买点未知。下方候选计算不代表已发布结果。</p>}{!view.reports.length&&<p>尚无机会观察；风险、现金与仓位条件未知。</p>} </div><div hidden={!taskVisible('versions')}>{mappedLayout&&publications.length<2&&<p role="status">至少需要两个已确认版本才能比较，当前有 {publications.length} 个。</p>}<ValuationVersionComparison publications={publications}/></div>{publications.map(p=><details key={p.id} data-valuation-publication={p.id} hidden={mappedLayout&&(!readingTask||Boolean(draftPublication)||selectedSource?.kind!=='publication'||selectedSource.value.id!==p.id)} open className="valuation-reading-card"><summary>正式估值 v{p.version}</summary><ValuationCalculationView candidate={p.frozen_candidate} calculation={p.calculation}/><details><summary>核对冻结研究与财务来源</summary><ValuationPublicationSources publication={p} research={view.research} thesisFingerprints={view.thesis_fingerprints} evidenceFingerprints={view.evidence_fingerprints}/></details><details><summary>版本原文与精确锚点</summary><Json value={p}/></details>{!readonly&&onDecisionHandoff&&security?.catalog===view.scope.catalog&&security.instrument===view.scope.entity&&p.frozen_candidate?.scope?.owner===view.scope.owner&&p.frozen_candidate?.scope?.catalog===view.scope.catalog&&p.frozen_candidate?.scope?.entity===view.scope.entity&&<WorkspaceFormActions><button type="button" aria-label="引用此正式估值写入投资日志" onClick={()=>onDecisionHandoff({kind:"valuation",catalog:view.scope.catalog,instrument:view.scope.entity,publicationId:p.id})}>写入投资日志</button></WorkspaceFormActions>}</details>)}{view.reports.map(r=><section hidden={mappedLayout&&(workbenchAction!=='report'||r.observation.id!==selectedReportId)} data-opportunity-report={r.observation.id} className="valuation-reading-card" key={r.observation.id} aria-label={"机会观察与决定 "+r.observation.id}><OpportunityReportReading report={r} research={view.research} comparisons={view.price_comparisons}/><details><summary>观察原文／版本与计算锚点</summary><Json value={r}/></details>{!readonly&&onDecisionHandoff&&security?.catalog===view.scope.catalog&&security.instrument===view.scope.entity&&r.observation.scope?.owner===view.scope.owner&&<button type="button" aria-label={`以机会观察 ${r.observation.id} 建立决定`} onClick={()=>onDecisionHandoff({kind:"opportunity",catalog:view.scope.catalog,instrument:view.scope.entity,publicationId:r.valuation.id,observationId:r.observation.id})}>引用此精确机会观察建立投资决定草稿</button>}</section>)}</section>}
 {storageKind==='identity'&&<div hidden={!taskVisible('observe')}>{sourceControls}</div>}{view&&!readonly&&<details aria-label="机会条件编辑" className="valuation-edit-section" hidden={!taskVisible('observe')}><summary hidden={mappedLayout}>填写或修改机会条件</summary><OpportunityObservationForm storageKind={storageKind} key={`${view.scope.owner}:${view.scope.catalog}:${view.scope.entity}`} scope={view.scope} publications={publications.map(p=>({...p,reference_fingerprint:view.publication_fingerprints?.[p.id]}))} research={view.research.map(r=>({...r,fact:{...r.fact,reference_fingerprint:view.evidence_fingerprints?.[r.fact.id]}}))} source={portfolioSource} disabled={busy||draftUncertain} savedRevision={observationSaved} onPrepare={prepareSourceObservation} onEdit={()=>{void invalidateObservationPreview()}}/></details>}
 {view&&<><p hidden={mappedLayout}>当前身份 {view.scope.owner} · 估值正式版本 {publications.length} · 观察 {view.reports.length}</p>{!readonly&&<details aria-label="估值假设编辑" className="valuation-edit-section workspace-form-layout" hidden={!taskVisible('edit')}><summary hidden={mappedLayout}>编辑估值假设与发布理由</summary>
 <ValuationCandidateForm requestedThesisId={ordinarySecurityTarget?.catalog===view.scope.catalog&&ordinarySecurityTarget.instrument===view.scope.entity?ordinarySecurityTarget.publicationId:undefined} privateDraftEnabled={storageKind!=='ordinary'} ordinaryDraftNamespace={storageKind==='ordinary'?ordinaryDraftNamespace:undefined} key={`${view.scope.owner}:${view.scope.catalog}:${view.scope.entity}`} scope={view.scope} theses={thesisVersions} research={view.research} publications={publications} currency={security?.currency??""} disabled={busy||finishUncertain||rawUncertain} onSave={saveValuationCandidate} onVerify={verifyValuationCandidate}/>
 {storageKind==='identity'&&(<details><summary>高级估值 JSON 与条件观察输入</summary><label>正式估值版本<select aria-label="机会估值版本" value={publication} onChange={e=>setPublication(e.target.value)} disabled={busy||draftUncertain}><option value="">请选择精确版本</option>{publications.map(p=><option key={p.id} value={p.id}>{p.id} · v{p.version}</option>)}</select></label><button disabled={busy||draftUncertain||!publication} onClick={()=>void templateObservation()}>填写人工观察条件</button><p>当前输入：{inputKind==="candidate"?"人工估值候选":"机会观察"}。估值候选请优先使用上方人工表单明确选择财务事实；高级 JSON 由本人逐项填写和核对。所有金额/倍数/折现率用十进制字符串，日期为UTC毫秒，缺值为null；DCF 年数必须和预测区间一致，WACC 必须高于每个永续增长率。观察不从真实仓位或现金推断。价格证据需绑定研究中已归档的精确公共事实 ID/指纹。输入变化后须重新勾选。</p><textarea aria-label="估值输入 JSON" rows={15} value={raw} disabled={busy||draftUncertain} onChange={e=>{setRaw(e.target.value);setAuthorized(false)}}/><label><input style={{width:"auto",minHeight:0}} type="checkbox" checked={authorized} onChange={e=>setAuthorized(e.target.checked)} disabled={busy||draftUncertain}/>本人已审阅并允许保存这些本地合成输入及证据引用</label><button disabled={busy||draftUncertain||!authorized||!raw} onClick={()=>void saveRawDraft()}>{inputKind==="candidate"?"确认保存估值输入":"预览人工机会观察"}</button></details>)}{!mappedLayout&&publicationReasonField}</details>}{mappedLayout&&!readonly&&<div className="valuation-confirm-reason workspace-form-layout" hidden={!taskVisible('confirm')||Boolean(preview)||selectedSource?.kind!=='candidate'}>{publicationReasonField}</div>}
 <section aria-label="程序估值与敏感性" className="valuation-calculations workspace-form-layout" hidden={!taskVisible('confirm','sources','sensitivity')||Boolean(mappedLayout&&draftPublication)}>{view.calculations.map((row,index)=><details key={row.candidate_id} data-valuation-candidate={row.candidate_id} hidden={mappedLayout&&row.candidate_id!==selectedCandidateId} open={mappedLayout?true:undefined}><summary>候选计算 {index+1} · {row.calculation.status.status==='computed'?'已计算':'待核对'}</summary><ValuationCalculationView candidate={view.facts.find(f=>f.kind==="candidate"&&f.value.id===row.candidate_id)?.value} calculation={row.calculation}/><details><summary>计算原文与精确锚点</summary><Json value={row.calculation}/></details>{taskVisible('confirm')&&!readonly&&!publications.some(p=>p.frozen_candidate.id===row.candidate_id)&&<button disabled={busy||draftUncertain||!reason.trim()||row.calculation.status.status!=="computed"} onClick={()=>void perform({action:"valuation_prepare",candidate_id:row.candidate_id,reason})}>预览人工估值发布</button>}</details>)}</section>
 {preview&&!readonly&&<section aria-label="估值发布预览" className="workspace-form-layout" hidden={!taskVisible('confirm','sources','sensitivity')}><h3>冻结估值与证据审阅预览</h3><ValuationCalculationView candidate={preview.publication.frozen_candidate} calculation={preview.publication.calculation}/><details><summary>发布预览原文与精确锚点</summary><Json value={preview}/></details><div className="valuation-confirm-actions" hidden={!taskVisible('confirm')}><label><input style={{width:"auto",minHeight:0}} type="checkbox" aria-label="确认人工估值发布" checked={checked} disabled={busy||draftUncertain} onChange={e=>setChecked(e.target.checked)}/>本人确认该公式、计算、证据、正式研究与审阅指纹，发布不可变版本</label><button disabled={busy||draftUncertain||!checked} onClick={()=>void finishDraft("publication")}>确认发布估值版本</button><button disabled={busy||draftUncertain} onClick={()=>void perform({action:"valuation_finish",token:preview.token,publish:false,confirmed:false})}>取消估值发布</button></div></section>}
 {observationPreview&&!readonly&&<section aria-label="机会观察预览" className="workspace-form-layout" hidden={!taskVisible('observe')}><h3>冻结人工观察与门禁报告</h3><OpportunityReportReading report={observationPreview.report} research={view?.research??[]} comparisons={view?.price_comparisons}/><details><summary>观察预览原文与精确锚点</summary><Json value={observationPreview}/></details><label><input style={{width:"auto",minHeight:0}} type="checkbox" aria-label="确认人工机会观察" checked={observationChecked} disabled={busy||draftUncertain} onChange={e=>setObservationChecked(e.target.checked)}/>本人确认这些价格、版本、现金/风险/仓位条件，仅保存观察</label><button disabled={busy||draftUncertain||!observationChecked} onClick={()=>void finishDraft("observation")}>确认保存机会观察</button><button disabled={busy||draftUncertain} onClick={()=>void perform({action:"valuation_observation_finish",token:observationPreview.token,publish:false,confirmed:false})}>取消机会观察</button></section>}
</>}{message&&!pendingFrozen&&<p role="status">{message}</p>}</details></div></div></div></div></JournalDraftContext.Provider>
}
