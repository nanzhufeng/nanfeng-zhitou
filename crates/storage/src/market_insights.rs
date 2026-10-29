//! Identity-encrypted, immutable human-authored market lead candidates.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger, vault::{EncryptedDatabase, VaultError}};
use nanfeng_core::market_insights::{Draft, Insight, InsightError, InsightStatus, OriginalLink, OriginalLinkDraft, Review, ReviewDraft};
use nanfeng_core::research::{OriginalReport, ResearchFact, SourceReference};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("market_insights.sql");
pub const REVIEW_SCHEMA: &str = include_str!("market_insight_reviews.sql");
pub const ORIGINAL_LINK_SCHEMA: &str = include_str!("market_insight_original_links.sql");

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)] Vault(#[from] VaultError),
    #[error(transparent)] Sql(#[from] rusqlite::Error),
    #[error(transparent)] Json(#[from] serde_json::Error),
    #[error(transparent)] Domain(#[from] InsightError),
    #[error("市场线索 ID 冲突或本地记录损坏")] Invalid,
}

fn hash(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }

fn decode(bytes: Vec<u8>, digest: String, id: &str, owner: &str, recorded_ms: i64) -> Result<Insight, StoreError> {
    if hash(&bytes) != digest { return Err(StoreError::Invalid); }
    let insight: Insight = serde_json::from_slice(&bytes)?;
    insight.validate()?;
    if insight.draft.id != id || insight.owner != owner || insight.recorded_ms != recorded_ms
        || serde_json::to_vec(&insight)? != bytes { return Err(StoreError::Invalid); }
    Ok(insight)
}

fn decode_review(bytes: Vec<u8>, digest: String, id: &str, insight_id: &str, owner: &str, recorded_ms: i64) -> Result<Review, StoreError> {
    if hash(&bytes) != digest { return Err(StoreError::Invalid); }
    let review: Review = serde_json::from_slice(&bytes)?;
    review.validate()?;
    if review.draft.id != id || review.draft.insight_id != insight_id || review.owner != owner
        || review.recorded_ms != recorded_ms || serde_json::to_vec(&review)? != bytes { return Err(StoreError::Invalid); }
    Ok(review)
}

fn decode_link(bytes: Vec<u8>, digest: String, id: &str, insight_id: &str, original_id: &str, owner: &str, linked_ms: i64) -> Result<OriginalLink, StoreError> {
    if hash(&bytes) != digest { return Err(StoreError::Invalid); }
    let link: OriginalLink = serde_json::from_slice(&bytes)?;
    link.validate()?;
    if link.draft.id != id || link.draft.insight_id != insight_id || link.draft.original_id != original_id
        || link.owner != owner || link.linked_ms != linked_ms || serde_json::to_vec(&link)? != bytes { return Err(StoreError::Invalid); }
    Ok(link)
}

fn check_link_target(link: &OriginalLink, insight: &Insight, original: &OriginalReport) -> Result<(), StoreError> {
    if link.owner != insight.owner || link.owner != original.scope.owner
        || link.draft.insight_id != insight.draft.id || link.draft.original_id != original.id
        || !matches!(&original.canonical_source, SourceReference::Url(url) if url == &insight.draft.source_url)
        || insight.draft.catalog.as_ref().is_some_and(|v| v != &original.scope.catalog)
        || insight.draft.instrument.as_ref().is_some_and(|v| v != &original.scope.entity)
        || link.linked_ms < insight.recorded_ms || link.linked_ms < original.collected_ms
    { return Err(StoreError::Invalid); }
    Ok(())
}

pub fn create(db: &mut EncryptedDatabase, insight: &Insight) -> Result<Insight, StoreError> {
    db.write_domain(|tx| create_on(tx, insight))
}

pub(crate) fn create_on(tx: &rusqlite::Connection, insight: &Insight) -> Result<Insight, StoreError> {
    insight.validate()?;
        let existing: Option<(String,i64,Vec<u8>,String)> = tx.query_row(
            "SELECT owner,recorded_ms,body_json,body_sha256 FROM market_insights WHERE id=?1",
            [&insight.draft.id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
        ).optional()?;
        if let Some((owner,time,body,digest)) = existing {
            let previous = decode(body,digest,&insight.draft.id,&owner,time)?;
            if previous.owner == insight.owner && previous.draft == insight.draft { return Ok(previous); }
            return Err(StoreError::Invalid);
        }
        let body = serde_json::to_vec(insight)?;
        tx.execute("INSERT INTO market_insights(id,owner,recorded_ms,body_json,body_sha256) VALUES(?1,?2,?3,?4,?5)",
            params![insight.draft.id,insight.owner,insight.recorded_ms,body,hash(&body)])?;
        Ok(insight.clone())
    
}

pub fn list(db: &EncryptedDatabase, owner: &str) -> Result<Vec<Insight>, StoreError> {
    db.read_domain(|cn| list_on(cn, owner))
}

pub(crate) fn list_on(cn: &rusqlite::Connection, owner: &str) -> Result<Vec<Insight>, StoreError> {
    let mut insights: Vec<Insight> = {
        let foreign: i64 = cn.query_row("SELECT count(*) FROM market_insights WHERE owner!=?1",[owner],|r|r.get(0))?;
        if foreign != 0 { return Err(StoreError::Invalid); }
        let mut stmt = cn.prepare("SELECT id,owner,recorded_ms,body_json,body_sha256 FROM market_insights WHERE owner=?1 ORDER BY recorded_ms DESC,id")?;
        let rows = stmt.query_map([owner],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,Vec<u8>>(3)?,r.get::<_,String>(4)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(|(id,owner,time,body,digest)|decode(body,digest,&id,&owner,time)).collect::<Result<_,_>>()?
    };
    let reviews = list_reviews_on(cn, owner)?;
    for insight in &mut insights {
        for review in reviews.iter().filter(|r| r.draft.insight_id == insight.draft.id) {
            if review.draft.expected_status != insight.status || review.recorded_ms < insight.recorded_ms { return Err(StoreError::Invalid); }
            insight.status = review.draft.status;
        }
    }
    if reviews.iter().any(|r| !insights.iter().any(|i| i.draft.id == r.draft.insight_id)) { return Err(StoreError::Invalid); }
    Ok(insights)
}

pub fn list_reviews(db: &EncryptedDatabase, owner: &str) -> Result<Vec<Review>, StoreError> {
    db.read_domain(|cn| list_reviews_on(cn, owner))
}

pub(crate) fn list_reviews_on(cn: &rusqlite::Connection, owner: &str) -> Result<Vec<Review>, StoreError> {
        let foreign: i64 = cn.query_row("SELECT count(*) FROM market_insight_reviews WHERE owner!=?1",[owner],|r|r.get(0))?;
        if foreign != 0 { return Err(StoreError::Invalid); }
        let mut stmt = cn.prepare("SELECT id,insight_id,owner,recorded_ms,body_json,body_sha256 FROM market_insight_reviews WHERE owner=?1 ORDER BY rowid")?;
        let rows = stmt.query_map([owner],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,Vec<u8>>(4)?,r.get::<_,String>(5)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(|(id,insight_id,owner,time,body,digest)|decode_review(body,digest,&id,&insight_id,&owner,time)).collect()
}

pub fn review(db: &mut EncryptedDatabase, review: &Review) -> Result<Review, StoreError> {
    db.write_domain(|tx| review_on(tx, review))
}

pub(crate) fn review_on(tx: &rusqlite::Connection, review: &Review) -> Result<Review, StoreError> {
    review.validate()?;
        let existing: Option<(String,String,i64,Vec<u8>,String)> = tx.query_row(
            "SELECT insight_id,owner,recorded_ms,body_json,body_sha256 FROM market_insight_reviews WHERE id=?1",
            [&review.draft.id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)),
        ).optional()?;
        if let Some((insight_id,owner,time,body,digest)) = existing {
            let previous = decode_review(body,digest,&review.draft.id,&insight_id,&owner,time)?;
            if previous.owner == review.owner && previous.draft == review.draft { return Ok(previous); }
            return Err(StoreError::Invalid);
        }
        let base: Option<(String,i64,Vec<u8>,String)> = tx.query_row(
            "SELECT owner,recorded_ms,body_json,body_sha256 FROM market_insights WHERE id=?1",
            [&review.draft.insight_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
        ).optional()?;
        let Some((owner,time,body,digest)) = base else { return Err(StoreError::Invalid); };
        let base = decode(body,digest,&review.draft.insight_id,&owner,time)?;
        if base.owner != review.owner || review.recorded_ms < base.recorded_ms { return Err(StoreError::Invalid); }
        let mut status: InsightStatus = base.status;
        let mut stmt = tx.prepare("SELECT id,insight_id,owner,recorded_ms,body_json,body_sha256 FROM market_insight_reviews WHERE insight_id=?1 ORDER BY rowid")?;
        let rows = stmt.query_map([&review.draft.insight_id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,Vec<u8>>(4)?,r.get::<_,String>(5)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(stmt);
        let mut last_time=base.recorded_ms;
        for (id,insight_id,owner,time,body,digest) in rows {
            let previous=decode_review(body,digest,&id,&insight_id,&owner,time)?;
            if previous.owner != review.owner || previous.draft.expected_status != status || time < last_time { return Err(StoreError::Invalid); }
            status=previous.draft.status;
            last_time=time;
        }
        if status != review.draft.expected_status || review.recorded_ms < last_time { return Err(StoreError::Invalid); }
        let body=serde_json::to_vec(review)?;
        tx.execute("INSERT INTO market_insight_reviews(id,insight_id,owner,recorded_ms,body_json,body_sha256) VALUES(?1,?2,?3,?4,?5,?6)",
            params![review.draft.id,review.draft.insight_id,review.owner,review.recorded_ms,body,hash(&body)])?;
        Ok(review.clone())
}

pub fn list_original_links(db: &EncryptedDatabase, owner: &str) -> Result<Vec<OriginalLink>, StoreError> {
    let links: Vec<OriginalLink> = db.read_domain(|cn| {
        let foreign: i64 = cn.query_row("SELECT count(*) FROM market_insight_original_links WHERE owner!=?1",[owner],|r|r.get(0))?;
        if foreign != 0 { return Err(StoreError::Invalid); }
        let mut stmt = cn.prepare("SELECT id,insight_id,original_id,owner,linked_ms,body_json,body_sha256 FROM market_insight_original_links WHERE owner=?1 ORDER BY linked_ms,id")?;
        let rows = stmt.query_map([owner],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,i64>(4)?,r.get::<_,Vec<u8>>(5)?,r.get::<_,String>(6)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(|(id,insight_id,original_id,owner,time,body,digest)|decode_link(body,digest,&id,&insight_id,&original_id,&owner,time)).collect()
    })?;
    let insights = list(db, owner)?;
    for link in &links {
        let insight = insights.iter().find(|i| i.draft.id == link.draft.insight_id).ok_or(StoreError::Invalid)?;
        let ResearchFact::Original(original) = crate::research::load_fact(db, &link.draft.original_id).map_err(|_|StoreError::Invalid)? else { return Err(StoreError::Invalid); };
        check_link_target(link,insight,&original)?;
    }
    Ok(links)
}

pub fn link_original(db: &mut EncryptedDatabase, link: &OriginalLink) -> Result<OriginalLink, StoreError> {
    link.validate()?;
    let ResearchFact::Original(original) = crate::research::load_fact(db, &link.draft.original_id).map_err(|_|StoreError::Invalid)? else { return Err(StoreError::Invalid); };
    db.write_domain(|tx| {
        let base: Option<(String,i64,Vec<u8>,String)> = tx.query_row(
            "SELECT owner,recorded_ms,body_json,body_sha256 FROM market_insights WHERE id=?1",
            [&link.draft.insight_id], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
        ).optional()?;
        let Some((owner,time,body,digest))=base else { return Err(StoreError::Invalid); };
        let insight=decode(body,digest,&link.draft.insight_id,&owner,time)?;
        check_link_target(link,&insight,&original)?;
        let existing: Option<(String,String,String,i64,Vec<u8>,String)> = tx.query_row(
            "SELECT insight_id,original_id,owner,linked_ms,body_json,body_sha256 FROM market_insight_original_links WHERE id=?1",
            [&link.draft.id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)),
        ).optional()?;
        if let Some((insight_id,original_id,owner,time,body,digest))=existing {
            let previous=decode_link(body,digest,&link.draft.id,&insight_id,&original_id,&owner,time)?;
            if previous.owner==link.owner && previous.draft==link.draft { return Ok(previous); }
            return Err(StoreError::Invalid);
        }
        let duplicate: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM market_insight_original_links WHERE insight_id=?1 AND original_id=?2)",params![link.draft.insight_id,link.draft.original_id],|r|r.get(0))?;
        if duplicate { return Err(StoreError::Invalid); }
        let body=serde_json::to_vec(link)?;
        tx.execute("INSERT INTO market_insight_original_links(id,insight_id,original_id,owner,linked_ms,body_json,body_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![link.draft.id,link.draft.insight_id,link.draft.original_id,link.owner,link.linked_ms,body,hash(&body)])?;
        Ok(link.clone())
    })
}

impl<K: KeyRepository> Ledger<K> {
    pub fn market_insights(&mut self) -> Result<Vec<Insight>, String> {
        list(self.vault.database(), &self.owner).map_err(|e|e.to_string())
    }
    pub fn record_market_insight(&mut self, draft: Draft, now: i64) -> Result<Insight, String> {
        self.financial_writable()?;
        let insight = Insight::from_draft(self.owner.clone(),draft,now).map_err(|e|e.to_string())?;
        create(self.vault.database(), &insight).map_err(|e|e.to_string())
    }
    pub fn market_insight_reviews(&mut self) -> Result<Vec<Review>, String> {
        list_reviews(self.vault.database(), &self.owner).map_err(|e|e.to_string())
    }
    pub fn review_market_insight(&mut self, draft: ReviewDraft, now: i64) -> Result<Review, String> {
        self.financial_writable()?;
        let revision=Review::from_draft(self.owner.clone(),draft,now).map_err(|e|e.to_string())?;
        review(self.vault.database(), &revision).map_err(|e|e.to_string())
    }
    pub fn market_insight_original_links(&mut self) -> Result<Vec<OriginalLink>, String> {
        list_original_links(self.vault.database(),&self.owner).map_err(|e|e.to_string())
    }
    pub fn link_market_insight_original(&mut self, draft: OriginalLinkDraft, now: i64) -> Result<OriginalLink, String> {
        self.financial_writable()?;
        let link=OriginalLink::from_draft(self.owner.clone(),draft,now).map_err(|e|e.to_string())?;
        link_original(self.vault.database(),&link).map_err(|e|e.to_string())
    }
}
