//! Minimal confirmed cash facts. No trade, balance or return calculation.
use crate::decimal::DecimalValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const EVENT_DATA_VERSION: u32 = 1;
pub const REPLAY_VERSION: &str = "cash-facts-v1";

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EventError {
    #[error("事件字段不完整或格式无效")]
    Invalid,
    #[error("来源、事件或自然键重复")]
    Duplicate,
    #[error("修订或冲正目标不是本账户当前有效版本")]
    InvalidTarget,
    #[error("业务时间或排序依据存在歧义")]
    AmbiguousOrder,
    #[error("事件日志与记录序列不一致")]
    Corrupt,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountContext {
    pub owner: String,
    pub account: String,
    pub currency: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub source: String,
    pub natural_key: String,
    pub version: String,
    pub raw: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashFact {
    pub amount: DecimalValue,
    pub currency: String,
    #[serde(with = "crate::integer_text")]
    pub effective_ms: i64,
    pub order: u32,
    /// A common, explicitly confirmed ordering basis. Source-local sequences
    /// from unrelated sources must use different domains until reconciled.
    pub order_domain: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum Action {
    Record {
        fact: CashFact,
    },
    Revise {
        target: String,
        fact: CashFact,
        reason: String,
    },
    Reverse {
        target: String,
        reason: String,
    },
}
impl Action {
    pub fn fact(&self) -> Option<&CashFact> {
        match self {
            Self::Record { fact } | Self::Revise { fact, .. } => Some(fact),
            Self::Reverse { .. } => None,
        }
    }
    pub fn target(&self) -> Option<&str> {
        match self {
            Self::Record { .. } => None,
            Self::Revise { target, .. } | Self::Reverse { target, .. } => Some(target),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewEvent {
    pub id: String,
    pub evidence: Evidence,
    pub action: Action,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub context: AccountContext,
    pub id: String,
    pub events: Vec<NewEvent>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedEvent {
    pub data_version: u32,
    pub event: NewEvent,
    pub root: String,
    pub root_source: String,
    pub root_key: String,
    pub revision: u32,
    #[serde(with = "crate::integer_text")]
    pub seq: i64,
    #[serde(with = "crate::integer_text")]
    pub recorded_ms: i64,
}
pub use crate::identity::valid_id;
fn label(s: &str) -> bool {
    !s.is_empty() && s.len() <= 256 && s.trim() == s && !s.chars().any(char::is_control)
}
fn time(t: i64) -> bool {
    (0..=253_402_300_799_999).contains(&t)
}
impl AccountContext {
    pub fn validate(&self) -> Result<(), EventError> {
        if !valid_id(&self.owner)
            || !valid_id(&self.account)
            || !(3..=12).contains(&self.currency.len())
            || !self
                .currency
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return Err(EventError::Invalid);
        }
        Ok(())
    }
}
impl Command {
    pub fn validate(&self) -> Result<(), EventError> {
        self.context.validate()?;
        if !valid_id(&self.id) || self.events.is_empty() || self.events.len() > 100 {
            return Err(EventError::Invalid);
        }
        for e in &self.events {
            e.validate(&self.context)?;
        }
        Ok(())
    }
}
impl NewEvent {
    fn validate(&self, c: &AccountContext) -> Result<(), EventError> {
        self.evidence.validate()?;
        if !valid_id(&self.id) {
            return Err(EventError::Invalid);
        }
        if let Some(f) = self.action.fact()
            && (f.currency != c.currency
                || !time(f.effective_ms)
                || f.order == 0
                || !label(&f.order_domain))
        {
            return Err(EventError::Invalid);
        }
        match &self.action {
            Action::Revise { target, reason, .. } | Action::Reverse { target, reason }
                if !valid_id(target) || !label(reason) =>
            {
                Err(EventError::Invalid)
            }
            _ => Ok(()),
        }
    }
}
impl Evidence {
    pub fn validate(&self) -> Result<(), EventError> {
        if !label(&self.source)
            || !label(&self.natural_key)
            || !label(&self.version)
            || self.raw.is_empty()
            || self.raw.len() > 1024 * 1024
        {
            return Err(EventError::Invalid);
        }
        Ok(())
    }
}
#[derive(Clone, Debug)]
pub struct Journal {
    context: AccountContext,
    records: Vec<RecordedEvent>,
}
impl Journal {
    pub fn new(context: AccountContext) -> Result<Self, EventError> {
        context.validate()?;
        Ok(Self {
            context,
            records: vec![],
        })
    }
    pub fn records(&self) -> &[RecordedEvent] {
        &self.records
    }
    pub fn context(&self) -> &AccountContext {
        &self.context
    }
    pub fn from_records(
        context: AccountContext,
        records: Vec<RecordedEvent>,
    ) -> Result<Self, EventError> {
        let mut journal = Self::new(context)?;
        for record in records {
            let expected = journal.push(record.event.clone(), record.seq, record.recorded_ms)?;
            if expected != record {
                return Err(EventError::Corrupt);
            }
        }
        Ok(journal)
    }
    /// Knowledge order is committed sequence, never wall-clock order.
    pub fn heads_at(&self, seq: i64) -> BTreeMap<&str, &RecordedEvent> {
        let mut heads = BTreeMap::new();
        for r in self.records.iter().take_while(|r| r.seq <= seq) {
            heads.insert(r.root.as_str(), r);
        }
        heads
    }
    pub fn active_at(&self, seq: i64) -> Result<Vec<&RecordedEvent>, EventError> {
        if seq < 0 {
            return Err(EventError::Invalid);
        }
        let mut rows: Vec<_> = self
            .heads_at(seq)
            .into_values()
            .filter(|r| r.event.action.fact().is_some())
            .collect();
        rows.sort_by_key(|r| {
            let f = r.event.action.fact().expect("filtered");
            (f.effective_ms, f.order)
        });
        Ok(rows)
    }
    pub fn push(
        &mut self,
        event: NewEvent,
        seq: i64,
        recorded_ms: i64,
    ) -> Result<RecordedEvent, EventError> {
        event.validate(&self.context)?;
        if !time(recorded_ms) || seq <= 0 || self.records.last().is_some_and(|r| r.seq >= seq) {
            return Err(EventError::Corrupt);
        }
        if self.records.iter().any(|r| {
            r.event.id == event.id
                || (r.event.evidence.source == event.evidence.source
                    && r.event.evidence.natural_key == event.evidence.natural_key
                    && r.event.evidence.version == event.evidence.version)
        }) {
            return Err(EventError::Duplicate);
        }
        let heads = self.heads_at(i64::MAX);
        let (root, root_source, root_key, revision) = if let Some(target) = event.action.target() {
            let parent = heads
                .values()
                .find(|r| r.event.id == target && r.event.action.fact().is_some())
                .ok_or(EventError::InvalidTarget)?;
            (
                parent.root.clone(),
                parent.root_source.clone(),
                parent.root_key.clone(),
                parent.revision.checked_add(1).ok_or(EventError::Corrupt)?,
            )
        } else {
            if heads.values().any(|r| {
                r.root_source == event.evidence.source && r.root_key == event.evidence.natural_key
            }) {
                return Err(EventError::Duplicate);
            }
            (
                event.id.clone(),
                event.evidence.source.clone(),
                event.evidence.natural_key.clone(),
                1,
            )
        };
        if let Some(f) = event.action.fact() {
            for h in heads.values().filter(|h| h.root != root) {
                if let Some(existing) = h.event.action.fact()
                    && existing.effective_ms == f.effective_ms
                    && (existing.order_domain != f.order_domain || existing.order == f.order)
                {
                    return Err(EventError::AmbiguousOrder);
                }
            }
        }
        let record = RecordedEvent {
            data_version: EVENT_DATA_VERSION,
            event,
            root,
            root_source,
            root_key,
            revision,
            seq,
            recorded_ms,
        };
        self.records.push(record.clone());
        Ok(record)
    }
}
