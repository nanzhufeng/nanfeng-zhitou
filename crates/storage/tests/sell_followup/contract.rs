use super::*;
use nanfeng_storage::{ledger_workflow::Ledger, research::sell_followup as sf};
#[test]
fn sell_followup_candidates_completion_revisions_and_recovery() {
    use nanfeng_core::{
        research::{
            self, DecisionStage,
            decisions::{Action, Body},
        },
        trade_executions::TradeSide,
    };
    use nanfeng_storage::{
        ledger_workflow::{Input, Ledger},
        research::decisions::{self as d, links as e},
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let ap = l
        .preview(
            Input::Account {
                label: "typed decision USD".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 1,
                evidence: "synthetic opening".into(),
            },
            10,
        )
        .unwrap();
    let account = l.confirm(&ap.token, 11).unwrap().result.account.id;
    let mut trades = vec![];
    for (n, quantity) in [(0, "2"), (1, "3")] {
        let pv = l
            .preview(
                Input::Trade {
                    account: account.clone(),
                    side: TradeSide::Buy,
                    quantity: quantity.parse().unwrap(),
                    price: "10".parse().unwrap(),
                    fee: "1".parse().unwrap(),
                    tax: "0".parse().unwrap(),
                    trade_ms: 100 + n * 10,
                    settlement_ms: 100 + n * 10,
                    evidence: format!("canonical fill {n}"),
                },
                102 + n * 10,
            )
            .unwrap();
        let receipt = l.confirm(&pv.token, 103 + n * 10).unwrap();
        trades.push(
            receipt
                .result
                .trades
                .iter()
                .find(|t| t.id == pv.token)
                .unwrap()
                .clone(),
        );
    }
    use identity_research_fixture as rf;
    let scope = research::ResearchScope {
        owner: p.user_id.clone(),
        catalog: trades[0].catalog.clone(),
        entity: trades[0].instrument.clone(),
    };
    let mut original = rf::original();
    original.scope = scope.clone();
    l.research_save(&research::ResearchFact::Original(original), true, 20)
        .unwrap();
    let mut evidence = rf::evidence(20);
    evidence.scope = scope.clone();
    evidence.source = research::SourceReference::Archive("synthetic".into());
    l.research_save(
        &research::ResearchFact::Evidence(evidence.clone()),
        true,
        30,
    )
    .unwrap();
    let mut c = rf::candidate(&evidence);
    c.scope = scope;
    c.author = research::ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    l.research_save(&research::ResearchFact::Candidate(c.clone()), true, 40)
        .unwrap();
    let pp = l.research_prepare(&c.id, "human publication", 50).unwrap();
    let thesis = l.research_publish(&pp, true, 51).unwrap();
    let mut draft = d::Draft {
        parent: None,
        account: account.clone(),
        catalog: trades[0].catalog.clone(),
        instrument: trades[0].instrument.clone(),
        decision_ms: None,
        research_ids: vec![thesis.id, evidence.id],
        valuation_ids: vec![],
        opportunity_id: None,
        snapshot_policy: d::SnapshotPolicy {
            market_offset: 480,
            market_max_age: 1000,
            fx_max_age: 1000,
        },
        body: Body {
            currency: "USD".into(),
            listing: trades[0].listing.clone(),
            listing_revision: trades[0].listing_revision,
            title: "Retrospective comparison without invented execution".into(),
            stage: DecisionStage::Decision,
            action: Action::Buy,
            planned_price: Some("10".parse().unwrap()),
            staged_purchase: None,
            planned_quantity: Some("10".parse().unwrap()),
            planned_amount: Some("100".parse().unwrap()),
            target_weight: Some("0.1".parse().unwrap()),
            missing_values: String::new(),
            reason: "human rationale".into(),
            assumptions: "original thesis".into(),
            risks: "cost risk".into(),
            invalidation: "metric reverses".into(),
            alternatives: "wait".into(),
            opportunity_cost: "cash alternative".into(),
            validation_ms: 500,
            validation_metric: "next report".into(),
            confidence: 60,
            revision_reason: "initial human record".into(),
        },
    };
    let sale_p = l
        .preview(
            Input::Trade {
                account: account.clone(),
                side: TradeSide::Sell,
                quantity: "1".parse().unwrap(),
                price: "12".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "0".parse().unwrap(),
                trade_ms: 150,
                settlement_ms: 150,
                evidence: "canonical isolated sale".into(),
            },
            151,
        )
        .unwrap();
    let sale = l
        .confirm(&sale_p.token, 152)
        .unwrap()
        .result
        .trades
        .into_iter()
        .find(|t| t.id == sale_p.token)
        .unwrap();
    draft.body.action = Action::Sell;
    draft.body.planned_quantity = Some("1".parse().unwrap());
    let dp = l.prepare_typed_decision(draft, 200).unwrap();
    let decision = l.finish_typed_decision(&dp, true, 201).unwrap().unwrap();
    let ep = l
        .prepare_execution_link(
            e::Draft {
                decision_id: decision.id.clone(),
                kind: e::Kind::Attach {
                    trade_ids: vec![sale.id.clone()],
                },
                retrospective: true,
                purchase_tranche: None,
                reason: "retrospective sale anchor".into(),
            },
            202,
        )
        .unwrap();
    let linked = l.finish_execution_link(&ep, true, 203).unwrap().unwrap();
    use nanfeng_core::research::sell_followup as c;
    use nanfeng_storage::research::sell_followup as sf;
    let plan_draft = sf::PlanDraft {
        decision_id: decision.id.clone(),
        trade_id: sale.id.clone(),
        body: c::PlanBody {
            reason: c::Reason::PositionControl,
            extent: c::Extent::Partial,
            rationale: "Reduce concentration".into(),
            known_information: "Original information preserved".into(),
            after_sale_plan: "Review without hindsight".into(),
            offset_minutes: 0,
        },
    };
    let mut bad = plan_draft.clone();
    bad.trade_id = trades[0].id.clone();
    assert!(l.prepare_sell_plan(bad, 204).is_err());
    let pp = l.prepare_sell_plan(plan_draft.clone(), 204).unwrap();
    assert!(l.finish_sell_followup(&pp, false, 205).unwrap().is_none());
    assert!(l.finish_sell_followup(&pp, true, 300205).is_err());
    let sf::Fact::Plan(plan) = l.finish_sell_followup(&pp, true, 205).unwrap().unwrap() else {
        panic!("plan")
    };
    assert!(l.prepare_sell_plan(plan_draft.clone(), 206).is_err());
    let original_plan = serde_json::to_vec(&plan).unwrap();
    let waiting = l.sell_followup_view(206).unwrap();
    assert_eq!(waiting.candidates.len(), 4);
    assert!(waiting.candidates.iter().all(|c| c.status == "pending"));
    let ids: Vec<_> = waiting.candidates.iter().map(|c| c.id.clone()).collect();
    let due = plan.dues[0].due_ms;
    let draft = sf::ReportDraft {
        price: None,
        total_return: None,
        plan_id: plan.id.clone(),
        months: 1,
        parent: None,
        review_id: None,
        body: c::ReportBody {
            reason_assessment: "Reason still holds".into(),
            information_vs_outcome: "Do not use hindsight".into(),
            short_term_volatility: "Not short-term price alone".into(),
            rule_review: "Propose human review only".into(),
            absolute_performance_gap: "No canonical later price".into(),
            benchmark_performance_gap: "No benchmark data".into(),
            data_gaps: "Market gap".into(),
            revision_reason: "First human followup".into(),
        },
    };
    assert!(l.prepare_sell_report(draft.clone(), due - 1).is_err());
    let mut missing_total_return_source = draft.clone();
    missing_total_return_source.total_return = Some(sf::total_return::Selection {
        corporate_source_id: "11111111111111111111111111111111".into(),
        end_quote_id: "11111111111111111111111111111112".into(),
        known_ms: due,
        report_currency: "USD".into(),
        mode: nanfeng_core::research::sell_total_return::Mode::CashHeld,
        reinvestments: vec![],
        fx_choices: vec![],
        max_fx_age_ms: 0,
        benchmark: None,
    });
    assert!(
        l.prepare_sell_report(missing_total_return_source, due)
            .is_err()
    );
    let missed = l.sell_followup_view(plan.dues[3].due_ms + 1).unwrap();
    assert!(missed.candidates.iter().all(|c| c.status == "due"));
    assert_eq!(
        missed
            .candidates
            .iter()
            .map(|c| c.id.clone())
            .collect::<Vec<_>>(),
        ids
    );
    use nanfeng_storage::business_alerts::Choice;
    assert!(l.handle_sell_alert(&ids[0], Choice::Acknowledge, None, "", due - 1).is_err());
    assert!(l.sell_due_cues(due - 1).unwrap().is_empty());
    let initial_cues = l.sell_due_cues(due).unwrap();
    assert_eq!(initial_cues.len(), 1);
    assert_eq!(initial_cues[0].plan_id, plan.id);
    assert_eq!(initial_cues[0].candidate_id, ids[0]);
    assert_eq!(initial_cues[0].cycle_id, ids[0]);
    assert_eq!(initial_cues[0].months, 1);
    assert_eq!(l.sell_due_cues(due).unwrap(), initial_cues);
    let closed = l.handle_sell_alert(&ids[0], Choice::Close, None, "本人关闭提示", due).unwrap();
    assert!(l.sell_due_cues(due).unwrap().is_empty());
    let reopened = l.handle_sell_alert(&ids[0], Choice::Reopen, None, "", due).unwrap();
    assert_eq!(l.sell_due_cues(due).unwrap()[0].cycle_id, reopened.id);
    let snoozed = l.handle_sell_alert(&ids[0], Choice::Snooze, Some(due + 1), "", due).unwrap();
    assert!(l.sell_due_cues(due).unwrap().is_empty());
    assert_eq!(l.sell_due_cues(due + 1).unwrap()[0].cycle_id, snoozed.id);
    let acknowledged = l.handle_sell_alert(&ids[0], Choice::Acknowledge, None, "", due).unwrap();
    assert_eq!(acknowledged.candidate_id, ids[0]);
    assert_eq!(l.sell_alert_view().unwrap(), vec![closed, reopened, snoozed, acknowledged]);
    assert!(l.sell_due_cues(due + 1).unwrap().is_empty());
    let rp = l.prepare_sell_report(draft.clone(), due).unwrap();
    let sf::Fact::Report(report) = l.finish_sell_followup(&rp, true, due + 1).unwrap().unwrap()
    else {
        panic!("report")
    };
    assert!(l.handle_sell_alert(&ids[0], Choice::Close, None, "已报告", due + 2).is_err());
    assert!(!l.sell_due_cues(due + 2).unwrap().iter().any(|c| c.candidate_id == ids[0]));
    let report_bytes = serde_json::to_vec(&report).unwrap();
    assert!(l.prepare_sell_report(draft.clone(), due + 2).is_err());
    let mut revision = draft.clone();
    revision.parent = Some(report.id.clone());
    revision.body.revision_reason = "Source changed; retain original".into();
    let lifecycle_plan = check_plan_lifecycle(&mut l, &plan, due + 2);
    let stale_plan = l
        .prepare_sell_plan_revision(
            &lifecycle_plan.id,
            lifecycle_plan.draft.body.clone(),
            "Concurrent execution mutation".into(),
            due + 2,
        )
        .unwrap();
    let stale = l.prepare_sell_report(revision.clone(), due + 2).unwrap();
    let wp = l
        .prepare_execution_link(
            e::Draft {
                decision_id: decision.id.clone(),
                kind: e::Kind::Withdraw { target: linked.id },
                retrospective: false,
                purchase_tranche: None,
                reason: "Correct association only".into(),
            },
            due + 3,
        )
        .unwrap();
    l.finish_execution_link(&wp, true, due + 4).unwrap();
    assert!(l.finish_sell_followup(&stale, true, due + 5).is_err());
    assert!(l.finish_sell_followup(&stale_plan, true, due + 5).is_err());
    let current = l.sell_followup_view(due + 5).unwrap();
    assert!(!current.candidates[0].anchor_active);
    assert_eq!(current.candidates[0].status, "confirmed");
    assert_eq!(
        serde_json::to_vec(&current.reports[0]).unwrap(),
        report_bytes
    );
    assert_eq!(
        serde_json::to_vec(&current.plans[0]).unwrap(),
        original_plan
    );
    let stale = l.prepare_sell_report(revision.clone(), due + 6).unwrap();
    let reverse = l
        .preview(
            Input::ReverseTrade {
                account: account.clone(),
                target: sale.id,
                evidence: "canonical isolated reversal".into(),
            },
            due + 7,
        )
        .unwrap();
    l.confirm(&reverse.token, due + 8).unwrap();
    assert!(l.finish_sell_followup(&stale, true, due + 9).is_err());
    let rp = l.prepare_sell_report(revision.clone(), due + 10).unwrap();
    let sf::Fact::Report(next) = l
        .finish_sell_followup(&rp, true, due + 11)
        .unwrap()
        .unwrap()
    else {
        panic!("report")
    };
    assert_eq!(next.version, 2);
    assert!(!next.sources.anchor_active);
    let mut corrected_body = plan.draft.body.clone();
    corrected_body.after_sale_plan =
        "Corrected human plan after canonical reversal, old source retained".into();
    let correction = l
        .prepare_sell_plan_revision(
            &lifecycle_plan.id,
            corrected_body,
            "Correct original plan text".into(),
            due + 11,
        )
        .unwrap();
    assert!(
        l.finish_sell_followup(&correction, false, due + 12)
            .unwrap()
            .is_none()
    );
    let sf::Fact::Plan(corrected) = l
        .finish_sell_followup(&correction, true, due + 12)
        .unwrap()
        .unwrap()
    else {
        panic!("revision")
    };
    assert_eq!(
        serde_json::to_vec(&corrected.source).unwrap(),
        serde_json::to_vec(&plan.source).unwrap()
    );
    let cancelled_preview = l
        .prepare_sell_plan_cancel(
            &corrected.id,
            "Cancel after canonical reversal".into(),
            due + 12,
        )
        .unwrap();
    let sf::Fact::Cancelled(cancelled) = l
        .finish_sell_followup(&cancelled_preview, true, due + 12)
        .unwrap()
        .unwrap()
    else {
        panic!("cancel")
    };
    assert!(
        l.prepare_sell_plan_revision(
            &cancelled.id,
            corrected.draft.body.clone(),
            "Restore invalid anchor".into(),
            due + 12
        )
        .is_err()
    );
    assert!(
        l.prepare_sell_report(draft.clone(), due + 12)
            .unwrap_err()
            .contains("历史")
    );
    let mut old_report = revision.clone();
    old_report.parent = Some(next.id.clone());
    old_report.body.revision_reason = "Historical report corrected after plan cancelled".into();
    let old_preview = l.prepare_sell_report(old_report, due + 12).unwrap();
    let sf::Fact::Report(old_corrected) = l
        .finish_sell_followup(&old_preview, true, due + 12)
        .unwrap()
        .unwrap()
    else {
        panic!("historical report")
    };
    assert_eq!(old_corrected.version, 3);
    assert_eq!(old_corrected.draft.plan_id, plan.id);
    check_price_observation(&mut l, &plan, &old_corrected, due + 50);
    let expected = serde_json::to_value(l.sell_followup_view(due + 200).unwrap()).unwrap();
    let backup = l.backup_finance(&root.path().join("backup")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        due + 200,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), due + 201)
        .unwrap();
    assert_eq!(
        serde_json::to_value(copy.sell_followup_view(due + 200).unwrap()).unwrap(),
        expected
    );
    assert_eq!(copy.sell_alert_view().unwrap(), l.sell_alert_view().unwrap());
    assert_eq!(copy.sell_due_cues(due + 200).unwrap(), l.sell_due_cues(due + 200).unwrap());
    assert!(copy.prepare_sell_plan(plan_draft, due + 202).is_err());
    assert!(copy.prepare_sell_report(revision, due + 202).is_err());
    assert!(
        copy.prepare_sell_plan_cancel(&corrected.id, "Readonly".into(), due + 202)
            .is_err()
    );
    assert!(
        copy.prepare_sell_plan_revision(
            &cancelled.id,
            corrected.draft.body,
            "Readonly".into(),
            due + 202
        )
        .is_err()
    );
    assert!(copy.finish_sell_followup(&rp, true, due + 202).is_err());
    drop(copy);
    drop(l);
    let mut l = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(
        serde_json::to_value(l.sell_followup_view(due + 200).unwrap()).unwrap(),
        expected
    );
}

fn check_plan_lifecycle<K: nanfeng_storage::credentials::KeyRepository>(
    l: &mut nanfeng_storage::ledger_workflow::Ledger<K>,
    plan: &nanfeng_storage::research::sell_followup::Plan,
    now: i64,
) -> nanfeng_storage::research::sell_followup::Plan {
    use nanfeng_storage::research::sell_followup as sf;
    let old = serde_json::to_vec(plan).unwrap();
    let source = serde_json::to_vec(&plan.source).unwrap();
    let mut body = plan.draft.body.clone();
    body.offset_minutes = 480;
    body.after_sale_plan = "Revised followup schedule".into();
    assert!(
        l.prepare_sell_plan_revision(&plan.id, body.clone(), "".into(), now)
            .is_err()
    );
    let pv = l
        .prepare_sell_plan_revision(&plan.id, body.clone(), "Human correction".into(), now)
        .unwrap();
    assert!(l.finish_sell_followup(&pv, false, now).unwrap().is_none());
    assert!(l.finish_sell_followup(&pv, true, now + 300001).is_err());
    let sf::Fact::Plan(v2) = l.finish_sell_followup(&pv, true, now).unwrap().unwrap() else {
        panic!("v2")
    };
    assert_eq!(v2.revision.as_ref().unwrap().version, 2);
    assert_eq!(v2.revision.as_ref().unwrap().root, plan.id);
    assert!(l.sell_due_cues(plan.dues[3].due_ms + 1).unwrap().iter().all(|c| c.plan_id == v2.id), "superseded plan cannot notify");
    assert_eq!(serde_json::to_vec(&v2.source).unwrap(), source);
    assert_ne!(v2.dues, plan.dues);
    assert!(l.finish_sell_followup(&pv, true, now).is_err());
    assert!(
        l.prepare_sell_plan_cancel(&plan.id, "Old head".into(), now)
            .is_err()
    );
    let cp = l
        .prepare_sell_plan_cancel(&v2.id, "Retain prior reports".into(), now)
        .unwrap();
    assert!(l.finish_sell_followup(&cp, false, now).unwrap().is_none());
    let sf::Fact::Cancelled(c) = l.finish_sell_followup(&cp, true, now).unwrap().unwrap() else {
        panic!("cancel")
    };
    assert_eq!(c.version, 3);
    assert!(l.sell_due_cues(plan.dues[3].due_ms + 1).unwrap().is_empty(), "cancelled plan cannot notify");
    assert!(
        l.prepare_sell_plan_cancel(&c.id, "Duplicate".into(), now)
            .is_err()
    );
    let replacement = l.prepare_sell_plan(plan.draft.clone(), now).unwrap();
    let sf::Fact::Plan(replacement) = l
        .finish_sell_followup(&replacement, true, now)
        .unwrap()
        .unwrap()
    else {
        panic!("replacement")
    };
    assert!(
        l.prepare_sell_plan_revision(&c.id, body.clone(), "Conflict".into(), now)
            .is_err()
    );
    let cp = l
        .prepare_sell_plan_cancel(&replacement.id, "Release trade".into(), now)
        .unwrap();
    l.finish_sell_followup(&cp, true, now).unwrap();
    let restore = l
        .prepare_sell_plan_revision(&c.id, body, "Explicit restoration".into(), now)
        .unwrap();
    let sf::Fact::Plan(v4) = l
        .finish_sell_followup(&restore, true, now)
        .unwrap()
        .unwrap()
    else {
        panic!("restore")
    };
    assert_eq!(v4.revision.as_ref().unwrap().version, 4);
    assert_eq!(serde_json::to_vec(&v4.source).unwrap(), source);
    let view = l.sell_followup_view(now).unwrap();
    assert_eq!(serde_json::to_vec(&view.plans[0]).unwrap(), old);
    assert_eq!(
        view.plan_states
            .iter()
            .filter(|s| s.status == "active")
            .count(),
        1
    );
    assert!(
        view.candidates
            .iter()
            .filter(|c| c.plan_id == v4.id)
            .all(|c| c.report_id.is_none())
    );
    assert!(l.prepare_sell_plan(plan.draft.clone(), now).is_err());
    *v4
}

fn check_price_observation<K: nanfeng_storage::credentials::KeyRepository>(
    l: &mut Ledger<K>,
    plan: &sf::Plan,
    parent: &sf::Report,
    now: i64,
) {
    use nanfeng_core::market_intake::{Coverage, DataKind, Permission, SourceContract};
    let due = plan.dues[0].due_ms;
    let trade = plan
        .source
        .links
        .iter()
        .flat_map(|l| &l.trades)
        .find(|t| t.source.trade.id == plan.draft.trade_id)
        .unwrap()
        .source
        .trade
        .clone();
    let benchmark = l
        .define_security(
            "PBENCH",
            "XNAS",
            "USD",
            "Synthetic price benchmark",
            "fixture",
            nanfeng_core::securities::InstrumentKind::Stock,
            "UTC",
            1,
            now,
        )
        .unwrap();
    let ends = [
        (&trade.listing, "13.2", due),
        (&benchmark.listing, "100", trade.trade_ms),
        (&benchmark.listing, "105", due),
    ];
    for (i, (listing, price, effective)) in ends.iter().enumerate() {
        let offset = if *listing == &trade.listing { 480 } else { 0 };
        for (j, kind) in [DataKind::Quote, DataKind::Session].iter().enumerate() {
            let raw = if *kind == DataKind::Quote {
                serde_json::json!({"kind":"quote","effective_ms":effective,"price":price,"status":"official_realtime","interval":"tick"})
            } else {
                serde_json::json!({"kind":"session","effective_ms":effective,"status":"trading"})
            };
            let source = SourceContract {
                name: format!("synthetic price {i} {j}"),
                version: "1".into(),
                kind: *kind,
                permission: Permission::LocalUseDeclared,
                allows_cache: true,
                allows_display: true,
                coverage: Coverage::Complete,
                from_ms: *effective,
                to_ms: *effective,
                delay_ms: Some(0),
            };
            l.archive_market_file(
                listing,
                offset,
                nanfeng_core::market_sessions::market_date_at(*effective, offset).unwrap(),
                source,
                serde_json::to_vec(&raw).unwrap(),
                now + 1 + (i * 2 + j) as i64,
            )
            .unwrap();
        }
    }
    let mut ids = vec![];
    for (i, (listing, _, effective)) in ends.iter().enumerate() {
        let offset = if *listing == &trade.listing { 480 } else { 0 };
        let inv = l.market_quote_inputs(listing, now + 10, now + 10).unwrap();
        let chosen = inv
            .items
            .iter()
            .filter(|r| r.source.starts_with(&format!("synthetic price {i} ")))
            .map(|r| r.id.clone())
            .collect();
        let p = l
            .prepare_market_quote(
                nanfeng_storage::market_quote::Draft {
                    input_ids: Some(chosen),
                    listing: (*listing).clone(),
                    target_ms: *effective,
                    known_ms: now + 10,
                    offset,
                    max_age_ms: 100,
                    quote_action_basis: nanfeng_core::market_intake::QuoteActionBasis::Unknown,
                    reason: "Synthetic canonical comparison".into(),
                },
                now + 10,
            )
            .unwrap();
        let q = l
            .finish_market_quote(&p, true, now + 11 + i as i64)
            .unwrap()
            .unwrap();
        ids.push(q.command.id);
    }
    let selection = sf::price::Selection {
        asset_end_id: ids[0].clone(),
        benchmark_start_id: ids[1].clone(),
        benchmark_end_id: ids[2].clone(),
        spec: nanfeng_core::research::sell_price::Spec {
            end_ms: due,
            known_ms: now + 20,
            max_gap_ms: 100,
        },
    };
    let view = l
        .sell_price_observe(&plan.id, selection.clone(), now + 20)
        .unwrap();
    assert!(!view.anchor_active);
    assert_eq!(view.source.calculation.asset_change,serde_json::from_value(serde_json::json!({"status":"exact","numerator":"1","denominator":"10","percent":{"lower":"10","upper":"10"}})).unwrap());
    let old = serde_json::to_vec(parent).unwrap();
    let mut draft = parent.draft.clone();
    draft.parent = Some(parent.id.clone());
    draft.price = Some(selection.clone());
    draft.body.revision_reason = "Freeze independently calculated price sources".into();
    let mut wrong_end = draft.clone();
    wrong_end.price.as_mut().unwrap().spec.end_ms += 1;
    assert!(l.prepare_sell_report(wrong_end, now + 21).is_err());
    let p = l.prepare_sell_report(draft, now + 21).unwrap();
    let mut forged = p.clone();
    if let sf::Prepared::Report { sources, .. } = &mut forged.prepared {
        sources
            .price
            .as_mut()
            .unwrap()
            .calculation
            .input_fingerprint = "tampered".into()
    }
    assert!(l.finish_sell_followup(&forged, true, now + 22).is_err());
    let sf::Fact::Report(frozen) = l.finish_sell_followup(&p, true, now + 22).unwrap().unwrap()
    else {
        panic!("report")
    };
    assert!(frozen.sources.price.is_some());
    let mut remove = frozen.draft.clone();
    remove.parent = Some(frozen.id.clone());
    remove.price = None;
    assert!(l.prepare_sell_report(remove, now + 23).is_err());
    let h = l.sell_followup_view(now + 23).unwrap();
    assert_eq!(
        serde_json::to_vec(h.reports.iter().find(|r| r.id == parent.id).unwrap()).unwrap(),
        old
    );
    assert_eq!(
        serde_json::to_vec(h.reports.last().unwrap()).unwrap(),
        serde_json::to_vec(&frozen).unwrap()
    );
    let mut bad = selection;
    bad.asset_end_id = "11111111111111111111111111111111".into();
    assert!(l.sell_price_observe(&plan.id, bad, now + 23).is_err());
}
