//! Shared local financial workflow. Authentication stays at the native boundary.
//! The owner is loaded from the encrypted workspace, never supplied by a webview.
use crate::{
    accounts,
    credentials::{KeyId, KeyRepository},
    events,
    managed::ManagedVault,
    securities, trade_executions,
    vault::Migration,
};
use nanfeng_core::{
    accounts::{Account, AccountState},
    cash_projection::*,
    decimal::DecimalValue,
    events::*,
    local_ledger_view::{self, LocalLedgerView},
    securities::*,
    trade_executions::{TradeExecution, TradeSide},
};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{path::Path, sync::Arc};

pub(crate) const CATALOG: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeee1";
const EVIDENCE: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeee2";
const INSTRUMENT: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeee3";
const LISTING: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeee4";
pub(crate) const SOURCE: &str = "human-isolated-ledger-v1";
pub(crate) const USER_CATALOG: &str = "ddddddddddddddddddddddddddddddd1";
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SecurityInfo {
    pub editable: bool,
    pub catalog: String,
    pub instrument: String,
    pub listing: String,
    pub symbol: String,
    pub name: String,
    pub venue: String,
    pub currency: String,
    pub kind: InstrumentKind,
    pub timezone: String,
    pub from_ms: i64,
    pub revision: u32,
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|v| v.to_string()).map_err(err)
}

pub fn migrations() -> [Migration<'static>; 5] {
    [
        Migration {
            version: 1,
            name: "isolated ledger events",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "isolated ledger accounts",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "isolated ledger securities",
            sql: securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "isolated ledger trades",
            sql: trade_executions::SCHEMA,
        },
        Migration {
            version: 5,
            name: "isolated ledger workspace",
            sql: include_str!("engineering_ledger.sql"),
        },
    ]
}
/// Authoritative schema catalog for the portable recovery transport. Schema
/// compatibility alone never replaces financial_recovery's domain audit.
pub fn financial_migrations() -> Vec<Migration<'static>> {
    let mut schema: Vec<_> = migrations().into_iter().collect();
    schema.push(Migration {
        version: 6,
        name: "financial identity binding v1",
        sql: include_str!("financial_identity.sql"),
    });
    schema.push(Migration {
        version: 7,
        name: "financial import batch facts",
        sql: crate::import_batches::FACT_SCHEMA,
    });
    schema.push(Migration {
        version: 8,
        name: "financial import batch cache",
        sql: crate::import_batches::CACHE_SCHEMA,
    });
    schema.push(Migration {
        version: 9,
        name: "financial source files v2",
        sql: include_str!("financial_files.sql"),
    });
    schema.push(Migration {
        version: 10,
        name: "holding source checks",
        sql: include_str!("holding_checks.sql"),
    });
    schema.push(Migration {
        version: 11,
        name: "identity market input evidence",
        sql: crate::market_intake::FACT_SCHEMA,
    });
    schema.push(Migration {
        version: 12,
        name: "human market input reviews",
        sql: crate::market_review::SCHEMA,
    });
    schema.push(Migration {
        version: 13,
        name: "identity canonical FX observations",
        sql: crate::fx_rates::SCHEMA,
    });
    schema.push(Migration {
        version: 14,
        name: "identity FX Human context",
        sql: crate::fx_reporting::FACT_SCHEMA,
    });
    schema.push(Migration {
        version: 15,
        name: "identity frozen reporting currency views",
        sql: crate::financial_summary::SCHEMA,
    });
    for (version, name, sql) in [
        (
            16,
            "identity fund profiles",
            crate::fund_platform_profiles::SCHEMA,
        ),
        (17, "identity fund order facts", crate::fund_orders::SCHEMA),
        (
            18,
            "identity fund statements",
            crate::fund_statement_snapshots::SCHEMA,
        ),
        (
            19,
            "identity fund local sources",
            crate::identity_funds::SCHEMA,
        ),
    ] {
        schema.push(Migration { version, name, sql });
    }

    schema.push(Migration {
        version: 20,
        name: "identity fund order workflow",
        sql: crate::identity_fund_orders::SCHEMA,
    });
    schema.push(Migration {
        version: 21,
        name: "identity research evidence facts",
        sql: crate::research::FACT_SCHEMA,
    });
    schema.push(Migration {
        version: 22,
        name: "identity transparent valuation facts",
        sql: crate::valuation::FACT_SCHEMA,
    });
    schema.push(Migration {
        version: 23,
        name: "identity local AI workflow facts",
        sql: crate::ai_workflow::FACT_SCHEMA,
    });

    schema.push(Migration {
        version: 24,
        name: "identity local market calendar",
        sql: crate::market_sessions::SCHEMA,
    });
    schema.push(Migration {
        version: 25,
        name: "identity local watch facts",
        sql: crate::watch_jobs::FACT_SCHEMA,
    });
    schema.push(Migration {
        version: 26,
        name: "identity encrypted research annotation replicas",
        sql: crate::sync_notes::SCHEMA,
    });
    schema.push(Migration {
        version: 27,
        name: "identity fund order terminations",
        sql: crate::fund_orders::TERMINATION_SCHEMA,
    });
    schema.push(Migration {
        version: 28,
        name: "identity independent fund settlement cash bindings",
        sql: crate::fund_settlements::SCHEMA,
    });
    schema.push(Migration {
        version: 29,
        name: "identity explicit local fund accounts",
        sql: crate::fund_accounts::SCHEMA,
    });
    schema.push(Migration {
        version: 30,
        name: "identity explicit fund portfolio scopes",
        sql: crate::fund_portfolio::SCHEMA,
    });
    schema.push(Migration {
        version: 31,
        name: "identity scope returns",
        sql: crate::portfolio_returns::scoped::SCHEMA,
    });
    schema.push(Migration {
        version: 32,
        name: "identity investment review versions",
        sql: crate::research::reviews::SCHEMA,
    });
    schema.push(Migration {
        version: 33,
        name: "identity typed decisions and execution associations",
        sql: crate::research::decisions::SCHEMA,
    });
    schema.push(Migration {
        version: 34,
        name: "identity natural-month sell followups",
        sql: crate::research::sell_followup::SCHEMA,
    });
    schema.push(Migration {
        version: 35,
        name: "identity calendar meeting associations",
        sql: crate::research::meeting_calendar::SCHEMA,
    });
    schema.push(Migration {
        version: 36,
        name: "identity calendar plan lifecycle",
        sql: crate::research::meeting_calendar::LIFECYCLE_SCHEMA,
    });
    schema.push(Migration {
        version: 37,
        name: "identity sell plan lifecycle",
        sql: crate::research::sell_followup::LIFECYCLE_SCHEMA,
    });
    schema.push(Migration {
        version: 38,
        name: "identity canonical quote snapshots",
        sql: crate::market_prices::SCHEMA,
    });
    schema.push(Migration {
        version: 39,
        name: "identity corporate return sources",
        sql: crate::corporate_return_sources::MIGRATION,
    });
    schema.push(Migration {
        version: 40,
        name: "identity liability events",
        sql: crate::liabilities::SCHEMA,
    });
    schema.push(Migration {
        version: 41,
        name: "identity zero liability history events",
        sql: crate::liabilities::HISTORY_SCHEMA,
    });
    schema.push(Migration {
        version: 42,
        name: "identity liability cash bindings",
        sql: crate::liability_cash_bindings::SCHEMA,
    });
    schema.push(Migration {
        version: 43,
        name: "identity trade cash bindings",
        sql: crate::trade_cash_bindings::SCHEMA,
    });
    schema.push(Migration {
        version: 44,
        name: "identity fund overlap facts",
        sql: crate::fund_overlap::FACT_SCHEMA,
    });
    schema.push(Migration {
        version: 45,
        name: "identity fund overlap reports",
        sql: crate::fund_overlap::CACHE_SCHEMA,
    });
    schema.push(Migration {
        version: 46,
        name: "identity corporate action application facts",
        sql: crate::action_application::FACT_SCHEMA,
    });
    schema.push(Migration {
        version: 47,
        name: "identity corporate action projection cache",
        sql: crate::action_application::CACHE_SCHEMA,
    });
    schema.push(Migration {
        version: 48,
        name: "identity reversible fund decision execution links",
        sql: crate::research::decisions::fund_links::SCHEMA,
    });
    schema.push(Migration {
        version: 49,
        name: "identity immutable watch notification handling",
        sql: crate::watch_jobs::HANDLING_SCHEMA,
    });
    schema.push(Migration {
        version: 50,
        name: "identity confirmed term deposits",
        sql: crate::term_deposits::SCHEMA,
    });
    schema.push(Migration {
        version: 51,
        name: "identity human market insight candidates",
        sql: crate::market_insights::SCHEMA,
    });
    schema.push(Migration {
        version: 52,
        name: "identity human market insight reviews",
        sql: crate::market_insights::REVIEW_SCHEMA,
    });
    schema.push(Migration {
        version: 53,
        name: "identity human insight original links",
        sql: crate::market_insights::ORIGINAL_LINK_SCHEMA,
    });
    schema.push(Migration {
        version: 54,
        name: "identity business alert handling",
        sql: crate::business_alerts::SCHEMA,
    });
    schema.push(Migration {
        version: 55,
        name: "identity append-only term deposit maturity revisions",
        sql: crate::term_deposits::MATURITY_REVISION_SCHEMA,
    });
    schema.push(Migration {
        version: 56,
        name: "identity append-only term deposit settlement allocation revisions",
        sql: crate::term_deposits::SETTLEMENT_REVISION_SCHEMA,
    });
    schema.push(Migration {
        version: 57,
        name: "identity encrypted external tool notes",
        sql: crate::market_tools::SCHEMA,
    });
    schema.push(Migration {
        version: 58,
        name: "identity unique activity cash source across accounts",
        sql: crate::financial_files::ACTIVITY_CASH_IMPORT_SCHEMA,
    });
    schema.push(Migration {
        version: 59,
        name: "identity append-only term deposit funding corrections",
        sql: crate::term_deposits::FUNDING_REVISION_SCHEMA,
    });
    schema.push(Migration {
        version: 60,
        name: "identity append-only settled term deposit cash corrections",
        sql: crate::term_deposits::SETTLED_CASH_CORRECTION_SCHEMA,
    });
    schema.push(Migration {
        version: 61,
        name: "identity append-only research questions",
        sql: include_str!("research_questions.sql"),
    });
    schema.push(Migration {
        version: 62,
        name: "identity multiple independent fund settlement receipts",
        sql: include_str!("fund_settlements_split.sql"),
    });
    schema.push(Migration {
        version: 63,
        name: "identity one cash root with explicit fund order allocations",
        sql: include_str!("fund_settlements_merged.sql"),
    });
    schema.push(Migration {
        version: 64,
        name: "identity append-only securities watchlist",
        sql: crate::identity_watchlist::SCHEMA,
    });
    schema.push(Migration {
        version: 65,
        name: "identity immutable broker months and request journal",
        sql: crate::broker_months::SCHEMA,
    });
    schema.push(Migration {
        version: 66,
        name: "identity broker month parser version rebuilds from immutable raw",
        sql: crate::broker_months::PARSED_SCHEMA,
    });
    schema.push(Migration {
        version: 67,
        name: "identity immutable manual broker PDF archives",
        sql: crate::broker_pdf_archives::SCHEMA,
    });
    schema.push(Migration {version:68,name:"identity immutable source position comparison receipts",sql:crate::broker_position_comparison::SCHEMA});
    schema.push(Migration {version:69,name:"identity immutable source NAV comparison receipts",sql:crate::broker_nav_comparison::SCHEMA});
    schema.push(Migration {version:70,name:"identity immutable fund sales channel registry",sql:crate::fund_institutions::SCHEMA});
    schema.push(Migration {version:71,name:"identity encrypted monthly broker schedule",sql:crate::broker_auto::SCHEMA});
    schema.push(Migration {version:72,name:"identity broker screenshot asset records",sql:crate::broker_asset_snapshots::SCHEMA});
    schema.push(Migration {version:73,name:"identity verified broker display cache",sql:crate::broker_months::DISPLAY_SCHEMA});
    schema.push(Migration {version:74,name:"identity immutable independent official fund NAV observations",sql:crate::fund_nav::SCHEMA});
    schema.push(Migration {version:75,name:"identity confirmed scope principal histories",sql:crate::account_analysis::principal_store::SCHEMA});
    schema.push(Migration {version:76,name:"identity immutable explicit fund calendar evidence",sql:crate::account_analysis::fund_calendar::SCHEMA});
    schema.push(Migration {version:77,name:"identity immutable account asset classifications",sql:crate::account_analysis::classification::SCHEMA});
    schema.push(Migration {version:78,name:"identity explicit immutable monthly PDF account bindings",sql:crate::broker_activity_sources::SCHEMA});
    schema.push(Migration {version:79,name:"identity explicit immutable PortfolioAnalyst daily sources",sql:crate::broker_daily_sources::SCHEMA});
    schema.push(Migration {version:80,name:"identity explicit immutable multiday Flex evidence",sql:crate::broker_flex_daily_sources::SCHEMA});
    schema.push(Migration {version:81,name:"identity append-only research question revisions",sql:crate::research::questions::REVISION_SCHEMA});
    schema.push(Migration {version:82,name:"identity local broker holdings close observations",sql:crate::broker_holding_days::SCHEMA});
    schema
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Input {
    Account {
        label: String,
        opening: DecimalValue,
        opening_ms: i64,
        evidence: String,
    },
    Cash {
        account: String,
        amount: DecimalValue,
        effective_ms: i64,
        order: u32,
        evidence: String,
    },
    ReverseCash {
        account: String,
        target: String,
        evidence: String,
    },
    ReverseActivityCash {
        account: String,
        file_id: String,
        source_line: usize,
        target: String,
        evidence: String,
    },
    ReverseTrade {
        account: String,
        target: String,
        evidence: String,
    },
    Trade {
        account: String,
        side: TradeSide,
        quantity: DecimalValue,
        price: DecimalValue,
        fee: DecimalValue,
        tax: DecimalValue,
        trade_ms: i64,
        settlement_ms: i64,
        evidence: String,
    },
}
#[derive(Clone, Debug, Serialize)]
pub struct AccountInfo {
    pub id: String,
    pub label: String,
    pub currency: String,
    pub opening: DecimalValue,
    pub opening_ms: i64,
    pub evidence: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    pub account: AccountInfo,
    pub view: LocalLedgerView,
    pub cash_events: Vec<RecordedEvent>,
    pub reversible_cash_ids: Vec<String>,
    pub reversible_trade_ids: Vec<String>,
    pub trades: Vec<TradeExecution>,
    pub as_of_ms: i64,
    pub trade_sources: std::collections::BTreeMap<String, String>,
    pub trade_source_locations: std::collections::BTreeMap<String, crate::financial_files::ImportSourceLocation>,
    pub securities: Vec<SecurityInfo>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub token: String,
    pub input: Input,
    pub result: Snapshot,
}
#[derive(Clone, Debug, Serialize)]
pub struct Confirmation {
    pub already_confirmed: bool,
    pub result: Snapshot,
}
#[derive(Clone, Debug, Serialize)]
pub struct LiabilityPreview {
    pub token: String,
    pub event: nanfeng_core::liabilities::LiabilityEvent,
    pub before: nanfeng_core::liabilities::LiabilityProjection,
    pub after: nanfeng_core::liabilities::LiabilityProjection,
}
#[derive(Clone, Debug, Serialize)]
pub struct LiabilityConfirmation {
    pub already_confirmed: bool,
    pub view: crate::liabilities::View,
}
#[derive(Clone, Debug, Serialize)]
pub struct LiabilityHistoryPreview {
    pub token: String,
    pub event: nanfeng_core::liabilities::LiabilityHistoryEvent,
    pub before_history: Option<nanfeng_core::liabilities::LiabilityHistory>,
    pub after_history: Option<nanfeng_core::liabilities::LiabilityHistory>,
    pub before_projection: Option<nanfeng_core::liabilities::LiabilityProjection>,
    pub after_projection: Option<nanfeng_core::liabilities::LiabilityProjection>,
}
#[derive(Clone, Debug, Serialize)]
pub struct LiabilityHistoryConfirmation {
    pub already_confirmed: bool,
    pub view: crate::liabilities::View,
}
#[derive(Clone, Debug, Serialize)]
pub struct LiabilityCashPreview {
    pub token: String,
    pub event: nanfeng_core::liability_cash_reconciliation::BindingEvent,
    pub before: nanfeng_core::liability_cash_reconciliation::Report,
    pub after: nanfeng_core::liability_cash_reconciliation::Report,
}
#[derive(Clone, Debug, Serialize)]
pub struct LiabilityCashConfirmation {
    pub already_confirmed: bool,
    pub view: crate::liability_cash_bindings::View,
}
#[derive(Clone, Debug, Serialize)]
pub struct TradeCashPreview {
    pub token: String,
    pub event: nanfeng_core::trade_cash_reconciliation::BindingEvent,
    pub before: nanfeng_core::trade_cash_reconciliation::Report,
    pub after: nanfeng_core::trade_cash_reconciliation::Report,
}
#[derive(Clone, Debug, Serialize)]
pub struct TradeCashConfirmation {
    pub already_confirmed: bool,
    pub view: crate::trade_cash_bindings::View,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermFundingCorrectionDraft {
    pub account: String,
    pub deposit_id: String,
    pub expected_revision: String,
    pub principal: DecimalValue,
    pub opened_ms: i64,
    pub order: u32,
    pub evidence: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermImportedFundingCorrectionDraft {
    pub account: String,
    pub deposit_id: String,
    pub expected_revision: String,
    pub file_id: String,
    pub source_line: usize,
    pub effective_ms: i64,
    pub offset_minutes: i32,
    pub mapping_evidence: String,
    pub evidence: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct TermFundingCorrectionPreview {
    pub token: String,
    pub before: crate::term_deposits::DepositView,
    pub after: crate::term_deposits::DepositView,
    pub cash_before: Snapshot,
    pub cash_after: Snapshot,
}
#[derive(Clone, Debug, Serialize)]
pub struct TermImportedFundingCorrectionPreview {
    pub token: String,
    pub before: crate::term_deposits::DepositView,
    pub after: crate::term_deposits::DepositView,
    pub cash_before: Snapshot,
    pub cash_after: Snapshot,
    pub source: crate::financial_files::ActivityCashImportPreview,
    pub original_source: crate::financial_files::ActivityCashImportReceipt,
}
#[derive(Clone, Debug, Serialize)]
pub struct TermFundingCorrectionConfirmation {
    pub already_confirmed: bool,
    pub view: crate::term_deposits::DepositView,
    pub snapshot: Snapshot,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermSettlementCorrectionDraft {
    pub account: String,
    pub deposit_id: String,
    pub expected_funding_revision: String,
    pub expected_settlement_revision: String,
    pub principal: DecimalValue,
    pub opened_ms: i64,
    pub settled_ms: i64,
    pub funding_order: u32,
    pub receipt_order: u32,
    pub evidence: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermActivityCashSourceDraft {
    pub file_id: String,
    pub source_line: usize,
    pub effective_ms: i64,
    pub offset_minutes: i32,
    pub mapping_evidence: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermImportedSettlementCorrectionDraft {
    pub base: TermSettlementCorrectionDraft,
    pub funding_source: Option<TermActivityCashSourceDraft>,
    pub receipt_source: Option<TermActivityCashSourceDraft>,
}
#[derive(Clone, Debug, Serialize)]
pub struct TermSettlementCorrectionPreview {
    pub token: String,
    pub before: crate::term_deposits::DepositView,
    pub after: crate::term_deposits::DepositView,
    pub cash_before: Snapshot,
    pub cash_after: Snapshot,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding_source: Option<crate::financial_files::ActivityCashImportPreview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receipt_source: Option<crate::financial_files::ActivityCashImportPreview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_funding_source: Option<crate::financial_files::ActivityCashImportReceipt>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_receipt_source: Option<crate::financial_files::ActivityCashImportReceipt>,
}
#[derive(Clone, Debug, Serialize)]
pub struct TermSettlementCorrectionConfirmation {
    pub already_confirmed: bool,
    pub view: crate::term_deposits::DepositView,
    pub snapshot: Snapshot,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityDraft {
    pub account: String,
    pub kind: nanfeng_core::liabilities::LiabilityKind,
    pub amount: DecimalValue,
    pub effective_ms: i64,
    pub order: u32,
    pub evidence: String,
    #[serde(default)]
    pub history: Option<nanfeng_core::liabilities::LiabilityHistory>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityReverseDraft {
    pub account: String,
    pub target: String,
    pub reason: String,
    #[serde(default)]
    pub history: Option<nanfeng_core::liabilities::LiabilityHistory>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityHistoryDraft {
    pub account: String,
    pub effective_ms: i64,
    pub order: u32,
    pub evidence: String,
    pub target: Option<String>,
    pub reason: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityHistoryWithdrawDraft {
    pub account: String,
    pub target: String,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityCashPairDraft {
    pub account: String,
    pub liability_event: String,
    pub cash_root: String,
    pub evidence: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiabilityCashRevokeDraft {
    pub account: String,
    pub target: String,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeCashPairDraft {
    pub account: String,
    pub trade_event: String,
    pub cash_root: String,
    pub evidence: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeCashFxPairDraft {
    pub account: String,
    pub trade_event: String,
    pub cash_root: String,
    pub max_age_ms: i64,
    pub currency_path: Vec<String>,
    pub evidence: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeCashRevokeDraft {
    pub account: String,
    pub target: String,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct ReceiptStatus {
    pub token: String,
    pub committed: bool,
    pub result: Option<Snapshot>,
}
struct Pending {
    preview: Preview,
    basis: String,
    cash: Option<Command>,
    trade: Option<TradeExecution>,
}
struct PendingLiability {
    preview: LiabilityPreview,
    history: nanfeng_core::liabilities::LiabilityHistory,
    basis: String,
}
struct PendingLiabilityHistory {
    preview: LiabilityHistoryPreview,
    basis: String,
}
struct PendingLiabilityCash {
    preview: LiabilityCashPreview,
    basis: String,
}
struct PendingTradeCash {
    preview: TradeCashPreview,
    basis: String,
}
struct PendingTermFundingCorrection {
    preview: TermFundingCorrectionPreview,
    cash_basis: String,
    term_basis: String,
    revision: nanfeng_core::term_deposits::FundingRevision,
    command: Command,
}
#[derive(Clone)]
struct PendingTermImportedFundingCorrection {
    preview: TermImportedFundingCorrectionPreview,
    cash_basis: String,
    term_basis: String,
    revision: nanfeng_core::term_deposits::FundingRevision,
    command: Command,
}
#[derive(Clone)]
struct PendingTermSettlementCorrection {
    preview: TermSettlementCorrectionPreview,
    cash_basis: String,
    term_basis: String,
    correction: nanfeng_core::term_deposits::SettledCashCorrection,
    command: Command,
    imported: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FinanceCreation {
    version: u32,
    authority: String,
    principal: String,
    stage: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct DatabaseHealth {
    pub schema: &'static str,
    pub checked_ms: i64,
    pub database: &'static str,
    pub attachments: &'static str,
    pub financial_truth: &'static str,
}

pub struct Ledger<K: KeyRepository> {
    pub(crate) vault: ManagedVault<K>,
    pub(crate) owner: String,
    pub(crate) recovery_readonly: bool,
    pending: Option<Pending>,
    pending_liability: Option<PendingLiability>,
    pending_liability_history: Option<PendingLiabilityHistory>,
    pending_liability_cash: Option<PendingLiabilityCash>,
    pending_trade_cash: Option<PendingTradeCash>,
    pending_term_funding: Option<PendingTermFundingCorrection>,
    pending_term_imported_funding: Option<PendingTermImportedFundingCorrection>,
    pending_term_settlement: Option<PendingTermSettlementCorrection>,
    pub(crate) pending_security_revision: Option<Box<crate::security_revision::Pending>>,
    pub(crate) pending_dividend_receipt: Option<Box<crate::dividend_cash_receipts::Preview>>,
    pub(crate) pending_broker_dividend: Option<Box<crate::broker_dividend_receipts::Preview>>,
    pub(crate) pending_corporate_application: Option<Box<crate::corporate_application_workflow::Preview>>,
    pub(crate) pending_corporate_successor: Option<Box<crate::corporate_successor_delivery_workflow::Preview>>,
    pub(crate) pending_fund_overlap: Option<Box<crate::identity_fund_overlap::Pending>>,
    pub(crate) pending_file_review: Option<String>,
    pub(crate) pending_activity_cash: Option<crate::financial_files::PendingActivityCashImport>,
    pub(crate) pending_broker_economic: Option<Box<crate::broker_economic_events::Pending>>,
    pub(crate) pending_broker_cash_order_review: Option<Box<crate::broker_economic_events::PendingOrderReview>>,
    pub(crate) recovery_codes: std::collections::BTreeMap<String, crate::recovery::RecoveryCode>,
    pub(crate) source_tag: &'static str,
}
impl<K: KeyRepository> Ledger<K> {
    fn selected_liability_history(
        &mut self,
        context: &nanfeng_core::events::AccountContext,
        provided: Option<nanfeng_core::liabilities::LiabilityHistory>,
        now: i64,
    ) -> Result<nanfeng_core::liabilities::LiabilityHistory, String> {
        let saved =
            crate::liabilities::active_history(self.vault.database(), context, now).map_err(err)?;
        match (provided, saved) {
            (Some(mut temporary), None) => {
                temporary.recorded_ms = now;
                Ok(temporary)
            }
            (None, Some(saved)) => Ok(saved),
            (Some(provided), Some(saved)) if provided == saved => Ok(saved),
            (Some(_), Some(_)) => Err("已保存的零负债历史与本次输入不一致，请重新读取".into()),
            (None, None) => Err("缺少本人明确提供的零负债历史起点".into()),
        }
    }
    fn enable_currency(&mut self, code: &str) -> Result<(), String> {
        if ![
            "USD", "HKD", "CNY", "EUR", "JPY", "GBP", "CAD", "AUD", "SGD",
        ]
        .contains(&code)
        {
            return Err("当前未支持此币种；不能猜测金额精度".into());
        }
        let c = accounts::register_currency(
            self.vault.database(),
            &self.owner,
            code,
            if code == "JPY" { 0 } else { 2 },
            1,
        )
        .map_err(err)?;
        if !c.enabled {
            accounts::set_currency_enabled(
                self.vault.database(),
                &self.owner,
                code,
                c.revision,
                true,
                2,
            )
            .map_err(err)?;
        }
        Ok(())
    }
    pub(crate) fn financial_writable(&self) -> Result<(), String> {
        if self.recovery_readonly {
            Err("恢复工作区只读，禁止财务写入与预览创建".into())
        } else {
            Ok(())
        }
    }
    pub fn securities(&mut self) -> Result<Vec<SecurityInfo>, String> {
        let mut out = vec![];
        for catalog in [CATALOG, USER_CATALOG] {
            if catalog == USER_CATALOG && self.source_tag == SOURCE {
                continue;
            }
            let book = securities::read_book(self.vault.database(), catalog).map_err(err)?;
            let snapshot = book.snapshot();
            for l in book
                .current_listings()
                .filter(|listing| listing.periods.last().is_some_and(|period| period.to_ms.is_none()))
            {
                let i = snapshot
                    .instruments
                    .iter()
                    .find(|v| v.id == l.instrument)
                    .ok_or("证券目录不完整")?;
                out.push(SecurityInfo {
                    editable: catalog == USER_CATALOG,
                    catalog: catalog.into(),
                    instrument: i.id.clone(),
                    listing: l.id.clone(),
                    symbol: l.periods.last().ok_or("证券代码缺失")?.symbol.clone(),
                    name: i.name.clone(),
                    venue: l.venue.clone(),
                    currency: l.currency.clone(),
                    kind: i.kind,
                    timezone: l.timezone.clone(),
                    from_ms: l.periods.last().ok_or("代码生效区间缺失")?.from_ms,
                    revision: l.revision,
                });
            }
        }
        Ok(out)
    }
    // All identity dimensions are explicit; no market, kind or effective-time defaults.
    #[allow(clippy::too_many_arguments)]
    pub fn define_security(
        &mut self,
        symbol: &str,
        venue: &str,
        currency: &str,
        name: &str,
        evidence: &str,
        kind: InstrumentKind,
        timezone: &str,
        from_ms: i64,
        now: i64,
    ) -> Result<SecurityInfo, String> {
        self.financial_writable()?;
        if self.source_tag == SOURCE {
            return Err("工程入口不接收实际证券映射".into());
        }
        if [symbol, venue, name, evidence]
            .iter()
            .any(|v| v.trim().is_empty() || v.len() > 256 || v.chars().any(char::is_control))
        {
            return Err("证券身份与映射依据必须完整".into());
        }
        if from_ms < 1
            || from_ms > now
            || ![InstrumentKind::Stock, InstrumentKind::Etf].contains(&kind)
            || timezone.trim().is_empty()
        {
            return Err("明确股票/ETF、代码生效时点和交易时区后才能确认映射".into());
        }
        self.enable_currency(currency)?;
        if let Some(v) = self.securities()?.into_iter().find(|v| {
            v.catalog == USER_CATALOG
                && v.symbol == symbol
                && v.venue == venue
                && v.currency == currency
        }) {
            if v.kind != kind || v.timezone != timezone || v.from_ms != from_ms || v.name != name {
                return Err("已有证券映射与本次声明不同，不能覆盖；须使用版本化身份审阅".into());
            }
            return Ok(v);
        }
        let instrument = id()?;
        let listing = id()?;
        let proof = id()?;
        let db = self.vault.database();
        db.write_domain(|tx| {
            securities::save_evidence_tx(
                tx,
                IdentityEvidence {
                    catalog: USER_CATALOG.into(),
                    id: proof.clone(),
                    source: "human-file-mapping-v2".into(),
                    record_key: format!("{venue}:{symbol}:{currency}"),
                    source_version: "v2".into(),
                    raw: evidence.as_bytes().to_vec(),
                    recorded_ms: now,
                },
            )?;
            securities::save_instrument_tx(
                tx,
                Instrument {
                    catalog: USER_CATALOG.into(),
                    id: instrument.clone(),
                    kind,
                    name: name.into(),
                    evidence: proof.clone(),
                    recorded_ms: now,
                },
            )?;
            securities::save_listing_tx(
                tx,
                ListingVersion {
                    catalog: USER_CATALOG.into(),
                    id: listing.clone(),
                    instrument: instrument.clone(),
                    venue: venue.into(),
                    currency: currency.into(),
                    timezone: timezone.into(),
                    revision: 1,
                    periods: vec![SymbolPeriod {
                        symbol: symbol.into(),
                        from_ms,
                        to_ms: None,
                    }],
                    evidence: proof,
                    reason: "用户明确确认文件映射；未联网认证证券身份".into(),
                    recorded_ms: now,
                },
            )?;
            Ok::<_, crate::events::JournalError>(())
        })
        .map_err(err)?;
        Ok(SecurityInfo {
            editable: true,
            catalog: USER_CATALOG.into(),
            instrument,
            listing,
            symbol: symbol.into(),
            name: name.into(),
            venue: venue.into(),
            currency: currency.into(),
            kind,
            timezone: timezone.into(),
            from_ms,
            revision: 1,
        })
    }
    /// Only an opaque cache grant can select a financial owner. Never adopts a legacy catalog.
    pub fn open_identity(
        parent: &Path,
        keys: Arc<K>,
        grant: &crate::identity_workspace::LocalGrant,
    ) -> Result<Self, String> {
        let p = grant.profile();
        let root = parent.join(p.key());
        if !root.exists() {
            // An exclusive creation record precedes any vault writes. Only its random staging
            // directory is resumable; an unmarked final directory is never adopted.
            let record_path = parent.join(format!(".pending-{}.json", p.key()));
            let record: FinanceCreation = if record_path.exists() {
                serde_json::from_slice(&std::fs::read(&record_path).map_err(err)?).map_err(err)?
            } else {
                let record = FinanceCreation {
                    version: 1,
                    authority: p.authority.clone(),
                    principal: p.user_id.clone(),
                    stage: id()?,
                };
                use std::io::Write;
                // Android app_data_file denies hard links. Use the same atomic,
                // no-clobber publication as ManagedVault heads on every platform.
                let mut file = tempfile::Builder::new()
                    .prefix(".creation-record-")
                    .tempfile_in(parent)
                    .map_err(err)?;
                file.write_all(&serde_json::to_vec(&record).map_err(err)?)
                    .map_err(err)?;
                file.as_file().sync_all().map_err(err)?;
                file.persist_noclobber(&record_path)
                    .map_err(|failure| err(failure.error))?;
                record
            };
            if record.version != 1
                || record.authority != p.authority
                || record.principal != p.user_id
                || !nanfeng_core::identity::valid_id(&record.stage)
            {
                return Err("财务库创建记录无效".into());
            }
            let stage = parent.join(format!(".creating-{}", record.stage));
            let ready = parent.join(format!(".ready-{}", record.stage));
            if !stage.exists() && ready.exists() {
                return Err("已初始化财务库缺失；保留目录并恢复，不会重建空库".into());
            }
            let mut vault = if stage.exists() {
                ManagedVault::open(&stage, keys.clone())
            } else {
                ManagedVault::create(&stage, keys.clone())
            }
            .map_err(err)?;
            vault
                .database()
                .migrate(&financial_migrations())
                .map_err(err)?;
            vault.database().write(|tx| {
                let binding: Option<(String,String,String)>=tx.query_row("SELECT authority,principal,owner FROM financial_identity WHERE singleton=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()?;
                match binding {
                    Some(v) if v!=(p.authority.clone(),p.user_id.clone(),p.user_id.clone())=>return Err(rusqlite::Error::InvalidQuery),
                    Some(_)=>(),
                    None=>{tx.execute("INSERT INTO financial_identity VALUES(1,?1,?2,?2)",params![p.authority,p.user_id])?;},
                }
                tx.execute("INSERT OR IGNORE INTO engineering_workspace VALUES(1,?1)",[&p.user_id])?;
                Ok(())
            }).map_err(err)?;
            Self::verify_financial_binding(&mut vault, p)?;
            // Finish the catalog before publishing. A failed initialization keeps the original
            // key and staging catalog for a later attempt; no financial facts exist yet.
            drop(Self::initialize(
                vault,
                p.user_id.clone(),
                "human-identity-finance-v1",
            )?);
            if root.exists() {
                return Err("财务库已由其他初始化发布，请重新打开".into());
            }
            if !ready.exists() {
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&ready)
                    .map_err(err)?
                    .sync_all()
                    .map_err(err)?;
            }
            std::fs::rename(&stage, &root).map_err(err)?;
        }
        let mut vault = ManagedVault::open(&root, keys).map_err(err)?;
        Self::verify_financial_binding(&mut vault, p)?;
        vault
            .database()
            .migrate(&financial_migrations())
            .map_err(err)?;
        Self::initialize(vault, p.user_id.clone(), "human-identity-finance-v1")
    }
    fn verify_financial_binding(
        vault: &mut ManagedVault<K>,
        p: &crate::identity_workspace::Profile,
    ) -> Result<(), String> {
        let binding: (String, String, String) = vault
            .database()
            .read(|cn| {
                cn.query_row(
                    "SELECT authority,principal,owner FROM financial_identity WHERE singleton=1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
            })
            .map_err(err)?;
        let owner: String = vault
            .database()
            .read(|cn| {
                cn.query_row(
                    "SELECT owner FROM engineering_workspace WHERE singleton=1",
                    [],
                    |r| r.get(0),
                )
            })
            .map_err(err)?;
        if binding != (p.authority.clone(), p.user_id.clone(), p.user_id.clone())
            || owner != p.user_id
        {
            return Err("财务库身份绑定不匹配".into());
        }
        Ok(())
    }
    pub fn open(root: &Path, keys: Arc<K>, create: bool) -> Result<Self, String> {
        let mut vault = if root.exists() {
            ManagedVault::open(root, keys)
        } else if create {
            ManagedVault::create(root, keys)
        } else {
            return Err("隔离工程库尚未创建，请选择创建并进入".into());
        }
        .map_err(err)?;
        vault.database().migrate(&migrations()).map_err(err)?;
        let owner: Option<String> = vault
            .database()
            .read(|cn| {
                cn.query_row(
                    "SELECT owner FROM engineering_workspace WHERE singleton=1",
                    [],
                    |r| r.get(0),
                )
                .optional()
            })
            .map_err(err)?;
        let owner = match owner {
            Some(v) => v,
            None => {
                let v = id()?;
                vault
                    .database()
                    .write(|tx| {
                        tx.execute("INSERT INTO engineering_workspace VALUES(1,?1)", [&v])?;
                        Ok(())
                    })
                    .map_err(err)?;
                v
            }
        };
        if !nanfeng_core::identity::valid_id(&owner) {
            return Err("隔离库身份记录损坏".into());
        }
        Self::initialize(vault, owner, SOURCE)
    }
    pub(crate) fn initialize(
        mut vault: ManagedVault<K>,
        owner: String,
        source_tag: &'static str,
    ) -> Result<Self, String> {
        // Resumable, idempotent catalog initialization; no sample financial facts.
        let db = vault.database();
        if source_tag != SOURCE {
            securities::create_catalog(
                db,
                LocalCatalog {
                    id: USER_CATALOG.into(),
                    label: "用户明确映射证券（未联网核验）".into(),
                },
            )
            .map_err(err)?;
        }
        let c = accounts::register_currency(db, &owner, "USD", 2, 1).map_err(err)?;
        if !c.enabled {
            accounts::set_currency_enabled(db, &owner, "USD", c.revision, true, 2).map_err(err)?;
        }
        securities::create_catalog(
            db,
            LocalCatalog {
                id: CATALOG.into(),
                label: "隔离演练证券目录（非真实市场）".into(),
            },
        )
        .map_err(err)?;
        securities::save_evidence(
            db,
            IdentityEvidence {
                catalog: CATALOG.into(),
                id: EVIDENCE.into(),
                source: "engineering-fixture".into(),
                record_key: "SYN".into(),
                source_version: "v1".into(),
                raw: b"Explicit synthetic security SYN; not a real instrument".to_vec(),
                recorded_ms: 1,
            },
        )
        .map_err(err)?;
        securities::save_instrument(
            db,
            Instrument {
                catalog: CATALOG.into(),
                id: INSTRUMENT.into(),
                kind: InstrumentKind::Stock,
                name: "SYN 演练证券（虚构）".into(),
                evidence: EVIDENCE.into(),
                recorded_ms: 1,
            },
        )
        .map_err(err)?;
        securities::save_listing(
            db,
            ListingVersion {
                catalog: CATALOG.into(),
                id: LISTING.into(),
                instrument: INSTRUMENT.into(),
                venue: "XSYN".into(),
                currency: "USD".into(),
                timezone: "Asia/Shanghai".into(),
                revision: 1,
                periods: vec![SymbolPeriod {
                    symbol: "SYN".into(),
                    from_ms: 1,
                    to_ms: None,
                }],
                evidence: EVIDENCE.into(),
                reason: "明确隔离演练，不映射真实证券".into(),
                recorded_ms: 2,
            },
        )
        .map_err(err)?;
        Ok(Self {
            vault,
            owner,
            pending: None,
            pending_liability: None,
            pending_liability_history: None,
            pending_liability_cash: None,
            pending_trade_cash: None,
            pending_term_funding: None,
            pending_term_imported_funding: None,
            pending_term_settlement: None,
            pending_security_revision: None,
            pending_dividend_receipt: None,
            pending_broker_dividend: None,
            pending_corporate_application: None,
            pending_corporate_successor: None,
            pending_fund_overlap: None,
            pending_file_review: None,
            pending_activity_cash: None,
            pending_broker_economic: None,
            pending_broker_cash_order_review: None,
            recovery_codes: Default::default(),
            source_tag,
            recovery_readonly: false,
        })
    }
    pub fn accounts(&mut self) -> Result<Vec<AccountInfo>, String> {
        read_accounts(self.vault.database())
    }
    /// Read-only SQLCipher page authentication and SQLite structural integrity.
    /// Never include the database error or any private content in the receipt.
    pub fn database_health(&mut self, checked_ms: i64) -> DatabaseHealth {
        DatabaseHealth {
            schema: "nanfeng-database-health-v1",
            checked_ms,
            database: if self.vault.database().verify_integrity().is_ok() { "verified" } else { "failed" },
            attachments: "not_checked",
            financial_truth: "not_checked",
        }
    }
    pub(crate) fn account(&mut self, account: &str) -> Result<AccountInfo, String> {
        self.accounts()?
            .into_iter()
            .find(|v| v.id == account)
            .ok_or_else(|| "账户不属于当前隔离库".into())
    }
    pub(crate) fn context(&self, account: &AccountInfo) -> AccountContext {
        AccountContext {
            owner: self.owner.clone(),
            account: account.id.clone(),
            currency: account.currency.clone(),
        }
    }
    pub(crate) fn source(
        &mut self,
        account: &str,
    ) -> Result<(Journal, Vec<TradeExecution>), String> {
        let info = self.account(account)?;
        let c = self.context(&info);
        let journal = events::read_journal(self.vault.database(), &c).map_err(err)?;
        self.vault.database().read_domain(|cn|crate::broker_economic_events::validate_reviewed_journal(cn,&c,&journal)).map_err(err)?;
        let trades =
            trade_executions::list(self.vault.database(), &self.owner, account).map_err(err)?;
        Ok((journal, trades))
    }
    pub(crate) fn snapshot(
        &self,
        account: AccountInfo,
        journal: Journal,
        trades: Vec<TradeExecution>,
        now: i64,
    ) -> Result<Snapshot, String> {
        self.snapshot_known(account, journal, trades, now, now)
    }
    pub(crate) fn snapshot_known(
        &self,
        account: AccountInfo,
        journal: Journal,
        trades: Vec<TradeExecution>,
        now: i64,
        known: i64,
    ) -> Result<Snapshot, String> {
        project_snapshot(
            &self.owner,
            self.source_tag,
            account,
            journal,
            trades,
            now,
            known,
        )
    }
    pub fn read(&mut self, account: &str, now: i64) -> Result<Snapshot, String> {
        self.read_at(account, now, now)
    }
    pub fn term_deposits(
        &mut self,
        account: &str,
        now: i64,
    ) -> Result<Vec<crate::term_deposits::DepositView>, String> {
        let account = self.account(account)?;
        let context = self.context(&account);
        crate::term_deposits::view(self.vault.database(), &context, now).map_err(err)
    }
    pub fn open_term_deposit(
        &mut self,
        account: &str,
        terms: &nanfeng_core::term_deposits::Terms,
    ) -> Result<crate::term_deposits::DepositView, String> {
        self.financial_writable()?;
        let account = self.account(account)?;
        if terms.context != self.context(&account) { return Err("存款账户或币种与当前隔离库不匹配".into()); }
        crate::term_deposits::open(self.vault.database(), terms).map_err(err)
    }
    pub fn record_term_deposit(
        &mut self,
        account: &str,
        principal: DecimalValue,
        opened_ms: i64,
        maturity_ms: i64,
        funding_cash_root: String,
        evidence: String,
    ) -> Result<crate::term_deposits::DepositView, String> {
        self.financial_writable()?;
        if evidence.trim().is_empty() { return Err("请填写存款来源依据".into()); }
        let account = self.account(account)?;
        let new_id = id()?;
        let terms = nanfeng_core::term_deposits::Terms {
            id: new_id.clone(), context: self.context(&account), principal,
            opened_ms, maturity_ms, funding_cash_root,
            evidence: Evidence {
                source: "human-confirmed-term-deposit-v1".into(), natural_key: new_id,
                version: "1".into(), raw: evidence.into_bytes(),
            },
        };
        self.open_term_deposit(&account.id, &terms)
    }
    pub fn preview_term_imported_funding_correction(
        &mut self, draft: TermImportedFundingCorrectionDraft, now: i64,
    ) -> Result<TermImportedFundingCorrectionPreview, String> {
        use crate::financial_files::{activity_cash_event, activity_cash_reversal_evidence};
        self.financial_writable()?;
        self.discard_review_previews();
        if draft.evidence.trim().is_empty() || draft.evidence.len() > 2048
            || draft.evidence.chars().any(char::is_control) {
            return Err("须填写单行的导入来源纠错依据".into());
        }
        let account = self.account(&draft.account)?;
        let before = self.term_deposits(&account.id, now)?.into_iter()
            .find(|row| row.terms.id == draft.deposit_id).ok_or("指定定存不属于当前账户")?;
        let expected = before.funding_revisions.last().map_or(before.terms.id.as_str(), |row| row.id.as_str());
        if before.settlement.is_some() || expected != draft.expected_revision {
            return Err("已结清定存或开户修订版本已变化，请重新读取".into());
        }
        let old = self.activity_cash_receipt_by_token(&before.terms.funding_cash_root)?
            .ok_or("开户现金根没有可核验的活动报表导入回执")?;
        if old.reversed || old.account != account.id || old.currency != account.currency
            || old.amount != before.funding_cash.amount || old.effective_ms != before.terms.opened_ms {
            return Err("导入现金回执、当前账户或定存开户根不一致".into());
        }
        let source = self.preview_activity_cash_import(&draft.file_id, draft.source_line,
            &account.id, draft.effective_ms, draft.offset_minutes, draft.mapping_evidence, now)?;
        self.pending_activity_cash = None;
        let zero: DecimalValue = "0".parse().expect("static decimal");
        let principal = zero.checked_sub_exact(source.amount).map_err(err)?;
        if !principal.is_positive() || source.effective_ms <= account.opening_ms
            || principal == before.terms.principal && source.effective_ms == before.terms.opened_ms {
            return Err("替代来源须为不同的有效开户支出金额或 UTC 时点".into());
        }
        if source.possible_duplicate_events.iter().any(|id| id != &old.event_id) {
            return Err("替代行与其他有效现金记录相似；须先核对来源，不能在定存纠错中自动入账".into());
        }
        let cash_before = self.read(&account.id, now)?;
        let token = id()?;
        let replacement_id = id()?;
        let reason = draft.evidence.trim();
        let order = self.vault.database().read(|cn| cn.query_row(
            "SELECT COALESCE(MAX(business_order),0) FROM cash_heads WHERE owner=?1 AND account=?2 AND effective_ms=?3",
            rusqlite::params![self.owner, account.id, source.effective_ms], |r| r.get::<_, i64>(0),
        )).map_err(err)?.checked_add(1).and_then(|value| u32::try_from(value).ok())
            .ok_or("替代现金排序超出范围")?;
        let replacement = activity_cash_event(&source, replacement_id.clone(), order, reason)?;
        let reverse = NewEvent { id:id()?, evidence:activity_cash_reversal_evidence(&old.event_id, reason),
            action:Action::Reverse { target:old.event_id.clone(), reason:reason.into() } };
        let command = Command { context:self.context(&account), id:token.clone(), events:vec![reverse, replacement] };
        command.validate().map_err(err)?;
        let revision = nanfeng_core::term_deposits::FundingRevision {
            id:token.clone(), deposit_id:draft.deposit_id,
            previous_revision:draft.expected_revision, previous_principal:before.terms.principal,
            previous_opened_ms:before.terms.opened_ms, previous_cash_root:old.event_id.clone(),
            principal, opened_ms:source.effective_ms, funding_cash_root:replacement_id.clone(),
            recorded_ms:now, evidence:Evidence {
                source:"human-confirmed-imported-term-funding-correction-v1".into(),
                natural_key:token.clone(), version:"1".into(), raw:reason.as_bytes().to_vec(),
            },
        };
        let (mut journal, trades) = self.source(&account.id)?;
        let next = journal.records().last().map_or(1, |row| row.seq + 1);
        for (offset, event) in command.events.iter().cloned().enumerate() {
            journal.push(event, next + offset as i64, now).map_err(err)?;
        }
        let cash_after = self.snapshot(account, journal, trades, now)?;
        let mut after = before.clone();
        after.terms.principal = principal;
        after.terms.opened_ms = source.effective_ms;
        after.terms.funding_cash_root = replacement_id.clone();
        after.funding_cash = nanfeng_core::term_deposits::CashRoot {
            id:replacement_id, context:command.context.clone(), amount:source.amount,
            effective_ms:source.effective_ms, active:true,
        };
        after.projection = nanfeng_core::term_deposits::project(&after.terms, &after.funding_cash, None, None, now).map_err(err)?;
        after.funding_revisions.push(revision.clone());
        let preview = TermImportedFundingCorrectionPreview {token, before:before.clone(), after,
            cash_before, cash_after, source, original_source:old};
        let term_basis = nanfeng_core::research::fingerprint(&(&before.terms, &before.funding_revisions, &before.maturity_revisions));
        self.pending_term_imported_funding = Some(PendingTermImportedFundingCorrection {
            cash_basis:self.basis(&draft.account)?, term_basis, revision, command, preview:preview.clone(),
        });
        Ok(preview)
    }
    pub fn cancel_term_imported_funding_correction(&mut self, token: &str) -> Result<(), String> {
        self.financial_writable()?;
        if self.pending_term_imported_funding.as_ref().is_some_and(|p| p.preview.token == token) {
            self.pending_term_imported_funding = None;
        }
        Ok(())
    }
    pub fn confirm_term_imported_funding_correction(
        &mut self, token: &str, now: i64,
    ) -> Result<TermFundingCorrectionConfirmation, String> {
        use crate::financial_files::ACTIVITY_CASH_SOURCE;
        self.financial_writable()?;
        if let Some(revision) = crate::term_deposits::funding_revision(self.vault.database(), token).map_err(err)? {
            if revision.evidence.source != "human-confirmed-imported-term-funding-correction-v1" {
                return Err("令牌属于另一类定存修订".into());
            }
            for account in self.accounts()? {
                if let Some(view) = self.term_deposits(&account.id, now)?.into_iter()
                    .find(|row| row.terms.id == revision.deposit_id && row.funding_revisions.iter().any(|item| item.id == token)) {
                    let receipt = self.activity_cash_receipt_by_token(&revision.funding_cash_root)?
                        .ok_or("替代导入行缺少来源回执")?;
                    if receipt.account != account.id || receipt.reversed { return Err("替代导入行回执不一致".into()); }
                    return Ok(TermFundingCorrectionConfirmation {already_confirmed:true,
                        view, snapshot:self.read(&account.id, now)?});
                }
            }
            return Err("导入纠错回执与当前身份不一致".into());
        }
        let pending = self.pending_term_imported_funding.as_ref().filter(|p| p.preview.token == token).cloned()
            .ok_or("导入定存纠错预览已取消或过期，请重新预览")?;
        let account_id = pending.preview.before.terms.context.account.clone();
        let current = self.term_deposits(&account_id, now)?.into_iter()
            .find(|row| row.terms.id == pending.revision.deposit_id).ok_or("定存纠错来源已变化")?;
        let term_basis = nanfeng_core::research::fingerprint(&(&current.terms, &current.funding_revisions, &current.maturity_revisions));
        if self.basis(&account_id)? != pending.cash_basis || term_basis != pending.term_basis {
            return Err("现金或定存版本已变化，请重新预览".into());
        }
        let original = self.activity_cash_receipt_by_token(&pending.revision.previous_cash_root)?
            .ok_or("原导入行回执不可读")?;
        if original.reversed || original.account != account_id { return Err("原导入行状态已变化".into()); }
        let source = &pending.preview.source;
        let refreshed = self.preview_activity_cash_import(&source.file_id, source.source_line,
            &source.account, source.effective_ms, source.offset_minutes, source.mapping_evidence.clone(), now)?;
        self.pending_activity_cash = None;
        if refreshed.raw_sha256 != source.raw_sha256 || refreshed.source_account != source.source_account
            || refreshed.currency != source.currency || refreshed.amount != source.amount
            || refreshed.settlement_date != source.settlement_date
            || refreshed.possible_duplicate_events != source.possible_duplicate_events {
            return Err("替代归档行已变化，请重新预览".into());
        }
        if let Err(error) = crate::term_deposits::correct_imported_funding(self.vault.database(),
            &pending.revision, &pending.command, ACTIVITY_CASH_SOURCE,
            "ibkr-activity-deposit-withdrawal-reversal-v1") {
            return Err(err(error));
        }
        self.pending_term_imported_funding = None;
        let view = self.term_deposits(&account_id, now)?.into_iter()
            .find(|row| row.terms.id == pending.revision.deposit_id)
            .ok_or("已提交纠错但定存重读失败")?;
        self.activity_cash_receipt_by_token(&pending.revision.funding_cash_root)?
            .ok_or("已提交纠错但替代来源回执不可读")?;
        Ok(TermFundingCorrectionConfirmation {already_confirmed:false,
            view, snapshot:self.read(&account_id, now)?})
    }
    pub fn preview_term_funding_correction(
        &mut self, draft: TermFundingCorrectionDraft, now: i64,
    ) -> Result<TermFundingCorrectionPreview, String> {
        self.financial_writable()?;
        self.discard_review_previews();
        if draft.evidence.trim().is_empty() || draft.evidence.len() > 2048
            || draft.evidence.chars().any(char::is_control) || !draft.principal.is_positive()
            || draft.order == 0 || draft.opened_ms > now
        { return Err("请填写有效本金、UTC 开户时点、排序及单行纠错依据".into()); }
        let account = self.account(&draft.account)?;
        if draft.opened_ms <= account.opening_ms { return Err("开户时点须晚于账户期初".into()); }
        let context = self.context(&account);
        let before = self.term_deposits(&account.id, now)?.into_iter()
            .find(|row| row.terms.id == draft.deposit_id)
            .ok_or("指定定存不属于当前账户")?;
        let expected = before.funding_revisions.last().map_or(before.terms.id.as_str(), |row| row.id.as_str());
        if before.settlement.is_some() || expected != draft.expected_revision {
            return Err("定存已结清或纠错版本已变化，请重新读取".into());
        }
        if before.terms.principal == draft.principal && before.terms.opened_ms == draft.opened_ms {
            return Err("本金和开户时点未改变".into());
        }
        let cash_before = self.read(&account.id, now)?;
        if !cash_before.reversible_cash_ids.contains(&before.terms.funding_cash_root) {
            return Err("开户现金根不是当前有效的人工记录；导入来源不能在此纠错".into());
        }
        let old = cash_before.cash_events.iter().find(|row| row.root == before.terms.funding_cash_root
            && row.event.id == row.root && row.event.evidence.source == self.source_tag)
            .ok_or("开户现金根不属于人工现金入口")?;
        let token = id()?;
        let reverse_id = id()?;
        let replacement_id = id()?;
        let proof = draft.evidence.trim().as_bytes().to_vec();
        let command = Command { context: context.clone(), id: token.clone(), events: vec![
            NewEvent { id: reverse_id.clone(), evidence: Evidence {
                source: self.source_tag.into(), natural_key: reverse_id, version: "v1".into(), raw: proof.clone(),
            }, action: Action::Reverse { target: old.event.id.clone(), reason: draft.evidence.trim().into() } },
            NewEvent { id: replacement_id.clone(), evidence: Evidence {
                source: self.source_tag.into(), natural_key: replacement_id.clone(), version: "v1".into(), raw: proof.clone(),
            }, action: Action::Record { fact: CashFact {
                amount: "0".parse::<DecimalValue>().expect("static decimal").checked_sub_exact(draft.principal).map_err(err)?,
                currency: account.currency.clone(), effective_ms: draft.opened_ms,
                order: draft.order, order_domain: self.source_tag.into(),
            } } },
        ] };
        command.validate().map_err(err)?;
        let revision = nanfeng_core::term_deposits::FundingRevision {
            id: token.clone(), deposit_id: draft.deposit_id,
            previous_revision: draft.expected_revision,
            previous_principal: before.terms.principal,
            previous_opened_ms: before.terms.opened_ms,
            previous_cash_root: before.terms.funding_cash_root.clone(),
            principal: draft.principal, opened_ms: draft.opened_ms,
            funding_cash_root: replacement_id.clone(), recorded_ms: now,
            evidence: Evidence { source: "human-confirmed-term-deposit-funding-correction-v1".into(),
                natural_key: token.clone(), version: "1".into(), raw: proof },
        };
        let (mut journal, trades) = self.source(&account.id)?;
        let next = journal.records().last().map_or(1, |row| row.seq + 1);
        for (offset, event) in command.events.iter().cloned().enumerate() {
            journal.push(event, next + offset as i64, now).map_err(err)?;
        }
        let cash_after = self.snapshot(account, journal, trades, now)?;
        let mut after = before.clone();
        after.terms.principal = draft.principal;
        after.terms.opened_ms = draft.opened_ms;
        after.terms.funding_cash_root = replacement_id.clone();
        after.funding_cash = nanfeng_core::term_deposits::CashRoot {
            id: replacement_id, context, amount: command.events[1].action.fact().expect("record").amount,
            effective_ms: draft.opened_ms, active: true,
        };
        after.projection = nanfeng_core::term_deposits::project(&after.terms, &after.funding_cash, None, None, now).map_err(err)?;
        after.funding_revisions.push(revision.clone());
        let preview = TermFundingCorrectionPreview { token, before: before.clone(), after, cash_before, cash_after };
        let term_basis = nanfeng_core::research::fingerprint(&(&before.terms, &before.funding_revisions, &before.maturity_revisions));
        self.pending_term_funding = Some(PendingTermFundingCorrection {
            preview: preview.clone(), cash_basis: self.basis(&draft.account)?, term_basis, revision, command,
        });
        Ok(preview)
    }
    pub fn cancel_term_funding_correction(&mut self, token: &str) -> Result<(), String> {
        self.financial_writable()?;
        if self.pending_term_funding.as_ref().is_some_and(|pending| pending.preview.token == token) {
            self.pending_term_funding = None;
        }
        Ok(())
    }
    pub fn confirm_term_funding_correction(
        &mut self, token: &str, now: i64,
    ) -> Result<TermFundingCorrectionConfirmation, String> {
        self.financial_writable()?;
        if let Some(revision) = crate::term_deposits::funding_revision(self.vault.database(), token).map_err(err)? {
            for account in self.accounts()? {
                if let Some(view) = self.term_deposits(&account.id, now)?.into_iter()
                    .find(|row| row.terms.id == revision.deposit_id && row.funding_revisions.iter().any(|item| item.id == token)) {
                    return Ok(TermFundingCorrectionConfirmation { already_confirmed: true,
                        view, snapshot: self.read(&account.id, now)? });
                }
            }
            return Err("纠错回执与当前身份定存版本不一致".into());
        }
        let pending = self.pending_term_funding.take().filter(|pending| pending.preview.token == token)
            .ok_or("定存纠错预览已取消或过期，请重新预览")?;
        let account_id = pending.preview.before.terms.context.account.clone();
        let current = self.term_deposits(&account_id, now)?.into_iter()
            .find(|row| row.terms.id == pending.revision.deposit_id)
            .ok_or("定存纠错来源已变化")?;
        let term_basis = nanfeng_core::research::fingerprint(&(&current.terms, &current.funding_revisions, &current.maturity_revisions));
        if self.basis(&account_id)? != pending.cash_basis || term_basis != pending.term_basis {
            self.pending_term_funding = Some(pending);
            return Err("现金或定存版本已变化，请重新预览".into());
        }
        if let Err(error) = crate::term_deposits::correct_funding(self.vault.database(),
            &pending.revision, &pending.command, self.source_tag) {
            self.pending_term_funding = Some(pending);
            return Err(err(error));
        }
        let view = self.term_deposits(&account_id, now)?.into_iter()
            .find(|row| row.terms.id == pending.revision.deposit_id)
            .ok_or("已提交纠错但定存重读失败")?;
        Ok(TermFundingCorrectionConfirmation { already_confirmed: false,
            view, snapshot: self.read(&account_id, now)? })
    }
    pub fn preview_term_settlement_correction(
        &mut self, draft: TermSettlementCorrectionDraft, now: i64,
    ) -> Result<TermSettlementCorrectionPreview, String> {
        self.preview_term_settlement_correction_with_sources(draft, [None, None], now)
    }
    pub fn preview_term_imported_settlement_correction(
        &mut self, draft: TermImportedSettlementCorrectionDraft, now: i64,
    ) -> Result<TermSettlementCorrectionPreview, String> {
        if draft.funding_source.is_none() && draft.receipt_source.is_none() {
            return Err("至少一端须有导入现金原文行".into());
        }
        self.preview_term_settlement_correction_with_sources(
            draft.base, [draft.funding_source, draft.receipt_source], now)
    }
    fn preview_term_settlement_correction_with_sources(
        &mut self, draft: TermSettlementCorrectionDraft,
        sources: [Option<TermActivityCashSourceDraft>; 2], now: i64,
    ) -> Result<TermSettlementCorrectionPreview, String> {
        use crate::financial_files::{ACTIVITY_CASH_SOURCE, activity_cash_event, activity_cash_reversal_evidence};
        let imported = sources.iter().any(Option::is_some);
        self.financial_writable()?;
        self.discard_review_previews();
        if draft.evidence.trim().is_empty() || draft.evidence.len() > 2048
            || draft.evidence.chars().any(char::is_control) || !draft.principal.is_positive()
            || draft.funding_order == 0 || draft.receipt_order == 0
            || draft.opened_ms < 0 || draft.settled_ms < 0 || draft.settled_ms > now
        { return Err("请填写有效本金、UTC 开户与结清时点、两端排序及原始凭证".into()); }
        let account = self.account(&draft.account)?;
        if draft.opened_ms <= account.opening_ms { return Err("开户时点须晚于账户期初".into()); }
        let context = self.context(&account);
        let before = self.term_deposits(&account.id, now)?.into_iter()
            .find(|row| row.terms.id == draft.deposit_id).ok_or("指定定存不属于当前账户")?;
        let settlement = before.settlement.as_ref().ok_or("定存尚未结清")?;
        let funding_version = before.funding_revisions.last().map_or(before.terms.id.as_str(), |r| r.id.as_str());
        let settlement_version = before.settled_cash_corrections.last().map_or(settlement.id.as_str(), |r| r.id.as_str());
        if funding_version != draft.expected_funding_revision || settlement_version != draft.expected_settlement_revision {
            return Err("定存纠错版本已变化，请重新读取".into());
        }
        if !imported && before.terms.principal == draft.principal && before.terms.opened_ms == draft.opened_ms
            && settlement.settled_ms == draft.settled_ms
        { return Err("本金和两端时点均未改变".into()); }
        let cash_before = self.read(&account.id, now)?;
        let funding_root = &before.terms.funding_cash_root;
        let receipt_root = &settlement.receipt_cash_root;
        if funding_root == receipt_root { return Err("两端现金根不能相同".into()); }
        let roots = [funding_root, receipt_root];
        let mut original_sources = [None, None];
        for (index, root) in roots.iter().enumerate() {
            let source = if sources[index].is_some() { ACTIVITY_CASH_SOURCE } else { self.source_tag };
            if !cash_before.cash_events.iter().any(|row| &row.root == *root && row.event.id == **root
                && row.event.evidence.source == source)
                || sources[index].is_none() && !cash_before.reversible_cash_ids.contains(*root) {
                return Err("两端现金根来源、状态与选择的纠错入口不一致".into());
            }
            if sources[index].is_some() {
                let receipt = self.activity_cash_receipt_by_token(root)?
                    .ok_or("导入现金根缺少可重读原文回执")?;
                let old_cash = if index == 0 { &before.funding_cash } else { before.receipt_cash.as_ref().ok_or("结清到账现金不存在")? };
                if receipt.reversed || receipt.account != account.id || receipt.currency != account.currency
                    || receipt.amount != old_cash.amount || receipt.effective_ms != old_cash.effective_ms {
                    return Err("导入现金旧根与原文回执不一致".into());
                }
                original_sources[index] = Some(receipt);
            }
        }
        let token = id()?;
        let reverse_funding = id()?;
        let reverse_receipt = id()?;
        let new_funding = id()?;
        let new_receipt = id()?;
        let proof = draft.evidence.trim().as_bytes().to_vec();
        let net = settlement.interest.checked_sub_exact(settlement.tax).map_err(err)?
            .checked_sub_exact(settlement.penalty).map_err(err)?;
        let receipt_amount = draft.principal.checked_add_exact(net).map_err(err)?;
        let negative_principal = "0".parse::<DecimalValue>().expect("static decimal")
            .checked_sub_exact(draft.principal).map_err(err)?;
        let required_amounts = [negative_principal, receipt_amount];
        let required_times = [draft.opened_ms, draft.settled_ms];
        let mut replacement_sources = [None, None];
        for (index, source) in sources.iter().enumerate() {
            if let Some(source) = source {
                if original_sources.iter().flatten().any(|old|
                    old.file_id == source.file_id && old.source_line == source.source_line) {
                    return Err("替代来源行不能是任一旧根".into());
                }
                let preview = self.preview_activity_cash_import(&source.file_id, source.source_line,
                    &account.id, source.effective_ms, source.offset_minutes,
                    source.mapping_evidence.clone(), now)?;
                self.pending_activity_cash = None;
                if preview.amount != required_amounts[index] || preview.effective_ms != required_times[index]
                    || preview.possible_duplicate_events.iter().any(|candidate| candidate != roots[index].as_str()) {
                    return Err("替代来源金额、UTC 时点或重复候选与两端纠错不符".into());
                }
                replacement_sources[index] = Some(preview);
            }
        }
        if replacement_sources[0].as_ref().zip(replacement_sources[1].as_ref())
            .is_some_and(|(a,b)| a.raw_sha256 == b.raw_sha256 && a.source_line == b.source_line) {
            return Err("两端不能使用同一替代原文行".into());
        }
        let reverse = |event_id: String, target: String| NewEvent {
            id: event_id.clone(), evidence: Evidence { source: self.source_tag.into(),
                natural_key: event_id, version: "v1".into(), raw: proof.clone() },
            action: Action::Reverse { target, reason: draft.evidence.trim().into() },
        };
        let record = |event_id: String, amount: DecimalValue, effective_ms: i64, order: u32| NewEvent {
            id: event_id.clone(), evidence: Evidence { source: self.source_tag.into(),
                natural_key: event_id, version: "v1".into(), raw: proof.clone() },
            action: Action::Record { fact: CashFact { amount, currency: account.currency.clone(),
                effective_ms, order, order_domain: self.source_tag.into() } },
        };
        let reverse_event = |index: usize, event_id: String, target: String| {
            if sources[index].is_some() {
                NewEvent { id:event_id, evidence:activity_cash_reversal_evidence(&target, draft.evidence.trim()),
                    action:Action::Reverse { target, reason:draft.evidence.trim().into() } }
            } else { reverse(event_id, target) }
        };
        let record_event = |index: usize, event_id: String, amount: DecimalValue, effective_ms: i64, order: u32| {
            if let Some(source) = &replacement_sources[index] {
                activity_cash_event(source, event_id, order, draft.evidence.trim())
            } else { Ok(record(event_id, amount, effective_ms, order)) }
        };
        let command = Command { context: context.clone(), id: token.clone(), events: vec![
            reverse_event(0, reverse_funding, funding_root.clone()), reverse_event(1, reverse_receipt, receipt_root.clone()),
            record_event(0, new_funding.clone(), negative_principal, draft.opened_ms, draft.funding_order)?,
            record_event(1, new_receipt.clone(), receipt_amount, draft.settled_ms, draft.receipt_order)?,
        ] };
        command.validate().map_err(err)?;
        let correction = nanfeng_core::term_deposits::SettledCashCorrection {
            id: token.clone(), deposit_id: draft.deposit_id,
            previous_revision: draft.expected_settlement_revision,
            previous_principal: before.terms.principal,
            previous_opened_ms: before.terms.opened_ms,
            previous_funding_cash_root: funding_root.clone(),
            previous_settled_ms: settlement.settled_ms,
            previous_receipt_cash_root: receipt_root.clone(),
            principal: draft.principal, opened_ms: draft.opened_ms,
            funding_cash_root: new_funding.clone(), settled_ms: draft.settled_ms,
            receipt_cash_root: new_receipt.clone(), recorded_ms: now,
            evidence: Evidence { source: if imported {"human-confirmed-imported-settled-term-cash-correction-v1"} else {"human-confirmed-settled-term-cash-correction-v1"}.into(),
                natural_key: token.clone(), version: "1".into(), raw: proof },
        };
        let (mut journal, trades) = self.source(&account.id)?;
        let next = journal.records().last().map_or(1, |row| row.seq + 1);
        for (offset, event) in command.events.iter().cloned().enumerate() {
            journal.push(event, next + offset as i64, now).map_err(err)?;
        }
        let cash_after = self.snapshot(account, journal, trades, now)?;
        let mut after = before.clone();
        after.terms.principal = draft.principal;
        after.terms.opened_ms = draft.opened_ms;
        after.terms.funding_cash_root = new_funding.clone();
        let end = after.settlement.as_mut().expect("settled");
        end.settled_ms = draft.settled_ms;
        end.receipt_cash_root = new_receipt.clone();
        after.funding_cash = nanfeng_core::term_deposits::CashRoot {
            id: new_funding, context: context.clone(), amount: negative_principal,
            effective_ms: draft.opened_ms, active: true,
        };
        after.receipt_cash = Some(nanfeng_core::term_deposits::CashRoot {
            id: new_receipt, context, amount: receipt_amount,
            effective_ms: draft.settled_ms, active: true,
        });
        after.projection = nanfeng_core::term_deposits::project(&after.terms, &after.funding_cash,
            after.settlement.as_ref(), after.receipt_cash.as_ref(), now).map_err(err)?;
        after.settled_cash_corrections.push(correction.clone());
        let preview = TermSettlementCorrectionPreview { token, before: before.clone(), after, cash_before, cash_after,
            funding_source:replacement_sources[0].clone(), receipt_source:replacement_sources[1].clone(),
            original_funding_source:original_sources[0].clone(), original_receipt_source:original_sources[1].clone() };
        let term_basis = nanfeng_core::research::fingerprint(&(&before.terms, &before.funding_revisions,
            &before.maturity_revisions, &before.settlement, &before.settlement_revisions, &before.settled_cash_corrections));
        self.pending_term_settlement = Some(PendingTermSettlementCorrection {
            preview: preview.clone(), cash_basis: self.basis(&draft.account)?, term_basis, correction, command, imported,
        });
        Ok(preview)
    }
    pub fn cancel_term_settlement_correction(&mut self, token: &str) -> Result<(), String> {
        self.financial_writable()?;
        if self.pending_term_settlement.as_ref().is_some_and(|p| p.preview.token == token) {
            self.pending_term_settlement = None;
        }
        Ok(())
    }
    pub fn confirm_term_settlement_correction(
        &mut self, token: &str, now: i64,
    ) -> Result<TermSettlementCorrectionConfirmation, String> {
        self.confirm_term_settlement_correction_inner(token, now, false)
    }
    pub fn confirm_term_imported_settlement_correction(
        &mut self, token: &str, now: i64,
    ) -> Result<TermSettlementCorrectionConfirmation, String> {
        self.confirm_term_settlement_correction_inner(token, now, true)
    }
    fn confirm_term_settlement_correction_inner(
        &mut self, token: &str, now: i64, imported: bool,
    ) -> Result<TermSettlementCorrectionConfirmation, String> {
        use crate::financial_files::ACTIVITY_CASH_SOURCE;
        self.financial_writable()?;
        if let Some(correction) = crate::term_deposits::settled_cash_correction(self.vault.database(), token).map_err(err)? {
            let source = if imported {"human-confirmed-imported-settled-term-cash-correction-v1"}
                else {"human-confirmed-settled-term-cash-correction-v1"};
            if correction.evidence.source != source { return Err("令牌属于另一类定存纠错".into()); }
            for account in self.accounts()? {
                if let Some(view) = self.term_deposits(&account.id, now)?.into_iter()
                    .find(|row| row.terms.id == correction.deposit_id
                        && row.settled_cash_corrections.iter().any(|r| r.id == token)) {
                    if imported {
                        let mut imported_ends = 0;
                        for (old_root, new_root) in [
                            (&correction.previous_funding_cash_root, &correction.funding_cash_root),
                            (&correction.previous_receipt_cash_root, &correction.receipt_cash_root),
                        ] {
                            let old = self.activity_cash_receipt_by_token(old_root)?;
                            let new = self.activity_cash_receipt_by_token(new_root)?;
                            if old.is_some() != new.is_some() { return Err("两端来源所有者与修订回执不一致".into()); }
                            if let (Some(old), Some(new)) = (old, new) {
                                imported_ends += 1;
                                if !old.reversed || new.reversed || old.account != account.id || new.account != account.id {
                                    return Err("替代导入行回执状态不一致".into());
                                }
                            }
                        }
                        if imported_ends == 0 { return Err("定存修订没有导入现金来源".into()); }
                    }
                    return Ok(TermSettlementCorrectionConfirmation { already_confirmed: true,
                        view, snapshot: self.read(&account.id, now)? });
                }
            }
            return Err("纠错回执与当前身份定存版本不一致".into());
        }
        let pending = self.pending_term_settlement.as_ref().filter(|p| p.preview.token == token).cloned()
            .ok_or("定存纠错预览已取消或过期，请重新预览")?;
        if pending.imported != imported {
            return Err("令牌属于另一类定存纠错".into());
        }
        let account_id = pending.preview.before.terms.context.account.clone();
        let current = self.term_deposits(&account_id, now)?.into_iter()
            .find(|row| row.terms.id == pending.correction.deposit_id).ok_or("定存纠错来源已变化")?;
        let term_basis = nanfeng_core::research::fingerprint(&(&current.terms, &current.funding_revisions,
            &current.maturity_revisions, &current.settlement, &current.settlement_revisions,
            &current.settled_cash_corrections));
        if self.basis(&account_id)? != pending.cash_basis || term_basis != pending.term_basis {
            return Err("现金或定存版本已变化，请重新预览".into());
        }
        if imported {
            for (index, source) in [&pending.preview.funding_source, &pending.preview.receipt_source].into_iter().enumerate() {
                if let Some(source) = source {
                    let old_root = if index == 0 {&pending.correction.previous_funding_cash_root}
                        else {&pending.correction.previous_receipt_cash_root};
                    let old = self.activity_cash_receipt_by_token(old_root)?
                        .ok_or("原导入现金回执不可读")?;
                    if old.reversed || old.account != account_id { return Err("原导入现金状态已变化".into()); }
                    let refreshed = self.preview_activity_cash_import(&source.file_id, source.source_line,
                        &source.account, source.effective_ms, source.offset_minutes,
                        source.mapping_evidence.clone(), now)?;
                    self.pending_activity_cash = None;
                    if refreshed.raw_sha256 != source.raw_sha256 || refreshed.source_account != source.source_account
                        || refreshed.currency != source.currency || refreshed.amount != source.amount
                        || refreshed.settlement_date != source.settlement_date
                        || refreshed.possible_duplicate_events != source.possible_duplicate_events {
                        return Err("替代导入来源行已变化，请重新预览".into());
                    }
                }
            }
        }
        let import_sources = [&pending.preview.funding_source, &pending.preview.receipt_source];
        let sources = import_sources.map(|source| if source.is_some() {
            (ACTIVITY_CASH_SOURCE, "ibkr-activity-deposit-withdrawal-reversal-v1", ACTIVITY_CASH_SOURCE)
        } else { (self.source_tag, self.source_tag, self.source_tag) });
        if let Err(error) = crate::term_deposits::correct_settled_cash_with_sources(self.vault.database(),
            &pending.correction, &pending.command, sources) {
            return Err(err(error));
        }
        self.pending_term_settlement = None;
        let view = self.term_deposits(&account_id, now)?.into_iter()
            .find(|row| row.terms.id == pending.correction.deposit_id)
            .ok_or("已提交纠错但定存重读失败")?;
        Ok(TermSettlementCorrectionConfirmation { already_confirmed: false,
            view, snapshot: self.read(&account_id, now)? })
    }
    pub fn settle_term_deposit(
        &mut self,
        account: &str,
        settlement: &nanfeng_core::term_deposits::Settlement,
    ) -> Result<crate::term_deposits::DepositView, String> {
        self.financial_writable()?;
        let account = self.account(account)?;
        let context = self.context(&account);
        crate::term_deposits::settle(self.vault.database(), &context, settlement).map_err(err)
    }
    pub fn record_term_deposit_settlement(
        &mut self,
        account: &str,
        deposit_id: String,
        kind: nanfeng_core::term_deposits::SettlementKind,
        settled_ms: i64,
        interest: DecimalValue,
        tax: DecimalValue,
        penalty: DecimalValue,
        receipt_cash_root: String,
        evidence: String,
    ) -> Result<crate::term_deposits::DepositView, String> {
        self.financial_writable()?;
        if evidence.trim().is_empty() { return Err("请填写结清来源依据".into()); }
        let new_id = id()?;
        let settlement = nanfeng_core::term_deposits::Settlement {
            id: new_id.clone(), deposit_id, kind, settled_ms,
            interest, tax, penalty, receipt_cash_root,
            evidence: Evidence {
                source: "human-confirmed-term-deposit-settlement-v1".into(),
                natural_key: new_id, version: "1".into(), raw: evidence.into_bytes(),
            },
        };
        self.settle_term_deposit(account, &settlement)
    }
    pub fn revise_term_deposit_maturity(
        &mut self,
        account: &str,
        deposit_id: String,
        expected_revision: String,
        maturity_ms: i64,
        evidence: String,
        recorded_ms: i64,
    ) -> Result<crate::term_deposits::DepositView, String> {
        self.financial_writable()?;
        if evidence.trim().is_empty() { return Err("请填写修订来源依据".into()); }
        let account = self.account(account)?;
        let context = self.context(&account);
        let revision_id = id()?;
        let evidence = Evidence {
            source: "human-confirmed-term-deposit-maturity-revision-v1".into(),
            natural_key: revision_id.clone(), version: "1".into(), raw: evidence.into_bytes(),
        };
        crate::term_deposits::revise_maturity(self.vault.database(), &context, &deposit_id,
            &expected_revision, &revision_id, maturity_ms, recorded_ms, evidence).map_err(err)
    }
    pub fn revise_term_deposit_allocation(
        &mut self,
        account: &str,
        deposit_id: String,
        expected_revision: String,
        interest: DecimalValue,
        tax: DecimalValue,
        penalty: DecimalValue,
        evidence: String,
        recorded_ms: i64,
    ) -> Result<crate::term_deposits::DepositView, String> {
        self.financial_writable()?;
        if evidence.trim().is_empty() { return Err("请填写结清金额修订来源依据".into()); }
        let account = self.account(account)?;
        let context = self.context(&account);
        let revision_id = id()?;
        let evidence = Evidence {
            source: "human-confirmed-term-deposit-settlement-allocation-revision-v1".into(),
            natural_key: revision_id.clone(), version: "1".into(), raw: evidence.into_bytes(),
        };
        crate::term_deposits::revise_allocation(self.vault.database(), &context, &deposit_id,
            &expected_revision, &revision_id, interest, tax, penalty, recorded_ms, evidence).map_err(err)
    }
    pub fn liability_view(
        &mut self,
        account: &str,
        history: Option<nanfeng_core::liabilities::LiabilityHistory>,
        now: i64,
    ) -> Result<crate::liabilities::View, String> {
        let account = self.account(account)?;
        let context = self.context(&account);
        crate::liabilities::view(self.vault.database(), context, history, now).map_err(err)
    }
    pub fn recover_foundation(
        &mut self, query: crate::foundation_recovery::Query,
    ) -> Result<crate::foundation_recovery::Receipt, String> {
        use crate::foundation_recovery::{Query, Record, Receipt};
        let record = match &query {
            Query::Quote { id } => self.find_market_quote_snapshot(id)?
                .map(|snapshot| Record::Quote { snapshot: Box::new(snapshot) }),
            Query::Security { token, listing, revision, proof } =>
                self.recover_security_revision(token, listing, *revision, proof)?
                    .map(|(security, publication_fingerprint)| Record::Security { security, publication_fingerprint }),
            Query::Liability { id, account, history } => {
                let account = self.account(account)?;
                let context = self.context(&account);
                if *history {
                    if self.pending_liability_history.as_ref().is_some_and(|p| p.preview.token == *id) {
                        if self.pending_liability_history.as_ref().unwrap().preview.event.context != context {
                            return Err("负债恢复账户与原预览不一致".into());
                        }
                        self.pending_liability_history = None;
                    }
                    crate::liabilities::find_history(self.vault.database(), &self.owner, id).map_err(err)?
                        .map(|event| if event.context == context { Ok(Record::LiabilityHistory { event }) }
                            else { Err("负债历史回执账户不一致".to_string()) }).transpose()?
                } else {
                    if self.pending_liability.as_ref().is_some_and(|p| p.preview.token == *id) {
                        if self.pending_liability.as_ref().unwrap().preview.event.context != context {
                            return Err("负债恢复账户与原预览不一致".into());
                        }
                        self.pending_liability = None;
                    }
                    crate::liabilities::find(self.vault.database(), &self.owner, id).map_err(err)?
                        .map(|event| if event.context == context { Ok(Record::Liability { event }) }
                            else { Err("负债回执账户不一致".to_string()) }).transpose()?
                }
            }
        };
        // The native runtime upgrades this only while holding its request serialization lock.
        Ok(Receipt { query, owner: self.owner.clone(), terminal: false, record })
    }
    fn liability_projection_with_history(
        &mut self,
        context: &nanfeng_core::events::AccountContext,
        history: Option<nanfeng_core::liabilities::LiabilityHistory>,
        now: i64,
    ) -> Result<Option<nanfeng_core::liabilities::LiabilityProjection>, String> {
        let Some(history) = history else {
            return Ok(None);
        };
        let events = crate::liabilities::list(self.vault.database(), context).map_err(err)?;
        nanfeng_core::liabilities::project(
            &events,
            &nanfeng_core::liabilities::LiabilitySpec {
                context: context.clone(),
                history: Some(history),
                to: BusinessPoint {
                    effective_ms: now,
                    order: u32::MAX,
                    order_domain: "liability-current-read-v1".into(),
                },
                known_ms: now,
            },
        )
        .map(Some)
        .map_err(err)
    }
    pub fn preview_liability_history(
        &mut self,
        draft: LiabilityHistoryDraft,
        now: i64,
    ) -> Result<LiabilityHistoryPreview, String> {
        self.financial_writable()?;
        self.pending = None;
        self.pending_file_review = None;
        self.pending_liability = None;
        self.pending_liability_history = None;
        self.pending_liability_cash = None;
        self.pending_trade_cash = None;
        if draft.evidence.trim().is_empty()
            || draft.evidence.len() > 2048
            || draft.evidence.chars().any(char::is_control)
            || draft.effective_ms > now
            || draft.order == 0
        {
            return Err("请填写有效的单行零负债依据、历史时点和大于零的明确顺序".into());
        }
        let reason = draft.reason.as_deref().map(str::trim);
        if draft.target.as_ref().is_some_and(|_| {
            reason.is_none_or(str::is_empty)
                || reason
                    .is_some_and(|value| value.len() > 2048 || value.chars().any(char::is_control))
        }) || (draft.target.is_none() && reason.is_some())
        {
            return Err("修订零负债历史必须提供 1–2048 字节单行理由；首次声明不能伪装修订".into());
        }
        let account = self.account(&draft.account)?;
        let context = self.context(&account);
        let history_events =
            crate::liabilities::list_history(self.vault.database(), &context).map_err(err)?;
        let liability_events =
            crate::liabilities::list(self.vault.database(), &context).map_err(err)?;
        let basis = nanfeng_core::research::fingerprint(&(&liability_events, &history_events));
        let before_history =
            nanfeng_core::liabilities::resolve_history(&history_events, &context, now)
                .map_err(err)?;
        let token = id()?;
        let history = nanfeng_core::liabilities::LiabilityHistory {
            flat_at: BusinessPoint {
                effective_ms: draft.effective_ms,
                order: draft.order,
                order_domain: "identity-liability-history".into(),
            },
            recorded_ms: now,
            evidence: nanfeng_core::events::Evidence {
                source: self.source_tag.into(),
                natural_key: format!("{token}-zero-history"),
                version: "v1".into(),
                raw: draft.evidence.trim().as_bytes().to_vec(),
            },
        };
        let action = match draft.target {
            Some(target) => nanfeng_core::liabilities::LiabilityHistoryAction::Revise {
                target,
                history,
                reason: reason.expect("validated revision reason").into(),
            },
            None => nanfeng_core::liabilities::LiabilityHistoryAction::Declare { history },
        };
        let event = nanfeng_core::liabilities::LiabilityHistoryEvent {
            id: token.clone(),
            context: context.clone(),
            evidence: nanfeng_core::events::Evidence {
                source: self.source_tag.into(),
                natural_key: token.clone(),
                version: "v1".into(),
                raw: reason.unwrap_or(draft.evidence.trim()).as_bytes().to_vec(),
            },
            action,
            recorded_ms: now,
        };
        let mut candidate = history_events;
        candidate.push(event.clone());
        let after_history =
            nanfeng_core::liabilities::resolve_history(&candidate, &context, now).map_err(err)?;
        let before_projection =
            self.liability_projection_with_history(&context, before_history.clone(), now)?;
        let after_projection =
            self.liability_projection_with_history(&context, after_history.clone(), now)?;
        let preview = LiabilityHistoryPreview {
            token,
            event,
            before_history,
            after_history,
            before_projection,
            after_projection,
        };
        self.pending_liability_history = Some(PendingLiabilityHistory {
            preview: preview.clone(),
            basis,
        });
        Ok(preview)
    }
    pub fn preview_liability_history_withdraw(
        &mut self,
        draft: LiabilityHistoryWithdrawDraft,
        now: i64,
    ) -> Result<LiabilityHistoryPreview, String> {
        self.financial_writable()?;
        self.pending = None;
        self.pending_file_review = None;
        self.pending_liability = None;
        self.pending_liability_history = None;
        self.pending_liability_cash = None;
        self.pending_trade_cash = None;
        if draft.reason.trim().is_empty()
            || draft.reason.len() > 2048
            || draft.reason.chars().any(char::is_control)
        {
            return Err("撤回零负债历史必须提供 1–2048 字节单行理由".into());
        }
        let account = self.account(&draft.account)?;
        let context = self.context(&account);
        let history_events =
            crate::liabilities::list_history(self.vault.database(), &context).map_err(err)?;
        let liability_events =
            crate::liabilities::list(self.vault.database(), &context).map_err(err)?;
        let basis = nanfeng_core::research::fingerprint(&(&liability_events, &history_events));
        let before_history =
            nanfeng_core::liabilities::resolve_history(&history_events, &context, now)
                .map_err(err)?;
        let token = id()?;
        let reason = draft.reason.trim().to_string();
        let event = nanfeng_core::liabilities::LiabilityHistoryEvent {
            id: token.clone(),
            context: context.clone(),
            evidence: nanfeng_core::events::Evidence {
                source: self.source_tag.into(),
                natural_key: token.clone(),
                version: "v1".into(),
                raw: reason.as_bytes().to_vec(),
            },
            action: nanfeng_core::liabilities::LiabilityHistoryAction::Withdraw {
                target: draft.target,
                reason,
            },
            recorded_ms: now,
        };
        let mut candidate = history_events;
        candidate.push(event.clone());
        let after_history =
            nanfeng_core::liabilities::resolve_history(&candidate, &context, now).map_err(err)?;
        let before_projection =
            self.liability_projection_with_history(&context, before_history.clone(), now)?;
        let preview = LiabilityHistoryPreview {
            token,
            event,
            before_history,
            after_history,
            before_projection,
            after_projection: None,
        };
        self.pending_liability_history = Some(PendingLiabilityHistory {
            preview: preview.clone(),
            basis,
        });
        Ok(preview)
    }
    pub fn cancel_liability_history(&mut self, token: &str) -> Result<(), String> {
        self.financial_writable()?;
        if self
            .pending_liability_history
            .as_ref()
            .is_some_and(|pending| pending.preview.token == token)
        {
            self.pending_liability_history = None;
        }
        Ok(())
    }
    pub fn confirm_liability_history(
        &mut self,
        token: &str,
        now: i64,
    ) -> Result<LiabilityHistoryConfirmation, String> {
        self.financial_writable()?;
        if let Some(event) =
            crate::liabilities::find_history(self.vault.database(), &self.owner, token)
                .map_err(err)?
        {
            return Ok(LiabilityHistoryConfirmation {
                already_confirmed: true,
                view: crate::liabilities::view(self.vault.database(), event.context, None, now)
                    .map_err(err)?,
            });
        }
        if !self
            .pending_liability_history
            .as_ref()
            .is_some_and(|pending| pending.preview.token == token)
        {
            return Err("零负债历史预览已取消或过期，请重新预览".into());
        }
        let pending = self
            .pending_liability_history
            .take()
            .ok_or("零负债历史预览已取消或过期，请重新预览")?;
        let context = &pending.preview.event.context;
        let liabilities = crate::liabilities::list(self.vault.database(), context).map_err(err)?;
        let histories =
            crate::liabilities::list_history(self.vault.database(), context).map_err(err)?;
        if nanfeng_core::research::fingerprint(&(&liabilities, &histories)) != pending.basis {
            self.pending_liability_history = Some(pending);
            return Err("负债事实或零负债历史已变化，请重新预览后确认".into());
        }
        if let Err(error) =
            crate::liabilities::save_history(self.vault.database(), &pending.preview.event)
        {
            self.pending_liability_history = Some(pending);
            return Err(err(error));
        }
        Ok(LiabilityHistoryConfirmation {
            already_confirmed: false,
            view: crate::liabilities::view(
                self.vault.database(),
                pending.preview.event.context,
                None,
                now,
            )
            .map_err(err)?,
        })
    }
    fn liability_cash_basis(
        &mut self,
        context: &nanfeng_core::events::AccountContext,
    ) -> Result<String, String> {
        let liabilities = crate::liabilities::list(self.vault.database(), context).map_err(err)?;
        let histories =
            crate::liabilities::list_history(self.vault.database(), context).map_err(err)?;
        let cash = crate::events::read_journal(self.vault.database(), context).map_err(err)?;
        let bindings =
            crate::liability_cash_bindings::list(self.vault.database(), context).map_err(err)?;
        Ok(nanfeng_core::research::fingerprint(&(
            liabilities,
            histories,
            cash.records(),
            bindings,
        )))
    }
    pub fn liability_cash_view(
        &mut self,
        account: &str,
        now: i64,
    ) -> Result<crate::liability_cash_bindings::View, String> {
        let account = self.account(account)?;
        let context = self.context(&account);
        crate::liability_cash_bindings::view(self.vault.database(), &context, now).map_err(err)
    }
    pub fn preview_liability_cash_pair(
        &mut self,
        draft: LiabilityCashPairDraft,
        now: i64,
    ) -> Result<LiabilityCashPreview, String> {
        self.financial_writable()?;
        self.pending = None;
        self.pending_file_review = None;
        self.pending_liability = None;
        self.pending_liability_history = None;
        self.pending_liability_cash = None;
        self.pending_trade_cash = None;
        if draft.evidence.trim().is_empty()
            || draft.evidence.len() > 2048
            || draft.evidence.chars().any(char::is_control)
        {
            return Err("负债现金配对必须提供 1–2048 字节单行依据".into());
        }
        let account = self.account(&draft.account)?;
        let context = self.context(&account);
        let existing =
            crate::liability_cash_bindings::list(self.vault.database(), &context).map_err(err)?;
        let before = crate::liability_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &existing,
            now,
        )
        .map_err(err)?;
        let basis = self.liability_cash_basis(&context)?;
        let token = id()?;
        let event = nanfeng_core::liability_cash_reconciliation::BindingEvent {
            id: token.clone(),
            context: context.clone(),
            evidence: nanfeng_core::events::Evidence {
                source: self.source_tag.into(),
                natural_key: token.clone(),
                version: "v1".into(),
                raw: draft.evidence.trim().as_bytes().to_vec(),
            },
            action: nanfeng_core::liability_cash_reconciliation::BindingAction::Pair {
                liability_event: draft.liability_event,
                cash_root: draft.cash_root,
            },
            recorded_ms: now,
        };
        let mut candidate = existing;
        candidate.push(event.clone());
        let after = crate::liability_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &candidate,
            now,
        )
        .map_err(err)?;
        let preview = LiabilityCashPreview {
            token,
            event,
            before,
            after,
        };
        self.pending_liability_cash = Some(PendingLiabilityCash {
            preview: preview.clone(),
            basis,
        });
        Ok(preview)
    }
    pub fn preview_liability_cash_revoke(
        &mut self,
        draft: LiabilityCashRevokeDraft,
        now: i64,
    ) -> Result<LiabilityCashPreview, String> {
        self.financial_writable()?;
        self.pending = None;
        self.pending_file_review = None;
        self.pending_liability = None;
        self.pending_liability_history = None;
        self.pending_liability_cash = None;
        self.pending_trade_cash = None;
        if draft.reason.trim().is_empty()
            || draft.reason.len() > 2048
            || draft.reason.chars().any(char::is_control)
        {
            return Err("撤回负债现金配对必须提供 1–2048 字节单行理由".into());
        }
        let account = self.account(&draft.account)?;
        let context = self.context(&account);
        let existing =
            crate::liability_cash_bindings::list(self.vault.database(), &context).map_err(err)?;
        let before = crate::liability_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &existing,
            now,
        )
        .map_err(err)?;
        let basis = self.liability_cash_basis(&context)?;
        let token = id()?;
        let reason = draft.reason.trim().to_string();
        let event = nanfeng_core::liability_cash_reconciliation::BindingEvent {
            id: token.clone(),
            context: context.clone(),
            evidence: nanfeng_core::events::Evidence {
                source: self.source_tag.into(),
                natural_key: token.clone(),
                version: "v1".into(),
                raw: reason.as_bytes().to_vec(),
            },
            action: nanfeng_core::liability_cash_reconciliation::BindingAction::Revoke {
                target: draft.target,
                reason,
            },
            recorded_ms: now,
        };
        let mut candidate = existing;
        candidate.push(event.clone());
        let after = crate::liability_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &candidate,
            now,
        )
        .map_err(err)?;
        let preview = LiabilityCashPreview {
            token,
            event,
            before,
            after,
        };
        self.pending_liability_cash = Some(PendingLiabilityCash {
            preview: preview.clone(),
            basis,
        });
        Ok(preview)
    }
    pub fn cancel_liability_cash(&mut self, token: &str) -> Result<(), String> {
        self.financial_writable()?;
        if self
            .pending_liability_cash
            .as_ref()
            .is_some_and(|pending| pending.preview.token == token)
        {
            self.pending_liability_cash = None;
        }
        Ok(())
    }
    pub fn confirm_liability_cash(
        &mut self,
        token: &str,
        now: i64,
    ) -> Result<LiabilityCashConfirmation, String> {
        self.financial_writable()?;
        if let Some(event) =
            crate::liability_cash_bindings::find(self.vault.database(), &self.owner, token)
                .map_err(err)?
        {
            return Ok(LiabilityCashConfirmation {
                already_confirmed: true,
                view: crate::liability_cash_bindings::view(
                    self.vault.database(),
                    &event.context,
                    now,
                )
                .map_err(err)?,
            });
        }
        if !self
            .pending_liability_cash
            .as_ref()
            .is_some_and(|pending| pending.preview.token == token)
        {
            return Err("负债现金配对预览已取消或过期，请重新预览".into());
        }
        let pending = self
            .pending_liability_cash
            .take()
            .ok_or("负债现金配对预览已取消或过期，请重新预览")?;
        let current_basis = self.liability_cash_basis(&pending.preview.event.context)?;
        if current_basis != pending.basis {
            self.pending_liability_cash = Some(pending);
            return Err("负债、历史、现金或配对事实已变化，请重新预览后确认".into());
        }
        if let Err(error) =
            crate::liability_cash_bindings::save(self.vault.database(), &pending.preview.event)
        {
            self.pending_liability_cash = Some(pending);
            return Err(err(error));
        }
        Ok(LiabilityCashConfirmation {
            already_confirmed: false,
            view: crate::liability_cash_bindings::view(
                self.vault.database(),
                &pending.preview.event.context,
                now,
            )
            .map_err(err)?,
        })
    }
    fn trade_cash_basis(
        &mut self,
        context: &nanfeng_core::events::AccountContext,
    ) -> Result<String, String> {
        let trades =
            crate::trade_executions::list(self.vault.database(), &context.owner, &context.account)
                .map_err(err)?;
        let cash = crate::events::read_journal(self.vault.database(), context).map_err(err)?;
        let bindings =
            crate::trade_cash_bindings::list(self.vault.database(), context).map_err(err)?;
        let fx = crate::fx_reporting::current_inputs(self.vault.database(), &context.owner)
            .map_err(err)?;
        Ok(nanfeng_core::research::fingerprint(&(
            trades,
            cash.records(),
            bindings,
            fx,
        )))
    }
    pub fn trade_cash_view(
        &mut self,
        account: &str,
        now: i64,
    ) -> Result<crate::trade_cash_bindings::View, String> {
        let account = self.account(account)?;
        let context = self.context(&account);
        crate::trade_cash_bindings::view(self.vault.database(), &context, now).map_err(err)
    }
    pub fn preview_trade_cash_pair(
        &mut self,
        draft: TradeCashPairDraft,
        now: i64,
    ) -> Result<TradeCashPreview, String> {
        self.financial_writable()?;
        self.discard_review_previews();
        if draft.evidence.trim().is_empty()
            || draft.evidence.len() > 2048
            || draft.evidence.chars().any(char::is_control)
        {
            return Err("成交现金配对必须提供 1–2048 字节单行依据".into());
        }
        let account = self.account(&draft.account)?;
        let context = self.context(&account);
        let existing =
            crate::trade_cash_bindings::list(self.vault.database(), &context).map_err(err)?;
        let before = crate::trade_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &existing,
            now,
        )
        .map_err(err)?;
        let basis = self.trade_cash_basis(&context)?;
        let token = id()?;
        let event = nanfeng_core::trade_cash_reconciliation::BindingEvent {
            id: token.clone(),
            context: context.clone(),
            evidence: nanfeng_core::events::Evidence {
                source: self.source_tag.into(),
                natural_key: token.clone(),
                version: "v1".into(),
                raw: draft.evidence.trim().as_bytes().to_vec(),
            },
            action: nanfeng_core::trade_cash_reconciliation::BindingAction::Pair {
                trade_event: draft.trade_event,
                cash_root: draft.cash_root,
            },
            recorded_ms: now,
        };
        let mut candidate = existing;
        candidate.push(event.clone());
        let after = crate::trade_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &candidate,
            now,
        )
        .map_err(err)?;
        if after.items.iter().any(|item| {
            item.binding_event.as_deref() == Some(event.id.as_str())
                && item.status
                    == nanfeng_core::trade_cash_reconciliation::Status::FxSelectionRequired
        }) {
            return Err("跨币成交必须选择已确认 FX 路径与时效后再预览".into());
        }
        let preview = TradeCashPreview {
            token,
            event,
            before,
            after,
        };
        self.pending_trade_cash = Some(PendingTradeCash {
            preview: preview.clone(),
            basis,
        });
        Ok(preview)
    }
    pub fn preview_trade_cash_fx_pair(
        &mut self,
        draft: TradeCashFxPairDraft,
        now: i64,
    ) -> Result<TradeCashPreview, String> {
        self.financial_writable()?;
        self.discard_review_previews();
        if draft.evidence.trim().is_empty()
            || draft.evidence.len() > 2048
            || draft.evidence.chars().any(char::is_control)
        {
            return Err("跨币成交现金配对必须提供 1–2048 字节单行依据".into());
        }
        let account = self.account(&draft.account)?;
        let context = self.context(&account);
        let existing =
            crate::trade_cash_bindings::list(self.vault.database(), &context).map_err(err)?;
        let before = crate::trade_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &existing,
            now,
        )
        .map_err(err)?;
        let basis = self.trade_cash_basis(&context)?;
        let token = id()?;
        let event = nanfeng_core::trade_cash_reconciliation::BindingEvent {
            id: token.clone(),
            context: context.clone(),
            evidence: nanfeng_core::events::Evidence {
                source: self.source_tag.into(),
                natural_key: token.clone(),
                version: "v2-fx".into(),
                raw: draft.evidence.trim().as_bytes().to_vec(),
            },
            action: nanfeng_core::trade_cash_reconciliation::BindingAction::PairFx {
                trade_event: draft.trade_event,
                cash_root: draft.cash_root,
                max_age_ms: draft.max_age_ms,
                currency_path: draft.currency_path,
            },
            recorded_ms: now,
        };
        let mut candidate = existing;
        candidate.push(event.clone());
        let after = crate::trade_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &candidate,
            now,
        )
        .map_err(err)?;
        let target = after
            .items
            .iter()
            .find(|item| item.binding_event.as_deref() == Some(event.id.as_str()))
            .ok_or("跨币成交不在当前已交收范围内")?;
        if target.expected_cash.is_none()
            || target.status == nanfeng_core::trade_cash_reconciliation::Status::FxUnavailable
        {
            return Err(format!(
                "跨币成交 FX 证据不可用：{}",
                target.fx_issue.as_deref().unwrap_or("unknown")
            ));
        }
        let preview = TradeCashPreview {
            token,
            event,
            before,
            after,
        };
        self.pending_trade_cash = Some(PendingTradeCash {
            preview: preview.clone(),
            basis,
        });
        Ok(preview)
    }
    pub fn preview_trade_cash_revoke(
        &mut self,
        draft: TradeCashRevokeDraft,
        now: i64,
    ) -> Result<TradeCashPreview, String> {
        self.financial_writable()?;
        self.discard_review_previews();
        if draft.reason.trim().is_empty()
            || draft.reason.len() > 2048
            || draft.reason.chars().any(char::is_control)
        {
            return Err("撤回成交现金配对必须提供 1–2048 字节单行理由".into());
        }
        let account = self.account(&draft.account)?;
        let context = self.context(&account);
        let existing =
            crate::trade_cash_bindings::list(self.vault.database(), &context).map_err(err)?;
        let before = crate::trade_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &existing,
            now,
        )
        .map_err(err)?;
        let basis = self.trade_cash_basis(&context)?;
        let token = id()?;
        let reason = draft.reason.trim().to_string();
        let event = nanfeng_core::trade_cash_reconciliation::BindingEvent {
            id: token.clone(),
            context: context.clone(),
            evidence: nanfeng_core::events::Evidence {
                source: self.source_tag.into(),
                natural_key: token.clone(),
                version: "v1".into(),
                raw: reason.as_bytes().to_vec(),
            },
            action: nanfeng_core::trade_cash_reconciliation::BindingAction::Revoke {
                target: draft.target,
                reason,
            },
            recorded_ms: now,
        };
        let mut candidate = existing;
        candidate.push(event.clone());
        let after = crate::trade_cash_bindings::report_with_bindings(
            self.vault.database(),
            &context,
            &candidate,
            now,
        )
        .map_err(err)?;
        let preview = TradeCashPreview {
            token,
            event,
            before,
            after,
        };
        self.pending_trade_cash = Some(PendingTradeCash {
            preview: preview.clone(),
            basis,
        });
        Ok(preview)
    }
    pub fn cancel_trade_cash(&mut self, token: &str) -> Result<(), String> {
        self.financial_writable()?;
        if self
            .pending_trade_cash
            .as_ref()
            .is_some_and(|pending| pending.preview.token == token)
        {
            self.pending_trade_cash = None;
        }
        Ok(())
    }
    pub fn confirm_trade_cash(
        &mut self,
        token: &str,
        now: i64,
    ) -> Result<TradeCashConfirmation, String> {
        self.financial_writable()?;
        if let Some(event) =
            crate::trade_cash_bindings::find(self.vault.database(), &self.owner, token)
                .map_err(err)?
        {
            return Ok(TradeCashConfirmation {
                already_confirmed: true,
                view: crate::trade_cash_bindings::view(self.vault.database(), &event.context, now)
                    .map_err(err)?,
            });
        }
        if !self
            .pending_trade_cash
            .as_ref()
            .is_some_and(|pending| pending.preview.token == token)
        {
            return Err("成交现金配对预览已取消或过期，请重新预览".into());
        }
        let pending = self
            .pending_trade_cash
            .take()
            .ok_or("成交现金配对预览已取消或过期，请重新预览")?;
        let current_basis = self.trade_cash_basis(&pending.preview.event.context)?;
        if current_basis != pending.basis {
            self.pending_trade_cash = Some(pending);
            return Err("成交、现金或配对事实已变化，请重新预览后确认".into());
        }
        if let Err(error) =
            crate::trade_cash_bindings::save(self.vault.database(), &pending.preview.event)
        {
            self.pending_trade_cash = Some(pending);
            return Err(err(error));
        }
        Ok(TradeCashConfirmation {
            already_confirmed: false,
            view: crate::trade_cash_bindings::view(
                self.vault.database(),
                &pending.preview.event.context,
                now,
            )
            .map_err(err)?,
        })
    }
    pub fn preview_liability(
        &mut self,
        draft: LiabilityDraft,
        now: i64,
    ) -> Result<LiabilityPreview, String> {
        self.financial_writable()?;
        self.pending = None;
        self.pending_file_review = None;
        self.pending_liability = None;
        self.pending_liability_history = None;
        self.pending_liability_cash = None;
        self.pending_trade_cash = None;
        if draft.evidence.trim().is_empty()
            || draft.evidence.len() > 2048
            || draft.evidence.chars().any(char::is_control)
        {
            return Err("请填写 1–2048 字节的单行负债来源依据".into());
        }
        let account = self.account(&draft.account)?;
        let context = self.context(&account);
        let history = self.selected_liability_history(&context, draft.history, now)?;
        if draft.effective_ms <= history.flat_at.effective_ms
            || draft.effective_ms > now
            || draft.order == 0
        {
            return Err("负债业务时点须晚于零负债起点且不晚于当前时间，顺序须大于零".into());
        }
        let existing = crate::liabilities::list(self.vault.database(), &context).map_err(err)?;
        let history_events =
            crate::liabilities::list_history(self.vault.database(), &context).map_err(err)?;
        let basis = nanfeng_core::research::fingerprint(&(&existing, &history_events));
        let before = nanfeng_core::liabilities::project(
            &existing,
            &nanfeng_core::liabilities::LiabilitySpec {
                context: context.clone(),
                history: Some(history.clone()),
                to: BusinessPoint {
                    effective_ms: now,
                    order: u32::MAX,
                    order_domain: "liability-current-read-v1".into(),
                },
                known_ms: now,
            },
        )
        .map_err(err)?;
        let token = id()?;
        let event = nanfeng_core::liabilities::LiabilityEvent {
            id: token.clone(),
            context: context.clone(),
            evidence: Evidence {
                source: self.source_tag.into(),
                natural_key: token.clone(),
                version: "v1".into(),
                raw: draft.evidence.trim().as_bytes().to_vec(),
            },
            action: nanfeng_core::liabilities::LiabilityAction::Record {
                fact: nanfeng_core::liabilities::LiabilityFact {
                    kind: draft.kind,
                    amount: draft.amount,
                    at: BusinessPoint {
                        effective_ms: draft.effective_ms,
                        order: draft.order,
                        order_domain: "identity-liability-sequence".into(),
                    },
                },
            },
            recorded_ms: now,
        };
        let mut candidate = existing;
        candidate.push(event.clone());
        let after = nanfeng_core::liabilities::project(
            &candidate,
            &nanfeng_core::liabilities::LiabilitySpec {
                context,
                history: Some(history.clone()),
                to: BusinessPoint {
                    effective_ms: now,
                    order: u32::MAX,
                    order_domain: "liability-current-read-v1".into(),
                },
                known_ms: now,
            },
        )
        .map_err(err)?;
        let preview = LiabilityPreview {
            token,
            event,
            before,
            after,
        };
        self.pending_liability = Some(PendingLiability {
            preview: preview.clone(),
            history,
            basis,
        });
        Ok(preview)
    }
    pub fn cancel_liability(&mut self, token: &str) -> Result<(), String> {
        self.financial_writable()?;
        if self
            .pending_liability
            .as_ref()
            .is_some_and(|pending| pending.preview.token == token)
        {
            self.pending_liability = None;
        }
        Ok(())
    }
    pub fn preview_liability_reverse(
        &mut self,
        draft: LiabilityReverseDraft,
        now: i64,
    ) -> Result<LiabilityPreview, String> {
        self.financial_writable()?;
        self.pending = None;
        self.pending_file_review = None;
        self.pending_liability = None;
        self.pending_liability_history = None;
        self.pending_liability_cash = None;
        self.pending_trade_cash = None;
        if draft.reason.trim().is_empty()
            || draft.reason.len() > 2048
            || draft.reason.chars().any(char::is_control)
        {
            return Err("请填写 1–2048 字节的单行负债冲销理由".into());
        }
        let account = self.account(&draft.account)?;
        let context = self.context(&account);
        let history = self.selected_liability_history(&context, draft.history, now)?;
        let existing = crate::liabilities::list(self.vault.database(), &context).map_err(err)?;
        let history_events =
            crate::liabilities::list_history(self.vault.database(), &context).map_err(err)?;
        let basis = nanfeng_core::research::fingerprint(&(&existing, &history_events));
        let spec = nanfeng_core::liabilities::LiabilitySpec {
            context: context.clone(),
            history: Some(history.clone()),
            to: BusinessPoint {
                effective_ms: now,
                order: u32::MAX,
                order_domain: "liability-current-read-v1".into(),
            },
            known_ms: now,
        };
        let before = nanfeng_core::liabilities::project(&existing, &spec).map_err(err)?;
        let token = id()?;
        let reason = draft.reason.trim().to_string();
        let event = nanfeng_core::liabilities::LiabilityEvent {
            id: token.clone(),
            context,
            evidence: Evidence {
                source: self.source_tag.into(),
                natural_key: token.clone(),
                version: "v1".into(),
                raw: reason.as_bytes().to_vec(),
            },
            action: nanfeng_core::liabilities::LiabilityAction::Reverse {
                target: draft.target,
                reason,
            },
            recorded_ms: now,
        };
        let mut candidate = existing;
        candidate.push(event.clone());
        let after = nanfeng_core::liabilities::project(&candidate, &spec).map_err(err)?;
        let preview = LiabilityPreview {
            token,
            event,
            before,
            after,
        };
        self.pending_liability = Some(PendingLiability {
            preview: preview.clone(),
            history,
            basis,
        });
        Ok(preview)
    }
    pub fn confirm_liability(
        &mut self,
        token: &str,
        now: i64,
    ) -> Result<LiabilityConfirmation, String> {
        self.financial_writable()?;
        if let Some(event) =
            crate::liabilities::find(self.vault.database(), &self.owner, token).map_err(err)?
        {
            return Ok(LiabilityConfirmation {
                already_confirmed: true,
                view: crate::liabilities::view(self.vault.database(), event.context, None, now)
                    .map_err(err)?,
            });
        }
        if !self
            .pending_liability
            .as_ref()
            .is_some_and(|pending| pending.preview.token == token)
        {
            return Err("负债预览已取消或过期，请重新预览".into());
        }
        let pending = self
            .pending_liability
            .take()
            .ok_or("负债预览已取消或过期，请重新预览")?;
        let current =
            crate::liabilities::list(self.vault.database(), &pending.preview.event.context)
                .map_err(err)?;
        let current_history =
            crate::liabilities::list_history(self.vault.database(), &pending.preview.event.context)
                .map_err(err)?;
        if nanfeng_core::research::fingerprint(&(&current, &current_history)) != pending.basis {
            self.pending_liability = Some(pending);
            return Err("负债事实已变化，请重新预览后确认".into());
        }
        if let Err(error) = crate::liabilities::save(self.vault.database(), &pending.preview.event)
        {
            self.pending_liability = Some(pending);
            return Err(err(error));
        }
        Ok(LiabilityConfirmation {
            already_confirmed: false,
            view: crate::liabilities::view(
                self.vault.database(),
                pending.preview.event.context,
                Some(pending.history),
                now,
            )
            .map_err(err)?,
        })
    }
    pub fn read_at(&mut self, account: &str, now: i64, known: i64) -> Result<Snapshot, String> {
        let a = self.account(account)?;
        let (j, t) = self.source(account)?;
        let mut result = self.snapshot_known(a, j, t, now, known)?;
        result.trade_sources = self.vault.database().read(|cn| cn.prepare("SELECT s.token,s.evidence FROM engineering_trade_sources s JOIN trade_executions t ON s.token=t.id WHERE t.owner=?1 AND t.account=?2")?
            .query_map(params![self.owner,account], |r| Ok((r.get(0)?,r.get(1)?)))?.collect()).map_err(err)?;
        result.securities = self.securities()?;
        for t in &result.trades {
            if crate::financial_files::is_file_trade_source(&t.source) {
                let (proof, location) = crate::financial_files::FileReader { db: self.vault.database(), owner: &self.owner }.validated_import_source(t)?;
                result
                    .trade_sources
                    .insert(t.id.clone(), proof);
                result.trade_source_locations.insert(t.id.clone(), location);
            }
        }
        result
            .trade_sources
            .retain(|id, _| result.trades.iter().any(|t| &t.id == id));
        if result.trade_sources.len() != result.trades.len() {
            return Err("交易来源记录缺失，请保留工程库并检查".into());
        }
        Ok(result)
    }
    pub(crate) fn basis(&mut self, account: &str) -> Result<String, String> {
        let (j, t) = self.source(account)?;
        Ok(format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&(j.records(), t)).map_err(err)?)
        ))
    }
    pub fn preview(&mut self, input: Input, now: i64) -> Result<Preview, String> {
        self.preview_mapped(input, now, None, None)
    }
    pub fn preview_mapped(
        &mut self,
        input: Input,
        now: i64,
        currency: Option<String>,
        listing: Option<String>,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        self.pending = None;
        self.pending_liability = None;
        self.pending_liability_history = None;
        self.pending_liability_cash = None;
        self.pending_trade_cash = None;
        let token = id()?;
        let evidence = match &input {
            Input::Account { evidence, .. }
            | Input::Cash { evidence, .. }
            | Input::ReverseCash { evidence, .. }
            | Input::ReverseActivityCash { evidence, .. }
            | Input::ReverseTrade { evidence, .. }
            | Input::Trade { evidence, .. } => evidence,
        };
        if evidence.trim().is_empty()
            || evidence.len() > 2048
            || evidence.chars().any(char::is_control)
        {
            return Err("请填写 1–2048 字节的单行来源依据".into());
        }
        let (a, mut journal, mut trades, basis) = match &input {
            Input::Account {
                label,
                opening,
                opening_ms,
                evidence,
            } => {
                if label.trim().is_empty()
                    || label.len() > 120
                    || label.chars().any(char::is_control)
                    || *opening_ms < 1
                    || *opening_ms >= now
                {
                    return Err("账户名称或期初时间无效；期初须早于当前时间".into());
                }
                let a = AccountInfo {
                    id: token.clone(),
                    currency: currency.clone().unwrap_or("USD".into()),
                    label: label.trim().into(),
                    opening: *opening,
                    opening_ms: *opening_ms,
                    evidence: evidence.clone(),
                };
                if ![
                    "USD", "HKD", "CNY", "EUR", "JPY", "GBP", "CAD", "AUD", "SGD",
                ]
                .contains(&a.currency.as_str())
                {
                    return Err("不支持的账户币种".into());
                }
                let j = Journal::new(self.context(&a)).map_err(err)?;
                (a, j, vec![], String::new())
            }
            Input::Cash { account, .. }
            | Input::ReverseCash { account, .. }
            | Input::ReverseActivityCash { account, .. }
            | Input::ReverseTrade { account, .. }
            | Input::Trade { account, .. } => {
                let a = self.account(account)?;
                let b = self.basis(account)?;
                let (j, t) = self.source(account)?;
                (a, j, t, b)
            }
        };
        let mut cash = None;
        let mut trade = None;
        match &input {
            Input::Cash {
                amount,
                effective_ms,
                order,
                ..
            } => {
                if *effective_ms <= a.opening_ms || *effective_ms > now {
                    return Err("事件时间须晚于期初且不晚于当前时间".into());
                }
                let event = NewEvent {
                    id: token.clone(),
                    evidence: Evidence {
                        source: self.source_tag.into(),
                        natural_key: token.clone(),
                        version: "v1".into(),
                        raw: evidence.as_bytes().to_vec(),
                    },
                    action: Action::Record {
                        fact: CashFact {
                            amount: *amount,
                            currency: a.currency.clone(),
                            effective_ms: *effective_ms,
                            order: *order,
                            order_domain: self.source_tag.into(),
                        },
                    },
                };
                let command = Command {
                    context: self.context(&a),
                    id: token.clone(),
                    events: vec![event.clone()],
                };
                command.validate().map_err(err)?;
                journal
                    .push(
                        event,
                        journal.records().last().map_or(1, |r| r.seq + 1),
                        now,
                    )
                    .map_err(err)?;
                cash = Some(command);
            }
            Input::ReverseCash {
                target, evidence, ..
            } => {
                // Only the existing cash owner decides whether the exact target is current.
                // Restrict this UI adapter to our manual records, never trade settlement or imports.
                let original = journal
                    .records()
                    .iter()
                    .find(|r| &r.event.id == target)
                    .ok_or("目标现金记录不属于当前账户")?;
                if !manual_cash_record(original, self.source_tag) {
                    return Err(
                        "仅支持冲正本入口的人工现金记录；期初、交易和导入须由各自所有者处理".into(),
                    );
                }
                let event = NewEvent {
                    id: token.clone(),
                    evidence: Evidence {
                        source: self.source_tag.into(),
                        natural_key: token.clone(),
                        version: "1".into(),
                        raw: evidence.as_bytes().to_vec(),
                    },
                    action: Action::Reverse {
                        target: target.clone(),
                        reason: evidence.clone(),
                    },
                };
                let command = Command {
                    context: self.context(&a),
                    id: token.clone(),
                    events: vec![event.clone()],
                };
                command.validate().map_err(err)?;
                journal
                    .push(
                        event,
                        journal.records().last().map_or(1, |r| r.seq + 1),
                        now,
                    )
                    .map_err(err)?;
                cash = Some(command);
            }
            Input::ReverseActivityCash { file_id, source_line, target, evidence, .. } => {
                let receipt = self.activity_cash_import_receipt(file_id, *source_line)?
                    .ok_or("指定归档行没有已确认的现金事件")?;
                if receipt.event_id != *target || receipt.account != a.id || receipt.reversed {
                    return Err("归档行、原现金事件或账户不匹配，或该事件已经冲销".into());
                }
                if !journal.active_at(journal.records().last().map_or(0, |event| event.seq))
                    .map_err(err)?.iter().any(|event| event.event.id == *target) {
                    return Err("原现金事件已不再有效，不能重复冲销".into());
                }
                let event = NewEvent {
                    id: token.clone(),
                    evidence: crate::financial_files::activity_cash_reversal_evidence(target, evidence),
                    action: Action::Reverse { target:target.clone(), reason:evidence.clone() },
                };
                let command = Command { context:self.context(&a), id:token.clone(), events:vec![event.clone()] };
                command.validate().map_err(err)?;
                journal.push(event, journal.records().last().map_or(1, |r| r.seq + 1), now).map_err(err)?;
                cash = Some(command);
            }
            Input::ReverseTrade { target, .. } => {
                let original = nanfeng_core::trade_executions::active_at(&trades, now, now)
                    .map_err(err)?
                    .into_iter()
                    .find(|t| &t.id == target && manual_trade(t, self.source_tag))
                    .ok_or("目标不是当前账户可冲销的人工成交，可能已冲销或来源不支持")?;
                let mut reversal = original.clone();
                reversal.id = token.clone();
                reversal.dedup_id = token.clone();
                reversal.recorded_ms = now;
                reversal.reverses = Some(target.clone());
                reversal.validate().map_err(err)?;
                trades.push(reversal.clone());
                trade = Some(reversal);
            }
            Input::Trade {
                side,
                quantity,
                price,
                fee,
                tax,
                trade_ms,
                settlement_ms,
                ..
            } => {
                if *trade_ms <= a.opening_ms || *trade_ms > now {
                    return Err("交易时间须晚于期初且不晚于当前时间".into());
                }
                let selected = self
                    .securities()?
                    .into_iter()
                    .find(|v| v.listing == listing.as_deref().unwrap_or(LISTING))
                    .ok_or("请选择已确认的证券映射")?;
                if selected.currency != a.currency {
                    return Err("证券与账户币种不一致".into());
                }
                let t = TradeExecution {
                    id: token.clone(),
                    owner: self.owner.clone(),
                    account: a.id.clone(),
                    catalog: selected.catalog,
                    instrument: selected.instrument,
                    listing: selected.listing,
                    listing_revision: 1,
                    side: *side,
                    quantity: *quantity,
                    execution_price: *price,
                    fee: *fee,
                    tax: *tax,
                    currency: a.currency.clone(),
                    trade_ms: *trade_ms,
                    settlement_ms: *settlement_ms,
                    recorded_ms: now,
                    source: self.source_tag.into(),
                    dedup_id: token.clone(),
                    source_version: "v1".into(),
                    reverses: None,
                };
                t.validate().map_err(err)?;
                trades.push(t.clone());
                trade = Some(t);
            }
            Input::Account { .. } => (),
        }
        let mut result = self.snapshot(a, journal, trades, now)?;
        result.securities = self.securities()?;
        let preview = Preview {
            token,
            input,
            result,
        };
        self.pending = Some(Pending {
            preview: preview.clone(),
            basis,
            cash,
            trade,
        });
        Ok(preview)
    }
    /// Only transient review state; no financial facts or durable receipts change.
    pub fn discard_review_previews(&mut self) {
        self.pending = None;
        self.pending_liability = None;
        self.pending_liability_history = None;
        self.pending_liability_cash = None;
        self.pending_trade_cash = None;
        self.pending_term_funding = None;
        self.pending_term_imported_funding = None;
        self.pending_term_settlement = None;
        self.pending_security_revision = None;
        self.pending_dividend_receipt = None;
        self.pending_broker_dividend = None;
        self.pending_corporate_application = None;
        self.pending_corporate_successor = None;
        self.pending_fund_overlap = None;
        self.pending_file_review = None;
        self.pending_activity_cash = None;
        self.pending_broker_economic = None;
        self.pending_broker_cash_order_review = None;
    }
    pub fn cancel(&mut self, token: &str) -> Result<(), String> {
        self.financial_writable()?;
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.preview.token == token)
        {
            self.pending = None;
        }
        Ok(())
    }
    fn committed_account(&mut self, token: &str) -> Result<Option<String>, String> {
        self.vault.database().read(|cn| cn.query_row(
            "SELECT id FROM engineering_accounts WHERE id=?1 UNION ALL SELECT account FROM cash_commands WHERE owner=?2 AND id=?1 UNION ALL SELECT account FROM trade_executions WHERE owner=?2 AND id=?1 LIMIT 1",
            params![token,self.owner], |r| r.get(0)).optional()).map_err(err)
    }
    pub fn recent_receipt(&mut self, now: i64) -> Result<Option<ReceiptStatus>, String> {
        let token: Option<String> = self
            .vault
            .database()
            .read(|cn| {
                cn.query_row(
                    "SELECT token FROM engineering_confirm_attempts ORDER BY rowid DESC LIMIT 1",
                    [],
                    |r| r.get(0),
                )
                .optional()
            })
            .map_err(err)?;
        let Some(token) = token else {
            return Ok(None);
        };
        let result = match self.committed_account(&token)? {
            Some(a) => Some(self.read(&a, now)?),
            None => None,
        };
        Ok(Some(ReceiptStatus {
            token,
            committed: result.is_some(),
            result,
        }))
    }
    pub fn confirm(&mut self, token: &str, now: i64) -> Result<Confirmation, String> {
        self.financial_writable()?;
        // Durable acknowledgement survives a lost IPC response and process restart.
        let prior = self.committed_account(token)?;
        if let Some(account) = prior {
            return Ok(Confirmation {
                already_confirmed: true,
                result: self.read(&account, now)?,
            });
        }
        if !self
            .pending
            .as_ref()
            .is_some_and(|p| p.preview.token == token)
        {
            return Err("预览已取消或过期，请重新预览".into());
        }
        let p = self.pending.take().ok_or("预览已取消或过期，请重新预览")?;
        let account = p.preview.result.account.clone();
        let write_result = (|| {
            if !matches!(p.preview.input, Input::Account { .. })
                && self.basis(&account.id)? != p.basis
            {
                return Err("账户已变化，请重新预览后确认".into());
            }
            // Persist intent only after explicit confirmation, before the fact transaction.
            // A crash in between is reported as not committed, never silently retried.
            self.vault
                .database()
                .write(|tx| {
                    tx.execute(
                        "INSERT OR IGNORE INTO engineering_confirm_attempts VALUES(?1)",
                        [token],
                    )?;
                    Ok(())
                })
                .map_err(err)?;
            if let Some(command) = &p.cash {
                events::append(self.vault.database(), command, || Ok(now)).map_err(err)?;
            } else if let Some(trade) = &p.trade {
                let evidence = match &p.preview.input {
                    Input::Trade { evidence, .. } | Input::ReverseTrade { evidence, .. } => {
                        evidence
                    }
                    _ => return Err("交易来源缺失".into()),
                };
                self.vault
                    .database()
                    .write(|tx| {
                        trade_executions::save_tx(tx, trade)
                            .map_err(|_| rusqlite::Error::InvalidQuery)?;
                        tx.execute(
                            "INSERT INTO engineering_trade_sources VALUES(?1,?2)",
                            params![trade.id, evidence],
                        )?;
                        Ok(())
                    })
                    .map_err(err)?;
            } else {
                self.enable_currency(&account.currency)?;
                let db = self.vault.database();
                let currency =
                    accounts::read_currency(db, &self.owner, &account.currency).map_err(err)?;
                let draft = Account::open(self.owner.clone(), account.id.clone(), &currency, now)
                    .map_err(err)?;
                let active = draft
                    .transition(draft.revision, AccountState::Active, &currency, now)
                    .map_err(err)?;
                let request = serde_json::to_vec(&p.preview.input).map_err(err)?;
                db.write(|tx| {
                    tx.execute("INSERT INTO cash_accounts VALUES(?1,?2,?3,'draft',1,?4,?5)", params![self.owner,account.id,account.currency,currency.revision,now])?;
                    tx.execute("UPDATE cash_accounts SET state='active',revision=?1,changed_ms=?2 WHERE owner=?3 AND account=?4", params![active.revision,now,self.owner,account.id])?;
                    tx.execute("INSERT INTO engineering_accounts VALUES(?1,?2,?3,?4,?5,?6)", params![account.id,account.label,account.opening.to_string(),account.opening_ms,account.evidence,request])?;
                    Ok(())
                }).map_err(err)?;
            }
            Ok::<(), String>(())
        })();
        if let Err(e) = write_result {
            self.pending = Some(p);
            return Err(e);
        }
        Ok(Confirmation {
            already_confirmed: false,
            result: self.read(&account.id, now)?,
        })
    }
}

pub(crate) fn read_accounts(
    db: &crate::vault::EncryptedDatabase,
) -> Result<Vec<AccountInfo>, String> {
    db.read(|cn| cn.prepare("SELECT e.id,e.label,e.opening,e.opening_ms,e.evidence,c.currency FROM engineering_accounts e JOIN cash_accounts c ON e.id=c.account ORDER BY e.rowid")?
            .query_map([], |r| { let amount: String = r.get(2)?; Ok(AccountInfo { id: r.get(0)?, label: r.get(1)?,
                opening: amount.parse().map_err(|_| rusqlite::Error::InvalidQuery)?, opening_ms: r.get(3)?, evidence: r.get(4)?, currency: r.get(5)? }) })?
            .collect()).map_err(err)
}

fn manual_trade(trade: &TradeExecution, source_tag: &str) -> bool {
    trade.source == source_tag && trade.reverses.is_none()
}

fn manual_cash_record(record: &RecordedEvent, source_tag: &str) -> bool {
    record.event.evidence.source == source_tag
        && matches!(record.event.action, Action::Record { .. })
}

pub(crate) fn project_snapshot(
    owner: &str,
    source_tag: &str,
    account: AccountInfo,
    journal: Journal,
    trades: Vec<TradeExecution>,
    now: i64,
    known: i64,
) -> Result<Snapshot, String> {
    // The cash owner replays sequence prefixes; do not project later corrections into the past.
    let visible = journal
        .records()
        .iter()
        .take_while(|r| r.recorded_ms <= known)
        .count();
    if journal.records()[visible..]
        .iter()
        .any(|r| r.recorded_ms <= known)
    {
        return Err("现金记录时点不能对应完整序列前缀，无法确认历史结果".into());
    }
    let known_seq = journal.records()[..visible].last().map_or(0, |r| r.seq);
    let reversible_cash_ids = journal
        .active_at(known_seq)
        .map_err(err)?
        .into_iter()
        .filter(|r| manual_cash_record(r, source_tag))
        .map(|r| r.event.id.clone())
        .collect();
    let spec = CashBalanceSpec {
        context: AccountContext {
            owner: owner.into(),
            account: account.id.clone(),
            currency: account.currency.clone(),
        },
        known_seq,
        from: BusinessPoint {
            effective_ms: account.opening_ms,
            order: 0,
            order_domain: source_tag.into(),
        },
        to: BusinessPoint {
            effective_ms: now,
            order: u32::MAX,
            order_domain: source_tag.into(),
        },
        opening: Some(OpeningCash {
            amount: account.opening,
            evidence: Evidence {
                source: source_tag.into(),
                natural_key: account.id.clone(),
                version: "v1".into(),
                raw: account.evidence.as_bytes().to_vec(),
            },
        }),
    };
    let view = local_ledger_view::read(&journal, &spec, &trades, known)?;
    let reversible_trade_ids = nanfeng_core::trade_executions::active_at(&trades, now, known)
        .map_err(err)?
        .into_iter()
        .filter(|t| manual_trade(t, source_tag))
        .map(|t| t.id.clone())
        .collect();
    let trades = trades
        .into_iter()
        .filter(|t| t.recorded_ms <= known)
        .collect();
    Ok(Snapshot {
        account,
        view,
        cash_events: journal.records()[..visible].to_vec(),
        reversible_cash_ids,
        reversible_trade_ids,
        trades,
        as_of_ms: now,
        trade_sources: Default::default(),
        trade_source_locations: Default::default(),
        securities: vec![],
    })
}

#[cfg(test)]
mod cash_knowledge_contract {
    use super::*;
    fn fixture(times: [i64; 2]) -> (AccountInfo, Journal) {
        let a = AccountInfo {
            id: "11111111111111111111111111111111".into(),
            label: "synthetic history".into(),
            currency: "USD".into(),
            opening: "1000".parse().unwrap(),
            opening_ms: 10,
            evidence: "synthetic".into(),
        };
        let mut j = Journal::new(AccountContext {
            owner: "22222222222222222222222222222222".into(),
            account: a.id.clone(),
            currency: a.currency.clone(),
        })
        .unwrap();
        for (index, (amount, recorded)) in
            [("25", times[0]), ("5", times[1])].into_iter().enumerate()
        {
            let id = format!("{:032x}", index + 3);
            j.push(
                NewEvent {
                    id: id.clone(),
                    evidence: Evidence {
                        source: if index == 0 {
                            SOURCE
                        } else {
                            "external-synthetic"
                        }
                        .into(),
                        natural_key: id,
                        version: "1".into(),
                        raw: b"synthetic".to_vec(),
                    },
                    action: Action::Record {
                        fact: CashFact {
                            amount: amount.parse().unwrap(),
                            currency: "USD".into(),
                            effective_ms: 20 + index as i64,
                            order: 1,
                            order_domain: SOURCE.into(),
                        },
                    },
                },
                index as i64 + 1,
                recorded,
            )
            .unwrap();
        }
        (a, j)
    }
    #[test]
    fn rollback_clock_cannot_hide_future_rows_inside_a_sequence_prefix() {
        let (a, j) = fixture([120, 100]);
        assert!(
            project_snapshot(
                "22222222222222222222222222222222",
                SOURCE,
                a.clone(),
                j.clone(),
                vec![],
                50,
                110
            )
            .unwrap_err()
            .contains("完整序列前缀")
        );
        let all = project_snapshot(
            "22222222222222222222222222222222",
            SOURCE,
            a,
            j,
            vec![],
            50,
            130,
        )
        .unwrap();
        assert_eq!(all.view.cash.to_string(), "1030");
        assert_eq!(all.cash_events.len(), 2);
        // The foreign source is readable, but is not advertised as a manual correction target.
        assert_eq!(all.reversible_cash_ids, vec![format!("{:032x}", 3)]);
    }
    #[test]
    fn same_millisecond_is_an_inclusive_knowledge_boundary() {
        let (a, j) = fixture([100, 100]);
        let before = project_snapshot(
            "22222222222222222222222222222222",
            SOURCE,
            a.clone(),
            j.clone(),
            vec![],
            50,
            99,
        )
        .unwrap();
        assert_eq!(before.view.cash.to_string(), "1000");
        assert!(before.cash_events.is_empty());
        assert!(before.reversible_cash_ids.is_empty());
        let at = project_snapshot(
            "22222222222222222222222222222222",
            SOURCE,
            a,
            j,
            vec![],
            50,
            100,
        )
        .unwrap();
        assert_eq!(at.view.cash.to_string(), "1030");
        assert_eq!(at.cash_events.len(), 2);
    }
}

#[cfg(test)]
mod cross_currency_trade_cash_workflow_contract {
    use super::*;
    use crate::credentials::{CredentialError, KeyId};
    use crate::vault::DatabaseKey;
    use nanfeng_core::{
        fx_rates::{FxRateObservation, FxStatus},
        fx_reporting::FxContext,
        market_sessions::MarketSessionStatus,
        portfolio_projection::ProjectionActor,
        trade_cash_reconciliation::Status,
        trade_executions::{TradeExecution, TradeSide},
    };
    use std::{collections::HashMap, sync::Mutex};

    #[derive(Default)]
    struct TestKeys(Mutex<HashMap<String, [u8; 32]>>);
    impl KeyRepository for TestKeys {
        fn create_random(&self, key: &KeyId) -> Result<DatabaseKey, CredentialError> {
            let mut values = self.0.lock().unwrap();
            if values.contains_key(&key.to_string()) {
                return Err(CredentialError::AlreadyExists);
            }
            let bytes = [61; 32];
            values.insert(key.to_string(), bytes);
            Ok(DatabaseKey::from_bytes(bytes))
        }
        fn load(&self, key: &KeyId) -> Result<DatabaseKey, CredentialError> {
            self.0
                .lock()
                .unwrap()
                .get(&key.to_string())
                .copied()
                .map(DatabaseKey::from_bytes)
                .ok_or(CredentialError::Missing)
        }
    }
    fn test_id(value: u32) -> String {
        format!("{value:032x}")
    }

    include!("parser_history_privacy_tests.rs");

    #[test]
    fn preview_confirm_retry_and_reopen_keep_the_fx_proof_and_cash_immutable() {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(TestKeys::default());
        let ledger_root = root.path().join("ledger");
        let mut ledger = Ledger::open(&ledger_root, keys.clone(), true).unwrap();
        let account_preview = ledger
            .preview(
                Input::Account {
                    label: "cross currency cash".into(),
                    opening: "0".parse().unwrap(),
                    opening_ms: 10,
                    evidence: "explicit zero opening".into(),
                },
                200,
            )
            .unwrap();
        let account = ledger
            .confirm(&account_preview.token, 201)
            .unwrap()
            .result
            .account;
        let cash_preview = ledger
            .preview(
                Input::Cash {
                    account: account.id.clone(),
                    amount: "-24.2".parse().unwrap(),
                    effective_ms: 100,
                    order: 1,
                    evidence: "existing USD settlement cash fact".into(),
                },
                500,
            )
            .unwrap();
        let cash_root = ledger
            .confirm(&cash_preview.token, 501)
            .unwrap()
            .result
            .cash_events
            .into_iter()
            .find(|event| event.event.action.fact().is_some())
            .unwrap()
            .root;
        let owner = ledger.owner.clone();
        let foreign_listing = test_id(600);
        let trade_id = test_id(601);
        let rate_id = test_id(602);
        let context_id = test_id(603);
        {
            let db = ledger.vault.database();
            db.write(|connection| {
                connection.execute_batch(crate::trade_cash_bindings::SCHEMA)?;
                connection.execute_batch(crate::fx_rates::SCHEMA)?;
                connection.execute_batch(crate::fx_reporting::FACT_SCHEMA)
            })
            .unwrap();
            let currency = accounts::register_currency(db, &owner, "EUR", 2, 1).unwrap();
            if !currency.enabled {
                accounts::set_currency_enabled(db, &owner, "EUR", currency.revision, true, 2)
                    .unwrap();
            }
            securities::save_listing(
                db,
                ListingVersion {
                    catalog: CATALOG.into(),
                    id: foreign_listing.clone(),
                    instrument: INSTRUMENT.into(),
                    venue: "XEUR".into(),
                    currency: "EUR".into(),
                    timezone: "Etc/UTC".into(),
                    revision: 1,
                    periods: vec![SymbolPeriod {
                        symbol: "SYNE".into(),
                        from_ms: 1,
                        to_ms: None,
                    }],
                    evidence: EVIDENCE.into(),
                    reason: "synthetic foreign listing".into(),
                    recorded_ms: 2,
                },
            )
            .unwrap();
            trade_executions::save(
                db,
                &TradeExecution {
                    id: trade_id.clone(),
                    owner: owner.clone(),
                    account: account.id.clone(),
                    catalog: CATALOG.into(),
                    instrument: INSTRUMENT.into(),
                    listing: foreign_listing,
                    listing_revision: 1,
                    side: TradeSide::Buy,
                    quantity: "2".parse().unwrap(),
                    execution_price: "10".parse().unwrap(),
                    fee: "1".parse().unwrap(),
                    tax: "1".parse().unwrap(),
                    currency: "EUR".into(),
                    trade_ms: 90,
                    settlement_ms: 100,
                    recorded_ms: 95,
                    source: "synthetic foreign execution".into(),
                    dedup_id: "foreign-execution-1".into(),
                    source_version: "1".into(),
                    reverses: None,
                },
            )
            .unwrap();
            let rate = FxRateObservation {
                id: rate_id.clone(),
                base_currency: "EUR".into(),
                quote_currency: "USD".into(),
                rate: Some("1.1".parse().unwrap()),
                effective_ms: 100,
                recorded_ms: 100,
                source: "confirmed synthetic fx".into(),
                semantic_version: "1".into(),
                status: FxStatus::Official,
            };
            crate::fx_rates::save(db, &rate).unwrap();
            crate::fx_reporting::save_context(
                db,
                &FxContext {
                    id: context_id.clone(),
                    owner: owner.clone(),
                    observation_id: rate_id.clone(),
                    timezone: "Etc/UTC".into(),
                    utc_offset_minutes: 0,
                    market_date: "1970-01-01".into(),
                    session: MarketSessionStatus::Trading,
                    source: rate.source,
                    evidence: "confirmed direct settlement FX".into(),
                    confirmed_by: owner.clone(),
                    recorded_ms: 101,
                },
                &ProjectionActor::Human {
                    user_id: owner.clone(),
                },
            )
            .unwrap();
        }
        let before = crate::trade_cash_bindings::view(
            ledger.vault.database(),
            &AccountContext {
                owner: owner.clone(),
                account: account.id.clone(),
                currency: account.currency.clone(),
            },
            1_000,
        )
        .unwrap();
        assert_eq!(before.report.items[0].status, Status::FxSelectionRequired);
        assert!(
            ledger
                .preview_trade_cash_pair(
                    TradeCashPairDraft {
                        account: account.id.clone(),
                        trade_event: trade_id.clone(),
                        cash_root: cash_root.clone(),
                        evidence: "plain pairing must not bypass FX".into(),
                    },
                    1_001,
                )
                .unwrap_err()
                .contains("跨币成交必须选择")
        );
        let draft = TradeCashFxPairDraft {
            account: account.id.clone(),
            trade_event: trade_id,
            cash_root,
            max_age_ms: 100,
            currency_path: vec!["EUR".into(), "USD".into()],
            evidence: "same statement and confirmed FX source".into(),
        };
        let preview = ledger
            .preview_trade_cash_fx_pair(draft.clone(), 1_002)
            .unwrap();
        let item = &preview.after.items[0];
        assert_eq!(item.status, Status::Exact);
        assert_eq!(item.fx.as_ref().unwrap().observation_ids, vec![rate_id]);
        assert_eq!(item.fx.as_ref().unwrap().context_ids, vec![context_id]);
        crate::fx_rates::save(
            ledger.vault.database(),
            &FxRateObservation {
                id: test_id(604),
                base_currency: "GBP".into(),
                quote_currency: "CAD".into(),
                rate: Some("1.7".parse().unwrap()),
                effective_ms: 100,
                recorded_ms: 1_003,
                source: "unrelated late confirmed fx".into(),
                semantic_version: "1".into(),
                status: FxStatus::Official,
            },
        )
        .unwrap();
        assert!(
            ledger
                .confirm_trade_cash(&preview.token, 1_004)
                .unwrap_err()
                .contains("事实已变化")
        );
        let refreshed = ledger
            .preview_trade_cash_fx_pair(draft, 1_005)
            .unwrap();
        let confirmed = ledger.confirm_trade_cash(&refreshed.token, 1_006).unwrap();
        assert_eq!(confirmed.view.report.exact, 1);
        assert!(
            ledger
                .confirm_trade_cash(&refreshed.token, 1_007)
                .unwrap()
                .already_confirmed
        );
        let cash_count = confirmed.view.cash_candidates.len();
        drop(ledger);
        let mut reopened = Ledger::open(&ledger_root, keys, false).unwrap();
        let view = reopened.trade_cash_view(&account.id, 2_000).unwrap();
        assert_eq!(view.report.exact, 1);
        assert_eq!(view.cash_candidates.len(), cash_count);
    }
}
