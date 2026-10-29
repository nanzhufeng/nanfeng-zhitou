//! Research owns human logs. Financial snapshots and execution facts retain their owners.
pub mod fund_links;
pub mod links;
pub mod ordinary;
use crate::{
    credentials::{KeyId, KeyRepository},
    financial_summary as financial,
    ledger_workflow::Ledger,
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    position_projection::{PositionProjection, project_at},
    research::{ResearchFact, bytes_hash, decisions as core},
    securities::ListingVersion,
    trade_executions::{MAX_TIME_MS, TradeExecution},
    valuation::{OpportunityReport, OpportunityRequest, ValuationFact},
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub const SCHEMA: &str = include_str!("decisions.sql");
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn bytes<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(err)
}
fn hash<T: Serialize>(v: &T) -> Result<String, String> {
    Ok(bytes_hash(&bytes(v)?))
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|v| v.to_string()).map_err(err)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub snapshot_policy: SnapshotPolicy,
    pub parent: Option<String>,
    pub account: String,
    pub catalog: String,
    pub instrument: String,
    pub decision_ms: Option<i64>,
    pub research_ids: Vec<String>,
    pub valuation_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opportunity_id: Option<String>,
    pub body: core::Body,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotPolicy {
    pub market_offset: i16,
    pub market_max_age: i64,
    pub fx_max_age: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sources {
    pub financial: Option<financial::Report>,
    pub listing: Option<ListingVersion>,
    pub position: Option<PositionProjection>,
    pub trades: Vec<TradeExecution>,
    pub research: Vec<ResearchFact>,
    pub valuations: Vec<ValuationFact>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opportunity: Option<OpportunityReport>,
    pub fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordinary: Option<ordinary::Source>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frozen {
    pub id: String,
    pub owner: String,
    pub root: String,
    pub version: u32,
    pub created_ms: i64,
    pub author: String,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staged_purchase_budget: Option<Vec<core::staged_purchase::Budget>>,
}
fn exists(db: &EncryptedDatabase, table: &str) -> Result<bool, String> {
    db.read(|cn| {
        cn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name=?1)",
            [table],
            |r| r.get(0),
        )
    })
    .map_err(err)
}
fn trades(
    db: &EncryptedDatabase,
    owner: &str,
    account: &str,
    cursor: Option<i64>,
) -> Result<Vec<TradeExecution>, String> {
    let mut trades = crate::trade_executions::list(db, owner, account).map_err(err)?;
    if let Some(cursor) = cursor {
        let ids: BTreeSet<String> = db
            .read(|cn| {
                cn.prepare(
                    "SELECT id FROM trade_executions WHERE rowid<=?1 AND owner=?2 AND account=?3",
                )?
                .query_map(params![cursor, owner, account], |r| r.get(0))?
                .collect()
            })
            .map_err(err)?;
        trades.retain(|t| ids.contains(&t.id));
    }
    Ok(trades)
}
fn proof(db: &EncryptedDatabase, owner: &str, t: &TradeExecution) -> Result<String, String> {
    if t.owner != owner {
        return Err("成交身份不符".into());
    }
    if crate::financial_files::is_file_trade_source(&t.source) {
        return crate::financial_files::FileReader { db, owner }.import_source(t);
    }
    if t.source != "human-identity-finance-v1" {
        return Err("不是本身份受支持的规范成交来源".into());
    }
    let s: String = db
        .read(|cn| {
            cn.query_row(
                "SELECT evidence FROM engineering_trade_sources WHERE token=?1",
                [&t.id],
                |r| r.get(0),
            )
        })
        .map_err(err)?;
    if s.trim().is_empty() {
        return Err("成交来源说明缺失".into());
    }
    Ok(s)
}
fn sources(
    db: &EncryptedDatabase,
    owner: &str,
    d: &Draft,
    known: i64,
    cursor: &financial::Cursor,
    frozen_opportunity: Option<&OpportunityReport>,
) -> Result<Sources, String> {
    let at = d.decision_ms.unwrap_or(known);
    if at < 1 || at > known || known > MAX_TIME_MS {
        return Err("决定/补记时点无效".into());
    }
    core::validate_body(&d.body, at)?;
    if [
        d.account.as_str(),
        d.catalog.as_str(),
        d.instrument.as_str(),
    ]
    .iter()
    .any(|s| !nanfeng_core::identity::valid_id(s))
    {
        return Err("账户或证券标识无效".into());
    }
    let (listing, fund_unit): (ListingVersion, bool) = db
        .read(|cn| {
            Ok((|| -> Result<_, String> {
                let book = crate::securities::load_book(cn, &d.catalog).map_err(err)?;
                let snapshot = book.snapshot();
                let instrument = snapshot
                    .instruments
                    .iter()
                    .find(|instrument| instrument.id == d.instrument)
                    .ok_or("本轮类型化决定仅支持规范股票/ETF/FundUnit")?;
                if !matches!(
                    instrument.kind,
                    nanfeng_core::securities::InstrumentKind::Stock
                        | nanfeng_core::securities::InstrumentKind::Etf
                        | nanfeng_core::securities::InstrumentKind::FundUnit
                ) {
                    return Err("本轮类型化决定仅支持规范股票/ETF/FundUnit".into());
                }
                Ok((
                    book.listing_version(&d.body.listing, d.body.listing_revision)
                        .cloned()
                        .ok_or("上市线版本不存在")?,
                    instrument.kind == nanfeng_core::securities::InstrumentKind::FundUnit,
                ))
            })())
        })
        .map_err(err)??;
    if listing.instrument != d.instrument
        || listing.currency != d.body.currency
        || listing.recorded_ms > known
    {
        return Err("上市线、证券或计划币种不符".into());
    }
    let q = financial::Query {
        currency: d.body.currency.clone(),
        at_ms: at,
        known_ms: known,
        market_offset: d.snapshot_policy.market_offset,
        market_max_age: d.snapshot_policy.market_max_age,
        fx_max_age: d.snapshot_policy.fx_max_age,
        valuation_policy: financial::ValuationPolicy::TradeDateV2,
        fund_scope: None,
    };
    let financial = financial::compute(db, owner, &q, cursor)?;
    let ordinary_account = financial
        .rows
        .iter()
        .any(|r| r.account == d.account && r.currency == d.body.currency);
    let explicit_fund_account = fund_unit
        && db
            .read(|cn| Ok(crate::fund_accounts::read(cn, owner, &d.account).is_ok()))
            .map_err(err)?;
    if !ordinary_account && !explicit_fund_account {
        return Err("计划币种须等于所选规范账户币种".into());
    }
    let trades = trades(db, owner, &d.account, Some(cursor.trades))?
        .into_iter()
        .filter(|t| t.catalog == d.catalog && t.instrument == d.instrument)
        .collect::<Vec<_>>();
    for t in &trades {
        proof(db, owner, t)?;
    }
    let position = if trades.is_empty() {
        None
    } else {
        Some(project_at(&trades, at, known).map_err(err)?)
    };
    if d.research_ids.len() > 32 || d.valuation_ids.len() > 32 {
        return Err("资料最多各32份".into());
    }
    if d.body.staged_purchase.is_some() && d.valuation_ids.is_empty() && !fund_unit {
        return Err("分批买入规则须引用至少一份本身份同证券正式估值".into());
    }
    let mut research = vec![];
    let mut valuations = vec![];
    let mut ids = BTreeSet::new();
    for id in &d.research_ids {
        if !ids.insert(("r", id)) {
            return Err("研究资料重复".into());
        }
        let f = super::load_fact(db, id).map_err(err)?;
        if f.scope().owner != owner
            || f.scope().catalog != d.catalog
            || f.scope().entity != d.instrument
            || f.recorded_ms() > known
            || !matches!(&f, ResearchFact::Publication(_) | ResearchFact::Evidence(_))
        {
            return Err("仅可引用本身份同证券已有正式研究或证据".into());
        }
        research.push(f)
    }
    for id in &d.valuation_ids {
        if !ids.insert(("v", id)) {
            return Err("估值资料重复".into());
        }
        let f = crate::valuation::load_fact(db, id).map_err(err)?;
        if f.scope().owner != owner
            || f.scope().catalog != d.catalog
            || f.scope().entity != d.instrument
            || f.recorded_ms() > known
            || !matches!(&f, ValuationFact::Publication(_))
        {
            return Err("仅可引用本身份同证券已有正式估值".into());
        }
        valuations.push(f)
    }
    let opportunity = if let Some(id) = &d.opportunity_id {
        if !nanfeng_core::identity::valid_id(id) {
            return Err("机会观察标识无效".into());
        }
        let request = OpportunityRequest {
                scope: nanfeng_core::research::ResearchScope {
                    owner: owner.to_owned(),
                    catalog: d.catalog.clone(),
                    entity: d.instrument.clone(),
                },
                observation_id: id.clone(),
                as_of_ms: known,
            };
        let report = if let Some(frozen) = frozen_opportunity {
            if frozen.request != request {
                return Err("冻结机会报告范围或时点不符".into());
            }
            frozen.clone()
        } else {
            crate::valuation::report_at(db, &request)
                .map_err(|_| "机会观察不可读、身份范围不符或晚于决定知识截止")?
        };
        let observed = crate::valuation::load_fact(db, id)
            .map_err(|_| "精确机会观察不可读")?;
        if !matches!(observed, ValuationFact::Observation(ref o) if *o == report.observation) {
            return Err("冻结机会观察与加密库原事实不一致".into());
        }
        if report.observation.recorded_ms > known
            || report.observation.observed_ms > at
            || !d.valuation_ids.contains(&report.valuation.id)
            || !valuations.iter().any(|fact| matches!(fact, ValuationFact::Publication(p)
                if p.id == report.valuation.id
                && nanfeng_core::research::fingerprint(p) == report.valuation.fingerprint
                && p.calculation == report.calculation))
        {
            return Err("机会观察须绑定决定中同证券、当时已知的精确正式估值".into());
        }
        Some(report)
    } else {
        if frozen_opportunity.is_some() {
            return Err("冻结机会报告缺少观察归属".into());
        }
        None
    };
    let fingerprint = if let Some(report) = &opportunity {
        hash(&(&financial, &listing, &position, &trades, &research, &valuations, report))?
    } else {
        // Keep existing frozen decisions byte-for-byte compatible.
        hash(&(&financial, &listing, &position, &trades, &research, &valuations))?
    };
    Ok(Sources {
        financial: Some(financial),
        listing: Some(listing),
        position,
        trades,
        research,
        valuations,
        opportunity,
        fingerprint,
        ordinary: None,
    })
}
fn parent<'a>(d: &Draft, h: &'a [Frozen]) -> Result<Option<&'a Frozen>, String> {
    let Some(id) = &d.parent else { return Ok(None) };
    let p = h.iter().find(|f| &f.id == id).ok_or("原决定不存在")?;
    if h.iter().any(|f| f.root == p.root && f.version > p.version) {
        return Err("已有新版本，请从末版修订".into());
    }
    if (
        &p.draft.account,
        &p.draft.catalog,
        &p.draft.instrument,
        &p.draft.body.currency,
        &p.draft.body.listing,
        p.draft.body.listing_revision,
    ) != (
        &d.account,
        &d.catalog,
        &d.instrument,
        &d.body.currency,
        &d.body.listing,
        d.body.listing_revision,
    ) {
        return Err("同一决定链不得切换账户、证券、币种或上市线".into());
    }
    Ok(Some(p))
}
fn history(db: &EncryptedDatabase, owner: &str) -> Result<Vec<Frozen>, String> {
    if !exists(db, "investment_decisions")? {
        return Ok(vec![]);
    }
    let rows:Vec<(String,String,String,u32,Option<String>,Vec<u8>,String)>=db.read(|cn|cn.prepare("SELECT id,owner,root,version,parent,body,sha256 FROM investment_decisions ORDER BY rowid")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))?.collect()).map_err(err)?;
    let mut h: Vec<Frozen> = vec![];
    for (id, binding, root, version, prior, b, sha) in rows {
        let f: Frozen = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
        if f.id != id
            || binding != owner
            || f.owner != owner
            || f.root != root
            || f.version != version
            || f.draft.parent != prior
            || bytes(&f)? != b
            || bytes_hash(&b) != sha
            || f.author != "human"
            || f.created_ms < f.sources.financial.as_ref().ok_or("身份决定缺少金融快照")?.query.known_ms
            || f.created_ms > MAX_TIME_MS
        {
            return Err("决定版本或身份绑定损坏".into());
        }
        let p = parent(&f.draft, &h)?;
        if p.map_or(f.id != f.root || f.version != 1, |p| {
            f.root != p.root || f.version != p.version + 1 || f.created_ms < p.created_ms
        }) {
            return Err("决定版本链损坏".into());
        }
        let financial = f.sources.financial.as_ref().ok_or("身份决定缺少金融快照")?;
        let q = &financial.query;
        if bytes(&sources(
            db,
            owner,
            &f.draft,
            q.known_ms,
            &financial.cursor,
            f.sources.opportunity.as_ref(),
        )?)? != bytes(&f.sources)?
        {
            return Err("决定原快照或精确引用重放不一致".into());
        }
        h.push(f);
    }
    Ok(h)
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    let h = history(db, owner)?;
    let links = links::history(db, owner, &h)?;
    let fund_links = fund_links::history(db, owner, &h)?;
    if h.is_empty() && links.is_empty() && fund_links.is_empty() {
        Ok(vec![])
    } else if fund_links.is_empty() {
        // Keep the pre-fund-link audit bytes stable for existing workspaces.
        bytes(&("typed-investment-decisions-v1", h, links))
    } else {
        bytes(&("typed-investment-decisions-v2", h, links, fund_links))
    }
}
impl<K: KeyRepository> Ledger<K> {
    pub fn typed_decision_history(&mut self) -> Result<Vec<Frozen>, String> {
        history(self.vault.database(), &self.owner)
    }
    pub fn typed_decision_listings(
        &mut self,
        catalog: &str,
    ) -> Result<Vec<ListingVersion>, String> {
        self.vault
            .database()
            .read(|cn| {
                Ok(crate::securities::load_book(cn, catalog)
                    .map(|b| b.snapshot().listing_versions)
                    .map_err(err))
            })
            .map_err(err)?
    }
    pub fn prepare_typed_decision(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        let h = history(self.vault.database(), &self.owner)?;
        let prior = parent(&draft, &h)?;
        if prior.is_some_and(|p| p.created_ms > now) {
            return Err("修订时点早于原版".into());
        }
        let cursor = financial::capture(self.vault.database(), &self.owner, false)?;
        let sources = sources(self.vault.database(), &self.owner, &draft, now, &cursor, None)?;
        let staged_purchase_budget = core::staged_purchase::budgets(&draft.body)?;
        Ok(Preview {
            token: id()?,
            owner: self.owner.clone(),
            prepared_ms: now,
            draft,
            sources,
            staged_purchase_budget,
        })
    }
    pub fn finish_typed_decision(
        &mut self,
        p: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<Option<Frozen>, String> {
        self.financial_writable()?;
        if p.owner != self.owner
            || p.prepared_ms < 1
            || now < p.prepared_ms
            || now > MAX_TIME_MS
            || now - p.prepared_ms > 300000
        {
            return Err("决定预览身份、时点或有效期无效".into());
        }
        if !publish {
            return Ok(None);
        }
        if p.staged_purchase_budget != core::staged_purchase::budgets(&p.draft.body)? {
            return Err("分批预算预览与本人规则不一致，请重新预览".into());
        }
        let h = history(self.vault.database(), &self.owner)?;
        let prior = parent(&p.draft, &h)?;
        let cursor = financial::capture(self.vault.database(), &self.owner, false)?;
        if bytes(&cursor)? != bytes(&p.sources.financial.as_ref().ok_or("身份决定缺少金融快照")?.cursor)?
            || bytes(&sources(
                self.vault.database(),
                &self.owner,
                &p.draft,
                p.prepared_ms,
                &cursor,
                None,
            )?)? != bytes(&p.sources)?
        {
            return Err("财务前缀或决定资料已变化，请重新预览".into());
        }
        let id = id()?;
        let f = Frozen {
            id: id.clone(),
            owner: self.owner.clone(),
            root: prior.map_or(id, |p| p.root.clone()),
            version: prior.map_or(1, |p| p.version + 1),
            created_ms: now,
            author: "human".into(),
            draft: p.draft.clone(),
            sources: p.sources.clone(),
        };
        let b = bytes(&f)?;
        self.vault.database().write(|tx|{if !financial::cursor_matches(tx,&f.owner,&cursor)?{return Err(rusqlite::Error::InvalidQuery.into())}if let Some(prior)=&f.draft.parent{let latest:String=tx.query_row("SELECT id FROM investment_decisions WHERE root=?1 ORDER BY version DESC LIMIT 1",[&f.root],|r|r.get(0))?;if &latest!=prior{return Err(rusqlite::Error::InvalidQuery.into())}}tx.execute("INSERT INTO investment_decisions VALUES(?1,?2,?3,?4,?5,?6,?7)",params![f.id,f.owner,f.root,f.version,f.draft.parent,b,bytes_hash(&b)])?;Ok(())}).map_err(err)?;
        Ok(Some(f))
    }
}
