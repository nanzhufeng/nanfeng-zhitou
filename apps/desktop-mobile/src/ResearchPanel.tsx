import type {QuestionCheckpoint} from './useQuestionCheckpoint';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import './private-research.css';
import {WorkspaceIcon} from './WorkspaceIcon';
import {ResearchDecisionHistory} from './ResearchDecisionHistory';
import {ResearchDecisionSnapshotForm} from './ResearchDecisionSnapshotForm';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {ResearchBranchComparison,ResearchPublicationReview} from './ResearchEditingReview';
export {ResearchBranchComparison} from './ResearchEditingReview';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import type {JournalRelatedScope} from './JournalPageWorkspace';
import {researchBranch} from './researchPresentation';
import {useMobileBack} from './mobileBack';
import {ResearchFactReview} from './ResearchFactReview';
import {ResearchDetailScope} from './ResearchDetailScope';
import {ResearchReader} from './ResearchReader';
import {ResearchSelect} from './ResearchSelect';
import {MeetingCalendarPanel} from "./MeetingCalendarPanel";
import {SellFollowupPanel,type SellFollowupSeed} from "./SellFollowupPanel";
import {TypedDecisionPanel,type DecisionReferenceSeed,type DecisionResearchSeed,type FrozenResearchTarget,type FrozenValuationTarget} from "./TypedDecisionPanel";
import {InvestmentReviewPanel,type ReviewDecisionSeed} from "./InvestmentReviewPanel";
import {ResearchEvidenceSummary} from "./ResearchEvidenceSummary";
import {ResearchArchiveList} from "./ResearchArchiveList";
import {ResearchOriginalForm} from "./ResearchOriginalForm";
import {ResearchArchiveTradeTable} from "./ResearchArchiveTradeTable";
import {ResearchImageContext,ResearchImageChooseContext,validateImage,type ImageExtraction} from './researchImage';
import {ResearchPdfScanContext,ResearchPdfChooseContext,validatePdfScan,validatePdfCropRequest,validatePdfRectificationRequest,PDF_SCAN_PREVIEW_VERSION,PDF_SCAN_RECTIFICATION_VERSION,type PdfScanExtraction} from './researchPdfScan';
import type {ComponentProps} from 'react';
import {ResearchQuestions,type ResearchQuestion} from "./ResearchQuestions";
import {PrivateDraftContext,type CandidateCheckpoint} from './PrivateCandidateCheckpoint';
import {OrdinaryResearchDraftContext,ordinaryPendingInput} from './OrdinaryResearchDraft';
import {materialFingerprint,type MaterialCheckpoint,type MaterialSnapshot} from './OrdinaryResearchMaterialDraft';
import {usePrivateResearchResume,PrivateResearchResumeActiveContext} from './PrivateResearchResume';
import {useOrdinaryResearchResume} from './OrdinaryResearchResume';
import {MarketInsightOriginalLink} from "./MarketInsightOriginalLink";
import {buildResearchStudyIndex,filterResearchStudies} from "./researchStudyIndex";
import {ResearchStudySources,ResearchPublicationSources} from "./ResearchStudySources";
import {ResearchPublicationBody} from "./ResearchPublicationBody";
import type {MarketInsight} from "./MarketInsightPanel";
import {JournalDraftContext,type JournalDraftState} from "./JournalDraftState";
import {useCallback,useContext,useEffect,useLayoutEffect,useRef,useState} from "react";
import type {LedgerResponse,Security} from "./Ledger";
type Fact={kind:string;fact:Record<string,any>};
export type ResearchView={scope:{owner:string;catalog:string;entity:string};evidence_fingerprints?:Record<string,string>;publication_fingerprints?:Record<string,string>;facts:Fact[];questions:ResearchQuestion[];report:{publications:Record<string,any>[];latest_publication:Record<string,any>|null;candidates_pending:Record<string,any>[];pending_evidence_ids:string[];evidence_sets:import("./ResearchEvidenceSummary").EvidenceSetSummary[];decisions:Record<string,any>[];input_fingerprint:string}};
export type ResearchPreview={token:string;publication:Record<string,any>;command:Record<string,any>;prepared_ms:number};
export type ResearchComparison={as_of_ms:number;left:{version:number;frozen_candidate:{branch:string;title:string}};right:{version:number;frozen_candidate:{branch:string;title:string}};differences:{title_changed:boolean;body_changed:boolean;horizon_changed:boolean;evidence_set_changed:boolean;left_only_assumptions:string[];right_only_assumptions:string[];left_only_evidence:Record<string,unknown>[];right_only_evidence:Record<string,unknown>[]}};
const uid=()=>crypto.randomUUID().replaceAll("-","");
async function hash(v:unknown){const bytes=typeof v==="string"?new TextEncoder().encode(v):new TextEncoder().encode(JSON.stringify(v));return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes))).map(b=>b.toString(16).padStart(2,"0")).join("")}
const Json=({value}:{value:unknown})=><pre style={{whiteSpace:"pre-wrap",overflowWrap:"anywhere",maxHeight:400,overflow:"auto"}}>{JSON.stringify(value,null,2)}</pre>;

function ResearchReadingToggle({reading,readonly=false,disabled,onToggle}:{reading:boolean;readonly?:boolean;disabled:boolean;onToggle:(trigger:HTMLButtonElement)=>void}){
 const label=reading?(readonly?'查看资料':'按需编辑'):'返回阅读';
 return <button type="button" className="research-reading-toggle" title={label} disabled={disabled} aria-pressed={!reading} onClick={event=>onToggle(event.currentTarget)}><WorkspaceIcon name={reading?(readonly?'eye':'note'):'book'}/><span className="research-action-label">{label}</span></button>;
}
const inventoryThesis="0".repeat(32);
export function ResearchPanel(props:ComponentProps<typeof ResearchPanelContent>&{resumeActive?:boolean}){
 return <PrivateResearchResumeActiveContext.Provider value={Boolean(props.resumeActive)}><ResearchDocumentReaders readonly={props.readonly} request={props.request}><ResearchPanelContent {...props} resumeEditActive={Boolean(props.resumeActive)}/></ResearchDocumentReaders></PrivateResearchResumeActiveContext.Provider>;
}
export function ResearchDocumentReaders(props:{readonly:boolean;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;children:import('react').ReactNode}){
 return <ResearchImageChooseContext.Provider value={async(document,scope,candidate_id,rotation_quarters)=>{
  if(props.readonly)throw new Error('恢复工作区只读，禁止选择方向候选。');
  const response=await props.request({action:'account_reference' in scope?'fund_account_image_choose':'research_image_choose',scope,candidate_id,rotation_quarters}) as LedgerResponse&{research_image_ocr?:ImageExtraction};
  return validateImage(document,response.research_image_ocr,false);
 }}><ResearchImageContext.Provider value={async(document,scope,language,processing,automatic)=>{
  if(props.readonly)throw new Error('恢复工作区只读，禁止识别图像候选。');
  const {crop_bounds,rectification,...legacyProcessing}=processing??{};
  if(rectification&&(crop_bounds!==undefined||automatic))throw new Error('透视不能混用旧裁切或四方向试读。');
  const response=await props.request({action:'account_reference' in scope?'fund_account_image_ocr':'research_image_ocr',scope,document:Array.from(document),language,...(processing?{processing:legacyProcessing}:{}),...(crop_bounds?{crop_bounds}:{}),...(rectification?{rectification}:{}),...(automatic?{automatic:true}:{})}) as LedgerResponse&{research_image_ocr?:ImageExtraction};
  return validateImage(document,response.research_image_ocr,false);
 }}><ResearchPdfChooseContext.Provider value={async(document,scope,candidate_id,page_number,rotation_quarters)=>{
  if(props.readonly)throw new Error('恢复工作区只读，禁止选择扫描页方向。');
  const response=await props.request({action:'account_reference' in scope?'fund_account_pdf_choose':'research_pdf_choose',scope,candidate_id,page_number,rotation_quarters}) as LedgerResponse&{research_image_ocr?:PdfScanExtraction};
  return validatePdfScan(document,response.research_image_ocr,false);
 }}><ResearchPdfScanContext.Provider value={async(document,scope,language,processing,automatic,cropPages,preview,rectificationPages)=>{
  if(props.readonly)throw new Error('恢复工作区只读，禁止扫描候选。');
  if(cropPages){validatePdfCropRequest(cropPages);if(automatic)throw new Error('逐页裁切不能混用旧方向试读。');}
  if(rectificationPages){validatePdfRectificationRequest(rectificationPages);if(automatic||cropPages||preview||processing.rotation_quarters!==0||processing.scale_divisor!==1||Object.keys(processing).some(k=>!['rotation_quarters','scale_divisor'].includes(k)))throw new Error('逐页透视参数存在歧义。');}
  if(preview&&(automatic||cropPages))throw new Error('预览参数存在歧义。');
  const response=await props.request({action:'account_reference' in scope?'fund_account_pdf_scan':'research_pdf_scan',scope,document:Array.from(document),language,processing,...(automatic?{automatic:true}:{}),...(cropPages?{crop_pages:cropPages}:{}),...(rectificationPages?{rectification_pages:rectificationPages}:{}),...(preview?{preview:true}:{})}) as LedgerResponse&{research_image_ocr?:PdfScanExtraction};
  const result=await validatePdfScan(document,response.research_image_ocr,false);if(Boolean(preview)!==(result.parser_version===PDF_SCAN_PREVIEW_VERSION)||Boolean(rectificationPages)!==(result.parser_version===PDF_SCAN_RECTIFICATION_VERSION))throw new Error('扫描返回版本与请求不符。');if(cropPages)validatePdfCropRequest(cropPages,result);if(rectificationPages)validatePdfRectificationRequest(rectificationPages,result);return result;
 }}>{props.children}</ResearchPdfScanContext.Provider></ResearchPdfChooseContext.Provider></ResearchImageContext.Provider></ResearchImageChooseContext.Provider>;
}
function ResearchPanelContent({resumeEditRevision,resumeEditActive=false,readonly,securities,request,storageKind="private",onDraftChange,onUncertainChange,journal=false,decisionSeed,marketInsightSeed,marketInsightLinkRequest,onDirectoryBack,onJournal,frozenResearchRequest,holdingResearchTarget,ordinaryResearchTarget,reviewTargetId,reviewTargetRevision,decisionTargetId,decisionTargetRevision,sellCandidateTargetId,sellCandidateTargetRevision,meetingTarget,meetingTargetRevision,onDecisionHandoff,onResearchHandoff,onOpenValuation,onValuationContext,onReviewHandoff,onOpenDecision,onOpenTrade}:{resumeEditRevision?:number;resumeEditActive?:boolean;readonly:boolean;storageKind?:"private"|"ordinary";securities:Security[];request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;onDraftChange?:(dirty:boolean)=>void;onUncertainChange?:(uncertain:boolean)=>void;journal?:boolean;decisionSeed?:DecisionReferenceSeed|null;marketInsightSeed?:MarketInsight|null;marketInsightLinkRequest?:(operation:Record<string,unknown>)=>Promise<unknown>;onDirectoryBack?:()=>void;onJournal?:(trigger:HTMLButtonElement,scope:JournalRelatedScope)=>void;frozenResearchRequest?:{target:FrozenResearchTarget;revision:number}|null;holdingResearchTarget?:{instrument:string;revision:number}|null;ordinaryResearchTarget?:{instrument:string;catalog:string;revision:number;origin?:"watchlist"|"directory"}|null;reviewTargetId?:string|null;reviewTargetRevision?:number;decisionTargetId?:string|null;decisionTargetRevision?:number;sellCandidateTargetId?:string|null;sellCandidateTargetRevision?:number;meetingTarget?:{id:string;planId:string;index:number}|null;meetingTargetRevision?:number;onDecisionHandoff?:(seed:DecisionResearchSeed,trigger?:HTMLButtonElement,securityName?:string)=>void;onResearchHandoff?:()=>void;onOpenValuation?:(target:FrozenValuationTarget)=>void;onValuationContext?:(target:{catalog:string;instrument:string;publicationId?:string})=>void;onReviewHandoff?:(reviewId:string)=>void;onOpenDecision?:(decisionId:string)=>void;onOpenTrade?:(target:{accountId:string;tradeId:string})=>void}){
 const [entity,setEntity]=useState(""),[thesis,setThesis]=useState(""),[branch,setBranch]=useState("main"),[view,setView]=useState<ResearchView|null>(null),[raw,setRaw]=useState(""),[allowed,setAllowed]=useState(false),[preview,setPreview]=useState<ResearchPreview|null>(null),[comparison,setComparison]=useState<ResearchComparison|null>(null),[leftBranch,setLeftBranch]=useState("base"),[rightBranch,setRightBranch]=useState("bull"),[checked,setChecked]=useState(false),[reason,setReason]=useState(""),[context,setContext]=useState(""),[stage,setStage]=useState("plan"),[decisionChecked,setDecisionChecked]=useState(false),[operationBusy,setBusy]=useState(false),[message,setMessage]=useState("");
 const [switching,setSwitching]=useState(false);const busy=operationBusy||switching;
 const [originalDirty,setOriginalDirty]=useState(false),[originalRevision,setOriginalRevision]=useState(0),[preparedOriginalId,setPreparedOriginalId]=useState("");
 const [tableDirty,setTableDirty]=useState(false);
 const [navigationTouched,setNavigationTouched]=useState(false);
 const [reading,setReading]=useState(!journal),[directory,setDirectory]=useState(!journal);
 const panelElement=useRef<HTMLDetailsElement>(null);
 const readingOrigin=useRef<{scope:string;scroll:number;focus:HTMLElement|null}|null>(null);
 const readingScope=useRef('');readingScope.current=JSON.stringify([storageKind,view?.scope.owner,view?.scope.catalog,entity,thesis,branch]);
 const readingTransition=useRef<{scope:string;reading:boolean;section?:'questions'|'journal'}|null>(null);
 function changeReading(next:boolean,trigger?:HTMLButtonElement,section?:'questions'|'journal'){
  const main=panelElement.current?.closest<HTMLElement>('.investment-main');
  const scope=readingScope.current;
  if(!next)readingOrigin.current={scope,scroll:main?.scrollTop??0,focus:trigger??(document.activeElement instanceof HTMLElement?document.activeElement:null)};
  readingTransition.current={scope,reading:next,section};setReading(next);
 }
 // Restore after the committed visibility change, including native Back events.
 useLayoutEffect(()=>{
  const transition=readingTransition.current;if(!transition)return;
  readingTransition.current=null;
  const panel=panelElement.current,main=panel?.closest<HTMLElement>('.investment-main');
  if(!panel?.isConnected||!main||transition.scope!==readingScope.current||transition.reading!==reading)return;
  const bar=panel.closest('.investment-workspace')?.querySelector<HTMLElement>('.investment-topbar');
  const visibleTop=Math.max(main.getBoundingClientRect().top,bar?.checkVisibility({visibilityProperty:true})?bar.getBoundingClientRect().bottom:main.getBoundingClientRect().top);
  const target=!reading&&transition.section?panel.querySelector<HTMLElement>(transition.section==='questions'?(readonly?'.research-questions':'.research-question-composer'):'[data-research-related]'):null;
  if(target){let details=target.closest('details');while(details){details.open=true;details=details.parentElement?.closest('details')??null;}main.scrollTop+=target.getBoundingClientRect().top-visibleTop-16;(target.querySelector<HTMLElement>('h3,h4,summary')??target).focus({preventScroll:true});return;}
  const origin=readingOrigin.current;
  if(reading&&origin?.scope===transition.scope){main.scrollTop=origin.scroll;if(origin.focus?.isConnected)origin.focus.focus({preventScroll:true});}
  else{const heading=panel.querySelector<HTMLElement>('.research-detail-heading');if(heading)main.scrollTop+=heading.getBoundingClientRect().top-visibleTop-16;}
 },[reading,entity,thesis,branch,view?.scope.owner,view?.scope.catalog]);
 useMobileBack(storageKind==='ordinary'&&!journal&&!reading&&Boolean(view),()=>{if(!busy)changeReading(true)},40,()=>Boolean(panelElement.current?.checkVisibility({visibilityProperty:true})));
 const journalResearchOrigin=useRef<{scope:string;directory:boolean;reading:boolean}|null>(null);
 useLayoutEffect(()=>{
  const scope=JSON.stringify([view?.scope.owner,view?.scope.catalog,entity,thesis,branch]);
  if(journal){journalResearchOrigin.current={scope,directory,reading};setDirectory(false);setReading(false);return;}
  const origin=journalResearchOrigin.current;journalResearchOrigin.current=null;
  if(origin?.scope===scope){setDirectory(origin.directory);setReading(origin.reading);}
 },[journal]);
 const handledEditResume=useRef<number|undefined>(undefined);
 useEffect(()=>{if(storageKind!=='ordinary'||journal||!resumeEditActive||!resumeEditRevision||handledEditResume.current===resumeEditRevision)return;handledEditResume.current=resumeEditRevision;setDirectory(false);if(reading)changeReading(false)},[storageKind,journal,resumeEditActive,resumeEditRevision,reading]);
 const [evidenceDirty,setEvidenceDirty]=useState(false),[evidenceRevision,setEvidenceRevision]=useState(0),[preparedEvidenceId,setPreparedEvidenceId]=useState("");
 const [candidateDirty,setCandidateDirty]=useState(false),[candidateRevision,setCandidateRevision]=useState(0),[preparedCandidateId,setPreparedCandidateId]=useState("");
 const [questionDirty,setQuestionDirty]=useState(false);
 const questionCheckpoint=useRef<QuestionCheckpoint|null>(null);
 const registerQuestionCheckpoint=useCallback((checkpoint:QuestionCheckpoint|null)=>{questionCheckpoint.current=checkpoint},[]);
 const [questionUncertain,setQuestionUncertain]=useState(false);
 const [journalDrafts,setJournalDrafts]=useState<Record<string,JournalDraftState>>({});
 const inheritedDraftRegister=useContext(JournalDraftContext);
 const registerJournalDraft=useCallback((id:string,state:JournalDraftState|null)=>{setJournalDrafts(current=>{const next={...current};if(state)next[id]=state;else delete next[id];return next});inheritedDraftRegister?.("research-journal:"+id,state?{...state,label:state.label??"日志草稿",page:state.page??"journal"}:null)},[inheritedDraftRegister]);
 const journalDirty=Object.values(journalDrafts).some(state=>state.dirty);
 const [pendingFact,setPendingFact]=useState<{payload:Fact;originalId:string;evidenceId:string;candidateId:string;fingerprint?:string}|null>(null);
 const originalCheckpoint=useRef<MaterialCheckpoint|null>(null),evidenceCheckpoint=useRef<MaterialCheckpoint|null>(null);
 const registerOriginalCheckpoint=useCallback((checkpoint:MaterialCheckpoint|null)=>{originalCheckpoint.current=checkpoint},[]);
 const registerEvidenceCheckpoint=useCallback((checkpoint:MaterialCheckpoint|null)=>{evidenceCheckpoint.current=checkpoint},[]);
 function materialCheckpoint(kind:string){return kind==='original'?originalCheckpoint.current:kind==='evidence'?evidenceCheckpoint.current:null;}
 function recoverMaterialPending(pending:NonNullable<MaterialSnapshot['pending']>){
  setAllowed(false);setRaw('');setPendingFact({payload:{kind:pending.kind,fact:{id:pending.id}} as unknown as Fact,originalId:pending.kind==='original'?pending.id:'',evidenceId:pending.kind==='evidence'?pending.id:'',candidateId:'',fingerprint:pending.fingerprint});
  setMessage('已恢复原件／证据未决标识；请按原ID核对，未重发保存。');
 }
 const candidateCheckpoint=useRef<CandidateCheckpoint|null>(null);
 const privateClient=useContext(PrivateDraftContext),ordinaryClient=useContext(OrdinaryResearchDraftContext),privateDraftClient=storageKind==='ordinary'?ordinaryClient:privateClient;
 const registerCandidateCheckpoint=useCallback((checkpoint:CandidateCheckpoint|null)=>{candidateCheckpoint.current=checkpoint},[]);
 function recoverCandidatePending(payload:Record<string,any>){
  setRaw(JSON.stringify(payload,null,2));setAllowed(false);setPreparedCandidateId(String(payload.fact.id));
  setPendingFact({payload:payload as Fact,originalId:'',evidenceId:'',candidateId:String(payload.fact.id)});
  setMessage('已恢复上次候选标识，先核对原记录；没有重复发送保存或AI调用。');
 }
 const [pendingPublication,setPendingPublication]=useState<ResearchPreview|null>(null);
 const researchUncertain=questionUncertain||Boolean(pendingFact)||Boolean(pendingPublication);
 useEffect(()=>{onUncertainChange?.(researchUncertain)},[researchUncertain,onUncertainChange]);
 useEffect(()=>()=>{onUncertainChange?.(false)},[onUncertainChange]);
 const [pendingChange,setPendingChange]=useState<{run:()=>void}|null>(null);
 function replaceDraft(run:()=>void){if(pendingFact||pendingPublication||questionUncertain){setMessage("研究保存状态待核对，请先读取当前身份记录再替换范围。");return false}if(dirty||journalDirty){setPendingChange({run});return false}return true}
 const dirty=tableDirty||originalDirty||evidenceDirty||candidateDirty||questionDirty||Boolean(raw.trim())||Boolean(preview)||Boolean(pendingFact)||Boolean(pendingPublication);
 const canPreserveDrafts=storageKind==='ordinary'&&!tableDirty&&!journalDirty&&!preview&&!raw.trim()&&!researchUncertain&&(originalDirty||evidenceDirty||candidateDirty||questionDirty);
 useMobileBack(Boolean(pendingChange),()=>{if(!switching)setPendingChange(null)},100);
 async function preserveDraftsAndRead(){
  if(!pendingChange||!canPreserveDrafts||busy)return;
  const change=pendingChange;setSwitching(true);
  try{
   for(const [dirty,checkpoint] of [[originalDirty,originalCheckpoint.current],[evidenceDirty,evidenceCheckpoint.current],[candidateDirty,candidateCheckpoint.current],[questionDirty,questionCheckpoint.current]] as const){
    if(!dirty)continue;if(!checkpoint?.verifySaved)throw Error('草稿检查点暂不可核实');await checkpoint.verifySaved();
   }
   setPendingChange(null);setMessage('');change.run();
  }catch(error){setMessage(`未切换：${String(error)}。原输入保留，请先核对当前草稿。`)}finally{setSwitching(false)}
 }
 async function discardDraftsAndRead(){
  if(!pendingChange||busy||researchUncertain)return;
  const change=pendingChange;setSwitching(true);
  try{
   if(storageKind==='private'&&candidateDirty){if(!candidateCheckpoint.current?.discardUncommitted)throw Error('候选草稿尚未读取');await candidateCheckpoint.current.discardUncommitted();}
   if(storageKind==='private'&&questionDirty){if(!questionCheckpoint.current)throw Error('问题草稿尚未读取');await questionCheckpoint.current.discardUncommitted();}
   if(storageKind==='ordinary'){
    const drafts=([[originalDirty,originalCheckpoint.current],[evidenceDirty,evidenceCheckpoint.current],[candidateDirty,candidateCheckpoint.current],[questionDirty,questionCheckpoint.current]] as const).filter(([dirty])=>dirty);
    if(drafts.some(([,checkpoint])=>!checkpoint?.discardUncommitted))throw Error('草稿检查点不可核实');
    // Each checkpoint clears only its current scope with its original revision.
    // A failure keeps this page open so remaining inputs can be reviewed.
    for(const [,checkpoint] of drafts)await checkpoint!.discardUncommitted!();
   }
   setOriginalRevision(v=>v+1);setEvidenceRevision(v=>v+1);setCandidateRevision(v=>v+1);
   setRaw('');setAllowed(false);setPreview(null);setPendingChange(null);setMessage('');change.run();
  }catch(error){setMessage(`未完成丢弃，仍留在当前研究：${String(error)}。请核对剩余输入后重试。`)}finally{setSwitching(false)}
 }

 useEffect(()=>{onDraftChange?.(dirty||(!inheritedDraftRegister&&journalDirty))},[dirty,journalDirty,inheritedDraftRegister,onDraftChange]);
 useEffect(()=>()=>{onDraftChange?.(false)},[onDraftChange]);
 const [studyQuery,setStudyQuery]=useState(""),[sourceQuery,setSourceQuery]=useState("");
  const [pendingResearch,setPendingResearch]=useState<FrozenResearchTarget|null>(null);
  const [openedPublication,setOpenedPublication]=useState<{id:string;revision:number}|null>(null);
  const receivedFrozenResearch=useRef<number|undefined>(undefined);
  useEffect(()=>{
   if(!frozenResearchRequest){if(receivedFrozenResearch.current!==undefined)setPendingResearch(null);return;}
   if(frozenResearchRequest.revision===receivedFrozenResearch.current)return;
   receivedFrozenResearch.current=frozenResearchRequest.revision;setNavigationTouched(true);stageFrozenResearch(frozenResearchRequest.target);
  },[frozenResearchRequest,securities]);
  const [reviewDecisionSeed,setReviewDecisionSeed]=useState<ReviewDecisionSeed|null>(null);
  const [sellFollowupSeed,setSellFollowupSeed]=useState<SellFollowupSeed|null>(null);
 const [pendingHolding,setPendingHolding]=useState<string|null>(null);
 const receivedHoldingRevision=useRef(0);
 useEffect(()=>{
  if(!holdingResearchTarget||holdingResearchTarget.revision===receivedHoldingRevision.current)return;
  receivedHoldingRevision.current=holdingResearchTarget.revision;
  if(!securities.some(item=>item.instrument===holdingResearchTarget.instrument)){
   setMessage("持仓证券映射已变化，未替换当前研究草稿。请重新读取账户后再试。");return;
  }
  setPendingHolding(holdingResearchTarget.instrument);
 },[holdingResearchTarget,securities]);
 const [pendingOrdinary,setPendingOrdinary]=useState<{instrument:string;catalog:string;origin?:"watchlist"|"directory"}|null>(null);
 const receivedOrdinaryRevision=useRef(0),receivedOrdinaryOrigin=useRef<"watchlist"|"directory"|undefined>(undefined);
 useEffect(()=>{
  if(!ordinaryResearchTarget){if(receivedOrdinaryOrigin.current==='directory')receivedOrdinaryRevision.current=0;setPendingOrdinary(null);return;}
  if(ordinaryResearchTarget.revision===receivedOrdinaryRevision.current||busy)return;
  if(!securities.some(s=>s.instrument===ordinaryResearchTarget.instrument&&s.catalog===ordinaryResearchTarget.catalog))return;
  receivedOrdinaryRevision.current=ordinaryResearchTarget.revision;receivedOrdinaryOrigin.current=ordinaryResearchTarget.origin;
  if(ordinaryResearchTarget.origin==='directory')chooseEntity(ordinaryResearchTarget.instrument);
  else setPendingOrdinary(ordinaryResearchTarget);
 },[ordinaryResearchTarget,securities,busy]);
 const security=securities.find(s=>s.instrument===entity);
 useEffect(()=>{if(security&&view?.scope.catalog===security.catalog&&view.scope.entity===entity)onValuationContext?.({catalog:security.catalog,instrument:entity})},[security?.catalog,entity,view?.scope.catalog,view?.scope.entity,onValuationContext]);
 const studyIndex=buildResearchStudyIndex(view?.facts??[]);
 const studies=studyIndex.studies;
 const visibleStudies=filterResearchStudies(studies,studyQuery,sourceQuery);
 const selectedStudy=thesis?`${thesis}:${branch}`:"";
 const activeStudy=studies.find(item=>item.thesisId===thesis&&item.branch===branch);
 const ordinaryResume=useOrdinaryResearchResume({active:storageKind==='ordinary'&&!readonly,untouched:!navigationTouched&&!entity&&!thesis&&!dirty&&!journalDirty&&!pendingChange,directoryKey:securities.map(s=>`${s.catalog}:${s.instrument}`).sort().join('|'),knownScope:s=>securities.some(item=>item.catalog===s.catalog&&item.instrument===s.entity),request,onResume:(s,v)=>{setEntity(s.entity);setThesis(s.thesisId);setBranch(s.branch);setStudyQuery(s.query);setSourceQuery(s.source);setView(v);setMessage('');},position:security&&view?.scope.catalog===security.catalog&&view.scope.entity===entity&&(!thesis||activeStudy||candidateDirty)?{version:1,catalog:security.catalog,entity,thesisId:thesis,branch,query:studyQuery,source:sourceQuery}:null});
 const resume=usePrivateResearchResume({active:useContext(PrivateResearchResumeActiveContext)&&storageKind==='private'&&!readonly,untouched:!navigationTouched&&!entity&&!thesis&&!dirty&&!journalDirty&&!pendingChange,directoryKey:securities.map(s=>`${s.catalog}:${s.instrument}`).sort().join('|'),knownScope:scope=>securities.some(s=>s.catalog===scope.catalog&&s.instrument===scope.entity),onResume:scope=>{
  setEntity(scope.entity);setThesis(scope.thesis_id);setBranch(scope.branch);setStudyQuery('');setSourceQuery('');setRaw('');setAllowed(false);setView(null);setPreview(null);setComparison(null);
  void perform({action:'research_view',selection:{catalog:scope.catalog,entity:scope.entity,thesis_id:scope.thesis_id,branch:scope.branch}});
 }});
 function chooseEntity(value:string,confirmed=false){
  setNavigationTouched(true);
  if(value===entity)return;
  if(!confirmed&&!replaceDraft(()=>chooseEntity(value,true)))return;
  setDirectory(false);setReading(true);setPendingOrdinary(null);setPendingHolding(null);setEntity(value);setThesis("");setBranch("main");setStudyQuery("");setSourceQuery("");setRaw("");setAllowed(false);setView(null);setPreview(null);setComparison(null);
  const next=securities.find(item=>item.instrument===value);
  if(next)void perform({action:"research_view",selection:{catalog:next.catalog,entity:value,thesis_id:inventoryThesis,branch:"main"}},true);
 }
 function stageFrozenResearch(target:FrozenResearchTarget){
  setPendingChange(null);setPendingResearch(null);
  if(!securities.some(item=>item.catalog===target.catalog&&item.instrument===target.entity)||!/^[0-9a-f]{32}$/.test(target.thesisId)||!target.branch.trim()||!/^[0-9a-f]{32}$/.test(target.publicationId)){
   setMessage("冻结研究的证券范围或研究标识不可用，未切换当前研究。");return;
  }
  setPendingResearch(target);onResearchHandoff?.();
 }
 async function acceptFrozenResearch(confirmed=false){
  if(!pendingResearch||busy)return;
  if(!confirmed&&!replaceDraft(()=>void acceptFrozenResearch(true)))return;
  const target=pendingResearch;
  setDirectory(false);setReading(true);setOpenedPublication(null);setEntity(target.entity);setThesis(target.thesisId);setBranch(target.branch);setStudyQuery("");setSourceQuery("");setRaw("");setAllowed(false);setView(null);setPreview(null);setComparison(null);setPendingResearch(null);
  const response=await perform({action:"research_view",selection:{catalog:target.catalog,entity:target.entity,thesis_id:target.thesisId,branch:target.branch}});
  if(response&&!response.research_view)setMessage("指定研究分支未能重新读取；未将当前资料冒充决定所引版本。");
  else if(response?.research_view){
   const publication=response.research_view.report.publications.find(item=>item.id===target.publicationId),candidate=publication?.frozen_candidate,scope=response.research_view.scope;
   if(!candidate||candidate.scope?.owner!==scope.owner||candidate.scope?.catalog!==target.catalog||candidate.scope?.entity!==target.entity||candidate.thesis_id!==target.thesisId||candidate.branch!==target.branch)setMessage('已读取研究分支，但指定冻结正式版本未找到或范围不符；请核对原决定引用，不代入当前版本。');
   else setOpenedPublication(previous=>({id:target.publicationId,revision:(previous?.revision??0)+1}));
  }
 }
 function chooseStudy(value:string,confirmed=false){
  setNavigationTouched(true);
  const draft=(storageKind==='ordinary'?ordinaryResume.refs:resume.refs).find(item=>item.scope.entity===entity&&item.scope.catalog===security?.catalog&&`${item.scope.thesis_id}:${item.scope.branch}`===value);
  if(draft&&!studies.some(item=>`${item.thesisId}:${item.branch}`===value)){
   const read=()=>{setThesis(draft.scope.thesis_id);setBranch(draft.scope.branch);setRaw('');setAllowed(false);setView(null);setPreview(null);setComparison(null);void perform({action:'research_view',selection:{catalog:draft.scope.catalog,entity,thesis_id:draft.scope.thesis_id,branch:draft.scope.branch}})};
   if(confirmed||replaceDraft(read))read();return;
  }
  const study=studies.find(item=>`${item.thesisId}:${item.branch}`===value);
  if(!security||!study)return;
  if(!confirmed&&!replaceDraft(()=>chooseStudy(value,true)))return;
  setDirectory(false);setReading(true);setThesis(study.thesisId);setBranch(study.branch);setView(null);setPreview(null);setComparison(null);
  void perform({action:"research_view",selection:{catalog:security.catalog,entity,thesis_id:study.thesisId,branch:study.branch}});
 }
 function startStudy(confirmed=false){
  setNavigationTouched(true);
  if(!security||readonly)return;
  if(!confirmed&&!replaceDraft(()=>startStudy(true)))return;
  setDirectory(false);setReading(false);const id=uid();setThesis(id);setBranch("main");setRaw("");setView(null);setPreview(null);setComparison(null);
  void perform({action:"research_view",selection:{catalog:security.catalog,entity,thesis_id:id,branch:"main"}});
 }
 async function perform(o:Record<string,unknown>,openDefaultStudy=false){setBusy(true);setMessage("");if(o.action==='research_compare')setComparison(null);try{let r=await request(o);
  if(o.action==='research_view'){
   const selection=o.selection as {catalog?:string;entity?:string}|undefined,scope=r.research_view?.scope;
   if(!selection||!scope?.owner||scope.catalog!==selection.catalog||scope.entity!==selection.entity||(view&&scope.owner!==view.scope.owner))throw Error('研究读回范围不一致，请重新读取。');
  }
  if(o.action==='research_prepare'){
   const prepared=r.research_preview,candidate=prepared?.publication?.frozen_candidate;
   const expected=view?.report.candidates_pending.find(item=>item.id===o.candidate_id);
   if(!view||!prepared?.token||!candidate||!expected||!samePublication(candidate,expected)||!samePublication(candidate.scope,view.scope)||candidate.thesis_id!==thesis||candidate.branch!==branch||prepared.command.candidate_id!==o.candidate_id||prepared.command.reason!==o.reason||prepared.publication.reason!==o.reason)throw Error('研究预览与当前候选、范围或发布理由不一致，请重新读取。');
  }
  if(o.action==='research_compare'){
   const selection=o.selection as {left:{catalog:string;entity:string;thesis_id:string;branch:string};right:{catalog:string;entity:string;thesis_id:string;branch:string}};
   const result=r.research_comparison;
   for(const side of ['left','right'] as const){
    const candidate=result?.[side]?.frozen_candidate as Record<string,any>|undefined,target=selection?.[side];
    if(!view||!candidate||!target||!samePublication(candidate.scope,view.scope)||candidate.scope.catalog!==target.catalog||candidate.scope.entity!==target.entity||candidate.thesis_id!==target.thesis_id||candidate.branch!==target.branch)throw Error('研究分支比较回执范围不一致，请重新读取。');
   }
  }
  if(openDefaultStudy&&r.research_view){
   const facts=r.research_view.facts;
   // A newer unpublished draft must not hide the latest published study.
   const published=buildResearchStudyIndex(facts.filter(f=>f.kind==='publication')).studies[0];
   const study=published??buildResearchStudyIndex(facts).studies[0];
   if(study){const scope=r.research_view.scope;const selected=await request({action:'research_view',selection:{catalog:scope.catalog,entity:scope.entity,thesis_id:study.thesisId,branch:study.branch}});
    if(!selected.research_view||selected.research_view.scope.owner!==scope.owner||selected.research_view.scope.catalog!==scope.catalog||selected.research_view.scope.entity!==scope.entity)throw Error('研究版本读回范围不一致，请重新读取。');
    setThesis(study.thesisId);setBranch(study.branch);r=selected;
   }
  }
  if(r.research_view)setView(r.research_view);if(r.research_comparison)setComparison(r.research_comparison);if(r.research_preview){setPreview(r.research_preview);setChecked(false)}if(o.action==="research_finish"){setPreview(null);setMessage(o.publish?"":"已取消，未发布。")}return r}catch(e){if(o.action==="research_finish"&&!o.publish){setChecked(false);setMessage(`研究发布取消结果未确认：${String(e)}；请核对原候选后重试取消或重新读取。`)}else{if(o.action!=="research_compare"){setPreview(null);setChecked(false)}setMessage(String(e))}}finally{setBusy(false)}}
 async function refresh(){if(pendingPublication)return reconcilePublication(pendingPublication,false);if(security)return perform({action:"research_view",selection:{catalog:security.catalog,entity,thesis_id:thesis||inventoryThesis,branch}})}
 function exactValue(expected:unknown,actual:unknown):boolean{
  if(Array.isArray(expected))return Array.isArray(actual)&&expected.length===actual.length&&expected.every((value,index)=>exactValue(value,actual[index]));
  if(expected!==null&&typeof expected==='object')return actual!==null&&typeof actual==='object'&&Object.entries(expected).every(([key,value])=>Object.hasOwn(actual,key)&&exactValue(value,(actual as Record<string,unknown>)[key]));
  return expected===actual;
 }
 function samePublication(expected:Record<string,any>,actual:unknown){return exactValue(expected,actual)&&exactValue(actual,expected)}
 async function reconcilePublication(expected:ResearchPreview,initial:boolean){
  setBusy(true);
  try{
   const candidate=expected.publication.frozen_candidate;
   const response=await request({action:"research_view",selection:{catalog:candidate.scope.catalog,entity:candidate.scope.entity,thesis_id:candidate.thesis_id,branch:candidate.branch}});
   const current=response.research_view;
   if(!current||!samePublication(candidate.scope,current.scope))throw Error("研究范围回执不匹配");
   const saved=current.report.publications.find(p=>p.id===expected.publication.id);
   if(!saved&&!initial){
    const storedCandidate=current.facts.find(f=>f.kind==='candidate'&&f.fact.id===candidate.id);
    if(storedCandidate&&samePublication(candidate,storedCandidate.fact)){
     setView(current);setPendingPublication(null);setMessage("当前身份完整研究历史未找到本次正式版本；未重复发布。可重新审阅候选并预览，由本人再次确认。");return response;
    }
   }
   if(!saved||!samePublication(expected.publication,saved))throw Error("本次预览正式版本未能精确核对");
   setView(current);setPendingPublication(null);setPreview(null);setChecked(false);
   setMessage("");
   return response;
  }catch(e){setMessage(`研究发布状态待核对：${String(e)}；请读取研究报告核对，勿重复发布。`)}finally{setBusy(false)}
 }
 const publicationSubmitting=useRef(false);
 async function finishPublication(){
  if(publicationSubmitting.current||!preview||busy||!checked||pendingPublication)return;
  const expected=preview;
  const candidate=expected.publication.frozen_candidate;
  if(!view||!samePublication(view.scope,candidate.scope)||candidate.thesis_id!==thesis||candidate.branch!==branch){setMessage("研究预览范围与当前研究不匹配，请重新读取核对。");setPreview(null);setChecked(false);return}
  publicationSubmitting.current=true;
  setPendingPublication(expected);setPreview(null);setChecked(false);setBusy(true);setMessage("研究发布状态待核对，正在读取本次正式版本。");
  try{
   try{await request({action:"research_finish",token:expected.token,publish:true,confirmed:true});}
   catch{/* A lost response does not establish whether the native commit occurred. */}
   await reconcilePublication(expected,true);
  }finally{publicationSubmitting.current=false;setBusy(false)}
 }
 async function readFact(pending:NonNullable<typeof pendingFact>){
  if(!security||!view)throw Error("研究范围不可用");
  const expectedScope=view.scope;
  const response=await request({action:"research_view",selection:{catalog:security.catalog,entity,thesis_id:thesis||inventoryThesis,branch}});
  if(!response.research_view)throw Error("研究事实读取无回执");
  if(!samePublication(expectedScope,response.research_view.scope))throw Error("研究资料不属于当前账户或公司；原输入保留，请重新核对。");
  setView(response.research_view);
  const saved=response.research_view.facts.find(row=>row.kind===pending.payload.kind&&row.fact.id===pending.payload.fact.id);
  if(!saved)return false;
  if(pending.fingerprint?await materialFingerprint(saved.fact)!==pending.fingerprint:!exactValue(pending.payload.fact,saved.fact))throw Error("同标识研究事实内容不匹配；保留草稿等待核对");
  if(pending.payload.kind==='candidate'){if(privateDraftClient&&!candidateCheckpoint.current)throw Error('研究事实已读回，但草稿检查点尚未就绪；先核对，勿重复保存。');await candidateCheckpoint.current?.clearConfirmed();}
  if(storageKind==='ordinary'&&['original','evidence'].includes(pending.payload.kind)){const checkpoint=materialCheckpoint(pending.payload.kind);if(!checkpoint)throw Error('材料草稿检查点尚未就绪；原记录保留，请重读。');await checkpoint.clearConfirmed();}
  setAllowed(false);setRaw("");setPendingFact(null);
  if(pending.payload.kind==="original"&&pending.payload.fact.id===pending.originalId){setOriginalRevision(value=>value+1);setPreparedOriginalId("")}
  if(pending.payload.kind==="evidence"&&pending.payload.fact.id===pending.evidenceId){setEvidenceRevision(value=>value+1);setPreparedEvidenceId("")}
  if(pending.payload.kind==="candidate"&&pending.payload.fact.id===pending.candidateId){setCandidateRevision(value=>value+1);setPreparedCandidateId("")}
  return true;
 }
 async function saveFact(){
  if(pendingFact||busy)return;
  let payload:Fact;
  try{payload=JSON.parse(raw);if(!payload?.fact?.id||!payload.kind)throw Error("研究事实缺少标识")}catch(e){setMessage(String(e));return}
  const pending={payload,originalId:preparedOriginalId,evidenceId:preparedEvidenceId,candidateId:storageKind==='ordinary'&&payload.kind==='candidate'?String(payload.fact.id):preparedCandidateId};
  setPendingFact(pending);setBusy(true);
  try{if(payload.kind==='candidate'){if(privateDraftClient&&!candidateCheckpoint.current)throw Error('草稿检查点尚未就绪，未发送研究保存。');await candidateCheckpoint.current?.markPending(payload,storageKind==='ordinary'&&preparedCandidateId!==payload.fact.id?ordinaryPendingInput(payload,{...view!.scope,thesis_id:thesis,branch}):undefined);}if(storageKind==='ordinary'&&['original','evidence'].includes(payload.kind)){const checkpoint=materialCheckpoint(payload.kind);if(!checkpoint)throw Error('材料检查点尚未就绪，未发送保存。');await checkpoint.markPending(payload);}await request({action:"research_save",fact:payload,authorized:allowed});if(!await readFact(pending))throw Error("保存后未读回同一事实");setMessage("")}
  catch(e){setMessage(`保存状态待核对：${String(e)}。草稿保留，请先核对保存状态，勿重复提交。`)}finally{setBusy(false)}
 }
 async function reconcileFact(){
  if(!pendingFact||busy)return;setBusy(true);
  try{if(await readFact(pendingFact))setMessage("");else{if(storageKind==='ordinary'&&pendingFact.payload.kind==='candidate'){if(!candidateCheckpoint.current?.clearUncommitted)throw Error('普通草稿检查点尚未就绪，未清除未决状态。');await candidateCheckpoint.current.clearUncommitted();}if(storageKind==='ordinary'&&['original','evidence'].includes(pendingFact.payload.kind)){const checkpoint=materialCheckpoint(pendingFact.payload.kind);if(!checkpoint)throw Error('材料检查点尚未就绪，未清除未决状态。');await checkpoint.clearUncommitted();}setPendingFact(null);setMessage("当前身份未找到该事实，草稿与同一标识保留；可审阅后重试保存。")}}
  catch(e){setMessage(`仍无法核对：${String(e)}`)}finally{setBusy(false)}
 }
 async function template(kind:string){if(!view)return;const now=Date.now();const base={id:uid(),scope:view.scope};let fact:Record<string,unknown>;if(kind==="original"){const text="本地合成研究样本：收入增长10%，同时成本上升15%。";fact={...base,canonical_source:{archive:"synthetic-local-report"},published_ms:now,collected_ms:now,document:Array.from(new TextEncoder().encode(text)),document_sha256:await hash(text)}}else if(kind==="evidence"){const original=view.facts.filter(f=>f.kind==="original").at(-1)?.fact;if(!original){setMessage("请先归档本地原报告");return}fact={...base,original_report_id:original.id,source:original.canonical_source,title:"合成经营数据摘录",author:"本地合成作者",published_ms:original.published_ms,collected_ms:now,applicable_from_ms:original.published_ms,applicable_to_ms:null,locator:{label:"原报告全文",byte_start:0,byte_end:original.document.length},document:original.document,document_sha256:original.document_sha256,kind:"public_fact",extraction:"manual",model:null,supersedes:null}}else{const evidence=view.facts.filter(f=>f.kind==="evidence").map(f=>f.fact).sort((a,b)=>a.id.localeCompare(b.id));if(!evidence.length){setMessage("请先保存证据");return}const links=[];for(const e of evidence){const receipt=view.evidence_fingerprints?.[e.id];if(typeof receipt!=="string"||! /^[0-9a-f]{64}$/.test(receipt)){setMessage("证据领域指纹回执缺失或无效，请重新读取研究资料");return}links.push({anchor:{evidence_id:e.id,fingerprint:receipt},stance:"neutral"})}fact={...base,thesis_id:thesis,branch,base_publication:view.report.latest_publication?.id??null,title:"合成经营研究候选",body:"收入增长需结合成本上升复核。",time_horizon:"合成一年",value_drivers:["收入增长"],assumptions:["口径保持一致"],risks:["成本上升"],invalidation_conditions:["利润持续下降"],catalysts:["下一次合成报告"],monitoring_metrics:["收入与成本"],evidence:links,author:{human:{user_id:view.scope.owner}},created_ms:now};fact.author={kind:"human",user_id:view.scope.owner}}
 setRaw(JSON.stringify({kind,fact},null,2));setAllowed(false);setMessage("已填入合成示例，请审阅编辑后明确保存。")}
 return <details ref={panelElement} aria-busy={busy||switching} open className={storageKind==='ordinary'?"research-workbench ordinary-research-detail workspace-form-layout":`research-workbench private-research-workbench ${directory?"research-directory-visible":"research-detail-visible"}`} aria-label="本地研究证据链"><summary>公司研究 · 本地资料</summary>{resume.notice&&<p role="status">{resume.notice}</p>}{ordinaryResume.notice&&<p role="status">{ordinaryResume.notice}</p>}{storageKind!=='ordinary'&&<details className="research-scope-note"><WorkspaceDisclosureSummary>身份私有资料 · 使用范围</WorkspaceDisclosureSummary><p>选择证券后读取本地已保存研究；保存候选后才会列入已有研究；原文和证据按证券保存在当前身份加密库。研究不自动下单或对外发布。</p></details>}{pendingChange&&<section aria-label="研究草稿替换确认"><p>{storageKind==='ordinary'?'当前有未提交内容。可先核对并保留本机草稿；无法核对的内容仍留在当前页面。':'读取其他研究范围将替换未保存的原文、证据、候选、问题和预览。决定、复盘、会议和卖后草稿仍保留原范围；已保存记录保留。'}</p><WorkspaceFormActions><button disabled={busy} onClick={()=>setPendingChange(null)}>继续编辑当前研究</button>{canPreserveDrafts&&<button type="button" disabled={busy} onClick={()=>void preserveDraftsAndRead()}>保留草稿并读取</button>}<button disabled={busy} onClick={()=>void discardDraftsAndRead()}>丢弃研究草稿并读取</button></WorkspaceFormActions></section>} {pendingResearch&&<section aria-label="冻结研究版本交接"><p>来自已保存决定或复盘的冻结研究版本 {pendingResearch.publicationId}。读取前会核对本页草稿，沿原保留或丢弃选择处理；保存状态未决时须先核对。决定、复盘与旧研究保持原版本。</p><WorkspaceFormActions><button type="button" disabled={busy} onClick={()=>void acceptFrozenResearch()}>读取此冻结研究版本</button><button type="button" disabled={busy} onClick={()=>setPendingResearch(null)}>留在当前研究</button></WorkspaceFormActions></section>}<div className="research-workbench-grid">{storageKind==='ordinary'?<ResearchDetailScope onBack={onDirectoryBack} securities={securities} entity={entity} onEntity={value=>chooseEntity(value)} studies={visibleStudies} selectedStudy={selectedStudy} onStudy={value=>chooseStudy(value)} drafts={ordinaryResume.refs.filter(item=>item.scope.entity===entity&&item.scope.catalog===security?.catalog&&!studies.some(study=>study.thesisId===item.scope.thesis_id&&study.branch===item.scope.branch)).map(item=>({id:item.scope.thesis_id,branch:item.scope.branch,title:item.title}))} busy={busy} readonly={readonly} onNew={()=>startStudy()} query={studyQuery} onQuery={setStudyQuery} sources={studyIndex.sources} sourceQuery={sourceQuery} onSourceQuery={setSourceQuery} branch={branch} onBranch={value=>{setNavigationTouched(true);const change=()=>{setBranch(value);setRaw("");setAllowed(false);setView(null);setPreview(null);setComparison(null)};if(replaceDraft(change))change()}} onRefresh={()=>void refresh()} canRefresh={Boolean(security&&/^[0-9a-f]{32}$/.test(thesis)&&branch.trim())} pending={pendingOrdinary?{name:securities.find(item=>item.instrument===pendingOrdinary.instrument)?.name??'所选公司',fromDirectory:pendingOrdinary.origin==='directory'}:null} onAcceptPending={()=>{if(!pendingOrdinary)return;if(pendingOrdinary.instrument===entity){setPendingOrdinary(null);return;}chooseEntity(pendingOrdinary.instrument)}} onCancelPending={()=>setPendingOrdinary(null)} sourceTitle={marketInsightSeed?.draft.title}/>:<aside className="research-workbench-index" aria-label="研究目录"><WorkspaceSectionHeading title="研究目录" onBack={view?()=>setDirectory(false):undefined} backLabel="返回研究详情" className="research-directory-heading"/>{pendingOrdinary&&<section aria-label="自选研究交接"><p>自选证券：{securities.find(s=>s.instrument===pendingOrdinary.instrument)?.symbol}。已核对本地研究映射，手填证券资料仍未核验；读取前保留当前草稿。</p><button type="button" disabled={busy} onClick={()=>{if(pendingOrdinary.instrument===entity){setPendingOrdinary(null);return;}chooseEntity(pendingOrdinary.instrument)}}>读取此自选研究</button><button type="button" disabled={busy} onClick={()=>setPendingOrdinary(null)}>留在当前研究</button></section>}{pendingHolding&&<section aria-label="持仓研究交接"><p>来自已确认账户持仓：{securities.find(item=>item.instrument===pendingHolding)?.symbol}。读取此证券将替换本页未保存的研究输入与预览；不会保存、发布或改变账本。</p><button type="button" disabled={busy} onClick={()=>chooseEntity(pendingHolding)}>读取此证券研究</button><button type="button" disabled={busy} onClick={()=>setPendingHolding(null)}>留在当前研究</button></section>}{marketInsightSeed&&<section aria-label="市场线索研究交接"><h3>来自市场观察台的待核对线索</h3><p>{marketInsightSeed.draft.title} · {marketInsightSeed.draft.source_url}</p><p>线索 ID：{marketInsightSeed.draft.id}。来源网址和发布时间仅供原报告表单引用；请本人核对原文、选择证券并明确授权保存。线索观点不是原文、证据或正式 Thesis。</p>{marketInsightSeed.draft.instrument&&securities.some(s=>s.instrument===marketInsightSeed.draft.instrument&&s.catalog===marketInsightSeed.draft.catalog)&&<button type="button" disabled={busy} onClick={()=>chooseEntity(marketInsightSeed.draft.instrument!)}>选择线索关联证券</button>}</section>}<label>研究证券<ResearchSelect label="研究证券" value={entity} disabled={busy} triggerContent={security?`${security.name} · ${security.symbol}`:undefined} onValueChange={value=>chooseEntity(value)}><option value="">请选择公司</option>{securities.map(s=><option key={s.instrument} value={s.instrument}>{s.name} · {s.symbol}</option>)}</ResearchSelect></label><details className="private-research-filters"><WorkspaceDisclosureSummary>筛选已有研究</WorkspaceDisclosureSummary><label>研究标题<input aria-label="筛选已有研究" value={studyQuery} onChange={e=>{setNavigationTouched(true);setStudyQuery(e.target.value)}} disabled={!security} placeholder="标题、分支或 Thesis ID" /></label><label>按证据来源筛选研究<ResearchSelect label="按证据来源筛选研究" value={sourceQuery} onValueChange={value=>{setNavigationTouched(true);setSourceQuery(value)}} disabled={!security||studyIndex.sources.length===0}><option value="">全部来源</option>{studyIndex.sources.map(source=><option key={source.key} value={source.key}>{source.label}</option>)}</ResearchSelect></label><small>仅按已保存候选或历史正式版本引用的证据来源筛选；不代表外部来源已核验，也不代表仍被最新版本引用。</small></details><details className="private-research-draft-choice"><WorkspaceDisclosureSummary>切换已存研究与草稿</WorkspaceDisclosureSummary><label>已有研究<ResearchSelect label="已有研究" value={visibleStudies.some(item=>`${item.thesisId}:${item.branch}`===selectedStudy)||resume.refs.some(item=>item.scope.entity===entity&&`${item.scope.thesis_id}:${item.scope.branch}`===selectedStudy)?selectedStudy:""} disabled={busy||!security} onValueChange={value=>chooseStudy(value)}><option value="">请选择已保存研究</option>{visibleStudies.map(study=><option key={`${study.thesisId}:${study.branch}`} value={`${study.thesisId}:${study.branch}`}>{study.title} · {study.branch}</option>)}<optgroup label="未提交的加密研究">{resume.refs.filter(item=>item.scope.entity===entity&&item.scope.catalog===security?.catalog&&!studies.some(study=>study.thesisId===item.scope.thesis_id&&study.branch===item.scope.branch)).map(item=><option key={`${item.scope.thesis_id}:${item.scope.branch}`} value={`${item.scope.thesis_id}:${item.scope.branch}`}>{item.title||"未命名草稿"} · {item.scope.branch}</option>)}</optgroup></ResearchSelect></label></details>{security&&studies.length>0&&visibleStudies.length===0&&<p>没有匹配的研究；清空筛选可查看全部已保存研究。</p>}<div className="research-directory-list" aria-label="已保存研究目录">{visibleStudies.map(study=><button type="button" key={`${study.thesisId}:${study.branch}`} disabled={busy} aria-pressed={selectedStudy===`${study.thesisId}:${study.branch}`} onClick={()=>chooseStudy(`${study.thesisId}:${study.branch}`)}><strong>{study.title}</strong><small>{researchBranch(study.branch)}</small><WorkspaceIcon name="arrow"/></button>)}</div><button disabled={busy||readonly||!security} onClick={()=>startStudy()}>新建研究</button>{security&&studies.length===0&&<p>当前证券没有已保存的研究候选或正式版本；原文和证据仍可在下方审阅。</p>}{thesis&&!selectedStudy&&<p>当前研究尚无已保存的候选；关闭页面不会留下空白研究。</p>}<details><WorkspaceDisclosureSummary>研究标识与分支</WorkspaceDisclosureSummary><p>证券实体：{entity||'尚未选择公司'}</p><label>Thesis ID<input aria-label="Thesis ID" value={thesis} disabled={busy} onChange={e=>{setNavigationTouched(true);const value=e.target.value;const change=()=>{setThesis(value);setRaw("");setAllowed(false);setView(null);setPreview(null);setComparison(null)};if(replaceDraft(change))change()}}/></label><label>当前研究分支<input aria-label="当前研究分支" value={branch} disabled={busy} onChange={e=>{setNavigationTouched(true);const value=e.target.value;const change=()=>{setBranch(value);setRaw("");setAllowed(false);setView(null);setPreview(null);setComparison(null)};if(replaceDraft(change))change()}}/></label><button disabled={busy||!security||!/^[0-9a-f]{32}$/.test(thesis)||!branch.trim()} onClick={()=>void refresh()}>读取研究报告</button></details></aside>}<main className="research-workbench-content">{storageKind==='ordinary'?<header className="research-detail-heading"><div><h3>{activeStudy?.title||(thesis?'新建研究':'研究资料')}</h3><p>{researchBranch(branch)} · {view?`已发布 ${view.report.publications.length} 版`:'尚未读取'}</p></div><ResearchReadingToggle reading={reading} readonly={readonly} disabled={!view} onToggle={trigger=>changeReading(!reading,trigger)}/></header>:<WorkspaceSectionHeading title={security?.name||'公司研究'} onBack={()=>setDirectory(true)} backLabel="研究目录" className="research-detail-heading private-research-detail-heading" actions={<ResearchReadingToggle reading={reading} readonly={readonly} disabled={!view} onToggle={trigger=>{setDirectory(false);changeReading(!reading,trigger)}}/>}/>}{storageKind!=='ordinary'&&<p className="private-research-context">{activeStudy?.title||'本地研究资料'} · {researchBranch(branch)}</p>}<div hidden={!reading}><ResearchReader onPublicationOpen={id=>{if(view)onValuationContext?.({catalog:view.scope.catalog,instrument:view.scope.entity,publicationId:id})}} publicationRequest={openedPublication} key={`${security?.catalog??""}:${entity}`} readonly={readonly} view={view} notice={reading?message:undefined} onEdit={(trigger,section)=>changeReading(false,trigger,section)} onJournal={storageKind==='ordinary'&&onJournal&&view&&security?trigger=>onJournal(trigger,{catalog:view.scope.catalog,instrument:view.scope.entity,name:security.name}):undefined} onDecision={!readonly&&onDecisionHandoff&&view?(id,trigger)=>onDecisionHandoff({catalog:view.scope.catalog,instrument:view.scope.entity,publicationId:id},trigger,security?.name):undefined}/></div>{storageKind==='ordinary'&&marketInsightSeed&&marketInsightLinkRequest&&view&&<MarketInsightOriginalLink ordinary seed={marketInsightSeed} view={view} readonly={readonly} request={marketInsightLinkRequest}/>}<div className="research-editor-layer" hidden={reading}>

 {view&&<ResearchQuestions onCheckpoint={registerQuestionCheckpoint} storageKind={storageKind} onUncertainChange={setQuestionUncertain} onDraftChange={setQuestionDirty} key={view.scope.owner+":"+view.scope.catalog+":"+view.scope.entity} view={view} thesisId={thesis||inventoryThesis} branch={branch} readonly={readonly} request={request} onRead={setView}/>}
 {storageKind!=="ordinary"&&view&&!readonly&&<ResearchArchiveTradeTable key={'table:'+view.scope.owner+':'+view.scope.catalog+':'+view.scope.entity} view={view} request={request} disabled={busy||Boolean(pendingFact)} onDraftChange={setTableDirty}/>}
 {view&&view.scope.catalog===security?.catalog&&view.scope.entity===entity&&<ResearchArchiveList view={view}/>}
 {view&&thesis&&<>{activeStudy&&view.scope.catalog===security?.catalog&&view.scope.entity===entity&&<ResearchStudySources study={activeStudy} scope={view.scope} facts={view.facts}/>}<details aria-label="冻结研究分支对照" className="research-editing-disclosure research-branch-controls"><WorkspaceDisclosureSummary>冻结研究分支对照</WorkspaceDisclosureSummary><p>比较同一研究、同一核对时点的两个已冻结分支。</p><div className="research-comparison-fields"><label>左分支<input aria-label="左研究分支" value={leftBranch} disabled={busy} onChange={e=>{setLeftBranch(e.target.value);setComparison(null)}}/></label><label>右分支<input aria-label="右研究分支" value={rightBranch} disabled={busy} onChange={e=>{setRightBranch(e.target.value);setComparison(null)}}/></label></div><WorkspaceFormActions><button disabled={busy||!leftBranch.trim()||!rightBranch.trim()||leftBranch===rightBranch} onClick={()=>void perform({action:"research_compare",selection:{left:{catalog:security!.catalog,entity,thesis_id:thesis,branch:leftBranch.trim()},right:{catalog:security!.catalog,entity,thesis_id:thesis,branch:rightBranch.trim()}}})}>比较两个冻结分支</button></WorkspaceFormActions>{comparison&&<ResearchBranchComparison comparison={comparison}/>}</details>{!readonly&&<><details className="research-editing-disclosure research-material-entry" aria-label="补充研究资料"><WorkspaceDisclosureSummary>补充研究资料</WorkspaceDisclosureSummary><p>依次归档原文、整理证据，再准备本人研究候选。</p><ResearchOriginalForm ordinaryDraft={storageKind==='ordinary'} onCheckpoint={registerOriginalCheckpoint} onRecoveredPending={recoverMaterialPending} key={'original:'+view.scope.owner+":"+view.scope.catalog+":"+view.scope.entity+":"+originalRevision} onDraftChange={setOriginalDirty} scope={view.scope} seed={marketInsightSeed} disabled={busy||Boolean(pendingFact)} onEdit={()=>{setRaw("");setAllowed(false);setPreparedOriginalId("")}} onPrepared={fact=>{setRaw(JSON.stringify(fact,null,2));setAllowed(false);setPreparedOriginalId(typeof fact.fact==="object"&&fact.fact!==null&&"id" in fact.fact?String(fact.fact.id):"")}}/><ResearchEvidenceForm ordinaryDraft={storageKind==='ordinary'} onCheckpoint={registerEvidenceCheckpoint} onRecoveredPending={recoverMaterialPending} onDraftChange={setEvidenceDirty} key={'evidence:'+view.scope.owner+":"+view.scope.catalog+":"+view.scope.entity+":"+evidenceRevision} scope={view.scope} facts={view.facts} disabled={busy||Boolean(pendingFact)} onEdit={()=>{setRaw("");setAllowed(false);setPreparedEvidenceId("")}} onPrepared={payload=>{setRaw(JSON.stringify(payload,null,2));setAllowed(false);setPreparedEvidenceId(typeof payload.fact==="object"&&payload.fact!==null&&"id" in payload.fact?String(payload.fact.id):"")}}/><ResearchCandidateForm storageKind={storageKind} onCheckpoint={registerCandidateCheckpoint} onRecoveredPending={recoverCandidatePending} onDraftChange={setCandidateDirty} key={view.scope.owner+":"+view.scope.catalog+":"+view.scope.entity+":"+thesis+":"+branch+":"+candidateRevision} scope={view.scope} thesisId={thesis} branch={branch} facts={view.facts} fingerprints={view.evidence_fingerprints} disabled={busy||Boolean(pendingFact)} onEdit={()=>{setRaw("");setAllowed(false);setPreparedCandidateId("")}} onPrepared={payload=>{setRaw(JSON.stringify(payload,null,2));setAllowed(false);setPreparedCandidateId(typeof payload.fact==="object"&&payload.fact!==null&&"id" in payload.fact?String(payload.fact.id):"")}}/><ResearchFactReview raw={raw} view={view}/>{(storageKind!=='ordinary'||import.meta.env.DEV)&&<details className="research-editing-technical" aria-label="研究完整记录"><WorkspaceDisclosureSummary>完整记录</WorkspaceDisclosureSummary><p>JSON 保留精确 ID、原文 UTF-8 字节与 SHA-256、日期（UTC毫秒）、来源与证据立场。证据立场填写 support / counter / neutral。示例仅在点击保存后归档。</p>{import.meta.env.DEV&&["original","evidence","candidate"].map((k,i)=><button key={k} disabled={busy||Boolean(pendingFact)} onClick={()=>void template(k)}>{["填写合成原报告","填写人工证据","填写人工候选"][i]}</button>)}<textarea aria-label="研究事实 JSON" rows={14} value={raw} disabled={busy||Boolean(pendingFact)} onChange={e=>{setRaw(e.target.value);setAllowed(false);setPreparedCandidateId("")}}/></details>}<WorkspaceFormSection title="核对并保存资料"><label><input type="checkbox" checked={allowed} disabled={busy||Boolean(pendingFact)} onChange={e=>setAllowed(e.target.checked)}/>确认有本地存储展示权限，已审阅上述资料与本人输入</label><WorkspaceFormActions><button disabled={busy||Boolean(pendingFact)||!allowed||!raw} onClick={()=>void saveFact()}>保存研究事实</button>{pendingFact&&<button disabled={busy} onClick={()=>void reconcileFact()}>核对研究事实保存状态</button>}</WorkspaceFormActions></WorkspaceFormSection></details><WorkspaceFormSection title="审阅并发布候选"><label>人工发布／决策理由<input aria-label="研究理由" value={reason} onChange={e=>{setReason(e.target.value);setDecisionChecked(false);setPreview(null);setChecked(false)}} disabled={busy}/></label>
 <div className="research-publish-candidates">{!view.report.candidates_pending.length&&<p>当前分支没有待发布候选。</p>}{view.report.candidates_pending.map(c=><article key={c.id}><p>候选 {c.title}</p>{storageKind!=='ordinary'&&<details className="research-editing-technical" aria-label="待发布候选完整记录"><WorkspaceDisclosureSummary>候选完整记录</WorkspaceDisclosureSummary><Json value={c}/></details>}<WorkspaceFormActions><button disabled={busy||Boolean(pendingPublication)||!reason.trim()} onClick={()=>void perform({action:"research_prepare",candidate_id:c.id,reason})}>预览人工发布</button></WorkspaceFormActions></article>)}</div></WorkspaceFormSection></>}
 {preview&&!readonly&&<section aria-label="研究发布预览" className="research-publication-confirm workspace-form-layout"><h3>研究发布预览</h3><ResearchPublicationReview preview={preview} view={view}/><label><input aria-label="确认人工研究发布" type="checkbox" checked={checked} disabled={busy} onChange={e=>setChecked(e.target.checked)}/>确认此证据集合和候选版本，发布不可变正式版本</label><WorkspaceFormActions><button disabled={busy||!checked} onClick={()=>void finishPublication()}>确认发布研究版本</button><button disabled={busy} onClick={()=>void perform({action:"research_finish",token:preview.token,publish:false,confirmed:false})}>取消研究发布</button></WorkspaceFormActions></section>}
 {view.report.publications.map(p=><details key={p.id} className="research-editing-disclosure"><WorkspaceDisclosureSummary>正式版本 {p.version} · {p.frozen_candidate.title}</WorkspaceDisclosureSummary><ResearchPublicationBody publication={p}/><ResearchPublicationSources publication={p} facts={view.facts} fingerprints={view.evidence_fingerprints}/><details className="research-editing-technical"><WorkspaceDisclosureSummary>完整正式版本记录</WorkspaceDisclosureSummary><Json value={p}/></details>{!readonly&&onDecisionHandoff&&<button type="button" onClick={()=>onDecisionHandoff({catalog:view.scope.catalog,instrument:view.scope.entity,publicationId:p.id})}>引用此正式版本写入投资日志</button>}</details>)}<details className="research-editing-disclosure"><WorkspaceDisclosureSummary>支持／反证／中性与待重评证据</WorkspaceDisclosureSummary><ResearchEvidenceSummary sets={view.report.evidence_sets} pending={view.report.pending_evidence_ids}/><details className="research-editing-technical"><WorkspaceDisclosureSummary>完整证据集合记录</WorkspaceDisclosureSummary><Json value={{evidence_sets:view.report.evidence_sets,pending_evidence_ids:view.report.pending_evidence_ids}}/></details></details>
 {storageKind!=="ordinary"&&!readonly&&view.report.latest_publication&&<ResearchDecisionSnapshotForm publication={view.report.latest_publication} stage={stage} context={context} reason={reason} checked={decisionChecked} busy={busy} onStage={value=>{setStage(value);setDecisionChecked(false)}} onContext={value=>{setContext(value);setDecisionChecked(false)}} onChecked={setDecisionChecked} onSave={()=>void (async()=>{const r=await perform({action:"research_decision",publication_id:view.report.latest_publication!.id,stage,rationale:reason,context,confirmed:decisionChecked});setDecisionChecked(false);if(r)await refresh()})()}/>}
 {marketInsightSeed&&storageKind!=="ordinary"&&<MarketInsightOriginalLink seed={marketInsightSeed} view={view} readonly={readonly} request={marketInsightLinkRequest??request}/>}
 {storageKind!=='ordinary'&&<details className="research-editing-technical" aria-label="研究范围与报告记录"><WorkspaceDisclosureSummary>研究范围与报告记录</WorkspaceDisclosureSummary><p>身份 {view.scope.owner} · 实体 {view.scope.entity}</p><p>正式版本 {view.report.publications.length} · 待重评证据 {view.report.pending_evidence_ids.length} · 决策快照 {view.report.decisions.length}</p><p>报告指纹 {view.report.input_fingerprint}</p></details>}<details className="research-editing-disclosure" aria-label="只读决策历史"><WorkspaceDisclosureSummary>决策历史 · {view.report.decisions.length} 条</WorkspaceDisclosureSummary><ResearchDecisionHistory view={view}/></details></>}{message&&<p role="status">{message}</p>}
 {storageKind!=="ordinary"&&<JournalDraftContext.Provider value={registerJournalDraft}><details data-research-related open={journal}><WorkspaceDisclosureSummary>关联决策、复盘与会议</WorkspaceDisclosureSummary><TypedDecisionPanel onOpenValuation={onOpenValuation} readonly={readonly} securities={securities} request={request} seed={decisionSeed} journal={journal} targetId={decisionTargetId} targetRevision={decisionTargetRevision} onOpenResearch={stageFrozenResearch} onOpenReview={onReviewHandoff} onStartReview={id=>setReviewDecisionSeed({decisionId:id,revision:(reviewDecisionSeed?.revision??0)+1})} onStartSellFollowup={target=>setSellFollowupSeed({...target,revision:(sellFollowupSeed?.revision??0)+1})} onOpenTrade={onOpenTrade}/><InvestmentReviewPanel readonly={readonly} decisionSeed={reviewDecisionSeed} securities={securities} request={request} targetId={reviewTargetId} targetRevision={reviewTargetRevision} onOpenDecision={onOpenDecision} onOpenResearch={stageFrozenResearch}/><SellFollowupPanel readonly={readonly} request={request} seed={sellFollowupSeed} targetCandidateId={sellCandidateTargetId} targetRevision={sellCandidateTargetRevision}/><MeetingCalendarPanel readonly={readonly} securities={securities} request={request} targetCandidateId={meetingTarget?.id} targetPlanId={meetingTarget?.planId} targetPeriodIndex={meetingTarget?.index} targetRevision={meetingTargetRevision}/></details></JournalDraftContext.Provider>}</div></main></div></details>
}
import {ResearchEvidenceForm} from './ResearchEvidenceForm';
import {ResearchCandidateForm} from './ResearchCandidateForm';
