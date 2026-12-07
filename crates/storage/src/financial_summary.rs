//! Reporting currency is a read model over canonical ledger/market/FX prefixes.
use crate::{
    credentials::{KeyId, KeyRepository},
    fx_rates, fx_reporting,
    ledger_workflow::{Ledger, project_snapshot, read_accounts},
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    decimal::DecimalValue as D,
    events::{AccountContext, Journal},
    fx_rates::{FxRateObservation, FxStatus},
    fx_reporting::{Conversion, ConversionRequest, FxContext, FxInputs, convert},
    market_intake::{DataKind, MarketQuery, MarketView, Quality},
    market_sessions::{MarketSessionStatus, iana_market_date_at},
    research::bytes_hash,
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
fn is_zero(value: &i64) -> bool { *value == 0 }
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub const SCHEMA: &str = include_str!("financial_summary.sql");
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ValuationPolicy {
    #[default]
    LegacyV1,
    TradeDateV2,
    FundAssetsV3,
    FundEntitlementsV4,
    FundSessionInstantV5,
    TradeSessionInstantV6,
}
impl ValuationPolicy {
    pub fn fund_entitlements(self) -> bool {
        matches!(self, Self::FundEntitlementsV4 | Self::FundSessionInstantV5)
    }
    pub fn fund_assets(self) -> bool {
        self == Self::FundAssetsV3 || self.fund_entitlements()
    }
    pub fn session_at_instant(self) -> bool {
        matches!(self, Self::FundSessionInstantV5 | Self::TradeSessionInstantV6)
    }
}
fn legacy_policy(policy: &ValuationPolicy) -> bool {
    *policy == ValuationPolicy::LegacyV1
}
pub(crate) fn capture_query(db:&EncryptedDatabase,owner:&str,q:&Query)->Result<Cursor,String>{
    let mut c=capture(db,owner,q.valuation_policy.fund_assets())?;
    if q.valuation_policy.fund_entitlements() {
        let end=db.read(|cn|Ok(crate::fund_distribution_entitlements::boundary(cn))).map_err(err)??;
        c.funds.as_mut().ok_or("缺基金来源前缀")?.distribution_entitlements=Some(end);
    } Ok(c)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub currency: String,
    pub at_ms: i64,
    pub known_ms: i64,
    pub market_offset: i16,
    pub market_max_age: i64,
    pub fx_max_age: i64,
    #[serde(default, skip_serializing_if = "legacy_policy")]
    pub valuation_policy: ValuationPolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund_scope: Option<FundScopeQuery>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundScopeQuery {
    pub id: String,
    pub nav_max_age_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cursor {
    pub accounts: i64,
    pub trades: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corporate_actions: Option<crate::action_application::FinancialPrefix>,
    pub listings: i64,
    pub market: i64,
    pub decisions: i64,
    pub fx: i64,
    pub contexts: i64,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub asset_classifications:Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund_disclosures:Option<i64>,
    pub cash: BTreeMap<String, i64>,
    #[serde(default)]
    pub term_deposits: i64,
    #[serde(default)]
    pub term_settlements: i64,
    #[serde(default)]
    pub term_maturity_revisions: i64,
    #[serde(default)]
    pub term_settlement_revisions: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub term_funding_revisions: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub term_settled_cash_corrections: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub funds: Option<crate::fund_portfolio::Prefix>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SettlementBreakdown {
    pub pending_cash: D,
    pub valuation_cash: D,
    pub pending: Vec<nanfeng_core::trade_cash_effects::TradeCashAmount>,
    pub zero_positions: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Row {
    pub account: String,
    pub label: String,
    pub currency: String,
    pub cash: Option<D>,
    pub holdings: Option<D>,
    #[serde(default)]
    pub term_deposit_principal: Option<D>,
    pub converted_cash: Option<Conversion>,
    pub converted_holdings: Option<Conversion>,
    #[serde(default)]
    pub converted_term_deposit_principal: Option<Conversion>,
    pub markets: Vec<MarketView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_positions: Option<Vec<crate::action_application::FinancialPosition>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_quote_proofs: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settlement: Option<SettlementBreakdown>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub query: Query,
    pub cursor: Cursor,
    pub rows: Vec<Row>,
    pub total: Option<D>,
    pub status: String,
    pub official_value: Option<D>,
    pub external_verified: bool,
    pub fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund_portfolio: Option<crate::fund_portfolio::Evaluation>,
}
/// Current read-only book estimate over exactly the asset report's account scope.
/// Cash/debt matching is separately reviewable; this is not an official net-worth statement.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetWorthRow {
    pub account: String,
    pub label: String,
    pub currency: String,
    pub outstanding_principal: Option<D>,
    pub accrued_interest: Option<D>,
    pub liability_balance: Option<D>,
    pub converted_liability: Option<Conversion>,
    pub history_event_id: Option<String>,
    pub liability_event_ids: Vec<String>,
    pub issue: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetWorthReport {
    pub currency: String,
    pub at_ms: i64,
    pub known_ms: i64,
    pub asset_fingerprint: String,
    pub asset_total: Option<D>,
    pub liability_total: Option<D>,
    pub net_assets: Option<D>,
    pub status: String,
    pub rows: Vec<NetWorthRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frozen {
    pub id: String,
    pub owner: String,
    pub created_ms: i64,
    pub report: Report,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_worth: Option<FrozenNetWorth>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenNetWorth {
    pub version: String,
    pub prefix: crate::liabilities::SourcePrefix,
    pub report: NetWorthReport,
    pub fingerprint: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FxFile {
    pub base: String,
    pub quote: String,
    pub rate: Option<D>,
    pub effective_ms: i64,
    pub source: String,
    pub status: FxStatus,
    pub timezone: String,
    pub offset: i16,
    pub market_date: String,
    pub session: MarketSessionStatus,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct PermissionProof {
    raw: String,
    sha256: String,
    local_use_declared: bool,
    reason: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct FxArchiveReceipt {
    pub command_id: Option<String>,
    pub terminal: bool,
    pub context_id: Option<String>,
    pub observation_id: Option<String>,
    pub raw_sha256: String,
    pub reason: String,
    pub absent: bool,
}
#[derive(Serialize)]
pub struct FxArchiveRecord {
    pub context: FxContext,
    pub observation: FxRateObservation,
    pub raw: String,
    pub raw_sha256: String,
    pub reason: String,
    pub local_use_declared: bool,
}
#[derive(Serialize)]
pub struct FxArchiveHistory {
    pub owner: String,
    pub since_ms: i64,
    pub records: Vec<FxArchiveRecord>,
}
/// Safe, owner-bound provenance for FX legs actually used by a summary. The
/// archived raw file remains in the encrypted vault and is not returned to UI.
#[derive(Clone, Debug, Serialize)]
pub struct FxSourceDetail {
    pub observation_id: String,
    pub context_id: String,
    pub base: String,
    pub quote: String,
    pub rate: Option<D>,
    pub effective_ms: i64,
    pub recorded_ms: i64,
    pub source: String,
    pub status: String,
    pub market_date: String,
    pub timezone: String,
    pub session: MarketSessionStatus,
    pub raw_sha256: String,
    pub local_use_declared: bool,
    pub reason: String,
}
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Vault(#[from] crate::vault::VaultError),
    #[error("{0}")]
    Invalid(String),
}
fn scalar(db: &EncryptedDatabase, table: &str, column: &str) -> Result<i64, String> {
    db.read(|cn| {
        cn.query_row(
            &format!("SELECT COALESCE(max({column}),0) FROM {table}"),
            [],
            |r| r.get(0),
        )
    })
    .map_err(err)
}
pub(crate) fn capture(db: &EncryptedDatabase, owner: &str, funds: bool) -> Result<Cursor, String> {
    let accounts = read_accounts(db)?;
    let invalid:i64=db.read(|cn|cn.query_row("SELECT (SELECT count(*) FROM cash_accounts WHERE owner!=?1)+(SELECT count(*) FROM engineering_accounts)-(SELECT count(*) FROM engineering_accounts e JOIN cash_accounts c ON e.id=c.account)",[owner],|r|r.get(0))).map_err(err)?;
    if invalid != 0 {
        return Err("账户范围或身份不完整".into());
    }
    let mut cash = BTreeMap::new();
    for a in accounts {
        let j = crate::events::read_journal(
            db,
            &AccountContext {
                owner: owner.into(),
                account: a.id.clone(),
                currency: a.currency,
            },
        )
        .map_err(err)?;
        cash.insert(a.id, j.records().last().map_or(0, |r| r.seq));
    }
    Ok(Cursor {
        accounts: scalar(db, "engineering_accounts", "rowid")?,
        trades: scalar(db, "trade_executions", "rowid")?,
        corporate_actions: db.read(|cn| {
            let installed: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='corporate_action_applications') AND EXISTS(SELECT 1 FROM sqlite_schema WHERE name='corporate_action_observations')", [], |r| r.get(0))?;
            if installed { crate::action_application::FinancialPrefix::capture(cn).map(Some) } else { Ok(None) }
        }).map_err(err)?,
        listings: scalar(db, "listing_versions", "rowid")?,
        market: scalar(db, "market_intake_facts", "seq")?,
        decisions: scalar(db, "market_input_decisions", "seq")?,
        fx: scalar(db, "fx_rate_observations", "rowid")?,
        contexts: scalar(db, "fx_reporting_contexts", "rowid")?,
        asset_classifications:db.read(|cn|{let installed:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='asset_classification_evidence')",[],|r|r.get(0))?;if installed{cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM asset_classification_evidence",[],|r|r.get(0)).map(Some)}else{Ok(None)}}).map_err(err)?,
        fund_disclosures:db.read(crate::fund_overlap::publication_boundary).map_err(err)?,
        cash,
        term_deposits: db.read(|cn| {
            let installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_terms')", [], |r| r.get(0))?;
            if installed == 0 { Ok(0) } else { cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_terms", [], |r| r.get(0)) }
        }).map_err(err)?,
        term_settlements: db.read(|cn| {
            let installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_settlements')", [], |r| r.get(0))?;
            if installed == 0 { Ok(0) } else { cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_settlements", [], |r| r.get(0)) }
        }).map_err(err)?,
        term_maturity_revisions: db.read(|cn| {
            let installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_maturity_revisions')", [], |r| r.get(0))?;
            if installed == 0 { Ok(0) } else { cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_maturity_revisions", [], |r| r.get(0)) }
        }).map_err(err)?,
        term_settlement_revisions: db.read(|cn| {
            let installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_settlement_revisions')", [], |r| r.get(0))?;
            if installed == 0 { Ok(0) } else { cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_settlement_revisions", [], |r| r.get(0)) }
        }).map_err(err)?,
        term_funding_revisions: db.read(|cn| {
            let installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_funding_revisions')", [], |r| r.get(0))?;
            if installed == 0 { Ok(0) } else { cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_funding_revisions", [], |r| r.get(0)) }
        }).map_err(err)?,
        term_settled_cash_corrections: db.read(|cn| {
            let installed: i64 = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='term_deposit_settled_cash_corrections')", [], |r| r.get(0))?;
            if installed == 0 { Ok(0) } else { cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM term_deposit_settled_cash_corrections", [], |r| r.get(0)) }
        }).map_err(err)?,
        funds: if funds {
            Some(
                db.read(|cn| Ok(crate::fund_portfolio::Prefix::capture(cn)))
                    .map_err(err)??,
            )
        } else {
            None
        },
    })
}
/// Recheck the captured prefix while the caller holds its write transaction.
pub(crate) fn cursor_matches(
    cn: &rusqlite::Connection,
    owner: &str,
    c: &Cursor,
) -> rusqlite::Result<bool> {
    if let Some(expected) = c.fund_disclosures {
        if crate::fund_overlap::publication_boundary(cn)? != Some(expected) { return Ok(false); }
    }
    if let Some(prefix) = &c.corporate_actions {
        if prefix.trades != c.trades || *prefix != crate::action_application::FinancialPrefix::capture(cn)? {
            return Ok(false);
        }
    }
    for (table, column, expected) in [
        ("engineering_accounts", "rowid", c.accounts),
        ("trade_executions", "rowid", c.trades),
        ("listing_versions", "rowid", c.listings),
        ("market_intake_facts", "seq", c.market),
        ("market_input_decisions", "seq", c.decisions),
        ("fx_rate_observations", "rowid", c.fx),
        ("fx_reporting_contexts", "rowid", c.contexts),
    ] {
        let actual: i64 = cn.query_row(
            &format!("SELECT COALESCE(max({column}),0) FROM {table}"),
            [],
            |r| r.get(0),
        )?;
        if actual != expected {
            return Ok(false);
        }
    }
    for (account, expected) in &c.cash {
        let actual: i64 = cn.query_row(
            "SELECT COALESCE(max(seq),0) FROM cash_events WHERE owner=?1 AND account=?2",
            rusqlite::params![owner, account],
            |r| r.get(0),
        )?;
        if actual != *expected {
            return Ok(false);
        }
    }
    if c.term_deposits != 0 || c.term_settlements != 0 || c.term_maturity_revisions != 0 || c.term_settlement_revisions != 0 || c.term_funding_revisions != 0 || c.term_settled_cash_corrections != 0 {
        for (table, expected) in [("term_deposit_terms", c.term_deposits), ("term_deposit_settlements", c.term_settlements), ("term_deposit_maturity_revisions", c.term_maturity_revisions), ("term_deposit_settlement_revisions", c.term_settlement_revisions), ("term_deposit_funding_revisions", c.term_funding_revisions), ("term_deposit_settled_cash_corrections", c.term_settled_cash_corrections)] {
            let actual: i64 = cn.query_row(&format!("SELECT COALESCE(MAX(rowid),0) FROM {table}"), [], |r| r.get(0))?;
            if actual != expected { return Ok(false); }
        }
    }
    if let Some(prefix) = &c.funds {
        let mut current = crate::fund_portfolio::Prefix::capture(cn)
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        if prefix.distribution_entitlements.is_some(){current.distribution_entitlements=Some(crate::fund_distribution_entitlements::boundary(cn).map_err(|_|rusqlite::Error::InvalidQuery)?);}
        if serde_json::to_vec(prefix).map_err(|_| rusqlite::Error::InvalidQuery)?
            != serde_json::to_vec(&current).map_err(|_| rusqlite::Error::InvalidQuery)?
        {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(crate) fn fx_inputs(
    db: &EncryptedDatabase,
    owner: &str,
    c: &Cursor,
) -> Result<FxInputs, String> {
    db.read(|cn| {
        fx_reporting::source_fx_connection(cn, owner, c.fx, c.contexts)
            .map_err(|_| rusqlite::Error::InvalidQuery)
    })
    .map_err(err)
}
fn authorized(c: &FxContext, r: &FxRateObservation) -> bool {
    let Ok(p) = serde_json::from_str::<PermissionProof>(&c.evidence) else {
        return false;
    };
    let Ok(w) = serde_json::from_str::<FxFile>(&p.raw) else {
        return false;
    };
    p.local_use_declared
        && !p.reason.trim().is_empty()
        && bytes_hash(p.raw.as_bytes()) == p.sha256
        && w.base == r.base_currency
        && w.quote == r.quote_currency
        && w.rate == r.rate
        && w.status == r.status
        && w.effective_ms == r.effective_ms
        && w.source == r.source
        && w.timezone == c.timezone
        && w.offset == c.utc_offset_minutes
        && w.market_date == c.market_date
        && w.session == c.session
        && r.semantic_version == "identity-local-fx-file-v1"
}
pub(crate) fn conversion(
    fx: &FxInputs,
    owner: &str,
    base: &str,
    amount: D,
    q: &Query,
) -> Conversion {
    let mut v = convert(
        fx,
        &ConversionRequest {
            owner: owner.into(),
            base: base.into(),
            quote: q.currency.clone(),
            amount,
            at_ms: q.at_ms,
            known_ms: q.known_ms,
            max_age_ms: q.fx_max_age,
        },
    );
    if base != q.currency
        && v.amount.is_some()
        && v.context_ids.iter().any(|id| {
            !fx.contexts.iter().find(|c| &c.id == id).is_some_and(|c| {
                fx.rates
                    .iter()
                    .find(|r| r.id == c.observation_id)
                    .is_some_and(|r| authorized(c, r))
            })
        })
    {
        v.amount = None;
        v.status = nanfeng_core::fx_reporting::ConversionStatus::NotAvailable;
        v.issue = Some("fx_local_permission_or_exact_file_proof_missing".into());
    }
    v
}
pub(crate) const MAX_SOURCE_AGE_MS: i64 = 86_400_000;

pub(crate) fn compute(
    db: &EncryptedDatabase,
    owner: &str,
    q: &Query,
    c: &Cursor,
) -> Result<Report, String> {
    if !nanfeng_core::accounts::valid_currency_code(&q.currency)
        || q.at_ms < 1
        || q.at_ms > q.known_ms
        || !(-840..=840).contains(&q.market_offset)
        || !(0..=MAX_SOURCE_AGE_MS).contains(&q.market_max_age)
        || !(0..=MAX_SOURCE_AGE_MS).contains(&q.fx_max_age)
    {
        return Err("报告币、业务/知识时点或时效无效".into());
    }
    let binding: String = db
        .read(|cn| {
            cn.query_row(
                "SELECT owner FROM financial_identity WHERE singleton=1",
                [],
                |r| r.get(0),
            )
        })
        .map_err(err)?;
    if binding != owner {
        return Err("汇总身份不一致".into());
    }
    let end = capture_query(db,owner,q)?;
    let mut fund_portfolio = match (&q.fund_scope, &c.funds, q.valuation_policy) {
        (Some(scope), Some(prefix), policy) if policy.fund_assets() => {
            if q.valuation_policy.fund_entitlements()!=prefix.distribution_entitlements.is_some(){return Err("估值版本与权益来源前缀不一致".into())}
            Some(crate::fund_portfolio::evaluate(
                db,
                owner,
                &scope.id,
                prefix,
                q.at_ms,
                q.known_ms,
                scope.nav_max_age_ms,
                &c.cash,
            )?)
        }
        (None, None, ValuationPolicy::LegacyV1 | ValuationPolicy::TradeDateV2 | ValuationPolicy::TradeSessionInstantV6) => None,
        _ => return Err("汇总口径、明确范围与基金来源前缀不一致".into()),
    };
    if q.valuation_policy.fund_entitlements() {
        crate::fund_distribution_entitlements::apply(db,owner,c.funds.as_ref().ok_or("缺基金来源前缀")?,q.at_ms,q.known_ms,fund_portfolio.as_mut().ok_or("缺基金范围")?)?;
    }
    if [
        c.accounts,
        c.trades,
        c.listings,
        c.market,
        c.decisions,
        c.fx,
        c.contexts,
    ]
    .iter()
    .any(|v| *v < 0)
        || c.accounts > end.accounts
        || c.trades > end.trades
        || c.listings > end.listings
        || c.market > end.market
        || c.decisions > end.decisions
        || c.fx > end.fx
        || c.contexts > end.contexts
        || c.asset_classifications.is_some_and(|n|n<0||end.asset_classifications.is_none_or(|last|n>last))
        || c.fund_disclosures.is_some_and(|n|n<0||end.fund_disclosures.is_none_or(|last|n>last))
    {
        return Err("冻结来源前缀无效".into());
    }
    let ids: BTreeSet<String> = db
        .read(|cn| {
            cn.prepare("SELECT id FROM engineering_accounts WHERE rowid<=?1")?
                .query_map([c.accounts], |r| r.get(0))?
                .collect()
        })
        .map_err(err)?;
    let trade_ids: BTreeSet<String> = db
        .read(|cn| {
            cn.prepare("SELECT id FROM trade_executions WHERE rowid<=?1")?
                .query_map([c.trades], |r| r.get(0))?
                .collect()
        })
        .map_err(err)?;
    let listings: BTreeSet<(String, String, u32)> = db
        .read(|cn| {
            cn.prepare("SELECT catalog,listing,revision FROM listing_versions WHERE rowid<=?1")?
                .query_map([c.listings], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect()
        })
        .map_err(err)?;
    let foreign:i64=db.read(|cn|cn.query_row("SELECT (SELECT count(*) FROM trade_executions WHERE owner!=?1)+(SELECT count(*) FROM fx_reporting_contexts WHERE owner!=?1)",[owner],|r|r.get(0))).map_err(err)?;
    if foreign != 0 {
        return Err("交易身份不一致".into());
    }
    let fx = fx_inputs(db, owner, c)?;
    if let Some(prefix) = &c.corporate_actions {
        let current = db.read(crate::action_application::FinancialPrefix::capture).map_err(err)?;
        if prefix.trades != c.trades || prefix.observations < 0 || prefix.applications < 0
            || prefix.observations > current.observations || prefix.applications > current.applications {
            return Err("公司行为冻结前缀无效".into());
        }
    }
    let mut rows = vec![];
    let mut deposit_incomplete = false;
    for a in read_accounts(db)?
        .into_iter()
        .filter(|a| ids.contains(&a.id))
        .filter(|a| {
            fund_portfolio
                .as_ref()
                .is_none_or(|p| p.scope.cash_accounts.contains(&a.id))
        })
    {
        let mut row = Row {
            account: a.id.clone(),
            label: a.label.clone(),
            currency: a.currency.clone(),
            cash: None,
            holdings: None,
            term_deposit_principal: None,
            converted_cash: None,
            converted_holdings: None,
            converted_term_deposit_principal: None,
            markets: vec![],
            security_positions: c.corporate_actions.as_ref().map(|_| Vec::new()),
            security_quote_proofs: c.corporate_actions.as_ref().map(|_| BTreeMap::new()),
            settlement: None,
            issues: vec![],
        };
        let ctx = AccountContext {
            owner: owner.into(),
            account: a.id.clone(),
            currency: a.currency.clone(),
        };
        let current = crate::events::read_journal(db, &ctx).map_err(err)?;
        let seq = *c.cash.get(&a.id).ok_or("缺冻结现金前缀")?;
        if seq < 0 || seq > current.records().last().map_or(0, |r| r.seq) {
            return Err("现金前缀无效".into());
        }
        match crate::term_deposits::view_at(
            db, &ctx, q.at_ms, q.known_ms,
            c.term_deposits, c.term_settlements, c.term_maturity_revisions, c.term_settlement_revisions, c.term_funding_revisions, c.term_settled_cash_corrections, seq,
        ) {
            Ok(deposits) if deposits.iter().any(|v| v.projection.outstanding_principal.is_positive()) => {
                let principals: Vec<_> = deposits.iter().map(|v| v.projection.outstanding_principal).collect();
                match D::checked_sum_exact(&principals) {
                    Ok(principal) => {
                        row.term_deposit_principal = Some(principal);
                        row.converted_term_deposit_principal = Some(conversion(&fx, owner, &row.currency, principal, q));
                        if row.converted_term_deposit_principal.as_ref().and_then(|v| v.amount).is_none() {
                            deposit_incomplete = true;
                        }
                    }
                    Err(_) => { deposit_incomplete = true; row.issues.push("term_deposit_decimal_limit".into()); }
                }
            }
            Ok(_) => (),
            Err(_) => { deposit_incomplete = true; row.issues.push("term_deposit_cash_or_history_invalid".into()); }
        }
        let journal = Journal::from_records(
            ctx,
            current
                .records()
                .iter()
                .filter(|r| r.seq <= seq)
                .cloned()
                .collect(),
        )
        .map_err(err)?;
        let trades = crate::trade_executions::list(db, owner, &a.id)
            .map_err(err)?
            .into_iter()
            .filter(|t| trade_ids.contains(&t.id))
            .collect();
        match project_snapshot(
            owner,
            "human-identity-finance-v1",
            a,
            journal,
            trades,
            q.at_ms,
            q.known_ms,
        ) {
            Err(e) => row.issues.push(e),
            Ok(snapshot) => {
                for t in &snapshot.trades {
                    if crate::financial_files::is_file_trade_source(&t.source) {
                        crate::financial_files::FileReader { db, owner }.import_source(t)?;
                    } else {
                        let _: String = db
                            .read(|cn| {
                                cn.query_row(
                                    "SELECT evidence FROM engineering_trade_sources WHERE token=?1",
                                    [&t.id],
                                    |r| r.get(0),
                                )
                            })
                            .map_err(err)?;
                    }
                }
                row.cash = Some(snapshot.view.cash);
                let valuation_cash = if q.valuation_policy != ValuationPolicy::LegacyV1 {
                    let pending: Vec<_> = snapshot
                        .view
                        .trade_effects
                        .iter()
                        .filter(|v| !v.effective_by_cutoff)
                        .cloned()
                        .collect();
                    let pending_cash =
                        D::checked_sum_exact(&pending.iter().map(|v| v.amount).collect::<Vec<_>>())
                            .map_err(err)?;
                    let valuation_cash = snapshot
                        .view
                        .cash
                        .checked_add_exact(pending_cash)
                        .map_err(err)?;
                    row.settlement = Some(SettlementBreakdown {
                        pending_cash,
                        valuation_cash,
                        pending,
                        zero_positions: vec![],
                    });
                    valuation_cash
                } else {
                    snapshot.view.cash
                };
                row.converted_cash = Some(conversion(&fx, owner, &row.currency, valuation_cash, q));
                let mut amounts = vec![];
                let mut complete = true;
                for mut p in snapshot.view.positions {
                    if q.valuation_policy != ValuationPolicy::LegacyV1
                        && c.corporate_actions.is_none()
                        && p.settled_quantity
                            .checked_add_exact(p.unsettled_quantity)
                            .map_err(err)?
                            == "0".parse::<D>().expect("zero is a valid decimal")
                    {
                        row.settlement
                            .as_mut()
                            .unwrap()
                            .zero_positions
                            .push(p.instrument.clone());
                        continue;
                    }
                    let mut book = crate::securities::read_book(db, &p.catalog)
                        .map_err(err)?
                        .snapshot();
                    book.listing_versions.retain(|l| {
                        listings.contains(&(p.catalog.clone(), l.id.clone(), l.revision))
                    });
                    let mapped: Vec<_> = book
                        .listing_versions
                        .iter()
                        .filter(|l| l.instrument == p.instrument && l.currency == p.currency)
                        .collect();
                    if mapped.len() != 1 {
                        complete = false;
                        row.issues
                            .push(format!("{}: listing_mapping_unknown", p.instrument));
                        continue;
                    }
                    let l = mapped[0];
                    if let Some(prefix) = &c.corporate_actions {
                        use nanfeng_core::action_application::{ActionRequest, ActionScope};
                        let source = crate::action_application::financial_position_at(db, ActionRequest {
                            scope: ActionScope { context: AccountContext { owner: owner.into(), account: row.account.clone(), currency: row.currency.clone() }, catalog: p.catalog.clone(), instrument: p.instrument.clone(),
                                listing: l.id.clone(), listing_revision: l.revision, unit: "listing_unit".into(), history: None },
                            business_ms: q.at_ms, known_ms: q.known_ms,
                        }, prefix).map_err(err)?;
                        if source.action_report.as_ref().is_some_and(|report| !report.successor_positions.is_empty()
                            || !report.rights_entitlements.is_empty() || !report.merger_cash_receivables.is_empty()
                            || report.dividends.iter().any(|dividend| !dividend.cash_booked)) {
                            complete = false;
                            row.issues.push(format!("{}: corporate_entitlement_value_incomplete", p.instrument));
                        }
                        let position = source.position.clone();
                        row.security_positions.as_mut().unwrap().push(source);
                        let Some(position) = position else {
                            complete = false;
                            row.issues.push(format!("{}: corporate_position_unknown", p.instrument));
                            continue;
                        };
                        p = position;
                        if q.valuation_policy != ValuationPolicy::LegacyV1 && p.settled_quantity.checked_add_exact(p.unsettled_quantity).map_err(err)? == "0".parse::<D>().unwrap() {
                            row.settlement.as_mut().unwrap().zero_positions.push(p.instrument.clone());
                            continue;
                        }
                    }
                    let (market_date, market_offset) =
                        iana_market_date_at(q.at_ms, &l.timezone).map_err(err)?;
                    let query = MarketQuery {
                        input_ids: None,
                        owner: owner.into(),
                        catalog: p.catalog.clone(),
                        listing: l.id.clone(),
                        listing_revision: l.revision,
                        currency: p.currency.clone(),
                        kind: DataKind::Quote,
                        target_ms: q.at_ms,
                        known_at_ms: q.known_ms,
                        timezone: l.timezone.clone(),
                        utc_offset_minutes: market_offset,
                        market_date,
                        max_age_ms: q.market_max_age,
                    };
                    let evidence =
                        crate::market_intake::reviewed_prefix(db, &query, c.market, c.decisions)
                            .map_err(err)?;
                    let inputs: Vec<_> = evidence
                        .into_iter()
                        .filter(|e| !e.excluded)
                        .map(|e| e.input)
                        .collect();
                    let preview = if q.valuation_policy.session_at_instant() { nanfeng_core::market_intake::preview_at_instant } else { nanfeng_core::market_intake::preview };
                    let market = match preview(&inputs, &book, &query) {
                        Ok(market) => market,
                        Err(_) => {
                            complete = false;
                            row.issues.push(format!("{}: market_context_invalid", p.instrument));
                            continue;
                        }
                    };
                    let quantity = p
                        .settled_quantity
                        .checked_add_exact(p.unsettled_quantity)
                        .map_err(err)?;
                    let needs_post_action = row.security_positions.as_ref().is_some_and(|positions| positions.iter().any(|source|
                        source.request.scope.catalog == p.catalog && source.request.scope.instrument == p.instrument
                            && source.action_report.as_ref().is_some_and(|report| !report.applied.is_empty())));
                    let action_quote_ok = if needs_post_action {
                        match crate::market_intake::post_action_snapshot_prefix(db, &market, c.market).map_err(err)? {
                            Some(id) => { row.security_quote_proofs.as_mut().unwrap().insert(format!("{}:{}", p.catalog, p.instrument), id); true }
                            None => { row.issues.push(format!("{}: post_action_quote_basis_missing", p.instrument)); false }
                        }
                    } else { true };
                    let value = if !market.blocked
                        && action_quote_ok
                        && matches!(
                            market.quality,
                            Quality::Estimate
                                | Quality::DeclaredOfficialRealtime
                                | Quality::DeclaredOfficialDelayed
                        ) {
                        market
                            .value
                            .and_then(|price| quantity.checked_mul_lossless(price).ok())
                    } else {
                        None
                    };
                    if let Some(v) = value {
                        amounts.push(v)
                    } else {
                        complete = false;
                        row.issues.push(format!(
                            "{}: market_{:?} {}",
                            l.id,
                            market.quality,
                            market.issues.join("/")
                        ))
                    }
                    row.markets.push(market);
                }
                if complete {
                    row.holdings = D::checked_sum_exact(&amounts).ok();
                    if let Some(v) = row.holdings {
                        row.converted_holdings = Some(conversion(&fx, owner, &row.currency, v, q))
                    } else {
                        row.issues.push("holdings_decimal_limit".into())
                    }
                }
            }
        }
        for c in [&row.converted_cash, &row.converted_holdings, &row.converted_term_deposit_principal]
            .into_iter()
            .flatten()
        {
            if let Some(i) = &c.issue {
                row.issues.push(i.clone())
            }
        }
        rows.push(row);
    }
    let amounts: Option<Vec<D>> = rows.iter().try_fold(Vec::new(), |mut values, row| {
        values.push(row.converted_cash.as_ref()?.amount?);
        values.push(row.converted_holdings.as_ref()?.amount?);
        if row.term_deposit_principal.is_some() {
            values.push(row.converted_term_deposit_principal.as_ref()?.amount?);
        }
        Some(values)
    });
    let mut total = if rows.is_empty() {
        None
    } else {
        amounts.and_then(|v| D::checked_sum_exact(&v).ok())
    };
    if let Some(portfolio) = fund_portfolio.as_mut() {
        let mut values = if rows.is_empty() {
            Some(vec![])
        } else {
            total.map(|v| vec![v])
        };
        for row in &mut portfolio.rows {
            row.converted = match (&row.currency, row.value) {
                (Some(currency), Some(value)) => Some(conversion(&fx, owner, currency, value, q)),
                _ => None,
            };
            if !row.issues.is_empty() {
                values = None;
            }
            match row.converted.as_ref().and_then(|v| v.amount) {
                Some(value) => {
                    if let Some(values) = values.as_mut() {
                        values.push(value)
                    }
                }
                None => values = None,
            }
        }
        total = values
            .filter(|v| !v.is_empty())
            .and_then(|v| D::checked_sum_exact(&v).ok());
    }
    if deposit_incomplete { total = None; }
    let fingerprint = if let Some(portfolio) = &fund_portfolio {
        bytes_hash(&serde_json::to_vec(&(q, c, &rows, portfolio)).map_err(err)?)
    } else {
        bytes_hash(&serde_json::to_vec(&(q, c, &rows)).map_err(err)?)
    };
    Ok(Report {
        query: q.clone(),
        cursor: c.clone(),
        rows,
        total,
        status: if total.is_some() {
            "complete_estimate"
        } else {
            "partial_unknown"
        }
        .into(),
        official_value: None,
        external_verified: false,
        fingerprint,
        fund_portfolio,
    })
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    db.read(|cn| {
        let tx = if cn.is_autocommit() { Some(cn.unchecked_transaction()?) } else { None };
        let result = audit_snapshot(db, owner);
        if let Some(tx) = tx { tx.commit()?; }
        Ok(result)
    }).map_err(err)?
}
fn audit_snapshot(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    let tables:Vec<String>=db.read(|cn|cn.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name IN ('fx_rate_observations','fx_reporting_contexts','financial_summary_snapshots')")?.query_map([],|r|r.get(0))?.collect()).map_err(err)?;
    if tables.is_empty() {
        return Ok(vec![]);
    }
    // Pre-migration audit is read only. Empty intermediate catalogs are valid.
    if tables.len() != 3 {
        for table in &tables {
            let n: i64 = db
                .read(|cn| cn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)))
                .map_err(err)?;
            if n != 0 {
                return Err("FX目录不完整且含事实，请保留库检查".into());
            }
        }
        return Ok(vec![]);
    }
    let c = capture(db, owner, false)?;
    let fx = fx_inputs(db, owner, &c)?;
    let foreign: i64 = db
        .read(|cn| {
            cn.query_row(
                "SELECT count(*) FROM fx_reporting_contexts WHERE owner!=?1",
                [owner],
                |r| r.get(0),
            )
        })
        .map_err(err)?;
    if foreign != 0 {
        return Err("FX上下文身份不一致".into());
    }
    for context in &fx.contexts {
        let rate = fx
            .rates
            .iter()
            .find(|r| r.id == context.observation_id)
            .ok_or("FX来源缺失")?;
        if !context.valid_for(rate)
            || (rate.semantic_version == "identity-local-fx-file-v1" && !authorized(context, rate))
        {
            return Err("FX精确来源/授权证明损坏".into());
        }
    }
    let unsupported: i64 = db
        .read(|cn| {
            cn.query_row("SELECT count(*) FROM fx_reporting_snapshots", [], |r| {
                r.get(0)
            })
        })
        .map_err(err)?;
    if unsupported != 0 {
        return Err("身份库包含不受支持的组合FX报告".into());
    }
    let rows: Vec<(String, String, Vec<u8>, String)> = db
        .read(|cn| {
            cn.prepare(
                "SELECT id,owner,body,sha256 FROM financial_summary_snapshots ORDER BY rowid",
            )?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect()
        })
        .map_err(err)?;
    for (id, binding, b, h) in &rows {
        let saved: Frozen = serde_json::from_slice(b).map_err(crate::parser_feedback::readback)?;
        if id != &saved.id
            || binding != owner
            || saved.owner != owner
            || bytes_hash(b) != *h
            || serde_json::to_vec(&saved).map_err(err)? != *b
            || saved.created_ms < saved.report.query.known_ms
            || serde_json::to_vec(&compute(
                db,
                owner,
                &saved.report.query,
                &saved.report.cursor,
            )?)
            .map_err(err)?
                != serde_json::to_vec(&saved.report).map_err(err)?
        {
            return Err("冻结汇总来源重放不一致".into());
        }
        if let Some(net) = &saved.net_worth {
            if net.version != "book-net-worth-prefix-v1" { return Err("未知净资产冻结版本".into()); }
            let sources = db.read(|cn| Ok(crate::liabilities::sources(cn, owner,
                Some((&net.prefix, saved.created_ms))))).map_err(err)?.map_err(err)?;
            if sources.max_recorded_ms > saved.created_ms
                || serde_json::to_vec(&frozen_net_worth(db, owner, &saved.report, &sources)?).map_err(err)?
                    != serde_json::to_vec(net).map_err(err)? {
                return Err("冻结净资产完整来源重放不一致".into());
            }
        }
    }
    let returns = crate::portfolio_returns::scoped::audit(db, owner)?;
    let scopes = db
        .read(|cn| Ok(crate::fund_portfolio::audit(cn, owner)))
        .map_err(err)??;
    if fx.rates.is_empty()
        && fx.contexts.is_empty()
        && rows.is_empty()
        && scopes.is_empty()
        && returns.is_empty()
    {
        Ok(vec![])
    } else {
        let mut bytes = serde_json::to_vec(&(fx, rows)).map_err(err)?;
        if !scopes.is_empty() {
            bytes.extend(serde_json::to_vec(&("fund-portfolio-scopes-v1", scopes)).map_err(err)?);
        }
        if !returns.is_empty() {
            bytes.extend(
                serde_json::to_vec(&("identity-portfolio-returns-v1", returns)).map_err(err)?,
            );
        }
        Ok(bytes)
    }
}
/// Returns one owner-bound frozen summary only after the whole frozen-summary
/// history has replayed successfully.  Consumers must not deserialize a row
/// directly, because the row body alone is not evidence that its captured
/// ledger, market and FX prefixes are still reproducible.
pub(crate) fn load_frozen(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<Frozen, String> {
    audit(db, owner)?;
    let body: Vec<u8> = db
        .read(|cn| {
            cn.query_row(
                "SELECT body FROM financial_summary_snapshots WHERE owner=?1 AND id=?2",
                params![owner, id],
                |r| r.get(0),
            )
        })
        .map_err(err)?;
    let saved: Frozen = serde_json::from_slice(&body).map_err(crate::parser_feedback::readback)?;
    if saved.id != id || saved.owner != owner {
        return Err("冻结汇总身份或标识不一致".into());
    }
    Ok(saved)
}
fn frozen_net_worth(db: &EncryptedDatabase, owner: &str, assets: &Report,
    sources: &crate::liabilities::Sources) -> Result<FrozenNetWorth, String> {
    let version = "book-net-worth-prefix-v1".to_string();
    let report = compute_net_worth(db, owner, assets, Some(sources))?;
    let fingerprint = bytes_hash(&serde_json::to_vec(&(&version, &sources.prefix, &report)).map_err(err)?);
    Ok(FrozenNetWorth { version, prefix: sources.prefix.clone(), report, fingerprint })
}
impl<K: KeyRepository> Ledger<K> {
    pub fn summary_fx_sources(&mut self, report: &Report) -> Result<Vec<FxSourceDetail>, String> {
        let replay = compute(self.vault.database(), &self.owner, &report.query, &report.cursor)?;
        if serde_json::to_vec(&replay).map_err(err)? != serde_json::to_vec(report).map_err(err)? {
            return Err("组合汇总来源与当前身份不匹配".into());
        }
        let mut used = std::collections::BTreeSet::new();
        let mut collect = |conversion: &Option<Conversion>| {
            if let Some(conversion) = conversion.as_ref().filter(|value| value.amount.is_some()) {
                used.extend(conversion.context_ids.iter().cloned());
            }
        };
        for row in &report.rows {
            collect(&row.converted_cash);
            collect(&row.converted_holdings);
            collect(&row.converted_term_deposit_principal);
        }
        if let Some(portfolio) = &report.fund_portfolio {
            for row in &portfolio.rows { collect(&row.converted); }
        }
        let fx = fx_inputs(self.vault.database(), &self.owner, &report.cursor)?;
        used.into_iter().map(|id| {
            let context = fx.contexts.iter().find(|c| c.id == id && c.owner == self.owner)
                .ok_or("FX上下文不属于当前身份或来源前缀")?;
            let rate = fx.rates.iter().find(|r| r.id == context.observation_id)
                .ok_or("FX观测来源缺失")?;
            if !authorized(context, rate) { return Err("FX本地授权或原始证据无法核验".into()); }
            let proof: PermissionProof = serde_json::from_str(&context.evidence).map_err(err)?;
            Ok(FxSourceDetail {
                observation_id: rate.id.clone(), context_id: context.id.clone(),
                base: rate.base_currency.clone(), quote: rate.quote_currency.clone(),
                rate: rate.rate, effective_ms: rate.effective_ms, recorded_ms: rate.recorded_ms,
                source: rate.source.clone(),
                status: format!("{}_local_declaration", serde_json::to_value(rate.status).map_err(err)?.as_str().ok_or("FX状态无效")?),
                market_date: context.market_date.clone(), timezone: context.timezone.clone(),
                session: context.session, raw_sha256: proof.sha256,
                local_use_declared: proof.local_use_declared, reason: proof.reason,
            })
        }).collect()
    }
}
fn compute_net_worth(db: &EncryptedDatabase, owner: &str, assets: &Report,
    sources: Option<&crate::liabilities::Sources>) -> Result<NetWorthReport, String> {
        use nanfeng_core::{cash_projection::BusinessPoint, liabilities::{self as core, LiabilitySpec}};
        let q = &assets.query;
        let fx = fx_inputs(db, owner, &assets.cursor)?;
        let mut rows = Vec::with_capacity(assets.rows.len());
        for asset in &assets.rows {
            let context = AccountContext { owner: owner.into(), account: asset.account.clone(), currency: asset.currency.clone() };
            let history_events = match sources {
                Some(s) => s.history.iter().filter(|e| e.context == context).cloned().collect(),
                None => crate::liabilities::list_history(db, &context).map_err(err)?,
            };
            let known_history: Vec<_> = history_events.into_iter().filter(|event| event.recorded_ms <= q.known_ms).collect();
            let mut row = NetWorthRow { account: asset.account.clone(), label: asset.label.clone(), currency: asset.currency.clone(),
                outstanding_principal: None, accrued_interest: None, liability_balance: None,
                converted_liability: None, history_event_id: None,
                liability_event_ids: vec![], issue: None };
            match core::resolve_history(&known_history, &context, q.known_ms) {
            Ok(Some(history)) => {
                row.history_event_id = known_history.last().map(|event| event.id.clone());
                let events = match sources {
                    Some(s) => s.events.iter().filter(|e| e.context == context).cloned().collect(),
                    None => crate::liabilities::list(db, &context).map_err(err)?,
                };
                let spec = LiabilitySpec { context, history: Some(history),
                    to: BusinessPoint { effective_ms: q.at_ms, order: u32::MAX, order_domain: "net-worth-current-read-v1".into() },
                    known_ms: q.known_ms };
                match core::project(&events, &spec) {
                    Ok(projection) => {
                        row.outstanding_principal = Some(projection.outstanding_principal);
                        row.accrued_interest = Some(projection.accrued_interest);
                        row.liability_event_ids = projection.steps.iter().map(|step| step.event_id.clone()).collect();
                        match projection.outstanding_principal.checked_add_exact(projection.accrued_interest) {
                            Ok(balance) => {
                                row.liability_balance = Some(balance);
                                let converted = conversion(&fx, owner, &asset.currency, balance, q);
                                if converted.amount.is_none() { row.issue = Some("liability_fx_missing_or_invalid".into()); }
                                row.converted_liability = Some(converted);
                            }
                            Err(_) => row.issue = Some("liability_decimal_limit".into()),
                        }
                    }
                    Err(_) => row.issue = Some("liability_projection_invalid".into()),
                }
            }
            Ok(None) => row.issue = Some("liability_history_missing".into()),
            Err(_) => row.issue = Some("liability_history_invalid".into()),
            }
            rows.push(row);
        }
        let liability_values: Option<Vec<D>> = rows.iter().map(|row| row.converted_liability.as_ref()?.amount).collect();
        let liability_total = liability_values.and_then(|values| D::checked_sum_exact(&values).ok());
        let net_assets = assets.total.zip(liability_total).and_then(|(value, debt)| value.checked_sub_exact(debt).ok());
        Ok(NetWorthReport { currency: q.currency.clone(), at_ms: q.at_ms, known_ms: q.known_ms,
            asset_fingerprint: assets.fingerprint.clone(), asset_total: assets.total,
            liability_total, net_assets, status: if net_assets.is_some() { "book_estimate" } else { "partial_unknown" }.into(), rows })
    }
impl<K: KeyRepository> Ledger<K> {
    pub fn reporting_net_worth(&mut self, assets: &Report) -> Result<NetWorthReport, String> {
        compute_net_worth(self.vault.database(), &self.owner, assets, None)
    }
    /// Capture both domains under a single Deferred database read snapshot.
    pub fn net_worth_preview(&mut self, q: &Query) -> Result<(Report, FrozenNetWorth), String> {
        let db = self.vault.database();
        db.read(|cn| {
            let tx = if cn.is_autocommit() { Some(cn.unchecked_transaction()?) } else { None };
            let result = (|| {
                let cursor = capture_query(db, &self.owner, q)?;
                let assets = compute(db, &self.owner, q, &cursor)?;
                let sources = crate::liabilities::sources(cn, &self.owner, None).map_err(err)?;
                let net = frozen_net_worth(db, &self.owner, &assets, &sources)?;
                Ok((assets, net))
            })();
            if let Some(tx) = tx { tx.commit()?; }
            Ok(result)
        }).map_err(err)?
    }
    pub fn freeze_net_worth(&mut self, q: &Query, expected_assets: &str, expected_net: &str, now: i64) -> Result<Frozen, String> {
        self.financial_writable()?;
        let db = self.vault.database();
        db.read(|cn| {
            let tx = rusqlite::Transaction::new_unchecked(cn, rusqlite::TransactionBehavior::Immediate)?;
            let result = (|| {
                // Recompute both canonical sources while holding the write lock.
                let cursor = capture_query(db, &self.owner, q)?;
                let report = compute(db, &self.owner, q, &cursor)?;
                let sources = crate::liabilities::sources(&tx, &self.owner, None).map_err(err)?;
                let net = frozen_net_worth(db, &self.owner, &report, &sources)?;
                if report.fingerprint != expected_assets || net.fingerprint != expected_net
                    || now < q.known_ms || sources.max_recorded_ms > now {
                    return Err("资产或负债来源已变化，请重新审阅再冻结".into());
                }
                let saved = Frozen { id: KeyId::generate().map_err(err)?.to_string(), owner: self.owner.clone(),
                    created_ms: now, report, net_worth: Some(net) };
                let b = serde_json::to_vec(&saved).map_err(err)?;
                tx.execute("INSERT INTO financial_summary_snapshots VALUES(?1,?2,?3,?4)",
                    params![saved.id, saved.owner, b, bytes_hash(&b)]).map_err(err)?;
                Ok(saved)
            })();
            if result.is_ok() { tx.commit()?; }
            Ok(result)
        }).map_err(err)?
    }
    pub fn summary_by_id(&mut self, id: &str) -> Result<Frozen, String> {
        load_frozen(self.vault.database(), &self.owner, id)
    }
    pub fn reporting_summary(&mut self, q: &Query) -> Result<Report, String> {
        let c = capture_query(self.vault.database(),&self.owner,q)?;
        compute(self.vault.database(), &self.owner, q, &c)
    }
    pub fn freeze_summary(
        &mut self,
        q: &Query,
        expected: &str,
        now: i64,
    ) -> Result<Frozen, String> {
        self.financial_writable()?;
        let report = self.reporting_summary(q)?;
        if report.fingerprint != expected || now < q.known_ms {
            return Err("来源已变化，请重读再冻结".into());
        }
        let saved = Frozen {
            id: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            created_ms: now,
            report,
            net_worth: None,
        };
        let b = serde_json::to_vec(&saved).map_err(err)?;
        self.vault
            .database()
            .write(|tx| {
                tx.execute(
                    "INSERT INTO financial_summary_snapshots VALUES(?1,?2,?3,?4)",
                    params![saved.id, saved.owner, b, bytes_hash(&b)],
                )?;
                Ok(())
            })
            .map_err(err)?;
        Ok(saved)
    }
    pub fn summary_history(&mut self) -> Result<Vec<Frozen>, String> {
        audit(self.vault.database(), &self.owner)?;
        let b:Vec<Vec<u8>>=self.vault.database().read(|cn|cn.prepare("SELECT body FROM financial_summary_snapshots WHERE owner=?1 ORDER BY rowid DESC LIMIT 20")?.query_map([&self.owner],|r|r.get(0))?.collect()).map_err(err)?;
        b.into_iter()
            .map(|v| serde_json::from_slice(&v).map_err(crate::parser_feedback::readback))
            .collect()
    }
    pub fn fx_archive_receipt(&mut self,raw:&[u8],reason:String,since_ms:i64,now:i64)->Result<FxArchiveReceipt,String> {
        if raw.len()>1024||reason.trim().is_empty()||reason.len()>256||since_ms<0||since_ms>now {return Err("FX回执查询参数无效".into())}
        let contexts=fx_reporting::owned_contexts_since(self.vault.database(),&self.owner,since_ms).map_err(err)?;
        let hash=bytes_hash(raw);
        let mut matches=Vec::new();
        for context in contexts {
            if context.owner!=self.owner||context.confirmed_by!=self.owner {return Err("FX回执身份不匹配".into())}
            let proof:PermissionProof=serde_json::from_str(&context.evidence).map_err(err)?;
            if proof.sha256==hash&&proof.raw.as_bytes()==raw&&proof.local_use_declared&&proof.reason==reason {matches.push(context)}
        }
        if matches.len()>1 {return Err("FX回执存在多个内容一致的新记录，须核对来源，禁止重复归档".into())}
        let found=matches.pop();
        Ok(FxArchiveReceipt {command_id:None,terminal:false,context_id:found.as_ref().map(|context|context.id.clone()),observation_id:found.as_ref().map(|context|context.observation_id.clone()),raw_sha256:hash,reason,absent:found.is_none()})
    }
    pub fn fx_archive_history(&mut self, since_ms: i64, now: i64) -> Result<FxArchiveHistory, String> {
        if since_ms < 0 || since_ms > now { return Err("FX历史起点无效".into()); }
        let contexts = fx_reporting::owned_contexts_since(self.vault.database(), &self.owner, since_ms).map_err(err)?;
        let mut records = Vec::new();
        for context in contexts {
            let observation = fx_rates::find(self.vault.database(), &context.observation_id).map_err(err)?
                .ok_or("FX历史观测缺失")?;
            if context.owner != self.owner || context.confirmed_by != self.owner || !authorized(&context, &observation) {
                return Err("FX历史身份、授权或原文件无法核实".into());
            }
            let proof: PermissionProof = serde_json::from_str(&context.evidence).map_err(err)?;
            records.push(FxArchiveRecord { context, observation, raw: proof.raw, raw_sha256: proof.sha256,
                reason: proof.reason, local_use_declared: proof.local_use_declared });
        }
        Ok(FxArchiveHistory { owner: self.owner.clone(), since_ms, records })
    }
    pub fn archive_fx_file(
        &mut self,
        raw: &[u8],
        reason: String,
        authorized_local: bool,
        now: i64,
    ) -> Result<FxContext, String> {
        self.financial_writable()?;
        if !authorized_local || raw.len() > 1024 || reason.trim().is_empty() || reason.len() > 256 {
            return Err("需要本地使用授权、原因及至多1KiB的FX协议文件".into());
        }
        let w: FxFile = serde_json::from_slice(raw).map_err(err)?;
        let rate = FxRateObservation {
            id: KeyId::generate().map_err(err)?.to_string(),
            base_currency: w.base,
            quote_currency: w.quote,
            rate: w.rate,
            effective_ms: w.effective_ms,
            recorded_ms: now,
            source: w.source.clone(),
            semantic_version: "identity-local-fx-file-v1".into(),
            status: w.status,
        };
        let evidence = serde_json::to_string(&PermissionProof {
            raw: String::from_utf8(raw.to_vec()).map_err(err)?,
            sha256: bytes_hash(raw),
            local_use_declared: true,
            reason,
        })
        .map_err(err)?;
        let context = FxContext {
            id: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            observation_id: rate.id.clone(),
            timezone: w.timezone,
            utc_offset_minutes: w.offset,
            market_date: w.market_date,
            session: w.session,
            source: w.source,
            evidence,
            confirmed_by: self.owner.clone(),
            recorded_ms: now,
        };
        let actor = nanfeng_core::portfolio_projection::ProjectionActor::Human {
            user_id: self.owner.clone(),
        };
        self.vault
            .database()
            .write_domain(|tx| {
                fx_rates::save_tx(tx, &rate).map_err(|e| Error::Invalid(err(e)))?;
                fx_reporting::save_context_tx(tx, &context, &actor)
                    .map_err(|e| Error::Invalid(err(e)))?;
                Ok::<_, Error>(())
            })
            .map_err(err)?;
        Ok(context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_cursor_without_disclosures_keeps_its_canonical_bytes() {
        let original=br#"{"accounts":0,"trades":0,"listings":0,"market":0,"decisions":0,"fx":0,"contexts":0,"cash":{},"term_deposits":0,"term_settlements":0,"term_maturity_revisions":0,"term_settlement_revisions":0}"#;
        let cursor:Cursor=serde_json::from_slice(original).unwrap();
        assert!(cursor.fund_disclosures.is_none());
        assert_eq!(serde_json::to_vec(&cursor).unwrap(),original);
    }
    #[test]
    fn old_catalog_audit_is_readonly_then_explicit_migration() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = EncryptedDatabase::create(
            &dir.path().join("old.db"),
            Some(&crate::vault::DatabaseKey::from_bytes([46; 32])),
        )
        .unwrap();
        let migrations = crate::ledger_workflow::financial_migrations();
        db.migrate(&migrations[..12]).unwrap();
        let before: i64 = db
            .read(|cn| cn.query_row("SELECT count(*) FROM sqlite_schema", [], |r| r.get(0)))
            .unwrap();
        assert!(
            audit(&db, "11111111111111111111111111111111")
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            before,
            db.read(
                |cn| cn.query_row("SELECT count(*) FROM sqlite_schema", [], |r| r
                    .get::<_, i64>(0))
            )
            .unwrap()
        );
        db.migrate(&migrations).unwrap();
        assert!(
            audit(&db, "11111111111111111111111111111111")
                .unwrap()
                .is_empty()
        );
    }
    #[test]
    fn foreign_semantics_cannot_become_local_permission() {
        let owner = "11111111111111111111111111111111";
        let rate = FxRateObservation {
            id: "22222222222222222222222222222222".into(),
            base_currency: "USD".into(),
            quote_currency: "EUR".into(),
            rate: Some("0.9".parse().unwrap()),
            effective_ms: 100,
            recorded_ms: 110,
            source: "existing canonical source".into(),
            semantic_version: "v1".into(),
            status: FxStatus::Official,
        };
        let context = FxContext {
            id: "33333333333333333333333333333333".into(),
            owner: owner.into(),
            observation_id: rate.id.clone(),
            timezone: "UTC".into(),
            utc_offset_minutes: 0,
            market_date: "1970-01-01".into(),
            session: MarketSessionStatus::Trading,
            source: rate.source.clone(),
            evidence: "other module human evidence".into(),
            confirmed_by: owner.into(),
            recorded_ms: 110,
        };
        let fx = FxInputs {
            rates: vec![rate],
            contexts: vec![context],
        };
        let q = Query {
            currency: "EUR".into(),
            at_ms: 150,
            known_ms: 200,
            market_offset: 0,
            market_max_age: 1000,
            fx_max_age: 1000,
            valuation_policy: Default::default(),
            fund_scope: None,
        };
        let c = conversion(&fx, owner, "USD", "100".parse().unwrap(), &q);
        assert!(c.amount.is_none());
        assert_eq!(
            c.issue.as_deref(),
            Some("fx_local_permission_or_exact_file_proof_missing")
        );
        assert!(
            conversion(
                &fx,
                "44444444444444444444444444444444",
                "USD",
                "100".parse().unwrap(),
                &q
            )
            .amount
            .is_none()
        );
    }
}
