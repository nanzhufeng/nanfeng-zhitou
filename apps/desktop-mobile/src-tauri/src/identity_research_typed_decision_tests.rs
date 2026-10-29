#[test]
fn g12_sell_total_return_normal_report_frozen_reopen() {
    use crate::ledger::Request as F;
    use nanfeng_core::research::{sell_followup as c, sell_total_return::ComparisonOutcome};
    use nanfeng_storage::research::sell_followup as sf;
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let (plan_id, plan) = native_total_return_plan(&mut r, &p);
    let mut selection = native_total_return_selection(r.finance.as_mut().unwrap(), &plan);
    selection.benchmark = Some(native_total_return_benchmark_selection(r.finance.as_mut().unwrap(), &plan));
    selection.known_ms = plan.dues[0].due_ms + 120;
    let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation) });
    send(&mut r, F::SellFollowupView).unwrap();
    let initial = r.finance_result.take().unwrap();
    let draft = Box::new(sf::ReportDraft {
        price: None, total_return: Some(selection), plan_id, months: 1, parent: None, review_id: None,
        body: c::ReportBody {
            reason_assessment: "Review original synthetic cash need, retain original decision".into(),
            information_vs_outcome: "Later price does not prove original reasoning wrong".into(),
            short_term_volatility: "One natural month is a limited observation".into(),
            rule_review: "Canonical partial sale is a fact, association was retrospective".into(),
            absolute_performance_gap: "Program total return includes declared fund events".into(),
            benchmark_performance_gap: "Compare only frozen same-currency endpoints".into(),
            data_gaps: "Synthetic sources do not establish real source accuracy".into(),
            revision_reason: "First human report".into(),
        },
    });
    send(&mut r, F::SellReportPrepare { draft }).unwrap();
    let preview = r.finance_result.take().unwrap();
    let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
    send(&mut r, F::SellFollowupFinish { token, publish: true, confirmed: true }).unwrap();
    let saved = r.finance_result.take().unwrap();
    send(&mut r, F::SellFollowupView).unwrap();
    let before = r.finance_result.take().unwrap();
    let report = &before.sell_followup_view.as_ref().unwrap().reports[0];
    let report_bytes = serde_json::to_vec(report).unwrap();
    let total = report.sources.total_return.as_ref().unwrap();
    let ComparisonOutcome::Exact { rate_difference, relative_wealth_ratio, .. } = &total.comparison.as_ref().unwrap().result else { panic!("Expected exact frozen benchmark comparison") };
    assert_eq!((rate_difference.numerator.as_str(), rate_difference.denominator.as_str()), ("1", "10"));
    assert_eq!((relative_wealth_ratio.numerator.as_str(), relative_wealth_ratio.denominator.as_str()), ("11", "10"));
    assert_eq!(report.draft.body.information_vs_outcome, "Later price does not prove original reasoning wrong");
    let original_plan_bytes = serde_json::to_vec(&plan).unwrap();
    r.lock();
    assert!(send(&mut r, F::SellFollowupView).is_err());
    r.act(Request::Offline { key: p.key() }).unwrap();
    send(&mut r, F::Open { create: false }).unwrap();
    send(&mut r, F::SellFollowupView).unwrap();
    let reopened = r.finance_result.take().unwrap();
    let history = reopened.sell_followup_view.as_ref().unwrap();
    assert_eq!(history.reports.len(), 1);
    assert_eq!(serde_json::to_vec(&history.reports[0]).unwrap(), report_bytes);
    assert_eq!(serde_json::to_vec(&history.plans[0]).unwrap(), original_plan_bytes);
    println!("G12_SELL_TOTAL_RETURN_NATIVE={}", serde_json::json!({"initial":initial,"preview":preview,"saved":saved,"before":before,"reopened":reopened,"reportBytesPreserved":true,"planBytesPreserved":true,"retrospectiveOnly":true}));
}

#[test]
fn g12_review_alert_identity_and_recovery_readonly_contract() {
    use crate::ledger::Request as F;
    let (temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance {
        key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation),
    });
    let handle = || F::ReviewAlertHandle {
        review_id: "11111111111111111111111111111111".into(),
        action_id: "22222222222222222222222222222222".into(),
        choice: nanfeng_storage::business_alerts::Choice::Acknowledge,
        snoozed_until_ms: None, reason: "Denied operation must not reach domain".into(),
    };
    send(&mut r, F::Open { create: true }).unwrap();
    for operation in [F::ReviewAlertView, handle()] {
        assert_eq!(r.act(Request::Finance { key: p.key(), access_id: "stale-access".into(), operation: Box::new(operation) }).unwrap_err(), "IDENTITY_MISMATCH");
    }
    for operation in [F::ReviewAlertView, handle()] {
        assert_eq!(r.act(Request::Finance { key: "other-identity".into(), access_id: r.access_id.clone(), operation: Box::new(operation) }).unwrap_err(), "IDENTITY_MISMATCH");
    }
    r.lock();
    for operation in [F::ReviewAlertView, handle()] { assert!(send(&mut r, operation).is_err()); }
    r.act(Request::Offline { key: p.key() }).unwrap();
    send(&mut r, F::Open { create: false }).unwrap();
    r.denied.insert(p.key());
    for operation in [F::ReviewAlertView, handle()] { assert_eq!(send(&mut r, operation).unwrap_err(), "DEVICE_REVOKED"); }
    r.denied.clear();
    send(&mut r, F::ReviewAlertView).unwrap();
    assert!(r.finance_result.take().unwrap().review_alert_handling.unwrap().is_empty());
    let main = r.finance.as_mut().unwrap();
    let backup = main.backup_finance(&temp.path().join("backups")).unwrap();
    let code = main.reveal_recovery(&backup.id).unwrap();
    send(&mut r, F::RecoveryPrepare { raw: std::fs::read(backup.package_path).unwrap(), recovery_code: code.to_string() }).unwrap();
    let token = r.finance_result.take().unwrap().recovery_preview.unwrap().token;
    send(&mut r, F::RecoveryConfirm { token }).unwrap();
    let workspace = r.finance_workspace.clone().unwrap();
    assert!(r.finance_result.as_ref().unwrap().readonly);
    send(&mut r, F::ReviewAlertView).unwrap();
    let read = r.finance_result.take().unwrap();
    assert!(read.readonly);
    assert!(read.review_alert_handling.unwrap().is_empty());
    assert!(send(&mut r, handle()).unwrap_err().contains("只读"));
    send(&mut r, F::RecoveryOpen { workspace: Some(workspace) }).unwrap();
    send(&mut r, F::ReviewAlertView).unwrap();
    assert!(r.finance_result.take().unwrap().review_alert_handling.unwrap().is_empty());
    send(&mut r, F::RecoveryOpen { workspace: None }).unwrap();
    send(&mut r, F::ReviewAlertView).unwrap();
    assert!(!r.finance_result.as_ref().unwrap().readonly);
    assert!(r.finance_result.take().unwrap().review_alert_handling.unwrap().is_empty());
    r.cache.set_state(&p.key(), "revoked", false).unwrap();
    for operation in [F::ReviewAlertView, handle()] { assert!(send(&mut r, operation).is_err()); }
}

#[test]
fn g12_review_alert_empty_authenticated_workspace() {
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation) });
    send(&mut r, crate::ledger::Request::Open { create: true }).unwrap();
    send(&mut r, crate::ledger::Request::ReviewAlertView).unwrap();
    assert!(r.finance_result.as_ref().unwrap().review_alert_handling.as_ref().unwrap().is_empty());
}

#[test]
fn g12_review_alert_direct_ledger_authenticated_workspace() {
    let (temp, mut r, _p) = runtime();
    let response = crate::ledger::execute_context(r.finance.as_mut().unwrap(), crate::ledger::Request::ReviewAlertView, clock(), Some(temp.path()), None).unwrap();
    assert!(response.review_alert_handling.unwrap().is_empty());
}

#[test]
fn g12_research_typed_decision_execution_frozen_reopen() {
    use crate::ledger::Request as F;
    use nanfeng_storage::research::decisions::{self as d, links as e};
    use nanfeng_core::research::*;
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance {
        key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation),
    });
    send(&mut r, F::Open { create: true }).unwrap();
    let now = clock();
    let l = r.finance.as_mut().unwrap();
    let a = l.preview(Input::Account { label: "G12 isolated account".into(), opening: "100".parse().unwrap(), opening_ms: 1, evidence: "synthetic independent USD100".into() }, 100).unwrap();
    let account = l.confirm(&a.token, 101).unwrap().result.account.id;
    let t = l.preview(Input::Trade { account: account.clone(), side: nanfeng_core::trade_executions::TradeSide::Buy, quantity: "2".parse().unwrap(), price: "10".parse().unwrap(), fee: "1".parse().unwrap(), tax: "0".parse().unwrap(), trade_ms: 110, settlement_ms: 110, evidence: "G12 canonical retrospective buy".into() }, 120).unwrap();
    let trade = l.confirm(&t.token, 121).unwrap().result.trades[0].clone();
    let offset = freeze_current_market_quote(l, &trade.listing, now);
    let (selection, _) = seed_published_thesis(&mut r, &p);
    assert_eq!(selection.entity, trade.instrument);
    send(&mut r, F::ResearchView { selection: selection.clone() }).unwrap();
    let research = r.finance_result.take().unwrap();
    let original = research.research_view.as_ref().unwrap().report.publications[0].clone();
    send(&mut r, F::ValuationView { selection: nanfeng_storage::identity_valuation::Selection { catalog: selection.catalog.clone(), entity: selection.entity.clone() } }).unwrap();
    let references = r.finance_result.take().unwrap();
    send(&mut r, F::TypedDecisionListings { catalog: selection.catalog.clone() }).unwrap();
    let listings = r.finance_result.take().unwrap();
    send(&mut r, F::TypedDecisionView).unwrap();
    let initial = r.finance_result.take().unwrap();
    let body = serde_json::from_value(serde_json::json!({"currency":"USD","listing":trade.listing,"listing_revision":trade.listing_revision,"title":"G12 original research buy decision","stage":"decision","action":"buy","planned_price":"10","planned_quantity":"2","planned_amount":"20","target_weight":null,"missing_values":"No portfolio target weight declared","reason":"Retain original published evidence","assumptions":"growth","risks":"cost","invalidation":"decline","alternatives":"wait","opportunity_cost":"cash","validation_ms":now+86400000,"validation_metric":"next report","confidence":60,"revision_reason":"human first record"})).unwrap();
    let mut body: nanfeng_core::research::decisions::Body = body;
    body.validation_ms = (now / 86400000 + 1) * 86400000;
    let draft = Box::new(d::Draft { parent: None, opportunity_id: None, account: account.clone(), catalog: trade.catalog.clone(), instrument: trade.instrument.clone(), decision_ms: None, research_ids: vec![original.id.clone()], valuation_ids: vec![], snapshot_policy: d::SnapshotPolicy { market_offset: offset, market_max_age: 86400000, fx_max_age: 86400000 }, body });
    send(&mut r, F::TypedDecisionPrepare { draft }).unwrap();
    let preview = r.finance_result.take().unwrap();
    let token = r.typed_decision_pending.as_ref().unwrap().token.clone();
    send(&mut r, F::TypedDecisionFinish { token, publish: true, confirmed: true }).unwrap();
    let saved = r.finance_result.take().unwrap();
    let decision = saved.typed_decision_frozen.as_ref().unwrap().clone();
    assert_eq!(decision.draft.research_ids, vec![original.id.clone()]);
    assert_eq!(decision.draft.body.title, "G12 original research buy decision");
    assert_eq!(decision.sources.research.len(), 1);
    let frozen_research = serde_json::to_value(&decision.sources.research[0]).unwrap();
    assert_eq!(frozen_research["fact"], serde_json::to_value(&original).unwrap());
    let decision_bytes = serde_json::to_vec(&decision).unwrap();
    send(&mut r, F::TypedDecisionView).unwrap();
    let read_saved = r.finance_result.take().unwrap();
    send(&mut r, F::ExecutionLinkChoices { decision_id: decision.id.clone() }).unwrap();
    let choices = r.finance_result.take().unwrap();
    assert_eq!(choices.execution_link_choices.as_ref().unwrap().len(), 1);
    send(&mut r, F::ExecutionLinkPrepare { draft: Box::new(e::Draft { decision_id: decision.id.clone(), kind: e::Kind::Attach { trade_ids: vec![trade.id.clone()] }, retrospective: true, purchase_tranche: None, reason: "Explicitly associate an already recorded buy".into() }) }).unwrap();
    let link_preview = r.finance_result.take().unwrap();
    let token = r.execution_link_pending.as_ref().unwrap().token.clone();
    send(&mut r, F::ExecutionLinkFinish { token, publish: true, confirmed: true }).unwrap();
    let linked = r.finance_result.take().unwrap();
    send(&mut r, F::TypedDecisionView).unwrap();
    let before = r.finance_result.take().unwrap();
    assert_eq!(before.typed_decision_view.as_ref().unwrap().links.len(), 1);
    let (review_initial, review_preview, review_saved) = g12_prepare_and_save_review(&mut r, &p, &account, &decision.id, now, offset);
    let frozen_review = review_saved.investment_review_frozen.as_ref().unwrap();
    assert_eq!(frozen_review.sources.decisions.len(), 1);
    assert_eq!(serde_json::to_vec(&frozen_review.sources.decisions[0].decision).unwrap(), decision_bytes);
    assert_eq!(frozen_review.sources.decisions[0].period_trade_ids, vec![trade.id.clone()]);
    let review_bytes = serde_json::to_vec(frozen_review).unwrap();
    let mut candidate = original.frozen_candidate.clone();
    candidate.id = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee".into();
    candidate.base_publication = Some(original.id.clone());
    candidate.created_ms = clock();
    candidate.title = "G12 revised research after decision".into();
    candidate.body = "Later evidence must not rewrite the original decision.".into();
    send(&mut r, F::ResearchSave { fact: Box::new(ResearchFact::Candidate(candidate.clone())), authorized: true }).unwrap();
    send(&mut r, F::ResearchPrepare { candidate_id: candidate.id, reason: "Later human research revision".into() }).unwrap();
    let token = r.research_pending.as_ref().unwrap().token.clone();
    send(&mut r, F::ResearchFinish { token, publish: true, confirmed: true }).unwrap();
    send(&mut r, F::ResearchView { selection: selection.clone() }).unwrap();
    let revised = r.finance_result.take().unwrap();
    assert_eq!(revised.research_view.as_ref().unwrap().report.publications.len(), 2);
    r.lock();
    assert!(send(&mut r, F::TypedDecisionView).is_err());
    r.act(Request::Offline { key: p.key() }).unwrap();
    send(&mut r, F::Open { create: false }).unwrap();
    send(&mut r, F::TypedDecisionView).unwrap();
    let reopened = r.finance_result.take().unwrap();
    let view = reopened.typed_decision_view.as_ref().unwrap();
    assert_eq!(view.decisions.len(), 1);
    assert_eq!(serde_json::to_vec(&view.decisions[0]).unwrap(), decision_bytes);
    assert_eq!(serde_json::to_value(&view.links).unwrap(), serde_json::to_value(&before.typed_decision_view.as_ref().unwrap().links).unwrap());
    send(&mut r, F::InvestmentReviewView).unwrap();
    let review_reopened = r.finance_result.take().unwrap();
    let history = &review_reopened.investment_review_view.as_ref().unwrap().history;
    assert_eq!(history.len(), 1);
    assert_eq!(serde_json::to_vec(&history[0]).unwrap(), review_bytes);
    send(&mut r, F::ReviewAlertView).unwrap();
    let alert_initial = r.finance_result.take().unwrap();
    assert!(alert_initial.review_alert_handling.as_ref().unwrap().is_empty());
    send(&mut r, F::ReviewAlertHandle { review_id: history[0].id.clone(), action_id: history[0].draft.body.actions[0].id.clone(), choice: nanfeng_storage::business_alerts::Choice::Acknowledge, snoozed_until_ms: None, reason: "Human acknowledged original review action".into() }).unwrap();
    let alert_handled = r.finance_result.take().unwrap();
    r.lock();r.act(Request::Offline { key: p.key() }).unwrap();send(&mut r, F::Open { create: false }).unwrap();
    send(&mut r, F::ReviewAlertView).unwrap();
    let alert_reopened = r.finance_result.take().unwrap();
    assert_eq!(serde_json::to_value(&alert_reopened.review_alert_handling).unwrap(), serde_json::to_value(&alert_handled.review_alert_handling).unwrap());
    println!("G12_RESEARCH_DECISION_NATIVE={}", serde_json::json!({"research":research,"references":references,"listings":listings,"initial":initial,"preview":preview,"saved":saved,"readSaved":read_saved,"choices":choices,"linkPreview":link_preview,"linked":linked,"revised":revised,"reopened":reopened,"original":original,"account":account,"trade":trade,"offset":offset,"decisionBytesPreserved":true,"retrospectiveOnly":true,"reviewInitial":review_initial,"reviewPreview":review_preview,"reviewSaved":review_saved,"reviewReopened":review_reopened,"alertInitial":alert_initial,"alertHandled":alert_handled,"alertReopened":alert_reopened,"reviewBytesPreserved":true}));
}

#[inline(never)]
fn g12_prepare_and_save_review(r: &mut Runtime<Keys>, p: &Profile, account: &str, decision: &str, now: i64, offset: i16) -> (Box<crate::ledger::Response>, Box<crate::ledger::Response>, Box<crate::ledger::Response>) {
    use crate::ledger::Request as F;
    use nanfeng_storage::{financial_summary as sum, fund_portfolio as scope, portfolio_returns::scoped as ret, research::reviews as review};
    let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance { key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation) });
    let l = r.finance.as_mut().unwrap();
    let sp = l.prepare_fund_portfolio_scope(scope::Draft { label: "G12 explicit review scope".into(), cash_accounts: vec![account.into()], groups: vec![], reason: "One isolated account".into() }, now).unwrap();
    let sc = l.finish_fund_portfolio_scope(&sp, true, now).unwrap().unwrap();
    let rp = l.prepare_portfolio_return(ret::Draft { query: ret::Query { from_ms: 100, summary: sum::Query { currency: "USD".into(), at_ms: 200, known_ms: now, market_offset: offset, market_max_age: 86400000, fx_max_age: 86400000, valuation_policy: sum::ValuationPolicy::FundAssetsV3, fund_scope: Some(sum::FundScopeQuery { id: sc.id, nav_max_age_ms: 86400000 }) } }, choices: vec![], points: vec![], reviewed: true, approximate_requested: false, reason: "G12 isolated interval, market gaps remain unknown".into() }, now).unwrap();
    let rf = l.finish_portfolio_return(&rp, true, now).unwrap().unwrap();
    send(r, F::InvestmentReviewView).unwrap();
    let initial = r.finance_result.take().unwrap();
    let rd: Box<review::Draft> = serde_json::from_value(serde_json::json!({"parent":null,"return_id":rf.id,"research_ids":[],"valuation_ids":[],"decision_ids":[decision],"body":{"title":"G12 original decision execution review","original_judgment":"Retain original published evidence","observed_result":"Canonical buy quantity 2, gross 20, fee 1 USD","discipline_and_risks":"Retrospective association does not prove prior planning","alternative_explanation":"Execution is not investment attribution","data_gaps":"Historical market price remains unavailable","revision_reason":"First human interval review","actions":[{"id":"11111111111111111111111111111119","text":"Verify original filing and cost assumption","due_ms":(now/86400000)*86400000,"state":"planned","outcome":""}]}})).unwrap();
    send(r, F::InvestmentReviewPrepare { draft: rd }).unwrap();
    let preview = r.finance_result.take().unwrap();
    let token = r.investment_review_pending.as_ref().unwrap().token.clone();
    send(r, F::InvestmentReviewFinish { token, publish: true, confirmed: true }).unwrap();
    (initial, preview, r.finance_result.take().unwrap())
}
