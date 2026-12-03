//! Public research adapter inside the canonical decision owner; never opens a ledger.
use super::*;
use crate::ordinary_research::{Store, Security};
use nanfeng_core::research::{ResearchScope, fingerprint};
use nanfeng_core::securities::IdentitySnapshot;
use rusqlite::{Connection, TransactionBehavior, OptionalExtension};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source { pub scope: ResearchScope, pub security: Security, pub known_ms: i64 }

fn source(cn: &Connection, scope: &ResearchScope, security: &Security, book: &IdentitySnapshot, d: &Draft, known: i64, frozen_opportunity: Option<&OpportunityReport>) -> Result<Sources, String> {
    let at = d.decision_ms.unwrap_or(known);
    if at < 1 || at > known || known > MAX_TIME_MS || !d.account.is_empty()
        || d.catalog != scope.catalog || d.instrument != scope.entity
        || d.body.currency != security.currency {
        return Err("普通决定范围、币种或时点不符；私人账户须走资产授权入口".into());
    }
    core::validate_ordinary_body(&d.body, at)?;
    let research_all = crate::research::history_with_book(cn, scope, book).map_err(err)?.into_iter().map(|(_,f)|f).filter(|f| f.recorded_ms() <= known).collect::<Vec<_>>();
    let valuation_all = crate::ordinary_valuation::read_validated_facts(cn, scope, book)?
        .into_iter().filter(|f| f.recorded_ms() <= known).collect::<Vec<_>>();
    let mut ids = BTreeSet::new();
    let mut research = Vec::new();
    let mut valuations = Vec::new();
    for id in &d.research_ids {
        if !ids.insert(("r", id)) { return Err("研究资料重复".into()); }
        let f = research_all.iter().find(|f| f.id() == id).ok_or("精确研究引用不可读")?;
        if !matches!(f, ResearchFact::Publication(_) | ResearchFact::Evidence(_)) { return Err("仅可引用正式研究或证据".into()); }
        research.push(f.clone());
    }
    for id in &d.valuation_ids {
        if !ids.insert(("v", id)) { return Err("估值资料重复".into()); }
        let f = valuation_all.iter().find(|f| f.id() == id).ok_or("精确估值引用不可读")?;
        if !matches!(f, ValuationFact::Publication(_)) { return Err("仅可引用正式估值".into()); }
        valuations.push(f.clone());
    }
    let opportunity = if let Some(id) = &d.opportunity_id {
        let request=OpportunityRequest { scope: scope.clone(), observation_id: id.clone(), as_of_ms: known };
        let report = if let Some(frozen)=frozen_opportunity {
            if frozen.request!=request{return Err("冻结机会报告范围或时点不符".into());}
            frozen.clone()
        } else {nanfeng_core::valuation::report(&valuation_all, &research_all, book, &request).map_err(err)?};
        if !valuation_all.iter().any(|f|matches!(f,ValuationFact::Observation(o) if *o==report.observation)){return Err("冻结观察与原事实不一致".into());}
        if report.observation.observed_ms > at || report.observation.portfolio_source.is_some()
            || !d.valuation_ids.contains(&report.valuation.id)
            || !valuations.iter().any(|f| matches!(f, ValuationFact::Publication(p)
                if p.id == report.valuation.id && fingerprint(p) == report.valuation.fingerprint && p.calculation == report.calculation)) {
            return Err("普通决定须绑定当时已知的精确观察与正式估值，不能引用私人组合".into());
        }
        Some(report)
    } else { if frozen_opportunity.is_some(){return Err("冻结机会报告缺少观察归属".into());} None };
    let ordinary = Source { scope: scope.clone(), security: security.clone(), known_ms: known };
    let fingerprint = hash(&("ordinary-decision-sources-v1", &ordinary, &research, &valuations, &opportunity))?;
    Ok(Sources { financial: None, listing: None, position: None, trades: vec![], research, valuations, opportunity, fingerprint, ordinary: Some(ordinary) })
}

impl Store {
    pub(crate) fn decision_schema(&mut self) -> Result<(), String> {
        // A decision may precede all valuations; reading its history must not
        // initialize optional valuation tables, including on read-only recovery.
        crate::ordinary_valuation::read_validated_facts(&self.cn,&self.scope,&self.book)?;
        if self.readonly{
            let foreign:i64=self.cn.query_row("SELECT count(*) FROM investment_decisions WHERE owner!=?1",[&self.scope.owner],|r|r.get(0)).map_err(err)?;
            return if foreign==0{Ok(())}else{Err("普通决定存在异范围事实，原资料保留".into())};
        }
        let tx = self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='investment_decisions')", [], |r|r.get(0)).map_err(err)?;
        if !exists { tx.execute_batch(SCHEMA).map_err(err)?; }
        let version:i64=tx.pragma_query_value(None,"user_version",|r|r.get(0)).map_err(err)?;
        if version<3{tx.pragma_update(None, "user_version", 3).map_err(err)?;}
        tx.commit().map_err(err)
    }
    pub fn ordinary_decision_history(&mut self) -> Result<Vec<Frozen>, String> {
        let kind:Option<String>=self.cn.query_row("SELECT type FROM sqlite_schema WHERE name='investment_decisions'",[],|r|r.get(0)).optional().map_err(err)?;
        match kind.as_deref(){None=>return Ok(vec![]),Some("table")=>{},_=>return Err("普通决定结构无效，原资料保留".into())}
        self.decision_schema()?;
        let rows: Vec<(String,String,String,u32,Option<String>,Vec<u8>,String)> = self.cn.prepare("SELECT id,owner,root,version,parent,body,sha256 FROM investment_decisions ORDER BY rowid").map_err(err)?
            .query_map([], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
        let mut history = Vec::new();
        for (id,owner,root,version,prior,raw,sha) in rows {
            let f: Frozen = serde_json::from_slice(&raw).map_err(crate::parser_feedback::readback)?;
            let public = f.sources.ordinary.as_ref().ok_or("普通决定缺少公共来源")?;
            if f.id != id || f.owner != owner || owner != self.scope.owner || f.root != root
                || f.version != version || f.draft.parent != prior || f.author != "human"
                || f.created_ms < public.known_ms || f.created_ms > MAX_TIME_MS
                || bytes(&f)? != raw || bytes_hash(&raw) != sha
                || bytes(&source(&self.cn, &self.scope, &self.security, &self.book, &f.draft, public.known_ms, f.sources.opportunity.as_ref())?)? != bytes(&f.sources)? {
                return Err("普通决定原版本、来源或冻结指纹损坏，原资料保留".into());
            }
            let p = parent(&f.draft, &history)?;
            if p.map_or(f.root != f.id || f.version != 1, |p| f.root != p.root || f.version != p.version + 1 || f.created_ms < p.created_ms) {
                return Err("普通决定版本链损坏".into());
            }
            history.push(f);
        }
        Ok(history)
    }
    pub fn ordinary_decision_prepare(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        let history = self.ordinary_decision_history()?;
        if parent(&draft, &history)?.is_some_and(|p| p.created_ms > now) { return Err("修订时点早于原版".into()); }
        let tx=self.cn.unchecked_transaction().map_err(err)?;
        let sources = source(&tx, &self.scope, &self.security, &self.book, &draft, now, None)?;
        tx.commit().map_err(err)?;
        let staged_purchase_budget = core::staged_purchase::budgets(&draft.body)?;
        Ok(Preview { token: id()?, owner: self.scope.owner.clone(), prepared_ms: now, draft, sources, staged_purchase_budget })
    }
    pub fn ordinary_decision_confirm(&mut self, p: &Preview, confirmed: bool, now: i64) -> Result<Frozen, String> {
        if self.readonly || !confirmed || p.owner != self.scope.owner || p.prepared_ms < 1 || now < p.prepared_ms
            || now > MAX_TIME_MS || now - p.prepared_ms > 300000 { return Err("普通决定预览未确认、过期或范围变化".into()); }
        let history = self.ordinary_decision_history()?;
        let prior = parent(&p.draft, &history)?;
        let tx = self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        if bytes(&source(&tx, &self.scope, &self.security, &self.book, &p.draft, p.prepared_ms, None)?)? != bytes(&p.sources)?
            || p.staged_purchase_budget != core::staged_purchase::budgets(&p.draft.body)? { return Err("普通决定来源或规则变化，请重新预览".into()); }
        // A first decision has no history table. Initialize only in this confirmed
        // transaction, after validating the original sources, so reads/previews
        // remain byte-pure and any failed insert rolls the schema back too.
        let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='investment_decisions')",[],|r|r.get(0)).map_err(err)?;
        if !exists{tx.execute_batch(SCHEMA).map_err(err)?;}
        let version:i64=tx.pragma_query_value(None,"user_version",|r|r.get(0)).map_err(err)?;
        if version<3{tx.pragma_update(None,"user_version",3).map_err(err)?;}
        let id = id()?;
        let f = Frozen { id: id.clone(), owner: self.scope.owner.clone(), root: prior.map_or(id, |p|p.root.clone()), version: prior.map_or(1, |p|p.version + 1), created_ms: now, author: "human".into(), draft: p.draft.clone(), sources: p.sources.clone() };
        let raw = bytes(&f)?;
        if let Some(prior) = &f.draft.parent {
            let latest: String = tx.query_row("SELECT id FROM investment_decisions WHERE root=?1 ORDER BY version DESC LIMIT 1", [&f.root], |r|r.get(0)).map_err(err)?;
            if &latest != prior { return Err("普通决定已出现新版本，请重新预览".into()); }
        }
        tx.execute("INSERT INTO investment_decisions VALUES(?1,?2,?3,?4,?5,?6,?7)", params![f.id,f.owner,f.root,f.version,f.draft.parent,raw,bytes_hash(&raw)]).map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(f)
    }
}
