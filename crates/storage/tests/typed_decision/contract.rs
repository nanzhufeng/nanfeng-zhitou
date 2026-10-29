use super::*;
#[test]
fn typed_decision_partial_multi_withdraw_reverse_and_readonly_history() {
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
    let original_id = original.id.clone();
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
    let draft = d::Draft {
        parent: None,
        account: account.clone(),
        catalog: trades[0].catalog.clone(),
        instrument: trades[0].instrument.clone(),
        decision_ms: None,
        research_ids: vec![thesis.id.clone(), evidence.id.clone()],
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
    let before = l.read(&account, 200).unwrap();
    let pv = l.prepare_typed_decision(draft.clone(), 200).unwrap();
    assert_eq!(pv.sources.financial.as_ref().unwrap().query.market_offset, 480);
    assert_eq!(
        pv.sources
            .position
            .as_ref()
            .unwrap()
            .settled_quantity
            .to_string(),
        "5"
    );
    assert!(l.finish_typed_decision(&pv, false, 201).unwrap().is_none());
    assert!(l.typed_decision_history().unwrap().is_empty());
    assert!(l.finish_typed_decision(&pv, true, 300201).is_err());
    let mut bad = draft.clone();
    bad.body.currency = "EUR".into();
    assert!(l.prepare_typed_decision(bad, 200).is_err());
    bad = draft.clone();
    bad.research_ids = vec![original_id];
    assert!(l.prepare_typed_decision(bad, 200).is_err());
    bad = draft.clone();
    bad.snapshot_policy.market_offset = 1000;
    assert!(l.prepare_typed_decision(bad, 200).is_err());
    bad = draft.clone();
    bad.decision_ms = Some(201);
    assert!(l.prepare_typed_decision(bad, 200).is_err());
    let v1 = l.finish_typed_decision(&pv, true, 201).unwrap().unwrap();
    let original_bytes = serde_json::to_vec(&v1).unwrap();
    let attach = |ids: Vec<String>, retro| e::Draft {
        decision_id: v1.id.clone(),
        kind: e::Kind::Attach { trade_ids: ids },
        retrospective: retro,
        purchase_tranche: None,
        reason: "explicit retrospective whole-fill association".into(),
    };
    assert!(
        l.prepare_execution_link(attach(vec![trades[0].id.clone()], false), 202)
            .is_err()
    );
    let first = l
        .prepare_execution_link(attach(vec![trades[0].id.clone()], true), 202)
        .unwrap();
    let stale = l
        .prepare_execution_link(attach(vec![trades[1].id.clone()], true), 202)
        .unwrap();
    assert!(
        l.finish_execution_link(&first, false, 203)
            .unwrap()
            .is_none()
    );
    let s1 = l.finish_execution_link(&first, true, 203).unwrap().unwrap();
    // A period review freezes the precise decision and then-current execution prefix.
    use nanfeng_storage::{
        financial_summary as fs, portfolio_returns::scoped as ret, research::reviews as rev,
    };
    let sp = l
        .prepare_fund_portfolio_scope(
            nanfeng_storage::fund_portfolio::Draft {
                label: "Selected stock account".into(),
                cash_accounts: vec![account.clone()],
                groups: vec![],
                reason: "explicit test scope".into(),
            },
            204,
        )
        .unwrap();
    let scope = l
        .finish_fund_portfolio_scope(&sp, true, 204)
        .unwrap()
        .unwrap();
    let rp = l
        .prepare_portfolio_return(
            ret::Draft {
                query: ret::Query {
                    from_ms: 99,
                    summary: fs::Query {
                        currency: "USD".into(),
                        at_ms: 105,
                        known_ms: 204,
                        market_offset: 480,
                        market_max_age: 1000,
                        fx_max_age: 1000,
                        valuation_policy: fs::ValuationPolicy::FundAssetsV3,
                        fund_scope: Some(fs::FundScopeQuery {
                            id: scope.id,
                            nav_max_age_ms: 1000,
                        }),
                    },
                },
                choices: vec![],
                points: vec![],
                reviewed: true,
                approximate_requested: false,
                reason: "synthetic period, missing prices remain unknown".into(),
            },
            204,
        )
        .unwrap();
    let returns = l.finish_portfolio_return(&rp, true, 204).unwrap().unwrap();
    let review_draft = rev::Draft {
        parent: None,
        return_id: returns.id.clone(),
        research_ids: vec![],
        valuation_ids: vec![],
        decision_ids: vec![v1.id.clone()],
        body: research::reviews::Body {
            title: "Execution against original plan".into(),
            original_judgment: "Buy ten".into(),
            observed_result: "Only associated fills".into(),
            discipline_and_risks: "Retrospective does not prove foresight".into(),
            alternative_explanation: "No performance attribution".into(),
            data_gaps: "Missing market values".into(),
            revision_reason: "First review".into(),
            actions: vec![research::reviews::Action {
                id: rf::id(9911),
                text: "Recheck execution".into(),
                due_ms: 600,
                state: research::reviews::State::Planned,
                outcome: String::new(),
            }],
        },
    };
    let review_p = l
        .prepare_investment_review(review_draft.clone(), 204)
        .unwrap();
    let review = l
        .finish_investment_review(&review_p, true, 204)
        .unwrap()
        .unwrap();
    let review_bytes = serde_json::to_vec(&review).unwrap();
    let snapshot = &review.sources.decisions[0];
    assert_eq!(snapshot.decision.id, v1.id);
    assert!(snapshot.account_in_scope && snapshot.decision_recorded_after_period);
    assert_eq!(
        snapshot
            .period_execution
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "2"
    );
    assert_eq!(
        snapshot
            .execution
            .current
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "2"
    );
    let frozen_coverage = snapshot.coverage.as_ref().unwrap();
    assert_eq!(
        frozen_coverage.quantity.status,
        e::CoverageStatus::Underfilled
    );
    assert_eq!(
        frozen_coverage
            .quantity
            .planned
            .as_ref()
            .unwrap()
            .to_string(),
        "10"
    );
    assert_eq!(
        frozen_coverage
            .quantity
            .actual
            .as_ref()
            .unwrap()
            .to_string(),
        "2"
    );
    assert_eq!(
        frozen_coverage.amount.status,
        e::CoverageStatus::Underfilled
    );
    assert_eq!(
        frozen_coverage.amount.planned.as_ref().unwrap().to_string(),
        "100"
    );
    assert_eq!(
        frozen_coverage.amount.actual.as_ref().unwrap().to_string(),
        "20"
    );
    assert_eq!(
        frozen_coverage.unallocated_active_trade_ids,
        vec![trades[1].id.clone()]
    );
    let mut review_revision = review_draft.clone();
    review_revision.parent = Some(review.id.clone());
    review_revision.body.revision_reason = "New knowledge".into();
    let stale_review = l
        .prepare_investment_review(review_revision.clone(), 205)
        .unwrap();
    assert!(l.finish_execution_link(&stale, true, 204).is_err());
    let v = l.typed_decision_view(204).unwrap();
    assert_eq!(
        v.summaries[0]
            .current
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "2"
    );
    assert_eq!(
        v.decisions[0]
            .draft
            .body
            .planned_quantity
            .unwrap()
            .to_string(),
        "10"
    );
    let current_coverage = v.coverage.iter().find(|c| c.decision_id == v1.id).unwrap();
    assert_eq!(
        current_coverage.quantity.status,
        e::CoverageStatus::Underfilled
    );
    assert_eq!(
        current_coverage
            .quantity
            .actual
            .as_ref()
            .unwrap()
            .to_string(),
        "2"
    );
    assert_eq!(
        current_coverage.unallocated_active_trade_ids,
        vec![trades[1].id.clone()]
    );
    let second = l
        .prepare_execution_link(attach(vec![trades[1].id.clone()], true), 205)
        .unwrap();
    let s2 = l
        .finish_execution_link(&second, true, 206)
        .unwrap()
        .unwrap();
    assert!(
        l.finish_investment_review(&stale_review, true, 206)
            .is_err()
    );
    assert_eq!(
        serde_json::to_vec(&l.investment_review_view().unwrap().history[0]).unwrap(),
        review_bytes
    );
    let at_two_fills = l
        .prepare_investment_review(review_revision.clone(), 206)
        .unwrap();
    assert_eq!(
        at_two_fills.sources.decisions[0]
            .execution
            .current
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "5"
    );
    assert_eq!(
        at_two_fills.sources.decisions[0]
            .period_execution
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "2"
    );
    assert_eq!(
        at_two_fills.sources.decisions[0].outside_period_trade_ids,
        vec![trades[1].id.clone()]
    );
    assert_eq!(
        l.typed_decision_view(206).unwrap().summaries[0]
            .current
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "5"
    );
    assert!(
        l.prepare_execution_link(attach(vec![trades[0].id.clone()], true), 207)
            .is_err()
    );
    let withdraw = |target: String| e::Draft {
        decision_id: v1.id.clone(),
        kind: e::Kind::Withdraw { target },
        retrospective: false,
        purchase_tranche: None,
        reason: "correct only association, never financial facts".into(),
    };
    let wp = l
        .prepare_execution_link(withdraw(s1.id.clone()), 207)
        .unwrap();
    l.finish_execution_link(&wp, true, 208).unwrap();
    assert_eq!(
        l.typed_decision_view(208).unwrap().summaries[0]
            .current
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "3"
    );
    assert!(l.prepare_execution_link(withdraw(s1.id), 209).is_err());
    let rp = l
        .prepare_execution_link(attach(vec![trades[0].id.clone()], true), 209)
        .unwrap();
    l.finish_execution_link(&rp, true, 210).unwrap();
    let stale = l.prepare_execution_link(withdraw(s2.id), 211).unwrap();
    let mut revision = draft.clone();
    revision.parent = Some(v1.id.clone());
    revision.body.planned_quantity = Some("20".parse().unwrap());
    revision.body.revision_reason =
        "human revised plan; previous execution remains on original version".into();
    let dp = l.prepare_typed_decision(revision, 211).unwrap();
    let v2 = l.finish_typed_decision(&dp, true, 212).unwrap().unwrap();
    assert!(l.finish_execution_link(&stale, true, 213).is_err());
    assert_eq!(v2.version, 2);
    assert_eq!(
        serde_json::to_vec(&l.typed_decision_history().unwrap()[0]).unwrap(),
        original_bytes
    );
    let associated = l.typed_decision_view(214).unwrap();
    let saved = serde_json::to_value(
        associated
            .links
            .iter()
            .map(|v| &v.saved)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    assert_eq!(l.read(&account, 214).unwrap().view.cash, before.view.cash);
    assert_eq!(l.read(&account, 214).unwrap().trades, before.trades);
    let before_reversal_review = l
        .prepare_investment_review(review_revision.clone(), 219)
        .unwrap();
    let reverse = l
        .preview(
            Input::ReverseTrade {
                account: account.clone(),
                target: trades[0].id.clone(),
                evidence: "later canonical reversal for status test".into(),
            },
            220,
        )
        .unwrap();
    l.confirm(&reverse.token, 221).unwrap();
    assert!(
        l.finish_investment_review(&before_reversal_review, true, 222)
            .is_err()
    );
    let current = l.typed_decision_view(222).unwrap();
    assert!(
        l.finish_investment_review(&at_two_fills, true, 222)
            .is_err()
    );
    assert_eq!(
        serde_json::to_vec(&l.investment_review_view().unwrap().history[0]).unwrap(),
        review_bytes
    );
    let latest = l
        .prepare_investment_review(review_revision.clone(), 222)
        .unwrap();
    assert_eq!(
        latest.sources.decisions[0]
            .execution
            .current
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "3"
    );
    assert_eq!(
        latest.sources.decisions[0]
            .period_execution
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "0"
    );
    let reviewed = l
        .finish_investment_review(&latest, true, 222)
        .unwrap()
        .unwrap();
    let mut removal = review_revision.clone();
    removal.parent = Some(reviewed.id.clone());
    removal.decision_ids.clear();
    assert!(l.prepare_investment_review(removal, 222).is_err());
    assert_eq!(
        current.summaries[0]
            .current
            .as_ref()
            .unwrap()
            .quantity
            .to_string(),
        "3"
    );
    assert_eq!(
        current.summaries[0].current.as_ref().unwrap().currency,
        "USD"
    );
    assert_eq!(
        serde_json::to_value(current.links.iter().map(|v| &v.saved).collect::<Vec<_>>()).unwrap(),
        saved
    );
    assert!(
        current
            .links
            .iter()
            .flat_map(|v| &v.trades)
            .any(|v| v.source.trade.id == trades[0].id && !v.financially_active)
    );
    assert!(
        l.prepare_execution_link(attach(vec![trades[0].id.clone()], true), 223)
            .is_err()
    );
    assert_eq!(
        serde_json::to_vec(&current.decisions[0]).unwrap(),
        original_bytes
    );
    let mut staged = draft.clone();
    staged.body.staged_purchase = Some(
        serde_json::from_value(serde_json::json!({
            "version":"price-budget-tranches-v1","tranches":[
                {"allocation":"0.25","max_price":"10","condition":"Review thesis"},
                {"allocation":"0.75","max_price":"9","condition":"Review cash and next report"}
            ]
        }))
        .unwrap(),
    );
    assert!(
        l.prepare_typed_decision(staged.clone(), 224)
            .unwrap_err()
            .contains("正式估值")
    );
    let valuation: nanfeng_core::valuation::ValuationCandidate = serde_json::from_value(serde_json::json!({
        "id":rf::id(18001),"scope":c.scope,"valuation_id":rf::id(18002),"base_publication":null,
        "thesis":{"id":thesis.id,"fingerprint":research::fingerprint(&thesis)},
        "financial_evidence":[rf::anchor(&evidence)],"applicability":"normalized_positive_non_financial",
        "applicability_reason":"synthetic EPS","model":"price_earnings","currency":"USD",
        "monetary_unit":null,"share_unit":null,"as_of_ms":60,"forecast_start_ms":60,
        "forecast_end_ms":31536000060_i64,"created_ms":224,"valid_until_ms":500,
        "scenarios":[{"fcff":null,"multiple":null},{"fcff":null,"multiple":null},{"fcff":null,"multiple":null}],
        "per_share_scenarios":[{"value":"4","multiple":"8"},{"value":"6","multiple":"10"},{"value":"8","multiple":"12"}],
        "dcf":null,"excess_cash":null,"interest_bearing_debt":null,"basic_shares":null,"incremental_dilution":null,
        "ideal_margin":"0.2","attractive_margin":"0.4","assumptions":["synthetic EPS"],"risks":["earnings decline"],
        "author":c.author,"reason":"synthetic staging contract"
    })).unwrap();
    let computation = l.valuation_candidate(&valuation, true, 224).unwrap();
    assert!(
        matches!(
            computation.status,
            nanfeng_core::valuation::CalculationStatus::Computed(_)
        ),
        "{:?}",
        computation.status
    );
    let vp = l
        .valuation_prepare(&valuation.id, "human synthetic valuation", 224)
        .unwrap();
    let valuation = l.valuation_publish(&vp, true, 225).unwrap();
    staged.valuation_ids = vec![valuation.id];
    let stage_preview = l.prepare_typed_decision(staged.clone(), 226).unwrap();
    assert_eq!(
        stage_preview
            .staged_purchase_budget
            .as_ref()
            .unwrap()
            .iter()
            .map(|row| row.amount.to_string())
            .collect::<Vec<_>>(),
        ["25", "75"]
    );
    let mut tampered = stage_preview.clone();
    tampered.staged_purchase_budget.as_mut().unwrap()[0].amount = "99".parse().unwrap();
    assert!(l.finish_typed_decision(&tampered, true, 227).is_err());
    assert!(
        l.finish_typed_decision(&stage_preview, false, 227)
            .unwrap()
            .is_none()
    );
    let staged_frozen = l
        .finish_typed_decision(&stage_preview, true, 227)
        .unwrap()
        .unwrap();
    let after_staging = l.typed_decision_view(240).unwrap();
    assert_eq!(
        after_staging.staged_purchases[0].decision_id,
        staged_frozen.id
    );
    assert_eq!(
        after_staging.staged_purchases[0].rows,
        stage_preview.staged_purchase_budget.clone().unwrap()
    );
    assert_eq!(
        serde_json::to_vec(&after_staging.decisions[0]).unwrap(),
        original_bytes
    );
    let execution = l
        .preview(
            Input::Trade {
                account: account.clone(),
                side: TradeSide::Buy,
                quantity: "2".parse().unwrap(),
                price: "11".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "0".parse().unwrap(),
                trade_ms: 228,
                settlement_ms: 228,
                evidence: "synthetic staged execution above price cap".into(),
            },
            229,
        )
        .unwrap();
    let executed = l.confirm(&execution.token, 229).unwrap();
    let trade_id = executed
        .result
        .trades
        .iter()
        .find(|trade| trade.id == execution.token)
        .unwrap()
        .id
        .clone();
    let mut assignment = e::Draft {
        decision_id: staged_frozen.id.clone(),
        kind: e::Kind::Attach {
            trade_ids: vec![trade_id.clone()],
        },
        retrospective: false,
        reason: "human first-tranche association".into(),
        purchase_tranche: Some(1),
    };
    let mut invalid = assignment.clone();
    invalid.purchase_tranche = Some(0);
    assert!(l.prepare_execution_link(invalid, 229).is_err());
    let assigned_preview = l.prepare_execution_link(assignment.clone(), 229).unwrap();
    let assigned = l
        .finish_execution_link(&assigned_preview, true, 229)
        .unwrap()
        .unwrap();
    let assigned_view = l.typed_decision_view(240).unwrap();
    let batch = &assigned_view.staged_purchases[0].execution[0];
    assert_eq!(batch.current.as_ref().unwrap().gross.to_string(), "22");
    assert_eq!(batch.amount.status, e::CoverageStatus::Underfilled);
    assert_eq!(batch.above_price_cap_trade_ids, vec![trade_id.clone()]);
    assert!(l.prepare_execution_link(assignment.clone(), 229).is_err());
    let mut staged_review_draft = review_draft.clone();
    staged_review_draft.decision_ids = vec![staged_frozen.id.clone()];
    staged_review_draft.body.title = "Frozen tranche attribution".into();
    let staged_review_preview = l
        .prepare_investment_review(staged_review_draft.clone(), 229)
        .unwrap();
    let staged_snapshot =
        serde_json::to_value(&staged_review_preview.sources.decisions[0]).unwrap();
    assert_eq!(staged_snapshot["algorithm"], "decision-execution-review-v3");
    assert_eq!(
        staged_snapshot["staged_purchase"]["rows"][0]["amount"],
        "25"
    );
    assert_eq!(
        staged_snapshot["staged_purchase"]["execution"][0]["current"]["gross"],
        "22"
    );
    assert_eq!(
        staged_snapshot["staged_purchase"]["execution"][0]["above_price_cap_trade_ids"][0],
        trade_id
    );
    // This trade is known at review time but outside the selected return period.
    assert_eq!(staged_snapshot["outside_period_trade_ids"][0], trade_id);
    assert!(
        staged_snapshot["period_trade_ids"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let mut altered_review = staged_review_preview.clone();
    altered_review.sources.decisions[0]
        .staged_purchase
        .as_mut()
        .unwrap()
        .execution[0]
        .current
        .as_mut()
        .unwrap()
        .gross = "99".parse().unwrap();
    assert!(
        l.finish_investment_review(&altered_review, true, 229)
            .is_err()
    );
    let before_cancel = l.investment_review_view().unwrap().history.len();
    assert!(
        l.finish_investment_review(&staged_review_preview, false, 229)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        l.investment_review_view().unwrap().history.len(),
        before_cancel
    );
    // Legacy snapshot wire shapes remain byte-stable: no current staged fields are injected.
    for algorithm in [
        "decision-execution-review-v1",
        "decision-execution-review-v2",
    ] {
        let mut legacy = staged_snapshot.clone();
        legacy["algorithm"] = algorithm.into();
        legacy.as_object_mut().unwrap().remove("staged_purchase");
        if algorithm.ends_with("v1") {
            legacy.as_object_mut().unwrap().remove("coverage");
        }
        let decoded: e::review::Snapshot = serde_json::from_value(legacy.clone()).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), legacy);
    }
    let staged_review = l
        .finish_investment_review(&staged_review_preview, true, 229)
        .unwrap()
        .unwrap();
    let staged_review_bytes = serde_json::to_vec(&staged_review).unwrap();
    let withdrawal = l
        .prepare_execution_link(
            e::Draft {
                decision_id: staged_frozen.id.clone(),
                kind: e::Kind::Withdraw {
                    target: assigned.id,
                },
                retrospective: false,
                reason: "correct tranche attribution".into(),
                purchase_tranche: None,
            },
            229,
        )
        .unwrap();
    l.finish_execution_link(&withdrawal, true, 229).unwrap();
    assignment.purchase_tranche = Some(2);
    let reassignment = l.prepare_execution_link(assignment, 229).unwrap();
    let reassigned = l
        .finish_execution_link(&reassignment, true, 229)
        .unwrap()
        .unwrap();
    let current = l.typed_decision_view(240).unwrap();
    assert_eq!(
        current.staged_purchases[0].execution[0]
            .current
            .as_ref()
            .unwrap()
            .gross
            .to_string(),
        "0"
    );
    assert_eq!(
        current.staged_purchases[0].execution[1].current_trade_ids,
        vec![trade_id.clone()]
    );
    assert_eq!(
        serde_json::to_vec(
            l.investment_review_view()
                .unwrap()
                .history
                .iter()
                .find(|review| review.id == staged_review.id)
                .unwrap()
        )
        .unwrap(),
        staged_review_bytes
    );
    staged_review_draft.parent = Some(staged_review.id.clone());
    staged_review_draft.body.revision_reason = "Explicit reassignment is new knowledge".into();
    let staged_revision = l
        .prepare_investment_review(staged_review_draft, 229)
        .unwrap();
    let revision_snapshot = serde_json::to_value(&staged_revision.sources.decisions[0]).unwrap();
    assert_eq!(
        revision_snapshot["staged_purchase"]["execution"][0]["current"]["gross"],
        "0"
    );
    assert_eq!(
        revision_snapshot["staged_purchase"]["execution"][1]["current"]["gross"],
        "22"
    );
    l.finish_investment_review(&staged_revision, true, 229)
        .unwrap();
    let unassign = l
        .prepare_execution_link(
            e::Draft {
                decision_id: staged_frozen.id.clone(),
                kind: e::Kind::Withdraw {
                    target: reassigned.id,
                },
                retrospective: false,
                reason: "explicitly leave tranche unassigned".into(),
                purchase_tranche: None,
            },
            229,
        )
        .unwrap();
    l.finish_execution_link(&unassign, true, 229).unwrap();
    let mut unassigned = reassignment.draft.clone();
    unassigned.purchase_tranche = None;
    let unassigned = l.prepare_execution_link(unassigned, 229).unwrap();
    l.finish_execution_link(&unassigned, true, 229).unwrap();
    let unassigned_view = l.typed_decision_view(240).unwrap();
    assert_eq!(
        unassigned_view.staged_purchases[0].unassigned_trade_ids,
        vec![trade_id.clone()]
    );
    assert!(
        unassigned_view.staged_purchases[0]
            .execution
            .iter()
            .all(|batch| batch.current_trade_ids.is_empty())
    );
    let original_links = serde_json::to_value(
        unassigned_view
            .links
            .iter()
            .map(|link| &link.saved)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let reverse_staged = l
        .preview(
            Input::ReverseTrade {
                account: account.clone(),
                target: trade_id,
                evidence: "synthetic financial reversal preserves allocation history".into(),
            },
            229,
        )
        .unwrap();
    l.confirm(&reverse_staged.token, 229).unwrap();
    let final_view = l.typed_decision_view(240).unwrap();
    assert!(
        final_view.staged_purchases[0]
            .unassigned_trade_ids
            .is_empty()
    );
    assert_eq!(
        serde_json::to_vec(
            l.investment_review_view()
                .unwrap()
                .history
                .iter()
                .find(|review| review.id == staged_review.id)
                .unwrap()
        )
        .unwrap(),
        staged_review_bytes
    );
    assert_eq!(
        serde_json::to_value(
            final_view
                .links
                .iter()
                .map(|link| &link.saved)
                .collect::<Vec<_>>()
        )
        .unwrap(),
        original_links
    );
    let expected = serde_json::to_value(&final_view).unwrap();
    let backup = l.backup_finance(&root.path().join("backup")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        230,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), 231)
        .unwrap();
    assert_eq!(
        serde_json::to_value(copy.typed_decision_view(240).unwrap()).unwrap(),
        expected
    );
    assert!(copy.prepare_typed_decision(draft.clone(), 240).is_err());
    assert_eq!(
        serde_json::to_vec(
            copy.investment_review_view()
                .unwrap()
                .history
                .iter()
                .find(|review| review.id == staged_review.id)
                .unwrap()
        )
        .unwrap(),
        staged_review_bytes
    );
    assert!(copy.prepare_typed_decision(staged, 240).is_err());
    assert!(copy.finish_typed_decision(&dp, true, 240).is_err());
    assert!(
        copy.prepare_execution_link(attach(vec![trades[1].id.clone()], true), 240)
            .is_err()
    );
    assert!(copy.finish_execution_link(&first, true, 240).is_err());
    assert_eq!(
        serde_json::to_vec(&copy.investment_review_view().unwrap().history[0]).unwrap(),
        review_bytes
    );
    assert!(
        copy.prepare_investment_review(review_revision, 240)
            .is_err()
    );
    drop(copy);
    drop(l);
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(
        serde_json::to_vec(
            l.investment_review_view()
                .unwrap()
                .history
                .iter()
                .find(|review| review.id == staged_review.id)
                .unwrap()
        )
        .unwrap(),
        staged_review_bytes
    );
    assert_eq!(
        serde_json::to_vec(&l.investment_review_view().unwrap().history[0]).unwrap(),
        review_bytes
    );
    assert_eq!(
        serde_json::to_value(l.typed_decision_view(240).unwrap()).unwrap(),
        expected
    );
    use nanfeng_storage::business_alerts::Choice;
    assert!(l.decision_due_cues(499).unwrap().is_empty());
    let due = l.decision_due_cues(600).unwrap();
    let cue = due.iter().find(|c|c.decision_id==v2.id).unwrap().clone();
    assert!(!due.iter().any(|c|c.decision_id==v1.id),"superseded version is excluded");
    assert_eq!(cue.due_ms,500);assert_eq!(cue.cycle_id,v2.id);
    assert_eq!(l.decision_due_cues(600).unwrap(),due,"ordinary poll preserves original cycle");
    let snoozed=l.handle_decision_alert(&v2.id,Choice::Snooze,Some(610),"",600).unwrap();
    assert!(!l.decision_due_cues(609).unwrap().iter().any(|c|c.decision_id==v2.id));
    let wake=l.decision_due_cues(610).unwrap().into_iter().find(|c|c.decision_id==v2.id).unwrap();
    assert_eq!(wake.cycle_id,snoozed.id);assert_eq!(wake.due_ms,500);
    assert_eq!(l.decision_due_cues(611).unwrap().into_iter().find(|c|c.decision_id==v2.id).unwrap(),wake);
    let closed_cycle=l.handle_decision_alert(&v2.id,Choice::Close,None,"synthetic close",612).unwrap();
    assert!(!l.decision_due_cues(613).unwrap().iter().any(|c|c.decision_id==v2.id));
    let restored=l.handle_decision_alert(&v2.id,Choice::Reopen,None,"",614).unwrap();
    assert_eq!(l.decision_due_cues(615).unwrap().into_iter().find(|c|c.decision_id==v2.id).unwrap().cycle_id,restored.id);
    assert_ne!(restored.id,closed_cycle.id);
    assert!(l.handle_decision_alert(&v1.id, Choice::Acknowledge, None, "", 600).is_err());
    assert!(l.handle_decision_alert(&v2.id, Choice::Acknowledge, None, "", 499).is_err());
    let acknowledged = l.handle_decision_alert(&v2.id, Choice::Acknowledge, None, "", 616).unwrap();
    assert_eq!(acknowledged.decision_id, v2.id);
    assert_eq!(l.decision_alert_view().unwrap().last(), Some(&acknowledged));
    assert!(!l.decision_due_cues(617).unwrap().iter().any(|c|c.decision_id==v2.id));
    assert!(l.review_alert_view().unwrap().is_empty());
    assert!(l.handle_decision_alert(&v2.id, Choice::Close, None, "", 601).is_err());
    let closed = l.handle_decision_alert(&v2.id, Choice::Close, None, "已核对原版本", 618).unwrap();
    drop(l);
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(reopened.decision_alert_view().unwrap().last(), Some(&closed));
    assert!(!reopened.decision_due_cues(619).unwrap().iter().any(|c|c.decision_id==v2.id));
    // The exact opportunity report is frozen with the human decision. It is
    // advisory even when the price and portfolio conditions are Unknown.
    use identity_valuation_fixture as vf;
    let publication = match &staged_frozen.sources.valuations[0] {
        nanfeng_core::valuation::ValuationFact::Publication(p) => p,
        _ => panic!("expected frozen publication"),
    };
    let mut observation = vf::observation();
    observation.id = rf::id(19001);
    observation.scope = c.scope.clone();
    observation.valuation = nanfeng_core::valuation::VersionAnchor {
        id: publication.id.clone(),
        fingerprint: research::fingerprint(publication),
    };
    observation.recorded_ms = 602;
    observation.observed_ms = 602;
    observation.valid_until_ms = 1000;
    observation.price = None;
    observation.price_evidence = None;
    observation.investable_cash = None;
    observation.portfolio_value = None;
    observation.position_value = None;
    observation.concentration_value = None;
    observation.recorded_by = p.user_id.clone();
    let prepared = reopened.valuation_observation_prepare(&observation, 602).unwrap();
    reopened.valuation_observation_confirm(&prepared, true, 603).unwrap();
    let mut opportunity_draft = staged_frozen.draft.clone();
    opportunity_draft.parent = None;
    opportunity_draft.body.staged_purchase = None;
    opportunity_draft.body.validation_ms = 1000;
    opportunity_draft.opportunity_id = Some(observation.id.clone());
    let frozen_preview = reopened.prepare_typed_decision(opportunity_draft.clone(), 604).unwrap();
    let report = frozen_preview.sources.opportunity.as_ref().unwrap();
    assert_eq!(report.observation.id, observation.id);
    assert_eq!(report.valuation.id, publication.id);
    let mut mismatched = opportunity_draft.clone();
    mismatched.valuation_ids.clear();
    assert!(reopened.prepare_typed_decision(mismatched, 604).is_err());
    let mut missing = opportunity_draft.clone();
    missing.opportunity_id = Some(rf::id(19002));
    assert!(reopened.prepare_typed_decision(missing, 604).is_err());
    let decision = reopened.finish_typed_decision(&frozen_preview, true, 605).unwrap().unwrap();
    let mut later = observation.clone();
    later.id = rf::id(19003);
    later.recorded_ms = 606;
    later.observed_ms = 606;
    let later_preview = reopened.valuation_observation_prepare(&later, 606).unwrap();
    reopened.valuation_observation_confirm(&later_preview, true, 607).unwrap();
    drop(reopened);
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let stored = reopened.typed_decision_view(608).unwrap().decisions.into_iter().find(|d| d.id == decision.id).unwrap();
    assert_eq!(serde_json::to_vec(&stored).unwrap(), serde_json::to_vec(&decision).unwrap());
    assert_eq!(stored.sources.opportunity.unwrap().observation.id, observation.id);
    let mut due_plan = draft.clone();
    due_plan.body.stage = DecisionStage::Plan;
    due_plan.body.title = "Unexecuted plan validation".into();
    due_plan.body.validation_ms = 900;
    let plan_preview = reopened.prepare_typed_decision(due_plan, 610).unwrap();
    let plan = reopened.finish_typed_decision(&plan_preview, true, 611).unwrap().unwrap();
    assert!(reopened.handle_decision_alert(&plan.id, Choice::Acknowledge, None, "", 899).is_err());
    let plan_ack = reopened.handle_decision_alert(&plan.id, Choice::Acknowledge, None, "", 900).unwrap();
    assert_eq!(plan_ack.decision_id, plan.id);
    assert_eq!(serde_json::to_vec(reopened.typed_decision_history().unwrap().iter().find(|row| row.id == plan.id).unwrap()).unwrap(), serde_json::to_vec(&plan).unwrap());
    let mut plan_review_body = review_draft.body.clone();
    plan_review_body.title = "Human review of due unexecuted plan".into();
    plan_review_body.original_judgment = "The frozen plan called for later validation".into();
    plan_review_body.observed_result = "No execution is inferred from alert handling".into();
    plan_review_body.revision_reason = "Human first review of due plan".into();
    plan_review_body.actions[0].id = rf::id(19912);
    plan_review_body.actions[0].due_ms = 1000;
    let plan_review_draft = rev::Draft {
        parent: None,
        return_id: returns.id.clone(),
        research_ids: vec![],
        valuation_ids: vec![],
        decision_ids: vec![plan.id.clone()],
        body: plan_review_body,
    };
    let plan_review_preview = reopened.prepare_investment_review(plan_review_draft, 901).unwrap();
    assert_eq!(plan_review_preview.sources.decisions[0].decision.id, plan.id);
    assert_eq!(plan_review_preview.sources.decisions[0].decision.draft.body.stage, DecisionStage::Plan);
    assert!(plan_review_preview.sources.decisions[0].links.is_empty());
    assert!(plan_review_preview.sources.decisions[0].period_trade_ids.is_empty());
    assert_eq!(plan_review_preview.sources.decisions[0].period_execution.as_ref().unwrap().quantity.to_string(), "0");
    let plan_review = reopened.finish_investment_review(&plan_review_preview, true, 902).unwrap().unwrap();
    assert_eq!(plan_review.draft.decision_ids, vec![plan.id.clone()]);
    assert_eq!(plan_review.sources.returns.id, returns.id);
    let plan_review_bytes = serde_json::to_vec(&plan_review).unwrap();
    drop(reopened);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.decision_alert_view().unwrap().last(), Some(&plan_ack));
    assert_eq!(serde_json::to_vec(reopened.typed_decision_history().unwrap().iter().find(|row| row.id == plan.id).unwrap()).unwrap(), serde_json::to_vec(&plan).unwrap());
    assert_eq!(serde_json::to_vec(reopened.investment_review_view().unwrap().history.iter().find(|row| row.id == plan_review.id).unwrap()).unwrap(), plan_review_bytes);
}
