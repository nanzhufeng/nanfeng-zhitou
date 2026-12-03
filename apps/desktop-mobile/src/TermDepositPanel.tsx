import {validateTermCorrectionReceipt} from './termCorrectionReceipt';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormSection} from "./WorkspaceFormSection";
import {WorkspaceFormActions} from "./WorkspaceFormActions";
import {WorkspaceRecordFields} from "./WorkspaceRecordFields";
import "./term-deposit-layout.css";
import {useEffect,useLayoutEffect,useRef,useState} from "react";
import type {Account,LedgerResponse,Snapshot} from "./Ledger";
import {utcInputMillis} from "./reportingUtc";

export type DepositView={
  terms:{id:string;context:{owner:string;account:string;currency:string};principal:string;opened_ms:string;maturity_ms:string;funding_cash_root:string;evidence:{source:string;natural_key:string;raw?:number[]}};
  funding_revisions?:{id:string;previous_revision:string;previous_principal:string;previous_opened_ms:string;previous_cash_root:string;principal:string;opened_ms:string;funding_cash_root:string;recorded_ms:string;evidence:{source:string;natural_key:string;raw?:number[]}}[];
  settled_cash_corrections?:{id:string;previous_revision:string;previous_principal:string;previous_opened_ms:string;previous_funding_cash_root:string;previous_settled_ms:string;previous_receipt_cash_root:string;principal:string;opened_ms:string;funding_cash_root:string;settled_ms:string;receipt_cash_root:string;recorded_ms:string;evidence:{source:string;natural_key:string;raw?:number[]}}[];
  maturity_revisions?:{id:string;previous_revision:string;previous_maturity_ms:string;maturity_ms:string;recorded_ms:string;evidence:{source:string;natural_key:string;raw?:number[]}}[];
  settlement:{id:string;settled_ms:string;interest:string;tax:string;penalty:string;receipt_cash_root:string;evidence:{source:string;natural_key:string;raw?:number[]}}|null;
  settlement_revisions?:{id:string;previous_revision:string;previous_interest:string;previous_tax:string;previous_penalty:string;interest:string;tax:string;penalty:string;recorded_ms:string;evidence:{source:string;natural_key:string;raw?:number[]}}[];
  projection:{status:"active"|"matured_awaiting_receipt"|"closed_matured"|"closed_early";outstanding_principal:string;actual_interest:string|null;net_interest:string|null};
  funding_cash:{id:string;amount:string;effective_ms:string};
  receipt_cash:{id:string;amount:string;effective_ms:string}|null;
};
type FundingPreview={token:string;before:DepositView;after:DepositView;cash_before:Snapshot;cash_after:Snapshot};
type ImportedSettlementPreview=FundingPreview&{funding_source?:ImportedFundingPreview["source"];receipt_source?:ImportedFundingPreview["source"];original_funding_source?:ImportedFundingPreview["original_source"];original_receipt_source?:ImportedFundingPreview["original_source"]};
type ImportedFundingPreview=FundingPreview&{source:{file_id:string;raw_sha256:string;source_line:number;source_account:string;settlement_date:string;amount:string;currency:string;possible_duplicate_events:string[]};original_source:{event_id:string;file_id:string;raw_sha256:string;source_line:number;source_account:string;settlement_date:string;amount:string;currency:string;recorded_ms:string}};
type Response=LedgerResponse&{term_deposits?:DepositView[]|null;term_funding_preview?:FundingPreview|null;term_funding_confirmation?:{already_confirmed:boolean;view:DepositView;snapshot:Snapshot}|null;term_imported_funding_preview?:ImportedFundingPreview|null;term_imported_funding_confirmation?:{already_confirmed:boolean;view:DepositView;snapshot:Snapshot}|null;term_settlement_correction_preview?:FundingPreview|null;term_settlement_correction_confirmation?:{already_confirmed:boolean;view:DepositView;snapshot:Snapshot}|null;term_imported_settlement_correction_preview?:ImportedSettlementPreview|null;term_imported_settlement_correction_confirmation?:{already_confirmed:boolean;view:DepositView;snapshot:Snapshot}|null};
type Candidate={root:string;amount:string;effective_ms:string};
export type TermRecoveryDraft=
  |{kind:"open";funding:Candidate|null;maturity:string;evidence:string}
  |{kind:"settle";deposit:{id:string;source:string}|null;receipt:Candidate|null;settlementKind:"matured"|"early_withdrawal";interest:string;tax:string;penalty:string;evidence:string}
  |{kind:"funding_correction";deposit:{id:string;source:string}|null;cash:Candidate|null;principal:string;opened:string;order:string;evidence:string};
const statusLabel:Record<DepositView["projection"]["status"],string>={active:"存续中",matured_awaiting_receipt:"已到期·待核对到账",closed_matured:"到期结清",closed_early:"提前支取"};
const time=(value:string|number)=>`${new Date(Number(value)).toISOString().replace("T"," ").replace("Z","")} UTC`;
const evidenceText=(raw?:number[])=>raw?new TextDecoder().decode(Uint8Array.from(raw)):"原始凭证文字不可用";
function DepositCorrectionComparison({preview,currency}:{preview:FundingPreview;currency:string}){
 const pair=(before:string|undefined,after:string|undefined)=>`${before??"待核实"} → ${after??"待核实"} ${currency}`;
 return <WorkspaceRecordFields rows={[["本金 · 原值 → 新值",pair(preview.before.terms.principal,preview.after.terms.principal)],["开户 · 原值 → 新值",`${time(preview.before.terms.opened_ms)} → ${time(preview.after.terms.opened_ms)}`],["开户支出 · 原值 → 新值",pair(preview.before.funding_cash.amount,preview.after.funding_cash.amount)],["账户现金 · 原值 → 新值",pair(preview.cash_before.view.cash,preview.cash_after.view.cash)],...(preview.before.settlement&&preview.after.settlement?[["结清 · 原值 → 新值",`${time(preview.before.settlement.settled_ms)} → ${time(preview.after.settlement.settled_ms)}`],["实际到账 · 原值 → 新值",pair(preview.before.receipt_cash?.amount,preview.after.receipt_cash?.amount)]] as const:[])]}/>;
}

function activeCash(snapshot:Snapshot|null):Candidate[]{
  const heads=new Map<string,Snapshot["cash_events"][number]>();
  for(const row of snapshot?.cash_events??[])heads.set(row.root,row);
  return [...heads.values()].flatMap(row=>row.event.action.fact?[{root:row.root,amount:row.event.action.fact.amount,effective_ms:row.event.action.fact.effective_ms}]:[]);
}
function depositSource(row:DepositView):string{
  return JSON.stringify({terms:row.terms,funding_cash:row.funding_cash,
    funding_revisions:row.funding_revisions?.map(item=>item.id)??[],
    maturity_revisions:row.maturity_revisions?.map(item=>item.id)??[],
    settled_cash_corrections:row.settled_cash_corrections?.map(item=>item.id)??[]});
}

export function DepositReconciliationCard({row,currency,targeted=false}:{row:DepositView;currency:string;targeted?:boolean}){
  const settled=row.settlement!==null;
  return <article className="ledger-metric term-deposit-record workspace-form-layout" aria-label={`定存 ${row.terms.id}`} aria-current={targeted?"true":undefined}>
    <span>{statusLabel[row.projection.status]} · {currency}</span>
    <strong className="number">{settled?`实际到账 ${row.receipt_cash?.amount??"待核实"}`:`未收回本金 ${row.projection.outstanding_principal}`}</strong>
    <WorkspaceRecordFields rows={[["开户本金",`${row.terms.principal} ${currency}`],["合同到期",time(row.terms.maturity_ms)],...(settled&&row.settlement?[["实际利息",`${row.settlement.interest} ${currency}`],["税额",`${row.settlement.tax} ${currency}`],["扣费",`${row.settlement.penalty} ${currency}`],["净利息",`${row.projection.net_interest??"待核实"} ${currency}`]] as const:[])]}/>
    <details><summary>核对现金与凭证来源</summary>
      <p>开户支出 {row.funding_cash.amount} {currency} · {time(row.funding_cash.effective_ms)} · 现金凭证 {row.funding_cash.id}</p>
      <p>存款依据 {row.terms.evidence.source} · {row.terms.evidence.natural_key}</p>
      <p>原合同或开户依据正文：{evidenceText(row.terms.evidence.raw)}</p>
      {row.receipt_cash&&row.settlement&&<><p>实际到账 {row.receipt_cash.amount} {currency} · {time(row.receipt_cash.effective_ms)} · 现金凭证 {row.receipt_cash.id}</p><p>结清依据 {row.settlement.evidence.source} · {row.settlement.evidence.natural_key}</p></>}
      {row.settlement&&<p>结清依据正文：{evidenceText(row.settlement.evidence.raw)}</p>}
    </details>
    {(row.funding_revisions?.length??0)>0&&<details><summary>开户本金与现金更正历史 · {row.funding_revisions?.length} 次</summary>
      {row.funding_revisions!.map(revision=><p key={revision.id}>修订 {revision.id} · 本金 {revision.previous_principal} → {revision.principal} {currency} · 开户 {time(revision.previous_opened_ms)} → {time(revision.opened_ms)} · 现金根 {revision.previous_cash_root} → {revision.funding_cash_root} · 登记 {time(revision.recorded_ms)} · 依据 {evidenceText(revision.evidence.raw)}</p>)}
      <p>原现金和原条款保留供历史重放；当前有效现金根以上方现金凭证为准。</p>
    </details>}
    {(row.settled_cash_corrections?.length??0)>0&&<details><summary>已结清两端现金纠错历史 · {row.settled_cash_corrections?.length} 次</summary>
      {row.settled_cash_corrections!.map(revision=><p key={revision.id}>修订 {revision.id} · 本金 {revision.previous_principal} → {revision.principal} {currency} · 开户 {time(revision.previous_opened_ms)} → {time(revision.opened_ms)} · 结清 {time(revision.previous_settled_ms)} → {time(revision.settled_ms)} · 支出现金根 {revision.previous_funding_cash_root} → {revision.funding_cash_root} · 到账现金根 {revision.previous_receipt_cash_root} → {revision.receipt_cash_root} · 登记 {time(revision.recorded_ms)} · 原始凭证 {evidenceText(revision.evidence.raw)}</p>)}
    </details>}
    {(row.maturity_revisions?.length??0)>0&&<details><summary>合同到期日修订历史 · {row.maturity_revisions?.length} 次</summary>
      <p>原到期日 {time(row.maturity_revisions![0].previous_maturity_ms)} · 当前到期日 {time(row.terms.maturity_ms)}</p>
      {row.maturity_revisions!.map(revision=><p key={revision.id}>修订 {revision.id} · {time(revision.previous_maturity_ms)} → {time(revision.maturity_ms)} · 登记 {time(revision.recorded_ms)} · 依据 {evidenceText(revision.evidence.raw)} · 来源 {revision.evidence.source} / {revision.evidence.natural_key}</p>)}
    </details>}
    {(row.settlement_revisions?.length??0)>0&&<details><summary>结清金额分配修订历史 · {row.settlement_revisions?.length} 次</summary>
      <p>原利息 {row.settlement_revisions![0].previous_interest} · 原税额 {row.settlement_revisions![0].previous_tax} · 原扣费 {row.settlement_revisions![0].previous_penalty}；当前利息 {row.settlement?.interest} · 税额 {row.settlement?.tax} · 扣费 {row.settlement?.penalty} {currency}</p>
      {row.settlement_revisions!.map(revision=><p key={revision.id}>修订 {revision.id} · 利息 {revision.previous_interest} → {revision.interest}，税额 {revision.previous_tax} → {revision.tax}，扣费 {revision.previous_penalty} → {revision.penalty} · 登记 {time(revision.recorded_ms)} · 依据 {evidenceText(revision.evidence.raw)}</p>)}
      <p>到账现金根保持 {row.receipt_cash?.id??"待核实"}，实际到账 {row.receipt_cash?.amount??"待核实"} {currency}；不新增现金事实。</p>
    </details>}
  </article>;
}

export function TermDepositPanel({account,readonly,active,request,onProtectionChange,onDraftChange,onRecoveryDraftChange,restoreRecoveryDraft,onRecoveryDraftRestored,target}:{account:Account;readonly:boolean;active?:boolean;request:(value:Record<string,unknown>,validateResponse?:(value:LedgerResponse)=>void)=>Promise<LedgerResponse>;onProtectionChange?:(value:boolean)=>void;onDraftChange?:(dirty:boolean)=>void;onRecoveryDraftChange?:(draft:TermRecoveryDraft|null)=>void;restoreRecoveryDraft?:TermRecoveryDraft|null;onRecoveryDraftRestored?:(restored:boolean)=>void;target?:{accountId:string;id:string;revision:number}|null}){
  const [rows,setRows]=useState<DepositView[]>([]),[snapshot,setSnapshot]=useState<Snapshot|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState("");
  const [funding,setFunding]=useState(""),[maturity,setMaturity]=useState(""),[openEvidence,setOpenEvidence]=useState(""),[openConfirmed,setOpenConfirmed]=useState(false);
  const [deposit,setDeposit]=useState(""),[receipt,setReceipt]=useState(""),[kind,setKind]=useState<"matured"|"early_withdrawal">("matured");
  const [revisionDeposit,setRevisionDeposit]=useState(""),[revisionMaturity,setRevisionMaturity]=useState(""),[revisionEvidence,setRevisionEvidence]=useState(""),[revisionConfirmed,setRevisionConfirmed]=useState(false);
  const [allocationDeposit,setAllocationDeposit]=useState(""),[allocationInterest,setAllocationInterest]=useState(""),[allocationTax,setAllocationTax]=useState(""),[allocationPenalty,setAllocationPenalty]=useState(""),[allocationEvidence,setAllocationEvidence]=useState(""),[allocationConfirmed,setAllocationConfirmed]=useState(false);
  const [fundingDeposit,setFundingDeposit]=useState(""),[correctedPrincipal,setCorrectedPrincipal]=useState(""),[correctedOpened,setCorrectedOpened]=useState(""),[correctedOrder,setCorrectedOrder]=useState("1"),[correctionEvidence,setCorrectionEvidence]=useState(""),[fundingPreview,setFundingPreview]=useState<FundingPreview|null>(null),[fundingConfirmed,setFundingConfirmed]=useState(false),[fundingAttempted,setFundingAttempted]=useState(false);
  const [importedDeposit,setImportedDeposit]=useState(""),[importFile,setImportFile]=useState(""),[importLine,setImportLine]=useState(""),[importOpened,setImportOpened]=useState(""),[importOffset,setImportOffset]=useState("0"),[importMapping,setImportMapping]=useState(""),[importEvidence,setImportEvidence]=useState(""),[importPreview,setImportPreview]=useState<ImportedFundingPreview|null>(null),[importConfirmed,setImportConfirmed]=useState(false),[importAttempted,setImportAttempted]=useState(false);
  const [settledDeposit,setSettledDeposit]=useState(""),[settledPrincipal,setSettledPrincipal]=useState(""),[settledOpened,setSettledOpened]=useState(""),[settledClosed,setSettledClosed]=useState(""),[settledFundingOrder,setSettledFundingOrder]=useState("1"),[settledReceiptOrder,setSettledReceiptOrder]=useState("1"),[settledEvidence,setSettledEvidence]=useState(""),[settledPreview,setSettledPreview]=useState<FundingPreview|null>(null),[settledConfirmed,setSettledConfirmed]=useState(false),[settledAttempted,setSettledAttempted]=useState(false);
  const [importSettledDeposit,setImportSettledDeposit]=useState(""),[importSettledPrincipal,setImportSettledPrincipal]=useState(""),[importSettledOpened,setImportSettledOpened]=useState(""),[importSettledClosed,setImportSettledClosed]=useState(""),[importSettledEvidence,setImportSettledEvidence]=useState(""),[importSettledPreview,setImportSettledPreview]=useState<ImportedSettlementPreview|null>(null),[importSettledConfirmed,setImportSettledConfirmed]=useState(false),[importSettledAttempted,setImportSettledAttempted]=useState(false);
  const [settledFundingFile,setSettledFundingFile]=useState(""),[settledFundingLine,setSettledFundingLine]=useState(""),[settledFundingOffset,setSettledFundingOffset]=useState("0"),[settledFundingMapping,setSettledFundingMapping]=useState("");
  const [settledReceiptFile,setSettledReceiptFile]=useState(""),[settledReceiptLine,setSettledReceiptLine]=useState(""),[settledReceiptOffset,setSettledReceiptOffset]=useState("0"),[settledReceiptMapping,setSettledReceiptMapping]=useState("");
  const [importSettledFundingOrder,setImportSettledFundingOrder]=useState("1"),[importSettledReceiptOrder,setImportSettledReceiptOrder]=useState("1");
  const [interest,setInterest]=useState("0"),[tax,setTax]=useState("0"),[penalty,setPenalty]=useState("0"),[settleEvidence,setSettleEvidence]=useState(""),[settleConfirmed,setSettleConfirmed]=useState(false);
  // Native prepares in other workflows discard these correction tokens.
  // Keep the original owner while confirmation is in flight or uncertain.
  const mutatingRequest=useRef(false);
  useLayoutEffect(()=>()=>onProtectionChange?.(false),[]);
  useLayoutEffect(()=>{onProtectionChange?.(busy&&mutatingRequest.current||Boolean(fundingPreview||importPreview||settledPreview||importSettledPreview))});
  const restorationHandled=useRef(false);
  const reportedDraft=useRef<TermRecoveryDraft|null>(null);
  const draftDirty=Boolean(funding||maturity||openEvidence||openConfirmed||deposit||receipt||kind!=="matured"||interest!=="0"||tax!=="0"||penalty!=="0"||settleEvidence||settleConfirmed||revisionDeposit||revisionMaturity||revisionEvidence||revisionConfirmed||allocationDeposit||allocationInterest||allocationTax||allocationPenalty||allocationEvidence||allocationConfirmed||fundingDeposit||correctedPrincipal||correctedOpened||correctionEvidence||fundingPreview||importedDeposit||importFile||importLine||importOpened||importMapping||importEvidence||importPreview||settledDeposit||settledPrincipal||settledOpened||settledClosed||settledEvidence||settledPreview||importSettledDeposit||importSettledPreview);
  useEffect(()=>onDraftChange?.(draftDirty),[draftDirty,onDraftChange]);
  const openDraftDirty=Boolean(funding||maturity||openEvidence||openConfirmed);
  const settleDraftDirty=Boolean(deposit||receipt||kind!=="matured"||interest!=="0"||tax!=="0"||penalty!=="0"||settleEvidence||settleConfirmed);
  const correctionDraftDirty=Boolean(fundingDeposit||correctedPrincipal||correctedOpened||correctionEvidence);
  const otherDraftDirty=Boolean(revisionDeposit||revisionMaturity||revisionEvidence||revisionConfirmed||allocationDeposit||allocationInterest||allocationTax||allocationPenalty||allocationEvidence||allocationConfirmed||fundingPreview||importedDeposit||importFile||importLine||importOpened||importMapping||importEvidence||importPreview||settledDeposit||settledPrincipal||settledOpened||settledClosed||settledEvidence||settledPreview||importSettledDeposit||importSettledPreview);
  const fundingCandidate=activeCash(snapshot).find(item=>item.root===funding)??null;
  const receiptCandidate=activeCash(snapshot).find(item=>item.root===receipt)??null;
  const settleDeposit=rows.find(row=>row.terms.id===deposit&&row.settlement===null)??null;
  useEffect(()=>{
    let draft:TermRecoveryDraft|null=null;
    const prior=reportedDraft.current;
    const originalFunding=prior?.kind==="open"&&prior.funding?.root===funding?prior.funding:fundingCandidate;
    const originalDeposit=prior?.kind==="settle"&&prior.deposit?.id===deposit?prior.deposit:
      settleDeposit?{id:settleDeposit.terms.id,source:depositSource(settleDeposit)}:null;
    const originalReceipt=prior?.kind==="settle"&&prior.receipt?.root===receipt?prior.receipt:receiptCandidate;
    const correctionRow=rows.find(row=>row.terms.id===fundingDeposit&&row.settlement===null);
    const originalCorrection=prior?.kind==="funding_correction"&&prior.deposit?.id===fundingDeposit?prior.deposit:
      correctionRow?{id:correctionRow.terms.id,source:depositSource(correctionRow)}:null;
    const correctionCash=activeCash(snapshot).find(item=>item.root===correctionRow?.terms.funding_cash_root)??null;
    const originalCorrectionCash=prior?.kind==="funding_correction"&&prior.deposit?.id===fundingDeposit?prior.cash:correctionCash;
    if(!readonly&&snapshot&&snapshot.account.id===account.id&&snapshot.account.currency===account.currency&&!otherDraftDirty){
      if(openDraftDirty&&!settleDraftDirty&&!correctionDraftDirty&&(!funding||originalFunding))
        draft={kind:"open",funding:originalFunding,maturity,evidence:openEvidence};
      if(settleDraftDirty&&!openDraftDirty&&!correctionDraftDirty&&(!deposit||originalDeposit)&&(!receipt||originalReceipt))
        draft={kind:"settle",deposit:originalDeposit,
          receipt:originalReceipt,settlementKind:kind,interest,tax,penalty,evidence:settleEvidence};
      if(correctionDraftDirty&&!openDraftDirty&&!settleDraftDirty&&(!fundingDeposit||Boolean(originalCorrection&&originalCorrectionCash)))
        draft={kind:"funding_correction",deposit:originalCorrection,cash:originalCorrectionCash,
          principal:correctedPrincipal,opened:correctedOpened,order:correctedOrder,evidence:correctionEvidence};
    }
    reportedDraft.current=draft;
    onRecoveryDraftChange?.(draft);
  },[readonly,snapshot,rows,account.id,account.currency,otherDraftDirty,openDraftDirty,settleDraftDirty,correctionDraftDirty,
    funding,fundingCandidate?.root,fundingCandidate?.amount,fundingCandidate?.effective_ms,maturity,openEvidence,
    deposit,settleDeposit?.terms.id,receipt,receiptCandidate?.root,receiptCandidate?.amount,receiptCandidate?.effective_ms,
    kind,interest,tax,penalty,settleEvidence,fundingDeposit,correctedPrincipal,correctedOpened,correctedOrder,correctionEvidence,onRecoveryDraftChange]);
  useEffect(()=>{
    if(!restoreRecoveryDraft||restorationHandled.current||!snapshot)return;
    restorationHandled.current=true;
    const current=activeCash(snapshot).find(item=>item.root===(restoreRecoveryDraft.kind==="open"?restoreRecoveryDraft.funding?.root:restoreRecoveryDraft.kind==="settle"?restoreRecoveryDraft.receipt?.root:restoreRecoveryDraft.cash?.root));
    const baseValid=!readonly&&snapshot.account.id===account.id&&snapshot.account.currency===account.currency;
    let valid=false;
    if(restoreRecoveryDraft.kind==="open"){
      valid=baseValid&&(!restoreRecoveryDraft.funding||Boolean(current&&current.amount===restoreRecoveryDraft.funding.amount&&current.effective_ms===restoreRecoveryDraft.funding.effective_ms&&!rows.some(row=>row.terms.funding_cash_root===current.root)));
      if(valid){setFunding(restoreRecoveryDraft.funding?.root??"");setMaturity(restoreRecoveryDraft.maturity);setOpenEvidence(restoreRecoveryDraft.evidence);setOpenConfirmed(false);}
    }else if(restoreRecoveryDraft.kind==="settle"){
      const original=restoreRecoveryDraft.deposit;
      const row=rows.find(item=>item.terms.id===original?.id&&item.settlement===null);
      valid=baseValid&&(!original||Boolean(row&&depositSource(row)===original.source))&&
        (!restoreRecoveryDraft.receipt||Boolean(current&&current.amount===restoreRecoveryDraft.receipt.amount&&current.effective_ms===restoreRecoveryDraft.receipt.effective_ms&&!rows.some(item=>item.settlement?.receipt_cash_root===current.root)));
      if(valid){setDeposit(original?.id??"");setReceipt(restoreRecoveryDraft.receipt?.root??"");setKind(restoreRecoveryDraft.settlementKind);
        setInterest(restoreRecoveryDraft.interest);setTax(restoreRecoveryDraft.tax);setPenalty(restoreRecoveryDraft.penalty);setSettleEvidence(restoreRecoveryDraft.evidence);setSettleConfirmed(false);}
    }else{
      const original=restoreRecoveryDraft.deposit;
      const row=rows.find(item=>item.terms.id===original?.id&&item.settlement===null);
      valid=baseValid&&(!original||Boolean(row&&depositSource(row)===original.source&&restoreRecoveryDraft.cash&&
        current&&current.amount===restoreRecoveryDraft.cash.amount&&current.effective_ms===restoreRecoveryDraft.cash.effective_ms&&
        row.terms.funding_cash_root===current.root&&snapshot.reversible_cash_ids.includes(current.root)));
      if(valid){setFundingDeposit(original?.id??"");setCorrectedPrincipal(restoreRecoveryDraft.principal);
        setCorrectedOpened(restoreRecoveryDraft.opened);setCorrectedOrder(restoreRecoveryDraft.order);
        setCorrectionEvidence(restoreRecoveryDraft.evidence);setFundingConfirmed(false);}
    }
    onRecoveryDraftRestored?.(valid);
  },[restoreRecoveryDraft,snapshot,rows,readonly,account.id,account.currency,onRecoveryDraftRestored]);
  async function call(operation:Record<string,unknown>){
    if(busy)return;
    const previewOwner=fundingPreview?'term_deposit_funding':importPreview?'term_deposit_imported_funding':settledPreview?'term_deposit_settlement_correction':importSettledPreview?'term_deposit_imported_settlement_correction':null;
    if(previewOwner&&operation.action!=='term_deposit_read'&&operation.action!==previewOwner+'_confirm'&&operation.action!==previewOwner+'_cancel'){
      setError('请先完成或取消当前定存更正预览；确认结果未确定时请按原令牌核对回执。');
      return;
    }
    mutatingRequest.current=operation.action!=="term_deposit_read";
    if(mutatingRequest.current)onProtectionChange?.(true);
    setBusy(true);setError("");
    try{
      const validateResponse=(response:LedgerResponse)=>{
      const result=response as Response;
      // Confirmations must prove the original immutable correction before any
      // returned rows are applied or the protected preview can be released.
      const correction=operation.action==='term_deposit_funding_confirm'&&fundingPreview?{preview:fundingPreview,receipt:result.term_funding_confirmation,history:'funding_revisions' as const}:
        operation.action==='term_deposit_imported_funding_confirm'&&importPreview?{preview:importPreview,receipt:result.term_imported_funding_confirmation,history:'funding_revisions' as const}:
        operation.action==='term_deposit_settlement_correction_confirm'&&settledPreview?{preview:settledPreview,receipt:result.term_settlement_correction_confirmation,history:'settled_cash_corrections' as const}:
        operation.action==='term_deposit_imported_settlement_correction_confirm'&&importSettledPreview?{preview:importSettledPreview,receipt:result.term_imported_settlement_correction_confirmation,history:'settled_cash_corrections' as const}:null;
      if(correction)validateTermCorrectionReceipt(correction.preview,correction.receipt,result.term_deposits,result.snapshot,correction.history);
      };
      const result=await request(operation,validateResponse) as Response;
      validateResponse(result);
      if(operation.action==="term_deposit_read"&&reportedDraft.current){
        const draft=reportedDraft.current;
        const currentCash=activeCash(result.snapshot??null);
        const currentRows=result.term_deposits;
        const changed=draft.kind==="open"
          ?Boolean(draft.funding&&(!result.snapshot||!currentRows||!currentCash.some(item=>item.root===draft.funding?.root&&item.amount===draft.funding.amount&&item.effective_ms===draft.funding.effective_ms)||currentRows.some(row=>row.terms.funding_cash_root===draft.funding?.root)))
          :draft.kind==="settle"
          ?Boolean(draft.deposit&&(!currentRows||!currentRows.some(row=>row.terms.id===draft.deposit?.id&&row.settlement===null&&depositSource(row)===draft.deposit.source))||
            draft.receipt&&(!result.snapshot||!currentRows||!currentCash.some(item=>item.root===draft.receipt?.root&&item.amount===draft.receipt.amount&&item.effective_ms===draft.receipt.effective_ms)||currentRows.some(row=>row.settlement?.receipt_cash_root===draft.receipt?.root)))
          :Boolean(draft.deposit&&draft.cash&&(!result.snapshot||!currentRows||!currentRows.some(row=>row.terms.id===draft.deposit?.id&&row.settlement===null&&depositSource(row)===draft.deposit.source&&row.terms.funding_cash_root===draft.cash?.root)||
            !currentCash.some(item=>item.root===draft.cash?.root&&item.amount===draft.cash.amount&&item.effective_ms===draft.cash.effective_ms)||
            !result.snapshot.reversible_cash_ids.includes(draft.cash.root)));
        if(changed){setOpenConfirmed(false);setSettleConfirmed(false);setError("原定存或现金来源已变化；旧核对确认失效，请重新审阅当前账户与凭证。");}
      }
      if(result.term_deposits)setRows(result.term_deposits);if(result.snapshot)setSnapshot(result.snapshot);return result;
    }
    catch(reason){setError(String(reason));}finally{setBusy(false);}
  }
  useEffect(()=>{setRows([]);setSnapshot(null);setError("");setFunding("");setDeposit("");setRevisionDeposit("");setRevisionMaturity("");setRevisionEvidence("");setRevisionConfirmed(false);setAllocationDeposit("");setAllocationInterest("");setAllocationTax("");setAllocationPenalty("");setAllocationEvidence("");setAllocationConfirmed(false);setFundingDeposit("");setCorrectedPrincipal("");setCorrectedOpened("");setCorrectionEvidence("");setFundingPreview(null);setFundingConfirmed(false);setFundingAttempted(false);setImportedDeposit("");setImportFile("");setImportLine("");setImportOpened("");setImportMapping("");setImportEvidence("");setImportPreview(null);setImportConfirmed(false);setImportAttempted(false);setSettledDeposit("");setSettledPrincipal("");setSettledOpened("");setSettledClosed("");setSettledEvidence("");setSettledPreview(null);setSettledConfirmed(false);setSettledAttempted(false);setImportSettledDeposit("");setImportSettledPrincipal("");setImportSettledOpened("");setImportSettledClosed("");setImportSettledEvidence("");setImportSettledPreview(null);setImportSettledConfirmed(false);setImportSettledAttempted(false);setSettledFundingFile("");setSettledFundingLine("");setSettledFundingMapping("");setSettledReceiptFile("");setSettledReceiptLine("");setSettledReceiptMapping("");},[account.id]);
  useEffect(()=>{if(active!==false)void call({action:"term_deposit_read",account:account.id});},[active,account.id]);
  const candidates=activeCash(snapshot);
  const usedFunding=new Set(rows.map(row=>row.terms.funding_cash_root));
  const usedReceipts=new Set(rows.flatMap(row=>row.settlement?[row.settlement.receipt_cash_root]:[]));
  const fundingChoices=candidates.filter(item=>item.amount.startsWith("-")&&!usedFunding.has(item.root));
  const receiptChoices=candidates.filter(item=>!item.amount.startsWith("-")&&item.amount!=="0"&&!usedReceipts.has(item.root));
  const fundingCash=fundingChoices.find(item=>item.root===funding);
  const receiptCash=receiptChoices.find(item=>item.root===receipt);
  const selected=rows.find(row=>row.terms.id===deposit&&row.settlement===null);
  const selectedRevision=rows.find(row=>row.terms.id===revisionDeposit&&row.settlement===null);
  const selectedAllocation=rows.find(row=>row.terms.id===allocationDeposit&&row.settlement!==null);
  const selectedFunding=rows.find(row=>row.terms.id===fundingDeposit&&row.settlement===null);
  const fundingEligible=!!selectedFunding&&!!snapshot?.reversible_cash_ids.includes(selectedFunding.terms.funding_cash_root);
  const originalCorrection=reportedDraft.current;
  const fundingSourceMatches=originalCorrection?.kind!=="funding_correction"||!originalCorrection.deposit||Boolean(selectedFunding&&snapshot&&originalCorrection.cash&&
    depositSource(selectedFunding)===originalCorrection.deposit.source&&selectedFunding.terms.funding_cash_root===originalCorrection.cash.root&&
    activeCash(snapshot).some(item=>item.root===originalCorrection.cash?.root&&item.amount===originalCorrection.cash.amount&&item.effective_ms===originalCorrection.cash.effective_ms)&&
    snapshot.reversible_cash_ids.includes(originalCorrection.cash.root));
  const selectedImported=rows.find(row=>row.terms.id===importedDeposit&&row.settlement===null);
  const importedEligible=!!selectedImported&&!snapshot?.reversible_cash_ids.includes(selectedImported.terms.funding_cash_root);
  const selectedSettled=rows.find(row=>row.terms.id===settledDeposit&&row.settlement!==null);
  const settledEligible=!!selectedSettled?.settlement&&!!snapshot?.reversible_cash_ids.includes(selectedSettled.terms.funding_cash_root)&&!!snapshot?.reversible_cash_ids.includes(selectedSettled.settlement.receipt_cash_root);
  const selectedImportSettled=rows.find(row=>row.terms.id===importSettledDeposit&&row.settlement!==null);
  const importedSettledFunding=!!selectedImportSettled&&!snapshot?.reversible_cash_ids.includes(selectedImportSettled.terms.funding_cash_root);
  const importedSettledReceipt=!!selectedImportSettled?.settlement&&!snapshot?.reversible_cash_ids.includes(selectedImportSettled.settlement.receipt_cash_root);
  const importedSettledEligible=!!selectedImportSettled?.settlement&&(importedSettledFunding||importedSettledReceipt);
  const readyOpen=!!fundingCash&&!!maturity&&!!openEvidence.trim()&&openConfirmed;
  const readySettle=!!selected&&!!receiptCash&&!!settleEvidence.trim()&&settleConfirmed;
  const readyRevision=!!selectedRevision&&!!utcInputMillis(revisionMaturity)&&Number(utcInputMillis(revisionMaturity))!==Number(selectedRevision.terms.maturity_ms)&&!!revisionEvidence.trim()&&revisionConfirmed;
  const readyAllocation=!!selectedAllocation&&!!allocationInterest.trim()&&!!allocationTax.trim()&&!!allocationPenalty.trim()&&!!allocationEvidence.trim()&&allocationConfirmed&&!!selectedAllocation.settlement&&(
    allocationInterest.trim()!==selectedAllocation.settlement.interest||allocationTax.trim()!==selectedAllocation.settlement.tax||allocationPenalty.trim()!==selectedAllocation.settlement.penalty);
  async function recordOpen(){
    if(!fundingCash||!readyOpen)return;
    const date=utcInputMillis(maturity);
    if(!date){setError("请填写有效的 UTC 到期日期时间。");return;}
    const result=await call({action:"term_deposit_open",account:account.id,principal:fundingCash.amount.slice(1),opened_ms:Number(fundingCash.effective_ms),maturity_ms:Number(date),funding_cash_root:fundingCash.root,evidence:openEvidence.trim(),confirmed:true});
    if(result){setFunding("");setMaturity("");setOpenEvidence("");setOpenConfirmed(false);}
  }
  async function recordSettle(){
    if(!selected||!receiptCash||!readySettle)return;
    const result=await call({action:"term_deposit_settle",account:account.id,deposit_id:selected.terms.id,kind,settled_ms:Number(receiptCash.effective_ms),interest:interest.trim(),tax:tax.trim(),penalty:penalty.trim(),receipt_cash_root:receiptCash.root,evidence:settleEvidence.trim(),confirmed:true});
    if(result){setDeposit("");setReceipt("");setKind("matured");setInterest("0");setTax("0");setPenalty("0");setSettleEvidence("");setSettleConfirmed(false);}
  }
  async function recordMaturityRevision(){
    if(!selectedRevision||!readyRevision)return;
    const date=utcInputMillis(revisionMaturity);
    if(!date){setError("请填写有效的 UTC 修订到期日期时间。");return;}
    const history=selectedRevision.maturity_revisions??[];
    const result=await call({action:"term_deposit_revise_maturity",account:account.id,deposit_id:selectedRevision.terms.id,expected_revision:history.at(-1)?.id??selectedRevision.terms.id,maturity_ms:Number(date),evidence:revisionEvidence.trim(),confirmed:true});
    if(result){setRevisionDeposit("");setRevisionMaturity("");setRevisionEvidence("");setRevisionConfirmed(false);}
  }
  async function recordAllocationRevision(){
    if(!selectedAllocation?.settlement||!readyAllocation)return;
    const history=selectedAllocation.settlement_revisions??[];
    const result=await call({action:"term_deposit_revise_allocation",account:account.id,deposit_id:selectedAllocation.terms.id,
      expected_revision:history.at(-1)?.id??selectedAllocation.settlement.id,interest:allocationInterest.trim(),tax:allocationTax.trim(),penalty:allocationPenalty.trim(),evidence:allocationEvidence.trim(),confirmed:true});
    if(result){setAllocationDeposit("");setAllocationInterest("");setAllocationTax("");setAllocationPenalty("");setAllocationEvidence("");setAllocationConfirmed(false);}
  }
  async function previewFundingCorrection(){
    if(!selectedFunding||!fundingEligible||!fundingSourceMatches||!correctedPrincipal.trim()||!correctionEvidence.trim())return;
    const opened=utcInputMillis(correctedOpened);
    const order=Number(correctedOrder);
    if(!opened||!Number.isSafeInteger(order)||order<1){setError("请核对新的 UTC 开户时点和现金排序。");return;}
    const result=await call({action:"term_deposit_funding_preview",draft:{account:account.id,deposit_id:selectedFunding.terms.id,
      expected_revision:selectedFunding.funding_revisions?.at(-1)?.id??selectedFunding.terms.id,
      principal:correctedPrincipal.trim(),opened_ms:Number(opened),order,evidence:correctionEvidence.trim()}});
    if(result?.term_funding_preview){setFundingPreview(result.term_funding_preview);setFundingConfirmed(false);setFundingAttempted(false);}
    else if(result)setError("纠错预览未返回，未写入。请重新读取定存后再试。");
  }
  async function confirmFundingCorrection(){
    if(!fundingPreview||!fundingConfirmed)return;
    setFundingAttempted(true);
    const result=await call({action:"term_deposit_funding_confirm",token:fundingPreview.token});
    if(result?.term_funding_confirmation){setFundingPreview(null);setFundingDeposit("");setCorrectedPrincipal("");setCorrectedOpened("");setCorrectionEvidence("");setFundingConfirmed(false);setFundingAttempted(false);}
    else if(result)setError("确认回执未返回；保留同一令牌，请用下方按钮核对，勿重新录入。");
  }
  async function cancelFundingCorrection(){
    if(!fundingPreview)return;
    const result=await call({action:"term_deposit_funding_cancel",token:fundingPreview.token});
    if(result){setFundingPreview(null);setFundingConfirmed(false);setFundingAttempted(false);}
  }
  async function previewImportedFunding(){
    if(!selectedImported||!importedEligible||!importFile.trim()||!importEvidence.trim()||!importMapping.trim())return;
    const opened=utcInputMillis(importOpened),line=Number(importLine),offset=Number(importOffset);
    if(!opened||!Number.isSafeInteger(line)||line<1||!Number.isSafeInteger(offset)||offset< -840||offset>840){setError("请核对替代原文行、UTC 时点与来源时区偏移。");return;}
    const result=await call({action:"term_deposit_imported_funding_preview",draft:{account:account.id,deposit_id:selectedImported.terms.id,
      expected_revision:selectedImported.funding_revisions?.at(-1)?.id??selectedImported.terms.id,
      file_id:importFile.trim(),source_line:line,effective_ms:Number(opened),offset_minutes:offset,
      mapping_evidence:importMapping.trim(),evidence:importEvidence.trim()}});
    if(result?.term_imported_funding_preview){setImportPreview(result.term_imported_funding_preview);setImportConfirmed(false);setImportAttempted(false);}
    else if(result)setError("替代来源预览缺失；未写入，请重新核对归档行。");
  }
  async function confirmImportedFunding(){
    if(!importPreview||!importConfirmed)return;
    setImportAttempted(true);
    const result=await call({action:"term_deposit_imported_funding_confirm",token:importPreview.token});
    if(result?.term_imported_funding_confirmation){setImportPreview(null);setImportedDeposit("");setImportFile("");setImportLine("");setImportOpened("");setImportMapping("");setImportEvidence("");setImportConfirmed(false);setImportAttempted(false);}
    else if(result)setError("确认回执未返回；保留同一令牌核对，勿重新提交另一来源行。");
  }
  async function cancelImportedFunding(){
    if(!importPreview)return;
    const result=await call({action:"term_deposit_imported_funding_cancel",token:importPreview.token});
    if(result){setImportPreview(null);setImportConfirmed(false);setImportAttempted(false);}
  }
  async function previewImportedSettlement(){
    if(!selectedImportSettled?.settlement||!importedSettledEligible||!importSettledEvidence.trim())return;
    const opened=utcInputMillis(importSettledOpened),closed=utcInputMillis(importSettledClosed);
    const fundingOrder=Number(importSettledFundingOrder),receiptOrder=Number(importSettledReceiptOrder);
    if(!opened||!closed||![fundingOrder,receiptOrder].every(value=>Number.isSafeInteger(value)&&value>0)){
      setError("请核对两端 UTC 时点和现金排序。");return;
    }
    const source=(needed:boolean,file:string,line:string,offset:string,mapping:string,effectiveMs:number)=>{
      if(!needed)return null;
      const sourceLine=Number(line),minutes=Number(offset);
      if(!file.trim()||!mapping.trim()||!Number.isSafeInteger(sourceLine)||sourceLine<1||!Number.isSafeInteger(minutes)||minutes< -840||minutes>840)throw new Error("请填写导入端的归档文件、原文行、偏移与映射依据。");
      return {file_id:file.trim(),source_line:sourceLine,effective_ms:effectiveMs,offset_minutes:minutes,mapping_evidence:mapping.trim()};
    };
    let fundingSource,receiptSource;
    try{
      fundingSource=source(importedSettledFunding,settledFundingFile,settledFundingLine,settledFundingOffset,settledFundingMapping,Number(opened));
      receiptSource=source(importedSettledReceipt,settledReceiptFile,settledReceiptLine,settledReceiptOffset,settledReceiptMapping,Number(closed));
    }catch(reason){setError(String(reason));return;}
    const result=await call({action:"term_deposit_imported_settlement_correction_preview",draft:{base:{
      account:account.id,deposit_id:selectedImportSettled.terms.id,
      expected_funding_revision:selectedImportSettled.funding_revisions?.at(-1)?.id??selectedImportSettled.terms.id,
      expected_settlement_revision:selectedImportSettled.settled_cash_corrections?.at(-1)?.id??selectedImportSettled.settlement.id,
      principal:importSettledPrincipal.trim(),opened_ms:Number(opened),settled_ms:Number(closed),
      funding_order:fundingOrder,receipt_order:receiptOrder,evidence:importSettledEvidence.trim(),
    },funding_source:fundingSource,receipt_source:receiptSource}});
    if(result?.term_imported_settlement_correction_preview){setImportSettledPreview(result.term_imported_settlement_correction_preview);setImportSettledConfirmed(false);setImportSettledAttempted(false);}
    else if(result)setError("两端导入来源预览缺失；尚未写入。");
  }
  async function confirmImportedSettlement(){
    if(!importSettledPreview||!importSettledConfirmed)return;
    setImportSettledAttempted(true);
    const result=await call({action:"term_deposit_imported_settlement_correction_confirm",token:importSettledPreview.token});
    if(result?.term_imported_settlement_correction_confirmation){setImportSettledPreview(null);setImportSettledDeposit("");setImportSettledConfirmed(false);setImportSettledAttempted(false);}
    else if(result)setError("确认回执未返回；保留本次令牌核对，勿建立另一笔现金。");
  }
  async function cancelImportedSettlement(){
    if(!importSettledPreview||importSettledAttempted)return;
    const result=await call({action:"term_deposit_imported_settlement_correction_cancel",token:importSettledPreview.token});
    if(result){setImportSettledPreview(null);setImportSettledConfirmed(false);setImportSettledAttempted(false);}
  }
  async function previewSettledCorrection(){
    if(!selectedSettled?.settlement||!settledEligible||!settledEvidence.trim())return;
    const opened=utcInputMillis(settledOpened),closed=utcInputMillis(settledClosed);
    const fundingOrder=Number(settledFundingOrder),receiptOrder=Number(settledReceiptOrder);
    if(!opened||!closed||!Number.isSafeInteger(fundingOrder)||fundingOrder<1||!Number.isSafeInteger(receiptOrder)||receiptOrder<1){setError("请核对两端 UTC 时点和现金排序。");return;}
    const result=await call({action:"term_deposit_settlement_correction_preview",draft:{account:account.id,deposit_id:selectedSettled.terms.id,
      expected_funding_revision:selectedSettled.funding_revisions?.at(-1)?.id??selectedSettled.terms.id,
      expected_settlement_revision:selectedSettled.settled_cash_corrections?.at(-1)?.id??selectedSettled.settlement.id,
      principal:settledPrincipal.trim(),opened_ms:Number(opened),settled_ms:Number(closed),funding_order:fundingOrder,receipt_order:receiptOrder,evidence:settledEvidence.trim()}});
    if(result?.term_settlement_correction_preview){setSettledPreview(result.term_settlement_correction_preview);setSettledConfirmed(false);setSettledAttempted(false);}
    else if(result)setError("纠错预览未返回；尚未写入，请重新读取后再试。");
  }
  async function confirmSettledCorrection(){
    if(!settledPreview||!settledConfirmed)return;
    setSettledAttempted(true);
    const result=await call({action:"term_deposit_settlement_correction_confirm",token:settledPreview.token});
    if(result?.term_settlement_correction_confirmation){setSettledPreview(null);setSettledDeposit("");setSettledPrincipal("");setSettledOpened("");setSettledClosed("");setSettledEvidence("");setSettledConfirmed(false);setSettledAttempted(false);}
    else if(result)setError("确认回执未返回；请保留同一令牌核对，勿重新录入。");
  }
  async function cancelSettledCorrection(){
    if(!settledPreview)return;
    const result=await call({action:"term_deposit_settlement_correction_cancel",token:settledPreview.token});
    if(result){setSettledPreview(null);setSettledConfirmed(false);setSettledAttempted(false);}
  }
  return <section aria-label="定期存款" className="ledger-section term-deposit-workspace workspace-form-layout">
    <h2>定期存款</h2><p className="hint">本金独立于活期现金；只用已确认现金支出开户、已确认入账结清。到期不等于已到账，预计利息不计入实际收益。</p>
    <WorkspaceFormActions><button type="button" className="secondary" disabled={busy} onClick={()=>void call({action:"term_deposit_read",account:account.id})}>刷新存款与现金</button></WorkspaceFormActions>
{target?.accountId===account.id&&<p role="status">{rows.some(row=>row.terms.id===target.id)?`提醒已定位原定存 ${target.id}；请核对当前到账现金与凭证，未确认前不登记结清。`:`正在读取或未在当前账户找到原定存 ${target.id}；请刷新后核对，不使用其他存款代替。`}</p>}
    {rows.length===0?<p>当前账户尚无定期存款。</p>:<div className="ledger-metrics">{[...rows].sort((a,b)=>Number(b.terms.id===target?.id)-Number(a.terms.id===target?.id)).map(row=><DepositReconciliationCard key={row.terms.id} row={row} currency={account.currency} targeted={target?.accountId===account.id&&row.terms.id===target.id}/>)}</div>}
    {!readonly&&<details><summary>登记定期存款</summary><fieldset disabled={busy}><WorkspaceFormSection title="从已确认现金支出建立本金">
      <label>已有现金支出<select aria-label="已有现金支出" value={funding} onChange={event=>{setFunding(event.target.value);setOpenConfirmed(false)}}><option value="">请选择</option>{fundingChoices.map(item=><option key={item.root} value={item.root}>{item.amount} {account.currency} · {time(item.effective_ms)}</option>)}</select></label>
      <label>合同到期日（UTC 日期时间）<WorkspaceDateTimeField type="datetime-local" aria-label="合同到期日（UTC 日期时间）" value={maturity} onChange={event=>{setMaturity(event.target.value);setOpenConfirmed(false)}}/></label>
      <label>存款凭证或来源依据<input value={openEvidence} onChange={event=>{setOpenEvidence(event.target.value);setOpenConfirmed(false)}}/></label>
      <label className="review-check"><input type="checkbox" checked={openConfirmed} onChange={event=>setOpenConfirmed(event.target.checked)}/>我已核对本金 {fundingCash?.amount.slice(1)??"—"} {account.currency}、支出时点、合同到期日及凭证；确认登记后不能直接覆盖原记录。</label>
      <WorkspaceFormActions><button type="button" disabled={!readyOpen} onClick={()=>void recordOpen()}>确认登记</button></WorkspaceFormActions>
</WorkspaceFormSection></fieldset></details>}
    {!readonly&&rows.some(row=>row.settlement===null)&&<details aria-label="更正定存开户本金与人工现金"><summary>更正开户本金与人工现金</summary>
      <p className="hint">仅支持未结清且由本账本人工现金支出开户的定存。一次确认同时冲销旧现金、登记替代现金并追加定存版本；已结清或导入现金凭证须走其他专门纠错流程。</p>
      <fieldset disabled={busy||!!fundingPreview}><WorkspaceFormSection title="核对原值并填写替代值">
        <label>待更正存款<select aria-label="待更正定存" value={fundingDeposit} onChange={event=>{const row=rows.find(item=>item.terms.id===event.target.value);setFundingDeposit(event.target.value);setCorrectedPrincipal(row?.terms.principal??"");setCorrectedOpened(row?new Date(Number(row.terms.opened_ms)).toISOString().slice(0,16):"");setCorrectionEvidence("")}}><option value="">请选择</option>{rows.filter(row=>row.settlement===null).map(row=><option key={row.terms.id} value={row.terms.id}>{row.terms.principal} {account.currency} · 开户 {time(row.terms.opened_ms)} · {row.terms.id}</option>)}</select></label>
        {selectedFunding&&<p>原本金 {selectedFunding.terms.principal} {account.currency} · 原 UTC 开户 {time(selectedFunding.terms.opened_ms)} · 原现金支出 {selectedFunding.funding_cash.amount} {account.currency} · 现金根 {selectedFunding.terms.funding_cash_root}</p>}
        {selectedFunding&&!fundingEligible&&<p role="status">此开户现金根不是当前可冲正的人工现金记录，不能在此更正。</p>}
        <label>替代本金 · {account.currency}<input aria-label="更正后本金" inputMode="decimal" value={correctedPrincipal} onChange={event=>setCorrectedPrincipal(event.target.value)}/></label>
        <label>替代 UTC 开户日期时间<WorkspaceDateTimeField aria-label="更正后 UTC 开户时间" type="datetime-local" value={correctedOpened} onChange={event=>setCorrectedOpened(event.target.value)}/></label>
        <label>同一现金账本排序<input aria-label="替代现金排序" type="number" min="1" value={correctedOrder} onChange={event=>setCorrectedOrder(event.target.value)}/></label>
        <label>银行凭证与纠错依据<input aria-label="开户纠错依据" value={correctionEvidence} onChange={event=>setCorrectionEvidence(event.target.value)}/></label>
        {!fundingSourceMatches&&<p role="status">原定存或现金来源已变化；旧草稿不可预览，请重新选择当前来源。</p>}
        <WorkspaceFormActions><button type="button" disabled={!fundingEligible||!fundingSourceMatches||!correctedPrincipal.trim()||!correctedOpened||!correctionEvidence.trim()} onClick={()=>void previewFundingCorrection()}>预览开户与现金更正</button></WorkspaceFormActions>
</WorkspaceFormSection></fieldset>
      {fundingPreview&&<section className="term-deposit-comparison" aria-label="开户与现金更正预览"><h3>一次确认预览 · 尚未写入</h3><DepositCorrectionComparison preview={fundingPreview} currency={account.currency}/><details><summary>核对完整原值、新值与来源</summary>
        <p>原本金 {fundingPreview.before.terms.principal} → 新本金 {fundingPreview.after.terms.principal} {account.currency}</p>
        <p>原开户 {time(fundingPreview.before.terms.opened_ms)} → 新开户 {time(fundingPreview.after.terms.opened_ms)}</p>
        <p>原现金根 {fundingPreview.before.terms.funding_cash_root} 将冲销；替代现金根 {fundingPreview.after.terms.funding_cash_root} · 新支出 {fundingPreview.after.funding_cash.amount} {account.currency}</p>
        <p>账户现金 {fundingPreview.cash_before.view.cash} → {fundingPreview.cash_after.view.cash} {account.currency}；定存本金与现金总额须结合其他来源核对。</p>
        <p>纠错依据：{correctionEvidence.trim()}</p>
        </details><label className="review-check"><input type="checkbox" aria-label="本人确认开户现金更正" checked={fundingConfirmed} disabled={busy} onChange={event=>setFundingConfirmed(event.target.checked)}/>我已核对原/新本金、UTC 时点、现金冲销与替代凭证，确认一次追加不可变纠错。</label>
        <WorkspaceFormActions><button type="button" disabled={busy||!fundingConfirmed} onClick={()=>void confirmFundingCorrection()}>{fundingAttempted?"按同一令牌核对确认回执":"确认开户与现金更正"}</button>
        <button type="button" disabled={busy||fundingAttempted} onClick={()=>void cancelFundingCorrection()}>取消本次预览</button></WorkspaceFormActions>
{fundingAttempted&&<p role="status">确认结果尚待精确回执核对。请保留本次预览，不要再次建立新的现金记录。</p>}
      </section>}
    </details>}
    {!readonly&&rows.some(row=>row.settlement===null)&&<details aria-label="更正定存导入现金开户来源"><summary>更正导入现金开户来源</summary>
      <p className="hint">仅限未结清、由 IBKR 活动报表已确认存取款明细开户的定存。先在来源文件归档并核对另一条实际支出明细；原文行金额决定新本金。一次确认冲销旧导入根、确认替代行并追加定存版本。已结清或无独立替代行时不可提交。</p>
      <fieldset disabled={busy||!!importPreview}><WorkspaceFormSection title="核对旧根与替代归档明细">
        <label>待更正导入定存<select aria-label="待更正导入定存" value={importedDeposit} onChange={event=>{setImportedDeposit(event.target.value);setImportPreview(null);setImportConfirmed(false)}}><option value="">请选择</option>{rows.filter(row=>row.settlement===null).map(row=><option key={row.terms.id} value={row.terms.id}>{row.terms.principal} {account.currency} · 开户 {time(row.terms.opened_ms)}</option>)}</select></label>
        {selectedImported&&<p>当前本金 {selectedImported.terms.principal} {account.currency} · 旧现金根 {selectedImported.terms.funding_cash_root} · UTC 开户 {time(selectedImported.terms.opened_ms)}</p>}
        {selectedImported&&!importedEligible&&<p role="status">该根属于人工现金入口，请使用上方人工现金纠错。</p>}
        <label>替代归档文件 ID<input aria-label="替代活动报表文件 ID" value={importFile} onChange={event=>setImportFile(event.target.value)}/></label>
        <label>替代原文行号<input aria-label="替代活动报表原文行号" type="number" min="1" value={importLine} onChange={event=>setImportLine(event.target.value)}/></label>
        <label>替代现金实际 UTC 时点<WorkspaceDateTimeField aria-label="替代导入现金 UTC 时点" type="datetime-local" step="0.001" value={importOpened} onChange={event=>setImportOpened(event.target.value)}/></label>
        <label>来源当地 UTC 偏移（分钟）<input aria-label="替代来源 UTC 偏移" type="number" min="-840" max="840" value={importOffset} onChange={event=>setImportOffset(event.target.value)}/></label>
        <label>来源账户与本地账户映射依据<input aria-label="替代来源账户映射依据" value={importMapping} onChange={event=>setImportMapping(event.target.value)}/></label>
        <label>纠错凭证和旧行问题说明<input aria-label="导入开户纠错依据" value={importEvidence} onChange={event=>setImportEvidence(event.target.value)}/></label>
        <WorkspaceFormActions><button type="button" disabled={!importedEligible||!importFile.trim()||!importLine||!importOpened||!importMapping.trim()||!importEvidence.trim()} onClick={()=>void previewImportedFunding()}>预览导入来源与定存更正</button></WorkspaceFormActions>
</WorkspaceFormSection></fieldset>
      {importPreview&&<section className="term-deposit-comparison" aria-label="导入现金开户来源纠错预览"><h3>一次确认预览 · 尚未写入</h3><DepositCorrectionComparison preview={importPreview} currency={account.currency}/><details><summary>核对完整原值、新值与来源</summary>
        <p>原本金 {importPreview.before.terms.principal} → 替代原文行本金 {importPreview.after.terms.principal} {account.currency}；原开户 {time(importPreview.before.terms.opened_ms)} → {time(importPreview.after.terms.opened_ms)}</p>
        <p>旧导入根 {importPreview.before.terms.funding_cash_root} 将冲销；新根 {importPreview.after.terms.funding_cash_root}。账户现金 {importPreview.cash_before.view.cash} → {importPreview.cash_after.view.cash} {account.currency}。</p>
        <p>原来源 {importPreview.original_source.file_id} · SHA-256 {importPreview.original_source.raw_sha256} · 原文行 {importPreview.original_source.source_line} · 来源账户 {importPreview.original_source.source_account} · 结算日 {importPreview.original_source.settlement_date} · 金额 {importPreview.original_source.amount} {importPreview.original_source.currency}。</p>
        <p>替代原件 {importPreview.source.file_id} · SHA-256 {importPreview.source.raw_sha256} · 原文行 {importPreview.source.source_line} · 来源账户 {importPreview.source.source_account} · 结算日 {importPreview.source.settlement_date} · 金额 {importPreview.source.amount} {importPreview.source.currency}。</p>
        <p>纠错依据：{importEvidence.trim()}。原导入行与旧冻结保留供审计。</p>
        </details><label className="review-check"><input type="checkbox" aria-label="本人确认导入来源更正" checked={importConfirmed} disabled={busy} onChange={event=>setImportConfirmed(event.target.checked)}/>我已核对旧回执、替代原文行、账户映射、金额与 UTC 时点；确认追加不可变事实。</label>
        <WorkspaceFormActions><button type="button" disabled={busy||!importConfirmed} onClick={()=>void confirmImportedFunding()}>{importAttempted?"按同一令牌核对导入纠错回执":"确认导入来源与定存更正"}</button>
        <button type="button" disabled={busy||importAttempted} onClick={()=>void cancelImportedFunding()}>取消导入纠错预览</button></WorkspaceFormActions>
{importAttempted&&<p role="status">确认结果仍待精确回执核对；请保留本次令牌，勿重复选另一来源行。</p>}
      </section>}
    </details>}
    {!readonly&&rows.some(row=>row.settlement!==null)&&<details aria-label="更正已结清定存导入现金来源"><summary>更正已结清定存的导入现金来源</summary>
      <p className="hint">仅限已结清且至少一端为 IBKR 活动报表导入现金。导入端须提供另一条未入账的归档原文行；人工端按原账本规则登记替代现金。一次确认同时冲销两端旧根、写入两端新根和定存修订。</p>
      <fieldset disabled={busy||!!importSettledPreview}><WorkspaceFormSection title="核对两端来源与替代事实">
        <label>待更正已结清定存<select aria-label="待更正含导入根定存" value={importSettledDeposit} onChange={event=>{const row=rows.find(item=>item.terms.id===event.target.value);setImportSettledDeposit(event.target.value);setImportSettledPrincipal(row?.terms.principal??"");setImportSettledOpened(row?new Date(Number(row.terms.opened_ms)).toISOString().slice(0,23):"");setImportSettledClosed(row?.settlement?new Date(Number(row.settlement.settled_ms)).toISOString().slice(0,23):"");setImportSettledEvidence("");setImportSettledConfirmed(false);setImportSettledAttempted(false);setSettledFundingFile("");setSettledFundingLine("");setSettledFundingMapping("");setSettledReceiptFile("");setSettledReceiptLine("");setSettledReceiptMapping("")}}><option value="">请选择</option>{rows.filter(row=>row.settlement!==null).map(row=><option key={row.terms.id} value={row.terms.id}>{row.terms.principal} {account.currency} · 结清 {time(row.settlement!.settled_ms)}</option>)}</select></label>
        {selectedImportSettled?.settlement&&<p>开户根 {selectedImportSettled.terms.funding_cash_root} · {importedSettledFunding?"待核对导入原文":"人工现金"}；到账根 {selectedImportSettled.settlement.receipt_cash_root} · {importedSettledReceipt?"待核对导入原文":"人工现金"}。本金 {selectedImportSettled.terms.principal}，到账 {selectedImportSettled.receipt_cash?.amount} {account.currency}。</p>}
        {selectedImportSettled&&!importedSettledEligible&&<p role="status">两端均为人工现金，请使用下方人工两端纠错入口。</p>}
        <label>替代本金 · {account.currency}<input aria-label="含导入根更正本金" inputMode="decimal" value={importSettledPrincipal} onChange={event=>setImportSettledPrincipal(event.target.value)}/></label>
        <label>替代 UTC 开户时点<WorkspaceDateTimeField aria-label="含导入根更正开户时间" type="datetime-local" step="0.001" value={importSettledOpened} onChange={event=>setImportSettledOpened(event.target.value)}/></label>
        <label>替代 UTC 结清时点<WorkspaceDateTimeField aria-label="含导入根更正结清时间" type="datetime-local" step="0.001" value={importSettledClosed} onChange={event=>setImportSettledClosed(event.target.value)}/></label>
        <label>替代开户现金排序<input aria-label="含导入根开户排序" type="number" min="1" value={importSettledFundingOrder} onChange={event=>setImportSettledFundingOrder(event.target.value)}/></label>
        <label>替代到账现金排序<input aria-label="含导入根到账排序" type="number" min="1" value={importSettledReceiptOrder} onChange={event=>setImportSettledReceiptOrder(event.target.value)}/></label>
        {importedSettledFunding&&<div><h4>开户支出替代原文行</h4><label>归档文件 ID<input aria-label="已结清替代开户文件 ID" value={settledFundingFile} onChange={event=>setSettledFundingFile(event.target.value)}/></label><label>原文行号<input aria-label="已结清替代开户原文行" type="number" min="1" value={settledFundingLine} onChange={event=>setSettledFundingLine(event.target.value)}/></label><label>来源 UTC 偏移（分钟）<input aria-label="已结清替代开户偏移" type="number" value={settledFundingOffset} onChange={event=>setSettledFundingOffset(event.target.value)}/></label><label>来源账户映射依据<input aria-label="已结清替代开户映射依据" value={settledFundingMapping} onChange={event=>setSettledFundingMapping(event.target.value)}/></label></div>}
        {importedSettledReceipt&&<div><h4>结清到账替代原文行</h4><label>归档文件 ID<input aria-label="已结清替代到账文件 ID" value={settledReceiptFile} onChange={event=>setSettledReceiptFile(event.target.value)}/></label><label>原文行号<input aria-label="已结清替代到账原文行" type="number" min="1" value={settledReceiptLine} onChange={event=>setSettledReceiptLine(event.target.value)}/></label><label>来源 UTC 偏移（分钟）<input aria-label="已结清替代到账偏移" type="number" value={settledReceiptOffset} onChange={event=>setSettledReceiptOffset(event.target.value)}/></label><label>来源账户映射依据<input aria-label="已结清替代到账映射依据" value={settledReceiptMapping} onChange={event=>setSettledReceiptMapping(event.target.value)}/></label></div>}
        <label>原始凭证与两端纠错依据<input aria-label="已结清导入纠错依据" value={importSettledEvidence} onChange={event=>setImportSettledEvidence(event.target.value)}/></label>
        <WorkspaceFormActions><button type="button" disabled={!importedSettledEligible||!importSettledPrincipal.trim()||!importSettledOpened||!importSettledClosed||!importSettledEvidence.trim()} onClick={()=>void previewImportedSettlement()}>预览已结清导入来源两端更正</button></WorkspaceFormActions>
</WorkspaceFormSection></fieldset>
      {importSettledPreview&&<section className="term-deposit-comparison" aria-label="已结清导入来源两端纠错预览"><h3>一次确认预览 · 尚未写入</h3><DepositCorrectionComparison preview={importSettledPreview} currency={account.currency}/><details><summary>核对完整原值、新值与来源</summary>
        <p>本金 {importSettledPreview.before.terms.principal} → {importSettledPreview.after.terms.principal} {account.currency}；开户 {time(importSettledPreview.before.terms.opened_ms)} → {time(importSettledPreview.after.terms.opened_ms)}；结清 {time(importSettledPreview.before.settlement!.settled_ms)} → {time(importSettledPreview.after.settlement!.settled_ms)}</p>
        <p>开户支出 {importSettledPreview.before.funding_cash.amount} → {importSettledPreview.after.funding_cash.amount}；到账 {importSettledPreview.before.receipt_cash?.amount} → {importSettledPreview.after.receipt_cash?.amount} {account.currency}；现金 {importSettledPreview.cash_before.view.cash} → {importSettledPreview.cash_after.view.cash}。</p>
        {([['开户旧根',importSettledPreview.original_funding_source],['开户替代',importSettledPreview.funding_source],['到账旧根',importSettledPreview.original_receipt_source],['到账替代',importSettledPreview.receipt_source]] as const).map(([label,source])=>source?<p key={label}>{label} · 文件 {source.file_id} · SHA-256 {source.raw_sha256} · 原文行 {source.source_line} · 来源账户 {source.source_account} · 结算日 {source.settlement_date} · {source.amount} {source.currency}</p>:<p key={label}>{label} · 人工现金账本事实</p>)}
        <p>原结清类型、利息、税和扣费保持不变；纠错依据：{importSettledEvidence.trim()}。</p>
        </details><label className="review-check"><input type="checkbox" aria-label="本人确认已结清导入来源两端更正" checked={importSettledConfirmed} disabled={busy} onChange={event=>setImportSettledConfirmed(event.target.checked)}/>我已核对两端旧根、替代原文行/人工凭证、净到账和 UTC 时点；确认一次追加不可变事实。</label>
        <WorkspaceFormActions><button type="button" disabled={busy||!importSettledConfirmed} onClick={()=>void confirmImportedSettlement()}>{importSettledAttempted?"按同一令牌核对已结清导入纠错回执":"确认已结清导入来源更正"}</button>
        <button type="button" disabled={busy||importSettledAttempted} onClick={()=>void cancelImportedSettlement()}>取消本次预览</button></WorkspaceFormActions>
{importSettledAttempted&&<p role="status">确认结果尚待精确回执核对；请保留同一令牌，勿重新选择替代来源行。</p>}
      </section>}
    </details>}
    {!readonly&&rows.some(row=>row.settlement!==null)&&<details aria-label="更正已结清定存两端人工现金"><summary>更正已结清定存本金与两端人工现金</summary>
      <p className="hint">仅限开户支出与结清到账均来自本账本人工现金的已结清定存。利息、税、扣费、结清类型和合同到期日保持不变；替代到账金额由账本计算。</p>
      <fieldset disabled={busy||!!settledPreview}><WorkspaceFormSection title="选择原记录并填写原始银行凭证">
        <label>已结清定存<select aria-label="待更正已结清定存" value={settledDeposit} onChange={event=>{const row=rows.find(item=>item.terms.id===event.target.value);setSettledDeposit(event.target.value);setSettledPrincipal(row?.terms.principal??"");setSettledOpened(row?new Date(Number(row.terms.opened_ms)).toISOString().slice(0,16):"");setSettledClosed(row?.settlement?new Date(Number(row.settlement.settled_ms)).toISOString().slice(0,16):"");setSettledEvidence("")}}><option value="">请选择</option>{rows.filter(row=>row.settlement!==null).map(row=><option key={row.terms.id} value={row.terms.id}>{row.terms.principal} {account.currency} · 结清 {time(row.settlement!.settled_ms)}</option>)}</select></label>
        {selectedSettled?.settlement&&<p>原本金 {selectedSettled.terms.principal} {account.currency} · 开户 {time(selectedSettled.terms.opened_ms)} · 结清 {time(selectedSettled.settlement.settled_ms)} · 开户现金根 {selectedSettled.terms.funding_cash_root} · 到账现金根 {selectedSettled.settlement.receipt_cash_root}</p>}
        {selectedSettled&&!settledEligible&&<p role="status">两端现金根须都是当前有效的人工记录；导入来源不能在此更正。</p>}
        <label>替代本金 · {account.currency}<input aria-label="已结清更正后本金" inputMode="decimal" value={settledPrincipal} onChange={event=>setSettledPrincipal(event.target.value)}/></label>
        <label>替代 UTC 开户时间<WorkspaceDateTimeField aria-label="已结清更正后开户时间" type="datetime-local" value={settledOpened} onChange={event=>setSettledOpened(event.target.value)}/></label>
        <label>替代开户现金排序<input aria-label="替代开户现金排序" type="number" min="1" value={settledFundingOrder} onChange={event=>setSettledFundingOrder(event.target.value)}/></label>
        <label>替代 UTC 结清时间<WorkspaceDateTimeField aria-label="已结清更正后结清时间" type="datetime-local" value={settledClosed} onChange={event=>setSettledClosed(event.target.value)}/></label>
        <label>替代到账现金排序<input aria-label="替代到账现金排序" type="number" min="1" value={settledReceiptOrder} onChange={event=>setSettledReceiptOrder(event.target.value)}/></label>
        <label>原始银行凭证与纠错说明<input aria-label="已结清纠错原始凭证" value={settledEvidence} onChange={event=>setSettledEvidence(event.target.value)}/></label>
        <WorkspaceFormActions><button type="button" disabled={!settledEligible||!settledPrincipal.trim()||!settledOpened||!settledClosed||!settledEvidence.trim()} onClick={()=>void previewSettledCorrection()}>预览两端现金与定存更正</button></WorkspaceFormActions>
</WorkspaceFormSection></fieldset>
      {settledPreview&&<section className="term-deposit-comparison" aria-label="已结清两端纠错预览"><h3>一次确认预览 · 尚未写入</h3><DepositCorrectionComparison preview={settledPreview} currency={account.currency}/><details><summary>核对完整原值、新值与来源</summary>
        <p>本金 {settledPreview.before.terms.principal} → {settledPreview.after.terms.principal} {account.currency}；开户 {time(settledPreview.before.terms.opened_ms)} → {time(settledPreview.after.terms.opened_ms)}；结清 {time(settledPreview.before.settlement!.settled_ms)} → {time(settledPreview.after.settlement!.settled_ms)}</p>
        <p>开户支出 {settledPreview.before.funding_cash.amount} → {settledPreview.after.funding_cash.amount} {account.currency}；旧根 {settledPreview.before.funding_cash.id}，新根 {settledPreview.after.funding_cash.id}</p>
        <p>结清到账 {settledPreview.before.receipt_cash?.amount} → {settledPreview.after.receipt_cash?.amount} {account.currency}；旧根 {settledPreview.before.receipt_cash?.id}，新根 {settledPreview.after.receipt_cash?.id}</p>
        <p>账户现金 {settledPreview.cash_before.view.cash} → {settledPreview.cash_after.view.cash} {account.currency}；原始凭证：{settledEvidence.trim()}</p>
        </details><label className="review-check"><input type="checkbox" aria-label="本人确认两端现金更正" checked={settledConfirmed} disabled={busy} onChange={event=>setSettledConfirmed(event.target.checked)}/>我已核对两端原值、新值、UTC 时点、现金根与凭证；确认后追加不可变事实，不能直接覆盖。</label>
        <WorkspaceFormActions><button type="button" disabled={busy||!settledConfirmed} onClick={()=>void confirmSettledCorrection()}>{settledAttempted?"按同一令牌核对确认回执":"确认两端现金与定存更正"}</button>
        <button type="button" disabled={busy||settledAttempted} onClick={()=>void cancelSettledCorrection()}>取消本次预览</button></WorkspaceFormActions>
{settledAttempted&&<p role="status">确认结果尚待精确回执核对；请保留本次令牌，勿重复建立现金记录。</p>}
      </section>}
    </details>}
    {!readonly&&rows.some(row=>row.settlement===null)&&<details aria-label="修订合同到期日"><summary>修订合同到期日</summary><fieldset disabled={busy}><WorkspaceFormSection title="只修订未结清存款的合同到期日；本金和现金事实不变">
      <label>待修订存款<select aria-label="待修订存款" value={revisionDeposit} onChange={event=>{setRevisionDeposit(event.target.value);setRevisionConfirmed(false)}}><option value="">请选择</option>{rows.filter(row=>row.settlement===null).map(row=><option key={row.terms.id} value={row.terms.id}>{row.terms.principal} {account.currency} · 当前到期 {time(row.terms.maturity_ms)}</option>)}</select></label>
      {selectedRevision&&<p className="hint">当前合同到期日 {time(selectedRevision.terms.maturity_ms)} · 原记录和历次修订保留，旧冻结不覆盖。</p>}
      <label>修订后 UTC 到期日<WorkspaceDateTimeField type="datetime-local" aria-label="修订后 UTC 到期日" value={revisionMaturity} onChange={event=>{setRevisionMaturity(event.target.value);setRevisionConfirmed(false)}}/></label>
      <label>修订凭证或来源依据<input type="text" value={revisionEvidence} onChange={event=>{setRevisionEvidence(event.target.value);setRevisionConfirmed(false)}}/></label>
      <label className="review-check"><input type="checkbox" checked={revisionConfirmed} onChange={event=>setRevisionConfirmed(event.target.checked)}/>我已核对原到期日、修订后 UTC 到期日及凭证；确认后生成新版本，不能覆盖原记录。</label>
      <WorkspaceFormActions><button type="button" disabled={!readyRevision} onClick={()=>void recordMaturityRevision()}>确认修订</button></WorkspaceFormActions>
</WorkspaceFormSection></fieldset></details>}
    {!readonly&&rows.some(row=>row.settlement===null)&&<details aria-label="核对到期或提前支取"><summary>核对到期或提前支取</summary><fieldset disabled={busy}><WorkspaceFormSection title="用实际入账结清">
      <label>待结清存款<select aria-label="待结清存款" value={deposit} onChange={event=>{setDeposit(event.target.value);setSettleConfirmed(false)}}><option value="">请选择</option>{rows.filter(row=>row.settlement===null).map(row=><option key={row.terms.id} value={row.terms.id}>{row.terms.principal} {account.currency} · 到期 {time(row.terms.maturity_ms)}</option>)}</select></label>
      <label>结清类型<select aria-label="结清类型" value={kind} onChange={event=>{setKind(event.target.value as typeof kind);setSettleConfirmed(false)}}><option value="matured">到期</option><option value="early_withdrawal">提前支取</option></select></label>
      <label>已有现金入账<select aria-label="已有现金入账" value={receipt} onChange={event=>{setReceipt(event.target.value);setSettleConfirmed(false)}}><option value="">请选择</option>{receiptChoices.map(item=><option key={item.root} value={item.root}>{item.amount} {account.currency} · {time(item.effective_ms)}</option>)}</select></label>
      <div className="comparison-grid"><label>实际利息<input inputMode="decimal" value={interest} onChange={event=>{setInterest(event.target.value);setSettleConfirmed(false)}}/></label><label>税额<input inputMode="decimal" value={tax} onChange={event=>{setTax(event.target.value);setSettleConfirmed(false)}}/></label><label>提前支取扣费<input inputMode="decimal" value={penalty} onChange={event=>{setPenalty(event.target.value);setSettleConfirmed(false)}}/></label></div>
      <label>结清凭证或来源依据<input value={settleEvidence} onChange={event=>{setSettleEvidence(event.target.value);setSettleConfirmed(false)}}/></label>
      <label className="review-check"><input type="checkbox" checked={settleConfirmed} onChange={event=>setSettleConfirmed(event.target.checked)}/>我已核对结清类型、到账 {receiptCash?.amount??"—"} {account.currency}、实际利息、税费及凭证；到账金额必须精确相符。</label>
      <WorkspaceFormActions><button type="button" disabled={!readySettle} onClick={()=>void recordSettle()}>确认结清</button></WorkspaceFormActions>
</WorkspaceFormSection></fieldset></details>}
    {!readonly&&rows.some(row=>row.settlement!==null)&&<details aria-label="修订结清金额分配"><summary>修订结清金额分配</summary><fieldset disabled={busy}><WorkspaceFormSection title="仅修订已结清的利息、税额和扣费；实际到账与现金凭证不变">
      <label>已结清存款<select value={allocationDeposit} onChange={event=>{const id=event.target.value;const row=rows.find(item=>item.terms.id===id);setAllocationDeposit(id);setAllocationInterest(row?.settlement?.interest??"");setAllocationTax(row?.settlement?.tax??"");setAllocationPenalty(row?.settlement?.penalty??"");setAllocationConfirmed(false)}}><option value="">请选择</option>{rows.filter(row=>row.settlement!==null).map(row=><option key={row.terms.id} value={row.terms.id}>{row.terms.principal} {account.currency} · 到账 {row.receipt_cash?.amount??"待核实"}</option>)}</select></label>
      {selectedAllocation?.settlement&&<p className="hint">当前利息 {selectedAllocation.settlement.interest}、税额 {selectedAllocation.settlement.tax}、扣费 {selectedAllocation.settlement.penalty}；实际到账 {selectedAllocation.receipt_cash?.amount??"待核实"} {account.currency} · 现金凭证 {selectedAllocation.receipt_cash?.id??"待核实"}。新分配必须与同一笔到账精确相符。</p>}
      <div className="comparison-grid"><label>修订实际利息<input aria-label="修订实际利息" inputMode="decimal" value={allocationInterest} onChange={event=>{setAllocationInterest(event.target.value);setAllocationConfirmed(false)}}/></label><label>修订税额<input aria-label="修订税额" inputMode="decimal" value={allocationTax} onChange={event=>{setAllocationTax(event.target.value);setAllocationConfirmed(false)}}/></label><label>修订扣费<input aria-label="修订扣费" inputMode="decimal" value={allocationPenalty} onChange={event=>{setAllocationPenalty(event.target.value);setAllocationConfirmed(false)}}/></label></div>
      <label>修订凭证依据<input aria-label="修订凭证依据" type="text" value={allocationEvidence} onChange={event=>{setAllocationEvidence(event.target.value);setAllocationConfirmed(false)}}/></label>
      <label className="review-check"><input type="checkbox" checked={allocationConfirmed} onChange={event=>setAllocationConfirmed(event.target.checked)}/>我已核对原分配、新利息税费及同一到账凭证；确认后只追加修订版本，不覆盖旧结清或新记现金。</label>
      <WorkspaceFormActions><button type="button" disabled={!readyAllocation} onClick={()=>void recordAllocationRevision()}>确认结清分配修订</button></WorkspaceFormActions>
</WorkspaceFormSection></fieldset></details>}
    {busy&&<p role="status">正在核验定期存款…</p>}{error&&<p role="alert">{error}</p>}
  </section>;
}
