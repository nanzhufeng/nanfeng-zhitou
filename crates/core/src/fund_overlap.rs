//! Historical identity overlap with bounded, explicitly mapped fund look-through.
//! Never a live portfolio exposure model.
use crate::{
    decimal::DecimalValue,
    identity::valid_id,
    securities::{IdentitySnapshot, InstrumentKind},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
pub const OVERLAP_VERSION: &str = "fund-direct-overlap-v4-recursive-explicit-lookthrough";
pub const PERSONAL_OVERLAP_VALUE_VERSION: &str = "personal-fund-direct-overlap-value-v1";
const MAX_TIME: i64 = 253_402_300_799_999;
/// A finite bound prevents an otherwise valid-but-hostile disclosure graph from
/// turning a read-only overlap request into an unbounded traversal.
const MAX_NESTED_FUND_DEPTH: usize = 8;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    Complete,
    Partial,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataQuality {
    Confirmed,
    Estimated,
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceEvidence {
    pub source: String,
    pub record_key: String,
    pub fingerprint: String,
    pub recorded_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundComponent {
    pub instrument: String,
    /// Fraction of this fund's net assets, never a percentage or investor allocation.
    pub nav_weight: Option<DecimalValue>,
    /// Optional, immutable mapping from this component security to the exact
    /// fund-ledger identity whose disclosure may be read one level deeper.
    /// Without it, a fund/ETF component is deliberately not inferred.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nested_fund: Option<NestedFundIdentity>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestedFundIdentity {
    pub catalog: String,
    pub fund: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundHoldingDisclosure {
    pub id: String,
    /// Catalog containing the component instruments. Legacy disclosures also
    /// stored the fund identity here.
    pub catalog: String,
    /// Separate fund-ledger identity catalog. `None` preserves v1 facts whose
    /// fund and components lived in the same securities catalog.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund_catalog: Option<String>,
    pub fund: String,
    /// Holdings reporting cutoff, distinct from publication and collection.
    pub as_of_ms: i64,
    pub published_ms: i64,
    pub evidence: SourceEvidence,
    pub coverage: Coverage,
    pub quality: DataQuality,
    pub components: Vec<FundComponent>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectPosition {
    pub instrument: String,
    pub shares: Option<DecimalValue>,
    /// Fraction of the explicitly declared direct-holdings basket only.
    pub basket_weight: Option<DecimalValue>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectHoldingSnapshot {
    pub id: String,
    pub owner: String,
    pub account: String,
    pub catalog: String,
    pub as_of_ms: i64,
    pub evidence: SourceEvidence,
    pub coverage: Coverage,
    pub quality: DataQuality,
    pub positions: Vec<DirectPosition>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlapRequest {
    pub direct_snapshot_id: String,
    /// Exact fund-ledger identity catalog. `None` is the legacy same-catalog
    /// contract and remains byte-compatible with existing immutable caches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund_catalog: Option<String>,
    pub funds: Vec<String>,
    pub known_at_ms: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlapStatus {
    Comparable,
    Limited,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlapIssueKind {
    MissingDisclosure,
    NoCommonDisclosureDate,
    DirectDateMismatch,
    IncompleteComponents,
    EstimatedInput,
    UnknownInput,
    MissingComponentWeight,
    /// A first-level disclosure contains a fund or ETF component. Its next
    /// level has not been frozen in this report, so the result is limited.
    NestedFundComponent,
    ConflictingDisclosures,
    IncompleteDirectHoldings,
    ConflictingDirectHoldings,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlapIssue {
    pub kind: OverlapIssueKind,
    pub fund: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DateRange {
    pub earliest_ms: i64,
    pub latest_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlapMatch {
    pub instrument: String,
    pub fund_nav_weight: Option<DecimalValue>,
    pub direct_shares: Option<DecimalValue>,
    pub direct_basket_weight: Option<DecimalValue>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundOverlap {
    pub fund: String,
    pub disclosure_ids: Vec<String>,
    pub as_of_ms: i64,
    pub coverage: Coverage,
    pub quality: DataQuality,
    pub disclosed_known_weight: DecimalValue,
    pub matched_known_weight: DecimalValue,
    pub matches: Vec<OverlapMatch>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlapReport {
    pub version: String,
    pub request: OverlapRequest,
    pub owner: String,
    pub account: String,
    pub catalog: String,
    pub direct_as_of_ms: i64,
    pub common_disclosure_ms: Option<i64>,
    pub available_disclosure_range: Option<DateRange>,
    pub status: OverlapStatus,
    pub issues: Vec<OverlapIssue>,
    pub funds: Vec<FundOverlap>,
    pub input_fingerprints: BTreeMap<String, String>,
    pub input_fingerprint: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlapValuationInput {
    /// Immutable portfolio-summary identity and full source fingerprint.
    pub source_id: String,
    pub source_fingerprint: String,
    /// One reporting currency already resolved by the authoritative portfolio summary.
    pub currency: String,
    /// Value of the exact direct-holdings basket declared by the selected snapshot.
    pub direct_basket_value: DecimalValue,
    /// Exact fund identity to value in the same reporting currency.
    pub fund_values: BTreeMap<String, DecimalValue>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExposureValueStatus {
    ComparableEstimate,
    LimitedEstimate,
    Unknown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExposureValueIssueKind {
    UnknownOverlapInputs,
    LimitedOverlapInputs,
    MissingDirectBasketWeight,
    MissingFundWeight,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExposureValueIssue {
    pub kind: ExposureValueIssueKind,
    pub instrument: Option<String>,
    pub fund: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundExposureValue {
    pub fund: String,
    pub value: Option<DecimalValue>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonalOverlapValueRow {
    pub instrument: String,
    /// Direct value is included once even when the instrument occurs in several funds.
    pub direct_value: Option<DecimalValue>,
    pub funds: Vec<FundExposureValue>,
    pub combined_value: Option<DecimalValue>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonalOverlapValueReport {
    pub version: String,
    pub overlap_input_fingerprint: String,
    pub currency: String,
    pub status: ExposureValueStatus,
    pub issues: Vec<ExposureValueIssue>,
    pub rows: Vec<PersonalOverlapValueRow>,
    pub input_fingerprint: String,
}
#[derive(Debug, thiserror::Error)]
pub enum OverlapError {
    #[error("重叠分析输入的身份、日期、来源、顺序或权重无效")]
    Invalid,
    #[error("重叠分析数值无法精确表示")]
    Numeric,
}
fn time(t: i64) -> bool {
    (0..=MAX_TIME).contains(&t)
}
fn positive(v: DecimalValue) -> bool {
    v.decimal() > rust_decimal::Decimal::ZERO
}
fn weight(v: Option<DecimalValue>) -> bool {
    v.is_none_or(|v| positive(v) && v.decimal() <= rust_decimal::Decimal::ONE)
}
fn zero() -> DecimalValue {
    DecimalValue::from_decimal(rust_decimal::Decimal::ZERO)
}
fn sum(mut values: impl Iterator<Item = DecimalValue>) -> Result<DecimalValue, OverlapError> {
    values.try_fold(zero(), |a, b| {
        a.checked_add_exact(b).map_err(|_| OverlapError::Numeric)
    })
}
fn valid_sum(
    values: impl Iterator<Item = Option<DecimalValue>>,
    complete: bool,
) -> Result<(), OverlapError> {
    let values: Vec<_> = values.collect();
    if !values.iter().copied().all(weight) {
        return Err(OverlapError::Invalid);
    }
    let total = sum(values.iter().filter_map(|v| *v))?;
    if total.decimal() > rust_decimal::Decimal::ONE
        || (complete
            && !values.is_empty()
            && values.iter().all(Option::is_some)
            && total.decimal() != rust_decimal::Decimal::ONE)
    {
        return Err(OverlapError::Invalid);
    }
    Ok(())
}
fn evidence(e: &SourceEvidence) -> bool {
    [&e.source, &e.record_key].iter().all(|s| {
        !s.is_empty() && s.len() <= 256 && s.trim() == *s && !s.chars().any(char::is_control)
    }) && e.fingerprint.len() == 64
        && e.fingerprint
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        && time(e.recorded_ms)
}
fn sorted_ids<'a>(ids: impl Iterator<Item = &'a String>) -> bool {
    let v: Vec<_> = ids.collect();
    v.iter().all(|id| valid_id(id)) && v.windows(2).all(|p| p[0] < p[1])
}
fn exists(book: &IdentitySnapshot, id: &str) -> bool {
    book.instruments
        .iter()
        .any(|i| i.id == id && i.catalog == book.catalog.id)
}
impl FundHoldingDisclosure {
    pub fn effective_fund_catalog(&self) -> &str {
        self.fund_catalog.as_deref().unwrap_or(&self.catalog)
    }

    pub fn validate(&self, book: &IdentitySnapshot) -> Result<(), OverlapError> {
        if !valid_id(&self.id)
            || !valid_id(&self.catalog)
            || self
                .fund_catalog
                .as_ref()
                .is_some_and(|catalog| !valid_id(catalog))
            || !valid_id(&self.fund)
            || self.catalog != book.catalog.id
            || (self.effective_fund_catalog() == self.catalog
                && !book.instruments.iter().any(|i| {
                    i.id == self.fund
                        && matches!(i.kind, InstrumentKind::FundUnit | InstrumentKind::Etf)
                }))
            || !time(self.as_of_ms)
            || !time(self.published_ms)
            || !evidence(&self.evidence)
            || self.as_of_ms > self.published_ms
            || self.published_ms > self.evidence.recorded_ms
            || !sorted_ids(self.components.iter().map(|c| &c.instrument))
            || self.components.iter().any(|c| {
                !exists(book, &c.instrument)
                    || c.instrument == self.fund
                    || c.nested_fund.as_ref().is_some_and(|nested| {
                        !valid_id(&nested.catalog)
                            || !valid_id(&nested.fund)
                            || !book.instruments.iter().any(|instrument| {
                                instrument.id == c.instrument
                                    && matches!(instrument.kind, InstrumentKind::FundUnit | InstrumentKind::Etf)
                            })
                    })
            })
            || (self.components.is_empty() && self.coverage != Coverage::Unknown)
        {
            return Err(OverlapError::Invalid);
        }
        valid_sum(
            self.components.iter().map(|c| c.nav_weight),
            self.coverage == Coverage::Complete,
        )
    }
}
impl DirectHoldingSnapshot {
    pub fn validate(&self, book: &IdentitySnapshot) -> Result<(), OverlapError> {
        if [&self.id, &self.owner, &self.account, &self.catalog]
            .iter()
            .any(|id| !valid_id(id))
            || self.catalog != book.catalog.id
            || !time(self.as_of_ms)
            || !evidence(&self.evidence)
            || self.as_of_ms > self.evidence.recorded_ms
            || !sorted_ids(self.positions.iter().map(|p| &p.instrument))
            || self.positions.iter().any(|p| {
                !exists(book, &p.instrument)
                    || (p.shares.is_none() && p.basket_weight.is_none())
                    || p.shares.is_some_and(|s| !positive(s))
            })
        {
            return Err(OverlapError::Invalid);
        }
        valid_sum(
            self.positions.iter().map(|p| p.basket_weight),
            self.coverage == Coverage::Complete,
        )
    }
}
impl OverlapRequest {
    pub fn effective_fund_catalog<'a>(&'a self, direct_catalog: &'a str) -> &'a str {
        self.fund_catalog.as_deref().unwrap_or(direct_catalog)
    }

    pub fn validate(&self) -> Result<(), OverlapError> {
        if !valid_id(&self.direct_snapshot_id)
            || self
                .fund_catalog
                .as_ref()
                .is_some_and(|catalog| !valid_id(catalog))
            || self.funds.is_empty()
            || !sorted_ids(self.funds.iter())
            || !time(self.known_at_ms)
        {
            return Err(OverlapError::Invalid);
        }
        Ok(())
    }
}
fn hash(v: &impl Serialize) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(v).expect("serializable overlap facts"))
    )
}
impl OverlapReport {
    fn issue(&mut self, kind: OverlapIssueKind, fund: Option<&str>) {
        self.issues.push(OverlapIssue {
            kind,
            fund: fund.map(str::to_owned),
        });
        let unknown = matches!(
            kind,
            OverlapIssueKind::MissingDisclosure
                | OverlapIssueKind::NoCommonDisclosureDate
                | OverlapIssueKind::UnknownInput
                | OverlapIssueKind::ConflictingDisclosures
                | OverlapIssueKind::ConflictingDirectHoldings
        );
        if unknown {
            self.status = OverlapStatus::Unknown;
        } else if self.status == OverlapStatus::Comparable {
            self.status = OverlapStatus::Limited;
        }
    }
}
trait IssueSink {fn issue(&mut self,kind:OverlapIssueKind,fund:Option<&str>);}
impl IssueSink for OverlapReport {fn issue(&mut self,kind:OverlapIssueKind,fund:Option<&str>){OverlapReport::issue(self,kind,fund)}}
impl IssueSink for Vec<OverlapIssue> {fn issue(&mut self,kind:OverlapIssueKind,fund:Option<&str>){self.push(OverlapIssue{kind,fund:fund.map(str::to_owned)})}}
fn is_fund_component(book: &IdentitySnapshot, component: &FundComponent) -> bool {
    book.instruments.iter().any(|instrument| {
        instrument.id == component.instrument
            && matches!(instrument.kind, InstrumentKind::FundUnit | InstrumentKind::Etf)
    })
}
fn combined_weight(
    parent: Option<DecimalValue>,
    child: Option<DecimalValue>,
) -> Result<Option<DecimalValue>, OverlapError> {
    match (parent, child) {
        (Some(parent), Some(child)) => Ok(Some(
            parent
                .checked_mul_lossless(child)
                .map_err(|_| OverlapError::Numeric)?,
        )),
        _ => Ok(None),
    }
}
#[allow(clippy::too_many_arguments)]
fn expand_nested_fund(
    component: &FundComponent,
    parent_weight: Option<DecimalValue>,
    book: &IdentitySnapshot,
    disclosures: &[FundHoldingDisclosure],
    request: &OverlapRequest,
    date: i64,
    root_fund: &str,
    depth: usize,
    path: &mut BTreeSet<(String, String)>,
    report: &mut impl IssueSink,
    disclosure_ids: &mut BTreeSet<String>,
    effective_weights: &mut BTreeMap<String, Vec<Option<DecimalValue>>>,
) -> Result<(), OverlapError> {
    let Some(nested) = &component.nested_fund else {
        report.issue(OverlapIssueKind::NestedFundComponent, Some(root_fund));
        return Ok(());
    };
    let identity = (nested.catalog.clone(), nested.fund.clone());
    if depth > MAX_NESTED_FUND_DEPTH || !path.insert(identity.clone()) {
        report.issue(OverlapIssueKind::NestedFundComponent, Some(root_fund));
        return Ok(());
    }
    let mut child_rows: Vec<_> = disclosures
        .iter()
        .filter(|d| {
            d.fund == nested.fund
                && d.effective_fund_catalog() == nested.catalog
                && d.as_of_ms == date
                && d.evidence.recorded_ms <= request.known_at_ms
        })
        .collect();
    child_rows.sort_by(|a, b| a.id.cmp(&b.id));
    let Some(child) = child_rows.first().copied() else {
        report.issue(OverlapIssueKind::NestedFundComponent, Some(root_fund));
        path.remove(&identity);
        return Ok(());
    };
    if child_rows.iter().any(|d| {
        (&d.components, d.coverage, d.quality)
            != (&child.components, child.coverage, child.quality)
    }) {
        report.issue(OverlapIssueKind::ConflictingDisclosures, Some(root_fund));
        path.remove(&identity);
        return Ok(());
    }
    disclosure_ids.extend(child_rows.iter().map(|d| d.id.clone()));
    if child.coverage != Coverage::Complete {
        report.issue(OverlapIssueKind::IncompleteComponents, Some(root_fund));
    }
    if child.quality == DataQuality::Estimated {
        report.issue(OverlapIssueKind::EstimatedInput, Some(root_fund));
    }
    if child.quality == DataQuality::Unknown || child.coverage == Coverage::Unknown {
        report.issue(OverlapIssueKind::UnknownInput, Some(root_fund));
        path.remove(&identity);
        return Ok(());
    }
    if child.components.iter().any(|c| c.nav_weight.is_none()) {
        report.issue(OverlapIssueKind::MissingComponentWeight, Some(root_fund));
    }
    for child_component in &child.components {
        let weight = combined_weight(parent_weight, child_component.nav_weight)?;
        effective_weights
            .entry(child_component.instrument.clone())
            .or_default()
            .push(weight);
        if is_fund_component(book, child_component) {
            expand_nested_fund(
                child_component,
                weight,
                book,
                disclosures,
                request,
                date,
                root_fund,
                depth + 1,
                path,
                report,
                disclosure_ids,
                effective_weights,
            )?;
        }
    }
    path.remove(&identity);
    Ok(())
}
pub fn analyze(
    request: &OverlapRequest,
    book: &IdentitySnapshot,
    disclosures: &[FundHoldingDisclosure],
    directs: &[DirectHoldingSnapshot],
) -> Result<OverlapReport, OverlapError> {
    request.validate()?;
    let mut inputs = BTreeMap::new();
    inputs.insert("request".into(), hash(request));
    inputs.insert("identity_catalog".into(), hash(book));
    for d in disclosures {
        d.validate(book)?;
        if inputs
            .insert(format!("disclosure:{}", d.id), hash(d))
            .is_some()
        {
            return Err(OverlapError::Invalid);
        }
    }
    for d in directs {
        d.validate(book)?;
        if inputs.insert(format!("direct:{}", d.id), hash(d)).is_some() {
            return Err(OverlapError::Invalid);
        }
    }
    let direct = directs
        .iter()
        .find(|d| d.id == request.direct_snapshot_id)
        .ok_or(OverlapError::Invalid)?;
    let fund_catalog = request.effective_fund_catalog(&direct.catalog);
    if direct.evidence.recorded_ms > request.known_at_ms
        || (fund_catalog == direct.catalog
            && request.funds.iter().any(|f| {
                !book.instruments.iter().any(|i| {
                    i.id == *f && matches!(i.kind, InstrumentKind::FundUnit | InstrumentKind::Etf)
                })
            }))
    {
        return Err(OverlapError::Invalid);
    }
    let mut report = OverlapReport {
        version: OVERLAP_VERSION.into(),
        request: request.clone(),
        owner: direct.owner.clone(),
        account: direct.account.clone(),
        catalog: direct.catalog.clone(),
        direct_as_of_ms: direct.as_of_ms,
        common_disclosure_ms: None,
        available_disclosure_range: None,
        status: OverlapStatus::Comparable,
        issues: vec![],
        funds: vec![],
        input_fingerprint: hash(&(OVERLAP_VERSION, &inputs)),
        input_fingerprints: inputs,
    };
    if direct.coverage != Coverage::Complete {
        report.issue(OverlapIssueKind::IncompleteDirectHoldings, None);
    }
    if direct.quality == DataQuality::Estimated {
        report.issue(OverlapIssueKind::EstimatedInput, None);
    }
    if direct.quality == DataQuality::Unknown || direct.coverage == Coverage::Unknown {
        report.issue(OverlapIssueKind::UnknownInput, None);
    }
    if directs.iter().any(|d| {
        d.owner == direct.owner
            && d.account == direct.account
            && d.catalog == direct.catalog
            && d.as_of_ms == direct.as_of_ms
            && d.evidence.recorded_ms <= request.known_at_ms
            && (&d.positions, d.coverage, d.quality)
                != (&direct.positions, direct.coverage, direct.quality)
    }) {
        report.issue(OverlapIssueKind::ConflictingDirectHoldings, None);
    }
    let eligible: Vec<_> = disclosures
        .iter()
        .filter(|d| {
            request.funds.contains(&d.fund)
                && d.effective_fund_catalog() == fund_catalog
                && d.as_of_ms <= direct.as_of_ms
                && d.evidence.recorded_ms <= request.known_at_ms
        })
        .collect();
    let dates: BTreeSet<_> = eligible.iter().map(|d| d.as_of_ms).collect();
    report.available_disclosure_range = dates.first().zip(dates.last()).map(|(a, b)| DateRange {
        earliest_ms: *a,
        latest_ms: *b,
    });
    let mut common: Option<BTreeSet<i64>> = None;
    for fund in &request.funds {
        let dates: BTreeSet<_> = eligible
            .iter()
            .filter(|d| d.fund == *fund)
            .map(|d| d.as_of_ms)
            .collect();
        if dates.is_empty() {
            report.issue(OverlapIssueKind::MissingDisclosure, Some(fund));
        }
        common = Some(match common {
            None => dates,
            Some(current) => current.intersection(&dates).copied().collect(),
        });
    }
    let Some(date) = common.and_then(|v| v.last().copied()) else {
        report.issue(OverlapIssueKind::NoCommonDisclosureDate, None);
        return Ok(report);
    };
    report.common_disclosure_ms = Some(date);
    if date != direct.as_of_ms {
        report.issue(OverlapIssueKind::DirectDateMismatch, None);
    }
    // Unknown or conflicting direct facts cannot support any calculated intersection.
    if report.issues.iter().any(|i| {
        i.fund.is_none()
            && matches!(
                i.kind,
                OverlapIssueKind::UnknownInput | OverlapIssueKind::ConflictingDirectHoldings
            )
    }) {
        return Ok(report);
    }
    for fund in &request.funds {
        let mut rows: Vec<_> = eligible
            .iter()
            .copied()
            .filter(|d| d.fund == *fund && d.as_of_ms == date)
            .collect();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        let first = rows[0];
        if rows.iter().any(|d| {
            (&d.components, d.coverage, d.quality)
                != (&first.components, first.coverage, first.quality)
        }) {
            report.issue(OverlapIssueKind::ConflictingDisclosures, Some(fund));
            continue;
        }
        if first.coverage != Coverage::Complete {
            report.issue(OverlapIssueKind::IncompleteComponents, Some(fund));
        }
        if first.quality == DataQuality::Estimated {
            report.issue(OverlapIssueKind::EstimatedInput, Some(fund));
        }
        if first.quality == DataQuality::Unknown || first.coverage == Coverage::Unknown {
            report.issue(OverlapIssueKind::UnknownInput, Some(fund));
            continue;
        }
        if first.components.iter().any(|c| c.nav_weight.is_none()) {
            report.issue(OverlapIssueKind::MissingComponentWeight, Some(fund));
        }
        let mut disclosure_ids: BTreeSet<_> = rows.iter().map(|d| d.id.clone()).collect();
        // Keep every level's components as their own exact security intersections.
        // Mapped children additionally contribute their frozen underlying weights.
        let mut effective_weights: BTreeMap<String, Vec<Option<DecimalValue>>> = BTreeMap::new();
        for component in &first.components {
            effective_weights
                .entry(component.instrument.clone())
                .or_default()
                .push(component.nav_weight);
            if is_fund_component(book, component) {
                let mut path = BTreeSet::from([(first.effective_fund_catalog().to_owned(), first.fund.clone())]);
                expand_nested_fund(
                    component,
                    component.nav_weight,
                    book,
                    disclosures,
                    request,
                    date,
                    fund,
                    1,
                    &mut path,
                    &mut report,
                    &mut disclosure_ids,
                    &mut effective_weights,
                )?;
            }
        }
        let matches: Vec<_> = effective_weights
            .into_iter()
            .filter(|(instrument, _)| direct.positions.iter().any(|p| p.instrument == *instrument))
            .map(|(instrument, weights)| {
                let position = direct
                    .positions
                    .iter()
                    .find(|p| p.instrument == instrument)
                    .expect("filtered direct position");
                let fund_nav_weight = if weights.iter().any(Option::is_none) {
                    None
                } else {
                    Some(sum(weights.into_iter().flatten())?)
                };
                Ok(OverlapMatch {
                    instrument,
                    fund_nav_weight,
                    direct_shares: position.shares,
                    direct_basket_weight: position.basket_weight,
                })
            })
            .collect::<Result<_, OverlapError>>()?;
        report.funds.push(FundOverlap {
            fund: fund.clone(),
            disclosure_ids: disclosure_ids.into_iter().collect(),
            as_of_ms: date,
            coverage: first.coverage,
            quality: first.quality,
            disclosed_known_weight: sum(first.components.iter().filter_map(|c| c.nav_weight))?,
            matched_known_weight: sum(matches.iter().filter_map(|m| m.fund_nav_weight))?,
            matches,
        });
    }
    Ok(report)
}

/// Values only the exact instrument intersections already proven by [`analyze`].
/// Currency conversion, fund valuation and direct basket valuation remain owned by
/// the portfolio summary; this function never reads prices or writes financial facts.
pub fn value_personal_overlap(
    overlap: &OverlapReport,
    valuation: &OverlapValuationInput,
) -> Result<PersonalOverlapValueReport, OverlapError> {
    let expected_funds: BTreeSet<_> = overlap.request.funds.iter().cloned().collect();
    let supplied_funds: BTreeSet<_> = valuation.fund_values.keys().cloned().collect();
    if overlap.version != OVERLAP_VERSION
        || overlap.input_fingerprint.len() != 64
        || !valid_id(&valuation.source_id)
        || valuation.source_fingerprint.len() != 64
        || !valuation
            .source_fingerprint
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        || valuation.currency.len() != 3
        || !valuation
            .currency
            .bytes()
            .all(|byte| byte.is_ascii_uppercase())
        || valuation.direct_basket_value.decimal().is_sign_negative()
        || valuation
            .fund_values
            .values()
            .any(|value| value.decimal().is_sign_negative())
        || expected_funds != supplied_funds
    {
        return Err(OverlapError::Invalid);
    }

    let input_fingerprint = hash(&(
        PERSONAL_OVERLAP_VALUE_VERSION,
        &overlap.input_fingerprint,
        valuation,
    ));
    let mut result = PersonalOverlapValueReport {
        version: PERSONAL_OVERLAP_VALUE_VERSION.into(),
        overlap_input_fingerprint: overlap.input_fingerprint.clone(),
        currency: valuation.currency.clone(),
        status: match overlap.status {
            OverlapStatus::Comparable => ExposureValueStatus::ComparableEstimate,
            OverlapStatus::Limited => ExposureValueStatus::LimitedEstimate,
            OverlapStatus::Unknown => ExposureValueStatus::Unknown,
        },
        issues: vec![],
        rows: vec![],
        input_fingerprint,
    };
    match overlap.status {
        OverlapStatus::Unknown => {
            result.issues.push(ExposureValueIssue {
                kind: ExposureValueIssueKind::UnknownOverlapInputs,
                instrument: None,
                fund: None,
            });
            return Ok(result);
        }
        OverlapStatus::Limited => result.issues.push(ExposureValueIssue {
            kind: ExposureValueIssueKind::LimitedOverlapInputs,
            instrument: None,
            fund: None,
        }),
        OverlapStatus::Comparable => {}
    }

    #[derive(Default)]
    struct PendingRow {
        direct_weight: Option<DecimalValue>,
        funds: BTreeMap<String, Option<DecimalValue>>,
    }
    let mut pending: BTreeMap<String, PendingRow> = BTreeMap::new();
    for fund in &overlap.funds {
        let fund_value = *valuation
            .fund_values
            .get(&fund.fund)
            .ok_or(OverlapError::Invalid)?;
        for matched in &fund.matches {
            let row = pending.entry(matched.instrument.clone()).or_default();
            match (row.direct_weight, matched.direct_basket_weight) {
                (Some(current), Some(next)) if current != next => {
                    return Err(OverlapError::Invalid);
                }
                (None, weight) => row.direct_weight = weight,
                _ => {}
            }
            let value = matched
                .fund_nav_weight
                .map(|weight| fund_value.checked_mul_lossless(weight))
                .transpose()
                .map_err(|_| OverlapError::Numeric)?;
            if row.funds.insert(fund.fund.clone(), value).is_some() {
                return Err(OverlapError::Invalid);
            }
        }
    }
    for (instrument, pending) in pending {
        let direct_value = pending
            .direct_weight
            .map(|weight| valuation.direct_basket_value.checked_mul_lossless(weight))
            .transpose()
            .map_err(|_| OverlapError::Numeric)?;
        if direct_value.is_none() {
            result.status = ExposureValueStatus::Unknown;
            result.issues.push(ExposureValueIssue {
                kind: ExposureValueIssueKind::MissingDirectBasketWeight,
                instrument: Some(instrument.clone()),
                fund: None,
            });
        }
        let mut values = direct_value.into_iter().collect::<Vec<_>>();
        let mut funds = vec![];
        for (fund, value) in pending.funds {
            if let Some(value) = value {
                values.push(value);
            } else {
                result.status = ExposureValueStatus::Unknown;
                result.issues.push(ExposureValueIssue {
                    kind: ExposureValueIssueKind::MissingFundWeight,
                    instrument: Some(instrument.clone()),
                    fund: Some(fund.clone()),
                });
            }
            funds.push(FundExposureValue { fund, value });
        }
        let combined_value = if direct_value.is_some()
            && funds.iter().all(|fund| fund.value.is_some())
        {
            Some(sum(values.into_iter())?)
        } else {
            None
        };
        result.rows.push(PersonalOverlapValueRow {
            instrument,
            direct_value,
            funds,
            combined_value,
        });
    }
    Ok(result)
}

/// Read-only expansion for allocation, independent of a direct-holdings snapshot.
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct DisclosureExpansion {pub components:Vec<ExpandedComponent>,pub disclosure_ids:Vec<String>,pub issues:Vec<OverlapIssue>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ExpandedComponent {pub instrument:String,pub weight:Option<DecimalValue>}
pub fn expand_disclosure(root:&FundHoldingDisclosure,book:&IdentitySnapshot,disclosures:&[FundHoldingDisclosure],known:i64)->Result<DisclosureExpansion,OverlapError>{
 root.validate(book)?;
 if disclosures.len()>2000 || root.evidence.recorded_ms>known{return Err(OverlapError::Invalid)}
 let mut ids=BTreeSet::new();
 for d in disclosures {d.validate(book)?;if !ids.insert(d.id.clone()){return Err(OverlapError::Invalid)}}
 let mut out=DisclosureExpansion{components:vec![],disclosure_ids:vec![],issues:vec![]};
 if disclosures.iter().any(|d|d.effective_fund_catalog()==root.effective_fund_catalog()&&d.fund==root.fund&&d.as_of_ms==root.as_of_ms&&d.evidence.recorded_ms<=known&&(&d.components,d.coverage,d.quality)!=(&root.components,root.coverage,root.quality)) {out.issues.issue(OverlapIssueKind::ConflictingDisclosures,Some(&root.fund));return Ok(out)}
 if root.coverage!=Coverage::Complete {out.issues.issue(OverlapIssueKind::IncompleteComponents,Some(&root.fund));}
 if root.quality==DataQuality::Estimated {out.issues.issue(OverlapIssueKind::EstimatedInput,Some(&root.fund));}
 if root.quality==DataQuality::Unknown||root.coverage==Coverage::Unknown {out.issues.issue(OverlapIssueKind::UnknownInput,Some(&root.fund));return Ok(out)}
 let request=OverlapRequest{direct_snapshot_id:root.id.clone(),fund_catalog:Some(root.effective_fund_catalog().into()),funds:vec![root.fund.clone()],known_at_ms:known};
 let mut used=BTreeSet::from([root.id.clone()]);let mut weights:BTreeMap<String,Vec<Option<DecimalValue>>>=BTreeMap::new();
 for c in &root.components {
  if c.nav_weight.is_none(){out.issues.issue(OverlapIssueKind::MissingComponentWeight,Some(&root.fund));}
  weights.entry(c.instrument.clone()).or_default().push(c.nav_weight);
  if is_fund_component(book,c){let mut path=BTreeSet::from([(root.effective_fund_catalog().into(),root.fund.clone())]);expand_nested_fund(c,c.nav_weight,book,disclosures,&request,root.as_of_ms,&root.fund,1,&mut path,&mut out.issues,&mut used,&mut weights)?;}
 }
 for (instrument,weights) in weights {
  // Fund wrappers remain in first-level holdings; only leaves enter the
  // underlying view, so parent and child values cannot be summed twice.
  if book.instruments.iter().any(|i|i.id==instrument&&matches!(i.kind,InstrumentKind::FundUnit|InstrumentKind::Etf)){continue}
  let weight=if weights.iter().any(Option::is_none){None}else{Some(DecimalValue::checked_sum_exact(&weights.into_iter().flatten().collect::<Vec<_>>()).map_err(|_|OverlapError::Numeric)?)};
  out.components.push(ExpandedComponent{instrument,weight});
 }
 out.disclosure_ids=used.into_iter().collect();Ok(out)
}
