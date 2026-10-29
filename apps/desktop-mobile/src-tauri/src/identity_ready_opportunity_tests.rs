#[test]
fn g13_complete_source_opportunity_human_decision_frozen_reopen() {
    use crate::ledger::Request as F;
    use nanfeng_core::{research::{fingerprint, ResearchFact}, valuation::{OpportunityObservation, OpportunityStatus, GateState}};
    use nanfeng_storage::{financial_summary as sum, identity_valuation::{Selection, ConcentrationMapping}, research::decisions as d};
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let send = |r: &mut Runtime<Keys>, operation| send_finance(r, &p, operation);
    send(&mut r, F::Open { create: true }).unwrap();
    let (research_selection, _, candidate) = valuation_candidate(&mut r, &p);
    exercise_valuation_publication_tokens(&mut r, &p, &candidate);
    let publication = r.finance_result.as_ref().unwrap().valuation_publication.as_ref().unwrap().clone();
    let selection = Selection { catalog: candidate.scope.catalog.clone(), entity: candidate.scope.entity.clone() };
    let l = r.finance.as_mut().unwrap();
    let security = l.securities().unwrap().into_iter().find(|s| s.instrument == selection.entity).unwrap();
    let at = clock();
    let ap = l.preview(Input::Account { label: "G13 isolated USD source".into(), opening: "1000".parse().unwrap(), opening_ms: 1, evidence: "synthetic independent USD1000".into() }, at).unwrap();
    let account = l.confirm(&ap.token, at).unwrap().result.account.id;
    let tp = l.preview_mapped(Input::Trade { account: account.clone(), side: nanfeng_core::trade_executions::TradeSide::Buy, quantity: "2".parse().unwrap(), price: "10".parse().unwrap(), fee: "0".parse().unwrap(), tax: "0".parse().unwrap(), trade_ms: 2, settlement_ms: 2, evidence: "Synthetic historical holding; no order or real execution".into() }, at, None, Some(security.listing.clone())).unwrap();
    let trade = l.confirm(&tp.token, at).unwrap().result.trades[0].clone();
    let offset = freeze_current_market_quote(l, &security.listing, at);
    let query = sum::Query { currency: "USD".into(), at_ms: at, known_ms: at, market_offset: offset, market_max_age: 86400000, fx_max_age: 86400000, valuation_policy: sum::ValuationPolicy::TradeDateV2, fund_scope: None };
    send(&mut r, F::SummaryRead { query: query.clone() }).unwrap();
    let summary = r.finance_result.take().unwrap();
    send(&mut r, F::SummaryFreeze { query: summary.summary.as_ref().unwrap().query.clone(), expected: summary.summary.as_ref().unwrap().fingerprint.clone(), expected_net_worth: None, confirmed: true }).unwrap();
    let frozen = r.finance_result.take().unwrap();
    let summary_id = frozen.summary_frozen.as_ref().unwrap().id.clone();
    send(&mut r, F::SummaryHistory).unwrap();
    let summaries = r.finance_result.take().unwrap();
    send(&mut r, F::ValuationPortfolioSource { summary_id: summary_id.clone(), selection: selection.clone() }).unwrap();
    let source = r.finance_result.take().unwrap();
    let s = source.valuation_portfolio_source.as_ref().unwrap();
    assert_eq!(s.investable_cash.to_string(), "980");
    assert_eq!(s.portfolio_value.to_string(), "1000");
    assert_eq!(s.position_value.to_string(), "20");
    send(&mut r, F::ValuationConcentrationInventory { summary_id: summary_id.clone(), selection: selection.clone() }).unwrap();
    let inventory = r.finance_result.take().unwrap();
    assert_eq!(inventory.valuation_concentration_inventory.as_ref().unwrap().positions.len(), 1);
    send(&mut r, F::ResearchView { selection: research_selection }).unwrap();
    let research = r.finance_result.take().unwrap();
    let evidence = research.research_view.as_ref().unwrap().facts.iter().find_map(|f| if let ResearchFact::Evidence(e) = f {Some(e)} else {None}).unwrap();
    send(&mut r, F::ValuationView { selection: selection.clone() }).unwrap();
    let initial = r.finance_result.take().unwrap();
    let recorded = clock();
    let observation: OpportunityObservation = serde_json::from_value(serde_json::json!({
        "id":"13131313131313131313131313131313", "scope":candidate.scope, "valuation":{"id":publication.id,"fingerprint":fingerprint(&publication)},
        "recorded_ms":recorded,"observed_ms":at,"valid_until_ms":(recorded/60000+120)*60000,
        "price":"10","currency":"USD","price_evidence":{"evidence_id":evidence.id,"fingerprint":fingerprint(evidence)},
        "thesis_health":"valid","evidence_quality":"complete","latest_financials_processed":true,"cooldown_elapsed":true,
        "order_budget":"100","investable_cash":null,"minimum_cash_reserve":"500","liquidity_capacity":"200",
        "portfolio_value":null,"position_value":null,"concentration_value":null,"position_limit":"0.2","concentration_limit":"0.3",
        "assessment_reason":"Synthetic complete conditions; human review only, no trading authorization", "recorded_by":p.user_id
    })).unwrap();
    let mappings = vec![ConcentrationMapping { catalog: selection.catalog.clone(), entity: selection.entity.clone(), category: "G13 synthetic category".into() }];
    let prepare = F::ValuationObservationFromSummaryConcentrationPrepare { observation: Box::new(observation.clone()), summary_id: summary_id.clone(), mappings: mappings.clone() };
    let prepare_request = serde_json::json!({"action":"valuation_observation_from_summary_concentration_prepare","observation":observation,"summary_id":summary_id,"mappings":mappings.iter().map(|m| serde_json::json!({"catalog":m.catalog,"entity":m.entity,"category":m.category})).collect::<Vec<_>>()});
    send(&mut r, prepare).unwrap();
    let preview = r.finance_result.take().unwrap();
    let op = preview.valuation_observation_preview.as_ref().unwrap();
    assert_eq!(op.report.status, OpportunityStatus::ReadyForReview);
    assert_eq!(op.report.gates.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), vec!["price","freshness","thesis","evidence","financials","cooldown","cash","liquidity","position","concentration","version_review"]);
    assert!(op.report.gates.iter().all(|g| g.state == GateState::Pass));
    assert!(!op.report.blocks_execution_record);
    assert_eq!(op.observation.portfolio_source.as_ref().unwrap().concentration_source.as_ref().unwrap().category_value.to_string(), "20");
    // Independent literals: ideal upper 12.32 >= price10; cash980-100>=500;
    // budget100<=liquidity200; position/category20+100<=1000*.2/.3.
    let finish = F::ValuationObservationFinish { token: op.token.clone(), publish: true, confirmed: true };
    let finish_request = serde_json::json!({"action":"valuation_observation_finish","token":op.token,"publish":true,"confirmed":true});
    send(&mut r, finish).unwrap();
    let saved = r.finance_result.take().unwrap();
    send(&mut r, F::ValuationView { selection: selection.clone() }).unwrap();
    let read_saved = r.finance_result.take().unwrap();
    assert_eq!(read_saved.valuation_view.as_ref().unwrap().reports[0].status, OpportunityStatus::ReadyForReview);
    send(&mut r, F::TypedDecisionListings { catalog: selection.catalog.clone() }).unwrap();
    let listings = r.finance_result.take().unwrap();
    send(&mut r, F::TypedDecisionView).unwrap();
    let decision_initial = r.finance_result.take().unwrap();
    let body = serde_json::from_value(serde_json::json!({"currency":"USD","listing":security.listing,"listing_revision":trade.listing_revision,"title":"G13 human review of complete opportunity","stage":"decision","action":"watch","planned_price":null,"planned_quantity":null,"planned_amount":null,"target_weight":null,"missing_values":"Watch action, no planned trade","reason":"Review all eleven original gates","assumptions":"Synthetic complete evidence","risks":"Synthetic inputs do not establish market accuracy","invalidation":"Thesis invalidation requires new review","alternatives":"Wait for real licensed sources","opportunity_cost":"Hold cash","validation_ms":(recorded/86400000+1)*86400000,"validation_metric":"Verify original filing","confidence":60,"revision_reason":"First explicit human review"})).unwrap();
    let draft = Box::new(d::Draft { parent: None, opportunity_id: Some(observation.id.clone()), account: account.clone(), catalog: selection.catalog.clone(), instrument: selection.entity.clone(), decision_ms: None, research_ids: vec![], valuation_ids: vec![publication.id.clone()], snapshot_policy: d::SnapshotPolicy { market_offset: offset, market_max_age: 86400000, fx_max_age: 86400000 }, body });
    send(&mut r, F::TypedDecisionPrepare { draft }).unwrap();
    let decision_preview = r.finance_result.take().unwrap();
    let token = r.typed_decision_pending.as_ref().unwrap().token.clone();
    send(&mut r, F::TypedDecisionFinish { token, publish: true, confirmed: true }).unwrap();
    let decision_saved = r.finance_result.take().unwrap();
    let decision = decision_saved.typed_decision_frozen.as_ref().unwrap();
    assert_eq!(decision.sources.opportunity.as_ref().unwrap().status, OpportunityStatus::ReadyForReview);
    assert_eq!(decision.sources.opportunity.as_ref().unwrap().observation.id, observation.id);
    let decision_bytes = serde_json::to_vec(decision).unwrap();
    let observation_bytes = serde_json::to_vec(&op.observation).unwrap();
    r.lock();
    assert!(send(&mut r, F::ValuationView { selection: selection.clone() }).is_err());
    assert!(send(&mut r, F::TypedDecisionView).is_err());
    r.act(Request::Offline { key: p.key() }).unwrap();
    send(&mut r, F::Open { create: false }).unwrap();
    send(&mut r, F::ValuationView { selection }).unwrap();
    let reopened = r.finance_result.take().unwrap();
    assert_eq!(serde_json::to_vec(&reopened.valuation_view.as_ref().unwrap().reports[0].observation).unwrap(), observation_bytes);
    send(&mut r, F::TypedDecisionView).unwrap();
    let decision_reopened = r.finance_result.take().unwrap();
    assert_eq!(serde_json::to_vec(&decision_reopened.typed_decision_view.as_ref().unwrap().decisions[0]).unwrap(), decision_bytes);
    // Keep the real Response wire key order: domain fingerprints hash struct
    // serialization, while nesting Responses in serde_json::Value sorts keys.
    let wire = [
        ("summary", &summary), ("frozen", &frozen), ("summaries", &summaries),
        ("source", &source), ("inventory", &inventory), ("initial", &initial),
        ("preview", &preview), ("saved", &saved), ("readSaved", &read_saved),
        ("reopened", &reopened), ("listings", &listings),
        ("decisionInitial", &decision_initial), ("decisionPreview", &decision_preview),
        ("decisionSaved", &decision_saved), ("decisionReopened", &decision_reopened),
    ].into_iter().map(|(name, response)| (name, serde_json::to_string(response).unwrap())).collect::<std::collections::BTreeMap<_, _>>();
    println!("G13_READY_NATIVE={}", serde_json::json!({"wire":wire,"prepareRequest":prepare_request,"finishRequest":finish_request,"account":account,"offset":offset,"observationBytesPreserved":true,"decisionBytesPreserved":true}));
}
