//! Local evidence-backed identities, never a global security master or account identity.
use crate::identity::valid_id;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum IdentityError {
    #[error("证券身份字段无效")]
    Invalid,
    #[error("本地目录或引用对象不匹配")]
    Reference,
    #[error("身份、来源或候选重复且内容不一致")]
    Conflict,
    #[error("证券身份版本已变化")]
    Revision,
    #[error("代码有效区间冲突，不能自动选择证券")]
    AmbiguousSymbol,
    #[error("候选需要明确人工决定，不能自动确认或合并")]
    Review,
}
fn label(s: &str, max: usize) -> bool {
    !s.is_empty() && s.len() <= max && s.trim() == s && !s.chars().any(char::is_control)
}
fn time(t: i64) -> bool {
    (0..=253_402_300_799_999).contains(&t)
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalCatalog {
    pub id: String,
    pub label: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityEvidence {
    pub catalog: String,
    pub id: String,
    pub source: String,
    pub record_key: String,
    pub source_version: String,
    pub raw: Vec<u8>,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstrumentKind {
    Stock,
    Etf,
    FundUnit,
    Bond,
    DepositaryReceipt,
    Cash,
    Other,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instrument {
    pub catalog: String,
    pub id: String,
    pub kind: InstrumentKind,
    pub name: String,
    pub evidence: String,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SymbolPeriod {
    pub symbol: String,
    #[serde(with = "crate::integer_text")]
    pub from_ms: i64,
    #[serde(with = "optional_time")]
    pub to_ms: Option<i64>,
}
impl SymbolPeriod {
    fn contains(&self, t: i64) -> bool {
        self.from_ms <= t && self.to_ms.is_none_or(|end| t < end)
    }
    fn overlaps(&self, other: &Self) -> bool {
        self.from_ms < other.to_ms.unwrap_or(i64::MAX)
            && other.from_ms < self.to_ms.unwrap_or(i64::MAX)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListingVersion {
    pub catalog: String,
    pub id: String,
    pub instrument: String,
    pub venue: String,
    pub currency: String,
    pub timezone: String,
    pub revision: u32,
    pub periods: Vec<SymbolPeriod>,
    pub evidence: String,
    pub reason: String,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    SameIssuer,
    DepositaryUnderlying,
    FundShareClass,
    EquivalentInstrument,
}
impl Relation {
    fn symmetric(self) -> bool {
        self != Self::DepositaryUnderlying
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Unknown,
    Low,
    Medium,
    High,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MappingState {
    Pending,
    Confirmed,
    Rejected,
    Revoked,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualDecision {
    pub reviewer: String,
    pub reason: String,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MappingProposal {
    pub catalog: String,
    pub id: String,
    pub left: String,
    pub right: String,
    pub relation: Relation,
    pub evidence: String,
    pub confidence: Confidence,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MappingVersion {
    pub proposal: MappingProposal,
    pub revision: u32,
    pub state: MappingState,
    pub decision: Option<ManualDecision>,
}
impl MappingVersion {
    pub fn propose(proposal: MappingProposal) -> Result<Self, IdentityError> {
        if !valid_id(&proposal.id)
            || !valid_id(&proposal.catalog)
            || !valid_id(&proposal.left)
            || !valid_id(&proposal.right)
            || proposal.left == proposal.right
            || !valid_id(&proposal.evidence)
            || !time(proposal.recorded_ms)
        {
            return Err(IdentityError::Invalid);
        }
        Ok(Self {
            proposal,
            revision: 1,
            state: MappingState::Pending,
            decision: None,
        })
    }
    pub fn review(
        &self,
        expected: u32,
        state: MappingState,
        decision: ManualDecision,
    ) -> Result<Self, IdentityError> {
        if !valid_id(&decision.reviewer)
            || !label(&decision.reason, 1000)
            || !time(decision.recorded_ms)
        {
            return Err(IdentityError::Review);
        }
        if expected.checked_add(1) == Some(self.revision)
            && self.state == state
            && self.decision.as_ref() == Some(&decision)
        {
            return Ok(self.clone());
        }
        if self.revision != expected {
            return Err(IdentityError::Revision);
        }
        if !matches!(
            (self.state, state),
            (
                MappingState::Pending,
                MappingState::Confirmed | MappingState::Rejected
            ) | (MappingState::Confirmed, MappingState::Revoked)
        ) {
            return Err(IdentityError::Review);
        }
        Ok(Self {
            proposal: self.proposal.clone(),
            revision: self
                .revision
                .checked_add(1)
                .ok_or(IdentityError::Revision)?,
            state,
            decision: Some(decision),
        })
    }
    pub fn normalized_pair(&self) -> (&str, &str) {
        let p = &self.proposal;
        if p.relation.symmetric() && p.left > p.right {
            (&p.right, &p.left)
        } else {
            (&p.left, &p.right)
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IdentitySnapshot {
    pub catalog: LocalCatalog,
    pub evidence: Vec<IdentityEvidence>,
    pub instruments: Vec<Instrument>,
    pub listing_versions: Vec<ListingVersion>,
    pub mapping_versions: Vec<MappingVersion>,
}
pub struct IdentityBook {
    catalog: LocalCatalog,
    evidence: BTreeMap<String, IdentityEvidence>,
    instruments: BTreeMap<String, Instrument>,
    listings: BTreeMap<String, ListingVersion>,
    listing_history: BTreeMap<(String, u32), ListingVersion>,
    listing_order: Vec<(String, u32)>,
    mappings: BTreeMap<String, MappingVersion>,
    mapping_history: BTreeMap<(String, u32), MappingVersion>,
}
impl IdentityBook {
    pub fn new(catalog: LocalCatalog) -> Result<Self, IdentityError> {
        if !valid_id(&catalog.id) || !label(&catalog.label, 256) {
            return Err(IdentityError::Invalid);
        }
        Ok(Self {
            catalog,
            evidence: BTreeMap::new(),
            instruments: BTreeMap::new(),
            listings: BTreeMap::new(),
            listing_history: BTreeMap::new(),
            listing_order: vec![],
            mappings: BTreeMap::new(),
            mapping_history: BTreeMap::new(),
        })
    }
    fn scope(&self, catalog: &str, id: &str) -> Result<(), IdentityError> {
        if catalog != self.catalog.id || !valid_id(id) {
            Err(IdentityError::Reference)
        } else {
            Ok(())
        }
    }
    fn source(&self, id: &str) -> Result<(), IdentityError> {
        if self.evidence.contains_key(id) {
            Ok(())
        } else {
            Err(IdentityError::Reference)
        }
    }
    pub fn add_evidence(&mut self, e: IdentityEvidence) -> Result<bool, IdentityError> {
        self.scope(&e.catalog, &e.id)?;
        if !label(&e.source, 256)
            || !label(&e.record_key, 256)
            || !label(&e.source_version, 128)
            || e.raw.is_empty()
            || e.raw.len() > 1024 * 1024
            || !time(e.recorded_ms)
        {
            return Err(IdentityError::Invalid);
        }
        if let Some(old) = self.evidence.get(&e.id) {
            return if old == &e {
                Ok(false)
            } else {
                Err(IdentityError::Conflict)
            };
        }
        if self.evidence.values().any(|old| {
            old.source == e.source
                && old.record_key == e.record_key
                && old.source_version == e.source_version
        }) {
            return Err(IdentityError::Conflict);
        }
        self.evidence.insert(e.id.clone(), e);
        Ok(true)
    }
    pub fn add_instrument(&mut self, i: Instrument) -> Result<bool, IdentityError> {
        self.scope(&i.catalog, &i.id)?;
        self.source(&i.evidence)?;
        if !label(&i.name, 256) || !time(i.recorded_ms) {
            return Err(IdentityError::Invalid);
        }
        if let Some(old) = self.instruments.get(&i.id) {
            return if old == &i {
                Ok(false)
            } else {
                Err(IdentityError::Conflict)
            };
        }
        self.instruments.insert(i.id.clone(), i);
        Ok(true)
    }
    pub fn put_listing(&mut self, l: ListingVersion) -> Result<bool, IdentityError> {
        self.scope(&l.catalog, &l.id)?;
        self.source(&l.evidence)?;
        if !self.instruments.contains_key(&l.instrument) {
            return Err(IdentityError::Reference);
        }
        if l.venue.len() != 4
            || !l
                .venue
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            || !crate::accounts::valid_currency_code(&l.currency)
            || !label(&l.timezone, 128)
            || !label(&l.reason, 1000)
            || !time(l.recorded_ms)
            || l.periods.is_empty()
            || l.periods.len() > 128
        {
            return Err(IdentityError::Invalid);
        }
        for (index, p) in l.periods.iter().enumerate() {
            if !label(&p.symbol, 64)
                || !p.symbol.is_ascii()
                || !time(p.from_ms)
                || p.to_ms.is_some_and(|end| !time(end) || end <= p.from_ms)
            {
                return Err(IdentityError::Invalid);
            }
            if index > 0
                && (l.periods[index - 1].to_ms.is_none()
                    || l.periods[index - 1]
                        .to_ms
                        .is_some_and(|end| end > p.from_ms))
            {
                return Err(IdentityError::AmbiguousSymbol);
            }
        }
        if let Some(old) = self.listing_history.get(&(l.id.clone(), l.revision)) {
            return if old == &l {
                Ok(false)
            } else {
                Err(IdentityError::Conflict)
            };
        }
        if let Some(old) = self.listings.get(&l.id) {
            if old.revision.checked_add(1) != Some(l.revision) {
                return Err(IdentityError::Revision);
            }
            if old.instrument != l.instrument
                || old.venue != l.venue
                || old.currency != l.currency
                || old.timezone != l.timezone
            {
                return Err(IdentityError::Reference);
            }
        } else if l.revision != 1 {
            return Err(IdentityError::Revision);
        }
        for old in self
            .listings
            .values()
            .filter(|old| old.id != l.id && old.venue == l.venue && old.currency == l.currency)
        {
            if old.periods.iter().any(|a| {
                l.periods
                    .iter()
                    .any(|b| a.symbol == b.symbol && a.overlaps(b))
            }) {
                return Err(IdentityError::AmbiguousSymbol);
            }
        }
        self.listing_order.push((l.id.clone(), l.revision));
        self.listing_history
            .insert((l.id.clone(), l.revision), l.clone());
        self.listings.insert(l.id.clone(), l);
        Ok(true)
    }
    pub fn put_mapping(&mut self, m: MappingVersion) -> Result<bool, IdentityError> {
        let p = &m.proposal;
        self.scope(&p.catalog, &p.id)?;
        self.source(&p.evidence)?;
        let left = self
            .instruments
            .get(&p.left)
            .ok_or(IdentityError::Reference)?;
        let right = self
            .instruments
            .get(&p.right)
            .ok_or(IdentityError::Reference)?;
        if (p.relation == Relation::DepositaryUnderlying
            && left.kind != InstrumentKind::DepositaryReceipt)
            || (p.relation == Relation::FundShareClass
                && (left.kind != InstrumentKind::FundUnit
                    || right.kind != InstrumentKind::FundUnit))
        {
            return Err(IdentityError::Reference);
        }
        if let Some(old) = self.mapping_history.get(&(p.id.clone(), m.revision)) {
            return if old == &m {
                Ok(false)
            } else {
                Err(IdentityError::Conflict)
            };
        }
        if let Some(old) = self.mappings.get(&p.id) {
            let expected = old.review(
                old.revision,
                m.state,
                m.decision.clone().ok_or(IdentityError::Review)?,
            )?;
            if expected != m {
                return Err(IdentityError::Review);
            }
        } else {
            if MappingVersion::propose(p.clone())? != m {
                return Err(IdentityError::Review);
            }
            if self.mappings.values().any(|old| {
                old.proposal.relation == p.relation
                    && old.proposal.evidence == p.evidence
                    && old.normalized_pair() == m.normalized_pair()
            }) {
                return Err(IdentityError::Conflict);
            }
        }
        self.mapping_history
            .insert((p.id.clone(), m.revision), m.clone());
        self.mappings.insert(p.id.clone(), m);
        Ok(true)
    }
    pub fn mapping(&self, id: &str) -> Option<&MappingVersion> {
        self.mappings.get(id)
    }
    pub fn listing_version(&self, id: &str, revision: u32) -> Option<&ListingVersion> {
        self.listing_history.get(&(id.into(), revision))
    }
    pub fn current_listings(&self) -> impl Iterator<Item = &ListingVersion> {
        self.listings.values()
    }
    pub fn resolve_listing(
        &self,
        venue: &str,
        currency: &str,
        symbol: &str,
        at: i64,
    ) -> Result<Option<&ListingVersion>, IdentityError> {
        if !time(at) {
            return Err(IdentityError::Invalid);
        }
        let mut found = self.listings.values().filter(|l| {
            l.venue == venue
                && l.currency == currency
                && l.periods
                    .iter()
                    .any(|p| p.symbol == symbol && p.contains(at))
        });
        let value = found.next();
        if found.next().is_some() {
            return Err(IdentityError::AmbiguousSymbol);
        }
        Ok(value)
    }
    pub fn snapshot(&self) -> IdentitySnapshot {
        IdentitySnapshot {
            catalog: self.catalog.clone(),
            evidence: self.evidence.values().cloned().collect(),
            instruments: self.instruments.values().cloned().collect(),
            listing_versions: self
                .listing_order
                .iter()
                .map(|key| self.listing_history[key].clone())
                .collect(),
            mapping_versions: self.mapping_history.values().cloned().collect(),
        }
    }
}
mod optional_time {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(v: &Option<i64>, s: S) -> Result<S::Ok, S::Error> {
        v.map(|n| n.to_string()).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i64>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| s.parse().map_err(serde::de::Error::custom))
            .transpose()
    }
}
