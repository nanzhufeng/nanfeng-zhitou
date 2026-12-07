import {isAccountAnalysisRead} from './identityDisplayRead';
import {useAssetPlatformRange} from './AssetPlatformRangeContext';
import {WorkspaceMenuNotice} from './WorkspaceEntryMenu';
import {PortfolioTotalSummary} from './PortfolioTotalSummary';
import {BrokerCredentialsContext} from './BrokerTokenSettings';
import {AssetDisplaySessionProvider} from './AssetDisplaySession';
import {AssetMoreProvider,AssetMoreContent} from './AssetMoreContext';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {LedgerRecordHistory} from './LedgerRecordHistory';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import './ledger-entry-layout.css';
import {BrokerConnectionEntry,SettingsSourceReturnContext,SourceFileReadingContext,SettingsSourcePortal,SettingsDataPortal,SettingsBrokerPortal,SettingsSessionPortal,SettingsAiPortal} from './SettingsSourcePortal';
import type {CorporateSourcePreview,CorporateSourceFrozen,CorporateSourceView} from "./CorporateSourcePanel";
import { DatabaseHealthPanel } from "./DatabaseHealthPanel";
import {BrokerTokenSettings,BrokerMonthWorkspace} from './BrokerTokenSettings';
import {BrokerPdfArchive,type PdfChannel} from './BrokerPdfArchive';
import {PrivateDraftContext} from './PrivateCandidateCheckpoint';
import {useEconomicPendingCheckpoint} from './EconomicPendingCheckpoint';
import type {PriceObservation} from "./SellPricePanel";
import type {MarketQuoteInventory,MarketQuotePreview,MarketQuoteSnapshot} from "./MarketQuotePanel";
import type {MeetingView,MeetingPreview} from "./MeetingCalendarPanel";
import type {SellFollowupView,SellFollowupPreview} from "./SellFollowupPanel";
import type {DecisionView,DecisionListing,TypedDecisionPreview,TypedDecision,ExecutionChoice,ExecutionPreview,DecisionReferenceSeed,FrozenValuationTarget} from "./TypedDecisionPanel";
import type {ReviewView,ReviewPreview,ReviewFrozen} from "./InvestmentReviewPanel";
import type {ReturnSources,ReturnPreview,ReturnFrozen} from "./PortfolioReturnsPanel";
import type {ScopeInventory,ScopePreview,PortfolioScope} from "./FundPortfolioScopePanel";
import {FundSettlementPanel,type SettlementView,type SettlementPreview} from "./FundSettlementPanel";
import {SyncPanel} from "./SyncPanel";
import {WatchPanel,type WatchView,type WatchPreview} from "./WatchPanel";
import {ReviewDuePanel} from "./ReviewDuePanel";
import type { HomeRenderer } from "./MobileHome";
import {HomeDuePanel,TermDepositDuePanel} from "./HomeDuePanel";
import {DecisionDuePanel} from "./DecisionDuePanel";
import {SellFollowupDuePanel} from "./SellFollowupDuePanel";
import {MeetingDuePanel} from "./MeetingDuePanel";
import {validMeetingCue} from "./SessionNotificationControl";
import {resolveDecisionNotification} from "./decisionNotificationTarget";
import {resolveReviewNotification} from "./reviewNotificationTarget";
import {resolveSellNotification} from "./sellNotificationTarget";
import {FundSettlementAlertPanel} from "./FundSettlementAlertPanel";
import {MarketToolRegistry} from "./MarketToolRegistry";
import {MarketInsightPanel,type MarketInsight} from "./MarketInsightPanel";
import {AiPanel,type AiView,type AiPreview} from "./AiPanel";
import {ValuationPanel,type ValuationView,type ValuationPreview} from "./ValuationPanel";
import {ResearchPanel,type ResearchView,type ResearchPreview,type ResearchComparison} from "./ResearchPanel";
import {FundOrderPanel,type OrdersView,type OrderPreview,type ConfirmationFile} from "./FundOrderPanel";
import {FundOpeningPanel} from "./FundOpeningPanel";
import {FundAssetWorkspace} from "./FundAssetWorkspace";
import {FundSummaryPanel} from "./FundSummaryPanel";
import {FundHoldingsPanel} from "./FundHoldingsPanel";
import {FundPanel,type FundView,type FundFile,type FundReceipt,type FundPreview} from "./FundPanel";
import {FundOverlapPanel} from "./FundOverlapPanel";
import {CurrencySummaryPanel,type CurrencyReport,type CurrencyFrozen} from "./CurrencySummaryPanel";
import type {MarketReviewPreview,MarketDecision} from "./MarketReviewPanel";
import {TerminalPanel,type TerminalView} from "./TerminalPanel";
import type {SwitchPreview,SwitchStatus} from "./SwitchPanel";
import { useContext, useCallback, useEffect, useRef, useState } from "react";
import {JournalDraftContext,JournalDraftSnapshotContext,type JournalDraftState} from "./JournalDraftState";
import { FileFlow, hasExplicitFileReceiptState, type FileSummary, type FileReview, type FileReceipt, type CashCheck, type BackupInfo, type RestoredInfo, type FileDraftState, type FileMappingRecoveryDraft, type FilePendingConfirmation } from "./FileFlow";
import { SourceSettingsPanel } from "./SourceSettingsPanel";
import {HoldingsFlow,type ActivityHoldingTarget,type HoldingSource,type HoldingReport} from "./HoldingsFlow";
import {SourceHistory} from "./SourceHistory";
import {TradeProvenanceCard} from "./TradeProvenanceCard";
import {LinkedTradeSource} from "./LinkedTradeSource";
import {RecoveryPanel,type RecoveryPreview,type RecoveryWorkspace} from "./RecoveryPanel";
import {BackupPanel} from "./BackupPanel";
import {LiabilityPanel,type LiabilityView,type LiabilityPreview,type LiabilityConfirmation} from "./LiabilityPanel";
import {TermDepositPanel,type TermRecoveryDraft} from "./TermDepositPanel";
import {LiabilityCashPanel} from "./LiabilityCashPanel";
import {TradeCashPanel} from "./TradeCashPanel";
import {SecurityRevisionPanel} from "./SecurityRevisionPanel";
import {SessionSchedulerSettings} from "./SessionSchedulerSettings";
import {listen} from '@tauri-apps/api/event';
import { invoke, isTauri } from "@tauri-apps/api/core";
import { WorkspacePanel } from "./WorkspacePanel";
import { workspaceNavigation, type WorkspaceView } from "./workspaceNavigation";
import { HomeMarketSignals, HomeAiSignals } from "./HomeSourceSignals";
import type { SecuritiesWatchlistView } from "./SecuritiesWatchlist";
import { ledgerPreviewAccountError } from "./ledgerPreviewAccount";

export type Account = { id: string; currency:string; label: string; opening: string; opening_ms: number; evidence: string };
type Position = { instrument: string; settled_quantity: string; unsettled_quantity: string; book_cost: string; average_cost: string | null; realized_pnl: string };
export type Security = {editable:boolean;kind:"stock"|"etf"; catalog:string; instrument:string; listing:string; symbol:string; name:string; venue:string; currency:string;timezone:string;from_ms:number;revision:number};
export type Snapshot = {securities:Security[]; account: Account; as_of_ms: number; trade_sources: Record<string,string>; trade_source_locations?: Record<string,{file_id:string;source_line:number}>; view: { cash: string; cash_fact_balance: string; positions: Position[] };
  reversible_cash_ids: string[]; reversible_trade_ids: string[];
  cash_events: { root:string; revision:number; event: { id: string; evidence: { raw: number[] }; action: { kind: "Record" | "Revise" | "Reverse"; target?:string; reason?:string; fact?: { amount: string; effective_ms: string; order: number } } } }[];
  trades: { id: string; reverses:string|null; listing?:string; instrument:string; side: string; quantity: string; execution_price: string; fee: string; tax: string; trade_ms: number; settlement_ms: number; source_version: string }[] };
type Preview = { token: string; input: Record<string, unknown>; result: Snapshot };
export type LedgerResponse = import("./brokerFlexDaily").FlexDailyReply & {broker_local_analysis_summary?:{broker_account:string;local_account:string;label:string;summary:CurrencyReport};broker_holding_close_sources?:import('./brokerHoldingDays').HoldingCloseSource[];broker_holding_day?:import("./brokerHoldingDays").HoldingDay;broker_holding_days?:import("./brokerHoldingDays").HoldingDay[];broker_daily_preview?:import("./brokerDaily").DailyPreview;broker_daily_archive?:import("./brokerDaily").DailyArchive;broker_daily_sources?:import("./brokerDaily").DailySources;broker_daily_report?:import("./brokerDaily").DailyReport;broker_activity_analysis?:import("./accountAnalysis").BrokerAnalysis;broker_activity_sources?:import("./brokerActivity").ActivitySources;broker_activity_binding?:import("./brokerActivity").ActivityBinding;account_principal_record?:import("./ScopePrincipalForm").PrincipalRecord;account_principal_history?:import("./ScopePrincipalForm").PrincipalHistoryRead;ledger_security_account_analysis?:import("./LedgerSecurityAnalysisPanel").LedgerSecurityReport;fund_account_analysis?:import("./accountAnalysis").FundAnalysis;broker_account_analysis?:import("./accountAnalysis").BrokerAnalysis;ibkr_screenshot?:import("./ibkrScreenshot").IbkrRecord;fund_display_bootstrap?:import("./fundSnapshotStore").SavedFundSnapshot[];broker_asset_snapshot?:import("./eastmoneySnapshot").EastmoneyRecord;broker_archive_account?:{id:string;broker:string};broker_display_bootstrap?:{archive_account?:string;raw:import("./BrokerMonthSettings").MonthRaw;data:import("./brokerStatement").StatementDisplay};fund_institutions?:import("./fundInstitutions").FundInstitution[];fund_profit_order_sources?:import("./fundProfitOrderRead").FundProfitOrderPage;summary_fund_performance?:import("./fundProfitRead").FundProfit;broker_nav_recovered?:import('./RecoveredNavReceipts').RecoveredNavPage|null;broker_position_recovered?:import('./RecoveredPositionReceipts').RecoveredPositionPage|null;valuation_observation_cancelled_token?:string;valuation_observation_saved_id?:string;valuation_cancelled_token?:string;market_insights?:MarketInsight[];watchlist_view?:SecuritiesWatchlistView;portfolio_return_settled_term_interest?:import("./termInterestRead").TermInterestReport;portfolio_return_declared_dividend_cash?:import("./dividendCashRead").DividendCashReport;portfolio_return_declared_interest_cash?:import("./interestCashRead").InterestCashReport;portfolio_return_declared_fee_tax_cash?:import("./feeTaxCashRead").FeeTaxCashReport;portfolio_return_trade_fee_tax_cost?:import("./tradeCostRead").TradeCostReport;portfolio_return_transfer_fee_tax_cost?:import("./transferCostRead").TransferCostReport;portfolio_return_contribution?:import("./contributionRead").ContributionReport;sell_price_observation?:PriceObservation;corporate_source_preview?:CorporateSourcePreview;corporate_source_frozen?:CorporateSourceFrozen;corporate_source_view?:CorporateSourceView;market_quote_inventory?:MarketQuoteInventory;market_quote_preview?:MarketQuotePreview;market_quote_snapshot?:MarketQuoteSnapshot;meeting_view?:MeetingView;meeting_preview?:MeetingPreview;sell_followup_view?:SellFollowupView;sell_followup_preview?:SellFollowupPreview;typed_decision_view?:DecisionView;typed_decision_listings?:DecisionListing[];typed_decision_preview?:TypedDecisionPreview;typed_decision_frozen?:TypedDecision;typed_decision_cancelled_token?:string;execution_link_choices?:ExecutionChoice[];execution_link_preview?:ExecutionPreview;investment_review_view?:ReviewView;investment_review_preview?:ReviewPreview;investment_review_frozen?:ReviewFrozen;portfolio_return_sources?:ReturnSources;portfolio_return_preview?:ReturnPreview;portfolio_return_frozen?:ReturnFrozen;portfolio_return_history?:ReturnFrozen[];summary_scope_inventory:ScopeInventory|null;summary_scope_preview:ScopePreview|null;summary_scope:PortfolioScope|null;fund_settlement_view:SettlementView|null;fund_settlement_preview:SettlementPreview|null;sync_view:Record<string,any>|null;sync_preview:Record<string,any>|null;watch_view:WatchView|null;watch_preview:WatchPreview|null;ai_view:AiView|null;ai_preview:AiPreview|null;valuation_observation_preview:Record<string,any>|null;valuation_view:ValuationView|null;valuation_preview:ValuationPreview|null;valuation_calculation:unknown;valuation_publication:unknown;research_view:ResearchView|null;research_question_revision?:import("./ResearchQuestionRevision").QuestionRevision|null;research_question?:import("./ResearchQuestions").ResearchQuestion|null;research_comparison?:ResearchComparison|null;research_preview:ResearchPreview|null;research_publication:unknown;research_decision:unknown;fund_orders_view:OrdersView|null;fund_order_preview:OrderPreview|null;fund_confirmation_file:ConfirmationFile|null;fund_view:FundView|null;fund_file:FundFile|null;fund_original?:Record<string,unknown>|null;fund_originals?:import("./ManualFundTranscription").FundOriginalPage|null;fund_receipt:FundReceipt|null;fund_preview:FundPreview|null;summary:CurrencyReport|null;summary_frozen:CurrencyFrozen|null;summary_history:CurrencyFrozen[]|null;fx_context:unknown;market_review_preview:MarketReviewPreview|null;market_decision:MarketDecision|null;terminal:TerminalView|null;market_record:{raw_sha256:string;issues:string[]}|null;switch_preview:SwitchPreview|null;switch_status:SwitchStatus|null;cash_reports:CashCheck[];cash_reports_error?:string|null;file_page:FileSummary[]|null;readonly:boolean;liability_view?:LiabilityView|null;liability_preview?:LiabilityPreview|null;liability_confirmation?:LiabilityConfirmation|null;holding_source:HoldingSource|null;holding_report:HoldingReport|null;holding_reports:HoldingReport[];recovery_preview:RecoveryPreview|null;recovery_research?:import("./researchRecoverySummary").ResearchRecoverySummary;recovery_workspaces:RecoveryWorkspace[];recovery_code:string|null;securities:Security[];files:FileSummary[];file:FileSummary|null;file_review:FileReview|null;file_receipt:FileReceipt|null;cash_check:CashCheck|null;backup:BackupInfo|null;restored:RestoredInfo|null; unlocked: boolean; location: string; accounts: Account[]; snapshot: Snapshot | null; preview: Preview | null; already_confirmed: boolean; receipt: { token: string; committed: boolean } | null };
const localTime = (ms: number) => { const d = new Date(ms); return `${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,"0")}-${String(d.getDate()).padStart(2,"0")}T${String(d.getHours()).padStart(2,"0")}:${String(d.getMinutes()).padStart(2,"0")}`; };
const displayTime = (ms: number | string) => new Date(Number(ms)).toLocaleString("zh-CN", { hour12: false });
const backgroundReadActions = new Set([
  "asset_classification_receipt", "account_principal_history", "fund_calendar_observation_receipt", "summary_scope_view", "summary_read", "summary_history", "fund_profit_order_sources",
  "portfolio_return_sources", "portfolio_return_history", "portfolio_return_contribution", "portfolio_return_transfer_fee_tax_cost", "portfolio_return_trade_fee_tax_cost", "portfolio_return_settled_term_interest", "portfolio_return_declared_dividend_cash", "portfolio_return_declared_interest_cash", "portfolio_return_declared_fee_tax_cash",
  "fund_view", "fund_history_page", "fund_file_by_id", "fund_file_match", "fund_original", "fund_originals", "fund_original_candidate", "fund_account_cash_page", "fund_account_cash_by_id", "term_deposit_read", "research_view", "research_compare", "valuation_view",
  // Journal handoffs re-read while the previous save is still reconciling.
  // Pure reads must not be dropped by the ledger's single-write guard.
  "typed_decision_view", "sell_followup_view",
  "fund_pending_source_page", "fund_pending_source_by_id", "fund_pending_source_profiles", "fund_pending_source_original",
  "fund_pending_redemption_source_page", "fund_pending_redemption_source_by_id", "fund_pending_redemption_source_profiles", "fund_pending_redemption_source_original",
]);

function isBackgroundRead(action: string) {
  return isAccountAnalysisRead(action) || backgroundReadActions.has(action);
}

export function Figures({ snapshot,onOpenResearch, presentation='table' }: { snapshot: Snapshot;onOpenResearch?:(instrument:string)=>void;presentation?:'table'|'cards' }) {
  const currency=snapshot.account.currency;
  return <>
    <div className="ledger-metrics">
      <div><span>计算现金 · {currency}</span><strong className="number">{snapshot.view.cash}</strong><small>期初 + 现金事件 + 已到交收日的交易影响</small></div>
      <div><span>现金事实余额 · {currency}</span><strong className="number">{snapshot.view.cash_fact_balance}</strong><small>不包含交易派生影响；未与券商对账</small></div>
    </div>
    <h3>持仓与成本</h3>
    {snapshot.view.positions.length ? presentation==='cards' ? <div className="asset-position-grid">{snapshot.view.positions.map(p=>{
      const security=snapshot.securities.find(s=>s.instrument===p.instrument);
      return <article className="asset-position-card" key={p.instrument} aria-label={`${security?.symbol ?? '证券标识缺失'}持仓`}>
        <header><strong>{security?.symbol ?? '证券标识缺失'}</strong><span>{currency}</span></header>
        {security?.name&&<p>{security.name}</p>}
        <dl><div><dt>已交收数量</dt><dd>{p.settled_quantity}</dd></div><div><dt>未交收数量</dt><dd>{p.unsettled_quantity}</dd></div><div><dt>账面成本 {currency}</dt><dd>{p.book_cost}</dd></div><div><dt>平均成本 {currency}</dt><dd>{p.average_cost ?? '不可用'}</dd></div><div><dt>已实现盈亏 {currency}</dt><dd>{p.realized_pnl}</dd></div></dl>
        {onOpenResearch&&security&&<button type="button" className="ledger-research-link" aria-label={`研究 ${security.symbol}`} onClick={()=>onOpenResearch(p.instrument)}>研究</button>}
      </article>;
    })}</div> : <div className="ledger-table"><table><thead><tr><th>证券</th><th>已交收数量</th><th>未交收数量</th><th>账面成本 {currency}</th><th>平均成本 {currency}</th><th>已实现盈亏 {currency}</th>{onOpenResearch&&<th>操作</th>}</tr></thead><tbody>
      {snapshot.view.positions.map(p => <tr key={p.instrument}><td>{snapshot.securities.find(s=>s.instrument===p.instrument)?.symbol ?? "证券标识缺失"}</td><td>{p.settled_quantity}</td><td>{p.unsettled_quantity}</td><td>{p.book_cost}</td><td>{p.average_cost ?? "不可用"}</td><td>{p.realized_pnl}</td>{onOpenResearch&&<td>{snapshot.securities.some(s=>s.instrument===p.instrument)&&<button type="button" className="ledger-research-link" aria-label={`研究 ${snapshot.securities.find(s=>s.instrument===p.instrument)?.symbol}`} onClick={()=>onOpenResearch(p.instrument)}>研究</button>}</td>}</tr>)}
    </tbody></table></div> : <p>尚无证券交易，持仓为空。</p>}
    <p className="hint">计算截至 {displayTime(snapshot.as_of_ms)}。原币精确计算；本页不提供估值或投资建议。</p>
  </>;
}

export type LedgerDraftState = { dirty: boolean; uncertain: boolean; label: string; recoveryPage?:WorkspaceView; recoveryLabel?:string };
export type LedgerEntryDraft = {
  location: string; accountIds: string[]; newAccount: boolean; selected: string; accountCurrency: string;
  security?: { listing: string; instrument: string; currency: string };
  label: string; opening: string; openingTime: string; kind: string; reverseTarget: string; listing: string;
  amount: string; order: string; quantity: string; price: string; fee: string; tax: string;
  time: string; settlement: string; evidence: string; eventTimeDirty: boolean;
};
export type LedgerTermRecoveryDraft=TermRecoveryDraft&{location:string;accountIds:string[];accountId:string;accountCurrency:string};
export type LedgerFileRecoveryDraft=FileMappingRecoveryDraft&{location:string;accountIds:string[]};
export type LedgerPendingFileConfirmation=FilePendingConfirmation&{location:string;accountIds:string[]};

export function Ledger({ displayCache, initialFinance, platform = "windows", identity, identityOwner, reportCurrency, aiExecutionEnabled = false, transport, page, renderHome, onNavigate, onDraftStateChange, onEntryDraftChange, restoreEntryDraft, onEntryDraftRestored, onTermRecoveryDraftChange, restoreTermRecoveryDraft, onTermRecoveryDraftRestored, onFileRecoveryDraftChange, restoreFileRecoveryDraft, onFileRecoveryDraftRestored, onFilePendingConfirmationChange, restoreFilePendingConfirmation, privateDraftSession }: { displayCache?:Map<string,unknown>; initialFinance?:LedgerResponse; platform?: "windows" | "android"; identity?: string; identityOwner?: string; reportCurrency?: string | null; aiExecutionEnabled?: boolean; transport?: (request: Record<string, unknown>) => Promise<LedgerResponse>; page?: WorkspaceView; renderHome?: HomeRenderer; onNavigate?: (page: WorkspaceView) => void; onDraftStateChange?: (state: LedgerDraftState) => void; onEntryDraftChange?: (draft: LedgerEntryDraft | null) => void; restoreEntryDraft?: LedgerEntryDraft | null; onEntryDraftRestored?: (restored: boolean) => void; onTermRecoveryDraftChange?:(draft:LedgerTermRecoveryDraft|null)=>void; restoreTermRecoveryDraft?:LedgerTermRecoveryDraft|null; onTermRecoveryDraftRestored?:(restored:boolean)=>void; onFileRecoveryDraftChange?:(draft:LedgerFileRecoveryDraft|null)=>void; restoreFileRecoveryDraft?:LedgerFileRecoveryDraft|null; onFileRecoveryDraftRestored?:(restored:boolean)=>void; onFilePendingConfirmationChange?:(pending:LedgerPendingFileConfirmation|null)=>void; restoreFilePendingConfirmation?:LedgerPendingFileConfirmation|null; privateDraftSession?:import('./PrivateCandidateCheckpoint').PrivateDraftClient } = {}) {
  const platformRange=useAssetPlatformRange();
  const show = (...pages: WorkspaceView[]) => page === undefined || pages.includes(page);
  const homePresentation = page === "overview" && Boolean(renderHome);
  const sourceFileMode=useContext(SourceFileReadingContext)&&page==="holdings";
  const sourceHasReturn=useContext(SettingsSourceReturnContext);
  const [notificationTarget,setNotificationTarget]=useState<{job_id:string;notification_id:string}|null>(null);
  useEffect(()=>{
    if(!identityOwner||!isTauri())return;
    let disposed=false;let unlisten:(()=>void)|undefined;
    void listen<{owner:string;job_id:string;notification_id:string;meeting?:unknown;decision?:unknown;review?:unknown;sell?:unknown}>('local-watch-notification-activated',event=>{
      if(disposed||event.payload.owner!==identityOwner||!event.payload.notification_id)return;
      if(event.payload.sell){
        if(event.payload.meeting||event.payload.decision||event.payload.review||event.payload.job_id)return;
        void resolveSellNotification(event.payload.sell,readPanel).then(id=>{
          if(disposed||!id)return;
          setSellCandidateTargetId(id);setSellCandidateTargetRevision(n=>n+1);onNavigate?.('journal');
        }).catch(()=>{});
        return;
      }
      if(event.payload.review){
        if(event.payload.meeting||event.payload.decision||event.payload.job_id)return;
        void resolveReviewNotification(event.payload.review,readPanel).then(id=>{
          if(disposed||!id)return;
          setReviewTargetId(id);setReviewTargetRevision(n=>n+1);onNavigate?.('journal');
        }).catch(()=>{});
        return;
      }
      if(event.payload.decision){
        if(event.payload.meeting||event.payload.job_id)return;
        void resolveDecisionNotification(event.payload.decision,readPanel).then(id=>{
          if(disposed||!id)return;
          setDecisionTargetId(id);setDecisionTargetRevision(n=>n+1);onNavigate?.('journal');
        }).catch(()=>{});
        return;
      }
      if(validMeetingCue(event.payload.meeting)){
        const target=event.payload.meeting;
        void readPanel({action:'meeting_view',plan_id:target.plan_id,start:target.index}).then(async response=>{
          if(disposed)return;
          const view=response.meeting_view;
          const candidate=view?.selection?.plan_id===target.plan_id?view.selection.candidates.find(c=>c.id===target.candidate_id&&c.period.index===target.index&&c.period.due_ms===target.due_ms&&c.status==='due'&&c.archive_id===null):undefined;
          if(!candidate||!view?.plan_states.some(s=>s.plan_id===target.plan_id&&s.status==='active'))return;
          const handling=await readPanel({action:'meeting_alert_view'}) as LedgerResponse & {meeting_alert_handling?:{id:string;plan_id:string;candidate_id:string;choice:string;snoozed_until_ms:number|null}[]};
          if(disposed||!Array.isArray(handling.meeting_alert_handling))return;
          const latest=handling.meeting_alert_handling.filter(h=>h.plan_id===target.plan_id&&h.candidate_id===target.candidate_id).at(-1);
          if((latest?.id??target.candidate_id)!==target.cycle_id||latest?.choice==='close'||latest?.choice==='acknowledge'||latest?.choice==='snooze'&&(latest.snoozed_until_ms??0)>Date.now())return;
          setMeetingTarget({id:target.candidate_id,planId:target.plan_id,index:target.index});setMeetingTargetRevision(n=>n+1);onNavigate?.('journal');
        }).catch(()=>{});
        return;
      }
      if(event.payload.meeting||!event.payload.job_id)return;
      setNotificationTarget({job_id:event.payload.job_id,notification_id:event.payload.notification_id});onNavigate?.('alerts');
    }).then(stop=>{if(disposed)stop();else unlisten=stop;}).catch(()=>{});
    return()=>{disposed=true;unlisten?.();};
  },[identityOwner,onNavigate]);
  function readPanel(operation:Record<string,unknown>){
    if(!transport)throw new Error("当前身份的只读财务传输不可用。");
    return transport(operation);
  }
  const [fundRevision,setFundRevision]=useState(0);
  const [fundOrderReview,setFundOrderReview]=useState<{account:string;revision:number}|null>(null);
  const fundOrderReviewRef=useRef<HTMLDivElement>(null);
  const [reportRevision,setReportRevision]=useState(0);
  const [reportWritesPending,setReportWritesPending]=useState(0);
  const alive = useRef(true);
  const preparedFileReview = useRef<{reviewId:string;fileId:string}|null>(null);
  const pendingFileConfirmation = useRef<{reviewId:string;fileId:string}|null>(null);
  useEffect(() => { alive.current = true; return () => { alive.current = false; }; }, []);
  const brokerChannel=useContext(BrokerCredentialsContext);
  const [available, setAvailable] = useState<boolean | null>(null);
  const displayScope=privateDraftSession?.scope??identityOwner??identity??"";
  const [openedDisplay,setOpenedDisplay]=useState<{scope:string;finance:LedgerResponse}|null>(null);
  const displayBootstrap=openedDisplay?.scope===displayScope?openedDisplay.finance:initialFinance;
  const [unlocked, setUnlocked] = useState(initialFinance?.unlocked===true);
  const [location, setLocation] = useState(initialFinance?.location??"");
  const archiveScope=unlocked&&location?JSON.stringify([displayScope,location]):'';
  const currentArchiveScope=useRef(archiveScope);
  currentArchiveScope.current=archiveScope;
  const archiveDisplay=archiveScope&&displayBootstrap?.location===location?displayBootstrap.broker_display_bootstrap:undefined;
  const archiveAccountId=archiveDisplay?.archive_account,archiveBrokerId=archiveDisplay?.raw.account;
  const [verifiedArchiveAccount,setVerifiedArchiveAccount]=useState<{scope:string;id:string;broker:string}|null>(null);
  // Ordinary finance receipts omit the opening display. Keep its verified
  // archive account only while the same identity grant and vault stay open.
  useEffect(()=>{
    if(archiveAccountId&&archiveBrokerId){setVerifiedArchiveAccount({scope:archiveScope,id:archiveAccountId,broker:archiveBrokerId});return}
    setVerifiedArchiveAccount(current=>current?.scope===archiveScope?current:null);
  },[archiveScope,archiveAccountId,archiveBrokerId]);
  const brokerArchiveAccount=archiveAccountId&&archiveBrokerId?{id:archiveAccountId,broker:archiveBrokerId}
    :verifiedArchiveAccount?.scope===archiveScope?verifiedArchiveAccount:undefined;
  function restoreBrokerArchiveAccount(){
    if(!archiveScope||!transport||brokerArchiveAccount)return;
    void readPanel({action:'accounts'}).then(reply=>{
      const account=reply.broker_archive_account;
      if(!alive.current||currentArchiveScope.current!==archiveScope||!reply.unlocked||reply.location!==location
        ||!account||!/^[a-f0-9]{32}$/.test(account.id)||!/^[a-zA-Z0-9_-]{2,128}$/.test(account.broker))return;
      setVerifiedArchiveAccount({scope:archiveScope,id:account.id,broker:account.broker});
    }).catch(()=>{});
  }
  useEffect(()=>{setFundOrderReview(null)},[identityOwner,location]);
  const [securities,setSecurities]=useState<Security[]>(initialFinance?.securities??[]);
  const [files,setFiles]=useState<FileSummary[]>(initialFinance?.files??[]);
  const [accountCurrency,setAccountCurrency]=useState("USD");
  const [readonly,setReadonly]=useState(initialFinance?.readonly??false);
  const [listing,setListing]=useState("");
  const [accounts, setAccounts] = useState<Account[]>(initialFinance?.accounts??[]);
  const [economicWindowPending,setEconomicPendingRecovery]=useState<import('./BrokerMonthEconomicSource').EconomicPendingRecovery|null>(null);
  const economicCheckpoint=useEconomicPendingCheckpoint(privateDraftSession,identityOwner,unlocked&&!readonly);
  const economicPendingRecovery=privateDraftSession?.economicRequest?economicCheckpoint.pending:economicWindowPending;
  const economicReadAccount=useRef<string|null>(null);
  useEffect(()=>{if(economicPendingRecovery){setReportRevision(v=>v+1);setSnapshot(null)}},[economicPendingRecovery]);
  const [selected, setSelected] = useState("");
  const [depositDraftDirty,setDepositDraftDirty]=useState(false);
  const [researchDraftDirty,setResearchDraftDirty]=useState(false);
  const [fundDrafts,setFundDrafts]=useState<Record<string,JournalDraftState>>({});
  const registerFundDraft=useCallback((id:string,state:JournalDraftState|null)=>setFundDrafts(current=>{const next={...current};if(state)next[id]=state;else delete next[id];return next}),[]);
  useEffect(()=>{registerFundDraft('broker-economic-pending-receipt',economicPendingRecovery&&economicPendingRecovery.owner===identityOwner?{dirty:true,uncertain:true,label:'月档经济事件确认',page:'settings'}:null)},[economicPendingRecovery,identityOwner,registerFundDraft]);
  const fundDraftDirty=Object.values(fundDrafts).some(state=>state.dirty);
  const fundDraftUncertain=Object.values(fundDrafts).some(state=>state.uncertain);
  const registeredDraftLabels=[...new Set(Object.values(fundDrafts).filter(state=>state.dirty).map(state=>state.label??"基金草稿"))].join("及");
  const uncertainRegisteredDraft=Object.values(fundDrafts).find(state=>state.uncertain);
  const liabilityDraftDirty=Object.values(fundDrafts).some(state=>state.label==="负债草稿"&&state.dirty);
  const [privateValuationTarget,setPrivateValuationTarget]=useState<{catalog:string;instrument:string;publicationId?:string;revision:number;origin:"directory"}|null>(null);
  const [frozenValuationRequest,setFrozenValuationRequest]=useState<{target:FrozenValuationTarget;revision:number}|null>(null);
  const linkPrivateResearch=useCallback((target:{catalog:string;instrument:string;publicationId?:string})=>setPrivateValuationTarget(current=>current?.catalog===target.catalog&&current.instrument===target.instrument&&current.publicationId===target.publicationId?current:{...target,revision:(current?.revision??0)+1,origin:"directory"}),[]);
  useEffect(()=>{setPrivateValuationTarget(null);setFrozenValuationRequest(null)},[identityOwner,location]);
  const [valuationDraftState,setValuationDraftState]=useState({dirty:false,uncertain:false});
  const [fileDraftState,setFileDraftState]=useState<FileDraftState>({dirty:false,uncertain:false});
  const [fileNavigation,setFileNavigation]=useState<{id:string;revision:number;raw_sha256?:string;source_line?:number}|null>(null);
  const fileNavigationRevision=useRef(0);
  const [portfolioReceiptAccounts,setPortfolioReceiptAccounts]=useState<{ids:string[];revision:number}|null>(null);
  const portfolioReceiptRevision=useRef(0);
  const previousPage=useRef(page);
  useEffect(()=>{if(previousPage.current==="portfolio"&&page!=="portfolio")setPortfolioReceiptAccounts(null);previousPage.current=page},[page]);
  const [activityHoldingTarget,setActivityHoldingTarget]=useState<ActivityHoldingTarget|null>(null);
  const activityHoldingRevision=useRef(0);
  const [pendingAccount,setPendingAccount]=useState<string|null>(null);
  const [pendingLock,setPendingLock]=useState(false);
  useEffect(()=>{if(fileDraftState.uncertain)setPendingLock(false)},[fileDraftState.uncertain]);
  const [pendingCreateAccount,setPendingCreateAccount]=useState(false);
  const [storedSnapshot, setSnapshot] = useState<Snapshot | null>(null);
  const economicReadBlocked=!readonly&&Boolean(privateDraftSession?.economicRequest)&&Boolean(!economicCheckpoint.ready||economicPendingRecovery);
  const snapshot=economicReadBlocked?null:storedSnapshot;
  const [preview, setPreview] = useState<Preview | null>(null);
  const [busy, setBusy] = useState(false);
  const automaticAccountRead=useRef('');
  useEffect(()=>{
    if(!privateDraftSession?.economicRequest||!economicCheckpoint.ready||economicPendingRecovery||!unlocked||readonly||busy||storedSnapshot||accounts.length!==1)return;
    const account=accounts[0],scope=JSON.stringify([privateDraftSession.scope,location,account.id,account.currency,reportRevision]);
    // A failed read changes busy/error too. Retry only after a real scope/revision change or explicit user action.
    if(automaticAccountRead.current===scope)return;
    automaticAccountRead.current=scope;
    void run({action:'read',account:account.id},'已从原加密账户读取当前账本。');
  },[privateDraftSession?.scope,economicCheckpoint.ready,economicPendingRecovery,unlocked,readonly,busy,storedSnapshot,accounts,location,reportRevision]);
  const requestInFlight = useRef(false);
  const [error, setError] = useState("");
  const [message, setMessage] = useState("");
  const [confirmed, setConfirmed] = useState(false);
  const [confirmAttempted, setConfirmAttempted] = useState(false);
  const [lastToken, setLastToken] = useState("");
  const [kind, setKind] = useState("cash");
  const [reverseTarget,setReverseTarget]=useState("");
  useEffect(()=>setReverseTarget(""),[selected]);
  const [newAccount, setNewAccount] = useState(false);
  const [decisionSeed, setDecisionSeed] = useState<DecisionReferenceSeed|null>(null);
  const [holdingResearchTarget,setHoldingResearchTarget]=useState<{instrument:string;revision:number}|null>(null);
  const [reviewTargetId,setReviewTargetId]=useState<string|null>(null);
  const [reviewTargetRevision,setReviewTargetRevision]=useState(0);
  const [decisionTargetId,setDecisionTargetId]=useState<string|null>(null);
  const [decisionTargetRevision,setDecisionTargetRevision]=useState(0);
  const [sellCandidateTargetId,setSellCandidateTargetId]=useState<string|null>(null);
  const [sellCandidateTargetRevision,setSellCandidateTargetRevision]=useState(0);
  const [meetingTarget,setMeetingTarget]=useState<{id:string;planId:string;index:number}|null>(null);
  const [meetingTargetRevision,setMeetingTargetRevision]=useState(0);
  const [fundSettlementTarget,setFundSettlementTarget]=useState<{id:string;revision:number}|null>(null);
  const [termDepositTarget,setTermDepositTarget]=useState<{accountId:string;id:string;revision:number}|null>(null);
  const [maintenanceTab,setMaintenanceTab]=useState("定存");
  useEffect(()=>{if(termDepositTarget)setMaintenanceTab("定存");},[termDepositTarget]);
  const [tradeTarget,setTradeTarget]=useState<{accountId:string;tradeId:string}|null>(null);
  const [sourceTarget,setSourceTarget]=useState<{fileId:string;sourceLine:number}|null>(null);
  useEffect(()=>{setTradeTarget(null);setSourceTarget(null);setHoldingResearchTarget(null);setActivityHoldingTarget(null)},[identity,location]);
  useEffect(()=>{if(page!=="journal"){setReviewTargetId(null);setDecisionTargetId(null);setSellCandidateTargetId(null);setMeetingTarget(null)}},[page]);
  useEffect(()=>{if(page!=="holdings"){setTradeTarget(null);setSourceTarget(null)}},[page]);
  const [marketInsightSeed,setMarketInsightSeed]=useState<MarketInsight|null>(null);
  const [label, setLabel] = useState("");
  const [opening, setOpening] = useState("");
  const [openingTime, setOpeningTime] = useState(localTime(Date.now()-86400000));
  const [amount, setAmount] = useState("");
  const [order, setOrder] = useState("1");
  const [quantity, setQuantity] = useState("");
  const [price, setPrice] = useState("");
  const [fee, setFee] = useState("0");
  const [tax, setTax] = useState("0");
  const [time, setTime] = useState(localTime(Date.now()));
  const [settlement, setSettlement] = useState(localTime(Date.now()));
  const [evidence, setEvidence] = useState("");
  const [eventTimeDirty,setEventTimeDirty]=useState(false);
  const restorationHandled = useRef(false);
  const termRestorationRejected=useRef(false);
  const fileRestorationRejected=useRef(false);
  const termDraftAccount=restoreTermRecoveryDraft&&accounts.find(account=>account.id===restoreTermRecoveryDraft.accountId);
  const termDraftEligible=Boolean(restoreTermRecoveryDraft&&unlocked&&location===restoreTermRecoveryDraft.location&&!readonly&&
    restoreTermRecoveryDraft.accountIds.join("\u0000")===accounts.map(account=>account.id).sort().join("\u0000")&&
    termDraftAccount?.currency===restoreTermRecoveryDraft.accountCurrency);
  const filePendingEligible=Boolean(restoreFilePendingConfirmation&&unlocked&&location===restoreFilePendingConfirmation.location&&!readonly&&
    restoreFilePendingConfirmation.accountIds.join("\u0000")===accounts.map(account=>account.id).sort().join("\u0000"));
  const fileDraftEligible=Boolean(restoreFileRecoveryDraft&&unlocked&&location===restoreFileRecoveryDraft.location&&!readonly&&
    restoreFileRecoveryDraft.accountIds.join("\u0000")===accounts.map(account=>account.id).sort().join("\u0000"));
  useEffect(()=>{
    if(!restoreFileRecoveryDraft||!unlocked||!location||fileRestorationRejected.current)return;
    if(!fileDraftEligible){fileRestorationRejected.current=true;onFileRecoveryDraftRestored?.(false);}
  },[restoreFileRecoveryDraft,unlocked,location,fileDraftEligible,onFileRecoveryDraftRestored]);
  useEffect(()=>{
    if(!restoreTermRecoveryDraft||!unlocked||!location||termRestorationRejected.current)return;
    if(!termDraftEligible){termRestorationRejected.current=true;onTermRecoveryDraftRestored?.(false);return;}
    if(selected!==restoreTermRecoveryDraft.accountId)setSelected(restoreTermRecoveryDraft.accountId);
  },[restoreTermRecoveryDraft,unlocked,location,termDraftEligible,selected,onTermRecoveryDraftRestored]);
  useEffect(() => {
    if (!restoreEntryDraft || restorationHandled.current || !unlocked || !location) return;
    restorationHandled.current = true;
    const sameVault = restoreEntryDraft.location === location;
    const sameAccounts = restoreEntryDraft.accountIds.join("\u0000") === accounts.map(account => account.id).sort().join("\u0000");
    const account = accounts.find(item => item.id === restoreEntryDraft.selected);
    const trade = restoreEntryDraft.kind === "buy" || restoreEntryDraft.kind === "sell";
    const security = trade ? securities.find(item => item.listing === restoreEntryDraft.listing) : null;
    if (!sameVault || !sameAccounts || readonly || !restoreEntryDraft.newAccount &&
      (!account || account.currency !== restoreEntryDraft.accountCurrency ||
        restoreEntryDraft.kind !== "cash" && (!trade || !restoreEntryDraft.security || !security ||
          security.instrument !== restoreEntryDraft.security.instrument || security.currency !== restoreEntryDraft.security.currency ||
          security.currency !== account.currency))) {
      onEntryDraftRestored?.(false);
      return;
    }
    setNewAccount(restoreEntryDraft.newAccount); setSelected(restoreEntryDraft.selected);
    setAccountCurrency(restoreEntryDraft.accountCurrency); setLabel(restoreEntryDraft.label);
    setOpening(restoreEntryDraft.opening); setOpeningTime(restoreEntryDraft.openingTime);
    setKind(restoreEntryDraft.kind); setReverseTarget(restoreEntryDraft.reverseTarget); setListing(restoreEntryDraft.listing);
    setAmount(restoreEntryDraft.amount); setOrder(restoreEntryDraft.order); setQuantity(restoreEntryDraft.quantity);
    setPrice(restoreEntryDraft.price); setFee(restoreEntryDraft.fee); setTax(restoreEntryDraft.tax);
    setTime(restoreEntryDraft.time); setSettlement(restoreEntryDraft.settlement);
    setEvidence(restoreEntryDraft.evidence); setEventTimeDirty(restoreEntryDraft.eventTimeDirty);
    onEntryDraftRestored?.(true);
  }, [restoreEntryDraft, unlocked, location, accounts, securities, readonly, onEntryDraftRestored]);
  useEffect(() => {
    if (identity) { setAvailable(true); if(!initialFinance?.unlocked)void openLedger(false); return; }
    if (!isTauri()) { setAvailable(false); return; }
    invoke<{ ledger: boolean }>("build_capabilities").then(c => setAvailable(c.ledger)).catch(e => { setError(String(e)); setAvailable(false); });
  }, []);
  // The native identity client has one family of pending previews: preparing
  // another workflow clears existing fund tokens. Keep ownership through the
  // panel's validated finish/archive reread, including uncertain outcomes.
  const fundWorkflowProtection=useRef({orders:false,settlement:false,scope:false,term:false});
  type FundWorkflowOwner=keyof typeof fundWorkflowProtection.current;
  const fundWorkflowOwner=useRef<FundWorkflowOwner|null>(null);
  function protectFundWorkflow(owner:FundWorkflowOwner,protectedState:boolean){
    fundWorkflowProtection.current[owner]=protectedState;
    // A later file-read callback must not steal an existing preview's ownership.
    if(protectedState&&fundWorkflowOwner.current===null)fundWorkflowOwner.current=owner;
    if(!protectedState&&fundWorkflowOwner.current===owner)
      fundWorkflowOwner.current=(Object.keys(fundWorkflowProtection.current) as FundWorkflowOwner[]).find(key=>fundWorkflowProtection.current[key])??null;
  }
  async function run(request: Record<string, unknown>, success: string, propagateError=false, validateResponse?:(response:LedgerResponse)=>void) {
    const action=String(request.action);
    const fundOwner=action.startsWith('fund_settlement_')?'settlement':
      /^(fund_order_|fund_confirmation_|fund_termination_)/.test(action)?'orders':action.startsWith('summary_scope_')?'scope':action.startsWith('term_deposit_')?'term':null;
    const protectedOwner=fundWorkflowOwner.current;
    const pureFundRead=['fund_orders_view','fund_settlement_view','fund_view','read','accounts'].includes(action)||isBackgroundRead(action);
    if(protectedOwner&&!pureFundRead&&!['lock','close'].includes(action)&&fundOwner!==protectedOwner){
      setError(protectedOwner==='term'?'请先完成或取消定存更正预览；结果未确定时先核对原定存。':protectedOwner==='scope'?'请先完成或取消统计范围预览；结果未确定时先核对原范围。':protectedOwner==='orders'?'请先完成或取消基金订单预览；结果未确定时先核对原记录。':'请先完成或取消基金结算预览；结果未确定时先核对原回执。');
      return;
    }
    if(fundOwner&&!pureFundRead)protectFundWorkflow(fundOwner,true);

    if(request.action==='read'&&economicReadBlocked&&economicReadAccount.current!==request.account)return;
    if (requestInFlight.current) return;
    requestInFlight.current = true;
    if(['broker_economic_confirm','broker_dividend_confirm','broker_dividend_receipt'].includes(String(request.action)))setSnapshot(null);
    if(request.action==="file_confirm"){
      const prepared=preparedFileReview.current;
      pendingFileConfirmation.current=prepared?.reviewId===request.review_id?prepared:{reviewId:String(request.review_id),fileId:""};
    }
    // A possibly committed request also invalidates old estimates when its response is lost.
    const affectsReport=["confirm","file_confirm","activity_cash_import_confirm","broker_economic_confirm","broker_dividend_confirm","broker_dividend_receipt","define_security","security_revision_finish","market_file","market_review_confirm","fx_file","term_deposit_open","term_deposit_settle","term_deposit_funding_confirm","term_deposit_imported_funding_confirm","term_deposit_settlement_correction_confirm","liability_confirm","liability_history_confirm","fund_confirm"].includes(String(request.action))
      || ["fund_order_finish","fund_settlement_finish"].includes(String(request.action)) && request.publish === true;
    if (affectsReport) {setReportRevision(v=>v+1);setReportWritesPending(v=>v+1);}
    setBusy(true); setError(""); setMessage("");
    if (request.action === "confirm") { setConfirmAttempted(true); setLastToken(String(request.token)); }
    if (request.action === "switch_preview" || request.action === "switch_confirm") {
      setUnlocked(false);setSnapshot(null);setSelected("");setPreview(null);setActivityHoldingTarget(null);
    }
    try {
       const r = transport ? await transport(request) : await invoke<LedgerResponse>("ledger_action", { request });
       if (!alive.current) return;
       validateResponse?.(r);
        if (request.action === "receipt" && (!lastToken || !r.receipt || r.receipt.token !== lastToken
          || typeof r.receipt.committed !== "boolean" || Boolean(r.snapshot) !== r.receipt.committed
          || preview && r.receipt.committed && (r.snapshot?.account.id !== preview.result.account.id
            || r.snapshot?.account.currency !== preview.result.account.currency))) {
          setError("最近确认回执缺失或令牌与本次确认不一致；当前账本未替换，请先核对原请求。");
          return;
        }
        if (request.action === "confirm" && (!preview || request.token !== preview.token || !r.receipt
          || r.receipt.token !== request.token || r.receipt.committed !== true || !r.snapshot
          || r.snapshot.account.id !== preview.result.account.id
          || r.snapshot.account.currency !== preview.result.account.currency)) {
          setError("确认回执缺失、令牌或账户与本次预览不一致；当前账本未替换，请重试同一确认或读取回执核对结果。");
          return;
        }
        if (request.action === "read") {
          const accountId = typeof request.account === "string" ? request.account : "";
          const expected = accounts.find(account => account.id === accountId)
            ?? r.accounts.find(account => account.id === accountId);
          if (!expected || !r.snapshot || r.snapshot.account.id !== accountId
            || r.snapshot.account.currency !== expected.currency
            || !r.accounts.some(account => account.id === accountId && account.currency === expected.currency)) {
            setError("账户账本回包与本次所选账户或原币不一致；未采用错属快照，请在当前账户重试读取。");
            return;
          }
        }
        if (request.action === "preview") {
          const mismatch = ledgerPreviewAccountError(request.input as Record<string, unknown>, r.preview, accounts, request.listing as string | null, securities, request.currency as string | undefined);
          if (mismatch) { setError(mismatch); return; }
        }
       if(request.action==="file_prepare"){
        const prepared=r.file_review;
        preparedFileReview.current=prepared&&prepared.file.id===request.file_id
          ?{reviewId:prepared.id,fileId:prepared.file.id}:null;
      }
      const pendingFile=pendingFileConfirmation.current??(restoreFilePendingConfirmation?{reviewId:restoreFilePendingConfirmation.reviewId,fileId:restoreFilePendingConfirmation.fileId}:null);
      const confirmationReceipt=r.file_receipt;
      const fileConfirmMatches=request.action!=="file_confirm"||Boolean(pendingFile?.fileId&&hasExplicitFileReceiptState(r)&&confirmationReceipt&&confirmationReceipt.review_id===request.review_id&&confirmationReceipt.file_id===pendingFile.fileId);
      const fileReceiptMatches=request.action!=="file_receipt"||(hasExplicitFileReceiptState(r)&&(!r.file_receipt||Boolean(r.file_receipt.file_id===request.file_id&&(!pendingFile||r.file_receipt.review_id===pendingFile.reviewId&&r.file_receipt.file_id===pendingFile.fileId))));
      if(r.location!==location){setSelected("");setSnapshot(null);setPreview(null);setConfirmed(false);setNewAccount(false);clearEventDraft();setDecisionSeed(null);setReviewTargetId(null);setDecisionTargetId(null);setSellCandidateTargetId(null);setMeetingTarget(null);setFundSettlementTarget(null);setTermDepositTarget(null);setTradeTarget(null);setMarketInsightSeed(null);}
      // A later native open is also a successful display restore, not just initial props.
      if(request.action==="open"&&r.unlocked&&!r.readonly)setOpenedDisplay({scope:displayScope,finance:r});
      setReadonly(r.readonly);
      setUnlocked(r.unlocked); setAccounts(r.accounts); setSecurities(r.securities); setFiles(r.files); setLocation(r.location);
      setLastToken(r.receipt?.token ?? "");
      // Reconciliation returns a historical cutoff snapshot as evidence, not the current ledger view.
      if (r.snapshot && !['reconcile_file','broker_economic_confirm','broker_economic_receipt','broker_dividend_confirm','broker_dividend_receipt'].includes(String(request.action)) && fileConfirmMatches && fileReceiptMatches) { setSnapshot(r.snapshot); setSelected(r.snapshot.account.id); }
      if (request.action === "file_confirm" && !fileConfirmMatches) setSnapshot(null);
      if(request.action==="file_confirm"&&fileConfirmMatches||request.action==="file_receipt"&&fileReceiptMatches){pendingFileConfirmation.current=null;}
      if (request.action === "open") { setSnapshot(null); setSelected(""); setNewAccount(!r.accounts.length); }
      if (request.action === "preview") { setPreview(r.preview); setConfirmed(false); setConfirmAttempted(false); }
      if (request.action === "cancel") { setPreview(null); setConfirmed(false); }
      if (request.action === "confirm") { setLastToken(String(request.token)); setPreview(null); setConfirmed(false); setNewAccount(false); clearEventDraft(); }
      if (request.action === "receipt" && preview && confirmAttempted) { setPreview(null); setConfirmed(false); setConfirmAttempted(false); if(r.receipt?.committed){setNewAccount(false);clearEventDraft();} }
      if (!r.unlocked) { setSelected(""); setSnapshot(null); setPreview(null); setLastToken(""); preparedFileReview.current=null;pendingFileConfirmation.current=null;clearEventDraft(); setDecisionSeed(null); setReviewTargetId(null); setSellCandidateTargetId(null); setMeetingTarget(null); setFundSettlementTarget(null); setTermDepositTarget(null); setTradeTarget(null); setMarketInsightSeed(null); setDepositDraftDirty(false); setFileDraftState({dirty:false,uncertain:false}); setPendingAccount(null); setPendingLock(false); setPendingCreateAccount(false); }
      setMessage(!fileConfirmMatches||!fileReceiptMatches ? "文件确认回执缺失、畸形或与原文件预览不匹配；确认结果仍待核对，未更新当前账本。" : request.action === "file_receipt" ? (r.file_receipt ? "已读取原文件确认回执；没有重复确认。" : "原文件确认回执明确为空；请重新核对来源和审阅决定。") : request.action === "receipt" ? (r.receipt?.committed ? "上次确认已提交，已读取原回执与账本；没有重复记账。" : "上次确认尚未提交，未新增金融记录。请重新预览后确认。") : r.already_confirmed ? "此确认已完成，已读取原记录；没有重复记账。" : success);
      return r;
    } catch (e) { if (!alive.current) return;
      // Research/valuation panels own their exact-receipt recovery and error lifetime.
      // Duplicating that error here would outlive a successful read-only recovery.
      if(!propagateError||!/^(research_|valuation_)/.test(action))setError(String(e));
      if (request.action === "preview") setPreview(null); if (request.action === "file_confirm") setSnapshot(null); if(propagateError)throw e; }
    finally { requestInFlight.current = false; if (alive.current) {setBusy(false);if(affectsReport)setReportWritesPending(v=>v-1);} }
  }
  async function openLedger(create: boolean) {
    const opened = await run({ action: "open", create }, "");
    if (opened?.unlocked && opened.accounts.length === 1 && alive.current) {
      await run({ action: "read", account: opened.accounts[0].id }, "");
    }
  }
  function previewInput() {
    const ms = (text: string) => { const value = new Date(text).getTime(); if (!Number.isFinite(value)) throw new Error("请填写完整日期与时间"); return value; };
    try {
      const input = newAccount ? { kind: "account", label, opening, opening_ms: ms(openingTime), evidence }
        : (kind === "reverse_cash" || kind === "reverse_trade") ? { kind, account:selected, target:reverseTarget, evidence }
        : kind === "cash" ? { kind, account: selected, amount, effective_ms: ms(time), order: Number(order), evidence }
        : { kind: "trade", account: selected, side: kind, quantity, price, fee, tax, trade_ms: ms(time), settlement_ms: ms(settlement), evidence };
      void run({ action: "preview", input, currency:accountCurrency,listing:listing||null }, "预览已生成，尚未写入。");
    } catch (e) { if (!alive.current) return; setError(String(e)); }
  }
  const activeCurrency=newAccount?accountCurrency:accounts.find(a=>a.id===selected)?.currency ?? "USD";
  const selectedAccount=accounts.find(account=>account.id===selected)??null;
  const eventDraftDirty=eventTimeDirty||(newAccount?Boolean(label||opening||evidence.trim()||accountCurrency!=="USD"):Boolean(evidence.trim()||amount||quantity||price||fee!=="0"||tax!=="0"||kind!=="cash"||listing||reverseTarget||order!=="1"));
  const baseDraftLabel=depositDraftDirty&&eventDraftDirty?"账务及定存草稿":depositDraftDirty?"定存草稿":eventDraftDirty?"账务草稿":"";
  const financialDraftLabel=fileDraftState.dirty?`${baseDraftLabel?baseDraftLabel.slice(0,-2)+"及":""}文件草稿`:baseDraftLabel;
  const researchLabel=researchDraftDirty?`${financialDraftLabel?financialDraftLabel+"及":""}研究草稿`:financialDraftLabel;
  const valuationLabel=valuationDraftState.dirty?`${researchLabel?researchLabel+"及":""}估值与机会草稿`:researchLabel;
  const draftLabel=fundDraftDirty?`${valuationLabel?valuationLabel+"及":""}${registeredDraftLabels}`:valuationLabel;
  const exitDraftDirty = fundDraftDirty || valuationDraftState.dirty || researchDraftDirty || depositDraftDirty || eventDraftDirty || fileDraftState.dirty || Boolean(preview);
  useEffect(() => {
    onDraftStateChange?.({dirty:exitDraftDirty,uncertain:Boolean(preview&&confirmAttempted)||fundDraftUncertain||fileDraftState.uncertain||valuationDraftState.uncertain,label:draftLabel || (preview ? "账务预览" : ""),recoveryPage:preview&&confirmAttempted?"holdings":fileDraftState.uncertain?"holdings":uncertainRegisteredDraft?(uncertainRegisteredDraft.page??"funds"):valuationDraftState.uncertain?"valuation":undefined,recoveryLabel:preview&&confirmAttempted?"账务确认":fileDraftState.uncertain?"文件确认":uncertainRegisteredDraft?uncertainRegisteredDraft.label:valuationDraftState.uncertain?"估值与机会保存":undefined});
  }, [exitDraftDirty,fundDraftUncertain,fileDraftState.uncertain,valuationDraftState.uncertain,draftLabel,uncertainRegisteredDraft?.page,uncertainRegisteredDraft?.label,Boolean(preview),confirmAttempted,onDraftStateChange]);
  useEffect(() => {
    const security = securities.find(item => item.listing === listing);
    onEntryDraftChange?.(eventDraftDirty && unlocked && location && !preview && (newAccount || kind === "cash" || kind === "buy" || kind === "sell") ? {
      location, accountIds: accounts.map(account => account.id).sort(), newAccount, selected,
      accountCurrency: newAccount ? accountCurrency : accounts.find(account => account.id === selected)?.currency ?? "",
      security: (kind === "buy" || kind === "sell") && security ? { listing: security.listing, instrument: security.instrument, currency: security.currency } : undefined,
      label, opening, openingTime, kind, reverseTarget, listing, amount, order, quantity, price, fee, tax,
      time, settlement, evidence, eventTimeDirty,
    } : null);
  }, [eventDraftDirty, unlocked, location, preview, accounts, securities, newAccount, selected, accountCurrency,
    label, opening, openingTime, kind, reverseTarget, listing, amount, order, quantity, price, fee, tax,
    time, settlement, evidence, eventTimeDirty, onEntryDraftChange]);
  function clearEventDraft(){
    setKind("cash");setReverseTarget("");setListing("");setAmount("");setOrder("1");setQuantity("");setPrice("");setFee("0");setTax("0");setEvidence("");setLabel("");setOpening("");setAccountCurrency("USD");setOpeningTime(localTime(Date.now()-86400000));setTime(localTime(Date.now()));setSettlement(localTime(Date.now()));setEventTimeDirty(false);
  }
  function applyAccount(next:string){
    setPendingAccount(null);setPendingLock(false);setPendingCreateAccount(false);setSelected(next);setSnapshot(null);setNewAccount(false);setLastToken("");
    if(next)void run({action:"read",account:next},"已从加密库重建账本。");
  }
  function selectAccount(next:string){
    if(next===selected)return;
    if(fundDraftUncertain){setError("业务操作尚未完成，请先在原表单核对结果再切换账户。");return;}
    if(depositDraftDirty||eventDraftDirty||liabilityDraftDirty){setPendingAccount(next);return;}
    applyAccount(next);
  }
  function lockWorkspace(){
    if(preview&&confirmAttempted){setPendingLock(false);setError("账务确认结果尚不确定。请先读取本次确认回执，核实是否写账后再锁定。");onNavigate?.("holdings");return;}
    if(fundDraftUncertain){setPendingLock(false);setError(`${uncertainRegisteredDraft?.label??"基金草稿"}操作尚未核实。请先在原表单核对本次写入，再锁定工作区。`);onNavigate?.(uncertainRegisteredDraft?.page??"funds");return;}
    if(fileDraftState.uncertain){setPendingLock(false);setError("文件确认结果尚不确定。请先在文件导入与对账中读取当前文件的确认回执，核实是否写账后再锁定。");onNavigate?.("holdings");return;}
    if(exitDraftDirty){setPendingAccount(null);setPendingCreateAccount(false);setPendingLock(true);return;}
    void run({action:"close"},"已锁定。未确认预览已丢弃，已确认记录保留。");
  }
  function createAccount(){
    if(newAccount){onNavigate?.("holdings");return;}
    if(fundDraftUncertain){setError("业务操作尚未完成，请先核对结果再创建账户。");return;}
    if(depositDraftDirty||eventDraftDirty||liabilityDraftDirty){setPendingAccount(null);setPendingLock(false);setPendingCreateAccount(true);return;}
    applyNewAccount();
  }
  function applyNewAccount(){
    setPendingCreateAccount(false);setDepositDraftDirty(false);clearEventDraft();setSelected("");setSnapshot(null);setNewAccount(true);setError("");
    onNavigate?.("holdings");
  }
  return <AssetDisplaySessionProvider readonlyAnalysisScope={identity&&unlocked&&readonly?JSON.stringify([displayScope,location]):undefined} preferenceOwner={identityOwner??undefined} fundRequest={identity&&unlocked&&!readonly?readPanel:undefined} ibkrScreenshot={displayBootstrap?.ibkr_screenshot} funds={displayBootstrap?.fund_display_bootstrap} eastmoney={displayBootstrap?.broker_asset_snapshot} displayCache={displayCache} broker={displayBootstrap?.broker_display_bootstrap} brokerScope={brokerChannel?.scope} scope={privateDraftSession?.scope??identityOwner??''} active={!!identity&&unlocked&&!readonly}><PrivateDraftContext.Provider value={unlocked&&!readonly?privateDraftSession??null:null}><JournalDraftSnapshotContext.Provider value={fundDrafts}><JournalDraftContext.Provider value={registerFundDraft}><AssetMoreProvider active={page==='portfolio'} scope={(identityOwner??identity??'')+':'+location}><div className={`ledger-shell workspace-ledger${(page==='portfolio'||page==='funds')&&!platformRange.visible.length?' is-platform-range-empty':''}${sourceFileMode?" is-source-file":""}${identity&&page==="holdings"?" ledger-account-workspace":""}`}>
    {identity&&unlocked&&!readonly&&(page==="portfolio"||page==="funds")&&<PortfolioTotalSummary key={privateDraftSession?.scope??identityOwner??""}/>}
    {privateDraftSession?.economicRequest&&unlocked&&!readonly&&economicCheckpoint.notice&&<p role="status">{economicCheckpoint.notice}</p>}
    {!homePresentation && !["research","valuation","opportunities","journal"].includes(page??"") && page!=="funds" && page!=="portfolio" && (page!=="holdings"||!identity) && <header><span className="brand">南枫智投</span><h1>{page ? workspaceNavigation.find(item => item.id === page)?.label : identity ? `${identity} 的财务账本` : "本地隔离账本"}</h1><p>{identity ? "按原币重建 · 文件审阅 · 独立加密备份" : "USD 账户 · SYN 虚构证券 · 手工事件演练"}</p></header>}
    {identity&&page==="holdings"&&!sourceHasReturn&&onNavigate&&<WorkspaceSectionHeading className="ledger-account-heading" title="账户与来源" backLabel="返回资产" onBack={()=>onNavigate("portfolio")}/>}
    {(!identity || page === "settings") && <div className="ledger-notice">{identity ? "此账本绑定当前已认证身份；在线逐次验证会话，离线逐次检查本机授权。证券身份须明确映射，按账户原币展示；缺汇率不生成跨币总额。请仅使用隔离样本。" : "使用系统密钥解锁独立工程库；不代表身份登录，请勿输入真实账户资料。"}</div>}
    {identity && page === "settings" && <SettingsDataPortal><section className="settings-card vault-status-workspace workspace-form-layout" aria-label="本地资料库状态">
      <h2>本地资料库与安全</h2>
      <WorkspaceRecordFields rows={[["当前身份",identity],["资料库状态",unlocked ? readonly ? "已打开 · 只读恢复工作区" : "已打开 · 可写" : "已锁定"],["账户数量",unlocked ? `${accounts.length} 个` : "锁定后不可读取"]]}/>
      <details className="vault-location-details"><summary>本地存储位置</summary><p className="vault-location">{unlocked && location ? location : "锁定后不展示；请重新打开已有资料库"}</p></details>
      <p className="hint">状态来自当前身份的财务库回执；未取得回执时不表示资料已打开。备份与恢复操作请在下方独立审阅。</p>
      {unlocked && <WorkspaceFormActions><button type="button" aria-label="锁定当前资料库" disabled={busy} onClick={lockWorkspace}>锁定当前资料库</button></WorkspaceFormActions>}
      <DatabaseHealthPanel key={location || 'locked'} scope={`${identity}:${location}`} unlocked={unlocked} blocked={busy} request={readPanel} />
    </section></SettingsDataPortal>}
    {identity && ((page === "holdings") || page === "settings") && <SettingsSourcePortal enabled={page === "settings" || sourceHasReturn}><SourceSettingsPanel key={location || 'locked'} active={!sourceHasReturn} unlocked={unlocked} accounts={accounts} files={files} request={readPanel} onOpenAccounts={() => onNavigate?.("holdings")} onOpenFile={onNavigate && unlocked && !readonly ? id=>{setFileNavigation({id,revision:++fileNavigationRevision.current});onNavigate("holdings")} : undefined} onOpenFunds={() => onNavigate?.("funds")} /></SettingsSourcePortal>}
    <SettingsDataPortal><WorkspacePanel active={show("settings")}>
      {identity && unlocked && !readonly && page === "settings" && <BackupPanel key={location} request={async operation => { const result = await run(operation, "加密备份操作完成。", true); if (!result) throw new Error("备份操作未完成，请查看账本提示。"); return result; }} />}
      {identity && <RecoveryPanel owner={identityOwner} candidate={unlocked && readonly && location ? location.split(/[\\/]/).pop() ?? null : null} blocked={busy} request={async operation => { const result = await run(operation, "恢复工作区操作完成。", true); if (!result) throw new Error("恢复操作未完成，请查看账本提示。"); return result; }} />}
    </WorkspacePanel></SettingsDataPortal>
    {available === false && <p role="status">请使用 Windows foundation-probe 工程构建打开此页面，浏览器预览不能读写账本。</p>}
    <WorkspacePanel key="CurrencySummaryPanel" active={show("portfolio")}>{identity&&unlocked&&<CurrencySummaryPanel onScopeProtectionChange={value=>protectFundWorkflow('scope',value)} owner={identityOwner} key={"currency:"+location} accounts={accounts} reportCurrency={reportCurrency} revision={reportRevision} autoRead={page==="portfolio"&&reportWritesPending===0} receiptAccounts={page==="portfolio"?portfolioReceiptAccounts:null} onOpenPortfolio={accountId=>{if(accountId)selectAccount(accountId);onNavigate?.("portfolio")}} onOpenTerminal={busy||!!preview?undefined:accountId=>{if(!accounts.some(account=>account.id===accountId))return;selectAccount(accountId);onNavigate?.("holdings")}} onOpenAccount={busy||!!preview?undefined:accountId=>{if(!accounts.some(account=>account.id===accountId))return;if(accountId===selected)void run({action:"read",account:accountId},"已重新读取该账户原币账本。");else selectAccount(accountId);onNavigate?.("holdings")}} onOpenMarket={busy||!!preview?undefined:accountId=>{if(!accounts.some(account=>account.id===accountId))return;selectAccount(accountId);onNavigate?.("market")}} onOpenFunds={()=>onNavigate?.("funds")} onOpenActivityCashSource={onNavigate&&unlocked&&!readonly?target=>{setFileNavigation({id:target.fileId,raw_sha256:target.rawSha256,source_line:target.sourceLine,revision:++fileNavigationRevision.current});onNavigate("holdings")}:undefined} readonly={readonly} request={async operation=>{
      if(isBackgroundRead(String(operation.action)))return readPanel(operation);
      const r=await run(operation,"跨币汇总操作完成。",true);
      if(!r)throw new Error("跨币汇总操作未完成，请查看账本错误。");
      return r;
    }}/>}</WorkspacePanel>
    {page === "overview" && !unlocked && renderHome?.({ locked: true })}
    {!unlocked ? (identity&&(page==="portfolio"||page==="funds") ? (error&&!busy?<section className="workspace-form-layout"><h2>资产暂时未能打开</h2><WorkspaceFormActions><button type="button" onClick={()=>void openLedger(false)}>重新打开资产</button></WorkspaceFormActions></section>:null) : identity&&busy ? null : <SettingsDataPortal enabled={page==="settings"}><section><h2>进入加密工作区</h2><p>已有库会保留原数据。缺失密钥或库损坏时将停止，不会重新初始化覆盖。</p><div className="actions">
      <button disabled={!available || busy} onClick={() => void openLedger(false)}>{identity ? "重新打开当前身份账本" : "解锁已有工程库"}</button>
      <button className="secondary" disabled={!available || busy} onClick={() => void openLedger(true)}>{identity?"首次使用：明确创建身份账本":"创建并进入独立工程库"}</button>
    </div></section></SettingsDataPortal>) : <>
      {!homePresentation && !["research","valuation","opportunities","journal","funds"].includes(page??"") && <AssetMoreContent><details hidden={sourceFileMode} className="asset-maintenance" aria-label="账户与录入管理" open={page !== "portfolio" || undefined}><summary hidden={page !== "portfolio"}>账户与录入管理</summary><section className="ledger-toolbar workspace-form-layout"><label>当前账户<select aria-label="当前账户" disabled={busy || !!preview} value={selected} onChange={e => selectAccount(e.target.value)}><option value="">选择账户</option>{accounts.map(a => <option key={a.id} value={a.id}>{a.label} · {a.currency}</option>)}</select></label>
        <WorkspaceFormActions><button className="secondary" disabled={readonly || busy || !!preview} onClick={createAccount}>新建账户</button>
        <button className="secondary" disabled={busy || !!preview || !selected} onClick={() => void run({ action: "read", account: selected }, "已重新计算。")}>刷新账本</button>
        <button className="secondary" disabled={busy} onClick={lockWorkspace}>锁定工作区</button></WorkspaceFormActions>
      </section></details></AssetMoreContent>}
      {pendingAccount!==null&&<section className="ledger-notice workspace-form-layout" role="alert"><p>{draftLabel}尚未保存。切换账户会丢弃当前输入；已确认记录仍在加密库。</p><button type="button" disabled={busy||!!preview} onClick={()=>setPendingAccount(null)}>继续编辑当前账户</button><button type="button" disabled={busy||!!preview} onClick={()=>{setDepositDraftDirty(false);clearEventDraft();applyAccount(pendingAccount)}}>丢弃{draftLabel}并切换账户</button></section>}
      {pendingLock&&<section className="ledger-notice workspace-form-layout" role="alert"><p>{draftLabel}尚未保存。锁定工作区会丢弃当前输入；已确认记录仍在加密库。</p><button type="button" disabled={busy} onClick={()=>{setPendingLock(false);if(fileDraftState.dirty)onNavigate?.("holdings");else if(valuationDraftState.dirty)onNavigate?.("valuation");else if(researchDraftDirty)onNavigate?.("research")}}>{fileDraftState.dirty?"继续审阅文件":valuationDraftState.dirty?"继续编辑估值与机会":researchDraftDirty?"继续编辑研究":"继续编辑当前账户"}</button><button type="button" disabled={busy} onClick={()=>{setPendingLock(false);void run({action:"close"},"已锁定。未确认预览与草稿已丢弃，已确认记录保留。")}}>丢弃{draftLabel}并锁定工作区</button></section>}
      {pendingCreateAccount&&<section className="ledger-notice workspace-form-layout" role="alert"><p>{draftLabel}尚未保存。新建账户会丢弃当前账户的输入；已确认记录仍在加密库。</p><button type="button" disabled={busy} onClick={()=>setPendingCreateAccount(false)}>继续编辑当前账户</button><button type="button" disabled={busy} onClick={applyNewAccount}>丢弃{draftLabel}并新建账户</button></section>}
      {lastToken && (!homePresentation || Boolean(preview && confirmAttempted)) && <div className="ledger-receipt"><span>上次确认可核对。若曾中断或未收到结果，请先读取回执。</span><button className="secondary" disabled={busy || !!preview && !confirmAttempted} onClick={() => void run({ action: "receipt" }, "已读取上次确认。")}>读取上次确认回执</button></div>}
      <WorkspacePanel active={show("overview", "holdings") && !sourceFileMode}>
      {page === "overview" && (renderHome ? renderHome({ locked: false, marketSignals: identityOwner && <HomeMarketSignals owner={identityOwner} request={readPanel}/>, aiSignals: identityOwner && <HomeAiSignals owner={identityOwner} request={readPanel}/>, reminders: <HomeDuePanel key={"home-due:"+location} request={readPanel} accounts={accounts} onOpenAlerts={()=>onNavigate?.("alerts")}/> }) : <section aria-label="已解锁私人任务来源">{identityOwner&&<HomeMarketSignals owner={identityOwner} request={readPanel}/>} {identityOwner&&<HomeAiSignals owner={identityOwner} request={readPanel}/>} <HomeDuePanel key={"home-due:"+location} request={readPanel} accounts={accounts} onOpenAlerts={()=>onNavigate?.("alerts")}/></section>)}
      {page === "holdings" && <section aria-label="真实账户概览">
        <h2>账户概览</h2><WorkspaceRecordFields rows={[["本地账户",`${accounts.length} 个`],["账本状态",snapshot?"已读取当前账户原币记录":"尚未读取账户账本"]]}/>
        <details className="ledger-account-basis"><summary>账户数据与估算口径</summary><p>数据来自当前身份的加密账本。{snapshot ? "下方是已确认记录重建的当前账户原币结果。" : "选择账户后读取已确认现金与持仓；未读取不等于余额为零。"}尚未核验行情和汇率时不生成资产总额或收益曲线。</p></details>
        {!accounts.length && <p>还没有账户。先建立账户与期初，再导入并确认来源资料。</p>}
        {accounts.length > 1 && <div className="ledger-account-list" aria-label="选择首页账户">{accounts.map(account => <button type="button" className="secondary" key={account.id} disabled={busy || !!preview} aria-current={selected === account.id ? "true" : undefined} onClick={() => void run({ action: "read", account: account.id }, "已从加密库重建所选账户。")}>{account.label} · {account.currency}</button>)}</div>}
        {!snapshot && accounts.length > 0 && <p>尚未选择账户，请在上方选择。</p>}
        {onNavigate&&!readonly&&<button type="button" disabled={busy||!!preview} onClick={event=>{const picker=event.currentTarget.closest(".ledger-shell")?.querySelector<HTMLSelectElement>('[aria-label="已保存来源"]');if(!picker||picker.disabled){setMessage("来源选择暂不可用，请先核对当前文件操作。");return;}picker.scrollIntoView({block:"center"});picker.focus({preventScroll:true});}}>查看已归档来源</button>}
      </section>}
      {page==="holdings"&&tradeTarget&&<><button type="button" disabled={busy} onClick={()=>void run({action:"read",account:tradeTarget.accountId},"已重新读取原成交账户。")}>重新读取原成交账户</button>{snapshot&&!preview?<TradeProvenanceCard snapshot={snapshot} accountId={tradeTarget.accountId} tradeId={tradeTarget.tradeId} onOpenSource={(fileId,sourceLine)=>setSourceTarget({fileId,sourceLine})}/>:<p role="status">尚未读取原成交账户的可核对账本，或当前有未完成预览；不会以旧账本或预览代替原成交。</p>}{sourceTarget&&snapshot?.account.id===tradeTarget.accountId&&!preview&&<LinkedTradeSource target={sourceTarget} request={async operation=>{const r=await run(operation,"已读取原成交来源文件。",true);if(!r)throw new Error("来源文件未返回");return r;}}/>}</>}
      {snapshot && !preview && page !== "overview" && <section aria-label="当前账本" className={page==="holdings"?"ledger-holdings-card":undefined}><h2>{snapshot.account.label} · 当前账本</h2><div className="ledger-holdings-grid"><div className="ledger-holdings-table"><Figures snapshot={snapshot} onOpenResearch={instrument=>{if(!securities.some(s=>s.instrument===instrument)){setMessage("该持仓证券尚无当前身份可核对的研究映射，未跳转。");return}setHoldingResearchTarget(current=>({instrument,revision:(current?.revision??0)+1}));onNavigate?.("research")}} /></div>{page==="holdings"&&<aside className="ledger-holdings-inspector"><h3>账户信息</h3><dl><dt>账户</dt><dd>{snapshot.account.label}</dd><dt>原币</dt><dd>{snapshot.account.currency}</dd><dt>账本时点</dt><dd>{displayTime(snapshot.as_of_ms)}</dd><dt>已确认现金记录</dt><dd>{snapshot.cash_events.length} 条</dd><dt>已确认成交</dt><dd>{snapshot.trades.length} 条</dd></dl><p>这里仅展示当前身份已确认账本；行情与汇率缺失时，市值和跨币总额保持 未知。</p></aside>}</div><details className="ledger-account-records"><summary>期初依据与已确认记录（{snapshot.cash_events.length + snapshot.trades.length} 条）</summary><LedgerRecordHistory snapshot={snapshot} scope={JSON.stringify([identityOwner,location,snapshot.account.id])} active={page === "holdings" && !sourceFileMode} formatTime={displayTime}/></details></section>}
      </WorkspacePanel>
      <WorkspacePanel active={show("holdings") && (!sourceFileMode || !!preview)}>
      {!readonly && !preview && (newAccount || selected) && <section className="ledger-entry-card workspace-form-layout" aria-label="账户与事件录入"><h2>{newAccount ? "建立账户与明确期初" : "录入事件"}</h2><form onSubmit={e => { e.preventDefault(); previewInput(); }}><fieldset disabled={busy}><WorkspaceFormSection title={newAccount?"账户与期初":"事件内容"}>
        {newAccount ? <><label>账户名称<input required maxLength={40} value={label} onChange={e => setLabel(e.target.value)} /></label>{identity && <label>账户原币<select aria-label="账户原币" value={accountCurrency} onChange={e=>{setAccountCurrency(e.target.value);setEventTimeDirty(true)}}>{["CNY","USD","HKD","EUR","JPY","GBP","CAD","AUD","SGD"].map(c=><option key={c}>{c}</option>)}</select></label>}<label>明确期初现金 · {activeCurrency}<input required inputMode="decimal" value={opening} onChange={e => setOpening(e.target.value)} /></label><label>期初时点<WorkspaceDateTimeField required type="datetime-local" value={openingTime} onChange={e => {setOpeningTime(e.target.value);setEventTimeDirty(true)}} /></label></> : <>
          <label>事件类型<select aria-label="事件类型" value={kind} onChange={e => {setKind(e.target.value);setReverseTarget("")}}><option value="cash">现金增加 / 减少</option><option value="reverse_cash">冲正人工现金记录</option><option value="reverse_trade">冲销人工成交</option><option value="buy">买入证券</option><option value="sell">卖出证券</option></select></label>
          {(kind === "buy" || kind === "sell") && identity && <label>证券映射<select aria-label="证券映射" required value={listing} onChange={e=>setListing(e.target.value)}><option value="">请选择</option>{securities.filter(s=>s.currency===activeCurrency).map(s=><option key={s.listing} value={s.listing}>{s.symbol} · {s.venue} · {s.name}</option>)}</select></label>}
          {kind === "reverse_trade" ? <label>原成交记录<select aria-label="原成交记录" required value={reverseTarget} onChange={e=>setReverseTarget(e.target.value)}><option value="">请选择当前有效的人工成交</option>{snapshot?.trades.filter(t=>snapshot.reversible_trade_ids.includes(t.id)).map(t=><option key={t.id} value={t.id}>{t.side==="buy"?"买入":"卖出"} · 数量 {t.quantity} · {displayTime(t.trade_ms)} · {t.id}</option>)}</select><small>保留原记录并重算现金与持仓；若后续卖出因此超卖，预览将拒绝，不自动改其他成交。</small></label> : kind === "reverse_cash" ? <label>原现金记录<select aria-label="原现金记录" required value={reverseTarget} onChange={e=>setReverseTarget(e.target.value)}><option value="">请选择当前有效的人工现金记录</option>{snapshot?.cash_events.filter(e=>snapshot.reversible_cash_ids.includes(e.event.id)).map(e=><option key={e.event.id} value={e.event.id}>{e.event.action.fact?.amount} {activeCurrency} · {displayTime(e.event.action.fact!.effective_ms)} · {e.event.id}</option>)}</select><small>冲正保留原文和原记录，撤回其现金影响；不产生新的收支。</small></label> : kind === "cash" ? <label>现金变化 · {activeCurrency}（支出填负数）<input required inputMode="decimal" value={amount} onChange={e => setAmount(e.target.value)} /></label> : <><label>数量<input required inputMode="decimal" value={quantity} onChange={e => setQuantity(e.target.value)} /></label><label>成交单价 · {activeCurrency}<input required inputMode="decimal" value={price} onChange={e => setPrice(e.target.value)} /></label><label>费用 · {activeCurrency}<input required inputMode="decimal" value={fee} onChange={e => setFee(e.target.value)} /></label><label>税金 · {activeCurrency}<input required inputMode="decimal" value={tax} onChange={e => setTax(e.target.value)} /></label><label>交收时点<WorkspaceDateTimeField required type="datetime-local" value={settlement} onChange={e => {setSettlement(e.target.value);setEventTimeDirty(true)}} /></label></>}
          {kind !== "reverse_cash" && kind !== "reverse_trade" && <label>事件时点<WorkspaceDateTimeField required type="datetime-local" value={time} onChange={e => {setTime(e.target.value);setEventTimeDirty(true)}} /></label>}
          {kind === "cash" && <label>同一时点的明确顺序<input required type="number" min="1" max="4294967295" step="1" value={order} onChange={e => setOrder(e.target.value)} /></label>}
        </>}
        <label className="wide">来源依据（人工说明）<input required maxLength={100} value={evidence} onChange={e => setEvidence(e.target.value)} /></label>
      </WorkspaceFormSection><p className="hint">日期使用本机时区 {Intl.DateTimeFormat().resolvedOptions().timeZone}；金额按输入原值传给程序，不在页面舍入。现金事件请勿重复填写买卖交收金额。</p><WorkspaceFormActions><button type="submit">生成预览</button></WorkspaceFormActions></fieldset></form></section>}
      {preview && <section className="ledger-preview ledger-entry-card workspace-form-layout" aria-label="确认预览"><h2>{confirmAttempted ? "确认结果待核对" : "确认预览 · 尚未写入"}</h2>{confirmAttempted && <p>请核对本次回执或重试同一确认。若程序中断，重开后先读取上次确认回执，勿重新录入同一事件。</p>}<p>{preview.result.account.label} · {preview.input.kind === "account" ? "建立账户与期初" : preview.input.kind === "cash" ? "现金事件" : preview.input.kind === "reverse_cash" ? "冲正人工现金记录（保留原记录）" : preview.input.kind === "reverse_trade" ? "冲销人工成交（非新买卖，保留原记录）" : "证券交易"}</p>
        {preview.input.kind === "trade" && (() => { const projected = preview.result.trades.find(trade => trade.id === preview.token); const mapped = preview.result.securities.find(security => security.listing === projected?.listing); return mapped && <p>本次证券映射：{mapped.symbol} · {mapped.venue} · {mapped.name}（{mapped.currency}）</p>; })()}
        <WorkspaceRecordFields rows={Object.entries(preview.input).filter(([k]) => !["account", "kind"].includes(k)).map(([k,v]) => [({ target:"原记录 ID", currency:"账户原币", listing:"证券映射", instrument:"证券标识", label:"账户名称", opening:`期初现金 ${activeCurrency}`, opening_ms:"期初时点", order:"同一时点的明确顺序", amount:`现金变化 ${activeCurrency}`, effective_ms:"事件时点", side:"交易方向", quantity:"数量", price:`单价 ${activeCurrency}`, fee:`费用 ${activeCurrency}`, tax:`税金 ${activeCurrency}`, trade_ms:"交易时点", settlement_ms:"交收时点", evidence:"来源依据" } as Record<string,string>)[k] ?? k, k.endsWith("_ms") ? displayTime(Number(v)) : v === "buy" ? "买入" : v === "sell" ? "卖出" : String(v)] as const)}/>
        <h3>确认后的预计结果</h3><Figures snapshot={preview.result} />
        <label className="review-check"><input type="checkbox" checked={confirmed} disabled={busy} onChange={e => setConfirmed(e.target.checked)} />我已核对来源、时间、金额和范围，确认追加此记录。</label><WorkspaceFormActions><button disabled={busy || !confirmed} onClick={() => void run({ action: "confirm", token: preview.token }, "已确认并持久化，结果已从事件重建。")}>确认写入</button><button className="secondary" disabled={busy || confirmAttempted} onClick={() => void run({ action: "cancel", token: preview.token }, "已取消，金融记录未改变。")}>取消预览</button></WorkspaceFormActions>
      </section>}
      </WorkspacePanel>
    </>}
    <WorkspacePanel key="FileFlow" active={show("holdings", "settings")}>{restoreFilePendingConfirmation&&!filePendingEligible&&unlocked&&<p role="alert">原文件确认结果仍待核对；当前资料库或账户集合与原提交不匹配，文件操作已锁定。请回到原身份资料库读取原确认回执。</p>}{identity && unlocked && !readonly && (!restoreFilePendingConfirmation||filePendingEligible) && <FileFlow key={"files:"+location} accounts={accounts} securities={securities} files={files} revision={reportRevision} requestedFile={fileNavigation} onRequestedFileHandled={revision=>setFileNavigation(current=>current?.revision===revision?null:current)} onDraftStateChange={setFileDraftState} onRecoveryDraftChange={draft=>onFileRecoveryDraftChange?.(draft&&unlocked&&location?{...draft,location,accountIds:accounts.map(account=>account.id).sort()}:null)} restoreRecoveryDraft={fileDraftEligible?restoreFileRecoveryDraft:null} onRecoveryDraftRestored={onFileRecoveryDraftRestored} onPendingConfirmationChange={pending=>onFilePendingConfirmationChange?.(pending&&unlocked&&location?{...pending,location,accountIds:accounts.map(account=>account.id).sort()}:null)} restorePendingConfirmation={filePendingEligible?restoreFilePendingConfirmation:null} onOpenHoldingSource={file=>{setActivityHoldingTarget({fileId:file.id,rawSha256:file.raw_sha256,name:file.name,revision:++activityHoldingRevision.current});onNavigate?.("holdings")}} onOpenAccount={busy||!!preview?undefined:accountId=>{selectAccount(accountId);if(accountId===selected)void run({action:"read",account:accountId},"已从确认回执重新读取该账户原币账本。");onNavigate?.("holdings")}} onOpenPortfolio={busy||!!preview?undefined:accountIds=>{setPortfolioReceiptAccounts({ids:accountIds.filter(id=>accounts.some(account=>account.id===id)),revision:++portfolioReceiptRevision.current});onNavigate?.("portfolio")}} onOpenTrade={target=>{setTradeTarget(target);setSourceTarget(null);setSnapshot(null);onNavigate?.("holdings");void run({action:"read",account:target.accountId},"已读取该确认回执对应的精确成交账户。");}} request={async operation=>{
      if(operation.action==="activity_cash_compare"||operation.action==="activity_cash_mapping")return readPanel(operation);
      if(["activity_cash_import_preview","activity_cash_import_receipt","activity_cash_import_cancel"].includes(String(operation.action)))return readPanel(operation);
      const r=await run(operation,"操作已完成。");
       if(!r)throw new Error("操作未完成，请查看账本错误并重试。");
       if(operation.action==="file_receipt"&&r.file_receipt&&r.file_receipt.file_id===operation.file_id&&(!pendingFileConfirmation.current||r.file_receipt.review_id===pendingFileConfirmation.current.reviewId)&&selected){
         const restored=await run({action:"read",account:selected},"已按确认回执重新读取当前账户。");
         if(restored?.snapshot?.account.id!==selected){setSelected(selected);setSnapshot(null);}
       }
       if(operation.action==="file_confirm"&&r.file_receipt&&r.file_receipt.review_id===operation.review_id&&r.file_receipt.file_id===preparedFileReview.current?.fileId&&selected&&r.snapshot?.account.id!==selected&&r.accounts.some(account=>account.id===selected)){
        const restored=await run({action:"read",account:selected},"已重新读取原选择的账户。");
        if(!restored){setSelected(selected);setSnapshot(null);}
      }
      return r;
    }} />}</WorkspacePanel>
    <WorkspacePanel key="SecurityRevisionPanel" active={show("holdings", "settings") && !sourceFileMode}>{identity&&unlocked&&<SecurityRevisionPanel owner={identityOwner} key={"security-revision:"+location} readonly={readonly} securities={securities} request={async operation=>{const r=await run(operation,"证券身份版本操作完成。");if(!r)throw new Error("证券身份版本操作失败，请查看账本提示。");return r;}}/>}</WorkspacePanel>
    <SettingsSessionPortal><WorkspacePanel key="SessionSchedulerSettings" active={show("settings")}>{identity&&unlocked&&<SessionSchedulerSettings platform={platform} key={"scheduler-settings:"+location} owner={identityOwner} request={async operation=>{if(operation.action==="watch_scheduler_state")return readPanel(operation);const r=await run(operation,"会话调度状态已读取。",true);if(!r)throw Error("会话调度请求失败，请先重新读取状态。");return r;}}/>}</WorkspacePanel></SettingsSessionPortal>
    {readonly&&<p role="status">当前为独立恢复工作区，只读审阅；当前账本未替换。</p>}
    <AssetMoreContent><details className="asset-maintenance" aria-label="定存与负债管理" hidden={!show("portfolio")} open={Boolean(termDepositTarget) || undefined}><summary>定存与负债管理</summary>
    <WorkspaceSectionTabs label="资产维护分类" items={["定存","负债","负债现金配对"]} value={maintenanceTab} onChange={setMaintenanceTab}/>
    <WorkspacePanel key="LiabilityPanel" active={show("portfolio")&&maintenanceTab==="负债"}>{identity&&unlocked&&selectedAccount&&<LiabilityPanel embedded key={"liabilities:"+location+":"+selectedAccount.id} account={selectedAccount} readonly={readonly} request={async operation=>{const r=await run(operation,"负债操作已完成。");if(!r)throw new Error("负债操作失败，请查看账本提示。");return r;}}/>}</WorkspacePanel>
    <WorkspacePanel key="TermDepositPanel" active={show("portfolio")&&maintenanceTab==="定存"}>{identity&&unlocked&&selectedAccount&&<TermDepositPanel key={"term-deposits:"+location+":"+selectedAccount.id} account={selectedAccount} readonly={readonly} onProtectionChange={value=>protectFundWorkflow('term',value)} active={show("portfolio")&&maintenanceTab==="定存"} target={termDepositTarget} onDraftChange={setDepositDraftDirty} onRecoveryDraftChange={draft=>onTermRecoveryDraftChange?.(draft&&unlocked&&location?{...draft,location,accountIds:accounts.map(account=>account.id).sort(),accountId:selectedAccount.id,accountCurrency:selectedAccount.currency}:null)} restoreRecoveryDraft={termDraftEligible&&restoreTermRecoveryDraft?.accountId===selectedAccount.id?restoreTermRecoveryDraft:null} onRecoveryDraftRestored={onTermRecoveryDraftRestored} request={async (operation,validateResponse)=>{if(isBackgroundRead(String(operation.action)))return readPanel(operation);const action=String(operation.action);const message=["term_deposit_funding_preview","term_deposit_imported_funding_preview","term_deposit_settlement_correction_preview","term_deposit_imported_settlement_correction_preview"].includes(action)?"定存更正预览已生成，尚未写入。":["term_deposit_funding_cancel","term_deposit_imported_funding_cancel","term_deposit_settlement_correction_cancel","term_deposit_imported_settlement_correction_cancel"].includes(action)?"定存更正预览已取消。":"定期存款记录已更新。";const r=await run(operation,message,true,validateResponse);if(!r)throw new Error("定期存款操作失败，请查看账本提示。");return r;}}/>}</WorkspacePanel>
    <WorkspacePanel key="LiabilityCashPanel" active={show("portfolio")&&maintenanceTab==="负债现金配对"}>{identity&&unlocked&&selectedAccount&&<LiabilityCashPanel embedded key={"liability-cash:"+location+":"+selectedAccount.id} account={selectedAccount} readonly={readonly} request={async operation=>{const r=await run(operation,"负债现金配对操作已完成。");if(!r)throw new Error("负债现金配对失败，请查看账本提示。");return r;}}/>}</WorkspacePanel>
    </details></AssetMoreContent>
    <WorkspacePanel key="TradeCashPanel" active={show("holdings") && !sourceFileMode}>{identity&&unlocked&&selectedAccount&&<TradeCashPanel key={"trade-cash:"+location+":"+selectedAccount.id} account={selectedAccount} readonly={readonly} request={async operation=>{const r=await run(operation,"成交现金配对操作已完成。");if(!r)throw new Error("成交现金配对失败，请查看账本提示。");return r;}}/>}</WorkspacePanel>
    <WorkspacePanel key="SourceHistory" active={show("holdings") && !sourceFileMode}>{identity&&unlocked&&<SourceHistory key={"sources:"+location} request={async operation=>{const r=await run(operation,"历史记录已读取。");if(!r)throw new Error("读取失败，请查看账本提示。");return r;}}/>}</WorkspacePanel>
    <WorkspacePanel key="HoldingsFlow" active={show("holdings")}>{identity&&unlocked&&<HoldingsFlow key={"holdings:"+location} accounts={accounts} securities={securities} readonly={readonly} requestedActivitySource={activityHoldingTarget} request={async operation=>{if(operation.action==="activity_cash_mapping")return readPanel(operation);const r=await run(operation,"持仓核对操作完成。");if(!r)throw new Error("操作未完成，请查看账本提示。");return r;}}/>}</WorkspacePanel>
    <WorkspacePanel key="SyncPanel" active={show("settings")}>{identity&&unlocked&&<SyncPanel key={"sync:"+location} readonly={readonly} securities={securities} request={async operation=>{const r=await run(operation,"本地同步动作完成。");if(!r)throw new Error("同步动作未完成，请查看账本错误。");return r;}}/>}</WorkspacePanel>
    <WorkspacePanel key="WatchPanel" active={show("market", "alerts")}>{identity&&unlocked&&<WatchPanel key={"watch:"+location} inbox={page==="alerts"} notificationTarget={notificationTarget} readonly={readonly} securities={securities} request={async operation=>{if(operation.action==='watch_view')return readPanel(operation);const r=await run(operation,"本地观察动作完成。",true);if(!r)throw new Error("观察动作未完成，请查看账本错误。");return r;}}/>}</WorkspacePanel>

    {identity&&unlocked&&page==="alerts"&&<ReviewDuePanel key={"review-due:"+location} request={readPanel} readonly={readonly} onOpenReview={id=>{setReviewTargetId(id);setReviewTargetRevision(n=>n+1);onNavigate?.("journal")}}/>}
    {identity&&unlocked&&page==="alerts"&&<DecisionDuePanel key={"decision-due:"+location} request={readPanel} readonly={readonly} onOpenDecision={id=>{setDecisionTargetId(id);setDecisionTargetRevision(n=>n+1);onNavigate?.("journal")}}/>}
    {identity&&unlocked&&page==="alerts"&&<SellFollowupDuePanel key={"sell-due:"+location} request={readPanel} readonly={readonly} onOpenCandidate={id=>{setSellCandidateTargetId(id);setSellCandidateTargetRevision(n=>n+1);onNavigate?.("journal")}}/>}
    {identity&&unlocked&&page==="alerts"&&<MeetingDuePanel key={"meeting-due:"+location} request={readPanel} readonly={readonly} onOpenCandidate={item=>{setMeetingTarget({id:item.id,planId:item.planId,index:item.index});setMeetingTargetRevision(n=>n+1);onNavigate?.("journal")}}/>}
    {identity&&unlocked&&page==="alerts"&&<FundSettlementAlertPanel key={"fund-settlement-due:"+location} request={readPanel} readonly={readonly} onOpenReceipt={id=>{setFundSettlementTarget(previous=>({id,revision:(previous?.revision??0)+1}));onNavigate?.("funds")}}/>}
    {identity&&unlocked&&page==="alerts"&&<TermDepositDuePanel key={"term-deposit-due:"+location} request={readPanel} accounts={accounts} onOpen={item=>{setTermDepositTarget(previous=>({accountId:item.accountId,id:item.depositId,revision:(previous?.revision??0)+1}));selectAccount(item.accountId);onNavigate?.("portfolio")}}/>}
    <WorkspacePanel key="MarketToolRegistry" active={show("market")}>{identity&&unlocked&&<MarketToolRegistry key={"market-tools:"+location} active={show("market")} readonly={readonly} request={async operation=>{if(operation.action==="market_tool_notes")return readPanel(operation);const result=await run(operation,"",true);if(!result)throw new Error("工具登记未完成，请重新读取本地状态。");return result;}}/>}</WorkspacePanel>
    <WorkspacePanel key="MarketInsightPanel" active={show("market")}>{identity&&unlocked&&<MarketInsightPanel key={"market-insights:"+location} active={show("market")} readonly={readonly} securities={securities} onResearchHandoff={insight=>{setMarketInsightSeed(insight);onNavigate?.("research")}} request={async operation=>{if(operation.action==="market_insight_list")return readPanel(operation);const r=await run(operation,"市场线索操作已保存。");if(!r)throw new Error("市场线索操作未完成，请查看账本错误。");return r;}}/>}</WorkspacePanel>
    <SettingsAiPortal><WorkspacePanel key="AiPanel" active={show("settings")}>{identity&&unlocked&&<><AiPanel settingsOnly owner={identityOwner} key={"ai:"+location+":"+aiExecutionEnabled} readonly={readonly||!aiExecutionEnabled} settingsReadonly={readonly} securities={securities} request={async operation=>{const r=await run(operation,"本地AI动作完成。");if(!r)throw new Error("AI动作未完成，请查看账本错误。");return r;}}/></>}</WorkspacePanel></SettingsAiPortal>
    <WorkspacePanel key="ValuationPanel" active={show("valuation", "opportunities")}>{identity&&unlocked&&<ValuationPanel frozenValuationRequest={frozenValuationRequest} onReturnToJournal={()=>{const id=frozenValuationRequest?.target.decisionId;if(id){setDecisionTargetId(id);setDecisionTargetRevision(n=>n+1);}onNavigate?.("journal")}} confirmedLayout={page==="valuation"} opportunityLayout={page==="opportunities"} active={show("valuation", "opportunities")} ordinarySecurityTarget={privateValuationTarget} key={"valuation:"+location} readonly={readonly} onDraftStateChange={setValuationDraftState} securities={securities} onDecisionHandoff={seed=>{setDecisionSeed(seed);onNavigate?.("journal")}} request={async operation=>{if(isBackgroundRead(String(operation.action)))return readPanel(operation);const r=await run(operation,"估值审阅操作完成。",true);if(!r)throw new Error("估值操作未完成，请查看账本错误。");return r;}}/>}</WorkspacePanel>
    <WorkspacePanel key="ResearchPanel" active={show("research", "journal")}>{identity&&unlocked&&<ResearchPanel onOpenValuation={target=>{if(target.owner!==identityOwner)return;setFrozenValuationRequest(current=>({target,revision:(current?.revision??0)+1}));onNavigate?.(target.opportunity?"opportunities":"valuation")}} onValuationContext={linkPrivateResearch} key={"research:"+location} readonly={readonly} resumeActive={page==="research"} onDraftChange={setResearchDraftDirty} securities={securities} journal={page==="journal"} decisionSeed={decisionSeed} holdingResearchTarget={holdingResearchTarget} marketInsightSeed={marketInsightSeed} reviewTargetId={reviewTargetId} reviewTargetRevision={reviewTargetRevision} decisionTargetId={decisionTargetId} decisionTargetRevision={decisionTargetRevision} sellCandidateTargetId={sellCandidateTargetId} sellCandidateTargetRevision={sellCandidateTargetRevision} meetingTarget={meetingTarget} meetingTargetRevision={meetingTargetRevision} onDecisionHandoff={seed=>{setDecisionSeed(seed);onNavigate?.("journal")}} onResearchHandoff={()=>onNavigate?.("research")} onReviewHandoff={id=>{setReviewTargetId(id);setReviewTargetRevision(n=>1+n);onNavigate?.("journal")}} onOpenDecision={id=>{setDecisionTargetId(id);setDecisionTargetRevision(n=>1+n);onNavigate?.("journal")}} onOpenTrade={target=>{setTradeTarget(target);setSourceTarget(null);onNavigate?.("holdings");void run({action:"read",account:target.accountId},"已读取原成交账户。");}} request={async operation=>{if(isBackgroundRead(String(operation.action)))return readPanel(operation);const r=await run(operation,"研究操作完成。",true);if(!r)throw new Error("研究操作未完成，请查看账本错误。");return r;}}/>}</WorkspacePanel>
    <WorkspacePanel active={show("funds")}><FundAssetWorkspace key={`fund-workspace:${location}`} owner={identityOwner} readonly={readonly} request={identity&&unlocked?async operation=>{if(isBackgroundRead(String(operation.action)))return readPanel(operation);const result=await run(operation,"",true);if(!result)throw Error("基金截图操作未完成，请重新读取核对。");return result;}:undefined} active={show("funds")} confirmationTarget={fundOrderReview??fundSettlementTarget} confirmationFocus={fundOrderReview?'orders':'settlement'} summary={identity&&unlocked?(showSources,onBack)=><FundSummaryPanel request={readPanel} revision={reportRevision} active={show("funds")} owner={identityOwner} currency={reportCurrency??undefined} showSources={showSources} onBack={onBack} readonly={readonly} scopeRequest={async operation=>{if(isBackgroundRead(String(operation.action)))return readPanel(operation);const result=await run(operation,"统计范围审阅已完成。",true);if(!result)throw Error("统计范围操作未完成，请核对原结果。");return result;}}/>:undefined}
      holdings={<WorkspacePanel key="FundHoldingsPanel" active={show("funds")}>{identity&&unlocked&&<FundHoldingsPanel embedded key={"fundholdings:"+location} active={show("funds")} revision={fundRevision} request={readPanel}/>}</WorkspacePanel>}
      confirmation={<>
<WorkspacePanel key="FundOrderPanel" active={show("funds")}><div ref={fundOrderReviewRef}>{identity&&unlocked&&<FundOrderPanel key={"fundorders:"+location} readonly={readonly} reviewAccount={fundOrderReview?.account} onProtectionChange={value=>protectFundWorkflow('orders',value)} request={async operation=>{const r=await run(operation,"基金本地候选操作完成。");if(!r)throw new Error("基金本地候选操作未完成，请查看账本错误。");if(operation.action==="fund_order_finish"&&operation.publish)setFundRevision(v=>v+1);return r;}}/>}</div></WorkspacePanel>
<WorkspacePanel key="FundSettlementPanel" active={show("funds")}>{identity&&unlocked&&<FundSettlementPanel key={"fundsettlement:"+location} readonly={readonly} requestedReceipt={fundSettlementTarget} onProtectionChange={value=>protectFundWorkflow('settlement',value)} request={async operation=>{
      if(operation.action==="read")return readPanel(operation);
      const r=await run(operation,"基金结算操作完成。");
      if(!r)throw new Error("基金结算操作未完成，请查看账本错误。");
      if(operation.action==="fund_settlement_finish"&&r.snapshot&&r.snapshot.account.id!==selected){
        if(selected&&r.accounts.some(account=>account.id===selected)){
          const restored=await run({action:"read",account:selected},"已重新读取原选择的账户。");
          if(!restored){setSelected(selected);setSnapshot(null);}
        }
        else {setSelected("");setSnapshot(null);}
      }
      return r;
    }}/>}</WorkspacePanel>
<WorkspacePanel key="FundOpeningPanel" active={show("funds")}>{identity&&unlocked&&<FundOpeningPanel key={"fundopening:"+location} readonly={readonly} request={async operation=>{const r=await run(operation,"基金期初持仓核对完成。");if(!r)throw new Error("基金期初持仓操作未完成，请查看账本错误。");if(operation.action==="fund_order_finish"&&operation.publish)setFundRevision(v=>v+1);return r;}}/>}</WorkspacePanel>
      </>}
      reconciliation={<WorkspacePanel key="FundPanel" active={show("funds")}>{identity&&unlocked&&<FundPanel key={"fund:"+location+":"+fundRevision} readonly={readonly} onReviewCash={account=>{
      if(readonly||busy||exitDraftDirty||!accounts.some(a=>a.id===account)){setError("请先处理当前草稿或核对现金账户，再进入现金事实审阅。");return;}
      applyAccount(account);setKind("cash");setAmount("");setEvidence("");setEventTimeDirty(false);onNavigate?.("holdings");
    }} onReviewOrders={account=>{if(readonly||busy||exitDraftDirty){setError("请先处理当前草稿，再进入基金订单审阅。");return;}setFundOrderReview(v=>({account,revision:(v?.revision??0)+1}));}} request={async operation=>{if(isBackgroundRead(String(operation.action)))return readPanel(operation);const r=await run(operation,"基金资料审阅完成。",true);if(!r)throw new Error("基金操作未完成，请查看账本错误。");return r;}}/>}</WorkspacePanel>}
      exposure={<WorkspacePanel key="FundOverlapPanel" active={show("funds")}>{identity&&unlocked&&<FundOverlapPanel key={"fund-overlap:"+location} readonly={readonly} accounts={accounts} securities={securities} request={async operation=>{const r=await run(operation,"基金披露重叠操作完成。");if(!r)throw new Error("基金披露重叠操作未完成，请查看账本错误。");return r;}}/>}</WorkspacePanel>}
    /></WorkspacePanel>
    <WorkspacePanel key="TerminalPanel" active={show("holdings", "market")}>{identity&&unlocked&&<TerminalPanel key={"terminal:"+location} accounts={accounts} accountId={selected} accountBusy={busy||!!preview} revision={reportRevision} onSelectAccount={selectAccount} securities={securities} readonly={readonly} request={async operation=>{if(operation.action==="terminal")return readPanel(operation);const r=await run(operation,"终端证据操作完成。");if(!r)throw new Error("终端操作未完成，请查看账本错误。");return r;}}/>}</WorkspacePanel>
    <div role="status" aria-live="polite">{busy ? (page!=='portfolio'&&page!=='funds'&&<p>正在处理…</p>) : message && page !== 'portfolio' && (!homePresentation || Boolean(preview && confirmAttempted)) && <p className="success">{message}</p>}</div>
    <WorkspaceMenuNotice>{error && <p className="error ledger-error" role="alert">{error}</p>}</WorkspaceMenuNotice>
    <AssetMoreContent><WorkspacePanel active={page === "settings" || page === "portfolio"}>{identity && unlocked && <details aria-label="IBKR数据归档"><summary>IBKR 数据归档 · Flex 与官方 PDF</summary><p>查看近期下载任务，或把官方 PDF 和 PortfolioAnalyst 日报归档到盈透账户。归档前请核对账户和报告日期。</p>
    {!readonly&&<BrokerMonthWorkspace key={location || 'locked'} dividend={{accounts,securities,request:async operation=>{const r=await run(operation,'已处理分红来源核对；以原权益与精确回执为准。',true);if(!r)throw Error('分红回执未核实');return r},onCommitted:async receipt=>{const r=await run({action:'read',account:receipt.provenance.mapping.account},'已重新读取分红关联账户现金。',true);if(!r?.snapshot)throw Error('账户当前读回未核实')}}} economic={{accounts,securities,owner:identityOwner,checkpoint:privateDraftSession?.economicRequest?economicCheckpoint:undefined,pendingRecovery:economicPendingRecovery?.owner===identityOwner?economicPendingRecovery:null,onPendingRecovery:setEconomicPendingRecovery,onCommitted:async receipt=>{economicReadAccount.current=receipt.provenance.mapping.account;try{const r=await run({action:'read',account:receipt.provenance.mapping.account},'已读取费用确认账户当前现金。',true);if(!r?.snapshot)throw Error('账户当前现金读回未核实')}finally{economicReadAccount.current=null}},request:async operation=>{const r=await run(operation,'已处理本月费用审阅；以精确回执为准。',true);if(!r)throw Error('经济事件回执未核实');return r as LedgerResponse&import('./BrokerMonthEconomicSource').EconomicReply}}} readParsed={async(raw_id,source)=>{const r=await run({action:'broker_month_parsed_read',raw_id,source},'已读取本月解析状态；未确认入账。');if(!r)throw Error('解析读取未核实');return (r as LedgerResponse&{broker_month_parsed?:import('./BrokerMonthParsedSource').ParsedMonthSource}).broker_month_parsed??null}} rebuildParsed={async(raw_id,source,confirmed)=>{const r=await run({action:'broker_month_parsed_rebuild',raw_id,source,confirmed},'仅重建本月来源解析；未确认入账。',true);const parsed=(r as LedgerResponse&{broker_month_parsed?:import('./BrokerMonthParsedSource').ParsedMonthSource}|null)?.broker_month_parsed;if(!parsed)throw Error('解析重建回执未核实');return parsed}} reviewTrades={async(raw_id,source,policy,confirmed)=>{const r=await run({action:'broker_month_trade_archive',raw_id,source,policy,confirmed},'原月报成交来源已准备；尚未确认入账。',true);if(!r?.file)throw Error('月报来源回执未核实');return r.file}} onOpenSource={onNavigate?file=>{setFileNavigation({id:file.id,raw_sha256:file.raw_sha256,revision:++fileNavigationRevision.current});onNavigate('holdings')}:undefined}/>}

    <BrokerPdfArchive key={'pdf:'+location} scope={(identityOwner??identity)+':'+location} accounts={accounts} brokerAccount={brokerArchiveAccount} onOpen={restoreBrokerArchiveAccount} readonly={readonly} request={async operation=>{const r=await run(operation,'已核对PDF档案；不代表财务校验、对账或入账。',true);if(!r)throw Error('PDF档案结果未核实');return r as Awaited<ReturnType<PdfChannel['request']>>;}}/>
    </details>}</WorkspacePanel></AssetMoreContent>
    <WorkspacePanel active={show("settings")}>
{identity&&unlocked&&!readonly&&page==="portfolio"&&<BrokerConnectionEntry/>}
<SettingsBrokerPortal>{identity && unlocked && !readonly && <WorkspacePanel active={page === "settings"}><BrokerTokenSettings key={location || 'locked'} includeMonth={false} embedded/></WorkspacePanel>}</SettingsBrokerPortal>
    <details className="ledger-settings"><summary>设置与功能审阅</summary><p>{identity ? "新增公司行动来源档案，建议保留卖后区折叠入口；原文、覆盖与事件关系独立审阅，尚未计算总收益，不应用到账本。新增卖后程序价格观察，建议保留原卖后区折叠入口；三端精确报价与规范成交计算有理数变化，异步/跨币不冒充同期比较，临时观察不代替到期本人报告，原始价格不是总回报。规范报价快照沿原行情来源/目标/知识截止冻结。新增卖后计划修订、撤销与恢复，建议保留原计划内入口；原成交/知识截止/旧报告不改，新版本独立候选，恢复须当前关联有效。新增会议计划版本修订、撤销与恢复，建议保留计划内入口；旧日期/范围/候选/归档不覆盖，撤销停止新初次归档，历史归档仍可追加纠错。新增会议连续复盘流程，建议保留候选内入口；自动携带范围/币种/期间，收益、本人复盘和归档逐步确认，退出保留已确认来源。新增月季会议日历，建议保留研究区折叠入口；锁定范围/币种/精确金融边界，稳定分页候选补跑，仅归档匹配的已确认复盘，不另造收益或后台通知。新增卖后自然月跟踪，建议保留研究区折叠入口；明确原成交、固定时差和未到期/到期候选，人工确认保留历史，缺卖后价格与基准来源时显示未评估，不冒充后台通知。新增类型化投资决定与规范成交关联，建议保留研究区折叠入口；人工计划与实际成交分开，明确币种上市线和快照日期口径，多笔/部分关联可追加撤回，金融冲正保留原证据并改变当前状态。新增区间投资复盘与行动跟进，建议保留研究区域折叠入口；Android 私人复盘沿原账本预览、确认与取消，保存未决时按原草稿和冻结来源核对历史，不重复提交；引用原收益/研究/估值及精确投资决定，冻结当次关联执行前缀；范围外与期间外来源分开，建议保留现有复盘入口以对照计划和关联成交。人工预览确认并保留原行动与追加结果，归因和未关联执行缺口明确展示。新增范围收益审阅，建议复用总览折叠入口；现金流来源与类别明确后分别展示区间盈亏、TWR和XIRR及限制，冻结不改变账务。新增基金组合范围v3，建议复用多币汇总折叠入口；明确账户与份额范围、来源去重及结算缺口后实际计入基金，保留旧冻结。新增显式基金账户，建议复用平台资料折叠入口；同平台不同真实账户分别导入，旧逻辑槽归属待核实，防止持仓串账。新增基金现金衔接，建议保留折叠审阅入口；独立结算证据后选择关联或新建，来源防重且原子入账，不自动改变组合收益边界。新增基金待确认订单终止，建议复用现有折叠审阅入口；本地撤回与来源取消/失败明确分开，预览确认后保留不可变事实，不向平台撤单。新增基金成本v2，保留现有基金审阅入口；当前计算全赎分摊剩余成本，旧收据按v1审阅并显示算法版本。新增基金分红再投，建议复用申请种类和独立确认入口；稳定来源编号防重复，内部再投不写普通现金。新增基金资料时点估值，建议复用资料历史折叠入口；来源和订单变化须重读，现金归属待核对，不加入总览。新增成交口径组合总览，建议保留原汇总入口；分列未交收现金影响，写入后旧查询过期并须重读，不包含独立基金份额。新增人工成交冲销，建议复用事件类型选择；精确目标预览，超卖依赖明确拒绝，原记录保留，不自动连锁修改。新增人工现金冲正，建议保留在现有事件类型选择中；精确选择原记录、预览确认且保留历史，不新增常驻按键。新增本地双物理副本批注同步，建议保留折叠入口；只同步批注和墓碑，冲突须人工审阅。新增本地观察与提醒，建议保留折叠入口；无变化安静、失败可见，不启动后台调度。新增本地合成AI主判断链，建议保留折叠入口，冻结路由/成本/隐私并逐动作预览复选，防止候选误当正式发布。新增透明FCFF估值与人工机会条件观察，建议保留折叠审阅入口，以展示公式与门禁理由；不自动买入或下单。新增本地合成研究证据、人工版本发布和计划/决策快照，建议保留折叠审阅入口，理由是集中查看证据且避免误当成交易。新增身份绑定财务库、账户期初、现金/买卖预览确认和回执恢复。建议保留在身份工作区；已接入文件原币账本、来源持仓对账、独立恢复审阅和明确主库切换/回退。新增基金平台本地配置/资料确认/只读对账，建议保留在折叠审阅区；五平台未连通，新增本地申购/赎回候选和独立确认资料审阅，保留折叠入口；不向平台提交、不写普通现金。新增多币种估算汇总，建议保留在折叠审阅区；明确冻结及FX归档独立确认，不新增导航按键。新增原币终端、本地行情证据归档及失败证据追加审阅，保留在身份工作区以集中审阅，未验证连接器如实声明。切换入口保留在恢复审阅区，避免日常误触；两代次写入不会自动合并；完整总控范围继续推进。" : "工程账本保留独立入口；不代表身份验证或完整账本。"}</p><p className="hint location">独立库：{location || "解锁后显示"}</p><p className="hint">关闭窗口或锁定会丢弃未确认预览；已确认记录保存在本地加密库。这里不修改旧工程样本。</p>
      {identity&&<p>基金执行摘要与覆盖，建议保留在既有类型化投资决定折叠入口：仅展示精确 FundUnit 的已确认申购/赎回关联，以及符合既有精确校验但尚未占用的确认 ID；份额和确认金额独立于证券成交、费用与税呈现。该清单只供人工核对，绝不自动关联、下单或认定计划完成；新复盘冻结该清单，旧快照保持原字节，不新增常驻按键。</p>}
      {identity&&<p>新增卖后反事实总收益，建议保留在既有卖后报告折叠入口：仅冻结人工选择的完整公司行动档案、后口径期末报价、再投报价与知识截止；现金持有、再投和跨币 FX 路径均须显式选择，明确展示精确结果或资料不足；不写现金、成交、持仓或实际盈亏。</p>}
      {identity&&<p>基金披露与直接持仓重叠，建议保留在基金资料相邻折叠区：按精确证券身份、同披露截止和来源质量展示一层历史交集，并在恢复审阅中核对披露、直接快照和报告条数；不按名称、代码、发行人、ADR 或 A/H 股猜测，不递归穿透，不冒充实时资产暴露，也不写现金、成交或基金份额；不新增导航或常驻按键。</p>}
      {identity&&<p>证券代码与交易所变更，建议保留在身份账本折叠入口：代码变更追加同一上市身份的区间版本，交易所、币种或时区变化在同一证券工具下建立新上市身份；预览确认且保留旧代码历史，不作为公司行动生成成交、现金、数量或成本变化，不新增导航或常驻按键。</p>}
      {identity&&<p>跨币成交现金配对，建议保留在已有成交现金配对折叠入口：原币价款、费用和税金只通过已确认的官方 FX 观察、市场日证据、明确路径及时效换算后关联现有账户现金；不允许手填或猜汇率，晚到来源不覆盖原确认时点，不创建、修改或冲正成交、现金或汇率事实，也不新增导航或常驻按键。</p>}
    </details>
    </WorkspacePanel>
  </div></AssetMoreProvider></JournalDraftContext.Provider></JournalDraftSnapshotContext.Provider></PrivateDraftContext.Provider></AssetDisplaySessionProvider>;
}
