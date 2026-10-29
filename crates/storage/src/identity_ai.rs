//! Local synthetic AI workflow authority. No provider transport or formal publication.
use crate::{
    ai_workflow as store,
    credentials::{KeyId, KeyRepository},
    ledger_workflow::Ledger,
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    ai_routing::{FrozenPlan, Mode, Risk},
    ai_workflow::*,
    decimal::DecimalValue as D,
    research::{ResearchScope, fingerprint},
};
use serde::{Deserialize, Serialize};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|v| v.to_string()).map_err(err)
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    crate::identity_valuation::audit(db, owner)?;
    db.read(|cn|Ok((||{
        let exists:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='ai_workflow_facts')",[],|r|r.get(0)).map_err(err)?;if !exists{return Ok(vec![])}
        let foreign:i64=cn.query_row("SELECT count(*) FROM ai_workflow_facts WHERE owner!=?1",[owner],|r|r.get(0)).map_err(err)?;if foreign!=0{return Err("AI任务包含异身份事实".into())}
        let a=store::audit_facts(cn).map_err(err)?;Ok(if a.tasks==0{vec![]}else{a.canonical})
    })())).map_err(err)?
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Create {
        valuation_id: String,
        mode: Mode,
        risks: Vec<Risk>,
        include_preparation: bool,
        purpose: String,
        budget: D,
        reservation: D,
        allow_private: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        external: Option<ExternalConfiguration>,
    },
    Begin {
        task_id: String,
    },
    Finish {
        task_id: String,
        attempt_id: String,
        outcome: AttemptOutcome,
        raw: String,
        cost: CostStatus,
    },
    ReconcileUnknown {
        task_id: String,
        attempt_id: String,
        cause: UnknownResultCause,
        reason: String,
    },
    Retry {
        task_id: String,
        attempt_id: String,
        accepts_possible_duplicate_charge: bool,
        reason: String,
    },
    ResolveCost {
        task_id: String,
        attempt_id: String,
        cost: CostStatus,
        reason: String,
    },
    Review {
        task_id: String,
        decision: ReviewDecision,
        reason: String,
    },
    Cancel {
        task_id: String,
        reason: String,
    },
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnknownResultCause {
    ProcessInterrupted,
    TimedOut,
}
impl UnknownResultCause {
    fn label(self) -> &'static str {
        match self {
            Self::ProcessInterrupted => "进程中断",
            Self::TimedOut => "超时",
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub tasks: Vec<TaskReport>,
    pub facts: Vec<WorkflowFact>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalConfiguration {
    pub stages: Vec<ExternalStage>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalStage {
    pub provider: ProviderBinding,
    pub credential: ProviderCredentialRef,
}
#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub token: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub scope: ResearchScope,
    pub task_id: String,
    pub command: Command,
    pub review_fingerprint: String,
    pub additions: Vec<WorkflowFact>,
    pub report: Box<TaskReport>,
}
impl<K: KeyRepository> Ledger<K> {
    pub fn ai_prepare_send(&mut self, task_id: &str, now: i64) -> Result<crate::ai_provider_workflow::PreparedSend,String> {
        self.ai_writable()?;
        crate::ai_provider_workflow::prepare(self.vault.database(),&self.owner,task_id,now)
    }
    pub fn ai_begin_send(&mut self, pending: crate::ai_provider_workflow::PreparedSend, confirmed: bool, now: i64)
        -> Result<crate::ai_provider_workflow::AuthorizedSend,String> {
        self.ai_writable()?;
        crate::ai_provider_workflow::begin(self.vault.database(),&self.owner,pending,confirmed,now)
    }
    pub fn ai_finish_send(&mut self, sent: &crate::ai_provider_workflow::AuthorizedSend,
        outcome: crate::ai_provider_workflow::ProviderOutcome, now: i64) -> Result<(),String> {
        self.ai_writable()?;
        crate::ai_provider_workflow::finish(self.vault.database(),&self.owner,sent,outcome,now)
    }
    fn ai_writable(&self) -> Result<(), String> {
        if self.recovery_readonly {
            Err("恢复工作区只读，禁止AI任务动作".into())
        } else {
            Ok(())
        }
    }
    pub fn ai_view(&mut self) -> Result<View, String> {
        audit(self.vault.database(), &self.owner)?;
        self.vault.database().read(|cn|Ok((||{let ids=cn.prepare("SELECT task_id FROM ai_workflow_facts WHERE kind='task' AND owner=?1 ORDER BY seq DESC").map_err(err)?.query_map([&self.owner],|r|r.get::<_,String>(0)).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;let mut tasks=vec![];let mut facts=vec![];for task in ids{let(h,r,b)=store::validated_snapshot(cn,&task).map_err(err)?;tasks.push(report(&h,&r,&b,&task).map_err(err)?);facts.extend(h)}Ok(View{tasks,facts})})())).map_err(err)?
    }
    pub fn ai_prepare(&mut self, command: Command, now: i64) -> Result<Box<Preview>, String> {
        self.ai_writable()?;
        audit(self.vault.database(), &self.owner)?;
        self.ai_prepare_validated(command, now)
    }
    fn ai_prepare_validated(&mut self, command: Command, now: i64) -> Result<Box<Preview>, String> {
        self.vault.database().read(|cn|Ok((||{
            let (mut h,r,b,scope,task_id,additions)=match &command {
                Command::Create{valuation_id,mode,risks,include_preparation,purpose,budget,reservation,allow_private,external}=>{
                    if !allow_private{return Err("估值含人工研究假设，请明确允许本地任务读取".into())}
                    let(catalog,entity):(String,String)=cn.query_row("SELECT catalog,entity FROM valuation_facts WHERE id=?1 AND owner=?2 AND kind='publication'",rusqlite::params![valuation_id,&self.owner],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;
                    let scope=ResearchScope{owner:self.owner.clone(),catalog,entity};let vals=crate::valuation::validated_facts(cn,&scope).map_err(err)?;let p=vals.iter().find_map(|f|if let nanfeng_core::valuation::ValuationFact::Publication(p)=f{(p.id==*valuation_id).then_some(p)}else{None}).ok_or("正式估值版本不存在")?;
                    let(r,b)=crate::research::validated_snapshot(cn,&scope).map_err(err)?;
                    let mut plan=FrozenPlan::new("AI_ROUTING_OVERRIDE_20260902".into(),*mode,risks.clone(),now,"local-synthetic-prompt-v1".into(),"local-synthetic-candidate-v1".into(),"local-only-synthetic-v1".into(),"synthetic-budget-v1".into(),"synthetic-no-real-price-v1".into()).map_err(err)?;
                    for s in std::iter::once(&mut plan.preparation_stage).chain(plan.stages.iter_mut()){s.provider.provider_display=Some("local-synthetic".into());}
                    let provider=ProviderBinding{provider:"local-synthetic".into(),endpoint:None,model_id:None,verification:BindingVerification::Unconfigured};
                    let mut task=FrozenTask{id:id()?,scope:scope.clone(),purpose:purpose.clone(),plan,include_preparation:*include_preparation,bindings:vec![],inputs:p.frozen_candidate.financial_evidence.iter().map(|a|InputPermission{anchor:a.clone(),class:InputClass::PublicEvidence}).collect(),source_fingerprint:String::new(),calculation:Some(Box::new(p.clone())),privacy:PrivacyScope{local_only:true,allow_private:*allow_private,policy_version:"local-only-synthetic-v1".into()},budget:Budget{currency:"USD".into(),limit:*budget},created_ms:now,created_by:self.owner.clone()};
                    task.bindings=stages(&task).iter().map(|_|Ok(StageBinding{stage_id:id()?,provider:provider.clone(),reservation:*reservation,credential:None})).collect::<Result<Vec<_>,String>>()?;
                    if let Some(config) = external {
                        if config.stages.len() != task.bindings.len() { return Err("外发配置必须覆盖每个冻结职责阶段".into()) }
                        task.privacy.local_only = false;
                        task.privacy.policy_version = "provider-selected-evidence-v1".into();
                        task.plan.privacy_policy_version = task.privacy.policy_version.clone();
                        task.plan.prompt_version = "provider-evidence-prompt-v1".into();
                        task.plan.schema_version = "provider-candidate-v1".into();
                        task.plan.budget_version = "provider-reservation-v1".into();
                        task.plan.price_version = "provider-price-unknown-v1".into();
                        let include = task.include_preparation;
                        let mut route = vec![];
                        if include { route.push(&mut task.plan.preparation_stage); }
                        route.extend(task.plan.stages.iter_mut());
                        for ((stage, binding), config) in route.into_iter().zip(&mut task.bindings).zip(&config.stages) {
                            stage.provider.provider_display = Some(config.provider.provider.clone());
                            stage.provider.provider_model_id = config.provider.model_id.clone();
                            stage.provider.endpoint_configured = config.provider.endpoint.is_some();
                            binding.provider = config.provider.clone();
                            binding.credential = Some(config.credential.clone());
                        }
                    }
                    task.source_fingerprint=source_fingerprint(&task,&r,&b).map_err(err)?;validate_task(&task,&r,&b).map_err(err)?;let task_id=task.id.clone();(vec![],r,b,scope,task_id,vec![WorkflowFact::Task(Box::new(task))])
                },
                _=>{
                    let task_id=match &command{Command::Begin{task_id}|Command::Finish{task_id,..}|Command::ReconcileUnknown{task_id,..}|Command::Retry{task_id,..}|Command::ResolveCost{task_id,..}|Command::Review{task_id,..}|Command::Cancel{task_id,..}=>task_id,_=>unreachable!()};
                    let(h,r,b)=store::validated_snapshot(cn,task_id).map_err(err)?;let Some(WorkflowFact::Task(t))=h.first()else{return Err("任务不存在".into())};if t.scope.owner!=self.owner{return Err("任务身份不一致".into())}
                    let scope=t.scope.clone();let cost_record=|status:CostStatus|CostRecord{status,currency:t.budget.currency.clone(),price_version:t.plan.price_version.clone(),source:if t.privacy.local_only {"local-synthetic-user-declaration"} else {"provider-user-declaration"}.into()};
                    if !t.privacy.local_only && matches!(command, Command::Begin{..} | Command::Finish{..}) {
                        return Err("外发任务只能经明确发送授权与安全调用结果入口推进".into());
                    }
                    let additions=match &command{
                        Command::Begin{..}=>{let current=report(&h,&r,&b,task_id).map_err(err)?;let index=current.next_stage.ok_or("任务不能推进，请先审阅费用/结果/所需阶段")?;vec![WorkflowFact::Attempt(begin_attempt(&h,&r,&b,&StartAttempt{id:id()?,task_id:task_id.clone(),stage_index:index,request_id:id()?,started_ms:now}).map_err(err)?)]},
                        Command::Finish{attempt_id,outcome,raw,cost,..}=>{
                            if raw.len()>16384{return Err("合成结果上限16KiB".into())}
                            let a=h.iter().find_map(|f|if let WorkflowFact::Attempt(a)=f{(a.id==*attempt_id).then_some(a)}else{None}).ok_or("尝试不存在")?;
                            finish_attempt(&h,&r,&b,&FinishAttempt{id:id()?,attempt_id:attempt_id.clone(),stage_result_id:id()?,
                                outcome:*outcome,reported_provider:a.provider.clone(),input_fingerprint:a.input_fingerprint.clone(),finished_ms:now,
                                usage:Usage{input_tokens:None,output_tokens:None,cache_tokens:None,kind:UsageKind::Unknown},cost:cost_record(cost.clone()),
                                raw_response:raw.as_bytes().to_vec(),candidate:None,transport_status:None,
                                detail:"人工录入本地合成结果；实际模型未知，未调用API".into()}).map_err(err)?
                        },
                        Command::ReconcileUnknown{attempt_id,cause,reason,..}=>{
                            if reason.trim().is_empty(){return Err("结果未知恢复需要明确原因".into())}
                            let a=h.iter().find_map(|f|if let WorkflowFact::Attempt(a)=f{(a.id==*attempt_id).then_some(a)}else{None}).ok_or("尝试不存在")?;
                            finish_attempt(&h,&r,&b,&FinishAttempt{id:id()?,attempt_id:attempt_id.clone(),stage_result_id:id()?,
                                outcome:AttemptOutcome::ResultUnknown,reported_provider:a.provider.clone(),input_fingerprint:a.input_fingerprint.clone(),finished_ms:now,
                                usage:Usage{input_tokens:None,output_tokens:None,cache_tokens:None,kind:UsageKind::Unknown},cost:cost_record(CostStatus::Unknown),
                                raw_response:vec![],candidate:None,transport_status:None,
                                detail:format!("执行恢复：{}；{}；未自动重发或确认外部结果",cause.label(),reason)}).map_err(err)?
                        },
                        Command::Retry{attempt_id,accepts_possible_duplicate_charge,reason,..}=>vec![WorkflowFact::Retry(RetryApproval{id:id()?,task_id:task_id.clone(),previous_attempt_id:attempt_id.clone(),accepts_possible_duplicate_charge:*accepts_possible_duplicate_charge,approved_by:self.owner.clone(),approved_ms:now,reason:reason.clone()})],
                        Command::ResolveCost{attempt_id,cost,reason,..}=>vec![WorkflowFact::Cost(CostResolution{id:id()?,task_id:task_id.clone(),attempt_id:attempt_id.clone(),cost:cost_record(cost.clone()),confirmed_by:self.owner.clone(),confirmed_ms:now,reason:reason.clone()})],
                        Command::Review{decision,reason,..}=>vec![WorkflowFact::Review(HumanReview{id:id()?,task_id:task_id.clone(),expected_history_fingerprint:fingerprint(&h),decision:*decision,reviewed_ms:now,reviewed_by:self.owner.clone(),reason:reason.clone()})],
                        Command::Cancel{reason,..}=>vec![WorkflowFact::Cancelled(Cancellation{id:id()?,task_id:task_id.clone(),cancelled_ms:now,cancelled_by:self.owner.clone(),reason:reason.clone()})],_=>unreachable!()
                    };(h,r,b,scope,task_id.clone(),additions)
                }
            };
            let review_fingerprint=store::identity_review_fingerprint(cn,&scope,&task_id).map_err(err)?;
            for f in &additions{validate_append(&h,f,&r,&b).map_err(err)?;h.push(f.clone());}
            let report=report(&h,&r,&b,&task_id).map_err(err)?;
            Ok(Box::new(Preview{token:id()?,owner:self.owner.clone(),prepared_ms:now,scope,task_id,command,review_fingerprint,additions,report:Box::new(report)}))
        })())).map_err(err)?
    }
    pub fn ai_confirm(&mut self, p: &Preview, confirmed: bool, now: i64) -> Result<(), String> {
        self.ai_writable()?;
        if !confirmed
            || p.owner != self.owner
            || now < p.prepared_ms
            || now - p.prepared_ms > 300000
        {
            return Err("AI动作预览未确认、过期或身份不一致".into());
        }
        audit(self.vault.database(), &self.owner)?;
        store::apply_identity_review(
            self.vault.database(),
            &p.scope,
            &p.task_id,
            &p.review_fingerprint,
            &p.additions,
        )
        .map_err(err)
    }
}
