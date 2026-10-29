//! Identity-owned local watch actions and atomic local ticks. No transport or AI dispatch.
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::Ledger,
    vault::EncryptedDatabase,
    watch_jobs as store,
};
use nanfeng_core::{
    ai_workflow::{CostRecord, CostStatus},
    decimal::DecimalValue as D,
    market_sessions::{MarketSessionObservation, MarketSessionStatus, market_date_at},
    research::ResearchScope,
    watch_jobs::*,
};
use serde::{Deserialize, Serialize};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|v| v.to_string()).map_err(err)
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    let watch = audit_jobs(db, owner)?;
    let watchlist = crate::identity_watchlist::audit(db, owner)?;
    if watchlist.is_empty() { return Ok(watch); }
    serde_json::to_vec(&(watch, watchlist)).map_err(err)
}
fn audit_jobs(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    crate::identity_ai::audit(db, owner)?;
    db.read(|cn| {
        Ok((|| {
            let exists: bool = cn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='watch_job_facts')",
                    [],
                    |r| r.get(0),
                )
                .map_err(err)?;
            if !exists {
                return Ok(vec![]);
            }
            let n: i64 = cn
                .query_row(
                    "SELECT count(*) FROM watch_job_facts WHERE owner!=?1",
                    [owner],
                    |r| r.get(0),
                )
                .map_err(err)?;
            if n != 0 {
                return Err("观察事实身份不一致".into());
            }
            let a = store::audit_facts(cn).map_err(err)?;
            let (n, c) = crate::market_sessions::audit_facts(cn).map_err(err)?;
            let handling = store::notification_handling_for_owner(cn, owner).map_err(err)?;
            Ok(if handling.is_empty() {
                if a.jobs == 0 && n == 0 { vec![] } else {
                    serde_json::to_vec(&(a.canonical, c)).map_err(err)?
                }
            } else {
                serde_json::to_vec(&(a.canonical, c, handling)).map_err(err)?
            })
        })())
    })
    .map_err(err)?
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    CreateFromDecision { decision_id:String, task_key:String, interval_ms:i64 },
    Create {
        valuation_id: String,
        opportunity_observation: Option<String>,
        task_key: String,
        interval_ms: i64,
        utc_offset_minutes: i16,
        budget: D,
        reservation: D,
        allow_evaluation: bool,
    },
    Calendar {
        job_id: String,
        status: MarketSessionStatus,
    },
    Open {
        job_id: String,
    },
    Begin {
        job_id: String,
        run_id: String,
    },
    Finish {
        job_id: String,
        attempt_id: String,
        runtime: RuntimeState,
        cost: CostStatus,
        retry_after_ms: Option<i64>,
        reason: String,
    },
    ReconcileUnknown {
        job_id: String,
        attempt_id: String,
        cause: WatchUnknownResultCause,
        reason: String,
    },
    Retry {
        job_id: String,
        attempt_id: String,
        accepts_duplicate_risk: bool,
        reason: String,
    },
    ResolveCost {
        job_id: String,
        attempt_id: String,
        cost: CostStatus,
        reason: String,
    },
    Cancel {
        job_id: String,
        reason: String,
    },
    HandleNotification {
        job_id: String,
        notification_id: String,
        handling_kind: NotificationHandlingKind,
        snoozed_until_ms: Option<i64>,
        reason: String,
    },
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WatchUnknownResultCause {
    ProcessInterrupted,
    TimedOut,
}
impl WatchUnknownResultCause {
    fn label(self) -> &'static str {
        match self {
            Self::ProcessInterrupted => "进程中断",
            Self::TimedOut => "超时",
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub reports: Vec<WatchReport>,
    pub facts: Vec<WatchFact>,
    pub handling: Vec<NotificationHandling>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub token: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub scope: ResearchScope,
    pub job_id: String,
    pub command: Command,
    pub review_fingerprint: String,
    pub additions: Vec<WatchFact>,
    pub calendar: Option<MarketSessionObservation>,
    pub handling: Option<NotificationHandling>,
    pub report: Box<WatchReport>,
}
impl<K: KeyRepository> Ledger<K> {
    /// One bounded, deterministic local run; authorization belongs to the native session.
    /// All facts commit together so a process interruption cannot leave a half attempt.
    pub fn watch_local_tick(&mut self, job_id: &str, now: i64) -> Result<(), String> {
        let mut p = self.watch_prepare(Command::Open { job_id: job_id.into() }, now)?;
        let additions = self.vault.database().read(|cn| Ok((|| {
            let (mut history, book) = store::validated_snapshot(cn, job_id).map_err(err)?;
            let run_id = match p.additions.first() {
                Some(WatchFact::Run(run)) => run.id.clone(),
                _ => return Err("本地调度缺少冻结运行".into()),
            };
            history.extend(p.additions.iter().cloned());
            let attempt = start_attempt(&history, &book, &StartWatchAttempt {
                id: id()?, run_id, request_id: id()?, started_ms: now,
            }).map_err(err)?;
            let attempt_id = attempt.id.clone();
            let mut additions = vec![WatchFact::Attempt(attempt)];
            history.extend(additions.iter().cloned());
            let job = &p.report.job;
            additions.extend(finish_attempt(&history, &book, &FinishWatchAttempt {
                id: id()?, attempt_id, runtime: RuntimeState::Ready, finished_ms: now,
                retry_after_ms: None,
                cost: CostRecord { status: CostStatus::Reported("0".parse::<D>().map_err(err)?),
                    currency: job.budget.currency.clone(), price_version: job.budget.price_version.clone(),
                    source: "local-only-deterministic-scheduler".into() },
                detail: "本人会话授权的本地确定性跟踪；未执行网络、模型、系统通知或正式账务写入".into(),
            }).map_err(err)?);
            Ok::<_, String>(additions)
        })())).map_err(err)??;
        p.additions.extend(additions);
        self.watch_confirm(&p, true, now)
    }
    fn watch_writable(&self) -> Result<(), String> {
        if self.recovery_readonly {
            Err("恢复工作区只读，禁止观察动作".into())
        } else {
            Ok(())
        }
    }
    pub fn watch_view(&mut self) -> Result<View, String> {
        audit(self.vault.database(), &self.owner)?;
        self.vault.database().read(|cn|Ok((||{let ids=cn.prepare("SELECT job_id FROM watch_job_facts WHERE kind='job' AND owner=?1 ORDER BY seq DESC").map_err(err)?.query_map([&self.owner],|r|r.get::<_,String>(0)).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;let mut reports=vec![];let mut facts=vec![];for id in ids{let(h,b)=store::validated_snapshot(cn,&id).map_err(err)?;reports.push(report(&h,&b,&id).map_err(err)?);facts.extend(h)}let handling=store::notification_handling_for_owner(cn,&self.owner).map_err(err)?;Ok(View{reports,facts,handling})})())).map_err(err)?
    }
    pub fn watch_prepare(&mut self, command: Command, now: i64) -> Result<Box<Preview>, String> {
        self.watch_writable()?;
        audit(self.vault.database(), &self.owner)?;
        self.watch_prepare_validated(command, now)
    }
    fn watch_prepare_validated(
        &mut self,
        command: Command,
        now: i64,
    ) -> Result<Box<Preview>, String> {
        if matches!(&command,Command::CreateFromDecision{..}){return Err("公开决定跟踪须走普通资料入口；不授金融权限".into())}
        if let Command::HandleNotification { job_id, notification_id, handling_kind, snoozed_until_ms, reason } = &command {
            return self.vault.database().read(|cn| Ok((|| {
                let (history, book) = store::validated_snapshot(cn, job_id).map_err(err)?;
                let Some(WatchFact::Job(job)) = history.first() else { return Err("观察任务缺失".into()) };
                if job.scope.owner != self.owner { return Err("观察身份不一致".into()) }
                let scope = job.scope.clone();
                let handling = NotificationHandling {
                    id: id()?, job_id: job_id.clone(), notification_id: notification_id.clone(),
                    handled_by: self.owner.clone(), handled_ms: now, kind: *handling_kind,
                    snoozed_until_ms: *snoozed_until_ms, reason: reason.clone(),
                };
                let prior = store::notification_handling_for_owner(cn, &self.owner).map_err(err)?;
                validate_notification_handling(&history, &prior, &handling).map_err(err)?;
                let review_fingerprint = store::identity_review_fingerprint(cn, &scope, job_id).map_err(err)?;
                let report = Box::new(report(&history, &book, job_id).map_err(err)?);
                Ok(Box::new(Preview { token: id()?, owner: self.owner.clone(), prepared_ms: now,
                    scope, job_id: job_id.clone(), command: command.clone(), review_fingerprint,
                    additions: vec![], calendar: None, handling: Some(handling), report }))
            })())).map_err(err)?;
        }
        self.vault.database().read(|cn|Ok((||{
 let(mut h,b,scope,job_id,additions,calendar)=match &command{
 Command::Create{valuation_id,opportunity_observation,task_key,interval_ms,utc_offset_minutes,budget,reservation,allow_evaluation}=>{
 let(catalog,entity):(String,String)=cn.query_row("SELECT catalog,entity FROM valuation_facts WHERE id=?1 AND owner=?2 AND kind='publication'",rusqlite::params![valuation_id,&self.owner],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;let scope=ResearchScope{owner:self.owner.clone(),catalog,entity};let(r,b)=crate::research::validated_snapshot(cn,&scope).map_err(err)?;let v=crate::valuation::validated_facts(cn,&scope).map_err(err)?;let p=v.iter().find_map(|f|if let nanfeng_core::valuation::ValuationFact::Publication(p)=f{(p.id==*valuation_id).then_some(p)}else{None}).ok_or("正式估值不存在")?;
 let roots=p.frozen_candidate.financial_evidence.iter().map(|a|r.iter().find_map(|f|if let nanfeng_core::research::ResearchFact::Evidence(e)=f{(e.id==a.evidence_id).then_some(e.original_report_id.clone())}else{None}).ok_or("证据根缺失")).collect::<Result<std::collections::BTreeSet<_>,_>>()?.into_iter().collect();let opportunity_observation=opportunity_observation.as_ref().map(|id|v.iter().find_map(|f|if let nanfeng_core::valuation::ValuationFact::Observation(o)=f{(o.id==*id&&o.valuation.id==*valuation_id).then_some(o.id.clone())}else{None}).ok_or("机会观察不存在或未绑定所选正式估值")).transpose()?;
 let l=b.listing_versions.iter().filter(|l|l.instrument==scope.entity&&l.catalog==scope.catalog&&l.recorded_ms<=now).max_by_key(|l|l.revision).ok_or("证券listing缺失")?;
 let j=WatchJob{local_schedule:false,source_decision:None,id:id()?,scope:scope.clone(),task_key:task_key.clone(),roots,opportunity_observation,calendar:CalendarBinding{listing:l.id.clone(),revision:l.revision,timezone:l.timezone.clone(),utc_offset_minutes:*utc_offset_minutes},first_due_ms:now,interval_ms:*interval_ms,cutoff_lag_ms:0,backoff:Backoff{initial_ms:1,maximum_ms:60000,max_attempts:5},privacy:WatchPrivacy{local_only:true,allow_evaluation:*allow_evaluation,version:"local-synthetic-watch-v1".into()},budget:WatchBudget{currency:"USD".into(),limit:*budget,reservation:*reservation,version:"synthetic-watch-budget-v1".into(),price_version:"synthetic-no-real-price-v1".into()},cancellable:true,created_ms:now,created_by:self.owner.clone()};validate_job(&j,&b).map_err(err)?;let jid=j.id.clone();(vec![],b,scope,jid,vec![WatchFact::Job(Box::new(j))],None)
 },_=>{
 let jid=match &command{Command::Calendar{job_id,..}|Command::Open{job_id}|Command::Begin{job_id,..}|Command::Finish{job_id,..}|Command::ReconcileUnknown{job_id,..}|Command::Retry{job_id,..}|Command::ResolveCost{job_id,..}|Command::Cancel{job_id,..}=>job_id,_=>unreachable!()};let(h,b)=store::validated_snapshot(cn,jid).map_err(err)?;let Some(WatchFact::Job(j))=h.first()else{return Err("观察任务缺失".into())};if j.scope.owner!=self.owner{return Err("观察身份不一致".into())}let scope=j.scope.clone();let cost_record=|status:CostStatus|CostRecord{status,currency:j.budget.currency.clone(),price_version:j.budget.price_version.clone(),source:"local-synthetic-user-declaration".into()};let mut calendar=None;
 let additions=match &command{
 Command::Calendar{status,..}=>{calendar=Some(MarketSessionObservation{id:id()?,catalog:scope.catalog.clone(),listing:j.calendar.listing.clone(),listing_revision:j.calendar.revision,timezone:j.calendar.timezone.clone(),utc_offset_minutes:j.calendar.utc_offset_minutes,market_date:market_date_at(now,j.calendar.utc_offset_minutes).map_err(err)?,effective_ms:now,recorded_ms:now,source:"local-synthetic-human-calendar".into(),semantic_version:"local-synthetic-watch-v1".into(),tzdb_ruleset:nanfeng_core::market_sessions::CURRENT_TZDB_RULESET.into(),status:*status});vec![]},
 Command::Open{..}=>{let mut s=store::identity_sources(cn,j).map_err(err)?;s.research.retain(|f|f.recorded_ms()<=now);s.valuations.retain(|f|f.recorded_ms()<=now);s.calendar.retain(|f|f.recorded_ms<=now);vec![WatchFact::Run(Box::new(open_due_run(&h,&s,&b,id()?,now).map_err(err)?))]},
 Command::Begin{run_id,..}=>vec![WatchFact::Attempt(start_attempt(&h,&b,&StartWatchAttempt{id:id()?,run_id:run_id.clone(),request_id:id()?,started_ms:now}).map_err(err)?)],
 Command::Finish{attempt_id,runtime,cost,retry_after_ms,reason,..}=>finish_attempt(&h,&b,&FinishWatchAttempt{id:id()?,attempt_id:attempt_id.clone(),runtime:*runtime,finished_ms:now,retry_after_ms:*retry_after_ms,cost:cost_record(cost.clone()),detail:reason.clone()}).map_err(err)?,
 Command::ReconcileUnknown{attempt_id,cause,reason,..}=>{if reason.trim().is_empty(){return Err("结果未知恢复需要明确原因".into())}finish_attempt(&h,&b,&FinishWatchAttempt{id:id()?,attempt_id:attempt_id.clone(),runtime:RuntimeState::ResultUnknown,finished_ms:now,retry_after_ms:None,cost:cost_record(CostStatus::Unknown),detail:format!("本地观察执行恢复：{}；{}；未执行网络、模型或外部通知",cause.label(),reason)}).map_err(err)?},
 Command::Retry{attempt_id,accepts_duplicate_risk,reason,..}=>vec![WatchFact::Retry(WatchRetry{id:id()?,job_id:jid.clone(),previous_attempt_id:attempt_id.clone(),accepts_duplicate_risk:*accepts_duplicate_risk,approved_by:self.owner.clone(),approved_ms:now,reason:reason.clone()})],
 Command::ResolveCost{attempt_id,cost,reason,..}=>vec![WatchFact::Cost(WatchCostConfirmation{id:id()?,job_id:jid.clone(),attempt_id:attempt_id.clone(),cost:cost_record(cost.clone()),confirmed_by:self.owner.clone(),confirmed_ms:now,reason:reason.clone()})],
 Command::Cancel{reason,..}=>vec![WatchFact::Cancel(WatchCancellation{id:id()?,job_id:jid.clone(),cancelled_by:self.owner.clone(),cancelled_ms:now,reason:reason.clone()})],_=>unreachable!()};(h,b,scope,jid.clone(),additions,calendar)
 }};let review_fingerprint=store::identity_review_fingerprint(cn,&scope,&job_id).map_err(err)?;for f in &additions{validate_append(&h,f,&b).map_err(err)?;h.push(f.clone());}let report=Box::new(report(&h,&b,&job_id).map_err(err)?);Ok(Box::new(Preview{token:id()?,owner:self.owner.clone(),prepared_ms:now,scope,job_id,command,review_fingerprint,additions,calendar,handling:None,report}))
 })())).map_err(err)?
    }
    pub fn watch_confirm(&mut self, p: &Preview, confirmed: bool, now: i64) -> Result<(), String> {
        self.watch_writable()?;
        if !confirmed
            || p.owner != self.owner
            || now < p.prepared_ms
            || now - p.prepared_ms > 300000
        {
            return Err("观察预览未确认、过期或身份不一致".into());
        }
        audit(self.vault.database(), &self.owner)?;
        if let Some(action) = &p.handling {
            if !p.additions.is_empty() || p.calendar.is_some() || p.job_id != action.job_id {
                return Err("观察处理预览不一致".into());
            }
            return store::apply_notification_handling(
                self.vault.database(), &p.scope, &p.review_fingerprint, action,
            ).map_err(err);
        }
        store::apply_identity_review(
            self.vault.database(),
            &p.scope,
            &p.job_id,
            &p.review_fingerprint,
            &p.additions,
            &p.calendar,
        )
        .map_err(err)
    }
}
