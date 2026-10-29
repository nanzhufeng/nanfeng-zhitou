//! Human-authored market leads. A lead is neither verified research evidence nor a Thesis.
use crate::{identity::valid_id, trade_executions::MAX_TIME_MS};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub id: String,
    pub title: String,
    pub source_url: String,
    pub published_ms: Option<i64>,
    pub observed_ms: i64,
    pub viewpoint: String,
    pub confidence_pct: Option<u8>,
    pub catalog: Option<String>,
    pub instrument: Option<String>,
    pub theme: Option<String>,
    pub supporting: String,
    pub opposing: String,
    pub potential_impact: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InsightStatus {
    Observing,
    Verifying,
    Strengthened,
    Weakened,
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Insight {
    pub owner: String,
    pub draft: Draft,
    pub recorded_ms: i64,
    pub status: InsightStatus,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewDraft {
    pub id: String,
    pub insight_id: String,
    pub expected_status: InsightStatus,
    pub status: InsightStatus,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub owner: String,
    pub draft: ReviewDraft,
    pub recorded_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalLinkDraft {
    pub id: String,
    pub insight_id: String,
    pub original_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalLink {
    pub owner: String,
    pub draft: OriginalLinkDraft,
    pub linked_ms: i64,
}

#[derive(Debug, thiserror::Error)]
#[error("市场线索 ID、来源、时间或正文无效")]
pub struct InsightError;

fn prose(value: &str, limit: usize, required: bool) -> bool {
    value.len() <= limit
        && value.trim() == value
        && (!required || !value.is_empty())
        && !value.chars().any(|c| c == '\0' || (c.is_control() && c != '\n' && c != '\t'))
}

fn source_url(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("https://") else { return false };
    let authority = rest.split(&['/', '?', '#'][..]).next().unwrap_or("");
    value.len() <= 2048
        && !authority.is_empty()
        && !authority.contains('@')
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

impl Insight {
    pub fn from_draft(owner: String, draft: Draft, recorded_ms: i64) -> Result<Self, InsightError> {
        let insight = Self { owner, draft, recorded_ms, status: InsightStatus::Observing };
        insight.validate()?;
        Ok(insight)
    }

    pub fn validate(&self) -> Result<(), InsightError> {
        let d = &self.draft;
        if !valid_id(&self.owner)
            || !valid_id(&d.id)
            || !prose(&d.title, 160, true)
            || !source_url(&d.source_url)
            || !(0..=MAX_TIME_MS).contains(&d.observed_ms)
            || !(d.observed_ms..=MAX_TIME_MS).contains(&self.recorded_ms)
            || d.published_ms.is_some_and(|v| !(0..=d.observed_ms).contains(&v))
            || !prose(&d.viewpoint, 4096, true)
            || d.confidence_pct.is_some_and(|v| v > 100)
            || !prose(&d.supporting, 4096, false)
            || !prose(&d.opposing, 4096, false)
            || !prose(&d.potential_impact, 4096, false)
            || d.theme.as_ref().is_some_and(|v| !prose(v, 160, true))
            || !matches!((&d.catalog, &d.instrument), (None, None) | (Some(_), Some(_)))
            || d.catalog.as_ref().is_some_and(|v| !valid_id(v))
            || d.instrument.as_ref().is_some_and(|v| !valid_id(v))
        {
            return Err(InsightError);
        }
        Ok(())
    }
}

impl Review {
    pub fn from_draft(owner: String, draft: ReviewDraft, recorded_ms: i64) -> Result<Self, InsightError> {
        let review = Self { owner, draft, recorded_ms };
        review.validate()?;
        Ok(review)
    }

    pub fn validate(&self) -> Result<(), InsightError> {
        if !valid_id(&self.owner) || !valid_id(&self.draft.id) || !valid_id(&self.draft.insight_id)
            || self.draft.expected_status == self.draft.status
            || !prose(&self.draft.reason, 2048, true)
            || self.draft.reason.trim().is_empty()
            || !(0..=MAX_TIME_MS).contains(&self.recorded_ms)
        { return Err(InsightError); }
        Ok(())
    }
}

impl OriginalLink {
    pub fn from_draft(owner: String, draft: OriginalLinkDraft, linked_ms: i64) -> Result<Self, InsightError> {
        let link = Self { owner, draft, linked_ms };
        link.validate()?;
        Ok(link)
    }

    pub fn validate(&self) -> Result<(), InsightError> {
        if !valid_id(&self.owner) || !valid_id(&self.draft.id) || !valid_id(&self.draft.insight_id)
            || !valid_id(&self.draft.original_id) || !(0..=MAX_TIME_MS).contains(&self.linked_ms)
        { return Err(InsightError); }
        Ok(())
    }
}
