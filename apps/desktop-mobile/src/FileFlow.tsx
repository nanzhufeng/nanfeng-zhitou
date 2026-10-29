import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {ActivityStatementSources} from './ActivityStatementSources';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './file-flow-layout.css';
import './workspace-form-layout.css';
import {NativeCsvSelection,isAndroidFinancialFiles} from "./NativeCsvSelection";
import { useRef, useEffect, useState } from "react";
import {ArchiveTableSources,ArchiveMappingRuleAudit,type ArchiveTablePreview,type ArchiveTableConfirmationAudit,type ArchiveMappingRule} from './ResearchArchiveTradeTable';
import type { Account, Security, LedgerResponse, Snapshot } from "./Ledger";
import {MarketTimezoneSelect} from "./MarketTimezoneSelect";
import {utcInputMillis} from "./reportingUtc";
import {ActivityCashCompare} from "./ActivityCashCompare";
import {ActivityCashImport,type ActivityCashDraftState} from "./ActivityCashImport";
import {sourceFileSha256} from "./sourceFileSha256";
type Group={id:string;source_account:string;symbol:string;venue:string;currency:string;lines:number[]};
type BalanceRow={line:number;currency:string;as_of_utc:string;closing:string};
type ActivitySection={name:string;first_line:number;header_rows:number;order_rows:number;data_rows:number;subtotal_rows:number;total_rows:number;other_rows:number;order_aggregate_rows?:number};
type ActivityPositionSourceRow={line:number;asset_class:string;currency:string;symbol:string;quantity:string};
type ActivitySettledCashSourceRow={line:number;currency:string;total:string;securities:string;futures:string};
type ActivityCashFlowSourceRow={line:number;currency:string;settlement_date:string;description:string;amount:string};
export type FileSummary={id:string;name:string;raw_sha256:string;parser:string;archive_table?:ArchiveTablePreview|null;archive_table_confirmation?:ArchiveTableConfirmationAudit|null;activity_source_account?:string|null;groups:Group[];document:{issues:string[];subtotal_lines:number[];balances:BalanceRow[];rows:unknown[];activity_sections?:ActivitySection[];activity_positions?:ActivityPositionSourceRow[];activity_position_unreadable_rows?:number;activity_settled_cash?:ActivitySettledCashSourceRow[];activity_settled_cash_unreadable_rows?:number;activity_cash_flows?:ActivityCashFlowSourceRow[];activity_cash_flow_summary_rows?:number;activity_cash_flow_unreadable_rows?:number;activity_cash_flow_summary_lines?:number[];activity_cash_flow_unreadable_lines?:number[]}};
type ReviewRow={row:{id:string;line:number;value:null|{side:string;quantity:string;execution_price:string;fee:string;tax:string;currency:string;trade_ms:number;settlement_ms:number};issues:{field:string;code:string}[]};status:string};
export type FileReview={id:string;file:FileSummary;groups:{mapping:{group:string;account:string;listing:string};batch_id:string;source_lines:number[];preview:{rows:ReviewRow[];issues:{code:string}[]}}[]};
export type FileReceipt={file_id:string;review_id:string;commits:{imported:unknown[];skipped:string[]}[]};
type ReceiptTrade={id:string;account:string;side?:string;quantity?:string};
function isReceiptTrade(value:unknown):value is ReceiptTrade{return !!value&&typeof value==="object"&&typeof (value as ReceiptTrade).id==="string"&&typeof (value as ReceiptTrade).account==="string";}
export type CashCheck={file_id:string;account:string;currency:string;source:string;raw_sha256:string;cutoff_ms:number;status:{status:string;derived?:string;stated?:string;difference?:string;reason?:string}};
export type BackupInfo={id:string;package_path:string};
export type RestoredInfo={location:string;snapshots:Snapshot[]};
export type FileDraftState={dirty:boolean;uncertain:boolean};
export type FilePendingConfirmation={fileId:string;source:string;reviewId:string};
type FileReviewRecoveryDraft={signature:string;choices:string[][];reason:string};
export type FileMappingRecoveryDraft={fileId:string;source:string;mappings:{group:string;account:string;accountCurrency:string;listing:string;instrument:string;securityCurrency:string;securityRevision:number}[];review?:FileReviewRecoveryDraft};
function fileRecoverySource(file:FileSummary){return JSON.stringify({id:file.id,raw_sha256:file.raw_sha256,parser:file.parser,groups:file.groups});}
function fileReviewRecoverySignature(review:FileReview){
 return JSON.stringify({source:fileRecoverySource(review.file),groups:review.groups.map(group=>({
  mapping:group.mapping,source_lines:group.source_lines,issues:group.preview.issues,
  rows:group.preview.rows.map(row=>({line:row.row.line,status:row.status,value:row.row.value,issues:row.row.issues}))
 }))});
}
export function hasExplicitFileReceiptState(response:LedgerResponse){
  const receipt=response.file_receipt;
  return Object.prototype.hasOwnProperty.call(response,"file_receipt")&&
   (receipt===null||Boolean(receipt&&typeof receipt==="object"&&typeof receipt.file_id==="string"&&typeof receipt.review_id==="string"&&Array.isArray(receipt.commits)&&
    receipt.commits.every(commit=>commit&&Array.isArray(commit.imported)&&Array.isArray(commit.skipped))));
}
const statusNames:Record<string,string>={new:"新记录",duplicate:"完全重复",near_duplicate:"近似重复，须审阅",conflict:"冲突",invalid:"错误行"};
const archivedV5ActivityIssue="IBKR中文活动报表已按分节只读归档；交易段 Data 行中的 Order 是聚合订单，不是带独立成交 ID 的执行。持仓、现金及表现段各有独立口径；尚不能确认入账。";
function activityIssueForDisplay(file:FileSummary,issue:string){
 return file.parser==="ibkr-activity-statement-csv-v5"&&issue===archivedV5ActivityIssue
  ?"聚合交易不能作为逐笔成交确认；存取款明细须独立预览确认后才可能写入现金，持仓与现金快照仍只读。":issue;
}
export function FileFlow({accounts,securities,files,request,revision=0,requestedFile,onRequestedFileHandled,onOpenTrade,onOpenAccount,onOpenPortfolio,onOpenHoldingSource,onDraftStateChange,onRecoveryDraftChange,restoreRecoveryDraft,onRecoveryDraftRestored,onPendingConfirmationChange,restorePendingConfirmation}:{accounts:Account[];securities:Security[];files:FileSummary[];request:(r:Record<string,unknown>)=>Promise<LedgerResponse>;revision?:number;requestedFile?:{id:string;revision:number;raw_sha256?:string;source_line?:number}|null;onRequestedFileHandled?:(revision:number)=>void;onOpenTrade?:(target:{accountId:string;tradeId:string})=>void;onOpenAccount?:(accountId:string)=>void;onOpenPortfolio?:(accountIds:string[])=>void;onOpenHoldingSource?:(file:FileSummary)=>void;onDraftStateChange?:(state:FileDraftState)=>void;onRecoveryDraftChange?:(draft:FileMappingRecoveryDraft|null)=>void;restoreRecoveryDraft?:FileMappingRecoveryDraft|null;onRecoveryDraftRestored?:(restored:boolean)=>void;onPendingConfirmationChange?:(pending:FilePendingConfirmation|null)=>void;restorePendingConfirmation?:FilePendingConfirmation|null}){
 const [busy,setBusy]=useState(false),[error,setError]=useState("");const alive=useRef(true);useEffect(()=>{alive.current=true;return()=>{alive.current=false}},[]);
 const [file,setFile]=useState<FileSummary|null>(null),[review,setReview]=useState<FileReview|null>(null),[receipt,setReceipt]=useState<FileReceipt|null>(null);
 const [reusedConfirmed,setReusedConfirmed]=useState(false);
 const [receiptChecked,setReceiptChecked]=useState(false);
 const [mappings,setMappings]=useState<Record<string,{account:string;listing:string}>>({}),[choices,setChoices]=useState<Record<string,string>>({}),[reason,setReason]=useState(""),[confirmed,setConfirmed]=useState(false);
 const [confirmedOwners,setConfirmedOwners]=useState<{fileId:string;rawSha256:string;byGroup:Record<string,string>;issues:Record<string,string>}|null>(null);
  const [confirmUncertain,setConfirmUncertain]=useState(false);
  const [pendingConfirmation,setPendingConfirmation]=useState<FilePendingConfirmation|null>(null);
 const [pendingArchive,setPendingArchive]=useState<{operation:Record<string,unknown>;expectedSha256:string;name:string;reason:string}|null>(null);
 const [cashDraft,setCashDraft]=useState<ActivityCashDraftState>({dirty:false,uncertain:false,token:null});
 const confirmAttemptInFlight=useRef(false);
 const [format,setFormat]=useState(""),[offset,setOffset]=useState(""),[feeSign,setFeeSign]=useState(""),[settleClock,setSettleClock]=useState("");
 const [def,setDef]=useState<Group|null>(null),[securityName,setSecurityName]=useState(""),[mic,setMic]=useState(""),[kind,setKind]=useState(""),[zone,setZone]=useState(""),[from,setFrom]=useState("");
 const [check,setCheck]=useState<CashCheck|null>(null),[checkRevision,setCheckRevision]=useState<number|null>(null),[checkAccount,setCheckAccount]=useState(""),[stated,setStated]=useState(""),[cutoff,setCutoff]=useState(""),[checkEvidence,setCheckEvidence]=useState("");
 const [cashHistory,setCashHistory]=useState<CashCheck[]>([]);
 const [cashHistoryError,setCashHistoryError]=useState("");
 const cashCheckRevision=useRef(0);
 const sourceSelectionRevision=useRef(0);
 useEffect(()=>{cashCheckRevision.current++},[revision]);
 useEffect(()=>{
  if(!file?.parser.startsWith("ibkr-trade-confirmation-flex-csv-")){setConfirmedOwners(null);return;}
  let current=true;
  const selectedFile=file;
  const pairs=new Map<string,{source_account:string;currency:string}>();
  for(const group of selectedFile.groups)if(group.source_account)pairs.set(JSON.stringify([group.source_account,group.currency]),{source_account:group.source_account,currency:group.currency});
  setConfirmedOwners(null);
  void Promise.all([...pairs].map(async([key,pair])=>{
   try{
    const response=await request({action:"activity_cash_mapping",...pair}) as LedgerResponse&{activity_cash_mapping?:{source_account:string;currency:string;account:string|null}};
    const mapping=response.activity_cash_mapping;
    if(!mapping||mapping.source_account!==pair.source_account||mapping.currency!==pair.currency)return [key,null,"来源账户归属回执不匹配；提交时仍由账本核验。"] as const;
    if(mapping.account&&!accounts.some(account=>account.id===mapping.account&&account.currency===pair.currency))return [key,null,"已确认归属账户不在当前同币种账户中；请核对账本。"] as const;
    return [key,mapping.account,null] as const;
   }catch{return [key,null,"暂未读到已确认归属；可手动选择，提交时仍由账本核验。"] as const;}
  })).then(results=>{
   if(!current)return;
   const byGroup:Record<string,string>={},issues:Record<string,string>={};
   for(const group of selectedFile.groups){
    const found=results.find(([key])=>key===JSON.stringify([group.source_account,group.currency]));
    if(found?.[1])byGroup[group.id]=found[1];
    if(found?.[2])issues[group.id]=found[2];
   }
   setConfirmedOwners({fileId:selectedFile.id,rawSha256:selectedFile.raw_sha256,byGroup,issues});
  });
  return()=>{current=false};
 },[file?.id,file?.raw_sha256,revision]);
 const [pendingSource,setPendingSource]=useState<{kind:"saved";file:FileSummary;sourceLine?:number}|{kind:"upload";file:File;mode?:"activity"}|null>(null);
  const [activityCashNavigation,setActivityCashNavigation]=useState<{fileId:string;line:number;revision:number}|null>(null);
   const restorationHandled=useRef(false);
   const reportedMappingDraft=useRef<FileMappingRecoveryDraft|null>(null);
   const [pendingReviewRestore,setPendingReviewRestore]=useState<FileReviewRecoveryDraft|null>(null);
   const recoveryEligible=Boolean(file&&receiptChecked&&!receipt&&!confirmUncertain&&!pendingArchive&&!cashDraft.dirty&&!cashDraft.uncertain&&!def&&!stated.trim()&&!cutoff&&!checkEvidence.trim()&&!pendingSource&&
     (review||(!Object.keys(choices).length&&!reason.trim()&&!confirmed)));
   useEffect(()=>{
     if(!recoveryEligible||!file){reportedMappingDraft.current=null;onRecoveryDraftChange?.(null);return;}
     const previous=reportedMappingDraft.current;
     const selected=review?Object.fromEntries(review.groups.map(group=>[group.mapping.group,{account:group.mapping.account,listing:group.mapping.listing}])):mappings;
     const captured=Object.entries(selected).filter(([,value])=>value.account||value.listing).map(([group,value])=>{
      const account=accounts.find(item=>item.id===value.account);
      const security=securities.find(item=>item.listing===value.listing);
      const prior=previous?.fileId===file.id?previous.mappings.find(item=>item.group===group):null;
      return {group,account:value.account,accountCurrency:prior?.account===value.account?prior.accountCurrency:account?.currency??"",
        listing:value.listing,instrument:prior?.listing===value.listing?prior.instrument:security?.instrument??"",
        securityCurrency:prior?.listing===value.listing?prior.securityCurrency:security?.currency??"",
        securityRevision:prior?.listing===value.listing?prior.securityRevision:security?.revision??0};
    });
     const reviewDraft=review?{signature:fileReviewRecoverySignature(review),choices:review.groups.map(group=>group.preview.rows.map(row=>choices[row.row.id]??(row.status==="new"?"import":"skip"))),reason}:pendingReviewRestore??undefined;
     const draft:FileMappingRecoveryDraft|null=captured.length?{fileId:file.id,source:previous?.fileId===file.id?previous.source:fileRecoverySource(file),mappings:captured,review:reviewDraft}:null;
     reportedMappingDraft.current=draft;
     onRecoveryDraftChange?.(draft);
   },[recoveryEligible,file,mappings,accounts,securities,review,choices,reason,pendingReviewRestore,onRecoveryDraftChange]);
  useEffect(()=>{
    if(!restoreRecoveryDraft||restorationHandled.current)return;
    restorationHandled.current=true;
    const current=files.find(item=>item.id===restoreRecoveryDraft.fileId);
    const valid=Boolean(current&&fileRecoverySource(current)===restoreRecoveryDraft.source&&restoreRecoveryDraft.mappings.length>0&&
      restoreRecoveryDraft.mappings.every(saved=>current.groups.some(group=>group.id===saved.group)&&
        (!saved.account||accounts.some(account=>account.id===saved.account&&account.currency===saved.accountCurrency&&account.currency===current.groups.find(group=>group.id===saved.group)?.currency))&&
        (!saved.listing||securities.some(security=>security.listing===saved.listing&&Boolean(security.instrument)&&Number.isSafeInteger(security.revision)&&security.instrument===saved.instrument&&security.currency===saved.securityCurrency&&security.revision===saved.securityRevision&&security.symbol===current.groups.find(group=>group.id===saved.group)?.symbol))));
    if(!valid){onRecoveryDraftRestored?.(false);return;}
    let live=true;
    void request({action:"file_receipt",file_id:current!.id}).then(result=>{
      if(!live||!alive.current)return;
      if(!hasExplicitFileReceiptState(result)||result.file_receipt&&result.file_receipt.file_id!==current!.id){onRecoveryDraftRestored?.(false);return;}
      selectFile(current!,true);
       if(result.file_receipt){setReceipt(result.file_receipt);setError("原文件已有确认回执；映射草稿未回填，请先核对原回执，勿重复确认。");onRecoveryDraftRestored?.(false);return;}
       setMappings(Object.fromEntries(restoreRecoveryDraft.mappings.map(saved=>[saved.group,{account:saved.account,listing:saved.listing}])));
       setPendingReviewRestore(restoreRecoveryDraft.review??null);
       setError(restoreRecoveryDraft.review?"已重读原文件及空确认回执；映射已回填。请手动生成新预览，逐行决定与理由仅在候选完全一致后回填，确认须重新勾选。":"已重读原文件及空确认回执；映射草稿已回填，请重新核对后生成预览。");
      onRecoveryDraftRestored?.(true);
    }).catch(()=>{if(live&&alive.current)onRecoveryDraftRestored?.(false)});
    return()=>{live=false};
   },[restoreRecoveryDraft]);
  const pendingConfirmationHandled=useRef(false);
  const pendingRecoveryInFlight=useRef(false);
  useEffect(()=>{
    if(!restorePendingConfirmation||pendingConfirmationHandled.current)return;
    pendingConfirmationHandled.current=true;
    let live=true;
    void recoverPendingConfirmation(restorePendingConfirmation,()=>live);
    return()=>{live=false};
  },[restorePendingConfirmation]);
  async function recoverPendingConfirmation(pending:FilePendingConfirmation,isLive:()=>boolean=()=>true){
    if(pendingRecoveryInFlight.current)return;
    pendingRecoveryInFlight.current=true;
    try{
      setPendingConfirmation(pending);setConfirmUncertain(true);
      let original=files.find(item=>item.id===pending.fileId);
      if(original&&fileRecoverySource(original)!==pending.source){setError("原文件目录中的同 ID 来源已变化；确认结果尚不确定，勿重复提交。");return;}
      if(!original){
        try{const found=await request({action:"file_source",file_id:pending.fileId});if(!isLive()||!alive.current)return;original=found.file??undefined;}
        catch{if(isLive()&&alive.current)setError("原归档读取中断；确认结果尚不确定，请重读原归档，勿重复提交。");return;}
        if(!original||original.id!==pending.fileId||fileRecoverySource(original)!==pending.source){setError("未取得原文件或原字节已变化；确认结果尚不确定，请回到原资料库核对。");return;}
      }
      selectFile(original);setPendingConfirmation(pending);setConfirmUncertain(true);
      try{const result=await request({action:"file_receipt",file_id:original.id});if(isLive()&&alive.current)resolvePendingConfirmation(result,original,pending);}
      catch{if(isLive()&&alive.current)setError("原文件回执读取中断；确认结果尚不确定，请重读原文件回执，勿重复提交。");}
    }finally{pendingRecoveryInFlight.current=false;}
  }
  function resolvePendingConfirmation(result:LedgerResponse,original:FileSummary,pending:FilePendingConfirmation){
    if(files.some(item=>item.id===pending.fileId&&fileRecoverySource(item)!==pending.source)||result.files?.some(item=>item.id===pending.fileId&&fileRecoverySource(item)!==pending.source)||fileRecoverySource(original)!==pending.source){
      setError("原文件来源已变化；确认结果尚不确定，请核对原归档，勿重复提交。");return;
    }
    if(!hasExplicitFileReceiptState(result)){
      setError("未取得明确的原文件确认回执状态；确认结果尚不确定，请重读原文件回执，勿重复提交。");return;
    }
    const found=result.file_receipt;
    if(found&&(found.file_id!==pending.fileId||found.review_id!==pending.reviewId)){
      setError("原文件确认回执与待核对预览不匹配；确认结果尚不确定，请停止重复提交并核对原回执。");return;
    }
    confirmAttemptInFlight.current=false;setReceiptChecked(true);setConfirmUncertain(false);setConfirmed(false);setReview(null);setPendingConfirmation(null);onPendingConfirmationChange?.(null);
    if(found){setReceipt(found);setCashHistory(matchingCashHistory(result.cash_reports,original));setCashHistoryError(result.cash_reports_error??"");setError("已用新会话读取原文件确认回执；此预览已提交，未重复入账。");}
    else{setReceipt(null);setCashHistory([]);setError("当前身份原资料库未发现此文件确认回执。旧预览未恢复；请重新核对来源、映射及逐行决定，手动生成新预览后再确认。");}
  }
 const draftDirty=Boolean(pendingArchive||cashDraft.dirty||def||(!receipt&&(review||confirmUncertain||Object.values(mappings).some(value=>value.account||value.listing)||Object.keys(choices).length||reason.trim()||confirmed))||stated.trim()||cutoff||checkEvidence.trim());
 const sourceUncertain=Boolean(pendingArchive)||confirmUncertain||cashDraft.uncertain;
 const draftStateRef=useRef({dirty:draftDirty,uncertain:sourceUncertain});
 draftStateRef.current={dirty:draftDirty,uncertain:sourceUncertain};
 useEffect(()=>onDraftStateChange?.({dirty:draftDirty,uncertain:sourceUncertain}),[draftDirty,sourceUncertain,onDraftStateChange]);
 const flexFormat=format!=="rfc3339";
 const importedTrades=receipt?.commits.flatMap(commit=>commit.imported).filter(isReceiptTrade).filter(trade=>accounts.some(account=>account.id===trade.account))??[];
 const importedAccountIds=[...new Set(importedTrades.map(trade=>trade.account))];
 const policyReady=Boolean(format)&&(!flexFormat||(offset!==""&&Boolean(feeSign)&&Boolean(settleClock)));
 const owners=confirmedOwners?.fileId===file?.id&&confirmedOwners?.rawSha256===file?.raw_sha256?confirmedOwners:null;
  const selectedMappings=Object.fromEntries((file?.groups??[]).map(group=>[group.id,{account:mappings[group.id]?.account??owners?.byGroup[group.id]??"",listing:mappings[group.id]?.listing??""}]));
  const mappingSourceMatches=!reportedMappingDraft.current||Boolean(file&&files.some(current=>current.id===file.id&&fileRecoverySource(current)===reportedMappingDraft.current?.source)&&
    reportedMappingDraft.current.mappings.every(saved=>!saved.account||accounts.some(account=>account.id===saved.account&&account.currency===saved.accountCurrency))&&
     reportedMappingDraft.current.mappings.every(saved=>!saved.listing||securities.some(security=>security.listing===saved.listing&&(security.instrument??"")===saved.instrument&&security.currency===saved.securityCurrency&&(security.revision??0)===saved.securityRevision)));
  const reviewSourceMatches=!review||Boolean(file&&fileRecoverySource(review.file)===fileRecoverySource(file)&&files.some(current=>current.id===file.id&&fileRecoverySource(current)===fileRecoverySource(review.file)));
 const statedBalanceReady=(!cutoff||Boolean(utcInputMillis(cutoff)))&&(!stated.trim()||(Boolean(cutoff)&&Boolean(checkEvidence.trim())));
 async function call(r:Record<string,unknown>){setBusy(true);setError("");try{const out=await request(r);if(!alive.current)return;return out;}catch(e){if(alive.current)setError(String(e));}finally{if(alive.current)setBusy(false);}}
 function matchingCashHistory(rows:CashCheck[]|undefined,source:FileSummary){return (rows??[]).filter(row=>row.file_id===source.id&&row.raw_sha256===source.raw_sha256&&accounts.some(account=>account.id===row.account&&account.currency===row.currency)).slice(0,10)}
  function selectFile(f:FileSummary,checked=false){reportedMappingDraft.current=null;setPendingReviewRestore(null);sourceSelectionRevision.current++;cashCheckRevision.current++;confirmAttemptInFlight.current=false;setFile(f);setReview(null);setReceipt(null);setCashHistory([]);setCashHistoryError("");setReceiptChecked(checked);setReusedConfirmed(false);setMappings({});setChoices({});setReason("");setConfirmed(false);setConfirmUncertain(false);setPendingArchive(null);setCashDraft({dirty:false,uncertain:false,token:null});setDef(null);setCheck(null);setCheckAccount("");setStated("");setCutoff("");setCheckEvidence("");setPendingSource(null);setActivityCashNavigation(null);}
 async function selectSavedFile(f:FileSummary,sourceLine?:number){
  selectFile(f);
  if(sourceLine)setActivityCashNavigation({fileId:f.id,line:sourceLine,revision:sourceSelectionRevision.current});
  const selection=sourceSelectionRevision.current;
   const r=await call({action:"file_receipt",file_id:f.id});
   if(!r||selection!==sourceSelectionRevision.current)return;
   if(!hasExplicitFileReceiptState(r)){setError("未取得明确的文件确认回执状态；原确认回执尚未核实，请重读原文件回执。");return;}
   if(r.file_receipt&&r.file_receipt.file_id!==f.id){setError("文件确认回执来源不匹配，未更新当前文件状态。");return;}
  setReceipt(r.file_receipt??null);setCashHistory(r.file_receipt?matchingCashHistory(r.cash_reports,f):[]);setCashHistoryError(r.file_receipt?r.cash_reports_error??"":"");setReceiptChecked(true);
 }
 useEffect(()=>{
  if(!requestedFile)return;
  onRequestedFileHandled?.(requestedFile.revision);
  const selectedBeforeRead=sourceSelectionRevision.current;
  const openExactSource=async()=>{
   if(draftStateRef.current.uncertain){setError("当前文件确认回执尚未核实，不能切换来源；请先读取原文件回执。");return;}
   let target=files.find(item=>item.id===requestedFile.id);
   if(!target){
    const result=await call({action:"file_source",file_id:requestedFile.id});
    if(!result||!alive.current||sourceSelectionRevision.current!==selectedBeforeRead)return;
    if(!result.file||result.file.id!==requestedFile.id){setError("设置中选择的来源回执不匹配，未切换当前文件。");return;}
    target=result.file;
   }
   if(requestedFile.raw_sha256&&target.raw_sha256!==requestedFile.raw_sha256){setError("原文哈希不匹配，未打开归档行。");return;}
   if(requestedFile.source_line!==undefined&&(target.parser!=="ibkr-activity-statement-csv-v5"||!target.document.activity_cash_flows?.some(row=>row.line===requestedFile.source_line))){setError("原文行不属于此归档，未打开来源。");return;}
   if(file?.id===target.id){if(requestedFile.source_line){if(draftStateRef.current.dirty){setError("当前原归档行有未确认草稿，请先处理草稿再切换行。");return;}setActivityCashNavigation({fileId:target.id,line:requestedFile.source_line,revision:requestedFile.revision});}return;}
   if(draftStateRef.current.uncertain){setError("当前文件确认回执尚未核实，不能切换来源；请先读取原文件回执。");return;}
   if(draftStateRef.current.dirty)setPendingSource({kind:"saved",file:target,sourceLine:requestedFile.source_line});
   else void selectSavedFile(target,requestedFile.source_line);
  };
  void openExactSource();
 },[requestedFile?.revision]);
 async function archiveSelectedFile(f:File,input?:HTMLInputElement,mode?:"activity"){
  if(f.size>2*1024*1024){setError("文件超过2MiB；原来源未改变，请选择较小的文件。");if(input)input.value="";return;}
  setBusy(true);setError("");
  try{
   const bytes=await f.arrayBuffer();
   const raw=Array.from(new Uint8Array(bytes));
   const expectedSha256=await sourceFileSha256(bytes);
   if(!alive.current)return;
   const operation=mode==="activity"?{action:"file_archive_activity",name:f.name,raw}:{action:"file_archive",name:f.name,raw,policy:{date_format:format,offset_minutes:flexFormat?Number(offset):0,negative_commission:flexFormat&&feeSign==="negative",settlement_clock:flexFormat?(settleClock.length===5?settleClock+":00":settleClock):"00:00:00"}};
   const result=await call(operation);
   if(!alive.current)return;
   const reason=archiveResultIssue(result,expectedSha256,operation.action);
   if(reason){setPendingArchive({operation,expectedSha256,name:f.name,reason});setError(`${reason}；当前来源未改变。请按原字节和解释重试核对，暂不选择其他来源。`)}
   else acceptArchiveResult(result);
  }catch{if(alive.current)setError("文件读取失败，原来源未改变；请重新选择该文件重试。");}
  finally{if(input)input.value="";if(alive.current)setBusy(false);}
 }
 function archiveResultIssue(result:LedgerResponse|undefined,expectedSha256:string,action:unknown){
  if(!result?.file)return "未取得匹配的归档回执";
  if(typeof result.file.raw_sha256!=="string"||result.file.raw_sha256.toLowerCase()!==expectedSha256)return "归档回执原文哈希不匹配";
  if(typeof result.file.parser!=="string")return "归档回执解析入口不匹配";
  const activity=result.file.parser.startsWith("ibkr-activity-statement-csv-");
  if(activity!==(action==="file_archive_activity"))return "归档回执解析入口不匹配";
  return null;
 }
 function acceptArchiveResult(result:LedgerResponse|undefined){
  if(!result?.file)return;
  selectFile(result.file,!result.file_receipt||result.file_receipt.file_id===result.file.id);
  if(result.file_receipt?.file_id===result.file.id){setReceipt(result.file_receipt);setCashHistory(matchingCashHistory(result.cash_reports,result.file));setCashHistoryError(result.cash_reports_error??"");setReusedConfirmed(true)}
  else if(result.file_receipt)setError("归档回执来源不匹配，不能预览此文件；请重新读取回执。");
 }
 async function retryPendingArchive(){if(!pendingArchive||busy)return;const attempt=pendingArchive;const result=await call(attempt.operation);if(!alive.current)return;const reason=archiveResultIssue(result,attempt.expectedSha256,attempt.operation.action);if(reason)setError(`归档结果仍不确定：${reason}。原请求保持，稍后可再次核对；账本会复用相同原文和解释的归档。`);else acceptArchiveResult(result)}
 async function discardAndSwitchSource(){
  if(!pendingSource||busy||sourceUncertain)return;
  const target=pendingSource;
  if(review){
   const cancelled=await call({action:"file_cancel",review_id:review.id});
   if(!cancelled)return;
   setReview(null);setConfirmed(false);
  }
  if(cashDraft.token){
   const cancelled=await call({action:cashDraft.cancelAction??"activity_cash_import_cancel",token:cashDraft.token});
   if(!cancelled)return;
   if((cashDraft.cancelAction??"activity_cash_import_cancel")==="activity_cash_import_cancel"&&(cancelled as LedgerResponse&{activity_cash_import_cancelled?:string|null}).activity_cash_import_cancelled!==cashDraft.token){setError("存取款取消回执不匹配，当前来源与草稿保留。");return;}
  }
  setPendingSource(null);
  if(target.kind==="saved")await selectSavedFile(target.file,target.sourceLine);
  else await archiveSelectedFile(target.file,undefined,target.mode);
 }
  async function confirmFile(){if(!review||!reviewSourceMatches||confirmUncertain||confirmAttemptInFlight.current)return;const pending={fileId:review.file.id,source:fileRecoverySource(review.file),reviewId:review.id};confirmAttemptInFlight.current=true;setPendingConfirmation(pending);onPendingConfirmationChange?.(pending);setPendingSource(null);setConfirmUncertain(true);setConfirmed(false);setCheck(null);const r=await call({action:"file_confirm",review_id:review.id,decisions:review.groups.map(g=>({batch_id:g.batch_id,decisions:g.preview.rows.map(row=>({candidate_id:row.row.id,choice:choices[row.row.id]??(row.status==="new"?"import":"skip"),reason}))}))});if(!alive.current)return;if(r&&hasExplicitFileReceiptState(r)&&r.file_receipt?.file_id===review.file.id&&r.file_receipt.review_id===review.id){confirmAttemptInFlight.current=false;setReceipt(r.file_receipt);setReview(null);setConfirmUncertain(false);setPendingConfirmation(null);onPendingConfirmationChange?.(null)}else setError(previous=>`确认结果不确定：${r?.file_receipt?"文件确认回执与当前预览不匹配或结构不完整":previous||"未取得确认回执"}。请先读取此文件回执，勿重复提交。`)}
  async function readFileReceipt(){
    if(!file)return;
    const selectedFile=file,selection=sourceSelectionRevision.current;
    const r=await call({action:"file_receipt",file_id:selectedFile.id});
    if(!r||selection!==sourceSelectionRevision.current)return;
    if(pendingConfirmation&&!review){resolvePendingConfirmation(r,selectedFile,pendingConfirmation);return;}
   if(!hasExplicitFileReceiptState(r)){
    setError("未取得明确的文件确认回执状态；确认结果仍不确定，请稍后重读原文件回执，勿重复提交。");
    return;
   }
   if(r.file_receipt?.file_id===selectedFile.id){
    if(confirmUncertain&&review&&r.file_receipt.review_id!==review.id){setError("文件确认回执与当前预览不匹配，未更新当前确认状态；请停止重复提交并核对原回执。");return}
     confirmAttemptInFlight.current=false;setReceipt(r.file_receipt);setCashHistory(matchingCashHistory(r.cash_reports,selectedFile));setCashHistoryError(r.cash_reports_error??"");setReceiptChecked(true);setReview(null);setConfirmUncertain(false);setConfirmed(false);setCheck(null);setPendingConfirmation(null);onPendingConfirmationChange?.(null);
   }else if(r.file_receipt){setError("文件确认回执来源不匹配，未更新当前文件状态。")}
    else if(confirmUncertain){confirmAttemptInFlight.current=false;setReceiptChecked(true);setConfirmUncertain(false);setConfirmed(false);setPendingConfirmation(null);onPendingConfirmationChange?.(null);setError("当前身份资料库未发现此文件确认回执。请复核原预览和逐行决定后，才可重新确认同一预览。")}
   else{setReceiptChecked(true);setReceipt(null);setCashHistory([]);setError("当前身份资料库尚无此文件的确认回执。")}
  }
 function reviewMatchesSelection(candidate:FileReview,current:FileSummary,selected:Record<string,{account:string;listing:string}>){
  if(candidate.file.id!==current.id||candidate.file.raw_sha256!==current.raw_sha256||candidate.groups.length!==current.groups.length)return false;
  const seen=new Set<string>();
  return candidate.groups.every(group=>{
   const source=current.groups.find(item=>item.id===group.mapping.group);
   if(!source||seen.has(source.id)||group.mapping.account!==selected[source.id]?.account||group.mapping.listing!==selected[source.id]?.listing)return false;
   seen.add(source.id);return true;
  });
 }
 function reviewMappingText(group:FileReview["groups"][number]){
  const source=review?.file.groups.find(item=>item.id===group.mapping.group);
  const account=accounts.find(item=>item.id===group.mapping.account);
  const security=securities.find(item=>item.listing===group.mapping.listing);
  return `来源账户 ${source?.source_account||"未声明"} → 本地账户 ${account?.label||group.mapping.account} · ${account?.currency||source?.currency||"币种未知"}；证券 ${security?.name||group.mapping.listing} · ${security?.venue||"市场未知"}`;
 }
  return <section className="file-flow-workspace workspace-form-layout" aria-label="文件导入与对账"><div className="file-source-card"><h2>来源文件</h2>  <label>已保存来源<select aria-label="已保存来源" value={file?.id??""} disabled={busy||sourceUncertain} onChange={e=>{if(busy||sourceUncertain)return;const f=files.find(f=>f.id===e.target.value);if(f&&f.id!==file?.id){if(draftDirty)setPendingSource({kind:"saved",file:f});else void selectSavedFile(f)}}}><option value="">请选择</option>{file&&!files.some(item=>item.id===file.id)&&<option value={file.id}>{file.name} · 较早归档来源</option>}{files.map(f=><option key={f.id} value={f.id}>{f.name}</option>)}</select></label>
  {pendingSource&&<div className="ledger-receipt" role="alert"><p>当前文件草稿尚未确认。{pendingSource.kind==="saved"?`切换到 ${pendingSource.file.name}`:`处理新文件 ${pendingSource.file.name}`} 会丢弃当前映射、审阅理由和未确认预览；已确认记录仍保留在加密库。</p><button type="button" disabled={busy||sourceUncertain} onClick={()=>setPendingSource(null)}>继续审阅当前文件</button><button type="button" className="secondary" disabled={busy||sourceUncertain} onClick={()=>void discardAndSwitchSource()}>{pendingSource.kind==="saved"?"丢弃草稿并切换来源":"丢弃草稿并处理新文件"}</button></div>}
  {pendingConfirmation&&!file&&<div role="alert">原文件确认结果尚不确定，文件选择与提交暂时锁定。<button type="button" disabled={busy} onClick={()=>void recoverPendingConfirmation(pendingConfirmation)}>重新读取原归档与确认回执</button></div>}
  <details className="file-import-options"><summary>导入新文件与时间解释</summary><details className="file-import-help"><summary>支持的文件与时间口径</summary><p className="hint">正式成交导入支持南枫规范交换 CSV v2，以及含明确字段的 IBKR 交易确认 Flex CSV。Flex 查询须包含 LevelofDetail 并选择 Executions 逐笔成交，同时提供账户、TradeID、证券、币种、数量、价格、佣金、税、成交及交收日期；缺字段会保留来源但禁止确认。IBKR 中文活动报表可走下方独立只读归档入口，查看分节、原文持仓与原币已结算现金快照，不产生成交候选。真实文件须核对账户、字段和时间解释；生成预览不会写账，逐行确认后才入账。</p>
 </details><div className="ledger-form"><label>报表成交日期格式<select aria-label="报表成交日期格式" value={format} onChange={e=>setFormat(e.target.value)}><option value="">请确认</option><option value="rfc3339">带时区 ISO 8601（规范文件）</option><option value="%Y%m%d;%H%M%S">yyyyMMdd;HHmmss（Flex）</option><option value="%Y-%m-%d %H:%M:%S">yyyy-MM-dd HH:mm:ss（Flex）</option></select></label>{format&&flexFormat&&<><label>报表 UTC 偏移（分钟）<input type="number" min="-840" max="840" value={offset} onChange={e=>setOffset(e.target.value)} /></label><label>Flex 佣金符号<select aria-label="Flex 佣金符号" value={feeSign} onChange={e=>setFeeSign(e.target.value)}><option value="">请确认</option><option value="negative">负数表示支出；正返佣暂不支持</option><option value="positive">正数表示费用</option></select></label><label>交收日期采用的截止时刻<input type="time" step="1" value={settleClock} onChange={e=>setSettleClock(e.target.value)} /></label></>}</div><p className="hint">{flexFormat?"Flex 无时区日期按明确固定偏移解释；跨夏令时应分开处理。日粒度 SettleDate 使用上述用户确认时刻，不推算 T+1。":"规范文件自带完整时区时间，不需要额外填写 Flex 时间与佣金解释。"}</p>
  {isAndroidFinancialFiles()?<NativeCsvSelection kind="trade" label="成交 CSV 文件" disabled={busy||sourceUncertain||!policyReady} dirty={draftDirty} onSelected={async f=>{if(draftDirty)setPendingSource({kind:"upload",file:f});else await archiveSelectedFile(f)}}/>:<><label>选择 CSV 文件<input aria-label="选择 CSV 文件" type="file" accept=".csv" disabled={busy||sourceUncertain||!policyReady} onChange={e=>{if(busy||sourceUncertain)return;const f=e.target.files?.[0];if(f){if(draftDirty){setPendingSource({kind:"upload",file:f});e.target.value=""}else void archiveSelectedFile(f,e.target)}}} /></label></>}
  {isAndroidFinancialFiles()?<NativeCsvSelection kind="activity" label="活动报表 CSV" disabled={busy||sourceUncertain} dirty={draftDirty} onSelected={async f=>{if(draftDirty)setPendingSource({kind:"upload",file:f,mode:"activity"});else await archiveSelectedFile(f,undefined,"activity")}}/>:<><label>IBKR 中文活动报表（只读分节归档）<input aria-label="选择 IBKR 中文活动报表只读归档" type="file" accept=".csv" disabled={busy||sourceUncertain} onChange={e=>{if(busy||sourceUncertain)return;const f=e.target.files?.[0];if(f){if(draftDirty){setPendingSource({kind:"upload",file:f,mode:"activity"});e.target.value=""}else void archiveSelectedFile(f,e.target,"activity")}}} /></label></>}
  {pendingArchive&&<div className="ledger-receipt" role="alert"><p>{pendingArchive.name} 的归档结果尚不确定：{pendingArchive.reason}。重试沿用本次已读取的原文字节和解析解释；加密账本会复用相同归档，不重新决定映射或确认入账。</p><button type="button" disabled={busy} onClick={()=>void retryPendingArchive()}>按原请求重试归档核对</button><button type="button" className="secondary" disabled={busy} onClick={()=>{setPendingArchive(null);setError("已放弃本次归档等待；这不代表服务端未归档。重新选择相同文件和解释时，账本会复用已有来源。");}}>放弃本次等待</button></div>}
  {file?.archive_table&&<ArchiveTableSources preview={file.archive_table} audit={file.archive_table_confirmation}/>}
  <ArchiveMappingRuleAudit rule={(file as FileSummary&{archive_mapping_template?:ArchiveMappingRule})?.archive_mapping_template}/>
  </details>
  </div><div className="file-review-card"><h2>映射与核对</h2>{!file&&<p className="file-review-empty" role="status">选择已保存来源或导入文件后，核对账户、证券与原文，再生成预览。</p>}
{file&&<><h3>{file.name}</h3>{reusedConfirmed&&<p role="status">相同原文与时间解释已确认：已读取原文件回执，没有重复入账。</p>}<p className="hint">交易行 {file.document.rows.length} 条</p><details className="file-source-metadata"><summary>来源格式与原件标识</summary><p className="hint">解析器 {file.parser} · {file.document.rows.length} 交易行 · 小计行 {file.document.subtotal_lines.join("、")||"无"}（不入账）<br/>原始 SHA-256 {file.raw_sha256}</p></details>{file.document.issues.map((v,i)=><p role="alert" key={i}>{activityIssueForDisplay(file,v)}</p>)}
  {file.parser.startsWith("ibkr-activity-statement-csv-v")&&<ActivityStatementSources key={`${file.id}:${file.raw_sha256}:${file.parser}`} file={file}/>}
 {!review&&<>{file.groups.map(g=><div className="ledger-receipt" key={g.id}><strong>来源账户 {g.source_account||"未声明"} · {g.symbol} · {g.venue} · {g.currency}<small> 来源行 {g.lines.join("、")}</small></strong>{owners?.byGroup[g.id]&&<p className="hint">已确认的同源成交或现金归属：{accounts.find(account=>account.id===owners.byGroup[g.id])?.label??owners.byGroup[g.id]}。仍须本人核对证券与逐行决定。</p>}{owners?.issues[g.id]&&<p role="status">{owners.issues[g.id]}</p>}<label>对应账户<select aria-label={`账户映射 ${g.symbol}`} value={selectedMappings[g.id]?.account??""} disabled={busy} onChange={e=>setMappings({...mappings,[g.id]:{listing:selectedMappings[g.id]?.listing??"",account:e.target.value}})}><option value="">请选择明确期初的账户</option>{accounts.filter(a=>a.currency===g.currency).map(a=><option key={a.id} value={a.id}>{a.label}</option>)}</select></label><label>证券身份<select aria-label={`证券映射 ${g.symbol}`} value={mappings[g.id]?.listing??""} disabled={busy} onChange={e=>setMappings({...mappings,[g.id]:{account:selectedMappings[g.id]?.account??"",listing:e.target.value}})}><option value="">请选择已确认映射</option>{securities.filter(s=>s.symbol===g.symbol&&s.currency===g.currency).map(s=><option key={s.listing} value={s.listing}>{s.name} · {s.venue} · {s.kind}</option>)}</select></label><button disabled={busy} className="secondary" onClick={()=>{setDef(g);setSecurityName(g.symbol);setMic("");setKind("");setZone("");setFrom("");}}>建立该证券映射</button></div>)}
 {def&&<fieldset disabled={busy}><legend>明确确认 {def.symbol} 的证券身份（不是联网验证）</legend><div className="ledger-form"><label>证券名称<input value={securityName} onChange={e=>setSecurityName(e.target.value)}/></label><label>市场代码 MIC<input aria-label="市场代码 MIC" maxLength={4} value={mic} onChange={e=>setMic(e.target.value.toUpperCase())}/></label><label>资产类型<select aria-label="资产类型" value={kind} onChange={e=>setKind(e.target.value)}><option value="">请选择</option><option value="stock">股票</option><option value="etf">ETF</option></select></label><MarketTimezoneSelect value={zone} onChange={setZone}/><label>代码有效起点（UTC日期时间）<WorkspaceDateTimeField type="datetime-local" step="0.001" aria-label="代码有效起点 UTC 日期时间" value={from} onChange={e=>setFrom(e.target.value)} /></label></div><button disabled={!/^[A-Z0-9]{4}$/.test(mic)||!kind||!zone||!utcInputMillis(from)||!securityName} onClick={async()=>{const r=await call({action:"define_security",symbol:def.symbol,venue:mic,currency:def.currency,name:securityName,evidence:`人工确认 ${file.name} 的 ${def.symbol}/${def.venue}/${def.currency} 到 ${mic} / ${kind} 的映射；原始哈希 ${file.raw_sha256}`,kind,timezone:zone,from_ms:Number(utcInputMillis(from))});if(r)setDef(null);}}>确认建立证券映射</button><p className="hint">来源 STK 不足以区分股票与ETF，须人工核对类别、市场代码与IANA交易时区；列表只提供选项，不按MIC自动推断。这是独立的证券配置确认，尚未导入任何交易。期初账户必须先在账本明确建立。</p></fieldset>}
 {!mappingSourceMatches&&<p role="status">原文件或账户证券映射已变化；旧草稿不可预览，请重新读取来源和映射。</p>}
 {!receiptChecked&&<p role="status">原确认回执尚未核实；请读取回执后再生成预览。</p>}</>}
  {review&&<div aria-label="文件确认预览"><h3>整文件预览 · 尚未追加交易</h3>{review.groups.map(g=><div key={g.batch_id}><h4>{review.file.groups.find(f=>f.id===g.mapping.group)?.symbol}</h4><p className="hint">{reviewMappingText(g)}</p>{g.preview.issues.map((i,n)=><p key={n}>{i.code}</p>)}<div className="ledger-table"><table><thead><tr><th>来源行</th><th>状态</th><th>方向/数量</th><th>单价/费/税</th><th>时间</th><th>人工决定</th></tr></thead><tbody>{g.preview.rows.map((r,index)=><tr key={r.row.id}><td>{g.source_lines[index]}</td><td>{statusNames[r.status]??r.status}{r.row.issues.map((i,n)=><small key={n}>{i.field}: {i.code}</small>)}</td><td>{r.row.value?.side} {r.row.value?.quantity}</td><td>{r.row.value?.execution_price} / {r.row.value?.fee} / {r.row.value?.tax} {r.row.value?.currency}</td><td>{r.row.value&&<>{new Date(r.row.value.trade_ms).toISOString()}<br/>{new Date(r.row.value.settlement_ms).toISOString()}</>}</td><td><select aria-label={`第${g.source_lines[index]}行决定`} value={choices[r.row.id]??(r.status==="new"?"import":"skip")} disabled={busy||confirmUncertain} onChange={e=>setChoices({...choices,[r.row.id]:e.target.value})}><option value="skip">明确跳过</option>{r.status==="new"&&<option value="import">导入</option>}{r.status==="near_duplicate"&&<option value="import_distinct">确认为独立交易</option>}</select></td></tr>)}</tbody></table></div></div>)}<label>审阅理由<input aria-label="文件审阅理由" value={reason} disabled={busy||confirmUncertain} onChange={e=>setReason(e.target.value)}/></label><label className="review-check"><input type="checkbox" checked={confirmed} onChange={e=>setConfirmed(e.target.checked)} disabled={confirmUncertain}/>已核对全部分组、账户原币、证券、时间、费税、期初和逐行决定</label>{confirmUncertain&&<p role="status">确认结果尚不确定。请先读取此文件回执，勿重复提交或取消预览。</p>}{!reviewSourceMatches&&<p role="status">原归档来源已变化或不在当前目录；旧预览不能确认，请核对回执并重新读取原来源。</p>}<WorkspaceFormActions><button disabled={busy||confirmUncertain||!reviewSourceMatches||!confirmed||!reason.trim()||review.groups.some(g=>g.preview.issues.length>0)} onClick={()=>void confirmFile()}>确认整文件写入</button><button className="secondary" disabled={busy||confirmUncertain} onClick={async()=>{const r=await call({action:"file_cancel",review_id:review.id});if(r){setReview(null);setConfirmed(false);setConfirmUncertain(false)}}}>取消文件预览</button></WorkspaceFormActions></div>}
 <WorkspaceFormActions className="file-primary-actions">{!review&&(<button disabled={busy||!mappingSourceMatches||!receiptChecked||!!receipt||!!file.document.issues.length||file.groups.some(g=>!selectedMappings[g.id]?.account||!selectedMappings[g.id]?.listing)} onClick={async()=>{
  if(!mappingSourceMatches)return;
  setCheck(null);
  const r=await call({action:"file_prepare",file_id:file.id,mappings:file.groups.map(g=>({group:g.id,...selectedMappings[g.id]}))});
  if(r?.file_review){
   if(!reviewMatchesSelection(r.file_review,file,selectedMappings)){setError("文件预览与当前来源或账户证券映射不匹配，未进入确认；请核对后重新生成预览。");return;}
   setReview(r.file_review);setConfirmed(false);
   if(pendingReviewRestore){
    const exact=fileReviewRecoverySignature(r.file_review)===pendingReviewRestore.signature&&r.file_review.groups.every((group,index)=>group.preview.rows.length===pendingReviewRestore.choices[index]?.length);
    if(exact){
     setChoices(Object.fromEntries(r.file_review.groups.flatMap((group,index)=>group.preview.rows.map((row,rowIndex)=>[row.row.id,pendingReviewRestore.choices[index][rowIndex]]))));
     setReason(pendingReviewRestore.reason);
     setError("新预览逐行候选与原草稿一致；决定和理由已回填，请本人重新核对并勾选确认。");
    }else{setChoices({});setReason("");setError("新预览的来源映射或逐行候选已变化；旧决定和理由未回填，请从当前预览重新审阅。");}
    setPendingReviewRestore(null);
   }
  }else if(r)setError("未取得文件预览回执，未进入确认；请重新生成预览。");
 }}>生成整文件预览</button>)}<button className="secondary" disabled={busy} onClick={()=>void readFileReceipt()}>读取文件确认回执</button></WorkspaceFormActions>
 {receipt&&<><p role="status">文件已确认：导入 {receipt.commits.reduce((n,c)=>n+c.imported.length,0)} 条，明确跳过 {receipt.commits.reduce((n,c)=>n+c.skipped.length,0)} 条。重复读取不重新入账。</p>{importedAccountIds.length>0&&(onOpenAccount||onOpenPortfolio)&&<div className="ledger-receipt" aria-label="确认后核对持仓与资产"><p className="hint">从确认回执继续核对当前账户原币持仓，再读取资产估算。资产总值缺行情或汇率时仍为 未知；此处不追加记录。</p>{onOpenAccount&&importedAccountIds.map(accountId=><button type="button" className="secondary" key={accountId} aria-label={`查看已确认账户持仓 ${accountId}`} disabled={busy||confirmUncertain} onClick={()=>onOpenAccount(accountId)}>查看 {accounts.find(account=>account.id===accountId)?.label??accountId} 当前持仓</button>)}{onOpenPortfolio&&<button type="button" className="secondary" aria-label="读取资产估算" disabled={busy||confirmUncertain} onClick={()=>onOpenPortfolio(importedAccountIds)}>读取资产估算</button>}</div>}{onOpenTrade&&importedTrades.length>0&&<div aria-label="已导入成交明细"><p className="hint">从确认回执打开精确成交及原始来源；这里只读，不会再次导入。</p>{importedTrades.map(trade=><button type="button" className="secondary" key={trade.id} aria-label={`查看已导入成交 ${trade.id}`} title={trade.id} onClick={()=>onOpenTrade({accountId:trade.account,tradeId:trade.id})}>查看已导入成交 · {trade.id.slice(0,8)}</button>)}</div>}</>}
  {file.parser.startsWith("ibkr-activity-statement-csv-v")&&onOpenHoldingSource&&((file.document.activity_sections??[]).some(section=>section.name==="未平仓持仓"&&section.data_rows>0)||(file.document.activity_positions?.length??0)>0)&&<div className="ledger-receipt"><p className="hint">已归档活动报表可交给持仓只读核对；仍需本人确认截止时点和账户证券映射，不自动写账。</p><button type="button" className="secondary" disabled={busy||confirmUncertain} onClick={()=>onOpenHoldingSource(file)}>使用此归档核对持仓</button></div>}
  {file.parser==="ibkr-activity-statement-csv-v5"&&(file.document.activity_cash_flows?.length??0)>0&&<ActivityCashImport key={`${file.id}:${file.raw_sha256}:${activityCashNavigation?.fileId===file.id?activityCashNavigation.revision:0}`} file={file} accounts={accounts} revision={revision} request={request} initialLine={activityCashNavigation?.fileId===file.id?activityCashNavigation.line:0} onDraftStateChange={setCashDraft}/>}
  {(file.parser==="ibkr-activity-statement-csv-v4"||file.parser==="ibkr-activity-statement-csv-v5")&&(file.document.activity_settled_cash?.length??0)>0&&<ActivityCashCompare key={`${file.id}:${file.raw_sha256}`} file={file} accounts={accounts} revision={revision} request={request}/>}
  {!file.parser.startsWith("ibkr-activity-statement-csv-v")&&<>
  <h3>来源现金对账</h3>
 <p className="hint">文件声明的现金余额：{file.document.balances.length?file.document.balances.map(row=>`${row.currency} ${row.closing}（来源行 ${row.line}，截止 ${row.as_of_utc}）`).join("；"):"无"}。留空补充余额时，仅在来源余额唯一且可归属所选账户时自动核对；否则为 未知。此处不验证券商真实性，也不证明持仓完整。</p>
 <div className="ledger-form"><label>对账账户<select aria-label="对账账户" value={checkAccount} onChange={e=>{cashCheckRevision.current++;setCheckAccount(e.target.value);setCheck(null)}}><option value="">请选择</option>{accounts.map(a=><option key={a.id} value={a.id}>{a.label} · {a.currency}</option>)}</select></label><label>补充来源现金余额（可留空）<input value={stated} onChange={e=>{cashCheckRevision.current++;setStated(e.target.value);setCheck(null)}} /></label><label>补充余额截止时点（UTC日期时间）<WorkspaceDateTimeField type="datetime-local" step="0.001" aria-label="补充余额截止时点 UTC 日期时间" value={cutoff} onChange={e=>{cashCheckRevision.current++;setCutoff(e.target.value);setCheck(null)}}/></label><label>补充余额来源依据<input value={checkEvidence} onChange={e=>{cashCheckRevision.current++;setCheckEvidence(e.target.value);setCheck(null)}} /></label></div><p className="hint">填写来源余额时还需截止时点和来源依据；修改任一项后须重新核对。</p><button disabled={busy||!checkAccount||!statedBalanceReady} onClick={async()=>{setCheck(null);const inputRevision=++cashCheckRevision.current;const ledgerRevision=revision;const r=await call({action:"reconcile_file",file_id:file.id,account:checkAccount,stated:stated.trim()||null,cutoff:cutoff?Number(utcInputMillis(cutoff)):null,evidence:checkEvidence.trim()});if(inputRevision!==cashCheckRevision.current)return;if(r?.cash_check){const c=r.cash_check,account=accounts.find(a=>a.id===checkAccount);if(c.file_id===file.id&&c.account===checkAccount&&c.raw_sha256===file.raw_sha256&&c.currency===account?.currency){setCheck(c);setCheckRevision(ledgerRevision)}else setError("现金对账结果来源或账户不匹配，未展示结果。")}}}>核对来源现金</button>{check&&checkRevision===revision?<p role="status">现金对账：{check.status.status} · {check.status.derived??"不可确定"} {check.currency} {check.status.difference&&`差额 ${check.status.difference}`} {check.status.reason}<br/>{check.source} · {new Date(check.cutoff_ms).toISOString()}</p>:check&&<p role="status">账本或来源可能已变化，原现金对账仅为历史结果；请重新核对当前账户与来源。</p>}
 {receipt&&cashHistory.length>0&&<details aria-label="本来源历史现金对账"><summary>本来源最近现金对账历史（{cashHistory.length} 条）</summary><p className="hint">以下只记录当时来源与账本在各自截止时点的比较，是历史结果；不能证明当前仍相符，请重新核对来源现金。</p><ul>{cashHistory.map((item,index)=><li key={`${item.file_id}:${item.account}:${item.cutoff_ms}:${index}`}>{accounts.find(account=>account.id===item.account)?.label??item.account} · {item.status.status} · {item.status.derived??"未知"} {item.currency}{item.status.difference?` · 差额 ${item.status.difference}`:""} · 截止 {new Date(item.cutoff_ms).toLocaleString("zh-CN")} · {item.source}</li>)}</ul></details>}
  {receipt&&cashHistoryError&&<p role="alert">历史现金对账读取失败：{cashHistoryError}；文件确认回执仍可核对，请勿将缺失的历史记录视为当前已匹配。</p>}
  </>}
 </>}
 {busy&&<p role="status">正在处理文件流程…</p>}{error&&<p role="alert">{error}</p>}
 </div></section>;
}
