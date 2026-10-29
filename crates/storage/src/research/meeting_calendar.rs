//! Calendar associations consume immutable period reviews; no financial recomputation.
use crate::{
    credentials::{KeyId, KeyRepository},
    fund_portfolio,
    ledger_workflow::Ledger,
    vault::EncryptedDatabase,
};
use nanfeng_core::research::{bytes_hash, meeting_calendar as core};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub const SCHEMA: &str = include_str!("meeting_calendar.sql");
pub const LIFECYCLE_SCHEMA: &str = include_str!("meeting_calendar_lifecycle.sql");
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn bytes<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(err)
}
fn text(v: &str) -> Result<(), String> {
    if v.trim().is_empty() || v.len() > 12000 || v.contains('\0') {
        Err("会议说明必填且最多12000字节".into())
    } else {
        Ok(())
    }
}
fn clock(p: i64, n: i64) -> Result<(), String> {
    if p < 0 || n < p || n > 253402300799999 || n - p > 300000 {
        Err("会议预览时点无效或已过期".into())
    } else {
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanDraft {
    pub label: String,
    pub scope_id: String,
    pub currency: String,
    pub calendar: core::Spec,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlanRevision {
    pub parent: String,
    pub root: String,
    pub version: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_token: Option<String>,
    pub owner: String,
    pub created_ms: i64,
    pub prepared_ms: i64,
    pub algorithm: String,
    pub draft: PlanDraft,
    pub scope: Box<fund_portfolio::Scope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<PlanRevision>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveDraft {
    pub plan_id: String,
    pub index: u32,
    pub parent: Option<String>,
    pub review_id: String,
    pub summary: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Archive {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_token: Option<String>,
    pub owner: String,
    pub candidate_id: String,
    pub version: u32,
    pub prepared_ms: i64,
    pub created_ms: i64,
    pub draft: ArchiveDraft,
    pub period: core::Period,
    pub review: Box<super::reviews::Frozen>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlanCancellation {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_token: Option<String>,
    pub owner: String,
    pub created_ms: i64,
    pub prepared_ms: i64,
    pub parent: String,
    pub root: String,
    pub version: u32,
    pub plan_id: String,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Fact {
    Plan(Box<Plan>),
    Cancelled(Box<PlanCancellation>),
    Archive(Box<Archive>),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Prepared {
    PlanRevision {
        parent: String,
        draft: PlanDraft,
        scope: Box<fund_portfolio::Scope>,
    },
    Cancel {
        parent: String,
        reason: String,
        plan: Box<Plan>,
    },
    Plan {
        draft: PlanDraft,
        scope: Box<fund_portfolio::Scope>,
    },
    Archive {
        draft: ArchiveDraft,
        period: core::Period,
        review: Box<super::reviews::Frozen>,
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
    pub period: core::Period,
    pub status: String,
    pub backfilled: bool,
    pub archive_id: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Selection {
    pub plan_id: String,
    pub total: u32,
    pub due: u32,
    pub start: u32,
    pub next: Option<u32>,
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
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub now_ms: i64,
    pub plans: Vec<Plan>,
    pub plan_states: Vec<PlanState>,
    pub cancellations: Vec<PlanCancellation>,
    pub archives: Vec<Archive>,
    pub selection: Option<Selection>,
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
    let p = plans.iter().find(|p| p.id == id).ok_or("会议计划不存在")?;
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
    draft: &PlanDraft,
    except: Option<&str>,
) -> Result<(), String> {
    let key = schedule_key(draft)?;
    for p in plans {
        if except == Some(plan_root(p)) {
            continue;
        }
        if state(plans, cancellations, &p.id)?.status == "active" && schedule_key(&p.draft)? == key
        {
            return Err("此范围、币种与频率已有有效日历计划".into());
        }
    }
    Ok(())
}
fn schedule_key(d: &PlanDraft) -> Result<String, String> {
    Ok(bytes_hash(&bytes(&(
        &d.scope_id,
        &d.currency,
        &d.calendar.frequency,
    ))?))
}
fn cursor(db: &EncryptedDatabase) -> Result<i64, String> {
    db.read(|cn| {
        cn.query_row(
            "SELECT COALESCE(max(rowid),0) FROM meeting_calendars",
            [],
            |r| r.get(0),
        )
    })
    .map_err(err)
}
fn scope(
    db: &EncryptedDatabase,
    owner: &str,
    d: &PlanDraft,
    now: i64,
) -> Result<Box<fund_portfolio::Scope>, String> {
    text(&d.label)?;
    text(&d.reason)?;
    if !nanfeng_core::accounts::valid_currency_code(&d.currency) {
        return Err("会议报告币种无效".into());
    }
    core::period(&d.calendar, 0)?;
    let s = db
        .read(|cn| Ok(fund_portfolio::read_scope(cn, owner, &d.scope_id)))
        .map_err(err)??;
    if s.confirmed_ms > now {
        return Err("不能引用未来的组合范围".into());
    }
    Ok(Box::new(s))
}
fn lineage<'a>(
    d: &ArchiveDraft,
    plans: &'a [Plan],
    archives: &[Archive],
    cancellations: &[PlanCancellation],
    now: i64,
) -> Result<(&'a Plan, core::Period, String, u32), String> {
    text(&d.summary)?;
    let p = plans
        .iter()
        .find(|p| p.id == d.plan_id)
        .ok_or("会议计划不存在")?;
    if d.parent.is_none() && state(plans, cancellations, &p.id)?.status != "active" {
        return Err("历史或已撤销计划不能新增初次归档".into());
    }
    let period = core::period(&p.draft.calendar, d.index)?;
    if now < period.due_ms || now < p.created_ms {
        return Err("会议期间尚未结束或计划时点无效".into());
    }
    let id = core::candidate_id(&p.id, &period)?;
    let last = archives
        .iter()
        .filter(|r| r.candidate_id == id)
        .max_by_key(|r| r.version);
    if d.parent.as_deref() != last.map(|r| r.id.as_str())
        || last.is_some_and(|r| r.created_ms > now)
    {
        return Err("请从当前会议归档版本追加，不能重复确认".into());
    }
    Ok((p, period, id, last.map_or(1, |r| r.version + 1)))
}
fn review(
    db: &EncryptedDatabase,
    owner: &str,
    p: &Plan,
    d: &ArchiveDraft,
    period: &core::Period,
    now: i64,
) -> Result<Box<super::reviews::Frozen>, String> {
    let frozen = super::reviews::history(db, owner)?;
    review_from_history(&frozen, p, d, period, now)
}
fn review_from_history(
    frozen: &[super::reviews::Frozen],
    p: &Plan,
    d: &ArchiveDraft,
    period: &core::Period,
    now: i64,
) -> Result<Box<super::reviews::Frozen>, String> {
    let f = Box::new(
        frozen
            .iter()
            .find(|f| f.id == d.review_id)
            .cloned()
            .ok_or("精确期间复盘不存在")?,
    );
    let q = &f.sources.returns.report.draft.query;
    if f.created_ms > now
        || q.from_ms != period.from_ms
        || q.summary.at_ms != period.to_ms
        || q.summary.currency != p.draft.currency
        || q.summary.fund_scope.as_ref().map(|s| &s.id) != Some(&p.draft.scope_id)
        || !matches!(q.summary.valuation_policy, crate::financial_summary::ValuationPolicy::FundAssetsV3 | crate::financial_summary::ValuationPolicy::FundEntitlementsV4)
    {
        return Err("期间复盘的身份、日期、范围或币种与会议不匹配".into());
    }
    let s = &f
        .sources
        .returns
        .report
        .sources
        .closing
        .fund_portfolio
        .as_ref()
        .ok_or("复盘缺少原范围")?
        .scope;
    if bytes(s)? != bytes(&p.scope)? {
        return Err("会议与复盘范围原版本不一致".into());
    }
    Ok(f)
}
fn history(
    db: &EncryptedDatabase,
    owner: &str,
) -> Result<(Vec<Plan>, Vec<Archive>, Vec<PlanCancellation>), String> {
    let exists: bool = db
        .read(|cn| {
            cn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='meeting_calendars')",
                [],
                |r| r.get(0),
            )
        })
        .map_err(err)?;
    if !exists {
        return Ok((vec![], vec![], vec![]));
    }
    let rows:Vec<(String,String,String,u32,Option<String>,Vec<u8>,String)>=db.read(|cn|cn.prepare("SELECT id,owner,root,version,schedule_key,body,sha256 FROM meeting_calendars ORDER BY rowid")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))?.collect()).map_err(err)?;
    let mut plans = vec![];
    let mut archives = vec![];
    let mut cancellations = vec![];
    let mut review_history = None;
    for (id, binding, root, version, key, b, h) in rows {
        let f: Fact = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
        if binding != owner || bytes(&f)? != b || bytes_hash(&b) != h {
            return Err("会议正文或身份损坏".into());
        }
        match f {
            Fact::Plan(p) => {
                clock(p.prepared_ms, p.created_ms)?;
                let k = schedule_key(&p.draft)?;
                let (expected_root, expected_version) = if let Some(r) = &p.revision {
                    let (_, s) = head(&plans, &cancellations, &r.parent, p.prepared_ms)?;
                    if r.root != s.root || r.version != s.version + 1 {
                        return Err("计划修订链损坏".into());
                    }
                    unique(&plans, &cancellations, &p.draft, Some(&r.root))?;
                    (r.root.clone(), r.version - 1)
                } else {
                    unique(&plans, &cancellations, &p.draft, None)?;
                    (p.id.clone(), 0)
                };
                if p.id != id
                    || p.owner != owner
                    || root != expected_root
                    || version != expected_version
                    || key.as_ref() != Some(&k)
                    || p.algorithm != core::ALGORITHM
                {
                    return Err("会议计划绑定损坏".into());
                }
                if bytes(&scope(db, owner, &p.draft, p.prepared_ms)?)? != bytes(&p.scope)? {
                    return Err("会议范围来源改变".into());
                }
                plans.push(*p)
            }
            Fact::Cancelled(c) => {
                clock(c.prepared_ms, c.created_ms)?;
                text(&c.reason)?;
                let (p, s) = head(&plans, &cancellations, &c.parent, c.prepared_ms)?;
                if s.status != "active"
                    || c.id != id
                    || c.owner != owner
                    || c.root != s.root
                    || root != s.root
                    || c.version != s.version + 1
                    || version != c.version - 1
                    || c.plan_id != p.id
                    || key.is_some()
                {
                    return Err("计划撤销绑定损坏".into());
                }
                cancellations.push(*c)
            }
            Fact::Archive(a) => {
                clock(a.prepared_ms, a.created_ms)?;
                let (p, period, candidate, v) =
                    lineage(&a.draft, &plans, &archives, &cancellations, a.prepared_ms)?;
                if a.id != id
                    || a.owner != owner
                    || a.period != period
                    || a.candidate_id != candidate
                    || root != candidate
                    || version != v
                    || a.version != v
                    || key.is_some()
                {
                    return Err("会议归档版本损坏".into());
                }
                if review_history.is_none() {
                    review_history = Some(super::reviews::history(db, owner)?);
                }
                let frozen = review_history.as_deref().ok_or("会议复盘历史不可用")?;
                if bytes(&review_from_history(
                    frozen,
                    p,
                    &a.draft,
                    &period,
                    a.prepared_ms,
                )?)? != bytes(&a.review)?
                {
                    return Err("会议原复盘重放不一致".into());
                }
                archives.push(*a)
            }
        }
    }
    Ok((plans, archives, cancellations))
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    let h = history(db, owner)?;
    if h.0.is_empty() && h.1.is_empty() && h.2.is_empty() {
        Ok(vec![])
    } else {
        if h.2.is_empty() {
            bytes(&(core::ALGORITHM, (&h.0, &h.1)))
        } else {
            bytes(&("calendar-plan-lifecycle-v1", h))
        }
    }
}
impl<K: KeyRepository> Ledger<K> {
    pub fn prepare_meeting_plan_revision(
        &mut self,
        parent: &str,
        draft: PlanDraft,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        let h = history(self.vault.database(), &self.owner)?;
        let (_, s) = head(&h.0, &h.2, parent, now)?;
        unique(&h.0, &h.2, &draft, Some(&s.root))?;
        let scope = scope(self.vault.database(), &self.owner, &draft, now)?;
        Ok(Preview {
            token: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            cursor: cursor(self.vault.database())?,
            prepared: Prepared::PlanRevision {
                parent: parent.into(),
                draft,
                scope,
            },
        })
    }
    pub fn prepare_meeting_plan_cancel(
        &mut self,
        parent: &str,
        reason: String,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        text(&reason)?;
        let h = history(self.vault.database(), &self.owner)?;
        let (p, s) = head(&h.0, &h.2, parent, now)?;
        if s.status != "active" {
            return Err("计划已经撤销".into());
        }
        Ok(Preview {
            token: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            cursor: cursor(self.vault.database())?,
            prepared: Prepared::Cancel {
                parent: parent.into(),
                reason,
                plan: Box::new(p.clone()),
            },
        })
    }
    pub fn meeting_view(
        &mut self,
        plan_id: Option<&str>,
        start: Option<u32>,
        now: i64,
    ) -> Result<View, String> {
        clock(now, now)?;
        let (plans, archives, cancellations) = history(self.vault.database(), &self.owner)?;
        let selected = if let Some(id) = plan_id {
            Some(plans.iter().find(|p| p.id == id).ok_or("会议计划不存在")?)
        } else {
            plans
                .iter()
                .rev()
                .find(|p| state(&plans, &cancellations, &p.id).is_ok_and(|s| s.status == "active"))
                .or_else(|| plans.last())
        };
        let selection = if let Some(p) = selected {
            let first = core::page(&p.draft.calendar, now, 0, 1)?;
            let done: BTreeSet<_> = archives
                .iter()
                .filter(|a| a.draft.plan_id == p.id)
                .map(|a| a.draft.index)
                .collect();
            let first_unprocessed = (0..first.due)
                .find(|i| !done.contains(i))
                .unwrap_or(first.due.min(first.total - 1));
            let page = core::page(
                &p.draft.calendar,
                now,
                start.unwrap_or(first_unprocessed),
                24,
            )?;
            let candidates = page
                .periods
                .into_iter()
                .map(|period| {
                    let id = core::candidate_id(&p.id, &period)?;
                    let last = archives
                        .iter()
                        .filter(|a| a.candidate_id == id)
                        .max_by_key(|a| a.version);
                    Ok(Candidate {
                        id,
                        backfilled: period.due_ms < p.created_ms,
                        status: if last.is_some() {
                            "archived"
                        } else if now >= period.due_ms {
                            "due"
                        } else {
                            "pending"
                        }
                        .into(),
                        archive_id: last.map(|a| a.id.clone()),
                        period,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            Some(Selection {
                plan_id: p.id.clone(),
                total: page.total,
                due: page.due,
                start: page.start,
                next: page.next,
                candidates,
            })
        } else {
            None
        };
        Ok(View {
            now_ms: now,
            plan_states: plans
                .iter()
                .map(|p| state(&plans, &cancellations, &p.id))
                .collect::<Result<Vec<_>, _>>()?,
            cancellations,
            plans,
            archives,
            selection,
        })
    }
    pub fn prepare_meeting_plan(&mut self, draft: PlanDraft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        let h = history(self.vault.database(), &self.owner)?;
        unique(&h.0, &h.2, &draft, None)?;
        let scope = scope(self.vault.database(), &self.owner, &draft, now)?;
        Ok(Preview {
            token: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            cursor: cursor(self.vault.database())?,
            prepared: Prepared::Plan { draft, scope },
        })
    }
    pub fn prepare_meeting_archive(
        &mut self,
        draft: ArchiveDraft,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        let h = history(self.vault.database(), &self.owner)?;
        let (p, period, _, _) = lineage(&draft, &h.0, &h.1, &h.2, now)?;
        let review = review(self.vault.database(), &self.owner, p, &draft, &period, now)?;
        Ok(Preview {
            token: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            prepared_ms: now,
            cursor: cursor(self.vault.database())?,
            prepared: Prepared::Archive {
                draft,
                period,
                review,
            },
        })
    }
    pub fn finish_meeting(
        &mut self,
        p: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<Option<Fact>, String> {
        self.financial_writable()?;
        clock(p.prepared_ms, now)?;
        if p.owner != self.owner {
            return Err("会议预览身份不一致".into());
        }
        if !publish {
            return Ok(None);
        }
        if cursor(self.vault.database())? != p.cursor {
            return Err("会议上下文已变化".into());
        }
        let h = history(self.vault.database(), &self.owner)?;
        let id = KeyId::generate().map_err(err)?.to_string();
        let (f, root, version, key) = match &p.prepared {
            Prepared::Plan { draft, scope: s } => {
                let key = schedule_key(draft)?;
                unique(&h.0, &h.2, draft, None)?;
                if bytes(&scope(
                    self.vault.database(),
                    &self.owner,
                    draft,
                    p.prepared_ms,
                )?)? != bytes(s)?
                {
                    return Err("会议范围改变".into());
                }
                (
                    Fact::Plan(Box::new(Plan {
                        id: id.clone(),
                        preview_token: Some(p.token.clone()),
                        owner: self.owner.clone(),
                        created_ms: now,
                        prepared_ms: p.prepared_ms,
                        algorithm: core::ALGORITHM.into(),
                        draft: draft.clone(),
                        scope: s.clone(),
                        revision: None,
                    })),
                    id.clone(),
                    0,
                    Some(key),
                )
            }
            Prepared::PlanRevision {
                parent,
                draft,
                scope: s,
            } => {
                let (_, state) = head(&h.0, &h.2, parent, p.prepared_ms)?;
                unique(&h.0, &h.2, draft, Some(&state.root))?;
                if bytes(&scope(
                    self.vault.database(),
                    &self.owner,
                    draft,
                    p.prepared_ms,
                )?)? != bytes(s)?
                {
                    return Err("会议范围改变".into());
                }
                let v = state.version + 1;
                let revision = PlanRevision {
                    parent: parent.clone(),
                    root: state.root.clone(),
                    version: v,
                };
                (
                    Fact::Plan(Box::new(Plan {
                        id: id.clone(),
                        preview_token: Some(p.token.clone()),
                        owner: self.owner.clone(),
                        created_ms: now,
                        prepared_ms: p.prepared_ms,
                        algorithm: core::ALGORITHM.into(),
                        draft: draft.clone(),
                        scope: s.clone(),
                        revision: Some(revision),
                    })),
                    state.root,
                    v - 1,
                    Some(schedule_key(draft)?),
                )
            }
            Prepared::Cancel {
                parent,
                reason,
                plan,
            } => {
                text(reason)?;
                let (current, s) = head(&h.0, &h.2, parent, p.prepared_ms)?;
                if s.status != "active" || bytes(current)? != bytes(plan)? {
                    return Err("会议计划已变更或已撤销".into());
                }
                let v = s.version + 1;
                (
                    Fact::Cancelled(Box::new(PlanCancellation {
                        id: id.clone(),
                        preview_token: Some(p.token.clone()),
                        owner: self.owner.clone(),
                        created_ms: now,
                        prepared_ms: p.prepared_ms,
                        parent: parent.clone(),
                        root: s.root.clone(),
                        version: v,
                        plan_id: current.id.clone(),
                        reason: reason.clone(),
                    })),
                    s.root,
                    v - 1,
                    None,
                )
            }
            Prepared::Archive {
                draft,
                period,
                review: r,
            } => {
                let (plan, expected, candidate, v) =
                    lineage(draft, &h.0, &h.1, &h.2, p.prepared_ms)?;
                if &expected != period
                    || bytes(&review(
                        self.vault.database(),
                        &self.owner,
                        plan,
                        draft,
                        period,
                        p.prepared_ms,
                    )?)? != bytes(r)?
                {
                    return Err("会议原复盘改变".into());
                }
                (
                    Fact::Archive(Box::new(Archive {
                        id: id.clone(),
                        preview_token: Some(p.token.clone()),
                        owner: self.owner.clone(),
                        candidate_id: candidate.clone(),
                        version: v,
                        prepared_ms: p.prepared_ms,
                        created_ms: now,
                        draft: draft.clone(),
                        period: period.clone(),
                        review: r.clone(),
                    })),
                    candidate,
                    v,
                    None,
                )
            }
        };
        let b = bytes(&f)?;
        self.vault
            .database()
            .write(|tx| {
                let current: i64 = tx.query_row(
                    "SELECT COALESCE(max(rowid),0) FROM meeting_calendars",
                    [],
                    |r| r.get(0),
                )?;
                if current != p.cursor {
                    return Err(rusqlite::Error::InvalidQuery.into());
                }
                tx.execute(
                    "INSERT INTO meeting_calendars VALUES(?1,?2,?3,?4,?5,?6,?7)",
                    params![id, self.owner, root, version, key, b, bytes_hash(&b)],
                )?;
                Ok(())
            })
            .map_err(err)?;
        Ok(Some(f))
    }
}
