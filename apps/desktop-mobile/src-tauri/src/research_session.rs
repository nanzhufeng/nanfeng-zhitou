//! Shared publication lease coordination. identity_research remains the fact owner.
use nanfeng_storage::{credentials::KeyRepository, identity_research::Preview, ledger_workflow::Ledger};

/// Ephemeral review leases only. Ledger owns calculation, frozen sources and writes.
#[derive(Default)]
pub(crate) struct InvestmentSession {
    valuation: Option<Box<nanfeng_storage::identity_valuation::Preview>>,
    valuation_cancelled: Option<String>,
    observation: Option<Box<nanfeng_storage::identity_valuation::ObservationPreview>>,
    review: Option<Box<nanfeng_storage::research::reviews::Preview>>,
    meeting: Option<Box<nanfeng_storage::research::meeting_calendar::Preview>>,
    decision: Option<Box<nanfeng_storage::research::decisions::Preview>>,
    corporate_source: Option<Box<nanfeng_storage::corporate_return_sources::Preview>>,
    scope: Option<Box<nanfeng_storage::fund_portfolio::Preview>>,
    portfolio_return: Option<Box<nanfeng_storage::portfolio_returns::scoped::Preview>>,
}
impl InvestmentSession {
    pub(crate) fn clear(&mut self) { self.valuation = None; self.valuation_cancelled = None; self.observation = None; self.decision = None; self.meeting=None; self.review=None; self.corporate_source=None; self.scope=None; self.portfolio_return=None; }
    pub(crate) fn invalidate(&mut self, operation: &crate::ledger::Request) {
        use crate::ledger::Request as F;
        if !crate::fund_session::preserves_settlement(operation) {
            if !matches!(operation, F::ValuationFinish { .. }) { self.valuation = None; }
            if !matches!(operation, F::ValuationObservationFinish { .. }) { self.observation = None; }
            if !matches!(operation, F::InvestmentReviewFinish { .. }) { self.review = None; }
            if !matches!(operation, F::MeetingFinish { .. }) { self.meeting = None; }
            if !matches!(operation, F::TypedDecisionFinish { .. }) { self.decision = None; }
            if !matches!(operation,F::CorporateSourceFinish{..}) {self.corporate_source=None;}
            if !matches!(operation,F::SummaryScopeFinish{..}) {self.scope=None;}
            if !matches!(operation,F::PortfolioReturnFinish{..}) {self.portfolio_return=None;}
        }
    }
    #[inline(never)]
    pub(crate) fn handle_review<K: KeyRepository>(&mut self, ledger: &mut Ledger<K>,
        result: &mut Option<Box<crate::ledger::Response>>, operation: &crate::ledger::Request,
        now: i64) -> Result<bool,String> {
        use crate::ledger::Request as F;
        let mut response=match operation {
            F::InvestmentReviewPrepare { draft } => {
                let preview=Box::new(ledger.prepare_investment_review((**draft).clone(),now)?);
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;
                response.investment_review_preview=Some(preview.clone());self.review=Some(preview);response
            }
            F::InvestmentReviewFinish { token,publish,confirmed } => {
                let preview=self.review.take().ok_or("复盘预览已失效")?;
                if &preview.token!=token || *publish && !*confirmed {return Err("复盘预览标识或复选确认无效".into());}
                let frozen=ledger.finish_investment_review(&preview,*publish,now)?;
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;
                response.investment_review_frozen=frozen.map(Box::new);
                response.investment_review_view=Some(Box::new(ledger.investment_review_view()?));response
            }
            _=>return Ok(false),
        };
        response.files=ledger.recent_files()?;*result=Some(Box::new(response));Ok(true)
    }
    #[inline(never)]
    pub(crate) fn handle_meeting<K: KeyRepository>(&mut self, ledger: &mut Ledger<K>,
        result: &mut Option<Box<crate::ledger::Response>>, operation: &crate::ledger::Request,
        now: i64) -> Result<bool,String> {
        use crate::ledger::Request as F;
        let mut response=match operation {
            F::MeetingPlanPrepare { .. } | F::MeetingPlanRevisionPrepare { .. }
            | F::MeetingPlanCancelPrepare { .. } | F::MeetingArchivePrepare { .. } => {
                let preview=Box::new(match operation {
                    F::MeetingPlanPrepare { draft } => ledger.prepare_meeting_plan((**draft).clone(),now)?,
                    F::MeetingPlanRevisionPrepare { parent,draft } => ledger.prepare_meeting_plan_revision(parent,(**draft).clone(),now)?,
                    F::MeetingPlanCancelPrepare { parent,reason } => ledger.prepare_meeting_plan_cancel(parent,reason.clone(),now)?,
                    F::MeetingArchivePrepare { draft } => ledger.prepare_meeting_archive((**draft).clone(),now)?,
                    _=>unreachable!("meeting preparation matched above"),
                });
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;
                response.meeting_preview=Some(preview.clone());self.meeting=Some(preview);response
            }
            F::MeetingFinish { token,publish,confirmed } => {
                use nanfeng_storage::research::meeting_calendar::Fact;
                let preview=self.meeting.take().ok_or("会议预览已失效")?;
                if &preview.token!=token || *publish && !*confirmed {return Err("会议预览标识或复选无效".into());}
                let saved=ledger.finish_meeting(&preview,*publish,now)?;
                let selection=match &saved {
                    Some(Fact::Plan(p))=>(Some(p.id.as_str()),None),
                    Some(Fact::Cancelled(c))=>(Some(c.plan_id.as_str()),None),
                    Some(Fact::Archive(a))=>(Some(a.draft.plan_id.as_str()),Some(a.draft.index)),
                    None=>(None,None),
                };
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;
                response.meeting_view=Some(Box::new(ledger.meeting_view(selection.0,selection.1,now)?));
                response.meeting_saved=saved.map(Box::new);response
            }
            _=>return Ok(false),
        };
        response.files=ledger.recent_files()?;*result=Some(Box::new(response));Ok(true)
    }
    pub(crate) fn handle<K: KeyRepository>(&mut self, ledger: &mut Ledger<K>,
        result: &mut Option<Box<crate::ledger::Response>>, operation: &crate::ledger::Request,
        now: i64) -> Result<bool, String> {
        use crate::ledger::Request as F;
        let mut response = match operation {
            F::ValuationObservationPrepare { .. }
            | F::ValuationObservationFromSummaryPrepare { .. }
            | F::ValuationObservationFromSummaryConcentrationPrepare { .. } => {
                let preview = Box::new(match operation {
                    F::ValuationObservationPrepare { observation } =>
                        ledger.valuation_observation_prepare(observation, now)?,
                    F::ValuationObservationFromSummaryPrepare { observation, summary_id } =>
                        ledger.valuation_observation_from_summary_prepare(observation, summary_id, now)?,
                    F::ValuationObservationFromSummaryConcentrationPrepare { observation, summary_id, mappings } =>
                        ledger.valuation_observation_from_summary_concentration_prepare(observation, summary_id, mappings.clone(), now)?,
                    _ => unreachable!("observation prepare variants matched above"),
                });
                let mut response = crate::ledger::execute(ledger, F::Accounts, now)?;
                response.valuation_observation_preview = Some(preview.clone());
                self.observation = Some(preview);
                response
            }
            F::ValuationObservationFinish { token, publish, confirmed } => {
                let preview = self.observation.take().ok_or("请重新预览人工机会观察")?;
                if &preview.token != token { return Err("机会观察预览标识不一致".into()); }
                if *publish { ledger.valuation_observation_confirm(&preview, *confirmed, now)?; }
                crate::ledger::execute(ledger, F::Accounts, now)?
            }
            F::PortfolioReturnPrepare{draft}=>{
                let preview=Box::new(ledger.prepare_portfolio_return((**draft).clone(),now)?);
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;
                response.portfolio_return_preview=Some(preview.clone());self.portfolio_return=Some(preview);response
            }
            F::PortfolioReturnFinish{token,publish,confirmed,period_coverage}=>{
                let preview=self.portfolio_return.take().ok_or("收益预览已失效")?;
                if preview.id!=*token||*publish&&!*confirmed{return Err("收益预览标识或复选确认无效".into())}
                let frozen=ledger.finish_portfolio_return_with_period_coverage(&preview,*publish,period_coverage.clone(),now)?;
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;
                response.portfolio_return_frozen=frozen.map(Box::new);response.portfolio_return_history=Some(ledger.portfolio_return_history()?);response
            }
            F::SummaryScopePrepare{draft}=>{
                let pending=Box::new(ledger.prepare_fund_portfolio_scope(draft.clone(),now)?);
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;
                response.summary_scope_preview=Some(pending.clone());self.scope=Some(pending);response
            }
            F::SummaryScopeFinish{token,publish,confirmed}=>{
                let pending=self.scope.take().ok_or("范围预览已失效")?;
                if pending.id!=*token||*publish&&!*confirmed{return Err("范围预览标识无效或未明确复选确认".into())}
                let scope=ledger.finish_fund_portfolio_scope(&pending,*publish,now)?;
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;
                response.summary_scope=scope.map(Box::new);response.summary_scope_inventory=Some(Box::new(ledger.fund_portfolio_inventory()?));response
            }
            F::CorporateSourcePrepare{input}=>{
                let preview=Box::new(ledger.prepare_corporate_source((**input).clone(),now)?);
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;
                response.corporate_source_preview=Some(preview.clone());self.corporate_source=Some(preview);response
            }
            F::CorporateSourceFinish{token,publish,confirmed}=>{
                let preview=self.corporate_source.take().ok_or("公司行动来源预览已失效")?;
                if &preview.token!=token||*publish&&!*confirmed{return Err("公司行动来源标识或复选无效".into())}
                let frozen=ledger.finish_corporate_source(&preview,*publish,now)?;
                let mut response=crate::ledger::execute(ledger,F::Accounts,now)?;response.corporate_source_frozen=frozen.map(Box::new);response
            }
            F::ValuationPrepare { candidate_id, reason } => {
                let preview = Box::new(ledger.valuation_prepare(candidate_id, reason, now)?);
                let mut response = crate::ledger::execute(ledger, F::Accounts, now)?;
                response.valuation_preview = Some(preview.clone());
                self.valuation = Some(preview);
                response
            }
            F::ValuationFinish { token, publish, confirmed } => {
                // Retrying a known cancellation must not recreate or consume a lease.
                let publication = if !*publish && self.valuation_cancelled.as_ref() == Some(token) {
                    None
                } else {
                    let preview = self.valuation.take().ok_or("请重新预览人工估值发布")?;
                    if &preview.token != token { return Err("估值预览标识不一致".into()); }
                    if *publish { Some(Box::new(ledger.valuation_publish(&preview, *confirmed, now)?)) } else { None }
                };
                if !*publish { self.valuation_cancelled = Some(token.clone()); }
                let mut response = crate::ledger::execute(ledger, F::Accounts, now)?;
                response.valuation_publication = publication;
                if !*publish { response.valuation_cancelled_token = Some(token.clone()); }
                response
            }
            F::TypedDecisionPrepare { draft } => {
                let preview = Box::new(ledger.prepare_typed_decision((**draft).clone(), now)?);
                let mut response = crate::ledger::execute(ledger, F::Accounts, now)?;
                response.typed_decision_preview = Some(preview.clone());
                self.decision = Some(preview);
                response
            }
            F::TypedDecisionFinish { token, publish, confirmed } => {
                let preview = self.decision.take().ok_or("决定预览已失效")?;
                if &preview.token != token || *publish && !*confirmed {
                    return Err("决定预览标识或复选确认无效".into());
                }
                let frozen = ledger.finish_typed_decision(&preview, *publish, now)?;
                let mut response = crate::ledger::execute(ledger, F::Accounts, now)?;
                response.typed_decision_frozen = frozen.map(Box::new);
                response.typed_decision_view = Some(Box::new(ledger.typed_decision_view(now)?));
                response
            }
            _ => return Ok(false),
        };
        response.files = ledger.recent_files()?;
        *result = Some(Box::new(response));
        Ok(true)
    }
}

pub(crate) fn publication<K: KeyRepository>(
    ledger: &mut Ledger<K>,
    pending: &mut Option<Preview>,
    result: &mut Option<Box<crate::ledger::Response>>,
    operation: &crate::ledger::Request,
    now: i64,
) -> Result<bool, String> {
    match operation {
        crate::ledger::Request::ResearchPrepare { candidate_id, reason } => {
            *pending = None;
            let preview = ledger.research_prepare(candidate_id, reason, now)?;
            *pending = Some(preview.clone());
            let mut response = crate::ledger::execute(ledger, crate::ledger::Request::Accounts, now)?;
            response.files = ledger.recent_files()?;
            response.research_preview = Some(Box::new(preview));
            *result = Some(Box::new(response));
            Ok(true)
        }
        crate::ledger::Request::ResearchFinish { token, publish, confirmed } => {
            let preview = pending.take().ok_or("请重新预览人工发布")?;
            if &preview.token != token { return Err("研究预览标识不一致".into()); }
            let publication = if *publish { Some(ledger.research_publish(&preview, *confirmed, now)?) } else { None };
            let mut response = crate::ledger::execute(ledger, crate::ledger::Request::Accounts, now)?;
            response.files = ledger.recent_files()?;
            response.research_publication = publication.map(Box::new);
            *result = Some(Box::new(response));
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Android has no authorized image/PDF OCR lease yet. Never accept caller-made OCR.
pub(crate) fn mobile_save_allowed(fact: &nanfeng_core::research::ResearchFact) -> bool {
    match fact {
        nanfeng_core::research::ResearchFact::Original(original) =>
            original.archive_extraction.as_ref().is_none_or(|extraction|
                !matches!(extraction.format.as_str(), "png" | "jpeg")
                && extraction.image_ocr.is_none() && extraction.pdf_scan.is_none()),
        _ => true,
    }
}
