//! Versioned import review; parsing never commits a financial fact.
use crate::{
    accounts::{Account, AccountState, Currency},
    decimal::DecimalValue,
    file_input::{FileDraft, MAX_FILE_BYTES},
    identity::valid_id,
    import_duplicate_review::{self, NearDuplicateSignals},
    import_sessions::{self, SyntheticTradeTemplate},
    research::{bytes_hash, fingerprint},
    securities::ListingVersion,
    trade_executions::{MAX_TIME_MS, TradeExecution},
};
use serde::{Deserialize, Serialize};
pub const PARSER_VERSION: &str = "synthetic-trade-csv-review-v1";
pub const HEADER: &str =
    "id,side,quantity,execution_price,fee,tax,trade_ms,settlement_ms,dedup_id,recorded_ms";
pub const MAX_ROWS: usize = 256;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveRequest {
    pub id: String,
    pub template: SyntheticTradeTemplate,
    pub file_name: String,
    pub acquired_ms: i64,
    pub as_of_ms: i64,
    pub created_by: String,
    pub sensitive: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowIssue {
    pub line: u32,
    pub field: String,
    pub code: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParsedRow {
    pub id: String,
    pub line: u32,
    pub raw_sha256: String,
    pub value: Option<TradeExecution>,
    pub issues: Vec<RowIssue>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportBatch {
    pub request: ArchiveRequest,
    pub parser_version: String,
    pub media_type: String,
    pub encoding: String,
    pub raw: Vec<u8>,
    pub raw_sha256: String,
    pub rows: Vec<ParsedRow>,
    pub issues: Vec<RowIssue>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportContext {
    pub account: Account,
    pub currency: Currency,
    pub listing: ListingVersion,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowStatus {
    New,
    Duplicate,
    Conflict,
    NearDuplicate,
    Invalid,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowReview {
    pub row: ParsedRow,
    pub status: RowStatus,
    pub against: Vec<String>,
    pub near: Vec<NearDuplicateSignals>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportPreview {
    pub batch_id: String,
    pub batch_fingerprint: String,
    pub context: ImportContext,
    pub existing: Vec<TradeExecution>,
    pub rows: Vec<RowReview>,
    pub issues: Vec<RowIssue>,
    pub fingerprint: String,
    pub automatic_write_allowed: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowChoice {
    Import,
    ImportDistinct,
    Skip,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowDecision {
    pub candidate_id: String,
    pub choice: RowChoice,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfirmImport {
    pub id: String,
    pub batch_id: String,
    pub expected_preview: String,
    pub decisions: Vec<RowDecision>,
    pub confirmed_by: String,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportActor {
    Human { user_id: String },
    Automated,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportCommit {
    pub command: ConfirmImport,
    pub reviewed: ImportPreview,
    pub imported: Vec<TradeExecution>,
    pub skipped: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportReport {
    pub preview: ImportPreview,
    pub commit: Option<ImportCommit>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum ImportFact {
    Batch(Box<ImportBatch>),
    Commit(Box<ImportCommit>),
}
impl ImportFact {
    pub fn id(&self) -> &str {
        match self {
            Self::Batch(b) => &b.request.id,
            Self::Commit(c) => &c.command.id,
        }
    }
    pub fn batch_id(&self) -> &str {
        match self {
            Self::Batch(b) => &b.request.id,
            Self::Commit(c) => &c.command.batch_id,
        }
    }
    pub fn kind(&self) -> &str {
        match self {
            Self::Batch(_) => "batch",
            Self::Commit(_) => "commit",
        }
    }
    pub fn recorded_ms(&self) -> i64 {
        match self {
            Self::Batch(b) => b.request.acquired_ms,
            Self::Commit(c) => c.command.confirmed_ms,
        }
    }
}
#[derive(Debug, thiserror::Error)]
pub enum ImportBatchError {
    #[error("导入输入或冻结事实无效")]
    Invalid,
    #[error("预览已变化，需要重新审阅")]
    Stale,
    #[error("需要所属用户明确确认")]
    HumanRequired,
    #[error("候选无效、重复或冲突，不能按当前决定写入")]
    Blocked,
}
type Result<T> = std::result::Result<T, ImportBatchError>;
fn text(v: &str, max: usize) -> bool {
    !v.is_empty() && v.len() <= max && v.trim() == v && !v.chars().any(char::is_control)
}
fn time(v: i64) -> bool {
    (0..=MAX_TIME_MS).contains(&v)
}
fn issue(line: u32, field: &str, code: &str) -> RowIssue {
    RowIssue {
        line,
        field: field.into(),
        code: code.into(),
    }
}
fn parse(req: &ArchiveRequest, raw: &[u8]) -> (Vec<ParsedRow>, Vec<RowIssue>) {
    if let Err(e) = FileDraft::from_bytes(req.id.clone(), req.file_name.clone(), raw) {
        return (vec![], vec![issue(0, "file", &e.to_string())]);
    }
    let Ok(csv) = std::str::from_utf8(raw) else {
        return (vec![], vec![issue(0, "encoding", "utf8_required")]);
    };
    let csv = csv.strip_prefix('\u{feff}').unwrap_or(csv);
    let mut lines = csv.lines();
    if lines.next() != Some(HEADER) {
        return (vec![], vec![issue(1, "header", "unsupported_template")]);
    }
    let lines: Vec<_> = lines.collect();
    if lines.is_empty() || lines.len() > MAX_ROWS {
        return (vec![], vec![issue(0, "rows", "expected_1_to_256_rows")]);
    }
    let rows = lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let n = i as u32 + 2;
            let mut issues = vec![];
            let p: Vec<_> = line.split(',').collect();
            if p.len() != 10 || line.contains('"') {
                issues.push(issue(n, "row", "unquoted_10_columns_required"));
            } else {
                for (index, field) in [
                    (2, "quantity"),
                    (3, "execution_price"),
                    (4, "fee"),
                    (5, "tax"),
                ] {
                    if p[index].parse::<DecimalValue>().is_err() {
                        issues.push(issue(n, field, "exact_decimal_required"));
                    }
                }
                for (index, field) in [(6, "trade_ms"), (7, "settlement_ms"), (9, "recorded_ms")] {
                    if !p[index].bytes().all(|v| v.is_ascii_digit())
                        || p[index].parse::<i64>().ok().is_none_or(|v| !time(v))
                    {
                        issues.push(issue(n, field, "utc_epoch_milliseconds_required"));
                    }
                }
                if !valid_id(p[0]) {
                    issues.push(issue(n, "id", "stable_id_required"));
                }
                if !matches!(p[1], "buy" | "sell") {
                    issues.push(issue(n, "side", "buy_or_sell_required"));
                }
            }
            let value = if issues.is_empty() {
                let one = format!("{HEADER}\n{line}");
                let mapped =
                    import_sessions::preview(req.id.clone(), req.file_name.clone(), one.as_bytes())
                        .and_then(|s| {
                            import_sessions::map_synthetic_csv(&s, one.as_bytes(), &req.template)
                        });
                match mapped {
                    Ok(mut values) => {
                        let v = values.remove(0);
                        if v.trade_ms > req.as_of_ms || v.recorded_ms > req.acquired_ms {
                            issues.push(issue(n, "date", "after_declared_cutoff"));
                            None
                        } else {
                            Some(v)
                        }
                    }
                    Err(_) => {
                        issues.push(issue(n, "row", "invalid_trade_fields_or_date_order"));
                        None
                    }
                }
            } else {
                None
            };
            ParsedRow {
                id: fingerprint(&(PARSER_VERSION, &req.id, n))[..32].into(),
                line: n,
                raw_sha256: bytes_hash(line.as_bytes()),
                value,
                issues,
            }
        })
        .collect();
    (rows, vec![])
}
pub fn archive(req: &ArchiveRequest, raw: &[u8]) -> Result<ImportBatch> {
    let t = &req.template;
    if [
        &req.id,
        &t.owner,
        &t.account,
        &t.catalog,
        &t.instrument,
        &t.listing,
    ]
    .iter()
    .any(|v| !valid_id(v))
        || t.listing_revision == 0
        || !crate::accounts::valid_currency_code(&t.currency)
        || !text(&t.source, 128)
        || !text(&t.source_version, 128)
        || !text(&req.file_name, 255)
        || req.file_name.contains(['/', '\\', ':'])
        || !req.file_name.to_ascii_lowercase().ends_with(".csv")
        || req.created_by != t.owner
        || !time(req.acquired_ms)
        || !time(req.as_of_ms)
        || req.as_of_ms > req.acquired_ms
        || raw.len() > MAX_FILE_BYTES
    {
        return Err(ImportBatchError::Invalid);
    }
    let (rows, issues) = parse(req, raw);
    Ok(ImportBatch {
        request: req.clone(),
        parser_version: PARSER_VERSION.into(),
        media_type: "text/csv".into(),
        encoding: "utf-8".into(),
        raw: raw.to_vec(),
        raw_sha256: bytes_hash(raw),
        rows,
        issues,
    })
}
pub fn validate_batch(b: &ImportBatch) -> Result<()> {
    if archive(&b.request, &b.raw)? != *b {
        return Err(ImportBatchError::Invalid);
    }
    Ok(())
}
fn same_key(a: &TradeExecution, b: &TradeExecution) -> bool {
    a.owner == b.owner && a.account == b.account && a.source == b.source && a.dedup_id == b.dedup_id
}
fn same_values(a: &TradeExecution, b: &TradeExecution) -> bool {
    let mut a = a.clone();
    a.id = b.id.clone();
    a.recorded_ms = b.recorded_ms;
    a.source_version = b.source_version.clone();
    a == *b
}
fn context_issues(b: &ImportBatch, c: &ImportContext) -> Vec<RowIssue> {
    let t = &b.request.template;
    let mut issues = vec![];
    if c.account.validate().is_err()
        || c.currency.validate().is_err()
        || c.account.owner != t.owner
        || c.account.id != t.account
        || c.currency.owner != t.owner
        || c.currency.code != t.currency
        || c.account.currency != t.currency
        || c.listing.catalog != t.catalog
        || c.listing.id != t.listing
        || c.listing.instrument != t.instrument
        || c.listing.revision != t.listing_revision
        || c.listing.currency != t.currency
    {
        issues.push(issue(0, "context", "identity_or_currency_mismatch"));
    }
    if c.account.state != AccountState::Active || !c.currency.enabled {
        issues.push(issue(0, "context", "account_or_currency_inactive"));
    }
    issues
}
pub fn preview(
    b: &ImportBatch,
    c: &ImportContext,
    existing: &[TradeExecution],
) -> Result<ImportPreview> {
    validate_batch(b)?;
    if existing.len() > 512 {
        return Err(ImportBatchError::Invalid);
    }
    let t = &b.request.template;
    if existing
        .iter()
        .any(|v| v.validate().is_err() || v.owner != t.owner || v.account != t.account)
    {
        return Err(ImportBatchError::Invalid);
    }
    let mut ids = std::collections::BTreeSet::new();
    if existing.iter().any(|v| !ids.insert(&v.id)) {
        return Err(ImportBatchError::Invalid);
    }
    let mut existing = existing.to_vec();
    existing.sort_by(|a, b| a.id.cmp(&b.id));
    let mut rows = vec![];
    for (index, row) in b.rows.iter().enumerate() {
        let mut r = RowReview {
            row: row.clone(),
            status: if row.value.is_some() {
                RowStatus::New
            } else {
                RowStatus::Invalid
            },
            against: vec![],
            near: vec![],
        };
        if let Some(v) = &row.value {
            let mut duplicates = vec![];
            let mut conflicts = vec![];
            let mut near = vec![];
            for (other_index, other) in b.rows.iter().enumerate() {
                if index == other_index {
                    continue;
                }
                if let Some(other) = &other.value {
                    if same_key(v, other) || v.id == other.id {
                        if same_key(v, other) && same_values(v, other) {
                            if other_index < index {
                                duplicates.push(b.rows[other_index].id.clone())
                            }
                        } else {
                            conflicts.push(b.rows[other_index].id.clone())
                        }
                    } else if let Ok(s) = import_duplicate_review::signals(v, other)
                        && s.near
                    {
                        near.push((b.rows[other_index].id.clone(), s));
                    }
                }
            }
            for other in &existing {
                if same_key(v, other) || v.id == other.id {
                    if same_key(v, other) && same_values(v, other) {
                        duplicates.push(other.id.clone())
                    } else {
                        conflicts.push(other.id.clone())
                    }
                } else if let Ok(s) = import_duplicate_review::signals(v, other)
                    && s.near
                {
                    near.push((other.id.clone(), s));
                }
            }
            if !conflicts.is_empty() {
                r.status = RowStatus::Conflict;
                r.against = conflicts
            } else if !duplicates.is_empty() {
                r.status = RowStatus::Duplicate;
                r.against = duplicates
            } else if !near.is_empty() {
                r.status = RowStatus::NearDuplicate;
                for (id, s) in near {
                    r.against.push(id);
                    r.near.push(s)
                }
            }
        }
        rows.push(r)
    }
    let mut issues = b.issues.clone();
    issues.extend(context_issues(b, c));
    let mut p = ImportPreview {
        batch_id: b.request.id.clone(),
        batch_fingerprint: fingerprint(b),
        context: c.clone(),
        existing,
        rows,
        issues,
        fingerprint: String::new(),
        automatic_write_allowed: false,
    };
    p.fingerprint = fingerprint(&p);
    Ok(p)
}
pub fn require_human(actor: &ImportActor, owner: &str) -> Result<()> {
    if !matches!(actor,ImportActor::Human{user_id}if user_id==owner) {
        return Err(ImportBatchError::HumanRequired);
    }
    Ok(())
}
pub fn confirm(
    b: &ImportBatch,
    c: &ImportContext,
    existing: &[TradeExecution],
    cmd: &ConfirmImport,
    actor: &ImportActor,
) -> Result<ImportCommit> {
    require_human(actor, &b.request.template.owner)?;
    let p = preview(b, c, existing)?;
    if p.fingerprint != cmd.expected_preview {
        return Err(ImportBatchError::Stale);
    }
    if !valid_id(&cmd.id)
        || cmd.id == b.request.id
        || cmd.batch_id != b.request.id
        || cmd.confirmed_by != b.request.template.owner
        || !time(cmd.confirmed_ms)
        || cmd.confirmed_ms < b.request.acquired_ms
        || cmd.confirmed_ms < c.account.changed_ms
        || cmd.confirmed_ms < c.currency.changed_ms
        || cmd.confirmed_ms < c.listing.recorded_ms
        || !text(&cmd.reason, 1024)
        || !p.issues.is_empty()
        || cmd.decisions.len() != p.rows.len()
    {
        return Err(ImportBatchError::Blocked);
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut imported = vec![];
    let mut skipped = vec![];
    for d in &cmd.decisions {
        if !seen.insert(&d.candidate_id) || !text(&d.reason, 1024) {
            return Err(ImportBatchError::Invalid);
        }
        let r = p
            .rows
            .iter()
            .find(|r| r.row.id == d.candidate_id)
            .ok_or(ImportBatchError::Invalid)?;
        match (d.choice, r.status) {
            (RowChoice::Skip, _) => skipped.push(r.row.id.clone()),
            (RowChoice::Import, RowStatus::New)
            | (RowChoice::ImportDistinct, RowStatus::NearDuplicate) => {
                imported.push(r.row.value.clone().ok_or(ImportBatchError::Invalid)?)
            }
            _ => return Err(ImportBatchError::Blocked),
        }
    }
    Ok(ImportCommit {
        command: cmd.clone(),
        reviewed: p,
        imported,
        skipped,
    })
}
pub fn validate_commit(b: &ImportBatch, c: &ImportCommit) -> Result<()> {
    let expected = confirm(
        b,
        &c.reviewed.context,
        &c.reviewed.existing,
        &c.command,
        &ImportActor::Human {
            user_id: b.request.template.owner.clone(),
        },
    )?;
    if expected != *c {
        return Err(ImportBatchError::Invalid);
    }
    Ok(())
}
