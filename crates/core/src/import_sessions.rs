//! Local synthetic import review state. It never creates financial facts.
use crate::{
    file_input::{FileDraft, FileInputError},
    trade_executions::{TradeExecution, TradeSide},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportState {
    Preview,
    NeedsReview,
    Confirmed,
    Rejected,
    Failed,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportIssue {
    pub code: String,
    pub line: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportCandidate {
    pub id: String,
    pub line: u32,
    pub fingerprint: String,
    pub decision: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportSession {
    pub id: String,
    pub raw_sha256: String,
    pub state: ImportState,
    pub candidates: Vec<ImportCandidate>,
    pub issues: Vec<ImportIssue>,
    pub fingerprint: String,
}
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error(transparent)]
    File(#[from] FileInputError),
    #[error("导入会话转换无效或来源不匹配")]
    Invalid,
}
fn hash(v: &[u8]) -> String {
    format!("{:x}", Sha256::digest(v))
}
pub fn preview(id: String, name: String, raw: &[u8]) -> Result<ImportSession, ImportError> {
    let d = FileDraft::from_bytes(id.clone(), name, raw)?;
    let mut seen = BTreeSet::new();
    let mut candidates = vec![];
    let mut issues = vec![];
    for (line, text) in d.evidence().text.lines().enumerate() {
        let fp = hash(text.trim().as_bytes());
        let n = u32::try_from(line + 1).map_err(|_| ImportError::Invalid)?;
        let decision = if text.trim().is_empty() {
            issues.push(ImportIssue {
                code: "empty_line".into(),
                line: n,
            });
            "rejected"
        } else if !seen.insert(fp.clone()) {
            "duplicate"
        } else {
            "needs_mapping"
        };
        candidates.push(ImportCandidate {
            id: format!("{}:{n}", d.evidence().sha256),
            line: n,
            fingerprint: fp,
            decision: decision.into(),
        });
    }
    let state = if issues.is_empty() {
        ImportState::NeedsReview
    } else {
        ImportState::Preview
    };
    let mut s = ImportSession {
        id,
        raw_sha256: d.evidence().sha256.clone(),
        state,
        candidates,
        issues,
        fingerprint: String::new(),
    };
    s.fingerprint = hash(
        &serde_json::to_vec(&(&s.id, &s.raw_sha256, &s.state, &s.candidates, &s.issues))
            .expect("serializable"),
    );
    Ok(s)
}
pub fn confirm(session: &ImportSession, expected: &str) -> Result<ImportSession, ImportError> {
    if expected != session.fingerprint
        || session.state != ImportState::NeedsReview
        || session.candidates.iter().any(|v| v.decision == "rejected")
    {
        return Err(ImportError::Invalid);
    }
    let mut out = session.clone();
    out.state = ImportState::Confirmed;
    out.fingerprint = hash(
        &serde_json::to_vec(&(
            &out.id,
            &out.raw_sha256,
            &out.state,
            &out.candidates,
            &out.issues,
        ))
        .expect("serializable"),
    );
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntheticTradeTemplate {
    pub owner: String,
    pub account: String,
    pub catalog: String,
    pub instrument: String,
    pub listing: String,
    pub listing_revision: u32,
    pub currency: String,
    pub source: String,
    pub source_version: String,
}
pub fn map_synthetic_csv(
    session: &ImportSession,
    raw: &[u8],
    t: &SyntheticTradeTemplate,
) -> Result<Vec<TradeExecution>, ImportError> {
    if session.state != ImportState::NeedsReview || hash(raw) != session.raw_sha256 {
        return Err(ImportError::Invalid);
    }
    let text = std::str::from_utf8(raw).map_err(|_| ImportError::Invalid)?;
    let mut lines = text.lines();
    if lines.next()
        != Some(
            "id,side,quantity,execution_price,fee,tax,trade_ms,settlement_ms,dedup_id,recorded_ms",
        )
    {
        return Err(ImportError::Invalid);
    }
    let mut out = vec![];
    for (line, row) in lines.enumerate() {
        let n = u32::try_from(line + 2).map_err(|_| ImportError::Invalid)?;
        let c = session
            .candidates
            .iter()
            .find(|v| v.line == n)
            .ok_or(ImportError::Invalid)?;
        if c.decision == "duplicate" {
            continue;
        }
        let p: Vec<_> = row.split(',').collect();
        if p.len() != 10 {
            return Err(ImportError::Invalid);
        }
        let side = match p[1] {
            "buy" => TradeSide::Buy,
            "sell" => TradeSide::Sell,
            _ => return Err(ImportError::Invalid),
        };
        let e = TradeExecution {
            id: p[0].into(),
            owner: t.owner.clone(),
            account: t.account.clone(),
            catalog: t.catalog.clone(),
            instrument: t.instrument.clone(),
            listing: t.listing.clone(),
            listing_revision: t.listing_revision,
            side,
            quantity: p[2].parse().map_err(|_| ImportError::Invalid)?,
            execution_price: p[3].parse().map_err(|_| ImportError::Invalid)?,
            fee: p[4].parse().map_err(|_| ImportError::Invalid)?,
            tax: p[5].parse().map_err(|_| ImportError::Invalid)?,
            currency: t.currency.clone(),
            trade_ms: p[6].parse().map_err(|_| ImportError::Invalid)?,
            settlement_ms: p[7].parse().map_err(|_| ImportError::Invalid)?,
            recorded_ms: p[9].parse().map_err(|_| ImportError::Invalid)?,
            source: t.source.clone(),
            dedup_id: p[8].into(),
            source_version: t.source_version.clone(),
            reverses: None,
        };
        e.validate().map_err(|_| ImportError::Invalid)?;
        out.push(e)
    }
    if out.is_empty() {
        return Err(ImportError::Invalid);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_dedups_and_confirmation_is_explicit() {
        let p = preview("s".into(), "synthetic.csv".into(), b"a\na\n").unwrap();
        assert_eq!(p.state, ImportState::NeedsReview);
        assert_eq!(p.candidates[1].decision, "duplicate");
        let c = confirm(&p, &p.fingerprint).unwrap();
        assert_eq!(c.state, ImportState::Confirmed);
        assert!(confirm(&c, &c.fingerprint).is_err());
    }
}
