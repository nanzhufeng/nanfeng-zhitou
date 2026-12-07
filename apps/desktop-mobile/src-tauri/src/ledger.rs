//! Fixed isolated workspace only. Local OS key access is not invitation login.
use nanfeng_storage::{
    engineering_ledger::{AccountInfo, Input, Ledger, Preview, Snapshot},
};
#[cfg(target_os = "windows")]
use nanfeng_storage::credentials::WindowsKeyStore;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
#[cfg(target_os = "windows")]
use std::sync::Mutex;
#[cfg(target_os = "windows")]
use tauri::Manager;

#[cfg(target_os = "windows")]
#[derive(Default, Clone)]
pub struct LedgerState(Arc<Mutex<Option<Ledger<WindowsKeyStore>>>>);
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Open {
        create: bool,
    },
    Close,
    Accounts,
    DatabaseHealth,
    Receipt,
    Read {
        account: String,
    },
    TermDepositRead { account: String },
    TermDepositFundingPreview { draft: nanfeng_storage::ledger_workflow::TermFundingCorrectionDraft },
    TermDepositFundingConfirm { token: String },
    TermDepositFundingCancel { token: String },
    TermDepositImportedFundingPreview { draft: nanfeng_storage::ledger_workflow::TermImportedFundingCorrectionDraft },
    TermDepositImportedFundingConfirm { token: String },
    TermDepositImportedFundingCancel { token: String },
    TermDepositSettlementCorrectionPreview { draft: nanfeng_storage::ledger_workflow::TermSettlementCorrectionDraft },
    TermDepositSettlementCorrectionConfirm { token: String },
    TermDepositSettlementCorrectionCancel { token: String },
    TermDepositImportedSettlementCorrectionPreview { draft: nanfeng_storage::ledger_workflow::TermImportedSettlementCorrectionDraft },
    TermDepositImportedSettlementCorrectionConfirm { token: String },
    TermDepositImportedSettlementCorrectionCancel { token: String },
    MarketToolNotes,
    MarketToolSave { draft: nanfeng_storage::market_tools::ToolNoteDraft },
    MarketInsightList,
    MarketInsightCreate { draft: Box<nanfeng_core::market_insights::Draft> },
    MarketInsightReview { draft: Box<nanfeng_core::market_insights::ReviewDraft> },
    MarketInsightLinkOriginal { draft: Box<nanfeng_core::market_insights::OriginalLinkDraft> },
    TermDepositOpen {
        account: String,
        principal: nanfeng_core::decimal::DecimalValue,
        opened_ms: i64,
        maturity_ms: i64,
        funding_cash_root: String,
        evidence: String,
        confirmed: bool,
    },
    TermDepositReviseMaturity {
        account: String,
        deposit_id: String,
        expected_revision: String,
        maturity_ms: i64,
        evidence: String,
        confirmed: bool,
    },
    TermDepositReviseAllocation {
        account: String,
        deposit_id: String,
        expected_revision: String,
        interest: nanfeng_core::decimal::DecimalValue,
        tax: nanfeng_core::decimal::DecimalValue,
        penalty: nanfeng_core::decimal::DecimalValue,
        evidence: String,
        confirmed: bool,
    },
    TermDepositSettle {
        account: String,
        deposit_id: String,
        kind: nanfeng_core::term_deposits::SettlementKind,
        settled_ms: i64,
        interest: nanfeng_core::decimal::DecimalValue,
        tax: nanfeng_core::decimal::DecimalValue,
        penalty: nanfeng_core::decimal::DecimalValue,
        receipt_cash_root: String,
        evidence: String,
        confirmed: bool,
    },
    LiabilityRead {
        account: String,
        history: Option<nanfeng_core::liabilities::LiabilityHistory>,
    },
    LiabilityPreview {
        account: String,
        kind: nanfeng_core::liabilities::LiabilityKind,
        amount: nanfeng_core::decimal::DecimalValue,
        effective_ms: i64,
        order: u32,
        evidence: String,
        history: Option<nanfeng_core::liabilities::LiabilityHistory>,
    },
    LiabilityConfirm {
        token: String,
    },
    LiabilityCancel {
        token: String,
    },
    LiabilityReversePreview {
        account: String,
        target: String,
        reason: String,
        history: Option<nanfeng_core::liabilities::LiabilityHistory>,
    },
    LiabilityHistoryPreview {
        account: String,
        effective_ms: i64,
        order: u32,
        evidence: String,
        target: Option<String>,
        reason: Option<String>,
    },
    LiabilityHistoryWithdrawPreview {
        account: String,
        target: String,
        reason: String,
    },
    LiabilityHistoryConfirm {
        token: String,
    },
    LiabilityHistoryCancel {
        token: String,
    },
    LiabilityCashRead {
        account: String,
    },
    LiabilityCashPairPreview {
        account: String,
        liability_event: String,
        cash_root: String,
        evidence: String,
    },
    LiabilityCashRevokePreview {
        account: String,
        target: String,
        reason: String,
    },
    LiabilityCashConfirm {
        token: String,
    },
    LiabilityCashCancel {
        token: String,
    },
    TradeCashRead {
        account: String,
    },
    TradeCashPairPreview {
        account: String,
        trade_event: String,
        cash_root: String,
        evidence: String,
    },
    TradeCashFxPairPreview {
        account: String,
        trade_event: String,
        cash_root: String,
        max_age_ms: i64,
        currency_path: Vec<String>,
        evidence: String,
    },
    TradeCashRevokePreview {
        account: String,
        target: String,
        reason: String,
    },
    TradeCashConfirm {
        token: String,
    },
    TradeCashCancel {
        token: String,
    },
    Preview {
        input: Input,
        currency: Option<String>,
        listing: Option<String>,
    },
    Confirm {
        token: String,
    },
    Cancel {
        token: String,
    },
    DefineSecurity {
        symbol: String,
        venue: String,
        currency: String,
        name: String,
        evidence: String,
        kind: nanfeng_core::securities::InstrumentKind,
        timezone: String,
        from_ms: i64,
    },
    SecurityRevisionPrepare {
        draft: nanfeng_storage::security_revision::Draft,
    },
    FoundationRecover {
        query: nanfeng_storage::foundation_recovery::Query,
    },
    SecurityHistory { listing: String },
    FxArchiveHistory { since_ms: i64 },
    SecurityRevisionFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    FileArchive {
        name: String,
        raw: Vec<u8>,
        policy: crate::broker_adapter::Policy,
    },
    FileArchiveActivity {
        name: String,
        raw: Vec<u8>,
    },
    BrokerMonthTradeArchive {
        raw_id: String,
        source: String,
        policy: nanfeng_core::broker_flex_normalize::TradeTimePolicy,
        confirmed: bool,
    },
    BrokerMonthParsedRead { raw_id:String, source:String },
    BrokerMonthStatementRead { raw_id:String, source:String },
    BrokerAccountAnalysis { #[serde(default)]risk_reference:Option<nanfeng_core::account_analysis::risk::Reference>, raw_id:String, source:String, from_date:Option<String>, to_date:Option<String>, #[serde(default)] benchmark_histories:Vec<nanfeng_core::account_analysis::benchmarks::RawHistory> },
    LedgerSecurityAccountAnalysis { summary:Box<nanfeng_storage::financial_summary::Report>,accounts:Vec<String>,from_date:Option<String>,to_date:Option<String>,#[serde(default)]benchmark_histories:Vec<nanfeng_core::account_analysis::benchmarks::RawHistory>,#[serde(default)]risk_reference:Option<nanfeng_core::account_analysis::risk::Reference> },
    AssetClassificationReceipt { id:String,account:String,target:String,kind:String },
    AssetClassificationRecord { observation:nanfeng_storage::account_analysis::classification::Observation,confirmed:bool },
    FundCalendarObservationRecord { observation:nanfeng_storage::account_analysis::fund_calendar::Observation,confirmed:bool },
    FundCalendarObservationReceipt { id:String,account:String,group_id:String },
    AccountPrincipalRecord { id:String,scope_id:String,currency:String,history:nanfeng_core::account_analysis::principal::SourceHistory,evidence:String,confirmed:bool },
    AccountPrincipalHistory { scope_id:String,currency:String },
    FundLedgerAccountAnalysis { #[serde(default)]risk_reference:Option<nanfeng_core::account_analysis::risk::Reference>, #[serde(default)]nav_source:Option<nanfeng_storage::account_analysis::FundNavSource>, #[serde(default)]benchmark_histories:Vec<nanfeng_core::account_analysis::benchmarks::RawHistory>,summary:Box<nanfeng_storage::financial_summary::Report>,accounts:Vec<String>,from_date:Option<String>,to_date:Option<String> },
    FundAccountAnalysis { #[serde(default)]risk_reference:Option<nanfeng_core::account_analysis::risk::Reference>, #[serde(default)]benchmark_histories:Vec<nanfeng_core::account_analysis::benchmarks::RawHistory>,accounts:Vec<String>, histories:std::collections::BTreeMap<String,nanfeng_core::account_analysis::funds::NavHistory>,from_date:Option<String>,to_date:Option<String> },
    BrokerPdfInspect {account:String,broker_account:String,period:String,name:String,raw:Vec<u8>},
    BrokerPdfArchive {source:String,sha256:String,account:String,broker_account:String,period:String,name:String,raw:Vec<u8>,confirmed:bool},
    BrokerAssetSnapshotRead,
    IbkrScreenshotRead {account:String},
    IbkrScreenshotSave {snapshot:nanfeng_storage::ibkr_screenshot::Snapshot,confirmed:bool},
    BrokerAssetSnapshotSave {snapshot:nanfeng_storage::broker_asset_snapshots::Snapshot,confirmed:bool},
    BrokerPdfView {account:String,broker_account:String,period:String},
    BrokerPdfRead {id:String},
    BrokerActivityBind {source:String,id:String,sha256:String,confirmed:bool},
    BrokerActivitySources,
    BrokerDailyPreview {account:String,broker_account:String,name:String,raw:Vec<u8>},
    BrokerFlexDailyPreview {account:String,broker_account:String,name:String,raw:Vec<u8>},
    BrokerDailyArchive {source:String,sha256:String,account:String,broker_account:String,name:String,raw:Vec<u8>,confirmed:bool},
    BrokerFlexDailyArchive {source:String,sha256:String,account:String,broker_account:String,name:String,raw:Vec<u8>,confirmed:bool},
    BrokerDailyAnalysis {id:String,source:String,from_date:Option<String>,to_date:Option<String>,#[serde(default)]defer_archive:bool,#[serde(default)]benchmark_histories:Vec<nanfeng_core::account_analysis::benchmarks::RawHistory>,#[serde(default)]risk_reference:Option<nanfeng_core::account_analysis::risk::Reference>},
    BrokerDailySources,
    BrokerFlexDailySources,
    BrokerHoldingCloseSources,
    BrokerHoldingDayRecord { account: String, basis_id: String, quotes: Vec<nanfeng_storage::broker_holding_days::CloseQuote> },
    BrokerHoldingDays { account: String },
    BrokerLocalAnalysisSummary { account: String, currency: String },
    BrokerFlexDailyAnalysis {id:String,source:String,pa_id:String,pa_source:String,from_date:Option<String>,to_date:Option<String>,#[serde(default)]benchmark_histories:Vec<nanfeng_core::account_analysis::benchmarks::RawHistory>,#[serde(default)]risk_reference:Option<nanfeng_core::account_analysis::risk::Reference>},
    BrokerDailyRead {id:String},
    BrokerActivityAnalysis { id:String,source:String,from_date:Option<String>,to_date:Option<String>,#[serde(default)]defer_archive:bool,#[serde(default)]benchmark_histories:Vec<nanfeng_core::account_analysis::benchmarks::RawHistory>,#[serde(default)]risk_reference:Option<nanfeng_core::account_analysis::risk::Reference> },
    BrokerMonthParsedRebuild { raw_id:String, source:String, confirmed:bool },
    BrokerPositionCompare {source:String,raw_id:String,stable_id:String,command_id:String,mapping:nanfeng_storage::broker_position_comparison::Mapping,confirmed:bool},
    BrokerPositionReceipt {source:String,raw_id:String,command_id:Option<String>},
    BrokerPositionRecoveredList {after:Option<String>},
    BrokerPositionCoverage {source:String,raw_id:String,scope:nanfeng_storage::broker_position_comparison::CoverageScope},
    BrokerNavCompare {source:String,raw_id:String,stable_id:String,command_id:String,mapping:nanfeng_storage::broker_nav_comparison::Mapping,confirmed:bool},
    BrokerNavReceipt {source:String,raw_id:String,command_id:Option<String>},
    BrokerNavRecoveredList {after:Option<String>},
    BrokerEconomicPreview {raw_id:String,source:String,kind:nanfeng_storage::broker_economic_events::Kind,stable_id:String,mapping:nanfeng_storage::broker_economic_events::Mapping},
    BrokerCashOrderReviewPrepare {raw_id:String,source:String,kind:nanfeng_storage::broker_economic_events::Kind,stable_id:String,mapping:nanfeng_storage::broker_economic_events::Mapping,reason:String},
    BrokerCashOrderReviewFinish {source:String,token:String,publish:bool,confirmed:bool},
    BrokerEconomicReviewedPreview {raw_id:String,source:String,kind:nanfeng_storage::broker_economic_events::Kind,stable_id:String,mapping:nanfeng_storage::broker_economic_events::Mapping,review_token:String},
    BrokerEconomicConfirm {source:String,token:String,confirmed:bool},
    BrokerEconomicCancel {source:String,token:String},
    BrokerEconomicReceipt {source:String,event_id:String},
    BrokerDividendPrepare {source:String,draft:Box<nanfeng_storage::broker_dividend_receipts::Draft>},
    BrokerDividendConfirm {source:String,token:String,confirmed:bool},
    BrokerDividendCancel {source:String,token:String},
    BrokerDividendReceipt {source:String,token:String},
    ArchiveTradeTablePreview {
        original_id: String,
        template: nanfeng_core::archive_trade_table::Template,
        corrections: Vec<nanfeng_core::archive_trade_table::Correction>,
    },
    ArchiveMappingTemplates,
    ArchiveMappingTemplateSave {
        original_id: String,
        template: nanfeng_core::archive_trade_table::Template,
        corrections: Vec<nanfeng_core::archive_trade_table::Correction>,
        expected_preview: String,
    },
    ArchiveTradeTableConfirm {
        confirmation: nanfeng_core::archive_trade_table::Confirmation,
    },
    ArchiveTradeTableReceipt {
        confirmation: nanfeng_core::archive_trade_table::Confirmation,
    },
    FilePrepare {
        file_id: String,
        mappings: Vec<nanfeng_storage::financial_files::Mapping>,
    },
    FileConfirm {
        review_id: String,
        decisions: Vec<nanfeng_storage::financial_files::FileDecision>,
    },
    FileCancel {
        review_id: String,
    },
    FileReceipt {
        file_id: String,
    },
    FileSource {
        file_id: String,
    },
    ReconcileFile {
        file_id: String,
        account: String,
        stated: Option<String>,
        cutoff: Option<i64>,
        evidence: String,
    },
    ActivityCashCompare {
        file_id: String,
        source_line: usize,
        account: String,
        cutoff_ms: i64,
        offset_minutes: i32,
        mapping_evidence: String,
    },
    ActivityCashMapping { source_account: String, currency: String },
    ActivityCashImportPreview {
        file_id: String,
        source_line: usize,
        account: String,
        effective_ms: i64,
        offset_minutes: i32,
        mapping_evidence: String,
    },
    ActivityCashImportConfirm { token: String, distinct_reason: String },
    ActivityCashImportReceipt { file_id: String, source_line: usize },
    ActivityCashImportCancel { token: String },
    HoldingArchive {
        name: String,
        raw: Vec<u8>,
        cutoff_ms: i64,
        offset_minutes: i32,
    },
    HoldingArchiveFromFile {
        file_id: String,
        cutoff_ms: i64,
        offset_minutes: i32,
    },
    HoldingCompare {
        request: nanfeng_storage::holding_checks::Compare,
    },
    HoldingSources { offset: u32 },
    HoldingSource { id: String },
    HoldingReports,
    HoldingReportsPage { offset: u32 },
    CashReports,
    FileSources {
        offset: u32,
    },
    RecoveryPrepare {
        raw: Vec<u8>,
        recovery_code: String,
    },
    RecoveryConfirm {
        token: String,
    },
    RecoveryCancel,
    RecoveryList,
    MarketReviewPrepare {
        input_id: String,
        raw_sha256: String,
        choice: nanfeng_storage::market_review::Choice,
        reason: String,
    },
    MarketReviewConfirm {
        token: String,
    },
    MarketReviewCancel,
    SyncView,
    SyncPrepare {
        command: Box<nanfeng_storage::sync_notes::Command>,
    },
    SyncConfirm {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    WatchView,
    WatchlistView,
    WatchlistSet { expected_revision: u64, catalog: String, listing: String, followed: bool },
    WatchSchedulerState,
    WatchSchedulerStopAll,
    WatchNotificationControl { enabled: bool, confirmed: bool, #[serde(default)] meeting_due: bool, #[serde(default)] decision_due: bool, #[serde(default)] review_due: bool, #[serde(default)] sell_due: bool },
    WatchScheduler { job_id: String, enabled: bool, confirmed: bool },
    WatchPrepare {
        command: Box<nanfeng_storage::identity_watch::Command>,
    },
    WatchConfirm {
        token: String,
        publish: bool,
        confirmed: bool,
    },

    AiView,
    AiSendPrepare { task_id: String },
    AiSendConfirm { token: String, confirmed: bool },
    AiSendCancel { #[serde(default)] token: Option<String> },
    AiPrepare {
        command: Box<nanfeng_storage::identity_ai::Command>,
    },
    AiConfirm {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    ValuationView {
        selection: nanfeng_storage::identity_valuation::Selection,
    },
    ValuationCandidate {
        candidate: Box<nanfeng_core::valuation::ValuationCandidate>,
        confirmed: bool,
    },
    ValuationPrepare {
        candidate_id: String,
        reason: String,
    },
    ValuationFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    ValuationObservationPrepare {
        observation: Box<nanfeng_core::valuation::OpportunityObservation>,
    },
    ValuationPortfolioSource {
        summary_id: String,
        selection: nanfeng_storage::identity_valuation::Selection,
    },
    ValuationConcentrationInventory {
        summary_id: String,
        selection: nanfeng_storage::identity_valuation::Selection,
    },
    ValuationObservationFromSummaryPrepare {
        observation: Box<nanfeng_core::valuation::OpportunityObservation>,
        summary_id: String,
    },
    ValuationObservationFromSummaryConcentrationPrepare {
        observation: Box<nanfeng_core::valuation::OpportunityObservation>,
        summary_id: String,
        mappings: Vec<nanfeng_storage::identity_valuation::ConcentrationMapping>,
    },
    ValuationObservationFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    ResearchView {
        selection: nanfeng_storage::identity_research::Selection,
    },
    ResearchCompare {
        selection: nanfeng_storage::identity_research::ComparisonSelection,
    },
    ResearchSave {
        fact: Box<nanfeng_core::research::ResearchFact>,
        authorized: bool,
    },
    ResearchImageOcr {
        scope: nanfeng_core::research::ResearchScope,
        document: Vec<u8>,
        language: String,
        #[serde(default)]
        processing: Option<nanfeng_core::research::ImageProcessingOptions>,
        #[serde(default)]
        automatic: bool,
        #[serde(default)]
        crop_bounds: Option<[u32; 4]>,
        #[serde(default)]
        rectification: Option<nanfeng_core::research::ImageRectification>,
    },
    ResearchImageChoose {
        scope: nanfeng_core::research::ResearchScope,
        candidate_id: String,
        rotation_quarters: u32,
    },
    ResearchPdfScan {
        scope: nanfeng_core::research::ResearchScope,
        document: Vec<u8>,
        language: String,
        processing: nanfeng_core::research::ImageProcessingOptions,
        #[serde(default)]
        automatic: bool,
        #[serde(default)]
        crop_pages: Option<Vec<nanfeng_core::research::PdfPageCrop>>,
        #[serde(default)]
        rectification_pages: Option<Vec<nanfeng_core::research::PdfPageRectification>>,
        #[serde(default)]
        preview: bool,
    },
    ResearchPdfChoose {
        scope: nanfeng_core::research::ResearchScope,
        candidate_id: String,
        page_number: u32,
        rotation_quarters: u32,
    },
    ResearchImageRead {
        scope: nanfeng_core::research::ResearchScope,
        candidate_id: String,
    },
    ResearchQuestionRevisionSave {
        draft: nanfeng_storage::research::questions::Revision,
        authorized: bool,
    },
    ResearchQuestionSave {
        draft: nanfeng_storage::research::questions::Draft,
        authorized: bool,
    },
    ResearchPrepare {
        candidate_id: String,
        reason: String,
    },
    ResearchFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    ResearchDecision {
        publication_id: String,
        stage: nanfeng_core::research::DecisionStage,
        rationale: String,
        context: String,
        confirmed: bool,
    },
    FundSettlementView,
    FundSettlementArchive {
        order_id: String,
        name: String,
        raw: Vec<u8>,
        authorized: bool,
    },
    FundSettlementPrepare {
        draft: nanfeng_storage::fund_settlements::Draft,
    },
    FundSettlementFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    FundOrdersView,
    FundOrderPrepare {
        draft: nanfeng_storage::identity_fund_orders::Draft,
    },
    FundTerminationPrepare {
        draft: nanfeng_storage::identity_fund_orders::TerminationDraft,
    },
    FundTerminationArchive {
        order_id: String,
        name: String,
        raw: Vec<u8>,
        authorized: bool,
    },
    FundConfirmationArchive {
        order_id: String,
        name: String,
        raw: Vec<u8>,
        authorized: bool,
    },
    FundConfirmationPrepare {
        file_id: String,
    },
    FundOrderFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    FundView,
    FundHistoryPage { before: Option<String> },
    FundFileById { file_id: String },
    FundFileMatch { profile_id: String, raw: Vec<u8> },
    FundInstitutionAccountConfigure {
        platform: nanfeng_core::fund_platforms::FundPlatform,
        institution: nanfeng_storage::fund_institutions::Registration,
        label: String,
        enabled: bool,
        reason: String,
        confirmed: bool,
    },
    FundAccountConfigure {
        platform: nanfeng_core::fund_platforms::FundPlatform,
        account_id: Option<String>,
        label: String,
        enabled: bool,
        reason: String,
        confirmed: bool,
    },
    FundConfigure {
        platform: nanfeng_core::fund_platforms::FundPlatform,
        enabled: bool,
        reason: String,
        confirmed: bool,
    },
    FundArchive {
        profile_id: String,
        name: String,
        raw: Vec<u8>,
        authorized: bool,
    },
    FundOriginal { file_id: String },
    FundOriginals { profile_id: String, #[serde(default)] offset: u32 },
    FundOriginalCandidate { profile_id: String, original_id: String },
    FundOriginalScope { profile_id: String, file_id: String },
    FundOriginalArchive { profile_id: String, file_id: String, original: Box<nanfeng_core::research::OriginalReport>, authorized: bool },
    FundAccountOriginalScope { profile_id: String },
    FundAccountCashPrepare { draft: nanfeng_storage::fund_account_cash::Draft },
    FundAccountCashConfirm { preview: Box<nanfeng_storage::fund_account_cash::Preview>, confirmed: bool },
    FundAccountCashPage { account: String, before: Option<String> },
    FundAccountCashById { account: String, id: String },
    FundPendingSourcePrepare { draft: nanfeng_storage::fund_pending_source::Draft },
    FundDistributionPrepare { draft: nanfeng_storage::fund_distribution_entitlements::Draft },
    FundDistributionConfirm { preview: Box<nanfeng_storage::fund_distribution_entitlements::Preview>, confirmed: bool },
    FundDistributionHistory,
    FundPendingSourceConfirm { preview: Box<nanfeng_storage::fund_pending_source::Preview>, confirmed: bool },
    FundPendingSourcePage { profile_id: String, account: String, before: Option<String> },
    FundPendingSourceById { profile_id: String, account: String, id: String },
    FundPendingSourceProfiles { account: String, before: Option<String> },
    FundPendingSourceOriginal { profile_id: String, account: String, id: String },
    FundPendingRedemptionSourcePrepare { draft: nanfeng_storage::fund_pending_redemption_source::Draft },
    FundPendingRedemptionSourceConfirm { preview: Box<nanfeng_storage::fund_pending_redemption_source::Preview>, confirmed: bool },
    FundPendingRedemptionSourcePage { profile_id: String, account: String, before: Option<String> },
    FundPendingRedemptionSourceById { profile_id: String, account: String, id: String },
    FundPendingRedemptionSourceOriginal { profile_id: String, account: String, id: String },
    FundPendingRedemptionSourceProfiles { account: String, before: Option<String> },
    FundSettlementSourcePrepare { draft: nanfeng_storage::fund_settlement_source::Draft },
    FundSettlementSourceConfirm { preview: Box<nanfeng_storage::fund_settlement_source::Preview>, confirmed: bool },
    FundSettlementSourcePage { profile_id: String, account: String, before: Option<String> },
    FundSettlementSourceById { profile_id: String, account: String, id: String },
    FundSettlementSourceOriginal { profile_id: String, account: String, id: String },
    FundSettlementSourceProfiles { account: String, before: Option<String> },
    FundPendingAdjudicationPrepare { draft: nanfeng_storage::fund_pending_source::adjudication::Draft },
    FundPendingAdjudicationConfirm { preview: Box<nanfeng_storage::fund_pending_source::adjudication::Preview>, confirmed: bool },
    FundPendingAdjudicationPage { account: String, before: Option<String> },
    FundPendingAdjudicationById { account: String, id: String },
    FundAccountImageOcr {
        scope: nanfeng_storage::fund_account_originals::Scope, document: Vec<u8>, language: String,
        #[serde(default)] processing: Option<nanfeng_core::research::ImageProcessingOptions>,
        #[serde(default)] automatic: bool,
        #[serde(default)] crop_bounds: Option<[u32;4]>,
        #[serde(default)] rectification: Option<nanfeng_core::research::ImageRectification>,
    },
    FundAccountPdfScan {
        scope: nanfeng_storage::fund_account_originals::Scope, document: Vec<u8>, language: String,
        processing: nanfeng_core::research::ImageProcessingOptions,
        #[serde(default)] automatic: bool,
        #[serde(default)] crop_pages: Option<Vec<nanfeng_core::research::PdfPageCrop>>,
        #[serde(default)] rectification_pages: Option<Vec<nanfeng_core::research::PdfPageRectification>>,
        #[serde(default)] preview: bool,
    },
    FundAccountImageRead { scope: nanfeng_storage::fund_account_originals::Scope, candidate_id: String },
    FundAccountImageChoose { scope: nanfeng_storage::fund_account_originals::Scope, candidate_id: String, rotation_quarters: u32 },
    FundAccountPdfChoose { scope: nanfeng_storage::fund_account_originals::Scope, candidate_id: String, page_number: u32, rotation_quarters: u32 },
    FundAccountOriginalArchive { profile_id: String, original: Box<nanfeng_storage::fund_account_originals::Original>, authorized: bool },
    FundPrepare {
        file_id: String,
    },
    FundConfirm {
        token: String,
        confirmed: bool,
    },
    FundCancel,
    FundOverlapView,
    FundOverlapValue {
        report_fingerprint: String,
        summary_id: String,
    },
    FundOverlapFactPrepare {
        draft: Box<nanfeng_storage::identity_fund_overlap::Draft>,
    },
    FundOverlapReportPrepare {
        request: nanfeng_core::fund_overlap::OverlapRequest,
    },
    FundOverlapFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    FundProfitOrderSources { summary:Box<nanfeng_storage::financial_summary::Report>,group_id:String,offset:u32 },
    SummaryRead {
        query: nanfeng_storage::financial_summary::Query,
    },
    PortfolioReturnSources {
        query: nanfeng_storage::portfolio_returns::scoped::Query,
    },
    PortfolioReturnPrepare {
        draft: Box<nanfeng_storage::portfolio_returns::scoped::Draft>,
    },
    PortfolioReturnFinish {
        token: String,
        publish: bool,
        confirmed: bool,
        #[serde(default)]
        period_coverage: Option<nanfeng_core::mixed_fund_factors::Coverage>,
    },
    PortfolioReturnHistory,
    PortfolioReturnHistoryPage { offset: u32 },
    PortfolioReturnById {
        id: String,
    },
    PortfolioReturnContribution {
        id: String,
    },
    PortfolioReturnTransferFeeTaxCost {
        id: String,
    },
    PortfolioReturnTradeFeeTaxCost {
        id: String,
    },
    PortfolioReturnSettledTermInterest {
        id: String,
    },
    PortfolioReturnDeclaredDividendCash {
        id: String,
    },
    PortfolioReturnDeclaredInterestCash {
        id: String,
    },
    PortfolioReturnDeclaredFeeTaxCash {
        id: String,
    },
    InvestmentReviewView,
    OrdinaryReviewView,
    OrdinaryReviewPrepare { draft: Box<nanfeng_storage::research::reviews::ordinary::Draft> },
    OrdinaryReviewFinish { token: String, publish: bool, confirmed: bool },
    ReviewAlertView,
    ReviewAlertHandle {
        review_id: String,
        action_id: String,
        choice: nanfeng_storage::business_alerts::Choice,
        snoozed_until_ms: Option<i64>,
        reason: String,
    },
    DecisionAlertView,
    DecisionAlertHandle {
        decision_id: String,
        choice: nanfeng_storage::business_alerts::Choice,
        snoozed_until_ms: Option<i64>,
        reason: String,
    },
    SellAlertView,
    SellAlertHandle {
        candidate_id: String,
        choice: nanfeng_storage::business_alerts::Choice,
        snoozed_until_ms: Option<i64>,
        reason: String,
    },
    MeetingAlertView,
    MeetingAlertHandle {
        plan_id: String,
        candidate_id: String,
        index: u32,
        choice: nanfeng_storage::business_alerts::Choice,
        snoozed_until_ms: Option<i64>,
        reason: String,
    },
    FundSettlementAlertView,
    FundSettlementAlertHandle {
        receipt_id: String,
        choice: nanfeng_storage::business_alerts::Choice,
        snoozed_until_ms: Option<i64>,
        reason: String,
    },
    MeetingView {
        plan_id: Option<String>,
        start: Option<u32>,
    },
    MeetingPlanPrepare {
        draft: Box<nanfeng_storage::research::meeting_calendar::PlanDraft>,
    },
    MeetingPlanRevisionPrepare {
        parent: String,
        draft: Box<nanfeng_storage::research::meeting_calendar::PlanDraft>,
    },
    MeetingPlanCancelPrepare {
        parent: String,
        reason: String,
    },
    MeetingArchivePrepare {
        draft: Box<nanfeng_storage::research::meeting_calendar::ArchiveDraft>,
    },
    MeetingFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    CorporateSourcePrepare {
        input: Box<nanfeng_core::corporate_action_sources::Input>,
    },
    DividendReceiptView { account: String, business_ms: i64 },
    DividendReceiptPrepare { draft: nanfeng_storage::dividend_cash_receipts::Draft },
    DividendReceiptFinish { token: String, confirmed: bool },
    DividendReceiptRead { token: String },
    CorporateApplicationPrepare { draft: nanfeng_storage::corporate_application_workflow::Draft },
    CorporateApplicationFinish { token: String, confirmed: bool },
    CorporateApplicationRead { token: String },
    CorporateApplicationInspect { token: String },
    CorporateSuccessorPrepare { draft:nanfeng_storage::corporate_successor_delivery_workflow::Draft },
    CorporateSuccessorFinish { token:String,confirmed:bool },
    CorporateSuccessorRead { token:String },
    CorporateSourceFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    CorporateSourceRead {
        id: String,
    },
    CorporateSourceView {
        known_ms: i64,
        #[serde(default)]
        before: Option<i64>,
    },
    MarketQuotePrepare {
        draft: Box<nanfeng_storage::market_quote::Draft>,
    },
    MarketQuoteFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    MarketQuoteRead {
        id: String,
    },
    MarketQuoteInputs {
        listing: String,
        known_ms: i64,
        #[serde(default)]
        after: Option<String>,
    },
    SellFollowupView,
    SellPriceObserve {
        plan_id: String,
        selection: Box<nanfeng_storage::research::sell_followup::price::Selection>,
    },
    SellPlanPrepare {
        draft: Box<nanfeng_storage::research::sell_followup::PlanDraft>,
    },
    SellPlanRevisionPrepare {
        parent: String,
        body: Box<nanfeng_core::research::sell_followup::PlanBody>,
        reason: String,
    },
    SellPlanCancelPrepare {
        parent: String,
        reason: String,
    },
    SellReportPrepare {
        draft: Box<nanfeng_storage::research::sell_followup::ReportDraft>,
    },
    SellFollowupFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    TypedDecisionView,
    TypedDecisionListings {
        catalog: String,
    },
    TypedDecisionPrepare {
        draft: Box<nanfeng_storage::research::decisions::Draft>,
    },
    TypedDecisionFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    ExecutionLinkChoices {
        decision_id: String,
    },
    ExecutionLinkPrepare {
        draft: Box<nanfeng_storage::research::decisions::links::Draft>,
    },
    ExecutionLinkFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    FundExecutionLinkChoices {
        decision_id: String,
    },
    FundExecutionLinkView,
    FundExecutionLinkPrepare {
        draft: Box<nanfeng_storage::research::decisions::fund_links::Draft>,
    },
    FundExecutionLinkFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    InvestmentReviewPrepare {
        draft: Box<nanfeng_storage::research::reviews::Draft>,
    },
    InvestmentReviewFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    SummaryScopeView,
    SummaryScopePrepare {
        draft: nanfeng_storage::fund_portfolio::Draft,
    },
    SummaryScopeFinish {
        token: String,
        publish: bool,
        confirmed: bool,
    },
    SummaryFreeze {
        query: nanfeng_storage::financial_summary::Query,
        expected: String,
        #[serde(default)]
        expected_net_worth: Option<String>,
        confirmed: bool,
    },
    SummaryHistory,
    FxFile {
        #[serde(default)]
        command_id: Option<String>,
        raw: Vec<u8>,
        reason: String,
        authorized_local: bool,
    },
    FxArchiveReceipt {
        #[serde(default)]
        command_id: Option<String>,
        raw: Vec<u8>,
        reason: String,
        since_ms: i64,
    },
    Terminal {
        account: String,
        offset: i16,
        max_age: i64,
    },
    MarketFile {
        listing: String,
        offset: i16,
        market_date: String,
        source: nanfeng_core::market_intake::SourceContract,
        raw: Vec<u8>,
    },
    SwitchStatus,
    SwitchPreview {
        candidate: Option<String>,
        rollback: Option<String>,
        reason: String,
    },
    SwitchConfirm {
        token: String,
    },
    SwitchCancel,
    RecoveryOpen {
        workspace: Option<String>,
    },
    Backup,
    BackupMaterials,
    BackupPackages,
    RevealRecovery {
        backup_id: String,
    },
    Restore {
        backup_id: String,
        recovery_code: String,
    },
}
#[derive(Clone, Serialize)]
pub struct FundPreview {
    pub token: String,
    pub file: nanfeng_storage::identity_funds::File,
}
#[derive(Serialize)]
pub struct ActivityCashMappingView {
    source_account: String,
    currency: String,
    account: Option<String>,
}
#[derive(Default, Serialize)]
pub struct Response {
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) ledger_security_account_analysis:Option<nanfeng_storage::account_analysis::securities_ledger::Report>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) asset_classification_receipt:Option<nanfeng_storage::account_analysis::classification::Receipt>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) asset_classification_id:Option<String>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) fund_calendar_observation_id:Option<String>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) fund_calendar_observation_receipt:Option<nanfeng_storage::account_analysis::fund_calendar::Receipt>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) account_principal_record:Option<nanfeng_storage::account_analysis::principal_store::Record>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) account_principal_history:Option<nanfeng_storage::account_analysis::principal_store::History>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) broker_account_analysis: Option<nanfeng_storage::account_analysis::BrokerAnalysis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) fund_account_analysis: Option<nanfeng_storage::account_analysis::FundAnalysis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) broker_display_bootstrap: Option<nanfeng_storage::broker_months::DisplayBootstrap>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) broker_archive_account: Option<nanfeng_storage::broker_months::ArchiveAccount>,
    pub(crate) fund_display_bootstrap: Option<Vec<nanfeng_storage::fund_display_bootstrap::Saved>>,
    pub(crate) ibkr_screenshot: Option<nanfeng_storage::ibkr_screenshot::Record>,
    pub(crate) broker_asset_snapshot: Option<nanfeng_storage::broker_asset_snapshots::Record>,
    pub(crate) broker_pdf_preview: Option<nanfeng_storage::broker_pdf_archives::Preview>,
    pub(crate) broker_pdf_archive: Option<nanfeng_storage::broker_pdf_archives::Archive>,
    pub(crate) broker_pdf_view: Option<nanfeng_storage::broker_pdf_archives::View>,
    pub(crate) broker_pdf_raw: Option<Vec<u8>>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_activity_report:Option<nanfeng_core::broker_activity_pdf::Report>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_activity_binding:Option<nanfeng_storage::broker_activity_sources::Binding>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_daily_preview:Option<nanfeng_storage::broker_daily_sources::Preview>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_flex_daily_preview:Option<nanfeng_storage::broker_flex_daily_sources::Preview>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_daily_archive:Option<nanfeng_storage::broker_daily_sources::Archive>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub(crate) broker_holding_close_sources: Option<Vec<nanfeng_storage::broker_holding_days::CloseSource>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) broker_holding_day: Option<nanfeng_storage::broker_holding_days::HoldingDay>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub(crate) broker_holding_days: Option<Vec<nanfeng_storage::broker_holding_days::HoldingDay>>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub(crate) broker_local_analysis_summary: Option<nanfeng_storage::account_analysis::broker_local::BrokerLocalSummary>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_flex_daily_archive:Option<nanfeng_storage::broker_flex_daily_sources::Archive>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_daily_sources:Option<nanfeng_storage::broker_daily_sources::Sources>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_flex_daily_sources:Option<nanfeng_storage::broker_flex_daily_sources::Sources>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_daily_report:Option<nanfeng_core::broker_daily::Report>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_activity_sources:Option<nanfeng_storage::broker_activity_sources::Sources>,
    #[serde(skip_serializing_if="Option::is_none")]pub(crate) broker_activity_analysis:Option<nanfeng_storage::account_analysis::activity::Analysis>,
    pub(crate) broker_month_parsed: Option<nanfeng_storage::broker_months::ParsedMonth>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) broker_statement: Option<nanfeng_storage::broker_months::StatementRead>,
    pub(crate) broker_position_comparison: Option<Box<nanfeng_storage::broker_position_comparison::View>>,
    pub(crate) broker_position_coverage: Option<Box<nanfeng_storage::broker_position_comparison::CoverageReport>>,
    pub(crate) broker_nav_comparison: Option<Box<nanfeng_storage::broker_nav_comparison::View>>,
    pub(crate) broker_nav_recovered: Option<nanfeng_storage::broker_nav_comparison::RecoveredPage>,
    pub(crate) broker_economic_preview:Option<Box<nanfeng_storage::broker_economic_events::Preview>>,
    pub(crate) broker_cash_order_review_preview:Option<Box<nanfeng_storage::broker_economic_events::CashOrderReviewPreview>>,
    pub(crate) broker_cash_order_review_proof:Option<Box<nanfeng_storage::broker_economic_events::CashOrderReviewProof>>,
    pub(crate) broker_cash_order_review_cancelled_token:Option<String>,
    pub(crate) broker_economic_receipt:Option<Box<nanfeng_storage::broker_economic_events::Receipt>>,
    pub(crate) broker_position_recovered:Option<nanfeng_storage::broker_position_comparison::RecoveredPage>,
    pub(crate) broker_economic_cancelled_token:Option<String>,
    pub(crate) broker_dividend_preview:Option<Box<nanfeng_storage::broker_dividend_receipts::Preview>>,
    pub(crate) broker_dividend_receipt:Option<Box<nanfeng_storage::broker_dividend_receipts::Receipt>>,
    pub(crate) broker_dividend_cancelled_token:Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) database_health: Option<nanfeng_storage::ledger_workflow::DatabaseHealth>,
    pub(crate) security_history: Option<nanfeng_storage::security_revision::History>,
    pub(crate) fx_archive_history: Option<nanfeng_storage::financial_summary::FxArchiveHistory>,
    pub(crate) foundation_receipt: Option<nanfeng_storage::foundation_recovery::Receipt>,
    pub(crate) market_tool_notes: Option<Vec<nanfeng_storage::market_tools::ToolNote>>,
    pub(crate) market_insights: Option<Vec<nanfeng_core::market_insights::Insight>>,
    pub(crate) market_insight: Option<nanfeng_core::market_insights::Insight>,
    pub(crate) market_insight_reviews: Option<Vec<nanfeng_core::market_insights::Review>>,
    pub(crate) market_insight_original_links: Option<Vec<nanfeng_core::market_insights::OriginalLink>>,
    pub(crate) security_revision_preview:
        Option<Box<nanfeng_storage::security_revision::Preview>>,
    pub(crate) valuation_observation_preview:
        Option<Box<nanfeng_storage::identity_valuation::ObservationPreview>>,
    pub(crate) valuation_portfolio_source:
        Option<Box<nanfeng_core::valuation::OpportunityPortfolioSource>>,
    pub(crate) valuation_concentration_inventory:
        Option<Box<nanfeng_storage::identity_valuation::ConcentrationInventory>>,
    pub(crate) sync_view: Option<serde_json::Value>,
    pub(crate) sync_preview: Option<serde_json::Value>,
    pub(crate) watch_view: Option<Box<nanfeng_storage::identity_watch::View>>,
    pub(crate) watchlist_view: Option<nanfeng_storage::identity_watchlist::View>,
    pub(crate) watch_scheduler: Option<serde_json::Value>,
    pub(crate) watch_preview: Option<Box<nanfeng_storage::identity_watch::Preview>>,
    pub(crate) ai_view: Option<Box<nanfeng_storage::identity_ai::View>>,
    pub(crate) ai_preview: Option<Box<nanfeng_storage::identity_ai::Preview>>,
    pub(crate) ai_send_preview: Option<nanfeng_storage::ai_provider_workflow::SendSummary>,
    pub(crate) valuation_view: Option<Box<nanfeng_storage::identity_valuation::View>>,
    pub(crate) valuation_preview: Option<Box<nanfeng_storage::identity_valuation::Preview>>,
    pub(crate) valuation_calculation: Option<Box<nanfeng_core::valuation::ValuationCalculation>>,
    pub(crate) valuation_publication: Option<Box<nanfeng_core::valuation::ValuationPublication>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) valuation_cancelled_token: Option<String>,
    pub(crate) research_view: Option<Box<nanfeng_storage::identity_research::View>>,
    pub(crate) research_image_ocr: Option<nanfeng_core::research::ArchiveExtraction>,
    pub(crate) research_question_revision: Option<nanfeng_storage::research::questions::Revision>,
    pub(crate) research_question: Option<nanfeng_storage::research::questions::Question>,
    pub(crate) research_comparison: Option<Box<nanfeng_core::research::BranchComparison>>,
    pub(crate) research_preview: Option<Box<nanfeng_storage::identity_research::Preview>>,
    pub(crate) research_publication: Option<Box<nanfeng_core::research::ThesisPublication>>,
    pub(crate) research_decision: Option<Box<nanfeng_core::research::DecisionSnapshot>>,
    pub(crate) fund_settlement_view: Option<nanfeng_storage::fund_settlements::View>,
    pub(crate) fund_account_cash_preview: Option<nanfeng_storage::fund_account_cash::Preview>,
    pub(crate) fund_account_cash_receipt: Option<nanfeng_core::cash_reconciliation::DeclaredCashBalance>,
    pub(crate) fund_account_cash_page: Option<nanfeng_storage::fund_account_cash::Page>,
    pub(crate) fund_account_cash_lookup: Option<nanfeng_storage::fund_account_cash::Lookup>,
    pub(crate) fund_pending_source_preview: Option<nanfeng_storage::fund_pending_source::Preview>,
    pub(crate) fund_distribution_preview: Option<nanfeng_storage::fund_distribution_entitlements::Preview>,
    pub(crate) fund_distribution_receipt: Option<nanfeng_storage::fund_distribution_entitlements::Receipt>,
    pub(crate) fund_distribution_history: Option<Vec<nanfeng_core::fund_distribution_entitlements::Publication>>,
    pub(crate) fund_pending_source_receipt: Option<nanfeng_storage::fund_pending_source::Receipt>,
    pub(crate) fund_pending_source_page: Option<nanfeng_storage::fund_pending_source::Page>,
    pub(crate) fund_pending_source_lookup: Option<nanfeng_storage::fund_pending_source::Lookup>,
    pub(crate) fund_pending_source_profiles: Option<nanfeng_storage::fund_pending_source::ProfilePage>,
    pub(crate) fund_pending_redemption_source_preview: Option<nanfeng_storage::fund_pending_redemption_source::Preview>,
    pub(crate) fund_pending_redemption_source_receipt: Option<nanfeng_storage::fund_pending_redemption_source::Receipt>,
    pub(crate) fund_pending_redemption_source_page: Option<nanfeng_storage::fund_pending_redemption_source::Page>,
    pub(crate) fund_pending_redemption_source_lookup: Option<nanfeng_storage::fund_pending_redemption_source::Lookup>,
    pub(crate) fund_pending_redemption_source_profiles: Option<nanfeng_storage::fund_pending_source::ProfilePage>,
    pub(crate) fund_settlement_source_preview: Option<nanfeng_storage::fund_settlement_source::Preview>,
    pub(crate) fund_settlement_source_receipt: Option<nanfeng_storage::fund_settlement_source::Receipt>,
    pub(crate) fund_settlement_source_page: Option<nanfeng_storage::fund_settlement_source::Page>,
    pub(crate) fund_settlement_source_lookup: Option<nanfeng_storage::fund_settlement_source::Lookup>,
    pub(crate) fund_settlement_source_profiles: Option<nanfeng_storage::fund_pending_source::ProfilePage>,
    pub(crate) fund_pending_adjudication_preview: Option<nanfeng_storage::fund_pending_source::adjudication::Preview>,
    pub(crate) fund_pending_adjudication_receipt: Option<nanfeng_storage::fund_pending_source::adjudication::Receipt>,
    pub(crate) fund_pending_adjudication_page: Option<nanfeng_storage::fund_pending_source::adjudication::Page>,
    pub(crate) fund_pending_adjudication_lookup: Option<nanfeng_storage::fund_pending_source::adjudication::Lookup>,
    pub(crate) fund_settlement_preview: Option<Box<nanfeng_storage::fund_settlements::Preview>>,
    pub(crate) fund_institutions: Option<Vec<nanfeng_storage::fund_institutions::Institution>>,
    pub(crate) fund_orders_view: Option<nanfeng_storage::identity_fund_orders::View>,
    pub(crate) fund_order_preview: Option<nanfeng_storage::identity_fund_orders::Preview>,
    pub(crate) fund_confirmation_file: Option<nanfeng_storage::identity_fund_orders::File>,
    pub(crate) fund_view: Option<nanfeng_storage::identity_funds::View>,
    pub(crate) fund_lookup: Option<nanfeng_storage::identity_funds::FileLookup>,
    pub(crate) fund_profile: Option<nanfeng_core::fund_platforms::FundPlatformProfile>,
    pub(crate) fund_file: Option<nanfeng_storage::identity_funds::File>,
    pub(crate) fund_original: Option<nanfeng_core::research::OriginalReport>,
    pub(crate) fund_account_original: Option<nanfeng_storage::fund_account_originals::Original>,
    pub(crate) fund_account_original_scope: Option<nanfeng_storage::fund_account_originals::Scope>,
    pub(crate) fund_originals: Option<nanfeng_storage::identity_funds::OriginalPage>,
    pub(crate) fund_original_scope: Option<nanfeng_core::research::ResearchScope>,
    pub(crate) fund_preview: Option<FundPreview>,
    pub(crate) fund_receipt: Option<nanfeng_storage::identity_funds::Receipt>,
    pub(crate) fund_overlap_view: Option<Box<nanfeng_storage::identity_fund_overlap::View>>,
    pub(crate) fund_overlap_preview: Option<Box<nanfeng_storage::identity_fund_overlap::Preview>>,
    pub(crate) fund_overlap_value:
        Option<Box<nanfeng_core::fund_overlap::PersonalOverlapValueReport>>,
    pub(crate) portfolio_return_sources:
        Option<Box<nanfeng_storage::portfolio_returns::scoped::Sources>>,
    pub(crate) portfolio_return_preview:
        Option<Box<nanfeng_storage::portfolio_returns::scoped::Preview>>,
    pub(crate) portfolio_return_frozen:
        Option<Box<nanfeng_storage::portfolio_returns::scoped::Frozen>>,
    pub(crate) portfolio_return_history:
        Option<Vec<nanfeng_storage::portfolio_returns::scoped::Frozen>>,
    pub(crate) portfolio_return_contribution:
        Option<Box<nanfeng_core::contribution_attribution::ContributionReport>>,
    pub(crate) portfolio_return_transfer_fee_tax_cost:
        Option<Box<nanfeng_core::contribution_attribution::TransferCostReport>>,
    pub(crate) portfolio_return_trade_fee_tax_cost:
        Option<Box<nanfeng_core::contribution_attribution::TradeCostReport>>,
    pub(crate) portfolio_return_settled_term_interest:
        Option<Box<nanfeng_core::contribution_attribution::TermInterestReport>>,
    pub(crate) portfolio_return_declared_dividend_cash:
        Option<Box<nanfeng_core::contribution_attribution::DeclaredDividendReport>>,
    pub(crate) portfolio_return_declared_interest_cash:
        Option<Box<nanfeng_core::contribution_attribution::DeclaredDividendReport>>,
    pub(crate) portfolio_return_declared_fee_tax_cash:
        Option<Box<nanfeng_core::contribution_attribution::DeclaredExpenseReport>>,
    pub(crate) investment_review_view: Option<Box<nanfeng_storage::research::reviews::View>>,
    pub(crate) review_alert_handling: Option<Vec<nanfeng_storage::business_alerts::Handling>>,
    pub(crate) decision_alert_handling: Option<Vec<nanfeng_storage::business_alerts::DecisionHandling>>,
    pub(crate) sell_alert_handling: Option<Vec<nanfeng_storage::business_alerts::SellHandling>>,
    pub(crate) meeting_alert_handling: Option<Vec<nanfeng_storage::business_alerts::MeetingHandling>>,
    pub(crate) fund_settlement_alert_handling: Option<Vec<nanfeng_storage::business_alerts::FundSettlementHandling>>,
    pub(crate) investment_review_preview: Option<Box<nanfeng_storage::research::reviews::Preview>>,
    pub(crate) investment_review_frozen: Option<Box<nanfeng_storage::research::reviews::Frozen>>,
    pub(crate) meeting_view: Option<Box<nanfeng_storage::research::meeting_calendar::View>>,
    pub(crate) meeting_preview: Option<Box<nanfeng_storage::research::meeting_calendar::Preview>>,
    pub(crate) meeting_saved: Option<Box<nanfeng_storage::research::meeting_calendar::Fact>>,
    pub(crate) corporate_source_preview:
        Option<Box<nanfeng_storage::corporate_return_sources::Preview>>,
    pub(crate) corporate_source_frozen:
        Option<Box<nanfeng_storage::corporate_return_sources::Frozen>>,
    pub(crate) corporate_source_view: Option<Box<nanfeng_storage::corporate_return_sources::View>>,
    pub(crate) dividend_receipt_view: Option<nanfeng_storage::dividend_cash_receipts::View>,
    pub(crate) dividend_receipt_preview: Option<nanfeng_storage::dividend_cash_receipts::Preview>,
    pub(crate) dividend_receipt_saved: Option<nanfeng_storage::dividend_cash_receipts::Saved>,
    pub(crate) corporate_application_preview: Option<nanfeng_storage::corporate_application_workflow::Preview>,
    pub(crate) corporate_application_saved: Option<nanfeng_storage::corporate_application_workflow::Saved>,
    pub(crate) corporate_application_report: Option<nanfeng_core::action_application::ActionReport>,
    pub(crate) corporate_successor_preview: Option<nanfeng_storage::corporate_successor_delivery_workflow::Preview>,
    pub(crate) corporate_successor_saved: Option<nanfeng_storage::corporate_successor_delivery_workflow::Saved>,
    pub(crate) market_quote_inventory: Option<Box<nanfeng_storage::market_quote::Inventory>>,
    pub(crate) market_quote_preview: Option<Box<nanfeng_storage::market_quote::Preview>>,
    pub(crate) market_quote_snapshot: Option<Box<nanfeng_core::market_intake::MarketSnapshot>>,
    pub(crate) sell_price_observation:
        Option<Box<nanfeng_storage::research::sell_followup::price::Observation>>,
    pub(crate) sell_followup_view: Option<Box<nanfeng_storage::research::sell_followup::View>>,
    pub(crate) sell_followup_preview:
        Option<Box<nanfeng_storage::research::sell_followup::Preview>>,
    pub(crate) sell_followup_saved: Option<Box<nanfeng_storage::research::sell_followup::Fact>>,
    pub(crate) typed_decision_view: Option<Box<nanfeng_storage::research::decisions::links::View>>,
    pub(crate) typed_decision_listings: Option<Vec<nanfeng_core::securities::ListingVersion>>,
    pub(crate) typed_decision_preview: Option<Box<nanfeng_storage::research::decisions::Preview>>,
    pub(crate) typed_decision_frozen: Option<Box<nanfeng_storage::research::decisions::Frozen>>,
    pub(crate) execution_link_choices:
        Option<Vec<nanfeng_storage::research::decisions::links::TradeSource>>,
    pub(crate) execution_link_preview:
        Option<Box<nanfeng_storage::research::decisions::links::Preview>>,
    pub(crate) execution_link_saved:
        Option<Box<nanfeng_storage::research::decisions::links::Saved>>,
    pub(crate) fund_execution_link_choices:
        Option<Vec<nanfeng_storage::research::decisions::fund_links::FundSource>>,
    pub(crate) fund_execution_link_view:
        Option<Box<nanfeng_storage::research::decisions::fund_links::View>>,
    pub(crate) fund_execution_link_preview:
        Option<Box<nanfeng_storage::research::decisions::fund_links::Preview>>,
    pub(crate) fund_execution_link_saved:
        Option<Box<nanfeng_storage::research::decisions::fund_links::Saved>>,
    pub(crate) summary_scope_inventory: Option<Box<nanfeng_storage::fund_portfolio::Inventory>>,
    pub(crate) summary_scope_preview: Option<Box<nanfeng_storage::fund_portfolio::Preview>>,
    pub(crate) summary_scope: Option<Box<nanfeng_storage::fund_portfolio::Scope>>,
    pub(crate) summary: Option<Box<nanfeng_storage::financial_summary::Report>>,
    pub(crate) summary_fx_sources: Option<Vec<nanfeng_storage::financial_summary::FxSourceDetail>>,
    pub(crate) summary_fund_performance: Option<Box<nanfeng_storage::fund_performance::Performance>>,
    pub(crate) fund_profit_order_sources: Option<Box<nanfeng_storage::fund_performance::OrderPage>>,
    pub(crate) net_worth: Option<Box<nanfeng_storage::financial_summary::NetWorthReport>>,
    pub(crate) summary_net_worth_preview: Option<Box<nanfeng_storage::financial_summary::FrozenNetWorth>>,
    pub(crate) summary_frozen: Option<Box<nanfeng_storage::financial_summary::Frozen>>,
    pub(crate) summary_history: Option<Vec<nanfeng_storage::financial_summary::Frozen>>,
    pub(crate) fx_context: Option<nanfeng_core::fx_reporting::FxContext>,
    pub(crate) fx_archive_receipt: Option<nanfeng_storage::financial_summary::FxArchiveReceipt>,
    pub(crate) market_review_preview: Option<nanfeng_storage::market_review::Preview>,
    pub(crate) market_decision: Option<nanfeng_storage::market_review::Decision>,
    pub(crate) terminal: Option<nanfeng_storage::financial_terminal::Terminal>,
    pub(crate) market_record: Option<nanfeng_core::market_intake::MarketRecord>,
    pub(crate) switch_preview: Option<nanfeng_storage::active_finance::Preview>,
    pub(crate) switch_status: Option<nanfeng_storage::active_finance::Status>,
    pub(crate) readonly: bool,
    pub(crate) cash_reports: Vec<nanfeng_storage::financial_files::CashCheck>,
    pub(crate) cash_reports_error: Option<String>,
    pub(crate) file_page: Option<Vec<nanfeng_storage::financial_files::FileSummary>>,
    pub(crate) recovery_preview: Option<nanfeng_storage::financial_recovery::Preview>,
    pub(crate) recovery_research: Option<nanfeng_storage::financial_recovery::ResearchSummary>,
    pub(crate) recovery_workspaces: Vec<nanfeng_storage::financial_recovery::Workspace>,
    pub(crate) holding_source: Option<nanfeng_storage::holding_checks::Source>,
    pub(crate) holding_sources: Option<Vec<nanfeng_storage::holding_checks::SourceSummary>>,
    pub(crate) holding_report: Option<nanfeng_storage::holding_checks::Report>,
    pub(crate) holding_reports: Vec<nanfeng_storage::holding_checks::Report>,
    pub(crate) securities: Vec<nanfeng_storage::ledger_workflow::SecurityInfo>,
    pub(crate) files: Vec<nanfeng_storage::financial_files::FileSummary>,
    pub(crate) file: Option<nanfeng_storage::financial_files::FileSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) archive_trade_table_preview: Option<nanfeng_core::archive_trade_table::Preview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) archive_trade_table_absent: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) archive_mapping_templates: Option<Vec<nanfeng_storage::archive_mapping_templates::Rule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) archive_mapping_template: Option<nanfeng_storage::archive_mapping_templates::Rule>,
    pub(crate) file_review: Option<nanfeng_storage::financial_files::FileReview>,
    pub(crate) file_receipt: Option<nanfeng_storage::financial_files::FileReceipt>,
    pub(crate) cash_check: Option<nanfeng_storage::financial_files::CashCheck>,
    pub(crate) activity_cash_comparison: Option<nanfeng_storage::financial_files::ActivityCashComparison>,
    pub(crate) activity_cash_mapping: Option<ActivityCashMappingView>,
    pub(crate) activity_cash_import_preview: Option<nanfeng_storage::financial_files::ActivityCashImportPreview>,
    pub(crate) activity_cash_import_receipt: Option<nanfeng_storage::financial_files::ActivityCashImportReceipt>,
    pub(crate) activity_cash_import_cancelled: Option<String>,
    pub(crate) backup: Option<nanfeng_storage::financial_files::BackupInfo>,
    pub(crate) backup_materials: Option<Vec<nanfeng_storage::financial_files::RecoveryMaterialHandle>>,
    pub(crate) backup_packages: Option<Vec<nanfeng_storage::financial_files::BackupPackage>>,
    pub(crate) recovery_code: Option<String>,
    pub(crate) restored: Option<nanfeng_storage::financial_files::RestoredInfo>,
    pub(crate) unlocked: bool,
    pub(crate) location: String,
    pub(crate) accounts: Vec<AccountInfo>,
    pub(crate) snapshot: Option<Snapshot>,
    pub(crate) term_deposits: Option<Vec<nanfeng_storage::term_deposits::DepositView>>,
    pub(crate) term_funding_preview: Option<nanfeng_storage::ledger_workflow::TermFundingCorrectionPreview>,
    pub(crate) term_funding_confirmation: Option<nanfeng_storage::ledger_workflow::TermFundingCorrectionConfirmation>,
    pub(crate) term_imported_funding_preview: Option<nanfeng_storage::ledger_workflow::TermImportedFundingCorrectionPreview>,
    pub(crate) term_imported_funding_confirmation: Option<nanfeng_storage::ledger_workflow::TermFundingCorrectionConfirmation>,
    pub(crate) term_settlement_correction_preview: Option<nanfeng_storage::ledger_workflow::TermSettlementCorrectionPreview>,
    pub(crate) term_settlement_correction_confirmation: Option<nanfeng_storage::ledger_workflow::TermSettlementCorrectionConfirmation>,
    pub(crate) term_imported_settlement_correction_preview: Option<nanfeng_storage::ledger_workflow::TermSettlementCorrectionPreview>,
    pub(crate) term_imported_settlement_correction_confirmation: Option<nanfeng_storage::ledger_workflow::TermSettlementCorrectionConfirmation>,
    pub(crate) liability_view: Option<nanfeng_storage::liabilities::View>,
    pub(crate) liability_preview: Option<nanfeng_storage::ledger_workflow::LiabilityPreview>,
    pub(crate) liability_confirmation:
        Option<nanfeng_storage::ledger_workflow::LiabilityConfirmation>,
    pub(crate) liability_history_preview:
        Option<nanfeng_storage::ledger_workflow::LiabilityHistoryPreview>,
    pub(crate) liability_history_confirmation:
        Option<nanfeng_storage::ledger_workflow::LiabilityHistoryConfirmation>,
    pub(crate) liability_cash_view: Option<nanfeng_storage::liability_cash_bindings::View>,
    pub(crate) liability_cash_preview:
        Option<nanfeng_storage::ledger_workflow::LiabilityCashPreview>,
    pub(crate) liability_cash_confirmation:
        Option<nanfeng_storage::ledger_workflow::LiabilityCashConfirmation>,
    pub(crate) trade_cash_view: Option<nanfeng_storage::trade_cash_bindings::View>,
    pub(crate) trade_cash_preview: Option<nanfeng_storage::ledger_workflow::TradeCashPreview>,
    pub(crate) trade_cash_confirmation:
        Option<nanfeng_storage::ledger_workflow::TradeCashConfirmation>,
    pub(crate) preview: Option<Preview>,
    pub(crate) already_confirmed: bool,
    pub(crate) receipt: Option<nanfeng_storage::engineering_ledger::ReceiptStatus>,
}
// Shared by the authenticated facade and the broad dispatcher. Keep the
// archive-only path out of the all-workflow stack frame without changing rules.
pub(crate) fn execute_archive_table<K: nanfeng_storage::credentials::KeyRepository>(ledger:&mut Ledger<K>,request:&Request,now:i64,authenticated:bool,response:&mut Response)->Result<bool,String>{
    match request {
        Request::ArchiveTradeTablePreview{original_id,template,corrections}=>{
            if !authenticated{return Err("表行映射需已认证身份".into())}
            let o=ledger.archive_table_original(original_id)?;
            response.archive_trade_table_preview=Some(nanfeng_core::archive_trade_table::preview(&o,template,corrections)?);
        }
        Request::ArchiveMappingTemplates=>{
            if !authenticated{return Err("模板读取需已认证身份".into())}
            response.archive_mapping_templates=Some(ledger.archive_mapping_templates()?);
        }
        Request::ArchiveMappingTemplateSave{original_id,template,corrections,expected_preview}=>{
            if !authenticated{return Err("模板保存需已认证身份".into())}
            response.archive_mapping_template=Some(ledger.save_archive_mapping_template(original_id,template,corrections,expected_preview,now)?);
        }
        Request::ArchiveTradeTableReceipt{confirmation}=>{
            if !authenticated{return Err("回读表行来源需已认证身份".into())}
            let o=ledger.archive_table_original(&confirmation.original_id)?;
            response.archive_trade_table_preview=Some(nanfeng_core::archive_trade_table::confirmed(&o,confirmation)?);
            response.file=ledger.archive_table_receipt(confirmation)?;
            response.archive_trade_table_absent=Some(response.file.is_none());
        }
        Request::ArchiveTradeTableConfirm{confirmation}=>{
            if !authenticated{return Err("字段确认需已认证身份".into())}
            let o=ledger.archive_table_original(&confirmation.original_id)?;
            let p=nanfeng_core::archive_trade_table::confirmed(&o,confirmation)?;
            let csv=nanfeng_core::archive_trade_table::csv(&p)?;
            let policy=crate::broker_adapter::Policy{date_format:"rfc3339".into(),offset_minutes:0,negative_commission:false,settlement_clock:String::new()};
            let mut normalized=crate::broker_adapter::normalize(csv.as_bytes(),&policy)?;
            normalized.document.version=nanfeng_core::archive_trade_table::VERSION.into();
            for (row,source) in normalized.document.rows.iter_mut().zip(&p.rows){row.line=source.line as usize}
            normalized.policy["archive_trade_table"]=serde_json::to_value(confirmation).map_err(|e|e.to_string())?;
            response.file=Some(ledger.archive_reviewed_table(format!("archive-table-{}.{}",o.id,o.archive_extraction.as_ref().map(|x|x.format.as_str()).unwrap_or("txt")),o.document,normalized,now)?);
        }
        _=>return Ok(false),
    }
    Ok(true)
}
pub(crate) fn execute_dividend<K: nanfeng_storage::credentials::KeyRepository>(ledger:&mut Ledger<K>,request:&Request,now:i64,response:&mut Response)->Result<bool,String>{
    match request {
        Request::DividendReceiptView{account,business_ms}=>response.dividend_receipt_view=Some(ledger.dividend_receipt_view(account,*business_ms,now)?),
        Request::DividendReceiptPrepare{draft}=>response.dividend_receipt_preview=Some(ledger.prepare_dividend_receipt(draft.clone(),now)?),
        Request::DividendReceiptFinish{token,confirmed}=>response.dividend_receipt_saved=ledger.finish_dividend_receipt(token,*confirmed,now)?,
        Request::DividendReceiptRead{token}=>response.dividend_receipt_saved=ledger.read_dividend_receipt(token)?,
        Request::CorporateApplicationPrepare{draft}=>response.corporate_application_preview=Some(ledger.prepare_corporate_application(draft.clone(),now)?),
        Request::CorporateApplicationFinish{token,confirmed}=>response.corporate_application_saved=ledger.finish_corporate_application(token,*confirmed,now)?,
        Request::CorporateApplicationRead{token}=>response.corporate_application_saved=ledger.read_corporate_application(token)?,
        Request::CorporateApplicationInspect{token}=>response.corporate_application_report=Some(ledger.inspect_corporate_application(token,now)?),
        Request::CorporateSuccessorPrepare{draft}=>response.corporate_successor_preview=Some(ledger.prepare_corporate_successor(draft.clone(),now)?),
        Request::CorporateSuccessorFinish{token,confirmed}=>response.corporate_successor_saved=ledger.finish_corporate_successor(token,*confirmed,now)?,
        Request::CorporateSuccessorRead{token}=>response.corporate_successor_saved=ledger.read_corporate_successor(token)?,
        _=>return Ok(false),
    }
    Ok(true)
}
pub(crate) fn execute<K: nanfeng_storage::credentials::KeyRepository>(
    ledger: &mut Ledger<K>,
    request: Request,
    now: i64,
) -> Result<Response, String> {
    execute_context(ledger, request, now, None, None)
}
pub(crate) fn execute_context<K: nanfeng_storage::credentials::KeyRepository>(
    ledger: &mut Ledger<K>,
    request: Request,
    now: i64,
    root: Option<&std::path::Path>,
    keys: Option<Arc<K>>,
) -> Result<Response, String> {
    let mut response = Response::default();
    match request {
        Request::DatabaseHealth => {
            response.database_health = Some(ledger.database_health(now));
            return Ok(response);
        }
        Request::SyncView => {
            response.sync_view = Some(serde_json::json!({"a":ledger.sync_view()?}));
        }
        Request::SyncPrepare { .. } | Request::SyncConfirm { .. } => {
            return Err("同步必须通过身份审阅入口".into());
        }
        Request::WatchView => {
            response.watch_view = Some(Box::new(ledger.watch_view()?));
        }
        Request::WatchlistView | Request::WatchlistSet { .. } => {
            return Err("自选仅通过当前身份加密工作区访问".into());
        }
        Request::WatchPrepare { .. } | Request::WatchConfirm { .. } | Request::WatchScheduler { .. }
        | Request::WatchSchedulerState | Request::WatchSchedulerStopAll | Request::WatchNotificationControl { .. } => {
            return Err("观察动作必须通过身份预览".into());
        }
        Request::AiView => {
            response.ai_view = Some(Box::new(ledger.ai_view()?));
        }
        Request::AiPrepare { .. } | Request::AiConfirm { .. } | Request::AiSendPrepare { .. } | Request::AiSendConfirm { .. } | Request::AiSendCancel { .. } => {
            return Err("AI动作必须通过身份预览".into());
        }
        Request::ValuationView { selection } => {
            response.valuation_view = Some(Box::new(ledger.valuation_view(&selection, now)?));
        }
        Request::ValuationCandidate {
            candidate,
            confirmed,
        } => {
            response.valuation_calculation = Some(Box::new(
                ledger.valuation_candidate(&candidate, confirmed, now)?,
            ));
        }
        Request::ValuationObservationPrepare { .. }
        | Request::ValuationObservationFromSummaryPrepare { .. }
        | Request::ValuationObservationFromSummaryConcentrationPrepare { .. }
        | Request::ValuationObservationFinish { .. } => {
            return Err("机会观察必须通过身份预览".into());
        }
        Request::ValuationPortfolioSource {
            summary_id,
            selection,
        } => {
            response.valuation_portfolio_source = Some(Box::new(
                ledger.valuation_portfolio_source(&summary_id, &selection)?,
            ));
        }
        Request::ValuationConcentrationInventory {
            summary_id,
            selection,
        } => {
            response.valuation_concentration_inventory = Some(Box::new(
                ledger.valuation_concentration_inventory(&summary_id, &selection)?,
            ));
        }
        Request::ValuationPrepare { .. } | Request::ValuationFinish { .. } => {
            return Err("估值发布必须通过身份预览".into());
        }
        Request::ResearchView { selection } => {
            response.research_view = Some(Box::new(ledger.research_view(&selection, now)?));
        }
        Request::ResearchCompare { selection } => {
            response.research_comparison =
                Some(Box::new(ledger.research_compare(&selection, now)?));
        }
        Request::ResearchSave { fact, authorized } => {
            ledger.research_save(&fact, authorized, now)?;
        }
        Request::ResearchImageOcr { .. } | Request::ResearchPdfScan { .. } | Request::ResearchImageRead { .. } | Request::ResearchImageChoose { .. } | Request::ResearchPdfChoose { .. } => return Err("图像OCR须由当前身份研究候选入口执行".into()),
        Request::ResearchQuestionRevisionSave { draft, authorized } => {
            response.research_question_revision = Some(ledger.research_question_revision_save(&draft, authorized, now)?);
        }
        Request::ResearchQuestionSave { draft, authorized } => {
            response.research_question = Some(ledger.research_question_save(&draft, authorized, now)?);
        }
        Request::ResearchDecision {
            publication_id,
            stage,
            rationale,
            context,
            confirmed,
        } => {
            response.research_decision = Some(Box::new(ledger.research_decision(
                &publication_id,
                stage,
                &rationale,
                &context,
                confirmed,
                now,
            )?));
        }
        Request::ResearchPrepare { .. } | Request::ResearchFinish { .. } => {
            return Err("研究发布必须通过当前身份预览".into());
        }
        Request::FundSettlementView => {
            response.fund_settlement_view = Some(ledger.fund_settlement_view()?);
        }
        Request::FundSettlementArchive {
            order_id,
            name,
            raw,
            authorized,
        } => {
            ledger.archive_fund_settlement(&order_id, name, raw, authorized, now)?;
            response.fund_settlement_view = Some(ledger.fund_settlement_view()?);
        }
        Request::FundOrdersView => {
            response.fund_orders_view = Some(ledger.fund_order_view(now)?);
            response.fund_institutions = Some(ledger.fund_institutions()?);
        }
        Request::FundTerminationArchive {
            order_id,
            name,
            raw,
            authorized,
        } => {
            ledger.archive_fund_termination(&order_id, name, raw, authorized, now)?;
            response.fund_orders_view = Some(ledger.fund_order_view(now)?);
        }
        Request::FundConfirmationArchive {
            order_id,
            name,
            raw,
            authorized,
        } => {
            response.fund_confirmation_file =
                Some(ledger.archive_fund_confirmation(&order_id, name, raw, authorized, now)?);
            response.fund_orders_view = Some(ledger.fund_order_view(now)?);
        }

        Request::FundView => {
            response.fund_view = Some(ledger.fund_view()?);
        }
        Request::FundHistoryPage { before } => {
            response.fund_view = Some(ledger.fund_history_page(before.as_deref())?);
        }
        Request::FundFileById { file_id } => {
            response.fund_lookup = Some(ledger.fund_file_by_id(&file_id)?);
        }
        Request::FundFileMatch { profile_id, raw } => {
            if raw.len() > 16384 { return Err("基金资料核对上限16KiB".into()); }
            response.fund_lookup = Some(ledger.fund_file_match(&profile_id, &nanfeng_core::research::bytes_hash(&raw))?);
        }
        Request::FundOverlapView => {
            response.fund_overlap_view = Some(Box::new(ledger.fund_overlap_view()?));
        }
        Request::FundOverlapValue {
            report_fingerprint,
            summary_id,
        } => {
            response.fund_overlap_value = Some(Box::new(
                ledger.fund_overlap_value(&report_fingerprint, &summary_id)?,
            ));
            response.fund_overlap_view = Some(Box::new(ledger.fund_overlap_view()?));
        }
        Request::FundOverlapFactPrepare { draft } => {
            response.fund_overlap_preview =
                Some(Box::new(ledger.prepare_fund_overlap_fact(*draft, now)?));
            response.fund_overlap_view = Some(Box::new(ledger.fund_overlap_view()?));
        }
        Request::FundOverlapReportPrepare { request } => {
            response.fund_overlap_preview =
                Some(Box::new(ledger.prepare_fund_overlap_report(request, now)?));
            response.fund_overlap_view = Some(Box::new(ledger.fund_overlap_view()?));
        }
        Request::FundOverlapFinish {
            token,
            publish,
            confirmed,
        } => {
            response.fund_overlap_view = Some(Box::new(
                ledger.finish_fund_overlap(&token, publish, confirmed, now)?,
            ));
        }
        Request::FundInstitutionAccountConfigure {platform,institution,label,enabled,reason,confirmed} => {
            response.fund_profile=Some(ledger.configure_fund_institution_account(platform,institution,label,enabled,reason,confirmed,now)?);
            response.fund_view=Some(ledger.fund_view()?);
        }
        Request::FundAccountConfigure {
            platform,
            account_id,
            label,
            enabled,
            reason,
            confirmed,
        } => {
            response.fund_profile = Some(ledger.configure_fund_account(
                platform, account_id, label, enabled, reason, confirmed, now,
            )?);
            response.fund_view = Some(ledger.fund_view()?);
        }
        Request::FundConfigure {
            platform,
            enabled,
            reason,
            confirmed,
        } => {
            response.fund_profile = Some(ledger.configure_fund(platform, enabled, reason, confirmed, now)?);
            response.fund_view = Some(ledger.fund_view()?);
        }
        Request::FundOriginal { file_id } => {
            match ledger.fund_linked_original(&file_id)? {nanfeng_storage::fund_account_originals::Document::Research(o)=>response.fund_original=Some(o),nanfeng_storage::fund_account_originals::Document::Account(o)=>response.fund_account_original=Some(o)}
        }
        Request::FundOriginals { profile_id, offset } => {
            response.fund_originals = Some(ledger.fund_originals(&profile_id, offset)?);
        }
        Request::FundOriginalCandidate { profile_id, original_id } => {
            match ledger.fund_original_document(&profile_id, &original_id)? {nanfeng_storage::fund_account_originals::Document::Research(o)=>response.fund_original=Some(o),nanfeng_storage::fund_account_originals::Document::Account(o)=>response.fund_account_original=Some(o)}
        }
        Request::FundOriginalScope { profile_id, file_id } => {
            response.fund_original_scope = Some(ledger.fund_original_scope(&profile_id, &file_id)?);
        }
        Request::FundOriginalArchive { profile_id, file_id, original, authorized } => {
            response.fund_original = Some(ledger.archive_fund_original(&profile_id, &file_id, &original, authorized, now)?);
        }
        Request::FundAccountOriginalScope { profile_id } => {response.fund_account_original_scope=Some(ledger.fund_account_original_scope(&profile_id)?);}
        Request::FundAccountCashPrepare { draft } => {response.fund_account_cash_preview=Some(ledger.prepare_fund_account_cash(draft,now)?);}
        Request::FundAccountCashConfirm { preview, confirmed } => {response.fund_account_cash_receipt=Some(ledger.confirm_fund_account_cash(&preview,confirmed,now)?);}
        Request::FundAccountCashPage { account,before } => {response.fund_account_cash_page=Some(ledger.fund_account_cash_page(&account,before.as_deref(),now)?);}
        Request::FundAccountCashById { account,id } => {response.fund_account_cash_lookup=Some(ledger.fund_account_cash_by_id(&account,&id,now)?);}
        Request::FundPendingSourcePrepare { draft } => {response.fund_pending_source_preview=Some(ledger.prepare_fund_pending_source(draft,now)?);}
        Request::FundDistributionPrepare { draft } => {response.fund_distribution_preview=Some(ledger.prepare_fund_distribution_entitlement(draft,now)?);}
        Request::FundDistributionConfirm { preview,confirmed } => {response.fund_distribution_receipt=Some(ledger.confirm_fund_distribution_entitlement(&preview,confirmed,now)?);}
        Request::FundDistributionHistory => {response.fund_distribution_history=Some(ledger.fund_distribution_entitlement_history()?);}
        Request::FundPendingSourceConfirm { preview,confirmed } => {response.fund_pending_source_receipt=Some(ledger.confirm_fund_pending_source(&preview,confirmed,now)?);}
        Request::FundPendingSourcePage { profile_id,account,before } => {response.fund_pending_source_page=Some(ledger.fund_pending_source_page(&profile_id,&account,before.as_deref(),now)?);}
        Request::FundPendingSourceById { profile_id,account,id } => {response.fund_pending_source_lookup=Some(ledger.fund_pending_source_by_id(&profile_id,&account,&id,now)?);}
        Request::FundPendingSourceProfiles { account,before } => {response.fund_pending_source_profiles=Some(ledger.fund_pending_source_profiles(&account,before.as_deref(),now)?);}
        Request::FundPendingSourceOriginal { profile_id,account,id } => {response.fund_account_original=Some(ledger.fund_pending_source_original(&profile_id,&account,&id,now)?);}
        Request::FundPendingRedemptionSourcePrepare { draft } => {response.fund_pending_redemption_source_preview=Some(ledger.prepare_fund_pending_redemption_source(draft,now)?);}
        Request::FundPendingRedemptionSourceConfirm { preview,confirmed } => {response.fund_pending_redemption_source_receipt=Some(ledger.confirm_fund_pending_redemption_source(&preview,confirmed,now)?);}
        Request::FundPendingRedemptionSourcePage { profile_id,account,before } => {response.fund_pending_redemption_source_page=Some(ledger.fund_pending_redemption_source_page(&profile_id,&account,before.as_deref(),now)?);}
        Request::FundPendingRedemptionSourceById { profile_id,account,id } => {response.fund_pending_redemption_source_lookup=Some(ledger.fund_pending_redemption_source_by_id(&profile_id,&account,&id,now)?);}
        Request::FundPendingRedemptionSourceOriginal { profile_id,account,id } => {response.fund_account_original=Some(ledger.fund_pending_redemption_source_original(&profile_id,&account,&id,now)?);}
        Request::FundPendingRedemptionSourceProfiles { account,before } => {response.fund_pending_redemption_source_profiles=Some(ledger.fund_pending_redemption_source_profiles(&account,before.as_deref(),now)?);}
        Request::FundSettlementSourcePrepare { draft } => {response.fund_settlement_source_preview=Some(ledger.prepare_fund_settlement_source(draft,now)?);}
        Request::FundSettlementSourceConfirm { preview,confirmed } => {response.fund_settlement_source_receipt=Some(ledger.confirm_fund_settlement_source(&preview,confirmed,now)?);}
        Request::FundSettlementSourcePage { profile_id,account,before } => {response.fund_settlement_source_page=Some(ledger.fund_settlement_source_page(&profile_id,&account,before.as_deref(),now)?);}
        Request::FundSettlementSourceById { profile_id,account,id } => {response.fund_settlement_source_lookup=Some(ledger.fund_settlement_source_by_id(&profile_id,&account,&id,now)?);}
        Request::FundSettlementSourceOriginal { profile_id,account,id } => {response.fund_account_original=Some(ledger.fund_settlement_source_original(&profile_id,&account,&id,now)?);}
        Request::FundSettlementSourceProfiles { account,before } => {response.fund_settlement_source_profiles=Some(ledger.fund_settlement_source_profiles(&account,before.as_deref(),now)?);}
        Request::FundPendingAdjudicationPrepare { draft } => {response.fund_pending_adjudication_preview=Some(ledger.prepare_fund_pending_adjudication(draft,now)?);}
        Request::FundPendingAdjudicationConfirm { preview,confirmed } => {response.fund_pending_adjudication_receipt=Some(ledger.confirm_fund_pending_adjudication(&preview,confirmed,now)?);}
        Request::FundPendingAdjudicationPage { account,before } => {response.fund_pending_adjudication_page=Some(ledger.fund_pending_adjudication_page(&account,before.as_deref(),now)?);}
        Request::FundPendingAdjudicationById { account,id } => {response.fund_pending_adjudication_lookup=Some(ledger.fund_pending_adjudication_by_id(&account,&id,now)?);}
        Request::FundAccountImageOcr {..} | Request::FundAccountPdfScan {..} | Request::FundAccountImageRead {..} | Request::FundAccountImageChoose {..} | Request::FundAccountPdfChoose {..} => return Err("账户OCR须由当前身份候选入口执行".into()),
        Request::FundAccountOriginalArchive { profile_id, original, authorized } => {response.fund_account_original=Some(ledger.archive_fund_account_original(&profile_id,&original,authorized,now)?);}
        Request::FundArchive {
            profile_id,
            name,
            raw,
            authorized,
        } => {
            response.fund_file =
                Some(ledger.archive_fund(&profile_id, name, raw, authorized, now)?);
            response.fund_view = Some(ledger.fund_view()?);
        }

        Request::PortfolioReturnSources { mut query } => {
            if query.summary.known_ms == 0 {
                query.summary.known_ms = now;
            }
            response.portfolio_return_sources =
                Some(Box::new(ledger.portfolio_return_sources(&query)?));
        }
        Request::PortfolioReturnHistory => {
            response.portfolio_return_history = Some(ledger.portfolio_return_history()?);
        }
        Request::PortfolioReturnHistoryPage { offset } => {
            response.portfolio_return_history = Some(ledger.portfolio_return_history_page(offset)?);
        }
        Request::PortfolioReturnById { id } => {
            response.portfolio_return_frozen = Some(Box::new(ledger.portfolio_return_by_id(&id)?));
        }
        Request::PortfolioReturnContribution { id } => {
            response.portfolio_return_contribution =
                Some(Box::new(ledger.portfolio_return_contribution(&id)?));
        }
        Request::PortfolioReturnTransferFeeTaxCost { id } => {
            response.portfolio_return_transfer_fee_tax_cost =
                Some(Box::new(ledger.portfolio_return_transfer_fee_tax_cost(&id)?));
        }
        Request::PortfolioReturnTradeFeeTaxCost { id } => {
            response.portfolio_return_trade_fee_tax_cost =
                Some(Box::new(ledger.portfolio_return_trade_fee_tax_cost(&id)?));
        }
        Request::PortfolioReturnSettledTermInterest { id } => {
            response.portfolio_return_settled_term_interest =
                Some(Box::new(ledger.portfolio_return_settled_term_interest(&id)?));
        }
        Request::PortfolioReturnDeclaredDividendCash { id } => {
            response.portfolio_return_declared_dividend_cash =
                Some(Box::new(ledger.portfolio_return_declared_dividend_cash(&id)?));
        }
        Request::PortfolioReturnDeclaredInterestCash { id } => {
            response.portfolio_return_declared_interest_cash =
                Some(Box::new(ledger.portfolio_return_declared_interest_cash(&id)?));
        }
        Request::PortfolioReturnDeclaredFeeTaxCash { id } => {
            response.portfolio_return_declared_fee_tax_cash =
                Some(Box::new(ledger.portfolio_return_declared_fee_tax_cash(&id)?));
        }
        Request::InvestmentReviewView => {
            response.investment_review_view = Some(Box::new(ledger.investment_review_view()?));
        }
        Request::ReviewAlertView => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            response.review_alert_handling = Some(ledger.review_alert_view()?);
        }
        Request::ReviewAlertHandle { review_id, action_id, choice, snoozed_until_ms, reason } => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            ledger.handle_review_alert(&review_id, &action_id, choice, snoozed_until_ms, &reason, now)?;
            response.review_alert_handling = Some(ledger.review_alert_view()?);
        }
        Request::DecisionAlertView => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            response.decision_alert_handling = Some(ledger.decision_alert_view()?);
        }
        Request::DecisionAlertHandle { decision_id, choice, snoozed_until_ms, reason } => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            ledger.handle_decision_alert(&decision_id, choice, snoozed_until_ms, &reason, now)?;
            response.decision_alert_handling = Some(ledger.decision_alert_view()?);
        }
        Request::SellAlertView => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            response.sell_alert_handling = Some(ledger.sell_alert_view()?);
        }
        Request::SellAlertHandle { candidate_id, choice, snoozed_until_ms, reason } => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            ledger.handle_sell_alert(&candidate_id, choice, snoozed_until_ms, &reason, now)?;
            response.sell_alert_handling = Some(ledger.sell_alert_view()?);
        }
        Request::MeetingAlertView => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            response.meeting_alert_handling = Some(ledger.meeting_alert_view()?);
        }
        Request::MeetingAlertHandle { plan_id, candidate_id, index, choice, snoozed_until_ms, reason } => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            ledger.handle_meeting_alert(&plan_id, &candidate_id, index, choice, snoozed_until_ms, &reason, now)?;
            response.meeting_alert_handling = Some(ledger.meeting_alert_view()?);
        }
        Request::FundSettlementAlertView => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            response.fund_settlement_alert_handling = Some(ledger.fund_settlement_alert_view()?);
        }
        Request::FundSettlementAlertHandle { receipt_id, choice, snoozed_until_ms, reason } => {
            if root.is_none() { return Err("提醒处理仅适用于当前认证身份".into()); }
            ledger.handle_fund_settlement_alert(&receipt_id, choice, snoozed_until_ms, &reason, now)?;
            response.fund_settlement_alert_handling = Some(ledger.fund_settlement_alert_view()?);
        }
        Request::MeetingView { plan_id, start } => {
            response.meeting_view = Some(Box::new(ledger.meeting_view(
                plan_id.as_deref(),
                start,
                now,
            )?));
        }
        Request::MeetingPlanPrepare { .. }
        | Request::MeetingPlanRevisionPrepare { .. }
        | Request::MeetingPlanCancelPrepare { .. }
        | Request::MeetingArchivePrepare { .. }
        | Request::MeetingFinish { .. } => return Err("会议须通过身份预览确认入口".into()),
        Request::CorporateSourcePrepare { .. } | Request::CorporateSourceFinish { .. } => {
            return Err("公司行动来源写入必须通过身份预览令牌入口".into());
        }
        Request::CorporateSourceView { known_ms, before } => {
            response.corporate_source_view = Some(Box::new(
                ledger.corporate_source_view(known_ms, before, now)?,
            ));
        }
        Request::DividendReceiptView{..}|Request::DividendReceiptPrepare{..}|Request::DividendReceiptFinish{..}|Request::DividendReceiptRead{..}|Request::CorporateApplicationPrepare{..}|Request::CorporateApplicationFinish{..}|Request::CorporateApplicationRead{..}|Request::CorporateApplicationInspect{..}|Request::CorporateSuccessorPrepare{..}|Request::CorporateSuccessorFinish{..}|Request::CorporateSuccessorRead{..}=>{execute_dividend(ledger,&request,now,&mut response)?;}
        Request::CorporateSourceRead { id } => {
            response.corporate_source_frozen = Some(Box::new(ledger.corporate_source_read(&id)?));
        }
        Request::MarketQuoteInputs {
            listing,
            known_ms,
            after,
        } => {
            response.market_quote_inventory = Some(Box::new(ledger.market_quote_inputs_page(
                &listing,
                known_ms,
                after.as_deref(),
                now,
            )?));
        }
        Request::MarketQuoteRead { id } => {
            response.market_quote_snapshot = Some(Box::new(ledger.market_quote_snapshot(&id)?));
        }
        Request::FoundationRecover { .. } => {
            return Err("恢复回执必须通过身份串行屏障入口".into());
        }
        Request::SecurityHistory { listing } => {
            response.security_history = Some(ledger.security_history(&listing)?);
        }
        Request::FxArchiveHistory { since_ms } => {
            response.fx_archive_history = Some(ledger.fx_archive_history(since_ms, now)?);
        }
        Request::MarketQuotePrepare { .. } | Request::MarketQuoteFinish { .. } => {
            return Err("行情快照须通过身份预览确认入口".into());
        }
        Request::SellPriceObserve { plan_id, selection } => {
            response.sell_price_observation = Some(Box::new(
                ledger.sell_price_observe(&plan_id, *selection, now)?,
            ));
        }
        Request::SellFollowupView => {
            response.sell_followup_view = Some(Box::new(ledger.sell_followup_view(now)?));
        }
        Request::SellPlanPrepare { .. }
        | Request::SellPlanRevisionPrepare { .. }
        | Request::SellPlanCancelPrepare { .. }
        | Request::SellReportPrepare { .. }
        | Request::SellFollowupFinish { .. } => return Err("卖后跟踪须通过身份预览确认入口".into()),
        Request::TypedDecisionView => {
            response.typed_decision_view = Some(Box::new(ledger.typed_decision_view(now)?));
        }
        Request::TypedDecisionListings { catalog } => {
            response.typed_decision_listings = Some(ledger.typed_decision_listings(&catalog)?);
        }
        Request::ExecutionLinkChoices { decision_id } => {
            response.execution_link_choices =
                Some(ledger.typed_decision_execution_choices(&decision_id, now)?);
        }
        Request::FundExecutionLinkChoices { decision_id } => {
            response.fund_execution_link_choices =
                Some(ledger.typed_decision_fund_execution_choices(&decision_id, now)?);
        }
        Request::FundExecutionLinkView => {
            response.fund_execution_link_view =
                Some(Box::new(ledger.typed_decision_fund_execution_view(now)?));
        }
        Request::TypedDecisionPrepare { .. }
        | Request::TypedDecisionFinish { .. }
        | Request::ExecutionLinkPrepare { .. }
        | Request::ExecutionLinkFinish { .. }
        | Request::FundExecutionLinkPrepare { .. }
        | Request::FundExecutionLinkFinish { .. } => {
            return Err("类型化决定与执行关联须通过身份预览确认入口".into());
        }
        Request::InvestmentReviewPrepare { .. } | Request::InvestmentReviewFinish { .. } => {
            return Err("复盘须通过身份预览确认入口".into());
        }
        Request::PortfolioReturnPrepare { .. } | Request::PortfolioReturnFinish { .. } => {
            return Err("收益须通过身份预览确认入口".into());
        }
        Request::SummaryScopeView => {
            response.summary_scope_inventory = Some(Box::new(ledger.fund_portfolio_inventory()?));
        }
        Request::BrokerNavCompare{source:_,raw_id,stable_id,command_id,mapping,confirmed}=>{if root.is_none()||!confirmed{return Err("BROKER_NAV_HUMAN_SCOPE_REQUIRED".into())}response.broker_nav_comparison=Some(Box::new(ledger.broker_nav_compare(&command_id,&raw_id,&stable_id,mapping,now)?));}
        Request::BrokerNavReceipt{source:_,raw_id,command_id}=>{if root.is_none(){return Err("BROKER_NAV_HUMAN_SCOPE_REQUIRED".into())}response.broker_nav_comparison=ledger.broker_nav_receipt(&raw_id,command_id.as_deref())?.map(Box::new);}
        Request::BrokerNavRecoveredList{after}=>{response.broker_nav_recovered=Some(ledger.recovered_nav_receipts(after.as_deref())?);}
        Request::SummaryScopePrepare { .. } | Request::SummaryScopeFinish { .. } => {
            return Err("范围映射须通过身份预览确认入口".into());
        }
        Request::FundProfitOrderSources { summary,group_id,offset } => { if summary.query.known_ms>now{return Err("基金来源知识时点超出当前读取时点".into());} response.fund_profit_order_sources=Some(Box::new(ledger.fund_profit_order_sources(&summary,&group_id,offset)?)); }
        Request::SummaryRead { mut query } => {
            // Fresh ordinary reads bind sessions to the valuation instant. Old
            // versioned reports and frozen snapshots retain their replay policy.
            if query.fund_scope.is_some() {
                if !query.valuation_policy.fund_entitlements() {
                    query.valuation_policy = nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3;
                }
            } else {
                query.valuation_policy =
                    nanfeng_storage::financial_summary::ValuationPolicy::TradeSessionInstantV6;
            }
            query.known_ms = now;
            let (assets, net) = ledger.net_worth_preview(&query)?;
            response.net_worth = Some(Box::new(net.report.clone()));
            response.summary_net_worth_preview = Some(Box::new(net));
            response.summary_fx_sources = Some(ledger.summary_fx_sources(&assets)?);
            if assets.fund_portfolio.is_some(){response.summary_fund_performance=Some(Box::new(ledger.fund_performance(&assets)?));}
            response.summary = Some(Box::new(assets));
        }
        Request::SummaryFreeze {
            query,
            expected,
            expected_net_worth,
            confirmed,
        } => {
            if !confirmed || query.known_ms > now || now - query.known_ms > 300_000 {
                return Err("请明确确认有效预览后冻结".into());
            }
            if query.valuation_policy
                == nanfeng_storage::financial_summary::ValuationPolicy::LegacyV1
            {
                return Err("旧口径仅用于历史审阅，请重新读取当前汇总后冻结".into());
            }
            response.summary_frozen = Some(Box::new(match expected_net_worth {
                Some(net) => ledger.freeze_net_worth(&query, &expected, &net, now)?,
                None => ledger.freeze_summary(&query, &expected, now)?,
            }));
        }
        Request::SummaryHistory => {
            response.summary_history = Some(ledger.summary_history()?);
        }
        Request::FxArchiveReceipt {raw,reason,since_ms,..} => {
            response.fx_archive_receipt=Some(ledger.fx_archive_receipt(&raw,reason,since_ms,now)?);
        }
        Request::FxFile {
            raw,
            reason,
            authorized_local,
            ..
        } => {
            response.fx_context =
                Some(ledger.archive_fx_file(&raw, reason, authorized_local, now)?);
        }

        Request::Terminal {
            account,
            offset,
            max_age,
        } => {
            response.terminal = Some(ledger.terminal(&account, offset, max_age, now)?);
        }
        Request::MarketFile {
            listing,
            offset,
            market_date,
            source,
            raw,
        } => {
            response.market_record = Some(ledger.archive_market_file(
                &listing,
                offset,
                market_date,
                source,
                raw,
                now,
            )?);
        }
        Request::FundSettlementPrepare { .. }
        | Request::FundSettlementFinish { .. }
        | Request::FundTerminationPrepare { .. }
        | Request::FundOrderPrepare { .. }
        | Request::FundConfirmationPrepare { .. }
        | Request::FundOrderFinish { .. }
        | Request::FundPrepare { .. }
        | Request::FundConfirm { .. }
        | Request::FundCancel
        | Request::MarketReviewPrepare { .. }
        | Request::MarketReviewConfirm { .. }
        | Request::MarketReviewCancel
        | Request::SwitchStatus
        | Request::SwitchPreview { .. }
        | Request::SwitchConfirm { .. }
        | Request::SwitchCancel
        | Request::RecoveryPrepare { .. }
        | Request::RecoveryConfirm { .. }
        | Request::RecoveryCancel
        | Request::RecoveryList
        | Request::RecoveryOpen { .. } => return Err("恢复选择必须通过已认证身份入口".into()),
        Request::DefineSecurity {
            symbol,
            venue,
            currency,
            name,
            evidence,
            kind,
            timezone,
            from_ms,
        } => {
            ledger.define_security(
                &symbol, &venue, &currency, &name, &evidence, kind, &timezone, from_ms, now,
            )?;
        }
        Request::SecurityRevisionPrepare { draft } => {
            response.security_revision_preview =
                Some(Box::new(ledger.prepare_security_revision(draft, now)?));
        }
        Request::SecurityRevisionFinish {
            token,
            publish,
            confirmed,
        } => {
            ledger.finish_security_revision(&token, publish, confirmed, now)?;
        }
        Request::ArchiveTradeTablePreview{..}|Request::ArchiveMappingTemplates|Request::ArchiveMappingTemplateSave{..}|Request::ArchiveTradeTableReceipt{..}|Request::ArchiveTradeTableConfirm{..}=>{execute_archive_table(ledger,&request,now,root.is_some(),&mut response)?;}
        Request::FileArchive { name, raw, policy } => {
            if root.is_none() {
                return Err("文件必须使用已认证身份入口".into());
            }
            let normalized = crate::broker_adapter::normalize(&raw, &policy)?;
            let archived = ledger.archive_file(name, raw, normalized)?;
            response.file_receipt = ledger.file_receipt(&archived.id)?;
            if response.file_receipt.is_some() {
                match ledger.recent_cash_reports_for_file(&archived.id) {
                    Ok(reports) => response.cash_reports = reports,
                    Err(error) => response.cash_reports_error = Some(error),
                }
            }
            response.file = Some(archived);
        }
        Request::FileArchiveActivity { name, raw } => {
            if root.is_none() {
                return Err("文件必须使用已认证身份入口".into());
            }
            let normalized = crate::broker_adapter::inventory_activity(&raw)?;
            let archived = ledger.archive_file(name, raw, normalized)?;
            response.file_receipt = ledger.file_receipt(&archived.id)?;
            response.file = Some(archived);
        }
        Request::BrokerPdfInspect{account,broker_account,period,name,raw}=>{if root.is_none(){return Err("原身份PDF档案不可用".into())}response.broker_pdf_preview=Some(ledger.broker_pdf_preview(&account,&broker_account,&period,&name,&raw)?);response.broker_activity_report=nanfeng_core::broker_activity_pdf::inspect(&raw,&period).ok();}
        Request::BrokerPdfArchive{source,sha256,account,broker_account,period,name,raw,confirmed}=>{if root.is_none(){return Err("原身份PDF档案不可用".into())}response.broker_pdf_archive=Some(ledger.broker_pdf_archive(&source,&sha256,&account,&broker_account,&period,&name,&raw,confirmed,now)?);response.broker_pdf_view=Some(ledger.broker_pdf_archives(&account,&broker_account,&period)?);}
        Request::IbkrScreenshotRead{account}=>{if root.is_none(){return Err("请先解锁资产".into())}response.ibkr_screenshot=ledger.ibkr_screenshot_read(&account)?;}
        Request::IbkrScreenshotSave{snapshot,confirmed}=>{if root.is_none(){return Err("请先解锁资产".into())}response.ibkr_screenshot=Some(ledger.ibkr_screenshot_save(snapshot,confirmed,now)?);}
        Request::BrokerAssetSnapshotRead=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_asset_snapshot=ledger.broker_asset_snapshot_read()?;}
        Request::BrokerAssetSnapshotSave{snapshot,confirmed}=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_asset_snapshot=Some(ledger.broker_asset_snapshot_save(snapshot,confirmed,now)?);}
        Request::BrokerPdfView{account,broker_account,period}=>{if root.is_none(){return Err("原身份PDF档案不可用".into())}response.broker_pdf_view=Some(ledger.broker_pdf_archives(&account,&broker_account,&period)?);}
        Request::BrokerPdfRead{id}=>{if root.is_none(){return Err("原身份PDF档案不可用".into())}response.broker_pdf_archive=Some(ledger.broker_pdf_record(&id)?);response.broker_pdf_raw=Some(ledger.broker_pdf_raw(&id)?.to_vec());}
        Request::BrokerActivityBind{source,id,sha256,confirmed}=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_activity_binding=Some(ledger.broker_activity_bind(&source,&id,&sha256,confirmed,now)?);response.broker_activity_sources=Some(ledger.broker_activity_sources()?);}
        Request::BrokerActivityAnalysis{id,source,from_date,to_date,benchmark_histories,risk_reference,defer_archive}=>{if root.is_none(){return Err("请先解锁资产".into())}let mut result=ledger.broker_activity_analysis_with_archive(&id,&source,from_date.as_deref(),to_date.as_deref(),&benchmark_histories,defer_archive)?;if let Some(reference)=risk_reference{if let Some(report)=result.risk.take(){result.risk=Some(nanfeng_core::account_analysis::risk::with_reference(report,reference));}}response.broker_activity_analysis=Some(result);}
        Request::BrokerDailyPreview{account,broker_account,name,raw}=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_daily_preview=Some(ledger.broker_daily_preview(&account,&broker_account,&name,&raw)?);}
        Request::BrokerFlexDailyPreview{account,broker_account,name,raw}=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_flex_daily_preview=Some(ledger.broker_flex_daily_preview(&account,&broker_account,&name,&raw)?);}
        Request::BrokerDailyArchive{source,sha256,account,broker_account,name,raw,confirmed}=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_daily_archive=Some(ledger.broker_daily_archive(&source,&sha256,&account,&broker_account,&name,&raw,confirmed,now)?);response.broker_daily_sources=Some(ledger.broker_daily_sources()?);}
        Request::BrokerFlexDailyArchive{source,sha256,account,broker_account,name,raw,confirmed}=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_flex_daily_archive=Some(ledger.broker_flex_daily_archive(&source,&sha256,&account,&broker_account,&name,&raw,confirmed,now)?);response.broker_flex_daily_sources=Some(ledger.broker_flex_daily_sources()?);}
        Request::BrokerDailyAnalysis{id,source,from_date,to_date,benchmark_histories,risk_reference,defer_archive}=>{if root.is_none(){return Err("请先解锁资产".into())}let mut result=ledger.broker_daily_account_analysis_with_archive(&id,&source,from_date.as_deref(),to_date.as_deref(),&benchmark_histories,defer_archive)?;if let Some(reference)=risk_reference{if let Some(report)=result.risk.take(){result.risk=Some(nanfeng_core::account_analysis::risk::with_reference(report,reference));}}response.broker_activity_analysis=Some(result);}
        Request::BrokerDailySources=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_daily_sources=Some(ledger.broker_daily_sources()?);}
        Request::BrokerFlexDailyAnalysis{id,source,pa_id,pa_source,from_date,to_date,benchmark_histories,risk_reference}=>{if root.is_none(){return Err("请先解锁资产".into())}let mut result=ledger.broker_flex_daily_analysis(&id,&source,&pa_id,&pa_source,from_date.as_deref(),to_date.as_deref(),&benchmark_histories)?;if let Some(reference)=risk_reference{if let Some(report)=result.risk.take(){result.risk=Some(nanfeng_core::account_analysis::risk::with_reference(report,reference));}}response.broker_activity_analysis=Some(result);}
        Request::BrokerHoldingCloseSources => {
            if root.is_none() { return Err("请先解锁资产".into()); }
            response.broker_holding_close_sources = Some(ledger.broker_holding_close_sources(now)?);
        }
        Request::BrokerHoldingDayRecord { account, basis_id, quotes } => {
            if root.is_none() { return Err("请先解锁资产".into()); }
            response.broker_holding_day = Some(ledger.broker_holding_day_record(&account, &basis_id, &quotes, now)?);
        }
        Request::BrokerLocalAnalysisSummary { account, currency } => {
            if root.is_none() { return Err("请先解锁资产".into()); }
            response.broker_local_analysis_summary = ledger.broker_local_analysis_summary(&account, &currency, now)?;
        }
        Request::BrokerHoldingDays { account } => {
            if root.is_none() { return Err("请先解锁资产".into()); }
            response.broker_holding_days = Some(ledger.broker_holding_days(&account)?);
        }
        Request::BrokerFlexDailySources=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_flex_daily_sources=Some(ledger.broker_flex_daily_sources()?);}
        Request::BrokerDailyRead{id}=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_daily_report=Some(ledger.broker_daily_report(&id)?);}
        Request::BrokerActivitySources=>{if root.is_none(){return Err("请先解锁资产".into())}response.broker_activity_sources=Some(ledger.broker_activity_sources()?);}
        Request::BrokerPositionCompare{source:_,raw_id,stable_id,command_id,mapping,confirmed}=>{if root.is_none()||!confirmed{return Err("BROKER_POSITION_HUMAN_SCOPE_REQUIRED".into())}response.broker_position_comparison=Some(Box::new(ledger.broker_position_compare(&command_id,&raw_id,&stable_id,mapping,now)?));}
        Request::BrokerPositionReceipt{source:_,raw_id,command_id}=>{if root.is_none(){return Err("BROKER_POSITION_PRIVATE_SOURCE_REQUIRED".into())}response.broker_position_comparison=ledger.broker_position_receipt(&raw_id,command_id.as_deref())?.map(Box::new);}
        Request::BrokerPositionCoverage{source:_,raw_id,scope}=>{if root.is_none(){return Err("BROKER_POSITION_PRIVATE_SOURCE_REQUIRED".into())}response.broker_position_coverage=Some(Box::new(ledger.broker_position_coverage(&raw_id,scope,now)?));}
        Request::BrokerPositionRecoveredList{after}=>{response.broker_position_recovered=Some(ledger.recovered_position_receipts(after.as_deref())?);}
        Request::BrokerMonthTradeArchive { raw_id,source:_,policy,confirmed } => {
            if root.is_none()||!confirmed{return Err("本人核对原月报来源与时间解释后才能准备成交候选".into())}
            let archived=ledger.broker_month_archive_trades(&raw_id,policy)?;
            response.file_receipt=ledger.file_receipt(&archived.id)?;
            response.file=Some(archived);
        }
        Request::BrokerMonthParsedRead {raw_id,source:_} => {if root.is_none(){return Err("原身份来源解析不可用".into())}response.broker_month_parsed=ledger.broker_month_current_parsed(&raw_id)?;}
        Request::BrokerAccountAnalysis {risk_reference,raw_id,source:_,from_date,to_date,benchmark_histories} => {if root.is_none(){return Err("请先解锁资产".into())}let result=ledger.broker_account_analysis_with_benchmarks(&raw_id,from_date.as_deref(),to_date.as_deref(),&benchmark_histories)?;response.broker_account_analysis=Some(result);if let (Some(reference),Some(analysis))=(risk_reference,response.broker_account_analysis.as_mut()){if let Some(report)=analysis.risk.take(){analysis.risk=Some(nanfeng_core::account_analysis::risk::with_reference(report,reference));}}}
        Request::LedgerSecurityAccountAnalysis{summary,accounts,from_date,to_date,benchmark_histories,risk_reference}=>{if root.is_none(){return Err("请先解锁资产".into())}let end=chrono::DateTime::from_timestamp_millis(summary.query.at_ms+i64::from(summary.query.market_offset)*60000).ok_or("证券日期无效")?.format("%Y-%m-%d").to_string();let mut report=ledger.ledger_security_account_analysis_with_benchmarks(&summary,&accounts,from_date.as_deref().unwrap_or(""),to_date.as_deref().unwrap_or(&end),&benchmark_histories)?;if let Some(reference)=risk_reference{if let Some(risk)=report.risk.take(){report.risk=Some(nanfeng_core::account_analysis::risk::with_reference(risk,reference));}}response.ledger_security_account_analysis=Some(report);}
        Request::AssetClassificationReceipt{id,account,target,kind}=>{if root.is_none(){return Err("请先解锁资产".into())}response.asset_classification_receipt=Some(ledger.asset_classification_receipt(&id,&account,&target,&kind)?);}
        Request::AssetClassificationRecord{observation,confirmed}=>{if root.is_none(){return Err("请先解锁资产".into())}let id=observation.id.clone();ledger.record_asset_classification(observation,confirmed,now)?;response.asset_classification_id=Some(id);}
        Request::FundCalendarObservationRecord{observation,confirmed}=>{if root.is_none(){return Err("请先解锁资产".into())}let id=observation.id.clone();ledger.record_fund_calendar_observation(observation,confirmed,now)?;response.fund_calendar_observation_id=Some(id);}
        Request::FundCalendarObservationReceipt{id,account,group_id}=>{if root.is_none(){return Err("请先解锁资产".into())}response.fund_calendar_observation_receipt=Some(ledger.fund_calendar_observation_receipt(&id,&account,&group_id)?);}
        Request::AccountPrincipalRecord{id,scope_id,currency,history,evidence,confirmed}=>{if root.is_none(){return Err("请先解锁资产".into())}response.account_principal_record=Some(ledger.record_account_principal(&id,&scope_id,&currency,history,&evidence,confirmed,now)?);}
        Request::AccountPrincipalHistory{scope_id,currency}=>{if root.is_none(){return Err("请先解锁资产".into())}response.account_principal_history=Some(ledger.account_principal_history(&scope_id,&currency)?);}
        Request::FundLedgerAccountAnalysis {risk_reference,nav_source,benchmark_histories,summary,accounts,from_date,to_date} => {if root.is_none(){return Err("请先解锁资产".into())}response.fund_account_analysis=Some(ledger.fund_ledger_account_analysis_at_nav_source(&summary,&accounts,from_date.as_deref(),to_date.as_deref(),&benchmark_histories,nav_source.as_ref())?);if let (Some(reference),Some(analysis))=(risk_reference,response.fund_account_analysis.as_mut()){if let Some(report)=analysis.risk.take(){analysis.risk=Some(nanfeng_core::account_analysis::risk::with_reference(report,reference));}}}
        Request::FundAccountAnalysis {risk_reference,benchmark_histories,accounts,histories,from_date,to_date} => {if root.is_none(){return Err("请先解锁资产".into())}response.fund_account_analysis=Some(ledger.fund_account_analysis_with_benchmarks(&accounts,&histories,from_date.as_deref(),to_date.as_deref(),&benchmark_histories)?);if let (Some(reference),Some(analysis))=(risk_reference,response.fund_account_analysis.as_mut()){if let Some(report)=analysis.risk.take(){analysis.risk=Some(nanfeng_core::account_analysis::risk::with_reference(report,reference));}}}
        Request::BrokerMonthStatementRead {raw_id,source:_} => {if root.is_none(){return Err("原身份报表不可用".into())}response.broker_statement=Some(ledger.broker_month_display_read(&raw_id)?);}
        Request::BrokerMonthParsedRebuild {raw_id,source:_,confirmed} => {if root.is_none()||!confirmed{return Err("本人确认仅重建来源后才能继续".into())}response.broker_month_parsed=Some(ledger.broker_month_rebuild_parsed(&raw_id)?);}
        Request::BrokerEconomicPreview{raw_id,source:_,kind,stable_id,mapping}=>{if root.is_none(){return Err("原身份经济事件来源不可用".into())}response.broker_economic_preview=Some(Box::new(ledger.broker_economic_preview(&raw_id,kind,&stable_id,mapping,now)?));}
        Request::BrokerCashOrderReviewPrepare{raw_id,source:_,kind,stable_id,mapping,reason}=>{if root.is_none(){return Err("原身份经济事件来源不可用".into())}response.broker_cash_order_review_preview=Some(Box::new(ledger.broker_cash_order_review_prepare(&raw_id,kind,&stable_id,mapping,reason,now)?));}
        Request::BrokerCashOrderReviewFinish{source:_,token,publish,confirmed}=>{if root.is_none(){return Err("原身份经济事件来源不可用".into())}response.broker_cash_order_review_proof=ledger.broker_cash_order_review_finish(&token,publish,confirmed,now)?.map(Box::new);if !publish{response.broker_cash_order_review_cancelled_token=Some(token);}}
        Request::BrokerEconomicReviewedPreview{raw_id,source:_,kind,stable_id,mapping,review_token}=>{if root.is_none(){return Err("原身份经济事件来源不可用".into())}response.broker_economic_preview=Some(Box::new(ledger.broker_economic_reviewed_preview(&raw_id,kind,&stable_id,mapping,&review_token,now)?));}
        Request::BrokerEconomicConfirm{source:_,token,confirmed}=>{if root.is_none(){return Err("原身份经济事件来源不可用".into())}response.broker_economic_receipt=Some(Box::new(ledger.broker_economic_confirm(&token,confirmed,now)?));}
        Request::BrokerEconomicCancel{source:_,token}=>{ledger.broker_economic_cancel(&token)?;response.broker_economic_cancelled_token=Some(token);}
        Request::BrokerEconomicReceipt{source:_,event_id}=>{response.broker_economic_receipt=ledger.broker_economic_receipt(&event_id)?.map(Box::new);}
        Request::BrokerDividendPrepare{source:_,draft}=>{if root.is_none(){return Err("原身份分红来源不可用".into())}response.broker_dividend_preview=Some(Box::new(ledger.prepare_broker_dividend(*draft,now)?));}
        Request::BrokerDividendConfirm{source:_,token,confirmed}=>{if root.is_none()||!confirmed{return Err("本人明确核对分红权益及现金后才能关联来源".into())}response.broker_dividend_receipt=ledger.finish_broker_dividend(&token,confirmed,now)?.map(Box::new);}
        Request::BrokerDividendCancel{source:_,token}=>{ledger.cancel_broker_dividend(&token)?;response.broker_dividend_cancelled_token=Some(token);}
        Request::BrokerDividendReceipt{source:_,token}=>{response.broker_dividend_receipt=ledger.read_broker_dividend(&token)?.map(Box::new);}
        Request::FilePrepare { file_id, mappings } => {
            response.file_review = Some(ledger.prepare_file(&file_id, mappings, now)?)
        }
        Request::FileConfirm {
            review_id,
            decisions,
        } => {
            let receipt = ledger.confirm_file_review(&review_id, decisions, now)?;
            if let Some(c) = receipt.commits.first() {
                response.snapshot = Some(ledger.read(&c.reviewed.context.account.id, now)?);
            }
            response.file_receipt = Some(receipt);
        }
        Request::FileCancel { review_id } => ledger.cancel_file_review(&review_id)?,
        Request::FileReceipt { file_id } => {
            response.file_receipt = ledger.file_receipt(&file_id)?;
            if response.file_receipt.is_some() {
                match ledger.recent_cash_reports_for_file(&file_id) {
                    Ok(reports) => response.cash_reports = reports,
                    Err(error) => response.cash_reports_error = Some(error),
                }
            }
        }
        Request::FileSource { file_id } => {
            response.file = Some(ledger.file_summary(&file_id)?);
        }
        Request::ReconcileFile {
            file_id,
            account,
            stated,
            cutoff,
            evidence,
        } => {
            let check = ledger.reconcile_file(&file_id, &account, stated, cutoff, evidence, now)?;
            response.snapshot = Some(ledger.read_at(&account, check.cutoff_ms, now)?);
            response.cash_check = Some(check);
        }
        Request::ActivityCashCompare { file_id, source_line, account, cutoff_ms, offset_minutes, mapping_evidence } => {
            response.activity_cash_comparison = Some(ledger.compare_activity_settled_cash(
                &file_id, source_line, &account, cutoff_ms, offset_minutes, mapping_evidence, now,
            )?);
        }
        Request::ActivityCashMapping { source_account, currency } => {
            let account = ledger.activity_cash_mapping(&source_account, &currency)?;
            response.activity_cash_mapping = Some(ActivityCashMappingView { source_account, currency, account });
        }
        Request::ActivityCashImportPreview { file_id, source_line, account, effective_ms, offset_minutes, mapping_evidence } => {
            response.activity_cash_import_preview = Some(ledger.preview_activity_cash_import(
                &file_id, source_line, &account, effective_ms, offset_minutes, mapping_evidence, now,
            )?);
        }
        Request::ActivityCashImportConfirm { token, distinct_reason } => {
            let receipt = ledger.confirm_activity_cash_import(&token, distinct_reason, now)?;
            response.snapshot = Some(ledger.read(&receipt.account, now)?);
            response.activity_cash_import_receipt = Some(receipt);
        }
        Request::ActivityCashImportReceipt { file_id, source_line } => {
            response.activity_cash_import_receipt = ledger.activity_cash_import_receipt(&file_id, source_line)?;
        }
        Request::ActivityCashImportCancel { token } => {
            ledger.cancel_activity_cash_import(&token)?;
            response.activity_cash_import_cancelled = Some(token);
        }
        Request::HoldingArchive {
            name,
            raw,
            cutoff_ms,
            offset_minutes,
        } => {
            use chrono::{FixedOffset, NaiveDate, TimeZone};
            let offset = offset_minutes
                .checked_mul(60)
                .and_then(FixedOffset::east_opt)
                .ok_or("持仓截止偏移无效")?;
            let date = offset
                .timestamp_millis_opt(cutoff_ms)
                .single()
                .ok_or("持仓截止无效")?
                .date_naive();
            let doc = nanfeng_core::holding_source::parse(&raw)?;
            if doc
                .rows
                .iter()
                .any(|r| NaiveDate::parse_from_str(&r.report_date, "%Y%m%d").ok() != Some(date))
            {
                return Err("来源ReportDate与明确截止本地日期不一致；分开核对不同日期".into());
            }
            response.holding_source =
                Some(ledger.archive_holdings(name, raw, cutoff_ms, offset_minutes, now)?);
        }
        Request::HoldingArchiveFromFile { file_id, cutoff_ms, offset_minutes } => {
            response.holding_source = Some(ledger.archive_holdings_from_financial_file(
                &file_id, cutoff_ms, offset_minutes, now,
            )?);
        }
        Request::HoldingCompare { request } => {
            response.holding_report = Some(ledger.compare_holdings(request, now)?)
        }
        Request::HoldingSources { offset } => {
            response.holding_sources = Some(ledger.holding_sources_page(offset)?)
        }
        Request::HoldingSource { id } => {
            response.holding_source = Some(ledger.holding_source(&id)?)
        }
        Request::CashReports => response.cash_reports = ledger.cash_reports()?,
        Request::FileSources { offset } => response.file_page = Some(ledger.sources_page(offset)?),
        Request::HoldingReports => response.holding_reports = ledger.holding_reports()?,
        Request::HoldingReportsPage { offset } => response.holding_reports = ledger.holding_reports_page(offset)?,
        Request::Backup => {
            response.backup = Some(ledger.backup_finance(root.ok_or("只允许身份财务库备份")?)?)
        }
        Request::BackupMaterials => {
            response.backup_materials = Some(ledger.backup_materials(root.ok_or("只允许身份财务库读取恢复材料目录")?)?)
        }
        Request::BackupPackages => {
            response.backup_packages = Some(ledger.backup_packages(root.ok_or("只允许身份金融库读取加密包目录")?)?)
        }
        Request::RevealRecovery { backup_id } => {
            response.recovery_code = Some(ledger.reveal_recovery(&backup_id)?)
        }
        Request::Restore {
            backup_id,
            recovery_code,
        } => {
            let secret = zeroize::Zeroizing::new(recovery_code);
            response.restored = Some(ledger.restore_finance(
                root.ok_or("只允许身份财务库恢复")?,
                &backup_id,
                &secret,
                keys.ok_or("身份密钥不可用")?,
                now,
            )?);
        }

        Request::Read { account } => response.snapshot = Some(ledger.read(&account, now)?),
        Request::MarketToolNotes => response.market_tool_notes = Some(ledger.market_tool_notes()?),
        Request::MarketToolSave { draft } => {
            ledger.save_market_tool_note(draft, now)?;
            response.market_tool_notes = Some(ledger.market_tool_notes()?);
        }
        Request::MarketInsightList => {
            response.market_insights = Some(ledger.market_insights()?);
            response.market_insight_reviews = Some(ledger.market_insight_reviews()?);
            response.market_insight_original_links = Some(ledger.market_insight_original_links()?);
        }
        Request::MarketInsightCreate { draft } => {
            response.market_insight = Some(ledger.record_market_insight(*draft, now)?);
            response.market_insights = Some(ledger.market_insights()?);
            response.market_insight_reviews = Some(ledger.market_insight_reviews()?);
            response.market_insight_original_links = Some(ledger.market_insight_original_links()?);
        }
        Request::MarketInsightReview { draft } => {
            ledger.review_market_insight(*draft, now)?;
            response.market_insights = Some(ledger.market_insights()?);
            response.market_insight_reviews = Some(ledger.market_insight_reviews()?);
            response.market_insight_original_links = Some(ledger.market_insight_original_links()?);
        }
        Request::MarketInsightLinkOriginal { draft } => {
            ledger.link_market_insight_original(*draft, now)?;
            response.market_insights = Some(ledger.market_insights()?);
            response.market_insight_reviews = Some(ledger.market_insight_reviews()?);
            response.market_insight_original_links = Some(ledger.market_insight_original_links()?);
        }
        Request::TermDepositRead { account } => {
            response.term_deposits = Some(ledger.term_deposits(&account, now)?);
            response.snapshot = Some(ledger.read(&account, now)?);
        }
        Request::TermDepositFundingPreview { draft } => {
            response.term_funding_preview = Some(ledger.preview_term_funding_correction(draft, now)?);
        }
        Request::TermDepositFundingConfirm { token } => {
            let confirmed = ledger.confirm_term_funding_correction(&token, now)?;
            let account = confirmed.view.terms.context.account.clone();
            response.term_funding_confirmation = Some(confirmed);
            response.term_deposits = Some(ledger.term_deposits(&account, now)?);
            response.snapshot = Some(ledger.read(&account, now)?);
        }
        Request::TermDepositFundingCancel { token } => ledger.cancel_term_funding_correction(&token)?,
        Request::TermDepositImportedFundingPreview { draft } => {
            response.term_imported_funding_preview = Some(ledger.preview_term_imported_funding_correction(draft, now)?);
        }
        Request::TermDepositImportedFundingConfirm { token } => {
            let confirmed = ledger.confirm_term_imported_funding_correction(&token, now)?;
            let account = confirmed.view.terms.context.account.clone();
            response.term_imported_funding_confirmation = Some(confirmed);
            response.term_deposits = Some(ledger.term_deposits(&account, now)?);
            response.snapshot = Some(ledger.read(&account, now)?);
        }
        Request::TermDepositImportedFundingCancel { token } => ledger.cancel_term_imported_funding_correction(&token)?,
        Request::TermDepositSettlementCorrectionPreview { draft } => {
            response.term_settlement_correction_preview = Some(ledger.preview_term_settlement_correction(draft, now)?);
        }
        Request::TermDepositSettlementCorrectionConfirm { token } => {
            let confirmed = ledger.confirm_term_settlement_correction(&token, now)?;
            let account = confirmed.view.terms.context.account.clone();
            response.term_settlement_correction_confirmation = Some(confirmed);
            response.term_deposits = Some(ledger.term_deposits(&account, now)?);
            response.snapshot = Some(ledger.read(&account, now)?);
        }
        Request::TermDepositSettlementCorrectionCancel { token } => ledger.cancel_term_settlement_correction(&token)?,
        Request::TermDepositImportedSettlementCorrectionPreview { draft } => {
            response.term_imported_settlement_correction_preview = Some(ledger.preview_term_imported_settlement_correction(draft, now)?);
        }
        Request::TermDepositImportedSettlementCorrectionConfirm { token } => {
            let confirmed = ledger.confirm_term_imported_settlement_correction(&token, now)?;
            let account = confirmed.view.terms.context.account.clone();
            response.term_imported_settlement_correction_confirmation = Some(confirmed);
            response.term_deposits = Some(ledger.term_deposits(&account, now)?);
            response.snapshot = Some(ledger.read(&account, now)?);
        }
        Request::TermDepositImportedSettlementCorrectionCancel { token } => ledger.cancel_term_settlement_correction(&token)?,
        Request::TermDepositOpen { account, principal, opened_ms, maturity_ms, funding_cash_root, evidence, confirmed } => {
            if !confirmed { return Err("请先核对存款本金、日期、现金支出和来源依据".into()); }
            ledger.record_term_deposit(&account, principal, opened_ms, maturity_ms, funding_cash_root, evidence)?;
            response.term_deposits = Some(ledger.term_deposits(&account, now)?);
            response.snapshot = Some(ledger.read(&account, now)?);
        }
        Request::TermDepositReviseMaturity { account, deposit_id, expected_revision, maturity_ms, evidence, confirmed } => {
            if !confirmed { return Err("请先核对原合同、修订后的 UTC 到期日和来源依据".into()); }
            ledger.revise_term_deposit_maturity(&account, deposit_id, expected_revision, maturity_ms, evidence, now)?;
            response.term_deposits = Some(ledger.term_deposits(&account, now)?);
            response.snapshot = Some(ledger.read(&account, now)?);
        }
        Request::TermDepositReviseAllocation { account, deposit_id, expected_revision, interest, tax, penalty, evidence, confirmed } => {
            if !confirmed { return Err("请先核对结清原记录、利息税费修订和同一笔到账凭证".into()); }
            ledger.revise_term_deposit_allocation(&account, deposit_id, expected_revision, interest, tax, penalty, evidence, now)?;
            response.term_deposits = Some(ledger.term_deposits(&account, now)?);
            response.snapshot = Some(ledger.read(&account, now)?);
        }
        Request::TermDepositSettle { account, deposit_id, kind, settled_ms, interest, tax, penalty, receipt_cash_root, evidence, confirmed } => {
            if !confirmed { return Err("请先核对结清日期、实际利息扣费和到账现金".into()); }
            ledger.record_term_deposit_settlement(&account, deposit_id, kind, settled_ms, interest, tax, penalty, receipt_cash_root, evidence)?;
            response.term_deposits = Some(ledger.term_deposits(&account, now)?);
            response.snapshot = Some(ledger.read(&account, now)?);
        }
        Request::LiabilityRead { account, history } => {
            response.liability_view = Some(ledger.liability_view(&account, history, now)?)
        }
        Request::LiabilityPreview {
            account,
            kind,
            amount,
            effective_ms,
            order,
            evidence,
            history,
        } => {
            response.liability_preview = Some(ledger.preview_liability(
                nanfeng_storage::ledger_workflow::LiabilityDraft {
                    account,
                    kind,
                    amount,
                    effective_ms,
                    order,
                    evidence,
                    history,
                },
                now,
            )?)
        }
        Request::LiabilityConfirm { token } => {
            response.liability_confirmation = Some(ledger.confirm_liability(&token, now)?)
        }
        Request::LiabilityCancel { token } => ledger.cancel_liability(&token)?,
        Request::LiabilityReversePreview {
            account,
            target,
            reason,
            history,
        } => {
            response.liability_preview = Some(ledger.preview_liability_reverse(
                nanfeng_storage::ledger_workflow::LiabilityReverseDraft {
                    account,
                    target,
                    reason,
                    history,
                },
                now,
            )?)
        }
        Request::LiabilityHistoryPreview {
            account,
            effective_ms,
            order,
            evidence,
            target,
            reason,
        } => {
            response.liability_history_preview = Some(ledger.preview_liability_history(
                nanfeng_storage::ledger_workflow::LiabilityHistoryDraft {
                    account,
                    effective_ms,
                    order,
                    evidence,
                    target,
                    reason,
                },
                now,
            )?)
        }
        Request::LiabilityHistoryWithdrawPreview {
            account,
            target,
            reason,
        } => {
            response.liability_history_preview = Some(ledger.preview_liability_history_withdraw(
                nanfeng_storage::ledger_workflow::LiabilityHistoryWithdrawDraft {
                    account,
                    target,
                    reason,
                },
                now,
            )?)
        }
        Request::LiabilityHistoryConfirm { token } => {
            response.liability_history_confirmation =
                Some(ledger.confirm_liability_history(&token, now)?)
        }
        Request::LiabilityHistoryCancel { token } => ledger.cancel_liability_history(&token)?,
        Request::LiabilityCashRead { account } => {
            response.liability_cash_view = Some(ledger.liability_cash_view(&account, now)?)
        }
        Request::LiabilityCashPairPreview {
            account,
            liability_event,
            cash_root,
            evidence,
        } => {
            response.liability_cash_preview = Some(ledger.preview_liability_cash_pair(
                nanfeng_storage::ledger_workflow::LiabilityCashPairDraft {
                    account,
                    liability_event,
                    cash_root,
                    evidence,
                },
                now,
            )?)
        }
        Request::LiabilityCashRevokePreview {
            account,
            target,
            reason,
        } => {
            response.liability_cash_preview = Some(ledger.preview_liability_cash_revoke(
                nanfeng_storage::ledger_workflow::LiabilityCashRevokeDraft {
                    account,
                    target,
                    reason,
                },
                now,
            )?)
        }
        Request::LiabilityCashConfirm { token } => {
            response.liability_cash_confirmation = Some(ledger.confirm_liability_cash(&token, now)?)
        }
        Request::LiabilityCashCancel { token } => ledger.cancel_liability_cash(&token)?,
        Request::TradeCashRead { account } => {
            response.trade_cash_view = Some(ledger.trade_cash_view(&account, now)?)
        }
        Request::TradeCashPairPreview {
            account,
            trade_event,
            cash_root,
            evidence,
        } => {
            response.trade_cash_preview = Some(ledger.preview_trade_cash_pair(
                nanfeng_storage::ledger_workflow::TradeCashPairDraft {
                    account,
                    trade_event,
                    cash_root,
                    evidence,
                },
                now,
            )?)
        }
        Request::TradeCashFxPairPreview {
            account,
            trade_event,
            cash_root,
            max_age_ms,
            currency_path,
            evidence,
        } => {
            response.trade_cash_preview = Some(ledger.preview_trade_cash_fx_pair(
                nanfeng_storage::ledger_workflow::TradeCashFxPairDraft {
                    account,
                    trade_event,
                    cash_root,
                    max_age_ms,
                    currency_path,
                    evidence,
                },
                now,
            )?)
        }
        Request::TradeCashRevokePreview {
            account,
            target,
            reason,
        } => {
            response.trade_cash_preview = Some(ledger.preview_trade_cash_revoke(
                nanfeng_storage::ledger_workflow::TradeCashRevokeDraft {
                    account,
                    target,
                    reason,
                },
                now,
            )?)
        }
        Request::TradeCashConfirm { token } => {
            response.trade_cash_confirmation = Some(ledger.confirm_trade_cash(&token, now)?)
        }
        Request::TradeCashCancel { token } => ledger.cancel_trade_cash(&token)?,
        Request::Preview {
            input,
            currency,
            listing,
        } => response.preview = Some(ledger.preview_mapped(input, now, currency, listing)?),
        Request::Confirm { token } => {
            let result = ledger.confirm(&token, now)?;
            response.snapshot = Some(result.result.clone());
            response.already_confirmed = result.already_confirmed;
            response.receipt = Some(nanfeng_storage::engineering_ledger::ReceiptStatus {
                token,
                committed: true,
                result: Some(result.result),
            });
        }
        Request::Cancel { token } => ledger.cancel(&token)?,
        Request::Receipt => {
            response.receipt = ledger.recent_receipt(now)?;
            response.snapshot = response.receipt.as_ref().and_then(|r| r.result.clone());
        }
        Request::Accounts => {
            if root.is_some() {
                response.broker_archive_account = ledger.broker_archive_account().ok().flatten();
            }
        }
        Request::OrdinaryReviewView | Request::OrdinaryReviewPrepare { .. } | Request::OrdinaryReviewFinish { .. } => return Err("公共复盘须走普通研究入口，不能读取私人金融库".into()),
        Request::Open { .. } | Request::Close => return Err("财务请求不允许自行解锁身份".into()),
    }
    response.accounts = ledger.accounts()?;
    response.securities = ledger.securities()?;
    if root.is_some() {
        response.files = ledger.recent_files()?;
    }
    if response.receipt.is_none() {
        response.receipt = ledger.recent_receipt(now)?;
    }
    response.unlocked = true;
    Ok(response)
}
#[tauri::command]
#[cfg(target_os = "windows")]
pub async fn ledger_action(
    app: tauri::AppHandle,
    state: tauri::State<'_, LedgerState>,
    request: Request,
) -> Result<Response, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let parent = app
            .path()
            .app_local_data_dir()
            .map_err(|_| "无法定位应用数据目录")?;
        let parent = crate::candidate_runtime::active().map(|candidate|candidate.root.clone()).unwrap_or(parent);
        let root = parent.join("isolated-ledger-v1");
        let mut guard = state.0.lock().map_err(|_| "账本服务需要重启")?;
        let mut response = Response {
            location: root.display().to_string(),
            ..Default::default()
        };
        if matches!(request, Request::Close) {
            *guard = None;
            return Ok(response);
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "系统时间无效")?
            .as_millis()
            .try_into()
            .map_err(|_| "系统时间超限")?;
        if let Request::Open { create } = request {
            if guard.is_none() {
                if create {
                    std::fs::create_dir_all(&parent).map_err(|_| "无法创建应用数据目录")?;
                }
                let keys = Arc::new(WindowsKeyStore::new().map_err(|e| e.to_string())?);
                *guard = Some(Ledger::open(&root, keys, create)?);
            }
        } else {
            let ledger = guard.as_mut().ok_or("本地工程库已锁定，请先解锁")?;
            response = execute(ledger, request, now)?;
            response.location = root.display().to_string();
        }
        response.accounts = guard.as_mut().ok_or("工程库尚未解锁")?.accounts()?;
        response.receipt = guard
            .as_mut()
            .ok_or("工程库尚未解锁")?
            .recent_receipt(now)?;
        response.unlocked = true;
        Ok(response)
    })
    .await
    .map_err(|_| "账本任务中断；请重试读取，勿重复新建事件")?
}

#[cfg(test)]
mod liability_read_contract {
    use super::Request;

    #[test]
    fn liability_read_json_accepts_optional_explicit_history_and_rejects_write_fields() {
        let account = "a".repeat(32);
        let without: Request = serde_json::from_value(serde_json::json!({
            "action": "liability_read",
            "account": account,
            "history": null
        }))
        .unwrap();
        assert!(matches!(
            without,
            Request::LiabilityRead { history: None, .. }
        ));

        let with: Request = serde_json::from_value(serde_json::json!({
            "action": "liability_read",
            "account": "a".repeat(32),
            "history": {
                "flat_at": {
                    "effective_ms": "900",
                    "order": 0,
                    "order_domain": "liability-history-v1"
                },
                "recorded_ms": "2500",
                "evidence": {
                    "source": "human-liability-history-v1",
                    "natural_key": "explicit-zero",
                    "version": "1",
                    "raw": [101, 118, 105, 100, 101, 110, 99, 101]
                }
            }
        }))
        .unwrap();
        assert!(matches!(
            with,
            Request::LiabilityRead {
                history: Some(_),
                ..
            }
        ));

        let preview: Request = serde_json::from_value(serde_json::json!({
            "action": "liability_preview",
            "account": "a".repeat(32),
            "kind": "borrow",
            "amount": "1000.00",
            "effective_ms": 1000,
            "order": 1,
            "evidence": "signed synthetic statement",
            "history": {
                "flat_at": {
                    "effective_ms": "900",
                    "order": 0,
                    "order_domain": "liability-history-v1"
                },
                "recorded_ms": "2500",
                "evidence": {
                    "source": "human-liability-history-v1",
                    "natural_key": "explicit-zero",
                    "version": "1",
                    "raw": [101, 118, 105, 100, 101, 110, 99, 101]
                }
            }
        }))
        .unwrap();
        assert!(matches!(
            preview,
            Request::LiabilityPreview { order: 1, .. }
        ));
        assert!(matches!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action": "liability_preview",
                "account": "a".repeat(32),
                "kind": "borrow",
                "amount": "1000.00",
                "effective_ms": 1000,
                "order": 1,
                "evidence": "saved zero history is authoritative",
                "history": null
            }))
            .unwrap(),
            Request::LiabilityPreview { history: None, .. }
        ));
        assert!(matches!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action": "liability_confirm",
                "token": "b".repeat(32)
            }))
            .unwrap(),
            Request::LiabilityConfirm { .. }
        ));
        assert!(matches!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action": "liability_cancel",
                "token": "b".repeat(32)
            }))
            .unwrap(),
            Request::LiabilityCancel { .. }
        ));
        assert!(matches!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action": "liability_reverse_preview",
                "account": "a".repeat(32),
                "target": "b".repeat(32),
                "reason": "duplicate statement fact",
                "history": {
                    "flat_at": {
                        "effective_ms": "900",
                        "order": 0,
                        "order_domain": "liability-history-v1"
                    },
                    "recorded_ms": "2500",
                    "evidence": {
                        "source": "human-liability-history-v1",
                        "natural_key": "explicit-zero",
                        "version": "1",
                        "raw": [101, 118, 105, 100, 101, 110, 99, 101]
                    }
                }
            }))
            .unwrap(),
            Request::LiabilityReversePreview { .. }
        ));
        assert!(matches!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action": "liability_history_preview",
                "account": "a".repeat(32),
                "effective_ms": 900,
                "order": 1,
                "evidence": "signed zero liability statement",
                "target": null,
                "reason": null
            }))
            .unwrap(),
            Request::LiabilityHistoryPreview { target: None, .. }
        ));
        assert!(matches!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action": "liability_history_withdraw_preview",
                "account": "a".repeat(32),
                "target": "b".repeat(32),
                "reason": "statement belongs to another account"
            }))
            .unwrap(),
            Request::LiabilityHistoryWithdrawPreview { .. }
        ));
        assert!(matches!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action": "liability_history_confirm",
                "token": "b".repeat(32)
            }))
            .unwrap(),
            Request::LiabilityHistoryConfirm { .. }
        ));
        assert!(matches!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action": "liability_history_cancel",
                "token": "b".repeat(32)
            }))
            .unwrap(),
            Request::LiabilityHistoryCancel { .. }
        ));

        for request in [
            serde_json::json!({"action":"liability_cash_read","account":"a".repeat(32)}),
            serde_json::json!({"action":"liability_cash_pair_preview","account":"a".repeat(32),"liability_event":"b".repeat(32),"cash_root":"c".repeat(32),"evidence":"same statement"}),
            serde_json::json!({"action":"liability_cash_revoke_preview","account":"a".repeat(32),"target":"b".repeat(32),"reason":"wrong association"}),
            serde_json::json!({"action":"liability_cash_confirm","token":"b".repeat(32)}),
            serde_json::json!({"action":"liability_cash_cancel","token":"b".repeat(32)}),
        ] {
            serde_json::from_value::<Request>(request).unwrap();
        }

        for request in [
            serde_json::json!({"action":"trade_cash_read","account":"a".repeat(32)}),
            serde_json::json!({"action":"trade_cash_pair_preview","account":"a".repeat(32),"trade_event":"b".repeat(32),"cash_root":"c".repeat(32),"evidence":"same settlement"}),
            serde_json::json!({"action":"trade_cash_fx_pair_preview","account":"a".repeat(32),"trade_event":"b".repeat(32),"cash_root":"c".repeat(32),"max_age_ms":86400000,"currency_path":["EUR","USD"],"evidence":"confirmed statement and fx"}),
            serde_json::json!({"action":"trade_cash_revoke_preview","account":"a".repeat(32),"target":"b".repeat(32),"reason":"wrong settlement"}),
            serde_json::json!({"action":"trade_cash_confirm","token":"b".repeat(32)}),
            serde_json::json!({"action":"trade_cash_cancel","token":"b".repeat(32)}),
        ] {
            serde_json::from_value::<Request>(request).unwrap();
        }
        assert!(serde_json::from_value::<Request>(serde_json::json!({"action":"trade_cash_fx_pair_preview","account":"a".repeat(32),"trade_event":"b".repeat(32),"cash_root":"c".repeat(32),"max_age_ms":86400000,"currency_path":["EUR","USD"],"evidence":"confirmed statement and fx","rate":"1.1"})).is_err());

        assert!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action": "liability_read",
                "account": "a".repeat(32),
                "history": null,
                "amount": "1000"
            }))
            .is_err()
        );
    }
}

#[cfg(test)]
mod security_revision_request_contract {
    use super::Request;

    #[test]
    fn request_json_requires_nested_explicit_revision_draft_and_confirmation() {
        let prepare: Request = serde_json::from_value(serde_json::json!({
            "action": "security_revision_prepare",
            "draft": {
                "listing": "a".repeat(32),
                "expected_revision": 1,
                "symbol": "NEW",
                "venue": "XNYS",
                "currency": "USD",
                "timezone": "America/New_York",
                "effective_ms": 50,
                "evidence": "synthetic notice",
                "reason": "synthetic venue transfer"
            }
        }))
        .unwrap();
        assert!(matches!(prepare, Request::SecurityRevisionPrepare { .. }));

        let finish: Request = serde_json::from_value(serde_json::json!({
            "action": "security_revision_finish",
            "token": "b".repeat(32),
            "publish": true,
            "confirmed": true
        }))
        .unwrap();
        assert!(matches!(
            finish,
            Request::SecurityRevisionFinish {
                publish: true,
                confirmed: true,
                ..
            }
        ));
        assert!(serde_json::from_value::<Request>(serde_json::json!({
            "action": "security_revision_finish",
            "token": "b".repeat(32),
            "publish": true,
            "confirmed": true,
            "overwrite_history": true
        }))
        .is_err());
    }
}

#[cfg(test)]
mod fund_overlap_request_contract {
    use super::Request;

    #[test]
    fn fund_overlap_json_keeps_fact_report_and_confirmation_shapes_distinct() {
        let id = || "a".repeat(32);
        for request in [
            serde_json::json!({"action":"fund_overlap_view"}),
            serde_json::json!({
                "action":"fund_overlap_value","report_fingerprint":"b".repeat(64),"summary_id":id()
            }),
            serde_json::json!({
                "action":"fund_overlap_fact_prepare",
                "draft":{"kind":"disclosure","draft":{
                    "catalog":id(),"fund":id(),"as_of_ms":100,"published_ms":150,
                    "source":"annual report","record_key":"2026","evidence":"reviewed local source",
                    "coverage":"complete","quality":"confirmed",
                    "components":[{"instrument":id(),"nav_weight":"1"}]
                }}
            }),
            serde_json::json!({
                "action":"fund_overlap_fact_prepare",
                "draft":{"kind":"direct","draft":{
                    "account":id(),"catalog":id(),"as_of_ms":100,
                    "source":"broker statement","record_key":"2026","evidence":"reviewed local source",
                    "coverage":"complete","quality":"confirmed",
                    "positions":[{"instrument":id(),"shares":"10","basket_weight":"1"}]
                }}
            }),
            serde_json::json!({
                "action":"fund_overlap_report_prepare",
                "request":{"direct_snapshot_id":id(),"funds":[id()],"known_at_ms":200}
            }),
            serde_json::json!({
                "action":"fund_overlap_finish","token":id(),"publish":true,"confirmed":true
            }),
        ] {
            serde_json::from_value::<Request>(request).unwrap();
        }
        assert!(
            serde_json::from_value::<Request>(serde_json::json!({
                "action":"fund_overlap_fact_prepare",
                "draft":{"kind":"direct","draft":{
                    "owner":id(),"account":id(),"catalog":id(),"as_of_ms":100,
                    "source":"broker statement","record_key":"2026","evidence":"source",
                    "coverage":"complete","quality":"confirmed","positions":[]
                }}
            }))
            .is_err()
        );
    }
}
