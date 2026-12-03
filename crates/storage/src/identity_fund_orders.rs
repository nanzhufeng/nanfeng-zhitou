//! Explicit local requests and independent confirmations; never posts ordinary cash.
use crate::{
    credentials::{KeyId, KeyRepository},
    fund_orders as store, fund_reconciliation as reconciliation, identity_funds as funds,
    ledger_workflow::Ledger,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    decimal::DecimalValue as D,
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind},
    fund_platforms::FundPlatformProfile,
    fund_position_projection::{
        FUND_POSITION_VERSION, FundPositionProjectionResult, project_version,
    },
    fund_reconciliation::{FundReconciliation, FundSnapshotStatus, FundStatementSnapshot},
    research::bytes_hash,
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
pub const SCHEMA: &str = include_str!("identity_fund_orders.sql");
const SOURCE: &str = "identity-local-fund-order-v1";
const OPENING_SOURCE: &str = "identity-local-fund-opening-v1";
const OPENING_CORRECTION_SOURCE: &str = "identity-local-fund-opening-correction-v1";
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|x| x.to_string()).map_err(err)
}
fn hash(v: &impl Serialize) -> Result<String, String> {
    Ok(bytes_hash(&serde_json::to_vec(v).map_err(err)?))
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distribution_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corrects: Option<String>,
    pub statement_id: String,
    pub kind: FundOrderKind,
    pub currency: String,
    pub amount: Option<D>,
    pub shares: Option<D>,
    pub order_ms: i64,
    pub estimate: Option<D>,
    pub estimate_ms: Option<i64>,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    pub statement: FundStatementSnapshot,
    pub profile: FundPlatformProfile,
    pub order_end: i64,
    pub confirmation_end: i64,
    pub statement_end: i64,
    pub report: reconciliation::FundReconciliationReport,
    pub fingerprint: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub id: String,
    pub draft: Draft,
    pub anchor: Anchor,
    pub order: FundOrder,
    pub prepared_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wire {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distribution_rights: Option<DistributionRights>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distribution_ref: Option<String>,
    pub order_id: String,
    pub shares: Option<D>,
    pub value: Option<D>,
    pub nav: Option<D>,
    pub confirmation_ms: i64,
    pub nav_ms: Option<i64>,
    pub disclosure_ms: i64,
    pub status: FundSnapshotStatus,
}
/// Independent fields in the archived original; never inferred from the request or units.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DistributionRights {
    pub distribution_ref: String,
    pub currency: String,
    /// Actual gross entitlement from the original, before independently stated fee/tax.
    pub amount: D,
    pub effective_ms: i64,
    pub fee: D,
    pub tax: D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee_effective_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_effective_ms: Option<i64>,
    pub source: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub id: String,
    pub owner: String,
    pub order_id: String,
    pub name: String,
    pub raw: Vec<u8>,
    pub raw_sha256: String,
    pub local_use_declared: bool,
    pub received_ms: i64,
    pub wire: Option<Wire>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfirmationPreview {
    pub id: String,
    pub file: File,
    pub confirmation: FundOrderConfirmation,
    pub anchor: Anchor,
    pub projection: FundPositionProjectionResult,
    pub prepared_ms: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminationDraft {
    pub order_id: String,
    pub kind: nanfeng_core::fund_orders::TerminationKind,
    pub reason: String,
    pub effective_ms: i64,
    pub source_file: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminationWire {
    pub order_id: String,
    pub order_source_fingerprint: String,
    pub kind: nanfeng_core::fund_orders::TerminationKind,
    pub reason: String,
    pub source: String,
    pub source_ref: String,
    pub effective_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminationFile {
    pub id: String,
    pub owner: String,
    pub order_id: String,
    pub name: String,
    pub raw: Vec<u8>,
    pub raw_sha256: String,
    pub received_ms: i64,
    pub local_use_declared: bool,
    pub wire: Option<TerminationWire>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminationPreview {
    pub id: String,
    pub order: FundOrder,
    pub anchor: Anchor,
    pub termination: nanfeng_core::fund_orders::FundOrderTermination,
    pub file: Option<TerminationFile>,
    pub prepared_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Preview {
    Candidate(Candidate),
    Confirmation(ConfirmationPreview),
    Termination(Box<TerminationPreview>),
}
impl Preview {
    pub fn id(&self) -> &str {
        match self {
            Self::Candidate(p) => &p.id,
            Self::Confirmation(p) => &p.id,
            Self::Termination(p) => &p.id,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Fact {
    TerminationFile {
        file: TerminationFile,
    },
    Terminated {
        preview: Box<TerminationPreview>,
        termination: nanfeng_core::fund_orders::FundOrderTermination,
        recorded_ms: i64,
    },
    Candidate {
        preview: Candidate,
        recorded_ms: i64,
    },
    File {
        file: File,
    },
    Confirmed {
        preview: ConfirmationPreview,
        recorded_ms: i64,
        order_end: i64,
        confirmation_end: i64,
    },
    Cancelled {
        id: String,
        owner: String,
        preview_kind: String,
        target_id: String,
        preview_fingerprint: String,
        recorded_ms: i64,
    },
}
impl Fact {
    fn id(&self) -> &str {
        match self {
            Self::Candidate { preview, .. } => &preview.id,
            Self::TerminationFile { file } => &file.id,
            Self::Terminated { preview, .. } => &preview.id,
            Self::File { file } => &file.id,
            Self::Confirmed { preview, .. } => &preview.id,
            Self::Cancelled { id, .. } => id,
        }
    }
    fn owner(&self) -> &str {
        match self {
            Self::Candidate { preview, .. } => &preview.order.owner,
            Self::TerminationFile { file } => &file.owner,
            Self::Terminated { preview, .. } => &preview.order.owner,
            Self::File { file } => &file.owner,
            Self::Confirmed { preview, .. } => &preview.file.owner,
            Self::Cancelled { owner, .. } => owner,
        }
    }
    fn kind(&self) -> &str {
        match self {
            Self::Candidate { .. } => "candidate",
            Self::TerminationFile { .. } => "termination_file",
            Self::Terminated { .. } => "terminated",
            Self::File { .. } => "file",
            Self::Confirmed { .. } => "confirmed",
            Self::Cancelled { .. } => "cancelled",
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Row {
    pub lifecycle: nanfeng_core::fund_orders::OrderLifecycle,
    pub candidate: Candidate,
    pub confirmation: Option<ConfirmationPreview>,
    pub projection: FundPositionProjectionResult,
    pub reconciliation: reconciliation::FundReconciliationReport,
}
#[derive(Clone, Debug, Serialize)]
pub struct Holding {
    pub owner: String,
    pub account: String,
    pub account_label: String,
    pub platform: nanfeng_core::fund_platforms::FundPlatform,
    pub catalog: String,
    pub fund: String,
    pub fund_code: String,
    pub fund_name: Option<String>,
    pub currency: String,
    pub orders: Vec<String>,
    pub pending_orders: usize,
    pub projection: FundPositionProjectionResult,
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub at_ms: i64,
    pub rows: Vec<Row>,
    pub holdings: Vec<Holding>,
    pub facts: Vec<Fact>,
}
fn public_file(mut f: File) -> File {
    if let Some(issues) = crate::parser_feedback::safe::<Wire>(&f.raw,"确认JSON解析失败") { f.issues = issues; }
    f
}
fn public_termination_file(mut f: TerminationFile) -> TerminationFile {
    if let Some(issues) = crate::parser_feedback::safe::<TerminationWire>(&f.raw,"终止JSON解析失败") { f.issues = issues; }
    f
}
fn public_fact(f: Fact) -> Fact {
    match f {
        Fact::File {file} => Fact::File {file:public_file(file)},
        Fact::TerminationFile {file} => Fact::TerminationFile {file:public_termination_file(file)},
        other => other,
    }
}
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error("{0}")]
    Invalid(String),
}
fn read(cn: &Connection, owner: &str) -> Result<Vec<Fact>, String> {
    read_prefix(cn, owner, i64::MAX)
}
pub(crate) fn read_prefix(cn: &Connection, owner: &str, end: i64) -> Result<Vec<Fact>, String> {
    funds::bound(cn, owner)?;
    let rows: Vec<(String, String, String, Vec<u8>, String)> = cn
        .prepare("SELECT id,owner,kind,body,sha256 FROM identity_fund_order_facts WHERE rowid<=?1 ORDER BY rowid")
        .map_err(err)?
        .query_map([end], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    rows.into_iter()
        .map(|(id, o, k, b, h)| {
            let f: Fact = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
            if id != f.id()
                || o != owner
                || f.owner() != owner
                || k != f.kind()
                || h != bytes_hash(&b)
                || serde_json::to_vec(&f).map_err(err)? != b
            {
                return Err("基金订单历史证据损坏或身份不同".into());
            }
            Ok(f)
        })
        .collect()
}
fn save(tx: &rusqlite::Transaction<'_>, f: &Fact) -> Result<(), String> {
    let b = serde_json::to_vec(f).map_err(err)?;
    tx.execute(
        "INSERT INTO identity_fund_order_facts VALUES(?1,?2,?3,?4,?5)",
        params![f.id(), f.owner(), f.kind(), b, bytes_hash(&b)],
    )
    .map_err(err)?;
    Ok(())
}
fn anchor(cn: &Connection, owner: &str, statement_id: &str) -> Result<Anchor, String> {
    let f = funds::file(cn, owner, statement_id)?;
    let receipt = funds::receipt(cn, owner, &f)?.ok_or("仅归档资料不能作为基金身份")?;
    let statement = receipt.report.snapshot;
    let profile = funds::profile(cn, owner, &statement.profile_id)?;
    if statement.status != FundSnapshotStatus::Confirmed
        || !profile.enabled
        || funds::latest_account(cn, owner, profile.platform, &profile.account_reference)?.as_ref()
            != Some(&profile)
    {
        return Err("须选择当前已启用版本、已确认且非估算的基金声明".into());
    }
    let report = reconciliation::source(cn, &statement.id).map_err(err)?;
    if matches!(&report.result,FundReconciliation::Unknown{reason} if reason=="conflicting_statements")
    {
        return Err("基金声明有冲突，不能作为订单身份锚点".into());
    }
    let order_end = funds::max(cn, "fund_orders")?;
    let confirmation_end = funds::max(cn, "fund_order_confirmations")?;
    let statement_end = funds::max(cn, "fund_statement_snapshots")?;
    let fingerprint = hash(&(
        &statement,
        &profile,
        &report,
        order_end,
        confirmation_end,
        statement_end,
    ))?;
    Ok(Anchor {
        statement,
        profile,
        order_end,
        confirmation_end,
        statement_end,
        report,
        fingerprint,
    })
}
fn audit_anchor(cn: &Connection, owner: &str, a: &Anchor) -> Result<(), String> {
    let f = funds::file(cn, owner, &a.statement.id)?;
    let r = funds::receipt(cn, owner, &f)?.ok_or("身份锚点缺确认收据")?;
    let p = funds::profile(cn, owner, &a.profile.id)?;
    if r.report.snapshot != a.statement
        || p != a.profile
        || a.statement.status != FundSnapshotStatus::Confirmed
        || !p.enabled
    {
        return Err("历史基金身份锚点损坏".into());
    }
    for (t, n) in [
        ("fund_orders", a.order_end),
        ("fund_order_confirmations", a.confirmation_end),
        ("fund_statement_snapshots", a.statement_end),
    ] {
        if n < 0 || n > funds::max(cn, t)? {
            return Err("历史基金来源前缀无效".into());
        }
    }
    let report = reconciliation::source_prefix_terminations(
        cn,
        &a.statement.id,
        a.order_end,
        a.confirmation_end,
        a.statement_end,
        &a.report.version,
        a.report.termination_end,
    )
    .map_err(err)?;
    if report != a.report
        || hash(&(
            &a.statement,
            &p,
            &report,
            a.order_end,
            a.confirmation_end,
            a.statement_end,
        ))? != a.fingerprint
        || matches!(&report.result,FundReconciliation::Unknown{reason}if reason=="conflicting_statements")
    {
        return Err("历史基金锚点重放不一致".into());
    }
    Ok(())
}
fn make_order(owner: &str, id: &str, d: &Draft, a: &Anchor, now: i64) -> Result<FundOrder, String> {
    if !matches!(
        d.kind,
        FundOrderKind::OpeningPosition
            | FundOrderKind::Subscribe
            | FundOrderKind::Redeem
            | FundOrderKind::CashDividend
            | FundOrderKind::ReinvestDividend
    ) || d.currency != a.statement.currency
        || d.reason.trim().is_empty()
        || d.reason.len() > 512
        || d.reason.chars().any(char::is_control)
        || d.order_ms > now
        || d.estimate_ms.is_some_and(|t| t > now)
        || d.statement_id != a.statement.id
    {
        return Err("请明确申购/赎回/分红再投、同币种、日期和理由".into());
    }
    if (matches!(
        d.kind,
        FundOrderKind::Subscribe | FundOrderKind::CashDividend | FundOrderKind::ReinvestDividend
    ) && (d.amount.is_none() || d.shares.is_some()))
        || (d.kind == FundOrderKind::Redeem && (d.shares.is_none() || d.amount.is_some()))
        || (d.kind == FundOrderKind::OpeningPosition
            && (d.amount.is_none()
                || d.shares != Some(a.statement.shares)
                || d.order_ms != a.statement.as_of_ms
                || d.estimate.is_some()
                || d.estimate_ms.is_some()
                || !a.profile.authorizes(nanfeng_core::fund_platforms::FundPlatformCapability::ManualConfirmation)))
    {
        return Err("申购/现金分红/再投明确金额；赎回明确申请份额".into());
    }
    if d.kind == FundOrderKind::ReinvestDividend || (d.kind == FundOrderKind::CashDividend && d.distribution_ref.is_some()) {
        let reference = d.distribution_ref.as_deref().unwrap_or("");
        if reference.is_empty()
            || reference.len() > 128
            || !reference
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_:./".contains(&b))
        {
            return Err("再投需要稳定分红来源编号（ASCII字母、数字及-_:./）".into());
        }
    } else if d.distribution_ref.is_some() {
        return Err("仅分红或再投使用分红来源编号".into());
    }
    if d.corrects.is_some() && d.kind != FundOrderKind::OpeningPosition {
        return Err("只有期初持仓可作成本更正".into());
    }
    let o = FundOrder {
        id: id.into(),
        owner: owner.into(),
        account: a.statement.account.clone(),
        catalog: a.statement.catalog.clone(),
        fund: a.statement.fund.clone(),
        currency: d.currency.clone(),
        profile_id: Some(a.profile.id.clone()),
        profile_capability: Some(if d.kind == FundOrderKind::OpeningPosition {
            nanfeng_core::fund_platforms::FundPlatformCapability::ManualConfirmation
        } else {
            nanfeng_core::fund_platforms::FundPlatformCapability::ImportFile
        }),
        kind: d.kind,
        requested_amount: d.amount,
        requested_shares: d.shares,
        estimated_value: d.estimate,
        estimate_as_of_ms: d.estimate_ms,
        order_date_ms: d.order_ms,
        disclosure_date_ms: None,
        source: if d.corrects.is_some() { OPENING_CORRECTION_SOURCE } else if d.kind == FundOrderKind::OpeningPosition { OPENING_SOURCE } else { SOURCE }.into(),
        source_dedup: if d.kind == FundOrderKind::ReinvestDividend || (d.kind == FundOrderKind::CashDividend && d.distribution_ref.is_some()) {
            hash(&("distribution", &a.statement.fund, &d.distribution_ref))?
        } else if d.corrects.is_some() {
            id.into()
        } else if d.kind == FundOrderKind::OpeningPosition {
            hash(&("opening", owner, &a.statement.account, &a.statement.catalog, &a.statement.fund))?
        } else {
            id.into()
        },
        source_fingerprint: hash(&(d, &a.fingerprint))?,
        reverses: d.corrects.clone(),
    };
    o.validate().map_err(err)?;
    Ok(o)
}
fn opening_entry_allowed(cn: &Connection, owner: &str, order: &FundOrder, statement_id: &str, now: i64) -> Result<(), String> {
    if order.kind != FundOrderKind::OpeningPosition { return Ok(()); }
    let (orders, confirmations) = store::list_connection(cn).map_err(err)?;
    let same_holding = |existing: &FundOrder| existing.owner == owner
        && existing.account == order.account
        && existing.catalog == order.catalog
        && existing.fund == order.fund;
    let Some(target_id) = order.reverses.as_deref() else {
        if orders.iter().any(|existing| same_holding(existing)
            && (existing.kind == FundOrderKind::OpeningPosition
                || existing.order_date_ms <= order.order_date_ms)) {
            return Err("该精确持仓已有期初或更早基金事实；不能重复建立期初".into());
        }
        return Ok(());
    };
    let target = orders.iter().find(|existing| existing.id == target_id).ok_or("待更正的期初不存在")?;
    if !nanfeng_core::fund_orders::same_opening_correction_target(order, target)
        || order.requested_amount == target.requested_amount
        || !confirmations.iter().any(|confirmation| confirmation.order_id == target_id)
        || orders.iter().any(|existing| existing.reverses.as_deref() == Some(target_id)
            && confirmations.iter().any(|confirmation| confirmation.order_id == existing.id)) {
        return Err("期初更正须引用当前已确认的同账户、同基金、同份额、同业务日期成本；不得分叉或重复成本".into());
    }
    let facts = audit_connection(cn, owner)?;
    if !facts.iter().any(|fact| matches!(fact, Fact::Candidate { preview, .. }
        if preview.id == target_id && preview.anchor.statement.id == statement_id))
        || !facts.iter().any(|fact| matches!(fact, Fact::Confirmed { preview, recorded_ms, .. }
            if preview.file.order_id == target_id && *recorded_ms <= now)) {
        return Err("待更正期初的精确来源或已知时间不一致".into());
    }
    Ok(())
}
fn candidate<'a>(facts: &'a [Fact], id: &str) -> Result<&'a Candidate, String> {
    facts
        .iter()
        .find_map(|f| {
            if let Fact::Candidate { preview, .. } = f {
                (preview.id == id).then_some(preview)
            } else {
                None
            }
        })
        .ok_or_else(|| "未找到本身份已明确保存的本地候选".into())
}
fn confirmation(f: &File, owner: &str) -> Result<FundOrderConfirmation, String> {
    let w = f.wire.as_ref().ok_or("缺少解析确认资料")?;
    Ok(FundOrderConfirmation {
        id: f.id.clone(),
        order_id: f.order_id.clone(),
        confirmed_shares: w.shares,
        confirmed_value: w.value,
        confirmed_nav: w.nav,
        confirmation_date_ms: w.confirmation_ms,
        nav_date_ms: w.nav_ms,
        disclosure_date_ms: w.disclosure_ms,
        evidence_fingerprint: f.raw_sha256.clone(),
        official: false,
        reviewer: Some(owner.into()),
    })
}
fn opening_confirmation_matches(candidate: &Candidate, file: &File) -> bool {
    if candidate.order.kind != FundOrderKind::OpeningPosition { return true; }
    let statement = &candidate.anchor.statement;
    file.wire.as_ref().is_some_and(|w| {
        w.shares == Some(statement.shares)
            && w.value == candidate.order.requested_amount
            && w.nav == Some(statement.nav)
            && w.confirmation_ms == statement.as_of_ms
            && w.nav_ms == Some(statement.nav_date_ms)
            && w.disclosure_ms == statement.disclosure_date_ms
    })
}
fn parse(raw: &[u8], order: &FundOrder, now: i64) -> (Option<Wire>, Vec<String>) {
    let w: Wire = match serde_json::from_slice(raw) {
        Ok(w) => w,
        Err(e) => return (None, vec![format!("确认JSON解析失败：第{}行，第{}列；请核对字段类型与格式。", e.line(), e.column())]),
    };
    let mut issues = vec![];
    if w.order_id != order.id {
        issues.push("确认资料候选ID不一致".into())
    }
    if order.kind == FundOrderKind::OpeningPosition {
        if w.shares != order.requested_shares || w.value != order.requested_amount {
            issues.push("期初份额或账面成本与已审阅候选不一致".into());
        }
    }
    if order.kind == FundOrderKind::ReinvestDividend || (order.kind == FundOrderKind::CashDividend && w.distribution_ref.is_some()) {
        if w.distribution_ref
            .as_ref()
            .map(|reference| hash(&("distribution", &order.fund, Some(reference))))
            .transpose()
            .ok()
            .flatten()
            .as_deref()
            != Some(order.source_dedup.as_str())
        {
            issues.push("独立确认的分红来源编号不匹配".into());
        }
    } else if w.distribution_ref.is_some() {
        issues.push("非分红确认不得携带分红来源编号".into());
    }
    if let Some(rights)=&w.distribution_rights {
        let zero="0".parse::<D>().unwrap();
        if !matches!(order.kind,FundOrderKind::ReinvestDividend|FundOrderKind::CashDividend)
            || Some(&rights.distribution_ref)!=w.distribution_ref.as_ref()
            || rights.currency!=order.currency || !rights.amount.is_positive()
            || (rights.fee!=zero && !rights.fee.is_positive()) || (rights.tax!=zero && !rights.tax.is_positive())
            || rights.effective_ms<0 || rights.effective_ms>w.disclosure_ms
            || [rights.fee_effective_ms,rights.tax_effective_ms].into_iter().flatten().any(|at|at<rights.effective_ms || at>w.confirmation_ms)
            || rights.effective_ms>now || rights.source.trim().is_empty() || rights.source.len()>2048
            || rights.source.chars().any(char::is_control)
            || rights.amount.checked_sub_exact(rights.fee).ok().and_then(|v|v.checked_sub_exact(rights.tax).ok())!=w.value
            || (order.kind==FundOrderKind::ReinvestDividend && w.shares.and_then(|v|v.checked_mul_lossless(w.nav?).ok())!=w.value) {
            issues.push("独立分红权益的编号、币种、金额、费税、日期或净再投额无效".into());
        }
    }
    if w.status != FundSnapshotStatus::Confirmed {
        issues.push("估算不是外部确认资料".into())
    }
    let fake = File {
        id: "11111111111111111111111111111111".into(),
        owner: order.owner.clone(),
        order_id: order.id.clone(),
        name: String::new(),
        raw: vec![],
        raw_sha256: bytes_hash(raw),
        local_use_declared: true,
        received_ms: now,
        wire: Some(w.clone()),
        issues: vec![],
    };
    if confirmation(&fake, &order.owner)
        .unwrap()
        .validate_for(order)
        .is_err()
        || w.confirmation_ms > now
        || w.disclosure_ms > now
        || (order.kind != FundOrderKind::CashDividend
            && (w.shares.is_none() || w.value.is_none() || w.nav.is_none() || w.nav_ms.is_none()))
    {
        issues.push("确认份额、实际金额、净值或日期不完整/无效".into())
    }
    (Some(w), issues)
}
fn projection(
    cn: &Connection,
    o: &FundOrder,
    at: i64,
    order_end: i64,
    confirmation_end: i64,
    extra: Option<&FundOrderConfirmation>,
    version: &str,
) -> Result<FundPositionProjectionResult, String> {
    let (mut orders, mut confirmations) = store::list_connection(cn).map_err(err)?;
    let ids = |table: &str, end: i64| -> Result<std::collections::BTreeSet<String>, String> {
        cn.prepare(&format!("SELECT id FROM {table} WHERE rowid<=?1"))
            .map_err(err)?
            .query_map([end], |r| r.get(0))
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)
    };
    let oi = ids("fund_orders", order_end)?;
    let ci = ids("fund_order_confirmations", confirmation_end)?;
    orders.retain(|o| oi.contains(&o.id));
    confirmations.retain(|c| ci.contains(&c.id));
    if let Some(c) = extra {
        confirmations.push(c.clone())
    }
    confirmations.sort_by(|a, b| a.id.cmp(&b.id));
    project_version(
        version,
        &orders,
        &confirmations,
        &o.owner,
        &o.account,
        &o.catalog,
        &o.fund,
        at,
    )
    .map_err(err)
}
fn audit_connection(cn: &Connection, owner: &str) -> Result<Vec<Fact>, String> {
    let facts = read(cn, owner)?;
    let (orders, confirmations) = store::list_connection(cn).map_err(err)?;
    for f in &facts {
        match f {
            Fact::TerminationFile { file } => audit_termination_file(cn, owner, file)?,
            Fact::Terminated {
                preview: p,
                termination,
                recorded_ms,
            } => {
                audit_termination_preview(cn, owner, &facts, p)?;
                let mut expected = p.termination.clone();
                expected.recorded_ms = *recorded_ms;
                if *recorded_ms < p.prepared_ms
                    || *recorded_ms - p.prepared_ms > 300000
                    || expected != *termination
                    || !store::terminations_connection(cn, i64::MAX)
                        .map_err(err)?
                        .contains(termination)
                {
                    return Err("终止收据与规范事实不一致".into());
                }
            }
            Fact::Candidate {
                preview: p,
                recorded_ms,
            } => {
                audit_anchor(cn, owner, &p.anchor)?;
                if p.id != p.order.id
                    || *recorded_ms < p.prepared_ms
                    || *recorded_ms - p.prepared_ms > 300000
                    || make_order(owner, &p.id, &p.draft, &p.anchor, p.prepared_ms)? != p.order
                    || !orders.contains(&p.order)
                {
                    return Err("本地基金候选证据不一致".into());
                }
            }
            Fact::File { file: f } => {
                let c = candidate(&facts, &f.order_id)?;
                let (w, issues) = parse(&f.raw, &c.order, f.received_ms);
                if f.received_ms < c.prepared_ms {
                    return Err("确认文件早于本地候选".into());
                }
                if !f.local_use_declared
                    || f.raw_sha256 != bytes_hash(&f.raw)
                    || serde_json::to_value(w).map_err(err)?
                        != serde_json::to_value(&f.wire).map_err(err)?
                    || !crate::parser_feedback::matches::<Wire>(&f.raw, &f.issues, &issues, "确认JSON解析失败: ")
                {
                    return Err("确认文件原文或解析损坏".into());
                }
            }
            Fact::Confirmed {
                preview: p,
                recorded_ms,
                order_end,
                confirmation_end,
            } => {
                audit_anchor(cn, owner, &p.anchor)?;
                let c = candidate(&facts, &p.file.order_id)?;
                for (t, n) in [
                    ("fund_orders", *order_end),
                    ("fund_order_confirmations", *confirmation_end),
                ] {
                    if n < 0 || n > funds::max(cn, t)? {
                        return Err("确认投影前缀无效".into());
                    }
                }
                if p.anchor.statement.id != c.anchor.statement.id
                    || p.anchor.profile.id != c.anchor.profile.id
                    || !opening_confirmation_matches(c, &p.file)
                {
                    return Err("历史确认锚点与候选不同".into());
                }
                if p.prepared_ms<p.file.received_ms||*recorded_ms<p.prepared_ms||*recorded_ms-p.prepared_ms>300000||!p.file.issues.is_empty()||!facts.iter().any(|f|matches!(f,Fact::File{file}if serde_json::to_value(file).ok()==serde_json::to_value(&p.file).ok()))||confirmation(&p.file,owner)?!=p.confirmation||!confirmations.contains(&p.confirmation)||projection(cn,&c.order,p.prepared_ms,*order_end,*confirmation_end,None,p.projection.version())?!=p.projection{return Err("基金确认收据重放不一致".into())}
            }
            Fact::Cancelled {
                preview_fingerprint,
                recorded_ms,
                ..
            } => {
                if preview_fingerprint.len() != 64 || *recorded_ms < 0 {
                    return Err("取消审阅记录无效".into());
                }
            }
        }
    }
    for t in store::terminations_connection(cn, i64::MAX).map_err(err)? {
        if !facts
            .iter()
            .any(|f| matches!(f,Fact::Terminated{termination,..}if *termination==t))
        {
            return Err("终止规范事实缺少身份审阅收据".into());
        }
    }
    for o in orders.iter().filter(|o| o.source == SOURCE || o.source == OPENING_SOURCE) {
        candidate(&facts, &o.id)?;
    }
    for c in &confirmations {
        if orders
            .iter()
            .any(|o| o.id == c.order_id && (o.source == SOURCE || o.source == OPENING_SOURCE))
            && !facts
                .iter()
                .any(|f| matches!(f,Fact::Confirmed{preview,..}if preview.confirmation==*c))
        {
            return Err("基金确认缺独立来源收据".into());
        }
    }
    Ok(facts)
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    db.read(|cn| {
        let exists: bool = cn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='identity_fund_order_facts')",
            [],
            |r| r.get(0),
        )?;
        Ok(if exists {
            audit_connection(cn, owner).and_then(|f| {
                if f.is_empty() {
                    Ok(vec![])
                } else {
                    serde_json::to_vec(&f).map_err(err)
                }
            })
        } else {
            Ok(vec![])
        })
    })
    .map_err(err)?
}
// Publication sequence is the real unified fact rowid, never a clock or vector index.
pub(crate) fn audited_sequence(cn: &Connection, owner: &str, end: i64) -> Result<Vec<(i64, Fact)>, String> {
    audit_connection(cn, owner)?;
    let facts = read_prefix(cn, owner, end)?;
    let rows: Vec<(i64, String)> = cn.prepare("SELECT rowid,id FROM identity_fund_order_facts WHERE rowid<=?1 ORDER BY rowid")
        .map_err(err)?.query_map([end], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?
        .collect::<Result<_, _>>().map_err(err)?;
    if rows.len()!=facts.len() { return Err("订单事实发布前缀不完整".into()); }
    rows.into_iter().zip(facts).map(|((seq,id),fact)| {
        if seq<=0 || id!=fact.id() { return Err("订单事实发布序列不一致".into()); }
        Ok((seq,fact))
    }).collect()
}
impl<K: KeyRepository> Ledger<K> {
    pub fn fund_order_view(&mut self, at: i64) -> Result<View, String> {
        self.vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let facts = audit_connection(cn, &self.owner)?;
                    let (orders, confirmations) = store::list_connection(cn).map_err(err)?;
                    let lifecycle = nanfeng_core::fund_orders::lifecycle(
                        &orders,
                        &confirmations,
                        &store::terminations_connection(cn, i64::MAX).map_err(err)?,
                        at,
                        nanfeng_core::fund_orders::MAX_TIME_MS,
                    )
                    .map_err(err)?;
                    let mut rows = vec![];
                    for f in &facts {
                        if let Fact::Candidate { preview: c, .. } = f {
                            let confirmation = facts.iter().find_map(|f| {
                                if let Fact::Confirmed { preview, .. } = f {
                                    (preview.file.order_id == c.id).then_some(preview.clone())
                                } else {
                                    None
                                }
                            });
                            rows.push(Row {
                                lifecycle: lifecycle.get(&c.id).ok_or("候选生命周期缺失")?.clone(),
                                candidate: c.clone(),
                                confirmation,
                                projection: projection(
                                    cn,
                                    &c.order,
                                    at,
                                    i64::MAX,
                                    i64::MAX,
                                    None,
                                    FUND_POSITION_VERSION,
                                )?,
                                reconciliation: reconciliation::source(cn, &c.anchor.statement.id)
                                    .map_err(err)?,
                            });
                        }
                    }
                    let mut holdings = std::collections::BTreeMap::new();
                    for row in &rows {
                        let order = &row.candidate.order;
                        if order.order_date_ms > at {
                            continue;
                        }
                        let source = funds::file(cn, &self.owner, &row.candidate.draft.statement_id)?;
                        let fund_code = source.parsed.as_ref().ok_or("确认持仓缺少基金来源标识")?.fund_code.clone();
                        let source_profile = &row.candidate.anchor.profile;
                        let account_label = if source_profile.consent_version == "identity-local-fund-v1" {
                            "历史逻辑槽：账户归属待核实".into()
                        } else {
                            crate::fund_accounts::read(cn, &self.owner, &order.account)?.label
                        };
                        let key = (order.owner.clone(), order.account.clone(), order.catalog.clone(), order.fund.clone());
                        let holding = holdings.entry(key).or_insert_with(|| Holding {
                            owner: order.owner.clone(), account: order.account.clone(),
                            account_label, platform: source_profile.platform,
                            catalog: order.catalog.clone(), fund: order.fund.clone(),
                            fund_code: fund_code.clone(), fund_name: None,
                            currency: order.currency.clone(), orders: vec![], pending_orders: 0,
                            projection: row.projection.clone(),
                        });
                        if holding.currency != order.currency || holding.projection != row.projection || holding.fund_code != fund_code || holding.platform != source_profile.platform {
                            return Err("同一精确基金持仓的币种或投影不一致".into());
                        }
                        holding.orders.push(order.id.clone());
                        if matches!(row.lifecycle, nanfeng_core::fund_orders::OrderLifecycle::Pending) {
                            holding.pending_orders += 1;
                        }
                    }
                    Ok(View {
                        at_ms: at,
                        rows,
                        holdings: holdings.into_values().collect(),
                        facts: facts.into_iter().map(public_fact).collect(),
                    })
                })())
            })
            .map_err(err)?
    }
    pub fn prepare_fund_order(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        let a = self
            .vault
            .database()
            .read(|cn| Ok(anchor(cn, &self.owner, &draft.statement_id)))
            .map_err(err)??;
        let id = id()?;
        let order = make_order(&self.owner, &id, &draft, &a, now)?;
        self.vault.database().read(|cn| Ok(opening_entry_allowed(cn, &self.owner, &order, &draft.statement_id, now))).map_err(err)??;
        Ok(Preview::Candidate(Candidate {
            id,
            draft,
            anchor: a,
            order,
            prepared_ms: now,
        }))
    }
    pub fn archive_fund_confirmation(
        &mut self,
        order_id: &str,
        name: String,
        raw: Vec<u8>,
        authorized: bool,
        now: i64,
    ) -> Result<File, String> {
        self.financial_writable()?;
        if !authorized || raw.is_empty() || raw.len() > 16384 || name.is_empty() || name.len() > 120
        {
            return Err("需确认本地使用权限，文件上限16KiB".into());
        }
        let facts = self
            .vault
            .database()
            .read(|cn| Ok(audit_connection(cn, &self.owner)))
            .map_err(err)??;
        let c = candidate(&facts, order_id)?;
        let current = self
            .vault
            .database()
            .read(|cn| Ok(anchor(cn, &self.owner, &c.anchor.statement.id)))
            .map_err(err)??;
        if current.profile.id != c.anchor.profile.id {
            return Err("候选平台版本已改变".into());
        }
        if now < c.prepared_ms {
            return Err("确认文件时间早于候选".into());
        }
        let raw_sha256 = bytes_hash(&raw);
        if let Some(f) = facts.iter().find_map(|f| {
            if let Fact::File { file } = f {
                (file.order_id == order_id && file.raw_sha256 == raw_sha256).then_some(file.clone())
            } else {
                None
            }
        }) {
            return Ok(public_file(f));
        }
        let (wire, issues) = parse(&raw, &c.order, now);
        let f = File {
            id: id()?,
            owner: self.owner.clone(),
            order_id: order_id.into(),
            name,
            raw,
            raw_sha256,
            local_use_declared: true,
            received_ms: now,
            wire,
            issues,
        };
        self.vault
            .database()
            .write_domain(|tx| save(tx, &Fact::File { file: f.clone() }).map_err(Error::Invalid))
            .map_err(err)?;
        Ok(f)
    }
    pub fn prepare_fund_confirmation(
        &mut self,
        file_id: &str,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        self.vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let facts = audit_connection(cn, &self.owner)?;
                    let f = facts
                        .iter()
                        .find_map(|f| {
                            if let Fact::File { file } = f {
                                (file.id == file_id).then_some(file.clone())
                            } else {
                                None
                            }
                        })
                        .ok_or("确认文件不存在")?;
                    if now < f.received_ms {
                        return Err("确认预览时间早于原文归档".into());
                    }
                    if !f.issues.is_empty() {
                        return Err("确认资料有问题，不能发布".into());
                    }
                    let c = candidate(&facts, &f.order_id)?;
                    let a = anchor(cn, &self.owner, &c.anchor.statement.id)?;
                    if a.profile.id != c.anchor.profile.id {
                        return Err("候选的平台版本已改变".into());
                    }
                    if !opening_confirmation_matches(c, &f) {
                        return Err("期初确认与精确基金声明的份额、净值或日期不一致".into());
                    }
                    if facts.iter().any(
                        |f| matches!(f,Fact::Confirmed{preview,..}if preview.file.order_id==c.id),
                    ) {
                        return Err("候选已有独立确认，不能覆盖".into());
                    }
                    if store::terminations_connection(cn, i64::MAX)
                        .map_err(err)?
                        .iter()
                        .any(|t| t.order_id == c.id)
                    {
                        return Err("候选已终止，晚到确认存在冲突，不能发布；请审阅原文".into());
                    }
                    let confirmation = confirmation(&f, &self.owner)?;
                    let projection = projection(
                        cn,
                        &c.order,
                        now,
                        i64::MAX,
                        i64::MAX,
                        Some(&confirmation),
                        FUND_POSITION_VERSION,
                    )?;
                    Ok(Preview::Confirmation(ConfirmationPreview {
                        id: id()?,
                        file: f,
                        confirmation,
                        anchor: a,
                        projection,
                        prepared_ms: now,
                    }))
                })())
            })
            .map_err(err)?
    }
    pub fn finish_fund_order_preview(
        &mut self,
        p: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<(), String> {
        self.financial_writable()?;
        if let Preview::Termination(p) = p {
            return self.finish_fund_termination(p, publish, now);
        }
        let owner = self.owner.clone();
        self.vault.database().write_domain(|tx|{let result=(||{funds::bound(tx,&owner)?;let facts=audit_connection(tx,&owner)?;if facts.iter().any(|f|f.id()==p.id()){return Err("预览已经处理，请读取历史".into())}let(a,prepared,target)=match p{Preview::Candidate(c)=>(&c.anchor,c.prepared_ms,c.anchor.statement.id.clone()),Preview::Confirmation(c)=>(&c.anchor,c.prepared_ms,c.file.order_id.clone()),Preview::Termination(_)=>return Err("终止路由错误".into())};if a.statement.owner!=owner||now<prepared||now-prepared>300000{return Err("基金预览过期或身份不一致".into())}if !publish{return save(tx,&Fact::Cancelled{id:p.id().into(),owner:owner.clone(),preview_kind:match p{Preview::Candidate(_)=>"candidate",Preview::Confirmation(_)=>"confirmation",Preview::Termination(_)=>"termination"}.into(),target_id:target,preview_fingerprint:hash(p)?,recorded_ms:now})}if anchor(tx,&owner,&a.statement.id)?.fingerprint!=a.fingerprint{return Err("基金来源/配置/订单已变化，请重新预览".into())}match p{Preview::Candidate(c)=>{if make_order(&owner,&c.id,&c.draft,&c.anchor,c.prepared_ms)?!=c.order{return Err("候选输入不一致".into())}opening_entry_allowed(tx,&owner,&c.order,&c.draft.statement_id,now)?;store::save_order_tx(tx,&c.order).map_err(err)?;save(tx,&Fact::Candidate{preview:c.clone(),recorded_ms:now})},Preview::Confirmation(c)=>{let candidate=candidate(&facts,&c.file.order_id)?;if c.anchor.statement.id!=candidate.anchor.statement.id||c.anchor.profile.id!=candidate.anchor.profile.id||!opening_confirmation_matches(candidate,&c.file)||!facts.iter().any(|f|matches!(f,Fact::File{file}if serde_json::to_value(file).ok()==serde_json::to_value(&c.file).ok())){return Err("确认文件与精确候选锚点不一致".into())}if !c.file.issues.is_empty()||confirmation(&c.file,&owner)?!=c.confirmation{return Err("确认文件不一致".into())}if projection(tx,&candidate.order,c.prepared_ms,i64::MAX,i64::MAX,Some(&c.confirmation),FUND_POSITION_VERSION)?!=c.projection{return Err("基金投影预览变化".into())}store::confirm_tx(tx,&c.confirmation).map_err(err)?;save(tx,&Fact::Confirmed{preview:c.clone(),recorded_ms:now,order_end:funds::max(tx,"fund_orders")?,confirmation_end:funds::max(tx,"fund_order_confirmations")?})},Preview::Termination(_)=>Err("终止路由错误".into())}})();result.map_err(Error::Invalid)}).map_err(err)
    }
}

fn make_termination(
    o: &FundOrder,
    id: &str,
    kind: nanfeng_core::fund_orders::TerminationKind,
    reason: &str,
    effective: i64,
    file: Option<&TerminationFile>,
    now: i64,
) -> Result<nanfeng_core::fund_orders::FundOrderTermination, String> {
    use nanfeng_core::fund_orders::{FundOrderTermination as T, TerminationKind as K};
    let (reason, source, reference, effective, evidence) = if kind == K::LocalWithdrawal {
        if file.is_some() {
            return Err("本地撤回不冒充外部声明".into());
        }
        (
            reason.to_string(),
            "identity-local-withdrawal".into(),
            o.id.clone(),
            effective,
            hash(&("local-withdrawal", &o.id, reason, effective))?,
        )
    } else {
        let f = file.ok_or("外部撤单/失败必须有独立原文")?;
        let w = f.wire.as_ref().ok_or("原文不可解析")?;
        if !f.issues.is_empty() || w.kind != kind || f.order_id != o.id || f.received_ms > now {
            return Err("终止原文或种类不匹配".into());
        };
        (
            w.reason.clone(),
            w.source.clone(),
            w.source_ref.clone(),
            w.effective_ms,
            f.raw_sha256.clone(),
        )
    };
    let t = T {
        id: id.into(),
        order_id: o.id.clone(),
        owner: o.owner.clone(),
        account: o.account.clone(),
        catalog: o.catalog.clone(),
        fund: o.fund.clone(),
        currency: o.currency.clone(),
        order_source_fingerprint: o.source_fingerprint.clone(),
        kind,
        reason,
        source,
        source_ref: reference,
        effective_ms: effective,
        recorded_ms: now,
        evidence_fingerprint: evidence,
        reviewer: o.owner.clone(),
    };
    t.validate_for(o).map_err(err)?;
    Ok(t)
}
fn parse_termination(
    raw: &[u8],
    o: &FundOrder,
    now: i64,
) -> (Option<TerminationWire>, Vec<String>) {
    use nanfeng_core::fund_orders::{FundOrderTermination as T, TerminationKind as K};
    let w: TerminationWire = match serde_json::from_slice(raw) {
        Ok(w) => w,
        Err(e) => return (None, vec![format!("终止JSON解析失败：第{}行，第{}列；请核对字段类型与格式。", e.line(), e.column())]),
    };
    let mut issues = vec![];
    if w.order_id != o.id || w.order_source_fingerprint != o.source_fingerprint {
        issues.push("终止来源的订单或原始来源指纹不匹配".into())
    }
    if w.kind == K::LocalWithdrawal {
        issues.push("独立文件仅声明来源撤单或失败".into())
    }
    let t = T {
        id: "11111111111111111111111111111111".into(),
        order_id: w.order_id.clone(),
        owner: o.owner.clone(),
        account: o.account.clone(),
        catalog: o.catalog.clone(),
        fund: o.fund.clone(),
        currency: o.currency.clone(),
        order_source_fingerprint: w.order_source_fingerprint.clone(),
        kind: w.kind,
        reason: w.reason.clone(),
        source: w.source.clone(),
        source_ref: w.source_ref.clone(),
        effective_ms: w.effective_ms,
        recorded_ms: now,
        evidence_fingerprint: bytes_hash(raw),
        reviewer: o.owner.clone(),
    };
    if t.validate_for(o).is_err() {
        issues.push("终止身份、来源、理由或日期不完整/无效".into())
    }
    (Some(w), issues)
}
fn audit_termination_file(cn: &Connection, owner: &str, f: &TerminationFile) -> Result<(), String> {
    let o = store::load_order_connection(cn, &f.order_id).map_err(err)?;
    let (w, issues) = parse_termination(&f.raw, &o, f.received_ms);
    if o.owner != owner
        || f.owner != owner
        || o.source != SOURCE
        || !f.local_use_declared
        || bytes_hash(&f.raw) != f.raw_sha256
        || serde_json::to_value(w).map_err(err)? != serde_json::to_value(&f.wire).map_err(err)?
        || !crate::parser_feedback::matches::<TerminationWire>(&f.raw, &f.issues, &issues, "终止JSON解析失败: ")
    {
        return Err("终止原文证据不一致".into());
    }
    Ok(())
}
fn audit_termination_preview(
    cn: &Connection,
    owner: &str,
    facts: &[Fact],
    p: &TerminationPreview,
) -> Result<(), String> {
    let c = candidate(facts, &p.order.id)?;
    audit_anchor(cn, owner, &p.anchor)?;
    if p.order.owner != owner
        || p.id != p.termination.id
        || p.order != c.order
        || hash(&p.anchor)? != hash(&c.anchor)?
    {
        return Err("终止预览身份或来源锚点不一致".into());
    }
    if let Some(file) = &p.file {
        audit_termination_file(cn, owner, file)?;
        if !facts.iter().any(|f|matches!(f,Fact::TerminationFile{file:v}if serde_json::to_value(v).ok()==serde_json::to_value(file).ok())){return Err("终止预览缺原文归档".into())}
    }
    let expected = make_termination(
        &p.order,
        &p.id,
        p.termination.kind,
        &p.termination.reason,
        p.termination.effective_ms,
        p.file.as_ref(),
        p.prepared_ms,
    )?;
    if expected != p.termination {
        return Err("终止预览内容不一致".into());
    }
    Ok(())
}
impl<K: KeyRepository> Ledger<K> {
    pub fn archive_fund_termination(
        &mut self,
        order_id: &str,
        name: String,
        raw: Vec<u8>,
        authorized: bool,
        now: i64,
    ) -> Result<TerminationFile, String> {
        self.financial_writable()?;
        if !authorized || raw.is_empty() || raw.len() > 16384 || name.is_empty() || name.len() > 120
        {
            return Err("终止资料需本地使用确认，至多16KiB".into());
        }
        let facts = self
            .vault
            .database()
            .read(|cn| Ok(audit_connection(cn, &self.owner)))
            .map_err(err)??;
        let c = candidate(&facts, order_id)?;
        if now < c.prepared_ms {
            return Err("终止资料早于候选记录".into());
        }
        let raw_sha256 = bytes_hash(&raw);
        if let Some(f) = facts.iter().find_map(|f| {
            if let Fact::TerminationFile { file } = f {
                (file.order_id == order_id && file.raw_sha256 == raw_sha256).then_some(file)
            } else {
                None
            }
        }) {
            return Ok(public_termination_file(f.clone()));
        }
        let (wire, issues) = parse_termination(&raw, &c.order, now);
        let f = TerminationFile {
            id: id()?,
            owner: self.owner.clone(),
            order_id: order_id.into(),
            name,
            raw,
            raw_sha256,
            received_ms: now,
            local_use_declared: true,
            wire,
            issues,
        };
        self.vault
            .database()
            .write_domain(|tx| {
                save(tx, &Fact::TerminationFile { file: f.clone() }).map_err(Error::Invalid)
            })
            .map_err(err)?;
        Ok(f)
    }
    pub fn prepare_fund_termination(
        &mut self,
        draft: TerminationDraft,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        self.vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let facts = audit_connection(cn, &self.owner)?;
                    let c = candidate(&facts, &draft.order_id)?;
                    if now < c.prepared_ms {
                        return Err("终止预览早于候选".into());
                    }
                    let (orders, confirmations) = store::list_connection(cn).map_err(err)?;
                    let states = nanfeng_core::fund_orders::lifecycle(
                        &orders,
                        &confirmations,
                        &store::terminations_connection(cn, i64::MAX).map_err(err)?,
                        nanfeng_core::fund_orders::MAX_TIME_MS,
                        nanfeng_core::fund_orders::MAX_TIME_MS,
                    )
                    .map_err(err)?;
                    if !matches!(
                        states.get(&c.id),
                        Some(nanfeng_core::fund_orders::OrderLifecycle::Pending)
                    ) {
                        return Err("仅已保存且尚无确认/终止的订单可终止".into());
                    }
                    let file = draft
                        .source_file
                        .as_ref()
                        .map(|id| {
                            facts
                                .iter()
                                .find_map(|f| {
                                    if let Fact::TerminationFile { file } = f {
                                        (file.id == *id).then_some(file.clone())
                                    } else {
                                        None
                                    }
                                })
                                .ok_or("终止原文不存在")
                        })
                        .transpose()?;
                    let id = id()?;
                    let termination = make_termination(
                        &c.order,
                        &id,
                        draft.kind,
                        &draft.reason,
                        draft.effective_ms,
                        file.as_ref(),
                        now,
                    )?;
                    Ok(Preview::Termination(Box::new(TerminationPreview {
                        id,
                        order: c.order.clone(),
                        anchor: c.anchor.clone(),
                        termination,
                        file,
                        prepared_ms: now,
                    })))
                })())
            })
            .map_err(err)?
    }
    fn finish_fund_termination(
        &mut self,
        p: &TerminationPreview,
        publish: bool,
        now: i64,
    ) -> Result<(), String> {
        self.financial_writable()?;
        let owner = self.owner.clone();
        self.vault.database().write_domain(|tx|{let result=(||{let facts=audit_connection(tx,&owner)?;if let Some(old)=facts.iter().find(|f|f.id()==p.id){if publish&&matches!(old,Fact::Terminated{preview,..}if serde_json::to_value(preview).ok()==serde_json::to_value(p).ok()){return Ok(())}return Err("该预览已处理".into())}
   if now<p.prepared_ms||now-p.prepared_ms>300000{return Err("终止预览过期".into())}audit_termination_preview(tx,&owner,&facts,p)?;
   if !publish{return save(tx,&Fact::Cancelled{id:p.id.clone(),owner:owner.clone(),preview_kind:"termination".into(),target_id:p.order.id.clone(),preview_fingerprint:hash(p)?,recorded_ms:now})}
   let mut termination=p.termination.clone();termination.recorded_ms=now;store::terminate_tx(tx,&termination).map_err(err)?;save(tx,&Fact::Terminated{preview:Box::new(p.clone()),termination,recorded_ms:now})})();result.map_err(Error::Invalid)}).map_err(err)
    }
}
