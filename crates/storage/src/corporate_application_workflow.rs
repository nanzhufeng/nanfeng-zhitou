//! Identity-owned archive -> human review -> existing action application transaction.
use crate::action_application::{self, FinancialPrefix};
use nanfeng_core::{action_application::*, corporate_action_proposals::CorporateActionProposal,
    corporate_action_reviews::{CorporateActionReview, ReviewDecision, proposal_output_fingerprint},
    corporate_action_apply_authorizations::CorporateActionApplyAuthorization,
    corporate_actions::CorporateActionKind, decimal::DecimalValue, research::fingerprint};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    #[serde(default,skip_serializing_if="Option::is_none")] pub spin_off:Option<SpinOffReview>,
    pub source_id: String, pub event_key: String, pub account: String,
    pub flat_at_ms: i64, pub history_through_ms: i64, pub history_evidence: String,
    pub withholding_tax: Option<DecimalValue>, pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Preview { pub token: String, pub draft: Draft, pub candidate: ActionCandidate, pub prefix: FinancialPrefix }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct SpinOffReview{pub successor_listing:String,pub cost_numerator:DecimalValue,pub cost_denominator:DecimalValue}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Saved { pub token: String, pub record: ActionRecord }
impl<K: crate::credentials::KeyRepository> crate::ledger_workflow::Ledger<K> {
    pub fn prepare_corporate_application(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?; self.pending_corporate_application = None;
        if !(0..=253402300799999).contains(&now) || draft.flat_at_ms < 0 || draft.history_through_ms > now
            || draft.history_through_ms < draft.flat_at_ms || draft.history_evidence.trim().is_empty()
            || draft.history_evidence.len() > 2048 || draft.reason.trim().is_empty() || draft.reason.len() > 2048 {
            return Err("公司行为完整历史与审阅依据无效".into());
        }
        let archive = self.corporate_source_read(&draft.source_id)?;
        self.broker_corporate_validate(&archive.body,Some(&draft.account),now)?;
        if archive.confirmed_ms > now { return Err("公司行为档案尚未确认".into()); }
        let extracted = archive.body.events.iter().find(|e| e.event.event_key == draft.event_key).ok_or("公司行为事件不存在")?;
        if !extracted.issues.is_empty() { return Err("公司行为条款缺项须先补来源".into()); }
        let observation = extracted.observation.as_ref().ok_or("公司行为未形成规范观察")?;
        if !matches!(observation.kind, CorporateActionKind::CashDividend | CorporateActionKind::Split | CorporateActionKind::ReverseSplit | CorporateActionKind::StockDividend | CorporateActionKind::SpinOff) {
            return Err("当前本人入口仅支持现金分红、拆并股、股票股息与明确单后继分拆".into());
        }
        let info = self.account(&draft.account)?;
        if info.currency != archive.body.context.currency { return Err("公司行为账户与证券币种不一致".into()); }
        let c = &archive.body.context;
        let request = ActionRequest { scope: ActionScope { context: self.context(&info), catalog: c.catalog.clone(), instrument: c.instrument.clone(), listing: c.listing.clone(), listing_revision: c.revision, unit: "listing_unit".into(),
            history: Some(ActionHistory { flat_at_ms: draft.flat_at_ms, actions_through_ms: draft.history_through_ms, recorded_ms: now, evidence: draft.history_evidence.clone() }) }, business_ms: draft.history_through_ms, known_ms: now };
        let dividend = observation.kind == CorporateActionKind::CashDividend;
        if dividend && (draft.withholding_tax.is_none() || extracted.event.payment_ms.is_none() || extracted.event.cash_currency.as_deref() != Some(info.currency.as_str())) {
            return Err("分红付款时点、支付币种与明确税款必须核对".into());
        }
        if !dividend && draft.withholding_tax.is_some() { return Err("拆并股或股票股息不能附加现金分红税款".into()); }
        let mut details = ActionDetails { confirmed: true, currency: info.currency, unit: "listing_unit".into(), entitlement_ms: observation.effective_ms,
            payable_ms: if dividend { extracted.event.payment_ms } else { None }, exercise_deadline_ms: None, successor_cost_numerator: None, successor_cost_denominator: None, successor_listing: None, successor_listing_revision: None,
            successor_allocations: vec![], successor_fx: None, successor_allocation_fx: vec![], withholding_tax: draft.withholding_tax, withholding_tax_jurisdiction: None, evidence: draft.reason.clone() };
        if observation.kind==CorporateActionKind::SpinOff{
            let review=draft.spin_off.as_ref().ok_or("SO独立成本分配与后继证券须明确核对")?;
            if !observation.terms.successors.is_empty(){return Err("当前SO入口仅支持明确单后继；多后继须独立逐项分配协议".into())}
            let (successor,revision)=self.terminal_security(&review.successor_listing)?;
            if Some(&successor.instrument)!=observation.terms.successor_instrument.as_ref()||successor.catalog!=c.catalog||successor.currency!=c.currency||successor.kind!=nanfeng_core::securities::InstrumentKind::Stock||successor.from_ms>observation.effective_ms||successor.listing==c.listing||!review.cost_numerator.is_positive()||!review.cost_denominator.checked_sub_exact(review.cost_numerator).map_err(|_|"SO成本分配无效")?.is_positive(){return Err("SO后继证券或独立成本分配不匹配".into())}
            if archive.body.input.source==crate::broker_corporate_sources::SOURCE{let source:crate::broker_corporate_sources::Review=serde_json::from_str(&archive.body.input.reason).map_err(|_|"SO来源绑定无效")?;if source.successor_listing.as_deref()!=Some(review.successor_listing.as_str()){return Err("SO后继listing与已确认来源不一致".into())}}
            details.successor_cost_numerator=Some(review.cost_numerator);details.successor_cost_denominator=Some(review.cost_denominator);details.successor_listing=Some(successor.listing);details.successor_listing_revision=Some(revision);
        }else if draft.spin_off.is_some(){return Err("非SO事件不能附加后继成本条款".into())}
        let db = self.vault.database();
        let prefix = db.read(FinancialPrefix::capture).map_err(|e| e.to_string())?;
        let (report, candidate) = action_application::preview(db, &request, &observation.id, &details).map_err(|e| e.to_string())?;
        let candidate = candidate.ok_or_else(|| format!("公司行为无法生成可确认提案，需核对完整历史与条款：{}", report.issue.as_deref().unwrap_or("unknown")))?;
        if !matches!(candidate.proposal, CorporateActionProposal::Proposal { .. }) { return Err("公司行为提案不可应用".into()); }
        if db.read(FinancialPrefix::capture).map_err(|e| e.to_string())? != prefix { return Err("公司行为来源已变化，请重新预览".into()); }
        let preview = Preview { token: fingerprint(&candidate), draft, candidate, prefix };
        self.pending_corporate_application = Some(Box::new(preview.clone())); Ok(preview)
    }
    pub fn read_corporate_application(&mut self, token: &str) -> Result<Option<Saved>, String> {
        if token.len()!=64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) { return Err("公司行为预览标识无效".into()); }
        let record = action_application::read_applied_record(self.vault.database(), &self.owner, &token[..32]).map_err(|e| e.to_string())?;
        let Some(record) = record else { return Ok(None); };
        match &record.body { ActionRecordBody::Apply { candidate, .. } if fingerprint(candidate.as_ref()) == token => Ok(Some(Saved { token: token.into(), record })), _ => Err("公司行为回执不属于本次预览".into()) }
    }
    pub fn inspect_corporate_application(&mut self,token:&str,now:i64)->Result<nanfeng_core::action_application::ActionReport,String>{
        let saved=self.read_corporate_application(token)?.ok_or("公司行为应用回执不存在")?;
        let ActionRecordBody::Apply{candidate,..}=&saved.record.body else{return Err("公司行为回执类型无效".into())};
        let mut request=candidate.request.clone();request.known_ms=now;
        action_application::inspect(self.vault.database(),&request).map_err(|e|e.to_string())
    }
    pub fn finish_corporate_application(&mut self, token: &str, confirmed: bool, now: i64) -> Result<Option<Saved>, String> {
        self.financial_writable()?;
        if !confirmed { return Ok(None); }
        if let Some(saved) = self.read_corporate_application(token)? { return Ok(Some(saved)); }
        let p = self.pending_corporate_application.as_ref().ok_or("公司行为预览已失效")?.as_ref().clone();
        let archive=self.corporate_source_read(&p.draft.source_id)?;
        self.broker_corporate_validate(&archive.body,Some(&p.draft.account),now)?;
        if p.token != token || now < p.candidate.request.known_ms || now > 253402300799999 { return Err("公司行为标识或确认时刻无效".into()); }
        if self.vault.database().read(FinancialPrefix::capture).map_err(|e| e.to_string())? != p.prefix { return Err("公司行为来源已变化，请重新预览".into()); }
        let CorporateActionProposal::Proposal { action_id, position_id, source_fingerprint, .. } = &p.candidate.proposal else { return Err("公司行为提案不可应用".into()); };
        let review = CorporateActionReview { id: fingerprint(&(token,"review"))[..32].into(), action_id: action_id.clone(), position_id: position_id.clone(), proposal_input_fingerprint: source_fingerprint.clone(), proposal_output_fingerprint: proposal_output_fingerprint(&p.candidate.proposal), decision: ReviewDecision::Approve, reviewer: self.owner.clone(), reason: p.draft.reason.clone(), recorded_ms: now, supersedes: None };
        let authorization = CorporateActionApplyAuthorization { id: fingerprint(&(token,"authorization"))[..32].into(), review_id: review.id.clone(), action_id: action_id.clone(), position_id: position_id.clone(), proposal_input_fingerprint: source_fingerprint.clone(), proposal_output_fingerprint: review.proposal_output_fingerprint.clone(), operator: self.owner.clone(), reason: p.draft.reason.clone(), recorded_ms: now };
        let command = ApplyAction { id: token[..32].into(), request: p.candidate.request.clone(), action_id: action_id.clone(), details: p.candidate.details.clone(), expected_fingerprint: fingerprint(&p.candidate), review, authorization, recorded_ms: now };
        let record = action_application::apply_at_financial_prefix(self.vault.database(), &command, &nanfeng_core::portfolio_projection::ProjectionActor::Human { user_id: self.owner.clone() }, &p.prefix).map_err(|e| e.to_string())?;
        self.pending_corporate_application = None; Ok(Some(Saved { token: token.into(), record }))
    }
}
