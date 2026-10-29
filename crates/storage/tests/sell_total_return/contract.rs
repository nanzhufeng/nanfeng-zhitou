use super::*;

#[test]
fn sell_total_return_freezes_complete_sources_without_writing_financial_facts_and_restores() {
    use nanfeng_core::{
        corporate_action_sources::{Coverage as CorporateCoverage, Input as CorporateInput},
        market_intake::{Coverage, DataKind, Permission, QuoteActionBasis, SourceContract},
        research::{
            DecisionStage,
            decisions::{Action, Body},
        },
        trade_executions::TradeSide,
    };
    use nanfeng_storage::{
        ledger_workflow::{Input, Ledger},
        research::{decisions as d, decisions::links as e, sell_followup as sf},
    };

    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache
        .save_verified(&profile, "fixture", &session(&profile))
        .unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();

    let account_preview = ledger
        .preview(
            Input::Account {
                label: "total return USD".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 1,
                evidence: "synthetic opening".into(),
            },
            10,
        )
        .unwrap();
    let account = ledger
        .confirm(&account_preview.token, 11)
        .unwrap()
        .result
        .account
        .id;
    for (side, quantity, price, now) in [
        (TradeSide::Buy, "2", "10", 100),
        (TradeSide::Sell, "1", "12", 150),
    ] {
        let preview = ledger
            .preview(
                Input::Trade {
                    account: account.clone(),
                    side,
                    quantity: quantity.parse().unwrap(),
                    price: price.parse().unwrap(),
                    fee: "0".parse().unwrap(),
                    tax: "0".parse().unwrap(),
                    trade_ms: now,
                    settlement_ms: now,
                    evidence: format!("canonical {side:?}"),
                },
                now + 1,
            )
            .unwrap();
        ledger.confirm(&preview.token, now + 2).unwrap();
    }
    let sale = ledger
        .read(&account, 200)
        .unwrap()
        .trades
        .into_iter()
        .find(|trade| trade.side == TradeSide::Sell)
        .unwrap();

    let decision_body = Body {
        currency: "USD".into(),
        listing: sale.listing.clone(),
        listing_revision: sale.listing_revision,
        title: "Synthetic total return sale".into(),
        stage: DecisionStage::Decision,
        action: Action::Sell,
        planned_price: Some("12".parse().unwrap()),
        planned_quantity: Some("1".parse().unwrap()),
        planned_amount: Some("12".parse().unwrap()),
        target_weight: Some("0.1".parse().unwrap()),
        missing_values: String::new(),
        staged_purchase: None,
        reason: "Synthetic sell decision".into(),
        assumptions: "Frozen sources required".into(),
        risks: "No inferred actions".into(),
        invalidation: "Source conflict".into(),
        alternatives: "Hold cash".into(),
        opportunity_cost: "Known alternative".into(),
        validation_ms: 500,
        validation_metric: "Total return report".into(),
        confidence: 60,
        revision_reason: "Initial fixture".into(),
    };
    let decision_preview = ledger
        .prepare_typed_decision(
            d::Draft {
                parent: None,
                account: account.clone(),
                catalog: sale.catalog.clone(),
                instrument: sale.instrument.clone(),
                decision_ms: None,
                research_ids: vec![],
                valuation_ids: vec![],
                opportunity_id: None,
                snapshot_policy: d::SnapshotPolicy {
                    market_offset: 480,
                    market_max_age: 1000,
                    fx_max_age: 1000,
                },
                body: decision_body,
            },
            200,
        )
        .unwrap();
    let decision = ledger
        .finish_typed_decision(&decision_preview, true, 201)
        .unwrap()
        .unwrap();
    let link_preview = ledger
        .prepare_execution_link(
            e::Draft {
                decision_id: decision.id.clone(),
                kind: e::Kind::Attach {
                    trade_ids: vec![sale.id.clone()],
                },
                retrospective: true,
                reason: "Canonical sale anchor".into(),
                purchase_tranche: None,
            },
            202,
        )
        .unwrap();
    ledger
        .finish_execution_link(&link_preview, true, 203)
        .unwrap();
    let plan_preview = ledger
        .prepare_sell_plan(
            sf::PlanDraft {
                decision_id: decision.id,
                trade_id: sale.id.clone(),
                body: nanfeng_core::research::sell_followup::PlanBody {
                    reason: nanfeng_core::research::sell_followup::Reason::PositionControl,
                    extent: nanfeng_core::research::sell_followup::Extent::Partial,
                    rationale: "Synthetic plan".into(),
                    known_information: "Original sale data".into(),
                    after_sale_plan: "Freeze total return sources".into(),
                    offset_minutes: 0,
                },
            },
            204,
        )
        .unwrap();
    let sf::Fact::Plan(plan) = ledger
        .finish_sell_followup(&plan_preview, true, 205)
        .unwrap()
        .unwrap()
    else {
        panic!("plan")
    };
    let due = plan.dues[0].due_ms;

    let corporate_preview = ledger.prepare_corporate_source(CorporateInput {
        listing: sale.listing.clone(), source: "Synthetic complete fund-event archive".into(), source_namespace: "total-return-contract".into(), version: "1".into(),
        from_ms: sale.trade_ms, to_ms: due, coverage: CorporateCoverage::Complete, raw: br#"{"events":[{"event_key":"distribution","kind":"fund_distribution","state":"pending","terms":{"ratio_numerator":null,"ratio_denominator":null,"cash_per_unit":"10","successor_instrument":null},"effective_ms":160,"order":1,"date_basis":"ex_entitlement","payment_ms":170,"cash_currency":"USD"},{"event_key":"fund-split","kind":"fund_split","state":"pending","terms":{"ratio_numerator":"2","ratio_denominator":"1","cash_per_unit":null,"successor_instrument":null},"effective_ms":190,"order":1,"date_basis":"corporate_effective"}]}"#.to_vec(), reason: "Explicit complete source with paid fund distribution and fund split".into(),
    }, due + 1).unwrap();
    let corporate = ledger
        .finish_corporate_source(&corporate_preview, true, due + 2)
        .unwrap()
        .unwrap();
    let reinvest_quote_source = SourceContract {
        name: "Synthetic post-action reinvestment quote".into(),
        version: "1".into(),
        kind: DataKind::Quote,
        permission: Permission::LocalUseDeclared,
        allows_cache: true,
        allows_display: true,
        coverage: Coverage::Complete,
        from_ms: 180,
        to_ms: 180,
        delay_ms: Some(0),
    };
    let reinvest_quote_raw = serde_json::to_vec(&serde_json::json!({"kind":"quote","effective_ms":180,"price":"10","status":"official_realtime","interval":"tick"})).unwrap();
    ledger
        .archive_market_file(
            &sale.listing,
            480,
            nanfeng_core::market_sessions::market_date_at(180, 480).unwrap(),
            reinvest_quote_source,
            reinvest_quote_raw,
            due + 3,
        )
        .unwrap();
    let reinvest_session_source = SourceContract {
        name: "Synthetic post-action reinvestment session".into(),
        version: "1".into(),
        kind: DataKind::Session,
        permission: Permission::LocalUseDeclared,
        allows_cache: true,
        allows_display: true,
        coverage: Coverage::Complete,
        from_ms: 180,
        to_ms: 180,
        delay_ms: Some(0),
    };
    let reinvest_session_raw = serde_json::to_vec(
        &serde_json::json!({"kind":"session","effective_ms":180,"status":"trading"}),
    )
    .unwrap();
    ledger
        .archive_market_file(
            &sale.listing,
            480,
            nanfeng_core::market_sessions::market_date_at(180, 480).unwrap(),
            reinvest_session_source,
            reinvest_session_raw,
            due + 4,
        )
        .unwrap();
    let reinvest_inputs = ledger
        .market_quote_inputs(&sale.listing, due + 10, due + 10)
        .unwrap()
        .items
        .into_iter()
        .filter(|item| {
            item.source == "Synthetic post-action reinvestment quote"
                || item.source == "Synthetic post-action reinvestment session"
        })
        .map(|item| item.id)
        .collect();
    let reinvest_quote_preview = ledger
        .prepare_market_quote(
            nanfeng_storage::market_quote::Draft {
                input_ids: Some(reinvest_inputs),
                listing: sale.listing.clone(),
                target_ms: 180,
                known_ms: due + 10,
                offset: 480,
                max_age_ms: 100,
                quote_action_basis: QuoteActionBasis::PostCorporateActions,
                reason: "Human-confirmed post-action reinvestment quote".into(),
            },
            due + 10,
        )
        .unwrap();
    let reinvest_quote = ledger
        .finish_market_quote(&reinvest_quote_preview, true, due + 11)
        .unwrap()
        .unwrap();
    let quote_source = SourceContract {
        name: "Synthetic post-action quote".into(),
        version: "1".into(),
        kind: DataKind::Quote,
        permission: Permission::LocalUseDeclared,
        allows_cache: true,
        allows_display: true,
        coverage: Coverage::Complete,
        from_ms: due,
        to_ms: due,
        delay_ms: Some(0),
    };
    let quote_raw = serde_json::to_vec(&serde_json::json!({"kind":"quote","effective_ms":due,"price":"6.6","status":"official_realtime","interval":"tick"})).unwrap();
    ledger
        .archive_market_file(
            &sale.listing,
            480,
            nanfeng_core::market_sessions::market_date_at(due, 480).unwrap(),
            quote_source,
            quote_raw,
            due + 13,
        )
        .unwrap();
    let session_source = SourceContract {
        name: "Synthetic post-action session".into(),
        version: "1".into(),
        kind: DataKind::Session,
        permission: Permission::LocalUseDeclared,
        allows_cache: true,
        allows_display: true,
        coverage: Coverage::Complete,
        from_ms: due,
        to_ms: due,
        delay_ms: Some(0),
    };
    let session_raw = serde_json::to_vec(
        &serde_json::json!({"kind":"session","effective_ms":due,"status":"trading"}),
    )
    .unwrap();
    ledger
        .archive_market_file(
            &sale.listing,
            480,
            nanfeng_core::market_sessions::market_date_at(due, 480).unwrap(),
            session_source,
            session_raw,
            due + 14,
        )
        .unwrap();
    let endpoint_inputs = ledger
        .market_quote_inputs(&sale.listing, due + 20, due + 20)
        .unwrap()
        .items
        .into_iter()
        .filter(|item| {
            item.source == "Synthetic post-action quote"
                || item.source == "Synthetic post-action session"
        })
        .map(|item| item.id)
        .collect();
    let quote_preview = ledger
        .prepare_market_quote(
            nanfeng_storage::market_quote::Draft {
                input_ids: Some(endpoint_inputs),
                listing: sale.listing.clone(),
                target_ms: due,
                known_ms: due + 20,
                offset: 480,
                max_age_ms: 100,
                quote_action_basis: QuoteActionBasis::PostCorporateActions,
                reason: "Human-confirmed post-action endpoint quote".into(),
            },
            due + 20,
        )
        .unwrap();
    assert!(
        !quote_preview.view.blocked && quote_preview.view.value.is_some(),
        "endpoint quote must be usable: {:?}",
        quote_preview.view
    );
    let quote = ledger
        .finish_market_quote(&quote_preview, true, due + 21)
        .unwrap()
        .unwrap();

    let benchmark = ledger
        .define_security(
            "SYNBENCH",
            "XNAS",
            "USD",
            "Synthetic total-return benchmark",
            "fixture",
            nanfeng_core::securities::InstrumentKind::Stock,
            "UTC",
            1,
            due + 22,
        )
        .unwrap();
    let benchmark_corporate_preview = ledger
        .prepare_corporate_source(
            CorporateInput {
                listing: benchmark.listing.clone(),
                source: "Synthetic benchmark complete no-action archive".into(),
                source_namespace: "total-return-benchmark-contract".into(),
                version: "1".into(),
                from_ms: sale.trade_ms,
                to_ms: due,
                coverage: CorporateCoverage::Complete,
                raw: br#"{"events":[]}"#.to_vec(),
                reason: "Explicit benchmark complete source without actions".into(),
            },
            due + 23,
        )
        .unwrap();
    let benchmark_corporate = ledger
        .finish_corporate_source(&benchmark_corporate_preview, true, due + 24)
        .unwrap()
        .unwrap();
    for (label, effective_ms, price) in [("start", sale.trade_ms, "100"), ("end", due, "110")] {
        for (kind, raw) in [
            (
                DataKind::Quote,
                serde_json::json!({"kind":"quote","effective_ms":effective_ms,"price":price,"status":"official_realtime","interval":"tick"}),
            ),
            (
                DataKind::Session,
                serde_json::json!({"kind":"session","effective_ms":effective_ms,"status":"trading"}),
            ),
        ] {
            let source = SourceContract {
                name: format!("Synthetic benchmark {label} {kind:?}"),
                version: "1".into(),
                kind,
                permission: Permission::LocalUseDeclared,
                allows_cache: true,
                allows_display: true,
                coverage: Coverage::Complete,
                from_ms: effective_ms,
                to_ms: effective_ms,
                delay_ms: Some(0),
            };
            ledger
                .archive_market_file(
                    &benchmark.listing,
                    0,
                    nanfeng_core::market_sessions::market_date_at(effective_ms, 0).unwrap(),
                    source,
                    serde_json::to_vec(&raw).unwrap(),
                    due + 25,
                )
                .unwrap();
        }
    }
    let mut benchmark_quote = |target_ms, label: &str| {
        let inputs = ledger
            .market_quote_inputs(&benchmark.listing, due + 30, due + 30)
            .unwrap()
            .items
            .into_iter()
            .filter(|item| {
                item.source
                    .starts_with(&format!("Synthetic benchmark {label} "))
            })
            .map(|item| item.id)
            .collect();
        let preview = ledger
            .prepare_market_quote(
                nanfeng_storage::market_quote::Draft {
                    input_ids: Some(inputs),
                    listing: benchmark.listing.clone(),
                    target_ms,
                    known_ms: due + 30,
                    offset: 0,
                    max_age_ms: 100,
                    quote_action_basis: QuoteActionBasis::PostCorporateActions,
                    reason: format!("Human-confirmed benchmark {label} quote"),
                },
                due + 30,
            )
            .unwrap();
        ledger
            .finish_market_quote(&preview, true, due + 30)
            .unwrap()
            .unwrap()
    };
    let benchmark_start = benchmark_quote(sale.trade_ms, "start");
    let benchmark_end = benchmark_quote(due, "end");

    let report_draft = sf::ReportDraft {
        price: None,
        total_return: Some(sf::total_return::Selection {
            corporate_source_id: corporate.body.context.id.clone(),
            end_quote_id: quote.command.id.clone(),
            known_ms: due + 30,
            report_currency: "USD".into(),
            mode: nanfeng_core::research::sell_total_return::Mode::ReinvestAfterPayment,
            reinvestments: vec![sf::total_return::Reinvestment {
                economic_key: corporate.body.events[0].economic_key.clone(),
                quote_id: reinvest_quote.command.id.clone(),
                order: 2,
            }],
            fx_choices: vec![],
            max_fx_age_ms: 0,
            benchmark: Some(sf::total_return::BenchmarkSelection {
                corporate_source_id: benchmark_corporate.body.context.id.clone(),
                start_quote_id: benchmark_start.command.id.clone(),
                end_quote_id: benchmark_end.command.id.clone(),
                mode: nanfeng_core::research::sell_total_return::Mode::CashHeld,
                reinvestments: vec![],
                fx_choices: vec![],
            }),
        }),
        plan_id: plan.id.clone(),
        months: 1,
        parent: None,
        review_id: None,
        body: nanfeng_core::research::sell_followup::ReportBody {
            reason_assessment: "Source-backed counterfactual".into(),
            information_vs_outcome: "No hindsight".into(),
            short_term_volatility: "Not a trade judgement".into(),
            rule_review: "Report only".into(),
            absolute_performance_gap: "Frozen total return".into(),
            benchmark_performance_gap: "No benchmark in this increment".into(),
            data_gaps: "No corporate actions in complete source".into(),
            revision_reason: "First total return report".into(),
        },
    };
    let before = serde_json::to_value(ledger.read(&account, due + 31).unwrap()).unwrap();
    let report_preview = ledger.prepare_sell_report(report_draft, due + 30).unwrap();
    let sf::Fact::Report(report) = ledger
        .finish_sell_followup(&report_preview, true, due + 31)
        .unwrap()
        .unwrap()
    else {
        panic!("report")
    };
    let total = report
        .sources
        .total_return
        .as_ref()
        .expect("frozen total return");
    let nanfeng_core::research::sell_total_return::Outcome::Exact {
        initial_value,
        terminal_value,
        end_units, steps,
        ..
    } = &total.calculation.result
    else {
        panic!("exact total return: {:?}", total.calculation.result)
    };
    assert_eq!(
        (
            initial_value.numerator.as_str(),
            initial_value.denominator.as_str()
        ),
        ("12", "1")
    );
    assert_eq!(
        (
            terminal_value.numerator.as_str(),
            terminal_value.denominator.as_str()
        ),
        ("132", "5")
    );
    assert_eq!(
        (end_units.numerator.as_str(), end_units.denominator.as_str()),
        ("4", "1")
    );
    assert_eq!(
        steps.iter().map(|step| step.kind.as_str()).collect::<Vec<_>>(),
        vec!["fund_distribution", "reinvestment", "fund_split"]
    );
    let comparison = total
        .comparison
        .as_ref()
        .expect("frozen total-return comparison");
    let nanfeng_core::research::sell_total_return::ComparisonOutcome::Exact {
        rate_difference,
        relative_wealth_ratio,
    } = &comparison.result
    else {
        panic!(
            "exact comparison: {:?}; benchmark: {:?}",
            comparison.result,
            total.benchmark.as_ref().unwrap().calculation.result
        )
    };
    assert_eq!(
        (
            rate_difference.numerator.as_str(),
            rate_difference.denominator.as_str()
        ),
        ("11", "10")
    );
    assert_eq!(
        (
            relative_wealth_ratio.numerator.as_str(),
            relative_wealth_ratio.denominator.as_str()
        ),
        ("2", "1")
    );
    assert_eq!(
        serde_json::to_value(ledger.read(&account, due + 31).unwrap()).unwrap(),
        before
    );

    let expected = serde_json::to_value(ledger.sell_followup_view(due + 31).unwrap()).unwrap();
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let (pending, preview) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        due + 40,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&preview.token, &grant, keys, due + 41)
        .unwrap();
    assert_eq!(
        serde_json::to_value(copy.sell_followup_view(due + 31).unwrap()).unwrap(),
        expected
    );
}
