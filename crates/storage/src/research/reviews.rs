//! Append-only human investment reviews. Financial and research sources retain their owners.
pub mod ordinary;
use super::decisions::links::review as execution;
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::Ledger,
    portfolio_returns::scoped as returns,
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    research::{
        DecisionStage, ResearchFact, bytes_hash,
        reviews::{Body, validate},
    },
    valuation::ValuationFact,
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub const SCHEMA: &str = include_str!("reviews.sql");
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn bytes<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(err)
}
fn hash<T: Serialize>(v: &T) -> Result<String, String> {
    Ok(bytes_hash(&bytes(v)?))
}
fn legacy_valuation_defaults(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Array(values) => values.iter_mut().for_each(legacy_valuation_defaults),
        serde_json::Value::Object(values) => {
            if values.get("model")
                == Some(&serde_json::Value::String("fcff_forward_multiple".into()))
            {
                values.remove("model");
            }
            for key in ["per_share_scenarios", "dcf"] {
                if values.get(key) == Some(&serde_json::Value::Null) {
                    values.remove(key);
                }
            }
            values.values_mut().for_each(legacy_valuation_defaults);
        }
        _ => {}
    }
}
fn legacy_empty_decisions(f: &Frozen, body: &[u8]) -> Result<bool, String> {
    if !f.sources.decisions.is_empty() || !f.draft.decision_ids.is_empty() {
        return Ok(false);
    }
    let mut legacy: serde_json::Value = serde_json::from_slice(body).map_err(crate::parser_feedback::readback)?;
    let Some(sources) = legacy
        .get_mut("sources")
        .and_then(serde_json::Value::as_object_mut)
    else {
        return Ok(false);
    };
    if sources.remove("decisions") != Some(serde_json::Value::Array(vec![])) {
        return Ok(false);
    }
    if let Some(draft) = legacy
        .get_mut("draft")
        .and_then(serde_json::Value::as_object_mut)
    {
        if let Some(value) = draft.remove("decision_ids") {
            if value != serde_json::Value::Array(vec![]) {
                return Ok(false);
            }
        }
    }
    let canonical = serde_json::to_value(f).map_err(err)?;
    if legacy == canonical {
        return Ok(true);
    }
    let mut normalized = canonical;
    if let Some(valuations) = normalized.pointer_mut("/sources/valuations") {
        legacy_valuation_defaults(valuations);
    }
    Ok(legacy == normalized)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub parent: Option<String>,
    pub return_id: String,
    pub research_ids: Vec<String>,
    pub valuation_ids: Vec<String>,
    pub body: Body,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decision_ids: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sources {
    pub returns: Box<returns::Frozen>,
    pub research: Vec<ResearchFact>,
    pub valuations: Vec<ValuationFact>,
    pub fingerprint: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decisions: Vec<execution::Snapshot>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frozen {
    pub id: String,
    pub owner: String,
    pub author: String,
    pub created_ms: i64,
    pub root: String,
    pub version: u32,
    pub draft: Draft,
    pub sources: Sources,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preview {
    pub token: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub draft: Draft,
    pub sources: Sources,
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub returns: Vec<returns::Frozen>,
    pub history: Vec<Frozen>,
}
fn sources(
    db: &EncryptedDatabase,
    owner: &str,
    d: &Draft,
    now: i64,
    frozen: Option<&[execution::Snapshot]>,
) -> Result<Sources, String> {
    let returns = returns::load_frozen(db, owner, &d.return_id)?;
    sources_with_return(db, owner, d, now, frozen, returns)
}
fn sources_with_return(
    db: &EncryptedDatabase,
    owner: &str,
    d: &Draft,
    now: i64,
    frozen: Option<&[execution::Snapshot]>,
    returns: returns::Frozen,
) -> Result<Sources, String> {
    if d.research_ids.len() > 32 || d.valuation_ids.len() > 32 || d.decision_ids.len() > 32 {
        return Err("引用资料最多各32份".into());
    }
    if returns.created_ms > now {
        return Err("不能引用复盘时点之后的收益冻结".into());
    }
    let mut ids = BTreeSet::new();
    let mut research = vec![];
    let mut valuations = vec![];
    for id in &d.research_ids {
        if !ids.insert(("research", id)) {
            return Err("研究引用重复".into());
        }
        let f = super::load_fact(db, id).map_err(err)?;
        if f.scope().owner != owner
            || f.recorded_ms() > now
            || !matches!(
                &f,
                ResearchFact::Publication(_)
                    | ResearchFact::Decision(nanfeng_core::research::DecisionSnapshot {
                        stage: DecisionStage::Plan | DecisionStage::Decision,
                        ..
                    })
            )
        {
            return Err("仅可引用本身份已有正式研究或计划/决定；不推定真实执行".into());
        }
        research.push(f);
    }
    for id in &d.valuation_ids {
        if !ids.insert(("valuation", id)) {
            return Err("估值引用重复".into());
        }
        let f = crate::valuation::load_fact(db, id).map_err(err)?;
        if f.scope().owner != owner
            || f.recorded_ms() > now
            || !matches!(&f, ValuationFact::Publication(_))
        {
            return Err("仅可引用本身份已有正式估值".into());
        }
        valuations.push(f);
    }
    if frozen.is_some_and(|f| f.len() != d.decision_ids.len()) {
        return Err("复盘决定快照数目不一致".into());
    }
    let accounts: Vec<_> = returns
        .report
        .sources
        .closing
        .rows
        .iter()
        .map(|r| r.account.clone())
        .collect();
    let mut decisions = vec![];
    for (n, id) in d.decision_ids.iter().enumerate() {
        if !ids.insert(("typed_decision", id)) {
            return Err("决定引用重复".into());
        }
        let snapshot = frozen.map(|f| &f[n]);
        decisions.push(execution::capture_snapshot(
            db,
            owner,
            id,
            now,
            snapshot,
            returns.report.draft.query.from_ms,
            returns.report.draft.query.summary.at_ms,
            &accounts,
        )?);
    }
    let fingerprint = if decisions.is_empty() {
        hash(&(&returns, &research, &valuations))?
    } else {
        hash(&(
            "investment-review-execution-v1",
            &returns,
            &research,
            &valuations,
            &decisions,
        ))?
    };
    Ok(Sources {
        returns: Box::new(returns),
        research,
        valuations,
        fingerprint,
        decisions,
    })
}
fn lineage<'a>(d: &Draft, history: &'a [Frozen]) -> Result<Option<&'a Frozen>, String> {
    let Some(id) = &d.parent else {
        validate(&d.body, None)?;
        return Ok(None);
    };
    let p = history.iter().find(|f| &f.id == id).ok_or("原复盘不存在")?;
    if history
        .iter()
        .any(|f| f.root == p.root && f.version > p.version)
    {
        return Err("原复盘已有新版本，请从末版追加".into());
    }
    if p.draft.return_id != d.return_id
        || p.draft
            .decision_ids
            .iter()
            .any(|id| !d.decision_ids.contains(id))
        || p.draft
            .research_ids
            .iter()
            .any(|id| !d.research_ids.contains(id))
        || p.draft
            .valuation_ids
            .iter()
            .any(|id| !d.valuation_ids.contains(id))
    {
        return Err("版本链的区间和原引用不可移除或替换".into());
    }
    validate(&d.body, Some(&p.draft.body))?;
    Ok(Some(p))
}
pub(crate) fn history(db: &EncryptedDatabase, owner: &str) -> Result<Vec<Frozen>, String> {
    let exists: bool = db
        .read(|cn| {
            cn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='investment_reviews')",
                [],
                |r| r.get(0),
            )
        })
        .map_err(err)?;
    if !exists {
        return Ok(vec![]);
    }
    let rows:Vec<(String,String,String,u32,Option<String>,Vec<u8>,String)>=db.read(|cn|cn.prepare("SELECT id,owner,root,version,parent,body,sha256 FROM investment_reviews ORDER BY rowid")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))?.collect()).map_err(err)?;
    let mut result: Vec<Frozen> = vec![];
    let return_ids = rows
        .iter()
        .map(|(_, _, _, _, _, b, _)| {
            serde_json::from_slice::<Frozen>(b)
                .map(|f| f.draft.return_id)
                .map_err(crate::parser_feedback::readback)
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    let audited_returns = returns::load_frozen_batch(db, owner, &return_ids)?;
    for (id, binding, root, version, parent, b, h) in rows {
        let f: Frozen = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
        let canonical = bytes(&f)?;
        let legacy_compatible = canonical == b || legacy_empty_decisions(&f, &b)?;
        if binding != owner
            || f.owner != owner
            || f.author != "human"
            || f.id != id
            || f.root != root
            || f.version != version
            || f.draft.parent != parent
            || !legacy_compatible
            || bytes_hash(&b) != h
            || f.created_ms < 0
            || f.created_ms > 253402300799999
        {
            return Err("复盘身份、正文或元数据损坏".into());
        }
        let p = lineage(&f.draft, &result)?;
        if p.map_or(f.root != f.id || f.version != 1, |p| {
            f.root != p.root || f.version != p.version + 1 || f.created_ms < p.created_ms
        }) {
            return Err("复盘版本链损坏".into());
        }
        let original_return = audited_returns
            .get(&f.draft.return_id)
            .ok_or("精确收益冻结不存在")?
            .clone();
        if bytes(&sources_with_return(
            db,
            owner,
            &f.draft,
            f.created_ms,
            Some(&f.sources.decisions),
            original_return,
        )?)? != bytes(&f.sources)?
        {
            return Err("复盘精确引用重放不一致".into());
        }
        result.push(f);
    }
    Ok(result)
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    let h = history(db, owner)?;
    if h.is_empty() {
        Ok(vec![])
    } else {
        bytes(&("investment-review-v1", h))
    }
}
pub(crate) fn load_frozen(db: &EncryptedDatabase, owner: &str, id: &str) -> Result<Frozen, String> {
    history(db, owner)?
        .into_iter()
        .find(|f| f.id == id)
        .ok_or_else(|| "精确期间复盘不存在".into())
}
impl<K: KeyRepository> Ledger<K> {
    pub fn investment_review_view(&mut self) -> Result<View, String> {
        Ok(View {
            history: history(self.vault.database(), &self.owner)?,
            returns: self.portfolio_return_history()?,
        })
    }
    pub fn prepare_investment_review(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        if !(0..=253402300799999).contains(&now) {
            return Err("复盘时点无效".into());
        }
        let h = history(self.vault.database(), &self.owner)?;
        let p = lineage(&draft, &h)?;
        if p.is_some_and(|p| p.created_ms > now) {
            return Err("修订不能早于原复盘".into());
        }
        let sources = sources(self.vault.database(), &self.owner, &draft, now, None)?;
        Ok(Preview {
            token: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            draft,
            sources,
        })
    }
    pub fn finish_investment_review(
        &mut self,
        p: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<Option<Frozen>, String> {
        self.financial_writable()?;
        if p.owner != self.owner
            || p.prepared_ms < 0
            || now < p.prepared_ms
            || now > 253402300799999
            || now - p.prepared_ms > 300000
        {
            return Err("复盘预览身份或时点无效".into());
        }
        if !publish {
            return Ok(None);
        }
        let h = history(self.vault.database(), &self.owner)?;
        let parent = lineage(&p.draft, &h)?;
        if bytes(&sources(
            self.vault.database(),
            &self.owner,
            &p.draft,
            p.prepared_ms,
            None,
        )?)? != bytes(&p.sources)?
        {
            return Err("复盘引用已变化".into());
        }
        let id = KeyId::generate().map_err(err)?.to_string();
        let f = Frozen {
            id: id.clone(),
            owner: self.owner.clone(),
            author: "human".into(),
            created_ms: now,
            root: parent.map_or(id, |p| p.root.clone()),
            version: parent.map_or(1, |p| p.version + 1),
            draft: p.draft.clone(),
            sources: p.sources.clone(),
        };
        let b = bytes(&f)?;
        self.vault.database().write(|tx|{
            for source in &f.sources.decisions {
                if !execution::matches(tx, &source.prefix)? { return Err(rusqlite::Error::InvalidQuery.into()); }
            }
            if let Some(parent)=&f.draft.parent{
                let head:Option<String>=tx.query_row("SELECT id FROM investment_reviews WHERE root=?1 ORDER BY version DESC LIMIT 1",[&f.root],|r|r.get(0))?;
                if head.as_ref()!=Some(parent){return Err(rusqlite::Error::InvalidQuery.into())}
            }
            tx.execute("INSERT INTO investment_reviews VALUES(?1,?2,?3,?4,?5,?6,?7)",params![f.id,f.owner,f.root,f.version,f.draft.parent,b,bytes_hash(&b)])?;Ok(())
        }).map_err(err)?;
        Ok(Some(f))
    }
}
