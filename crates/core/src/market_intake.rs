//! Local market input review. Declared quality never proves an external provider or permits a trade.
use crate::{
    decimal::DecimalValue as D,
    fund_nav::{self, FundNavKind, FundNavObservation, FundNavResolution},
    identity::valid_id,
    market_prices::{Interval, PriceObservation, PriceStatus},
    market_sessions::{
        self, MarketSessionObservation, MarketSessionQuery, MarketSessionResolution,
        MarketSessionStatus,
    },
    research::{bytes_hash, fingerprint},
    securities::{IdentitySnapshot, Instrument, InstrumentKind, ListingVersion},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const INTAKE_VERSION: &str = "local-market-intake-v1";
pub const INSTANT_SESSION_VERSION: &str = "local-market-intake-v4-effective-instant";
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataKind {
    Quote,
    Nav,
    Session,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    Unknown,
    Denied,
    LocalUseDeclared,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    Complete,
    Partial,
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceContract {
    pub name: String,
    pub version: String,
    pub kind: DataKind,
    pub permission: Permission,
    pub allows_cache: bool,
    pub allows_display: bool,
    pub coverage: Coverage,
    pub from_ms: i64,
    pub to_ms: i64,
    pub delay_ms: Option<i64>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputRequest {
    pub id: String,
    pub owner: String,
    pub catalog: String,
    pub instrument: String,
    pub listing: String,
    pub listing_revision: u32,
    pub currency: String,
    pub timezone: String,
    pub utc_offset_minutes: i16,
    pub market_date: String,
    pub received_ms: i64,
    pub source: SourceContract,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum WireObservation {
    Quote {
        effective_ms: i64,
        price: Option<D>,
        status: PriceStatus,
        interval: Interval,
    },
    Nav {
        value: D,
        nav_kind: FundNavKind,
        nav_date_ms: Option<i64>,
        disclosure_date_ms: Option<i64>,
        qdii: bool,
    },
    Session {
        effective_ms: i64,
        status: MarketSessionStatus,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Observation {
    Quote(PriceObservation),
    Nav(FundNavObservation),
    Session(MarketSessionObservation),
}
impl Observation {
    pub fn id(&self) -> &str {
        match self {
            Self::Quote(v) => &v.id,
            Self::Nav(v) => &v.id,
            Self::Session(v) => &v.id,
        }
    }
    fn kind(&self) -> DataKind {
        match self {
            Self::Quote(_) => DataKind::Quote,
            Self::Nav(_) => DataKind::Nav,
            Self::Session(_) => DataKind::Session,
        }
    }
    fn effective(&self) -> i64 {
        match self {
            Self::Quote(v) => v.effective_ms,
            Self::Nav(v) => v.nav_date_ms.unwrap_or(v.collected_ms),
            Self::Session(v) => v.effective_ms,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketRecord {
    pub request: InputRequest,
    pub version: String,
    pub raw: Vec<u8>,
    pub raw_sha256: String,
    pub observation: Option<Observation>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketQuery {
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub input_ids:Option<Vec<String>>,
    pub owner: String,
    pub catalog: String,
    pub listing: String,
    pub listing_revision: u32,
    pub currency: String,
    pub kind: DataKind,
    pub target_ms: i64,
    pub known_at_ms: i64,
    pub timezone: String,
    pub utc_offset_minutes: i16,
    pub market_date: String,
    pub max_age_ms: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    DeclaredOfficialRealtime,
    DeclaredOfficialDelayed,
    DeclaredOfficialNav,
    Estimate,
    LastKnown,
    Stale,
    Missing,
    MarketClosed,
    Halted,
    Unknown,
    Conflict,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuoteActionBasis {
    Unknown,
    PostCorporateActions,
}
impl QuoteActionBasis {
    fn is_unknown(value: &Self) -> bool {
        matches!(value, Self::Unknown)
    }
}
impl Default for QuoteActionBasis {
    fn default() -> Self {
        Self::Unknown
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketView {
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub unselected_input_ids:Vec<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub unselected_input_proof:Option<UnselectedInputProof>,
    pub version: String,
    pub query: MarketQuery,
    pub instrument: Instrument,
    pub listing: ListingVersion,
    pub records: Vec<MarketRecord>,
    pub quality: Quality,
    pub coverage: Coverage,
    pub value: Option<D>,
    pub selected_ids: Vec<String>,
    pub effective_ms: Option<i64>,
    pub nav_date_ms: Option<i64>,
    pub disclosure_date_ms: Option<i64>,
    pub session_status: Option<MarketSessionStatus>,
    pub session_conflict: bool,
    pub issues: Vec<String>,
    pub blocked: bool,
    pub input_fingerprint: String,
    pub verified_external_source: bool,
    pub financial_write_allowed: bool,
    pub network_allowed: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfirmMarket {
    pub id: String,
    pub query: MarketQuery,
    pub expected_fingerprint: String,
    pub confirmed_by: String,
    pub confirmed_ms: i64,
    #[serde(default,skip_serializing_if="QuoteActionBasis::is_unknown")]
    pub quote_action_basis: QuoteActionBasis,
    pub reason: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnselectedInputProof {
    pub version:String,
    pub count:usize,
    pub fingerprint:String,
}
pub struct UnselectedInputProofBuilder {
    hasher: Sha256,
    count: usize,
    previous: Option<String>,
}
impl UnselectedInputProof {
    pub fn builder() -> UnselectedInputProofBuilder {
        let mut hasher = Sha256::new();
        hasher.update(b"local-market-intake-unselected-input-proof-v1\0");
        UnselectedInputProofBuilder { hasher, count: 0, previous: None }
    }
}
impl UnselectedInputProofBuilder {
    pub fn push(&mut self, id: &str) -> Result<()> {
        if !valid_id(id) || self.previous.as_deref().is_some_and(|previous| previous >= id) {
            return Err(IntakeError::Invalid);
        }
        self.hasher.update(id.as_bytes());
        self.hasher.update([0]);
        self.previous = Some(id.into());
        self.count = self.count.checked_add(1).ok_or(IntakeError::Invalid)?;
        Ok(())
    }
    pub fn finish(self) -> UnselectedInputProof {
        UnselectedInputProof {
            version: "local-market-intake-unselected-input-proof-v1".into(),
            count: self.count,
            fingerprint: format!("{:x}", self.hasher.finalize()),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarketActor {
    Human { user_id: String },
    Automated,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketSnapshot {
    pub command: ConfirmMarket,
    pub view: MarketView,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum MarketFact {
    Input(Box<MarketRecord>),
    Snapshot(Box<MarketSnapshot>),
}
impl MarketFact {
    pub fn id(&self) -> &str {
        match self {
            Self::Input(v) => &v.request.id,
            Self::Snapshot(v) => &v.command.id,
        }
    }
    pub fn kind(&self) -> &str {
        match self {
            Self::Input(_) => "input",
            Self::Snapshot(_) => "snapshot",
        }
    }
    pub fn recorded_ms(&self) -> i64 {
        match self {
            Self::Input(v) => v.request.received_ms,
            Self::Snapshot(v) => v.command.confirmed_ms,
        }
    }
    pub fn scope(&self) -> (&str, &str, &str, u32) {
        match self {
            Self::Input(v) => (
                &v.request.owner,
                &v.request.catalog,
                &v.request.listing,
                v.request.listing_revision,
            ),
            Self::Snapshot(v) => (
                &v.command.query.owner,
                &v.command.query.catalog,
                &v.command.query.listing,
                v.command.query.listing_revision,
            ),
        }
    }
}
#[derive(Debug, thiserror::Error)]
pub enum IntakeError {
    #[error("市场输入或身份上下文无效")]
    Invalid,
    #[error("来源许可或输入校验未通过")]
    Blocked,
    #[error("快照来源已变化，需要重新审阅")]
    Stale,
    #[error("需要所属用户确认")]
    HumanRequired,
}
type Result<T> = std::result::Result<T, IntakeError>;
fn time(v: i64) -> bool {
    (0..=crate::trade_executions::MAX_TIME_MS).contains(&v)
}
fn text(v: &str) -> bool {
    !v.is_empty() && v.len() <= 128 && v.trim() == v && !v.chars().any(char::is_control)
}
fn iso(v: &str) -> bool {
    v.len() == 3 && v.bytes().all(|b| b.is_ascii_uppercase())
}
fn normalize(req: &InputRequest, raw: &[u8]) -> std::result::Result<Observation, String> {
    let wire: WireObservation =
        serde_json::from_slice(raw).map_err(|_| "invalid_structured_payload".to_owned())?;
    let observation = match wire {
        WireObservation::Quote {
            effective_ms,
            price,
            status,
            interval,
        } => {
            let v = PriceObservation {
                id: req.id.clone(),
                catalog: req.catalog.clone(),
                listing: req.listing.clone(),
                listing_revision: req.listing_revision,
                currency: req.currency.clone(),
                interval,
                effective_ms,
                recorded_ms: req.received_ms,
                source: req.source.name.clone(),
                semantic_version: req.source.version.clone(),
                raw_unadjusted_price: price,
                adjustment_factor_version: None,
                status,
            };
            v.validate().map_err(|_| "invalid_quote_fields")?;
            if market_sessions::market_date_at(effective_ms, req.utc_offset_minutes)
                .map_err(|_| "invalid_market_date")?
                != req.market_date
            {
                return Err("quote_market_date_mismatch".into());
            }
            if matches!(
                status,
                PriceStatus::OfficialRealtime | PriceStatus::OfficialDelayed
            ) {
                let delay = req.source.delay_ms.ok_or("official_delay_unknown")?;
                if (status == PriceStatus::OfficialRealtime && delay != 0)
                    || (status == PriceStatus::OfficialDelayed && delay == 0)
                    || req.received_ms - effective_ms < delay
                {
                    return Err("declared_quality_delay_mismatch".into());
                }
            }
            Observation::Quote(v)
        }
        WireObservation::Nav {
            value,
            nav_kind,
            nav_date_ms,
            disclosure_date_ms,
            qdii,
        } => {
            let v = FundNavObservation {
                id: req.id.clone(),
                catalog: req.catalog.clone(),
                fund: req.instrument.clone(),
                currency: req.currency.clone(),
                kind: nav_kind,
                nav: value,
                nav_date_ms,
                disclosure_date_ms,
                collected_ms: req.received_ms,
                qdii,
                source: req.source.name.clone(),
                raw_fingerprint: bytes_hash(raw),
                confidence: "unverified local source declaration".into(),
            };
            if !v.validate() || disclosure_date_ms.is_some_and(|t| t > req.received_ms) {
                return Err("invalid_nav_fields_or_disclosure_time".into());
            }
            let date = if let Some(t) = nav_date_ms {
                market_sessions::market_date_at(t, 0)
            } else {
                market_sessions::market_date_at(req.received_ms, req.utc_offset_minutes)
            }
            .map_err(|_| "invalid_nav_date")?;
            if date != req.market_date {
                return Err("nav_business_date_mismatch".into());
            }
            Observation::Nav(v)
        }
        WireObservation::Session {
            effective_ms,
            status,
        } => {
            let v = MarketSessionObservation {
                id: req.id.clone(),
                catalog: req.catalog.clone(),
                listing: req.listing.clone(),
                listing_revision: req.listing_revision,
                timezone: req.timezone.clone(),
                utc_offset_minutes: req.utc_offset_minutes,
                market_date: req.market_date.clone(),
                effective_ms,
                recorded_ms: req.received_ms,
                source: req.source.name.clone(),
                semantic_version: req.source.version.clone(),
                tzdb_ruleset: market_sessions::CURRENT_TZDB_RULESET.into(),
                status,
            };
            v.validate().map_err(|_| "invalid_session_fields")?;
            Observation::Session(v)
        }
    };
    if observation.kind() != req.source.kind {
        return Err("source_data_kind_mismatch".into());
    }
    if !(req.source.from_ms..=req.source.to_ms).contains(&observation.effective()) {
        return Err("outside_declared_source_range".into());
    }
    Ok(observation)
}
pub fn ingest(req: &InputRequest, raw: &[u8]) -> Result<MarketRecord> {
    if [
        &req.id,
        &req.owner,
        &req.catalog,
        &req.instrument,
        &req.listing,
    ]
    .iter()
    .any(|v| !valid_id(v))
        || req.listing_revision == 0
        || !iso(&req.currency)
        || !text(&req.timezone)
        || !(-840..=840).contains(&req.utc_offset_minutes)
        || req.market_date.len() != 10
        || !time(req.received_ms)
        || !text(&req.source.name)
        || !text(&req.source.version)
        || !time(req.source.from_ms)
        || !time(req.source.to_ms)
        || req.source.to_ms < req.source.from_ms
        || req.source.delay_ms.is_some_and(|v| v < 0)
        || raw.len() > 65_536
    {
        return Err(IntakeError::Invalid);
    }
    let (observation, issues) = match normalize(req, raw) {
        Ok(v) => (Some(v), vec![]),
        Err(e) => (None, vec![e]),
    };
    Ok(MarketRecord {
        request: req.clone(),
        version: INTAKE_VERSION.into(),
        raw: raw.to_vec(),
        raw_sha256: bytes_hash(raw),
        observation,
        issues,
    })
}
pub fn validate_record(r: &MarketRecord) -> Result<()> {
    let expected = ingest(&r.request, &r.raw)?;
    if expected == *r {
        return Ok(());
    }
    let mut legacy = expected;
    if let Some(Observation::Session(value)) = &mut legacy.observation {
        value.tzdb_ruleset = market_sessions::LEGACY_UNVERSIONED_TZDB_RULESET.into();
    }
    if legacy == *r {
        Ok(())
    } else {
        Err(IntakeError::Invalid)
    }
}
fn quality(status: PriceStatus) -> Quality {
    match status {
        PriceStatus::OfficialRealtime => Quality::DeclaredOfficialRealtime,
        PriceStatus::OfficialDelayed => Quality::DeclaredOfficialDelayed,
        PriceStatus::DerivedEstimate => Quality::Estimate,
        PriceStatus::LastKnown => Quality::LastKnown,
        PriceStatus::Stale => Quality::Stale,
        PriceStatus::Missing => Quality::Missing,
        PriceStatus::MarketClosed => Quality::MarketClosed,
        PriceStatus::Halted => Quality::Halted,
    }
}
fn quote_view(v: &mut MarketView) {
    let mut latest = std::collections::BTreeMap::<String, i64>::new();
    for r in &v.records {
        if let Some(Observation::Quote(p)) = &r.observation
            && p.effective_ms <= v.query.target_ms
        {
            let time = latest.entry(p.source.clone()).or_insert(p.effective_ms);
            *time = (*time).max(p.effective_ms);
        }
    }
    let rows: Vec<_> = v
        .records
        .iter()
        .filter_map(|r| match &r.observation {
            Some(Observation::Quote(p)) if latest.get(&p.source) == Some(&p.effective_ms) => {
                Some(p)
            }
            _ => None,
        })
        .collect();
    if rows.is_empty() {
        v.quality = Quality::Missing;
        v.issues.push("missing_quote".into());
        return;
    }
    let signatures: std::collections::BTreeSet<_> = rows
        .iter()
        .map(|p| fingerprint(&(&p.raw_unadjusted_price, p.status, p.interval)))
        .collect();
    v.selected_ids = rows.iter().map(|p| p.id.clone()).collect();
    if signatures.len() != 1 {
        v.quality = Quality::Conflict;
        v.issues.push("conflicting_latest_source_quotes".into());
        return;
    }
    let p = rows.iter().max_by_key(|p| p.effective_ms).unwrap();
    v.quality = quality(p.status);
    v.value = p.raw_unadjusted_price;
    v.effective_ms = Some(p.effective_ms);
    if v.value.is_some() && v.query.target_ms - p.effective_ms > v.query.max_age_ms {
        v.quality = Quality::Stale;
        v.issues.push("quote_age_exceeds_policy".into());
    }
    if v.session_conflict {
        v.quality = Quality::Conflict;
        v.value = None;
        v.issues.push("conflicting_market_sessions".into());
    } else {
        match v.session_status {
            Some(MarketSessionStatus::Trading) => {
                if matches!(v.quality, Quality::MarketClosed | Quality::Halted) {
                    v.quality = Quality::Conflict;
                    v.issues.push("quote_session_disagreement".into());
                }
            }
            Some(MarketSessionStatus::Halted) => {
                v.quality = Quality::Halted;
                v.value = None;
            }
            Some(MarketSessionStatus::Closed | MarketSessionStatus::Holiday) => {
                v.quality = Quality::MarketClosed;
                v.value = None;
            }
            _ => {
                v.quality = Quality::Unknown;
                v.value = None;
                v.issues.push("market_calendar_unknown".into());
            }
        }
    }
}
fn nav_view(v: &mut MarketView) {
    let rows: Vec<_> = v
        .records
        .iter()
        .filter_map(|r| match &r.observation {
            Some(Observation::Nav(n))
                if n.nav_date_ms.unwrap_or(n.collected_ms) <= v.query.target_ms =>
            {
                Some(n.clone())
            }
            _ => None,
        })
        .collect();
    let resolved = fund_nav::resolve(
        &rows,
        &v.query.catalog,
        &v.instrument.id,
        &v.query.currency,
        v.query.known_at_ms,
    );
    match resolved {
        FundNavResolution::Official {
            observation_id,
            nav,
            nav_date_ms,
            disclosure_date_ms,
        } => {
            v.quality = Quality::DeclaredOfficialNav;
            v.value = Some(nav);
            v.selected_ids = vec![observation_id];
            v.nav_date_ms = Some(nav_date_ms);
            v.disclosure_date_ms = Some(disclosure_date_ms);
            v.effective_ms = Some(nav_date_ms);
        }
        FundNavResolution::Estimate {
            observation_id,
            nav,
            collected_ms,
        } => {
            let mut latest = std::collections::BTreeMap::<String, i64>::new();
            for n in &rows {
                let t = latest.entry(n.source.clone()).or_insert(n.collected_ms);
                *t = (*t).max(n.collected_ms);
            }
            let values: std::collections::BTreeSet<_> = rows
                .iter()
                .filter(|n| latest.get(&n.source) == Some(&n.collected_ms))
                .map(|n| n.nav.to_string())
                .collect();
            if values.len() != 1 {
                v.quality = Quality::Conflict;
                v.issues.push("conflicting_latest_nav_estimates".into());
                return;
            }
            v.quality = Quality::Estimate;
            v.value = Some(nav);
            v.selected_ids = vec![observation_id];
            v.effective_ms = Some(collected_ms);
        }
        FundNavResolution::Unknown { reason } => {
            v.quality = if reason == "conflicting_official_nav" {
                Quality::Conflict
            } else {
                Quality::Unknown
            };
            v.issues.push(reason);
        }
    }
    if v.value.is_some()
        && v.effective_ms
            .is_some_and(|t| v.query.target_ms - t > v.query.max_age_ms)
    {
        v.quality = Quality::Stale;
        v.issues.push("nav_age_exceeds_policy".into());
    }
}
pub fn preview(
    records: &[MarketRecord],
    book: &IdentitySnapshot,
    q: &MarketQuery,
) -> Result<MarketView> {
    preview_with_session_time(records, book, q, false)
}
/// Read-model semantics chosen by a versioned owner. Existing snapshot confirmation
/// and validation continue to call `preview`, preserving their frozen fingerprints.
pub fn preview_at_instant(
    records: &[MarketRecord],
    book: &IdentitySnapshot,
    q: &MarketQuery,
) -> Result<MarketView> {
    preview_with_session_time(records, book, q, true)
}
fn preview_with_session_time(
    records: &[MarketRecord],
    book: &IdentitySnapshot,
    q: &MarketQuery,
    at_instant: bool,
) -> Result<MarketView> {
    if [&q.owner, &q.catalog, &q.listing]
        .iter()
        .any(|v| !valid_id(v))
        || q.catalog != book.catalog.id
        || q.listing_revision == 0
        || !iso(&q.currency)
        || !time(q.target_ms)
        || !time(q.known_at_ms)
        || q.target_ms > q.known_at_ms
        || q.max_age_ms < 0
        || market_sessions::market_date_at(q.target_ms, q.utc_offset_minutes)
            .map_err(|_| IntakeError::Invalid)?
            != q.market_date
    {
        return Err(IntakeError::Invalid);
    }
    let listing = book
        .listing_versions
        .iter()
        .find(|l| l.id == q.listing && l.revision == q.listing_revision)
        .ok_or(IntakeError::Invalid)?
        .clone();
    let instrument = book
        .instruments
        .iter()
        .find(|i| i.id == listing.instrument)
        .ok_or(IntakeError::Invalid)?
        .clone();
    if q.currency != listing.currency || q.timezone != listing.timezone {
        return Err(IntakeError::Invalid);
    }
    let mut available: Vec<_> = records
        .iter()
        .filter(|r| {
            let x = &r.request;
            x.owner == q.owner
                && x.catalog == q.catalog
                && x.listing == q.listing
                && x.listing_revision == q.listing_revision
                && x.received_ms <= q.known_at_ms
                && (x.source.kind == q.kind
                    || (q.kind == DataKind::Quote && x.source.kind == DataKind::Session))
        })
        .cloned()
        .collect();
    if q.input_ids.is_none() && available.len() > 256 {
        return Err(IntakeError::Invalid);
    }
    let (mut selected, unselected_input_ids, unselected_input_proof, version) = if let Some(ids)=&q.input_ids{
        if ids.is_empty()||ids.len()>256||ids.iter().any(|id|!valid_id(id))||ids.windows(2).any(|w|w[0]>=w[1])||ids.iter().any(|id|!available.iter().any(|r|&r.request.id==id)){return Err(IntakeError::Invalid)}
        let mut unselected:Vec<_>=available.iter().filter(|r|!ids.contains(&r.request.id)).map(|r|r.request.id.clone()).collect();unselected.sort();
        let proof=if available.len()>65_536 {let mut builder=UnselectedInputProof::builder();for id in &unselected{builder.push(id)?}Some(builder.finish())}else{None};
        available.retain(|r|ids.contains(&r.request.id));
        let legacy=if proof.is_none(){unselected}else{vec![]};
        let version=if proof.is_some(){"local-market-intake-v3-explicit-source-proof"}else{"local-market-intake-v2-explicit-source-set"};
        (available,legacy,proof,version)
    }else{(available,vec![],None,INTAKE_VERSION)};
    selected.sort_by(|a, b| a.request.id.cmp(&b.request.id));
    let mut seen = std::collections::BTreeSet::new();
    let mut issues = vec![];
    let mut blocked = false;
    let mut coverage = if selected.iter().any(|r| r.request.source.kind == q.kind) {
        Coverage::Complete
    } else {
        Coverage::Unknown
    };
    if listing.recorded_ms > q.known_at_ms || instrument.recorded_ms > q.known_at_ms {
        blocked = true;
        issues.push("identity_not_known_at_cutoff".into());
    }
    for r in &selected {
        validate_record(r)?;
        if !seen.insert(&r.request.id) {
            return Err(IntakeError::Invalid);
        }
        let x = &r.request;
        if !r.issues.is_empty() {
            blocked = true;
            issues.extend(r.issues.clone());
        }
        let offset_matches = if at_instant {
            match &r.observation {
                Some(Observation::Session(session)) => session.validate().is_ok(),
                Some(Observation::Quote(quote)) => market_sessions::iana_market_date_at(quote.effective_ms, &x.timezone)
                    .is_ok_and(|(date, offset)| date == x.market_date && offset == x.utc_offset_minutes),
                _ => x.utc_offset_minutes == q.utc_offset_minutes,
            }
        } else { x.utc_offset_minutes == q.utc_offset_minutes };
        if x.instrument != instrument.id
            || x.currency != q.currency
            || x.timezone != q.timezone
            || !offset_matches
            || x.received_ms < listing.recorded_ms
        {
            blocked = true;
            issues.push("observation_identity_currency_or_timezone_mismatch".into());
        }
        if x.source.permission != Permission::LocalUseDeclared
            || !x.source.allows_cache
            || !x.source.allows_display
        {
            blocked = true;
            issues.push("local_source_permission_not_declared".into());
        }
        if (x.source.kind == DataKind::Quote
            && !matches!(
                instrument.kind,
                InstrumentKind::Stock
                    | InstrumentKind::Etf
                    | InstrumentKind::DepositaryReceipt
                    | InstrumentKind::Bond
            ))
            || (x.source.kind == DataKind::Nav
                && !matches!(
                    instrument.kind,
                    InstrumentKind::FundUnit | InstrumentKind::Etf
                ))
        {
            blocked = true;
            issues.push("wrong_asset_data_kind".into());
        }
        if x.source.coverage == Coverage::Unknown {
            coverage = Coverage::Unknown
        } else if coverage == Coverage::Complete
            && (x.source.coverage == Coverage::Partial || q.target_ms > x.source.to_ms)
        {
            coverage = Coverage::Partial
        }
    }
    let version = if at_instant { INSTANT_SESSION_VERSION } else { version };
    let sessions: Vec<_> = selected
        .iter()
        .filter_map(|r| match &r.observation {
            Some(Observation::Session(s)) => Some(s.clone()),
            _ => None,
        })
        .collect();
    let resolve = if at_instant { market_sessions::resolve_at_instant } else { market_sessions::resolve };
    let session = resolve(
        &sessions,
        MarketSessionQuery {
            catalog: &q.catalog,
            listing: &q.listing,
            listing_revision: q.listing_revision,
            timezone: &q.timezone,
            utc_offset_minutes: q.utc_offset_minutes,
            instant_ms: q.target_ms,
            as_of: q.known_at_ms,
        },
    )
    .map_err(|_| IntakeError::Invalid)?;
    let (session_status, session_conflict) = match session {
        MarketSessionResolution::Observed { status, .. } => (Some(status), false),
        MarketSessionResolution::Conflict { .. } => (None, true),
        _ => (None, false),
    };
    let input_fingerprint = if q.input_ids.is_some(){if let Some(proof)=&unselected_input_proof{fingerprint(&(version,q,&selected,proof,&instrument,&listing))}else{fingerprint(&(version,q,&selected,&unselected_input_ids,&instrument,&listing))}}else{fingerprint(&(version, q, &selected, &instrument, &listing))};
    let mut v = MarketView {
        unselected_input_ids,
        unselected_input_proof,
        version: version.into(),
        query: q.clone(),
        instrument,
        listing,
        records: selected,
        quality: Quality::Unknown,
        coverage,
        value: None,
        selected_ids: vec![],
        effective_ms: None,
        nav_date_ms: None,
        disclosure_date_ms: None,
        session_status,
        session_conflict,
        issues,
        blocked,
        input_fingerprint,
        verified_external_source: false,
        financial_write_allowed: false,
        network_allowed: false,
    };
    if !blocked {
        match q.kind {
            DataKind::Quote => quote_view(&mut v),
            DataKind::Nav => nav_view(&mut v),
            DataKind::Session => {
                v.quality = if session_conflict {
                    Quality::Conflict
                } else {
                    match session_status {
                        Some(MarketSessionStatus::Trading) => Quality::LastKnown,
                        Some(MarketSessionStatus::Closed | MarketSessionStatus::Holiday) => {
                            Quality::MarketClosed
                        }
                        Some(MarketSessionStatus::Halted) => Quality::Halted,
                        _ => Quality::Unknown,
                    }
                };
            }
        }
    }
    if coverage == Coverage::Unknown {
        v.quality = Quality::Unknown;
        v.value = None;
        v.issues.push("coverage_unknown".into());
    } else if coverage == Coverage::Partial {
        v.issues.push("coverage_partial".into());
    }
    Ok(v)
}
pub fn preview_audited_explicit_selection(
    records: &[MarketRecord],
    book: &IdentitySnapshot,
    q: &MarketQuery,
    proof: UnselectedInputProof,
) -> Result<MarketView> {
    if q.input_ids.is_none()
        || proof.version != "local-market-intake-unselected-input-proof-v1"
        || proof.count == 0
        || proof.fingerprint.len() != 64
        || !proof.fingerprint.bytes().all(|v| v.is_ascii_hexdigit())
    {
        return Err(IntakeError::Invalid);
    }
    let mut view = preview(records, book, q)?;
    view.unselected_input_ids.clear();
    view.unselected_input_proof = Some(proof.clone());
    view.version = "local-market-intake-v3-explicit-source-proof".into();
    view.input_fingerprint = fingerprint(&(
        view.version.as_str(),
        q,
        &view.records,
        &proof,
        &view.instrument,
        &view.listing,
    ));
    Ok(view)
}
pub fn require_human(actor: &MarketActor, owner: &str) -> Result<()> {
    if !matches!(actor,MarketActor::Human{user_id}if user_id==owner) {
        return Err(IntakeError::HumanRequired);
    }
    Ok(())
}
pub fn valid_confirmation_reason(reason: &str) -> bool {
    text(reason)
}
pub fn confirm(
    records: &[MarketRecord],
    book: &IdentitySnapshot,
    cmd: &ConfirmMarket,
    actor: &MarketActor,
) -> Result<MarketSnapshot> {
    require_human(actor, &cmd.query.owner)?;
    let view = preview(records, book, &cmd.query)?;
    if cmd.expected_fingerprint != view.input_fingerprint {
        return Err(IntakeError::Stale);
    }
    if view.blocked {
        return Err(IntakeError::Blocked);
    }
    if !valid_id(&cmd.id)
        || records.iter().any(|r| r.request.id == cmd.id)
        || cmd.confirmed_by != cmd.query.owner
        || !time(cmd.confirmed_ms)
        || cmd.confirmed_ms < cmd.query.known_at_ms
        || !valid_confirmation_reason(&cmd.reason)
    {
        return Err(IntakeError::Invalid);
    }
    Ok(MarketSnapshot {
        command: cmd.clone(),
        view,
    })
}
pub fn validate_snapshot(
    records: &[MarketRecord],
    book: &IdentitySnapshot,
    s: &MarketSnapshot,
) -> Result<()> {
    let legacy = s.view.records.iter().any(|record| {
        matches!(&record.observation,Some(Observation::Session(value)) if value.tzdb_ruleset==market_sessions::LEGACY_UNVERSIONED_TZDB_RULESET)
    });
    let normalized;
    let records = if legacy {
        normalized = records
            .iter()
            .cloned()
            .map(|mut record| {
                if let Some(Observation::Session(value)) = &mut record.observation {
                    value.tzdb_ruleset =
                        market_sessions::LEGACY_UNVERSIONED_TZDB_RULESET.into();
                }
                record
            })
            .collect::<Vec<_>>();
        normalized.as_slice()
    } else {
        records
    };
    let expected = confirm(
        records,
        book,
        &s.command,
        &MarketActor::Human {
            user_id: s.command.query.owner.clone(),
        },
    )?;
    if expected != *s {
        return Err(IntakeError::Invalid);
    }
    Ok(())
}
