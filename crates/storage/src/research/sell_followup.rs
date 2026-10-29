#[path = "sell_price.rs"]
pub mod price;
#[path = "sell_followup/total_return.rs"]
pub mod total_return;
// Immutable sell-followup plans and human reports; candidates are deterministic projections.
use super::decisions::links::review as execution;
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::Ledger,
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    research::{DecisionStage, bytes_hash, decisions::Action, sell_followup as core},
    trade_executions::{TradeExecution, TradeSide},
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
pub const SCHEMA: &str = include_str!("sell_followup.sql");
pub const LIFECYCLE_SCHEMA: &str = include_str!("sell_followup_lifecycle.sql");
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn bytes<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(err)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanDraft {
    pub decision_id: String,
    pub trade_id: String,
    pub body: core::PlanBody,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportDraft {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<price::Selection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_return: Option<total_return::Selection>,
    pub plan_id: String,
    pub months: u8,
    pub parent: Option<String>,
    pub review_id: Option<String>,
    pub body: core::ReportBody,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub id: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub created_ms: i64,
    pub algorithm: String,
    pub draft: PlanDraft,
    pub source: Box<execution::Snapshot>,
    pub dues: Vec<core::Due>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<PlanRevision>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlanRevision {
    pub parent: String,
    pub root: String,
    pub version: u32,
    pub reason: String,
    pub current_prefix: execution::Prefix,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlanCancellation {
    pub id: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub created_ms: i64,
    pub parent: String,
    pub root: String,
    pub version: u32,
    pub plan_id: String,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportSources {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<Box<price::Bundle>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_return: Option<Box<total_return::Bundle>>,
    pub execution: Box<execution::Snapshot>,
    pub review: Option<Box<super::reviews::Frozen>>,
    pub anchor_active: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub id: String,
    pub owner: String,
    pub candidate_id: String,
    pub version: u32,
    pub prepared_ms: i64,
    pub created_ms: i64,
    pub draft: ReportDraft,
    pub sources: Box<ReportSources>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Fact {
    Plan(Box<Plan>),
    Cancelled(Box<PlanCancellation>),
    Report(Box<Report>),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Prepared {
    PlanRevision {
        parent: String,
        body: core::PlanBody,
        reason: String,
        current_prefix: execution::Prefix,
        plan: Box<Plan>,
        dues: Vec<core::Due>,
    },
    Cancel {
        parent: String,
        reason: String,
    },
    Plan {
        draft: PlanDraft,
        source: Box<execution::Snapshot>,
        dues: Vec<core::Due>,
    },
    Report {
        draft: ReportDraft,
        sources: Box<ReportSources>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preview {
    pub token: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub cursor: i64,
    pub prepared: Prepared,
}
#[derive(Clone, Debug, Serialize)]
pub struct Candidate {
    pub id: String,
    pub plan_id: String,
    pub due: core::Due,
    pub status: String,
    pub anchor_active: bool,
    pub report_id: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub now_ms: i64,
    pub plans: Vec<Plan>,
    pub plan_states: Vec<PlanState>,
    pub cancellations: Vec<PlanCancellation>,
    pub reports: Vec<Report>,
    pub candidates: Vec<Candidate>,
}
#[derive(Clone, Debug, Serialize)]
pub struct PlanState {
    pub plan_id: String,
    pub root: String,
    pub head: String,
    pub version: u32,
    pub status: String,
}
fn plan_root(p: &Plan) -> &str {
    p.revision
        .as_ref()
        .map_or(p.id.as_str(), |r| r.root.as_str())
}
fn plan_version(p: &Plan) -> u32 {
    p.revision.as_ref().map_or(1, |r| r.version)
}
fn state(
    plans: &[Plan],
    cancellations: &[PlanCancellation],
    id: &str,
) -> Result<PlanState, String> {
    let p = plans.iter().find(|p| p.id == id).ok_or("卖后计划不存在")?;
    let root = plan_root(p);
    let latest = plans
        .iter()
        .filter(|p| plan_root(p) == root)
        .max_by_key(|p| plan_version(p))
        .ok_or("计划链为空")?;
    let cancelled = cancellations
        .iter()
        .filter(|c| c.root == root)
        .max_by_key(|c| c.version)
        .filter(|c| c.version > plan_version(latest));
    Ok(PlanState {
        plan_id: p.id.clone(),
        root: root.into(),
        head: cancelled.map_or_else(|| latest.id.clone(), |c| c.id.clone()),
        version: cancelled.map_or(plan_version(latest), |c| c.version),
        status: if p.id != latest.id {
            "superseded"
        } else if cancelled.is_some() {
            "cancelled"
        } else {
            "active"
        }
        .into(),
    })
}
fn head<'a>(
    plans: &'a [Plan],
    cancellations: &[PlanCancellation],
    parent: &str,
    now: i64,
) -> Result<(&'a Plan, PlanState), String> {
    for p in plans {
        let s = state(plans, cancellations, &p.id)?;
        if s.head == parent && s.status != "superseded" {
            let at = cancellations
                .iter()
                .find(|c| c.id == parent)
                .map_or(p.created_ms, |c| c.created_ms);
            if at > now {
                return Err("计划父状态来自未来".into());
            }
            return Ok((p, s));
        }
    }
    Err("请从计划当前状态追加修订或撤销".into())
}
fn unique(
    plans: &[Plan],
    cancellations: &[PlanCancellation],
    trade: &str,
    except: Option<&str>,
) -> Result<(), String> {
    for p in plans {
        if except != Some(plan_root(p))
            && p.draft.trade_id == trade
            && state(plans, cancellations, &p.id)?.status == "active"
        {
            return Err("该规范成交已有有效跟踪计划".into());
        }
    }
    Ok(())
}
fn reason(s: &str) -> Result<(), String> {
    if s.trim().is_empty() || s.len() > 12288 {
        Err("请填写有效的计划纠错或撤销理由".into())
    } else {
        Ok(())
    }
}
fn current_prefix(
    db: &EncryptedDatabase,
    owner: &str,
    p: &Plan,
    now: i64,
) -> Result<execution::Prefix, String> {
    Ok(execution::capture(db, owner, &p.draft.decision_id, now, None, 0, now, &[])?.prefix)
}
fn revision_check(
    db: &EncryptedDatabase,
    owner: &str,
    plans: &[Plan],
    cancellations: &[PlanCancellation],
    parent: &str,
    body: &core::PlanBody,
    why: &str,
    now: i64,
    prefix: &execution::Prefix,
) -> Result<(Plan, PlanState), String> {
    reason(why)?;
    core::validate_plan(body)?;
    let (p, s) = head(plans, cancellations, parent, now)?;
    unique(plans, cancellations, &p.draft.trade_id, Some(&s.root))?;
    if prefix.known_ms != now {
        return Err("修订当前执行时点无效".into());
    }
    let current = execution::capture(
        db,
        owner,
        &p.draft.decision_id,
        now,
        Some(prefix),
        0,
        now,
        &[],
    )?;
    if s.status == "cancelled"
        && !current
            .execution
            .current_trade_ids
            .contains(&p.draft.trade_id)
    {
        return Err("恢复计划须有当前有效规范卖出关联".into());
    }
    // Exact original source is immutable; this replay also validates its canonical anchor.
    let source = plan_source(
        db,
        owner,
        &p.draft,
        p.source.prefix.known_ms,
        Some(&p.source),
    )?;
    if bytes(&source)? != bytes(&p.source)? {
        return Err("原卖出来源损坏".into());
    }
    Ok((p.clone(), s))
}
fn clock(prepared: i64, now: i64) -> Result<(), String> {
    if prepared < 0 || now < prepared || now > 253402300799999 || now - prepared > 300000 {
        Err("跟踪预览时点无效或已过期".into())
    } else {
        Ok(())
    }
}
fn cursor(db: &EncryptedDatabase) -> Result<i64, String> {
    db.read(|cn| {
        cn.query_row(
            "SELECT COALESCE(max(rowid),0) FROM sell_followups",
            [],
            |r| r.get(0),
        )
    })
    .map_err(err)
}
fn anchor<'a>(s: &'a execution::Snapshot, id: &str) -> Result<&'a TradeExecution, String> {
    s.links
        .iter()
        .flat_map(|l| &l.trades)
        .find(|t| t.source.trade.id == id)
        .map(|t| &t.source.trade)
        .ok_or_else(|| "缺少精确卖出成交来源".into())
}
fn plan_source(
    db: &EncryptedDatabase,
    owner: &str,
    d: &PlanDraft,
    now: i64,
    p: Option<&execution::Snapshot>,
) -> Result<Box<execution::Snapshot>, String> {
    core::validate_plan(&d.body)?;
    let known = p.map_or(now, |snapshot| snapshot.prefix.known_ms);
    let s = Box::new(execution::capture_snapshot(
        db,
        owner,
        &d.decision_id,
        now,
        p,
        0,
        known,
        &[],
    )?);
    if !matches!(s.decision.draft.body.stage, DecisionStage::Decision)
        || !matches!(s.decision.draft.body.action, Action::Sell | Action::Reduce)
        || !s.execution.current_trade_ids.contains(&d.trade_id)
    {
        return Err("只可跟踪精确卖出/减仓决定的当前有效关联成交".into());
    }
    let t = anchor(&s, &d.trade_id)?;
    if t.side != TradeSide::Sell || t.reverses.is_some() {
        return Err("跟踪锚点不是规范卖出".into());
    }
    core::schedule(t.trade_ms, d.body.offset_minutes)?;
    Ok(s)
}
fn report_source(
    db: &EncryptedDatabase,
    owner: &str,
    plan: &Plan,
    d: &ReportDraft,
    now: i64,
    p: Option<&execution::Snapshot>,
    frozen_total_return: Option<&total_return::Bundle>,
) -> Result<Box<ReportSources>, String> {
    let known = p.map_or(now, |snapshot| snapshot.prefix.known_ms);
    let s = Box::new(execution::capture_snapshot(
        db,
        owner,
        &plan.draft.decision_id,
        now,
        p,
        0,
        known,
        &[],
    )?);
    let review = if let Some(id) = &d.review_id {
        let f = super::reviews::load_frozen(db, owner, id)?;
        if f.created_ms > known || !f.draft.decision_ids.contains(&plan.draft.decision_id) {
            return Err("补充复盘必须已确认且包含原精确决定".into());
        }
        Some(Box::new(f))
    } else {
        None
    };
    let price = if let Some(selection) = &d.price {
        let due = plan
            .dues
            .iter()
            .find(|x| x.months == d.months)
            .ok_or("报告期限无效")?;
        if selection.spec.end_ms != due.due_ms {
            return Err("到期报告价格共同截止必须等于候选到期时点".into());
        }
        Some(price::capture(db, owner, plan, selection, known)?)
    } else {
        None
    };
    if let (Some(price), Some(total_return)) = (&d.price, &d.total_return) {
        if price.spec.known_ms != total_return.known_ms {
            return Err("价格观察与总收益知识截止不一致".into());
        }
    }
    let total_return = match (&d.total_return, frozen_total_return) {
        (None, None) => None,
        (Some(selection), None) => Some(total_return::capture(db, owner, plan, selection, known)?),
        (Some(selection), Some(frozen)) => Some(total_return::replay(
            db, owner, plan, selection, frozen, known,
        )?),
        (None, Some(_)) => return Err("修订不能移除已冻结总收益来源".into()),
    };
    Ok(Box::new(ReportSources {
        price,
        total_return,
        anchor_active: s.execution.current_trade_ids.contains(&plan.draft.trade_id),
        execution: s,
        review,
    }))
}
fn lineage<'a>(
    d: &ReportDraft,
    plans: &'a [Plan],
    reports: &'a [Report],
    cancellations: &[PlanCancellation],
    now: i64,
) -> Result<(&'a Plan, String, u32), String> {
    let p = plans
        .iter()
        .find(|p| p.id == d.plan_id)
        .ok_or("跟踪计划不存在")?;
    if d.parent.is_none() && state(plans, cancellations, &p.id)?.status != "active" {
        return Err("历史或已撤销计划不能新增初次报告".into());
    }
    let due = p
        .dues
        .iter()
        .find(|x| x.months == d.months)
        .ok_or("不支持的跟踪期限")?;
    core::validate_report(&d.body, due.due_ms, now)?;
    let id = core::candidate_id(&p.id, d.months)?;
    let latest = reports
        .iter()
        .filter(|r| r.candidate_id == id)
        .max_by_key(|r| r.version);
    if d.parent.as_deref() != latest.map(|r| r.id.as_str()) {
        return Err("请从当前确认报告追加修订；候选不可重复确认".into());
    }
    if latest.is_some_and(|r| {
        r.created_ms > now
            || r.draft.review_id.is_some() && r.draft.review_id != d.review_id
            || r.draft.price.is_some() && d.price.is_none()
            || r.draft.total_return.is_some() && d.total_return.is_none()
    }) {
        return Err("修订时点无效或移除了原补充复盘".into());
    }
    Ok((p, id, latest.map_or(1, |r| r.version + 1)))
}
fn history(
    db: &EncryptedDatabase,
    owner: &str,
) -> Result<(Vec<Plan>, Vec<Report>, Vec<PlanCancellation>), String> {
    let exists: bool = db
        .read(|cn| {
            cn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='sell_followups')",
                [],
                |r| r.get(0),
            )
        })
        .map_err(err)?;
    if !exists {
        return Ok((vec![], vec![], vec![]));
    }
    let rows:Vec<(String,String,String,u32,Option<String>,Vec<u8>,String)>=db.read(|cn|cn.prepare("SELECT id,owner,root,version,trade_id,body,sha256 FROM sell_followups ORDER BY rowid")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))?.collect()).map_err(err)?;
    let mut plans: Vec<Plan> = vec![];
    let mut reports: Vec<Report> = vec![];
    let mut cancellations: Vec<PlanCancellation> = vec![];
    for (id, binding, root, version, trade, b, h) in rows {
        let f: Fact = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
        if binding != owner || bytes(&f)? != b || bytes_hash(&b) != h {
            return Err("卖后跟踪正文或身份损坏".into());
        }
        match f {
            Fact::Plan(p) => {
                clock(p.prepared_ms, p.created_ms)?;
                if p.id != id
                    || p.owner != owner
                    || trade.as_ref() != Some(&p.draft.trade_id)
                    || p.algorithm != core::ALGORITHM
                {
                    return Err("卖后计划绑定损坏".into());
                }
                if let Some(r) = &p.revision {
                    let (old, s) = revision_check(
                        db,
                        owner,
                        &plans,
                        &cancellations,
                        &r.parent,
                        &p.draft.body,
                        &r.reason,
                        p.prepared_ms,
                        &r.current_prefix,
                    )?;
                    if r.root != s.root
                        || r.version != s.version + 1
                        || root != r.root
                        || version != r.version - 1
                        || old.draft.trade_id != p.draft.trade_id
                        || old.draft.decision_id != p.draft.decision_id
                        || bytes(&old.source)? != bytes(&p.source)?
                    {
                        return Err("卖后计划版本绑定损坏".into());
                    }
                } else {
                    if root != id || version != 0 || p.source.prefix.known_ms != p.prepared_ms {
                        return Err("初始计划绑定损坏".into());
                    }
                    unique(&plans, &cancellations, &p.draft.trade_id, None)?;
                }
                let source = plan_source(
                    db,
                    owner,
                    &p.draft,
                    p.source.prefix.known_ms,
                    Some(&p.source),
                )?;
                if bytes(&source)? != bytes(&p.source)?
                    || core::schedule(
                        anchor(&source, &p.draft.trade_id)?.trade_ms,
                        p.draft.body.offset_minutes,
                    )? != p.dues
                {
                    return Err("卖后原来源重放不一致".into());
                }
                plans.push(*p);
            }
            Fact::Cancelled(c) => {
                clock(c.prepared_ms, c.created_ms)?;
                reason(&c.reason)?;
                let (p, s) = head(&plans, &cancellations, &c.parent, c.prepared_ms)?;
                if c.id != id
                    || c.owner != owner
                    || c.root != s.root
                    || root != s.root
                    || c.version != s.version + 1
                    || version != c.version - 1
                    || c.plan_id != p.id
                    || s.status != "active"
                    || trade.is_some()
                {
                    return Err("卖后计划撤销绑定损坏".into());
                }
                cancellations.push(*c);
            }
            Fact::Report(r) => {
                clock(r.prepared_ms, r.created_ms)?;
                let (p, candidate, v) =
                    lineage(&r.draft, &plans, &reports, &cancellations, r.prepared_ms)?;
                if r.id != id
                    || r.owner != owner
                    || root != candidate
                    || r.candidate_id != candidate
                    || r.version != v
                    || version != v
                    || trade.is_some()
                    || r.sources.execution.prefix.known_ms != r.prepared_ms
                {
                    return Err("卖后报告版本损坏".into());
                }
                let source = report_source(
                    db,
                    owner,
                    p,
                    &r.draft,
                    r.prepared_ms,
                    Some(&r.sources.execution),
                    r.sources.total_return.as_deref(),
                )?;
                if bytes(&source)? != bytes(&r.sources)? {
                    return Err("卖后报告原来源重放不一致".into());
                }
                reports.push(*r);
            }
        }
    }
    Ok((plans, reports, cancellations))
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    let h = history(db, owner)?;
    if h.0.is_empty() && h.1.is_empty() && h.2.is_empty() {
        Ok(vec![])
    } else {
        if h.2.is_empty() {
            bytes(&(core::ALGORITHM, (&h.0, &h.1)))
        } else {
            bytes(&(core::ALGORITHM, "sell-plan-lifecycle-v1", h))
        }
    }
}
impl<K: KeyRepository> Ledger<K> {
    pub fn sell_followup_view(&mut self, now: i64) -> Result<View, String> {
        clock(now, now)?;
        let (plans, reports, cancellations) = history(self.vault.database(), &self.owner)?;
        let mut candidates = vec![];
        for p in &plans {
            let s = execution::capture(
                self.vault.database(),
                &self.owner,
                &p.draft.decision_id,
                now,
                None,
                0,
                now,
                &[],
            )?;
            let active = s.execution.current_trade_ids.contains(&p.draft.trade_id);
            for due in &p.dues {
                let id = core::candidate_id(&p.id, due.months)?;
                let report = reports
                    .iter()
                    .filter(|r| r.candidate_id == id)
                    .max_by_key(|r| r.version);
                candidates.push(Candidate {
                    id,
                    plan_id: p.id.clone(),
                    due: due.clone(),
                    status: if report.is_some() {
                        "confirmed"
                    } else if now < due.due_ms {
                        "pending"
                    } else {
                        "due"
                    }
                    .into(),
                    anchor_active: active,
                    report_id: report.map(|r| r.id.clone()),
                });
            }
        }
        let plan_states = plans
            .iter()
            .map(|p| state(&plans, &cancellations, &p.id))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(View {
            plan_states,
            cancellations,
            now_ms: now,
            plans,
            reports,
            candidates,
        })
    }
    pub fn prepare_sell_plan_revision(
        &mut self,
        parent: &str,
        body: core::PlanBody,
        reason: String,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        let h = history(self.vault.database(), &self.owner)?;
        let (plan, _) = head(&h.0, &h.2, parent, now)?;
        let prefix = current_prefix(self.vault.database(), &self.owner, plan, now)?;
        revision_check(
            self.vault.database(),
            &self.owner,
            &h.0,
            &h.2,
            parent,
            &body,
            &reason,
            now,
            &prefix,
        )?;
        Ok(Preview {
            token: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            cursor: cursor(self.vault.database())?,
            prepared: Prepared::PlanRevision {
                parent: parent.into(),
                plan: Box::new(plan.clone()),
                dues: core::schedule(
                    anchor(&plan.source, &plan.draft.trade_id)?.trade_ms,
                    body.offset_minutes,
                )?,
                body,
                reason,
                current_prefix: prefix,
            },
        })
    }
    pub fn prepare_sell_plan_cancel(
        &mut self,
        parent: &str,
        reason: String,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        self::reason(&reason)?;
        let h = history(self.vault.database(), &self.owner)?;
        let (_, s) = head(&h.0, &h.2, parent, now)?;
        if s.status != "active" {
            return Err("计划已撤销".into());
        }
        Ok(Preview {
            token: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            cursor: cursor(self.vault.database())?,
            prepared: Prepared::Cancel {
                parent: parent.into(),
                reason,
            },
        })
    }
    pub fn prepare_sell_plan(&mut self, draft: PlanDraft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        let h = history(self.vault.database(), &self.owner)?;
        unique(&h.0, &h.2, &draft.trade_id, None)?;
        let source = plan_source(self.vault.database(), &self.owner, &draft, now, None)?;
        let dues = core::schedule(
            anchor(&source, &draft.trade_id)?.trade_ms,
            draft.body.offset_minutes,
        )?;
        Ok(Preview {
            token: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            cursor: cursor(self.vault.database())?,
            prepared: Prepared::Plan {
                draft,
                source,
                dues,
            },
        })
    }
    pub fn prepare_sell_report(&mut self, draft: ReportDraft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        let h = history(self.vault.database(), &self.owner)?;
        let (p, _, _) = lineage(&draft, &h.0, &h.1, &h.2, now)?;
        let sources = report_source(
            self.vault.database(),
            &self.owner,
            p,
            &draft,
            now,
            None,
            None,
        )?;
        Ok(Preview {
            token: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            cursor: cursor(self.vault.database())?,
            prepared: Prepared::Report { draft, sources },
        })
    }
    pub fn finish_sell_followup(
        &mut self,
        p: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<Option<Fact>, String> {
        self.financial_writable()?;
        clock(p.prepared_ms, now)?;
        if p.owner != self.owner {
            return Err("跟踪预览身份错误".into());
        }
        if !publish {
            return Ok(None);
        }
        if cursor(self.vault.database())? != p.cursor {
            return Err("跟踪来源已变化".into());
        }
        let h = history(self.vault.database(), &self.owner)?;
        let id = KeyId::generate().map_err(err)?.to_string();
        let (f, root, version, trade, prefix) = match &p.prepared {
            Prepared::PlanRevision {
                parent,
                body,
                reason,
                current_prefix: prefix,
                plan: frozen_plan,
                dues: preview_dues,
            } => {
                let (old, s) = revision_check(
                    self.vault.database(),
                    &self.owner,
                    &h.0,
                    &h.2,
                    parent,
                    body,
                    reason,
                    p.prepared_ms,
                    prefix,
                )?;
                if bytes(&current_prefix(
                    self.vault.database(),
                    &self.owner,
                    &old,
                    p.prepared_ms,
                )?)? != bytes(prefix)?
                {
                    return Err("当前执行来源已变化".into());
                }
                let mut draft = old.draft.clone();
                draft.body = body.clone();
                let dues = core::schedule(
                    anchor(&old.source, &draft.trade_id)?.trade_ms,
                    body.offset_minutes,
                )?;
                if bytes(&old)? != bytes(frozen_plan)? || &dues != preview_dues {
                    return Err("卖后计划预览来源不一致".into());
                }
                let trade = Some(draft.trade_id.clone());
                (
                    Fact::Plan(Box::new(Plan {
                        id: id.clone(),
                        owner: self.owner.clone(),
                        prepared_ms: p.prepared_ms,
                        created_ms: now,
                        algorithm: core::ALGORITHM.into(),
                        draft,
                        source: old.source.clone(),
                        dues,
                        revision: Some(PlanRevision {
                            parent: parent.clone(),
                            root: s.root.clone(),
                            version: s.version + 1,
                            reason: reason.clone(),
                            current_prefix: prefix.clone(),
                        }),
                    })),
                    s.root,
                    s.version,
                    trade,
                    Some(prefix.clone()),
                )
            }
            Prepared::Cancel {
                parent,
                reason: why,
            } => {
                reason(why)?;
                let (old, s) = head(&h.0, &h.2, parent, p.prepared_ms)?;
                if s.status != "active" {
                    return Err("计划已撤销".into());
                }
                (
                    Fact::Cancelled(Box::new(PlanCancellation {
                        id: id.clone(),
                        owner: self.owner.clone(),
                        prepared_ms: p.prepared_ms,
                        created_ms: now,
                        parent: parent.clone(),
                        root: s.root.clone(),
                        version: s.version + 1,
                        plan_id: old.id.clone(),
                        reason: why.clone(),
                    })),
                    s.root,
                    s.version,
                    None,
                    None,
                )
            }
            Prepared::Plan {
                draft,
                source,
                dues,
            } => {
                unique(&h.0, &h.2, &draft.trade_id, None)?;
                let current = plan_source(
                    self.vault.database(),
                    &self.owner,
                    draft,
                    p.prepared_ms,
                    None,
                )?;
                if bytes(&current)? != bytes(source)?
                    || &core::schedule(
                        anchor(source, &draft.trade_id)?.trade_ms,
                        draft.body.offset_minutes,
                    )? != dues
                {
                    return Err("卖出来源已变化".into());
                }
                (
                    Fact::Plan(Box::new(Plan {
                        id: id.clone(),
                        owner: self.owner.clone(),
                        prepared_ms: p.prepared_ms,
                        created_ms: now,
                        algorithm: core::ALGORITHM.into(),
                        draft: draft.clone(),
                        source: source.clone(),
                        dues: dues.clone(),
                        revision: None,
                    })),
                    id.clone(),
                    0,
                    Some(draft.trade_id.clone()),
                    Some(source.prefix.clone()),
                )
            }
            Prepared::Report { draft, sources } => {
                let (plan, candidate, v) = lineage(draft, &h.0, &h.1, &h.2, p.prepared_ms)?;
                let current = report_source(
                    self.vault.database(),
                    &self.owner,
                    plan,
                    draft,
                    p.prepared_ms,
                    None,
                    None,
                )?;
                if bytes(&current)? != bytes(sources)? {
                    return Err("复盘执行来源已变化".into());
                }
                (
                    Fact::Report(Box::new(Report {
                        id: id.clone(),
                        owner: self.owner.clone(),
                        candidate_id: candidate.clone(),
                        version: v,
                        prepared_ms: p.prepared_ms,
                        created_ms: now,
                        draft: draft.clone(),
                        sources: sources.clone(),
                    })),
                    candidate,
                    v,
                    None,
                    Some(sources.execution.prefix.clone()),
                )
            }
        };
        let b = bytes(&f)?;
        self.vault
            .database()
            .write(|tx| {
                let current: i64 = tx.query_row(
                    "SELECT COALESCE(max(rowid),0) FROM sell_followups",
                    [],
                    |r| r.get(0),
                )?;
                if current != p.cursor
                    || prefix
                        .as_ref()
                        .map(|prefix| execution::matches(tx, prefix))
                        .transpose()?
                        .is_some_and(|ok| !ok)
                {
                    return Err(rusqlite::Error::InvalidQuery.into());
                }
                tx.execute(
                    "INSERT INTO sell_followups VALUES(?1,?2,?3,?4,?5,?6,?7)",
                    params![id, self.owner, root, version, trade, b, bytes_hash(&b)],
                )?;
                Ok(())
            })
            .map_err(err)?;
        Ok(Some(f))
    }
}
