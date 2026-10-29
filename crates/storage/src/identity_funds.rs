//! Identity-local source workflow; canonical fund modules own financial semantics.
use crate::{
    credentials::{KeyId, KeyRepository},
    fund_platform_profiles as profiles, fund_reconciliation as reconciliation,
    fund_statement_snapshots as statements,
    ledger_workflow::Ledger,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    decimal::DecimalValue as D,
    fund_platforms::{
        FundPlatform as Platform, FundPlatformCapability as Capability,
        FundPlatformProfile as Profile,
    },
    fund_reconciliation::{FundSnapshotStatus, FundStatementSnapshot as Statement},
    research::bytes_hash,
    securities::{IdentityEvidence, Instrument, InstrumentKind, ListingVersion, LocalCatalog, SymbolPeriod},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
pub const SCHEMA: &str = include_str!("identity_funds.sql");
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|x| x.to_string()).map_err(err)
}
fn key(v: &impl Serialize) -> String {
    bytes_hash(&serde_json::to_vec(v).expect("serializable identifiers"))[..32].into()
}
fn tag(p: Platform) -> String {
    serde_json::to_value(p).unwrap().as_str().unwrap().into()
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wire {
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_reference: Option<OriginalReference>,
    pub fund_code: String,
    pub currency: String,
    pub scope: String,
    pub shares: D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book_cost: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_basis: Option<String>,
    pub nav: D,
    pub as_of_ms: i64,
    pub nav_date_ms: i64,
    pub disclosure_date_ms: i64,
    pub status: FundSnapshotStatus,
    pub source: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalReference {
    pub original_id: String,
    pub original_sha256: String,
    pub account_reference: String,
    pub locator: String,
    pub reviewed: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct OriginalChoice {
    pub id: String,
    pub sha256: String,
    pub label: String,
    pub published_ms: i64,
    pub collected_ms: i64,
    pub format: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct OriginalPage {
    pub rows: Vec<OriginalChoice>,
    pub next_offset: Option<u32>,
}
fn linked_original(cn: &Connection, owner: &str, p: &Profile, w: &Wire, received: i64) -> Result<crate::fund_account_originals::Document, String> {
    let r = w.original_reference.as_ref().ok_or("未关联已归档原件")?;
    if !matches!(w.version, 3 | 4) || w.source_method.as_deref() != Some("manual_transcription")
        || !r.reviewed || r.account_reference != p.account_reference
        || r.locator.trim().is_empty() || r.locator.len() > 800 || r.locator.chars().any(char::is_control)
    { return Err("原件关联须绑定精确基金账户并由本人声明核对位置".into()); }
    let o = crate::fund_account_originals::document(cn, owner, p, &r.original_id)?;
    if !matches!(o.source(), nanfeng_core::research::SourceReference::Archive(_))
        || o.sha256() != r.original_sha256 || o.collected() > received
        || o.published() > w.disclosure_date_ms
    { return Err("原件指纹、归档时间或披露日期与抄录关联不一致".into()); }
    Ok(o)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub id: String,
    pub owner: String,
    pub profile_id: String,
    pub name: String,
    pub raw: Vec<u8>,
    pub raw_sha256: String,
    pub received_ms: i64,
    pub parsed: Option<Wire>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub file_id: String,
    pub snapshot_id: String,
    pub confirmed_by: String,
    pub confirmed_ms: i64,
    pub order_end: i64,
    pub confirmation_end: i64,
    pub statement_end: i64,
    pub report: reconciliation::FundReconciliationReport,
}
#[derive(Clone, Debug, Serialize)]
pub struct PlatformState {
    pub platform: Platform,
    pub configured: bool,
    pub enabled: bool,
    pub connected: bool,
    pub verified: bool,
    pub profile: Option<Profile>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Item {
    pub cost_comparison: Option<nanfeng_core::fund_reconciliation::FundCostComparison>,
    pub account_reference: String,
    pub account_label: String,
    pub account_legacy_unverified: bool,
    pub file: File,
    pub receipt: Option<Receipt>,
    pub current: Option<reconciliation::FundReconciliationReport>,
    pub valuation: Option<Valuation>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Valuation {
    #[serde(flatten)]
    pub value: nanfeng_core::fund_nav::DatedFundValue,
    pub nav: nanfeng_core::fund_nav::FundNavResolution,
    pub pending_orders: usize,
    pub input_fingerprint: String,
}
fn valuation(
    cn: &Connection,
    r: &reconciliation::FundReconciliationReport,
) -> Result<Valuation, String> {
    use nanfeng_core::fund_nav::{
        FundNavKind as K, FundNavObservation as O, FundNavResolution as N,
    };
    let s = &r.snapshot;
    let ids = cn
        .prepare("SELECT id FROM fund_statement_snapshots WHERE catalog=?1 AND fund=?2 ORDER BY id")
        .map_err(err)?
        .query_map(params![s.catalog, s.fund], |r| r.get::<_, String>(0))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let peers = ids
        .iter()
        .map(|id| statements::load_connection(cn, id).map_err(err))
        .collect::<Result<Vec<_>, _>>()?;
    // The selected source supplies the target NAV date. Never substitute a newer date.
    let observations: Vec<O> = peers
        .iter()
        .filter(|p| {
            p.owner == s.owner
                && p.currency == s.currency
                && p.nav_date_ms == s.nav_date_ms
                && p.status == s.status
        })
        .map(|p| O {
            id: p.id.clone(),
            catalog: p.catalog.clone(),
            fund: p.fund.clone(),
            currency: p.currency.clone(),
            kind: if p.status == FundSnapshotStatus::Confirmed {
                K::OfficialDisclosed
            } else {
                K::Estimate
            },
            nav: p.nav,
            nav_date_ms: (p.status == FundSnapshotStatus::Confirmed).then_some(p.nav_date_ms),
            disclosure_date_ms: (p.status == FundSnapshotStatus::Confirmed)
                .then_some(p.disclosure_date_ms),
            collected_ms: p.recorded_ms,
            qdii: false,
            source: p.source.clone(),
            raw_fingerprint: p.evidence_fingerprint.clone(),
            confidence: "source-declared; external unverified; fund type unverified".into(),
        })
        .collect();
    let mut nav = nanfeng_core::fund_nav::resolve(
        &observations,
        &s.catalog,
        &s.fund,
        &s.currency,
        observations
            .iter()
            .map(|v| v.collected_ms)
            .max()
            .unwrap_or(s.recorded_ms),
    );
    if s.status == FundSnapshotStatus::Estimated && observations.iter().any(|v| v.nav != s.nav) {
        nav = N::Unknown {
            reason: "conflicting_estimated_nav".into(),
        };
    }
    let (orders, confirmations) = crate::fund_orders::list_connection(cn).map_err(err)?;
    let lifecycle = nanfeng_core::fund_orders::lifecycle(
        &orders,
        &confirmations,
        &crate::fund_orders::terminations_connection(cn, i64::MAX).map_err(err)?,
        s.as_of_ms,
        nanfeng_core::fund_orders::MAX_TIME_MS,
    )
    .map_err(err)?;
    let pending_orders = orders
        .iter()
        .filter(|o| {
            o.owner == s.owner
                && o.account == s.account
                && o.catalog == s.catalog
                && o.fund == s.fund
                && o.order_date_ms <= s.as_of_ms
                && matches!(
                    lifecycle.get(&o.id),
                    Some(nanfeng_core::fund_orders::OrderLifecycle::Pending)
                )
        })
        .count();
    let conflict = matches!(&r.result,nanfeng_core::fund_reconciliation::FundReconciliation::Unknown{reason}if reason=="conflicting_statements");
    let conflict = conflict
        || peers.iter().any(|p| {
            p.owner == s.owner
                && p.account == s.account
                && p.as_of_ms == s.as_of_ms
                && p.status == FundSnapshotStatus::Confirmed
                && (p.shares != s.shares || p.currency != s.currency)
        });
    let value = nanfeng_core::fund_nav::value_at_statement(
        &r.projection,
        s,
        &nav,
        r.projection_currency.as_deref(),
        pending_orders,
        conflict,
    );
    let input_fingerprint = bytes_hash(
        &serde_json::to_vec(&(
            "identity-fund-dated-value-v1",
            &r.input_fingerprint,
            &observations,
            &orders,
            &confirmations,
        ))
        .map_err(err)?,
    );
    Ok(Valuation {
        value,
        nav,
        pending_orders,
        input_fingerprint,
    })
}

#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub institutions: Vec<crate::fund_institutions::Institution>,
    pub platforms: Vec<PlatformState>,
    pub accounts: Vec<AccountState>,
    pub files: Vec<Item>,
    pub next_cursor: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub struct FileLookup {
    pub item: Option<Item>,
    pub complete: bool,
}

fn item(cn: &Connection, owner: &str, id: &str) -> Result<Item, String> {
    let file = file(cn, owner, id)?;
    let receipt = receipt(cn, owner, &file)?;
    let current = receipt.as_ref().map(|r| reconciliation::source(cn, &r.snapshot_id).map_err(err)).transpose()?;
    let valuation = current.as_ref().map(|r| valuation(cn, r)).transpose()?;
    let cost_comparison = current.as_ref().map(|r| {
        if matches!(&r.result, nanfeng_core::fund_reconciliation::FundReconciliation::Unknown { reason } if reason == "conflicting_statements") {
            nanfeng_core::fund_reconciliation::FundCostComparison::Unknown { reason: "conflicting_statements".into() }
        } else {
            nanfeng_core::fund_reconciliation::reconcile_cost(&r.projection, &r.snapshot, r.projection_currency.as_deref())
        }
    });
    let p = profile(cn, owner, &file.profile_id)?;
    let account_reference = p.account_reference;
    let account_legacy_unverified = p.consent_version == "identity-local-fund-v1";
    let account_label = if account_legacy_unverified { "历史逻辑槽：账户归属待核实".into() }
        else { crate::fund_accounts::read(cn, owner, &account_reference)?.label };
    Ok(Item { cost_comparison, account_reference, account_label, account_legacy_unverified, file: public_file(file), receipt, current, valuation })
}
fn public_file(mut f: File) -> File {
    if let Some(issues) = crate::parser_feedback::safe::<Wire>(&f.raw,"JSON协议解析失败") { f.issues = issues; }
    f
}
#[derive(Clone, Debug, Serialize)]
pub struct AccountState {
    pub account: crate::fund_accounts::Account,
    pub profile: Profile,
}
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error("{0}")]
    Invalid(String),
}
pub(crate) fn bound(cn: &Connection, owner: &str) -> Result<(), String> {
    let actual: String = cn
        .query_row(
            "SELECT owner FROM financial_identity WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .map_err(err)?;
    if actual != owner {
        return Err("基金资料身份不一致".into());
    }
    Ok(())
}
pub(crate) fn profile(cn: &Connection, owner: &str, id: &str) -> Result<Profile, String> {
    let (binding, p): (String, String) = cn
        .query_row(
            "SELECT owner,platform FROM identity_fund_profiles WHERE profile_id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(err)?;
    let v = profiles::read_connection(cn, id).map_err(err)?;
    if binding != owner || p != tag(v.platform) {
        return Err("基金平台版本与身份绑定不一致".into());
    }
    if v.account_reference != key(&(owner, v.platform, "local-fund-account")) {
        let account = crate::fund_accounts::read(cn, owner, &v.account_reference)?;
        if account.platform != v.platform
            || account.created_ms > v.recorded_ms
            || !matches!(v.consent_version.as_str(), "identity-local-fund-account-v2" | "identity-local-fund-account-v3")
            || (v.consent_version == "identity-local-fund-account-v2"
                && v.capabilities != [Capability::ImportFile])
            || (v.consent_version == "identity-local-fund-account-v3"
                && v.capabilities != [Capability::ImportFile, Capability::ManualConfirmation])
        {
            return Err("基金账户与配置绑定不一致".into());
        }
    } else if v.consent_version != "identity-local-fund-v1"
        || v.capabilities != [Capability::ImportFile]
    {
        return Err("历史基金逻辑槽版本无效".into());
    }
    Ok(v)
}
pub(crate) fn latest(cn: &Connection, owner: &str, p: Platform) -> Result<Option<Profile>, String> {
    latest_account(cn, owner, p, &key(&(owner, p, "local-fund-account")))
}
pub(crate) fn latest_account(
    cn: &Connection,
    owner: &str,
    p: Platform,
    account: &str,
) -> Result<Option<Profile>, String> {
    let ids:Vec<String>=cn.prepare("SELECT profile_id FROM identity_fund_profiles WHERE owner=?1 AND platform=?2 ORDER BY rowid DESC").map_err(err)?.query_map(params![owner,tag(p)],|r|r.get(0)).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
    for id in ids {
        let v = profile(cn, owner, &id)?;
        if v.account_reference == account {
            return Ok(Some(v));
        }
    }
    Ok(None)
}
fn parse(
    cn: &Connection,
    raw: &[u8],
    owner: &str,
    p: &Profile,
    file_id: &str,
    received: i64,
) -> (Option<Wire>, Vec<String>) {
    let w: Wire = match serde_json::from_slice(raw) {
        Ok(v) => v,
        Err(e) => return (None, vec![format!("JSON协议解析失败：第{}行，第{}列；请核对字段类型与格式。", e.line(), e.column())]),
    };
    let mut issues = vec![];
    if !matches!((w.version, w.source_method.as_deref(), w.original_reference.is_some()), (1, None, false) | (2, Some("manual_transcription"), false) | (3, Some("manual_transcription"), true) | (4, Some("manual_transcription"), _))
        || w.scope != "single_fund_position"
        || w.fund_code.is_empty()
        || w.fund_code.len() > 32
        || !w
            .fund_code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        issues.push("版本、单基金范围或本地基金标识无效".into())
    }
    if (w.version == 4 && (w.book_cost.is_none() || w.cost_basis.as_deref() != Some("remaining_book_cost")))
        || (w.version != 4 && (w.book_cost.is_some() || w.cost_basis.is_some())) {
        issues.push("来源成本须用v4明确剩余账面成本口径，不能将累计投入或市值当作成本".into());
    }
    if w.version == 3 || w.original_reference.is_some() {
        if let Err(e) = linked_original(cn, owner, p, &w, received) { issues.push(e); }
    }
    let s = statement(&w, owner, p, file_id, &bytes_hash(raw), received);
    if s.validate().is_err() {
        issues.push("份额/净值、币种、截止/净值/披露日期或来源无效".into())
    }
    (Some(w), issues)
}
fn statement(w: &Wire, owner: &str, p: &Profile, file_id: &str, hash: &str, now: i64) -> Statement {
    Statement {
        id: file_id.into(),
        owner: owner.into(),
        account: p.account_reference.clone(),
        catalog: key(&(owner, "local-fund-catalog")),
        fund: key(&(p.platform, &w.fund_code)),
        currency: w.currency.clone(),
        profile_id: p.id.clone(),
        capability: if w.version >= 2 { Capability::ManualConfirmation } else { Capability::ImportFile },
        reviewer: Some(owner.into()),
        source: w.source.clone(),
        source_dedup: hash.into(),
        evidence_fingerprint: hash.into(),
        as_of_ms: w.as_of_ms,
        shares: w.shares,
        book_cost: w.book_cost,
        nav: w.nav,
        nav_date_ms: w.nav_date_ms,
        disclosure_date_ms: w.disclosure_date_ms,
        recorded_ms: now,
        status: w.status,
    }
}
fn listing_id(s: &Statement) -> String {
    key(&(s.catalog.as_str(), s.fund.as_str(), "identity-fund-listing-v1"))
}
fn local_statement_symbol(cn: &Connection, w: &Wire, s: &Statement) -> Result<String, String> {
    let p = profile(cn, &s.owner, &s.profile_id)?;
    if s.fund != key(&(p.platform, &w.fund_code)) || s.account != p.account_reference {
        return Err("基金声明与平台来源身份不一致".into());
    }
    Ok(format!("local:{}:{}", tag(p.platform), w.fund_code))
}
fn has_statement_security_identity(
    cn: &Connection,
    w: &Wire,
    s: &Statement,
) -> Result<bool, String> {
    let local_symbol = local_statement_symbol(cn, w, s)?;
    let Ok(book) = crate::securities::load_book(cn, &s.catalog).map_err(err) else {
        return Ok(false);
    };
    let snapshot = book.snapshot();
    let instrument = snapshot
        .instruments
        .iter()
        .find(|instrument| instrument.id == s.fund);
    let listing = snapshot
        .listing_versions
        .iter()
        .find(|listing| listing.id == listing_id(s));
    Ok(matches!(instrument, Some(instrument) if instrument.kind == InstrumentKind::FundUnit)
        && s.capability == if w.version >= 2 { Capability::ManualConfirmation } else { Capability::ImportFile }
        && matches!(listing, Some(listing)
            if listing.instrument == s.fund
                && listing.venue == "FUND"
                && listing.currency == s.currency
                && listing.timezone == "Asia/Shanghai"
                && listing.periods.iter().any(|period| period.symbol == w.fund_code || period.symbol == local_symbol)))
}
fn ensure_statement_security_identity(
    cn: &Connection,
    f: &File,
    w: &Wire,
    s: &Statement,
) -> Result<(), String> {
    crate::securities::create_catalog_tx(
        cn,
        LocalCatalog {
            id: s.catalog.clone(),
            label: "本地基金声明证券身份（未联网核验）".into(),
        },
    )
    .map_err(err)?;
    if has_statement_security_identity(cn, w, s)? {
        return Ok(());
    }
    let snapshot = crate::securities::load_book(cn, &s.catalog)
        .map_err(err)?
        .snapshot();
    if let Some(instrument) = snapshot
        .instruments
        .iter()
        .find(|instrument| instrument.id == s.fund)
    {
        if instrument.kind != InstrumentKind::FundUnit {
            return Err("基金声明对应的本地证券身份不是 FundUnit，不能覆盖".into());
        }
    }
    if snapshot
        .listing_versions
        .iter()
        .any(|listing| listing.instrument == s.fund && listing.id != listing_id(s))
    {
        return Err("基金声明已有非标准 Listing，不能自动覆盖".into());
    }
    let evidence = key(&(f.id.as_str(), "identity-fund-security-evidence-v1"));
    crate::securities::save_evidence_tx(
        cn,
        IdentityEvidence {
            catalog: s.catalog.clone(),
            id: evidence.clone(),
            source: "identity-fund-statement".into(),
            record_key: f.id.clone(),
            source_version: "v1".into(),
            raw: f.raw.clone(),
            recorded_ms: s.recorded_ms,
        },
    )
    .map_err(err)?;
    if snapshot
        .instruments
        .iter()
        .all(|instrument| instrument.id != s.fund)
    {
        crate::securities::save_instrument_tx(
            cn,
            Instrument {
                catalog: s.catalog.clone(),
                id: s.fund.clone(),
                kind: InstrumentKind::FundUnit,
                name: format!("基金份额 {}", w.fund_code),
                evidence: evidence.clone(),
                recorded_ms: s.recorded_ms,
            },
        )
        .map_err(err)?;
    }
    if snapshot
        .listing_versions
        .iter()
        .all(|listing| listing.id != listing_id(s))
    {
        crate::securities::save_listing_tx(
            cn,
            ListingVersion {
                catalog: s.catalog.clone(),
                id: listing_id(s),
                instrument: s.fund.clone(),
                venue: "FUND".into(),
                currency: s.currency.clone(),
                timezone: "Asia/Shanghai".into(),
                revision: 1,
                periods: vec![SymbolPeriod {
                    symbol: local_statement_symbol(cn, w, s)?,
                    from_ms: s.as_of_ms,
                    to_ms: None,
                }],
                evidence,
                reason: "已确认本地基金声明；符号为平台本地命名空间，未联网核验基金身份或行情。".into(),
                recorded_ms: s.recorded_ms,
            },
        )
        .map_err(err)?;
    }
    has_statement_security_identity(cn, w, s)?.then_some(()).ok_or_else(|| {
        "基金声明未能建立可审计的 FundUnit 与 Listing 身份".into()
    })
}
pub(crate) fn file(cn: &Connection, owner: &str, id: &str) -> Result<File, String> {
    let (binding, p, raw_hash, b, h): (String, String, String, Vec<u8>, String) = cn
        .query_row(
            "SELECT owner,profile_id,raw_sha256,body,sha256 FROM identity_fund_files WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .map_err(err)?;
    let f: File = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
    let p = profile(cn, owner, &p)?;
    let (parsed, issues) = parse(cn, &f.raw, owner, &p, id, f.received_ms);
    if binding != owner
        || f.owner != owner
        || f.id != id
        || f.profile_id != p.id
        || bytes_hash(&b) != h
        || serde_json::to_vec(&f).map_err(err)? != b
        || raw_hash != f.raw_sha256
        || bytes_hash(&f.raw) != raw_hash
        || serde_json::to_value(&parsed).map_err(err)?
            != serde_json::to_value(&f.parsed).map_err(err)?
        || !crate::parser_feedback::matches::<Wire>(&f.raw, &f.issues, &issues, "JSON协议解析失败: ")
        || f.received_ms < p.recorded_ms
        || !p.authorizes(Capability::ImportFile)
    {
        return Err("基金原始资料或配置证据损坏".into());
    }
    Ok(f)
}
pub(crate) fn max(cn: &Connection, table: &str) -> Result<i64, String> {
    cn.query_row(
        &format!("SELECT COALESCE(max(rowid),0) FROM {table}"),
        [],
        |r| r.get(0),
    )
    .map_err(err)
}
pub(crate) fn receipt(cn: &Connection, owner: &str, f: &File) -> Result<Option<Receipt>, String> {
    let row:Option<(String,String,i64,Vec<u8>,String)>=cn.query_row("SELECT snapshot_id,confirmed_by,confirmed_ms,body,sha256 FROM identity_fund_receipts WHERE file_id=?1",[&f.id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).optional().map_err(err)?;
    let Some((id, by, time, b, h)) = row else {
        return Ok(None);
    };
    let r: Receipt = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
    let p = profile(cn, owner, &f.profile_id)?;
    let w = f.parsed.as_ref().ok_or("确认收据缺解析资料")?;
    if !f.issues.is_empty()
        || r.file_id != f.id
        || r.snapshot_id != id
        || id != f.id
        || by != owner
        || r.confirmed_by != owner
        || time != r.confirmed_ms
        || time < f.received_ms
        || bytes_hash(&b) != h
        || serde_json::to_vec(&r).map_err(err)? != b
        || statements::load_connection(cn, &id).map_err(err)?
            != statement(w, owner, &p, &id, &f.raw_sha256, time)
    {
        return Err("基金确认收据或规范快照损坏".into());
    }
    for (t, n) in [
        ("fund_orders", r.order_end),
        ("fund_order_confirmations", r.confirmation_end),
        ("fund_statement_snapshots", r.statement_end),
    ] {
        if n < 0 || n > max(cn, t)? {
            return Err("基金冻结前缀无效".into());
        }
    }
    let historical = reconciliation::source_prefix_terminations(
        cn,
        &id,
        r.order_end,
        r.confirmation_end,
        r.statement_end,
        &r.report.version,
        r.report.termination_end,
    )
    .map_err(err)?;
    if historical != r.report {
        return Err("基金历史对账重放不一致".into());
    }
    Ok(Some(r))
}
pub(crate) fn audit_connection(cn: &Connection, owner: &str) -> Result<Vec<u8>, String> {
    bound(cn, owner)?;
    // Validate display metadata independently; never change historical financial audit bytes.
    crate::fund_institutions::list(cn,owner)?;
    let cash_sources=crate::fund_account_cash::audit_connection(cn,owner)?;
    let pending_sources=crate::fund_pending_source::audit_connection(cn,owner)?;
    let redemption_sources=crate::fund_pending_redemption_source::audit_connection(cn,owner)?;
    let actual_sources=crate::fund_settlement_source::audit_connection(cn,owner)?;
    let distribution_sources=crate::fund_distribution_entitlements::audit_connection(cn,owner)?;
    let installed: bool = cn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='identity_fund_files')",
            [],
            |r| r.get(0),
        )
        .map_err(err)?;
    let originals = crate::fund_account_originals::audit(cn, owner)?;
    if !installed {
        if !originals.is_empty() { return Err("账户原件缺少基金账户所有者".into()); }
        return Ok(vec![]);
    }
    let (pcount, pbytes) = profiles::audit_facts(cn).map_err(err)?;
    let ids: Vec<String> = cn
        .prepare("SELECT profile_id FROM identity_fund_profiles ORDER BY rowid")
        .map_err(err)?
        .query_map([], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    if ids.len() as u64 != pcount {
        return Err("存在未绑定的基金平台资料".into());
    }
    for id in &ids {
        profile(cn, owner, id)?;
    }
    let orders = crate::fund_orders::audit_facts(cn).map_err(err)?;
    let (order_rows, _) = crate::fund_orders::list_connection(cn).map_err(err)?;
    for o in order_rows {
        let p = profile(
            cn,
            owner,
            o.profile_id.as_deref().ok_or("基金订单缺平台版本")?,
        )?;
        if o.owner != owner || o.account != p.account_reference {
            return Err("基金订单身份或账户不一致".into());
        }
    }
    let (scount, sbytes) = statements::audit_facts(cn).map_err(err)?;
    let ids: Vec<String> = cn
        .prepare("SELECT id FROM identity_fund_files ORDER BY rowid")
        .map_err(err)?
        .query_map([], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let mut records = vec![];
    let mut receipts = 0;
    for id in ids {
        let f = file(cn, owner, &id)?;
        let r = receipt(cn, owner, &f)?;
        if let Some(receipt) = &r {
            let w = f.parsed.as_ref().ok_or("基金确认收据缺解析资料")?;
            let s = statements::load_connection(cn, &receipt.snapshot_id).map_err(err)?;
            if !has_statement_security_identity(cn, w, &s)? {
                return Err("已确认基金声明缺少 FundUnit 或 Listing 身份".into());
            }
            receipts += 1
        }
        records.push((f, r));
    }
    let rcount: i64 = cn
        .query_row("SELECT count(*) FROM identity_fund_receipts", [], |r| {
            r.get(0)
        })
        .map_err(err)?;
    if receipts != scount || receipts != rcount as u64 {
        return Err("基金规范快照与原文收据不完整".into());
    }
    let accounts = crate::fund_accounts::list(cn, owner)?;
    for a in &accounts {
        if latest_account(cn, owner, a.platform, &a.id)?.is_none() {
            return Err("基金账户缺少配置版本".into());
        }
    }
    if pcount == 0
        && records.is_empty()
        && orders.orders == 0
        && orders.confirmations == 0
        && accounts.is_empty() && originals.is_empty()
    {
        return Ok(vec![]);
    }
    let mut bytes =
        serde_json::to_vec(&(pbytes, sbytes, orders.canonical, records)).map_err(err)?;
    if !accounts.is_empty() {
        bytes.extend(serde_json::to_vec(&("explicit-fund-accounts-v1", accounts)).map_err(err)?);
    }
    bytes.extend(originals);
    bytes.extend(cash_sources);
    bytes.extend(pending_sources);
    bytes.extend(redemption_sources);
    bytes.extend(actual_sources);
    bytes.extend(distribution_sources);
    Ok(bytes)
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    db.read(|cn| Ok(audit_connection(cn, owner))).map_err(err)?
}
impl<K: KeyRepository> Ledger<K> {
    pub fn configure_fund_account(
        &mut self,
        platform: Platform,
        account_id: Option<String>,
        label: String,
        enabled: bool,
        reason: String,
        confirmed: bool,
        now: i64,
    ) -> Result<Profile, String> {
        self.configure_fund_account_inner(platform,account_id,label,enabled,reason,confirmed,now,None)
    }
    pub fn configure_fund_institution_account(&mut self,platform:Platform,registration:crate::fund_institutions::Registration,label:String,enabled:bool,reason:String,confirmed:bool,now:i64)->Result<Profile,String>{
        self.configure_fund_account_inner(platform,None,label,enabled,reason,confirmed,now,Some(registration))
    }
    fn configure_fund_account_inner(&mut self,platform:Platform,account_id:Option<String>,label:String,enabled:bool,reason:String,confirmed:bool,now:i64,registration:Option<crate::fund_institutions::Registration>)->Result<Profile,String>{
        self.financial_writable()?;
        if !confirmed {
            return Err("需要明确确认本地基金账户及配置".into());
        }
        let owner = self.owner.clone();
        let profile_id = id()?;
        let new_id = if account_id.is_none() {
            Some(id()?)
        } else {
            None
        };
        self.vault
            .database()
            .write_domain(|tx| {
                let action = (|| {
                    bound(tx, &owner)?;
                    crate::fund_institutions::ensure(tx,&owner,platform,registration.as_ref(),now)?;
                    let account = if let Some(ref account_id) = account_id {
                        let a = crate::fund_accounts::read(tx, &owner, account_id)?;
                        if a.platform != platform || a.label != label || a.created_ms > now {
                            return Err("账户、平台、别名或配置时间不一致".into());
                        }
                        if latest_account(tx, &owner, platform, &a.id)?
                            .is_some_and(|p| p.recorded_ms > now)
                        {
                            return Err("配置记录时间倒退".into());
                        }
                        a
                    } else {
                        let a = crate::fund_accounts::Account {
                            id: new_id.clone().unwrap(),
                            owner: owner.clone(),
                            platform,
                            label: label.clone(),
                            created_ms: now,
                        };
                        crate::fund_accounts::insert(tx, &a)?;
                        a
                    };
                    let p = Profile {
                        id: profile_id.clone(),
                        platform,
                        account_reference: account.id,
                        capabilities: vec![Capability::ImportFile, Capability::ManualConfirmation],
                        enabled,
                        consent_version: "identity-local-fund-account-v3".into(),
                        recorded_ms: now,
                        source_summary: reason.clone(),
                    };
                    p.validate().map_err(err)?;
                    profiles::save_tx(tx, &p).map_err(err)?;
                    tx.execute(
                        "INSERT INTO identity_fund_profiles VALUES(?1,?2,?3)",
                        params![p.id, owner, tag(platform)],
                    )
                    .map_err(err)?;
                    Ok(p)
                })();
                action.map_err(Error::Invalid)
            })
            .map_err(err)
    }
    pub fn fund_institutions(&mut self)->Result<Vec<crate::fund_institutions::Institution>,String>{
        self.vault.database().read(|cn|Ok(crate::fund_institutions::list(cn,&self.owner))).map_err(err)?
    }
    pub fn fund_view(&mut self) -> Result<View, String> {
        self.fund_history_page(None)
    }
    /// Cursor is an immutable file ID owned by this identity. New inserts cannot shift later pages.
    pub fn fund_history_page(&mut self, before: Option<&str>) -> Result<View, String> {
        self.vault.database().read(|cn| {
            let result = (|| {
                audit_connection(cn, &self.owner)?;
                let boundary: Option<i64> = before.map(|id| cn.query_row(
                    "SELECT rowid FROM identity_fund_files WHERE owner=?1 AND id=?2",
                    params![self.owner, id], |r| r.get(0)).map_err(|_| "基金历史游标不属于当前身份".to_string())).transpose()?;
                let mut ids: Vec<String> = cn.prepare(
                    "SELECT id FROM identity_fund_files WHERE owner=?1 AND (?2 IS NULL OR rowid<?2) ORDER BY rowid DESC LIMIT 31")
                    .map_err(err)?.query_map(params![self.owner, boundary], |r| r.get(0)).map_err(err)?
                    .collect::<Result<_,_>>().map_err(err)?;
                let next_cursor = if ids.len() > 30 { ids.truncate(30); ids.last().cloned() } else { None };
                let files = ids.iter().map(|id| item(cn, &self.owner, id)).collect::<Result<_,_>>()?;
                let mut platforms = Vec::new();
                for p in [Platform::Southern, Platform::Ccb, Platform::Huaan, Platform::InvescoGreatWall, Platform::Gf] {
                    let profile = latest(cn, &self.owner, p)?;
                    platforms.push(PlatformState { platform:p, configured:profile.is_some(), enabled:profile.as_ref().is_some_and(|p|p.enabled), connected:false, verified:false, profile });
                }
                let mut accounts = Vec::new();
                for account in crate::fund_accounts::list(cn, &self.owner)? {
                    let profile = latest_account(cn, &self.owner, account.platform, &account.id)?.ok_or("基金账户缺配置")?;
                    accounts.push(AccountState { account, profile });
                }
                Ok(View { institutions:crate::fund_institutions::list(cn,&self.owner)?, platforms, accounts, files, next_cursor })
            })();
            Ok(result)
        }).map_err(err)?
    }
    pub fn fund_file_by_id(&mut self, id: &str) -> Result<FileLookup, String> {
        self.vault.database().read(|cn| {
            let result = (|| {
                audit_connection(cn, &self.owner)?;
                let exists: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM identity_fund_files WHERE owner=?1 AND id=?2)", params![self.owner,id], |r|r.get(0)).map_err(err)?;
                Ok(FileLookup { item: if exists { Some(item(cn, &self.owner, id)?) } else { None }, complete:true })
            })(); Ok(result)
        }).map_err(err)?
    }
    /// Unique owner/profile/hash key is queried independently of the visible history page.
    pub fn fund_file_match(&mut self, profile_id: &str, raw_sha256: &str) -> Result<FileLookup, String> {
        self.vault.database().read(|cn| {
            let result = (|| {
                audit_connection(cn, &self.owner)?;
                profile(cn, &self.owner, profile_id)?;
                if raw_sha256.len()!=64 || !raw_sha256.bytes().all(|b| b.is_ascii_hexdigit()) { return Err("基金资料核对指纹无效".into()); }
                let id: Option<String> = cn.query_row("SELECT id FROM identity_fund_files WHERE owner=?1 AND profile_id=?2 AND raw_sha256=?3", params![self.owner,profile_id,raw_sha256], |r|r.get(0)).optional().map_err(err)?;
                Ok(FileLookup { item: id.map(|id| item(cn, &self.owner, &id)).transpose()?, complete:true })
            })(); Ok(result)
        }).map_err(err)?
    }
    pub fn configure_fund(
        &mut self,
        platform: Platform,
        enabled: bool,
        reason: String,
        confirmed: bool,
        now: i64,
    ) -> Result<Profile, String> {
        self.financial_writable()?;
        if platform.institution_id().is_some(){return Err("新增购买渠道请使用独立基金账户".into());}
        if !confirmed {
            return Err("需要明确确认本地配置".into());
        }
        let p = Profile {
            id: id()?,
            platform,
            account_reference: key(&(&self.owner, platform, "local-fund-account")),
            capabilities: vec![Capability::ImportFile],
            enabled,
            consent_version: "identity-local-fund-v1".into(),
            recorded_ms: now,
            source_summary: reason,
        };
        p.validate().map_err(err)?;
        self.vault
            .database()
            .write_domain(|tx| {
                bound(tx, &self.owner).map_err(Error::Invalid)?;
                profiles::save_tx(tx, &p).map_err(|e| Error::Invalid(err(e)))?;
                tx.execute(
                    "INSERT INTO identity_fund_profiles VALUES(?1,?2,?3)",
                    params![p.id, self.owner, tag(platform)],
                )
                .map_err(|e| Error::Invalid(err(e)))?;
                Ok::<_, Error>(())
            })
            .map_err(err)?;
        Ok(p)
    }
    pub fn archive_fund(
        &mut self,
        profile_id: &str,
        name: String,
        raw: Vec<u8>,
        authorized: bool,
        now: i64,
    ) -> Result<File, String> {
        self.financial_writable()?;
        if !authorized
            || raw.len() > 16384
            || raw.is_empty()
            || name.trim().is_empty()
            || name.len() > 120
        {
            return Err("需要本地使用声明及1–16KiB资料文件".into());
        }
        let db = self.vault.database();
        let p = db
            .read(|cn| Ok(profile(cn, &self.owner, profile_id)))
            .map_err(err)??;
        let current = db
            .read(|cn| {
                Ok(latest_account(
                    cn,
                    &self.owner,
                    p.platform,
                    &p.account_reference,
                ))
            })
            .map_err(err)??;
        if current.as_ref() != Some(&p)
            || !p.authorizes(Capability::ImportFile)
            || now < p.recorded_ms
        {
            return Err("请先明确启用当前平台的本地导入配置".into());
        }
        let raw_hash = bytes_hash(&raw);
        let existing:Option<String>=db.read(|cn|cn.query_row("SELECT id FROM identity_fund_files WHERE owner=?1 AND profile_id=?2 AND raw_sha256=?3",params![self.owner,profile_id,raw_hash],|r|r.get(0)).optional()).map_err(err)?;
        if let Some(id) = existing {
            return db.read(|cn| Ok(file(cn, &self.owner, &id))).map_err(err)?.map(public_file);
        }
        let id = id()?;
        let (parsed, issues) = db.read(|cn| Ok(parse(cn, &raw, &self.owner, &p, &id, now))).map_err(err)?;
        // A claimed link must be valid before any immutable source is saved.
        if parsed.as_ref().is_some_and(|w| w.version == 3 || w.original_reference.is_some()) && !issues.is_empty() {
            return Err(issues.join(" / "));
        }
        if parsed.as_ref().is_some_and(|w| w.version >= 2)
            && !p.authorizes(Capability::ManualConfirmation)
        {
            return Err("当前基金账户未授权手工抄录；请重新确认本地配置".into());
        }
        let f = File {
            id,
            owner: self.owner.clone(),
            profile_id: profile_id.into(),
            name,
            raw,
            raw_sha256: raw_hash,
            received_ms: now,
            parsed,
            issues,
        };
        let b = serde_json::to_vec(&f).map_err(err)?;
        db.write(|tx| {
            tx.execute(
                "INSERT INTO identity_fund_files VALUES(?1,?2,?3,?4,?5,?6)",
                params![f.id, f.owner, f.profile_id, f.raw_sha256, b, bytes_hash(&b)],
            )?;
            Ok(())
        })
        .map_err(err)?;
        Ok(f)
    }
    pub fn fund_original_scope(&mut self, profile_id: &str, file_id: &str) -> Result<nanfeng_core::research::ResearchScope, String> {
        self.vault.database().read(|cn| Ok((|| {
            audit_connection(cn, &self.owner)?;
            let p = profile(cn, &self.owner, profile_id)?;
            if !p.authorizes(Capability::ManualConfirmation)
                || latest_account(cn, &self.owner, p.platform, &p.account_reference)?.as_ref() != Some(&p)
            { return Err("请先选择当前已授权的独立基金账户".into()); }
            let f = file(cn, &self.owner, file_id)?;
            let source_profile = profile(cn, &self.owner, &f.profile_id)?;
            if source_profile.account_reference != p.account_reference || source_profile.platform != p.platform {
                return Err("原件归属来源不属于当前精确基金账户".into());
            }
            let r = receipt(cn, &self.owner, &f)?.ok_or("请先选择已明确确认的基金来源身份")?;
            let s = statements::load_connection(cn, &r.snapshot_id).map_err(err)?;
            Ok(nanfeng_core::research::ResearchScope { owner: self.owner.clone(), catalog: s.catalog, entity: s.fund })
        })())).map_err(err)?
    }
    pub fn archive_fund_original(&mut self, profile_id: &str, file_id: &str, original: &nanfeng_core::research::OriginalReport, authorized: bool, now: i64) -> Result<nanfeng_core::research::OriginalReport, String> {
        self.financial_writable()?;
        let scope = self.fund_original_scope(profile_id, file_id)?;
        if !authorized || original.scope != scope || !matches!(original.canonical_source, nanfeng_core::research::SourceReference::Archive(_)) {
            return Err("需要本人授权且原件范围必须与当前基金身份一致".into());
        }
        self.research_save(&nanfeng_core::research::ResearchFact::Original(original.clone()), authorized, now)?;
        let saved = self.fund_original_candidate(profile_id, &original.id)?;
        if &saved != original { return Err("原件精确重读不一致".into()); }
        Ok(saved)
    }
    pub fn fund_original_candidate(&mut self, profile_id: &str, original_id: &str) -> Result<nanfeng_core::research::OriginalReport, String> {
        self.vault.database().read(|cn| Ok((|| {
            let p = profile(cn, &self.owner, profile_id)?;
            if !p.authorizes(Capability::ManualConfirmation)
                || latest_account(cn, &self.owner, p.platform, &p.account_reference)?.as_ref() != Some(&p)
            { return Err("请先选择当前已授权的独立基金账户".into()); }
            let o = crate::financial_files::archive_original_connection(cn, &self.owner, original_id)?;
            if !matches!(o.canonical_source, nanfeng_core::research::SourceReference::Archive(_)) {
                return Err("基金原件必须是本人已归档的本地文件".into());
            }
            Ok(o)
        })())).map_err(err)?
    }
    pub fn fund_originals(&mut self, profile_id: &str, offset: u32) -> Result<OriginalPage, String> {
        self.vault.database().read(|cn| Ok((|| -> Result<(), String> {
            let p = profile(cn, &self.owner, profile_id)?;
            if !p.authorizes(Capability::ManualConfirmation)
                || latest_account(cn, &self.owner, p.platform, &p.account_reference)?.as_ref() != Some(&p)
            { return Err("请先选择当前已授权的独立基金账户".into()); }
            Ok(())
        })())).map_err(err)??;
        let ids = self.vault.database().read(|cn| {
            let exists: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='research_facts')", [], |r| r.get(0))?;
            let account = crate::fund_account_originals::installed(cn).map_err(|e|rusqlite::Error::InvalidParameterName(e))?;
            let p = profile(cn, &self.owner, profile_id).map_err(|e|rusqlite::Error::InvalidParameterName(e))?;
            let mut parts=vec![];
            if exists {parts.push("SELECT id,recorded_ms AS stamp FROM research_facts WHERE owner=?1 AND kind='original'");}
            if account {parts.push("SELECT id,collected_ms AS stamp FROM identity_fund_originals WHERE owner=?1 AND platform=?3 AND account_reference=?4");}
            if parts.is_empty(){return Ok(vec![])}
            let sql=format!("SELECT id FROM ({}) ORDER BY stamp DESC,id DESC LIMIT 51 OFFSET ?2",parts.join(" UNION ALL "));
            let mut q=cn.prepare(&sql)?;
            // Numbered parameters stay present for both old-only and mixed stores.
            if account {q.query_map(params![&self.owner,offset,tag(p.platform),p.account_reference],|r|r.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()}
            else {q.query_map(params![&self.owner,offset],|r|r.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()}
        }).map_err(err)?;
        let next_offset = (ids.len() > 50).then(||offset.checked_add(50)).flatten();
        let mut choices = vec![];
        for id in ids.into_iter().take(50) {
            // Validate every stored fact through the shared immutable original reader.
            let o = self.fund_original_document(profile_id, &id)?;
            let nanfeng_core::research::SourceReference::Archive(label) = o.source() else { continue; };
            let format=match &o {crate::fund_account_originals::Document::Research(o)=>&o.archive_extraction,crate::fund_account_originals::Document::Account(o)=>&o.archive_extraction}.as_ref().map(|x|x.format.clone()).unwrap_or_else(||"text".into());
            choices.push(OriginalChoice { id, sha256: o.sha256().into(), label: label.clone(), published_ms: o.published(), collected_ms: o.collected(), format });
        }
        Ok(OriginalPage { rows: choices, next_offset })
    }
    pub fn fund_original(&mut self, file_id: &str) -> Result<nanfeng_core::research::OriginalReport, String> {
        match self.fund_linked_original(file_id)? {crate::fund_account_originals::Document::Research(o)=>Ok(o),_=>Err("此来源是账户原件，请使用账户文档读取入口".into())}
    }
    pub fn fund_linked_original(&mut self, file_id: &str) -> Result<crate::fund_account_originals::Document, String> {
        self.vault.database().read(|cn| Ok((|| {
            let f = file(cn, &self.owner, file_id)?;
            let p = profile(cn, &self.owner, &f.profile_id)?;
            linked_original(cn, &self.owner, &p, f.parsed.as_ref().ok_or("缺少基金声明")?, f.received_ms)
        })())).map_err(err)?
    }
    pub fn confirm_fund(
        &mut self,
        file_id: &str,
        expected: &str,
        confirmed: bool,
        now: i64,
    ) -> Result<Receipt, String> {
        self.financial_writable()?;
        if !confirmed {
            return Err("需要核对原文并明确确认基金声明".into());
        }
        let owner = self.owner.clone();
        self.vault
            .database()
            .write_domain(|tx| {
                let action = (|| {
                    bound(tx, &owner)?;
                    let f = file(tx, &owner, file_id)?;
                    if f.raw_sha256 != expected {
                        return Err("基金文件预览已变化".into());
                    }
                    if let Some(r) = receipt(tx, &owner, &f)? {
                        return Ok(r);
                    }
                    let p = profile(tx, &owner, &f.profile_id)?;
                    if latest_account(tx, &owner, p.platform, &p.account_reference)?.as_ref()
                        != Some(&p)
                        || !p.enabled
                        || now < f.received_ms
                        || !f.issues.is_empty()
                    {
                        return Err("配置版本已改变、未启用或文件解析失败，请重新归档".into());
                    }
                    let w = f.parsed.as_ref().ok_or("缺少基金声明")?;
                    let s = statement(w, &owner, &p, file_id, &f.raw_sha256, now);
                    statements::save_tx(tx, &s).map_err(err)?;
                    ensure_statement_security_identity(tx, &f, w, &s)?;
                    let r = Receipt {
                        file_id: f.id.clone(),
                        snapshot_id: s.id.clone(),
                        confirmed_by: owner.clone(),
                        confirmed_ms: now,
                        order_end: max(tx, "fund_orders")?,
                        confirmation_end: max(tx, "fund_order_confirmations")?,
                        statement_end: max(tx, "fund_statement_snapshots")?,
                        report: reconciliation::source(tx, &s.id).map_err(err)?,
                    };
                    let b = serde_json::to_vec(&r).map_err(err)?;
                    tx.execute(
                        "INSERT INTO identity_fund_receipts VALUES(?1,?2,?3,?4,?5,?6)",
                        params![
                            r.file_id,
                            r.snapshot_id,
                            r.confirmed_by,
                            r.confirmed_ms,
                            b,
                            bytes_hash(&b)
                        ],
                    )
                    .map_err(err)?;
                    Ok(r)
                })();
                action.map_err(Error::Invalid)
            })
            .map_err(err)
    }
}
