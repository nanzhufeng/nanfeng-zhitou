#[path = "support/valuation_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{research::fingerprint, valuation::*};

#[test]
fn missing_non_applicable_and_unrepresentable_inputs_never_publish() {
    for case in 0..9 {
        let mut c = candidate();
        match case {
            0 => c.currency = None,
            1 => c.incremental_dilution = None,
            2 => c.applicability = Applicability::FinancialBusiness,
            3 => c.scenarios[0].fcff = Some(d("-1")),
            4 => c.interest_bearing_debt = Some(d("100000")),
            5 => c.financial_evidence.clear(),
            6 => {
                c.scenarios = [
                    c.scenarios[1].clone(),
                    c.scenarios[1].clone(),
                    c.scenarios[1].clone(),
                ]
            }
            7 => c.scenarios[2].multiple = Some(d("79228162514264337593543950335")),
            _ => c.share_unit = None,
        }
        let calc = calculate(&c, &research(), &book()).unwrap();
        assert!(
            matches!(calc.status, CalculationStatus::Unknown(_)),
            "case {case}"
        );
        let h = vec![ValuationFact::Candidate(c)];
        let mut cmd = command(&h);
        cmd.expected_calculation_fingerprint = fingerprint(&calc);
        assert!(prepare_publication(&h, &research(), &book(), &cmd, &human()).is_err());
    }
}
#[test]
fn declared_monetary_and_share_scales_produce_identical_values() {
    let mut distant = candidate();
    distant.forecast_start_ms += 86_400_000;
    distant.forecast_end_ms += 86_400_000;
    assert!(calculate(&distant, &research(), &book()).is_err()); // Forward multiple cannot silently use remote-year FCFF without discounting.
    let mut c = candidate();
    c.monetary_unit = Some(Unit::Thousands);
    c.share_unit = Some(Unit::Thousands);
    for (s, n) in c.scenarios.iter_mut().zip(["0.08", "0.1", "0.12"]) {
        s.fcff = Some(d(n));
    }
    c.excess_cash = Some(d("0.05"));
    c.interest_bearing_debt = Some(d("0.02"));
    c.basic_shares = Some(d("0.01"));
    c.incremental_dilution = Some(d("0.002"));
    assert_eq!(
        calculate(&c, &research(), &book()).unwrap().status,
        calculate(&candidate(), &research(), &book())
            .unwrap()
            .status
    );
}
#[test]
fn publication_requires_human_exact_calculation_and_current_research_review() {
    use nanfeng_core::research::{ResearchActor, ResearchFact};
    let h = vec![ValuationFact::Candidate(candidate())];
    let cmd = command(&h);
    let ai = ResearchActor::Ai {
        model: "synthetic".into(),
        prompt_version: "v1".into(),
    };
    assert!(prepare_publication(&h, &research(), &book(), &cmd, &ai).is_err());
    let mut wrong = cmd.clone();
    wrong.expected_calculation_fingerprint = "0".repeat(64);
    assert!(prepare_publication(&h, &research(), &book(), &wrong, &human()).is_err());
    let mut r = research();
    let mut e = fixture::research_fixture::evidence(21);
    e.collected_ms = 65;
    r.push(ResearchFact::Evidence(e));
    assert!(prepare_publication(&h, &r, &book(), &cmd, &human()).is_err());
    let mut refreshed = cmd;
    refreshed.expected_review_fingerprint = review_fingerprint(&h, &r, &id(8001));
    assert!(prepare_publication(&h, &r, &book(), &refreshed, &human()).is_ok());
}
#[test]
fn price_trigger_alone_never_bypasses_any_required_condition() {
    assert_eq!(
        report(&history(), &research(), &book(), &request())
            .unwrap()
            .status,
        OpportunityStatus::ReadyForReview
    );
    for case in 0..13 {
        let mut h = history();
        let ValuationFact::Observation(o) = h.last_mut().unwrap() else {
            panic!()
        };
        let expected = match case {
            0 => {
                o.thesis_health = ThesisHealth::Invalid;
                OpportunityStatus::Review
            }
            1 => {
                o.evidence_quality = EvidenceQuality::Weak;
                OpportunityStatus::Review
            }
            2 => {
                o.investable_cash = Some(d("120"));
                OpportunityStatus::Risk
            }
            3 => {
                o.liquidity_capacity = Some(d("80"));
                OpportunityStatus::Risk
            }
            4 => {
                o.position_limit = Some(d("0.14"));
                OpportunityStatus::Risk
            }
            5 => {
                o.concentration_limit = Some(d("0.19"));
                OpportunityStatus::Risk
            }
            6 => {
                o.latest_financials_processed = Some(false);
                OpportunityStatus::Review
            }
            7 => {
                o.cooldown_elapsed = Some(false);
                OpportunityStatus::Review
            }
            8 => {
                o.thesis_health = ThesisHealth::Unknown;
                OpportunityStatus::Unknown
            }
            9 => {
                o.currency = Some("CNY".into());
                OpportunityStatus::Unknown
            }
            10 => {
                o.price_evidence = None;
                OpportunityStatus::Unknown
            }
            11 => {
                o.portfolio_value = None;
                OpportunityStatus::Unknown
            }
            _ => {
                o.valid_until_ms = 80;
                OpportunityStatus::Unknown
            }
        };
        let result = report(&h, &research(), &book(), &request()).unwrap();
        assert_eq!(result.status, expected, "case {case}");
        assert!(!result.blocks_execution_record);
        assert_eq!(result.gates.len(), 11);
    }
    let mut h = history();
    let ValuationFact::Observation(o) = h.last_mut().unwrap() else {
        panic!()
    };
    o.price = Some(d("150"));
    assert_eq!(
        report(&h, &research(), &book(), &request()).unwrap().status,
        OpportunityStatus::Watching
    );
}

#[test]
fn source_bound_portfolio_conditions_cannot_mix_with_hand_entered_amounts() {
    let mut observation = observation();
    let source = OpportunityPortfolioSource {
        version: "opportunity-portfolio-source-v1".into(),
        summary_id: id(8101),
        summary_fingerprint: "a".repeat(64),
        as_of_ms: observation.observed_ms,
        report_currency: "USD".into(),
        investable_cash: d("300"),
        portfolio_value: d("1000"),
        position_value: d("50"),
        position_projection_fingerprint: "b".repeat(64),
        market_input_fingerprint: "c".repeat(64),
        concentration_source: None,
    };
    observation.portfolio_source = Some(source.clone());
    assert!(validate_append(
        &[ValuationFact::Candidate(candidate()), ValuationFact::Publication(publication())],
        &ValuationFact::Observation(observation.clone()),
        &research(),
        &book(),
    )
    .is_err());

    observation.investable_cash = None;
    observation.portfolio_value = None;
    observation.position_value = None;
    observation.concentration_value = None;
    let history = vec![
        ValuationFact::Candidate(candidate()),
        ValuationFact::Publication(publication()),
        ValuationFact::Observation(observation),
    ];
    let result = report(&history, &research(), &book(), &request()).unwrap();
    assert_eq!(
        result.gates.iter().find(|gate| gate.name == "cash").unwrap().state,
        GateState::Pass
    );
    assert_eq!(
        result
            .gates
            .iter()
            .find(|gate| gate.name == "position")
            .unwrap()
            .state,
        GateState::Pass
    );
    assert_eq!(
        result
            .gates
            .iter()
            .find(|gate| gate.name == "concentration")
            .unwrap()
            .state,
        GateState::Unknown
    );
}

#[test]
fn explicit_category_mapping_source_drives_concentration_without_guessing_labels() {
    let mut observation = observation();
    observation.investable_cash = None;
    observation.portfolio_value = None;
    observation.position_value = None;
    observation.concentration_value = None;
    observation.concentration_limit = Some(d("0.19"));
    observation.portfolio_source = Some(OpportunityPortfolioSource {
        version: "opportunity-portfolio-source-v1".into(),
        summary_id: id(8111),
        summary_fingerprint: "a".repeat(64),
        as_of_ms: observation.observed_ms,
        report_currency: "USD".into(),
        investable_cash: d("300"),
        portfolio_value: d("1000"),
        position_value: d("50"),
        position_projection_fingerprint: "b".repeat(64),
        market_input_fingerprint: "c".repeat(64),
        concentration_source: Some(OpportunityConcentrationSource {
            version: "opportunity-concentration-source-v1".into(),
            category: "synthetic-category-a".into(),
            category_value: d("100"),
            mappings: vec![
                OpportunityConcentrationMapping {
                    catalog: id(8112),
                    instrument: id(8113),
                    category: "synthetic-category-a".into(),
                    position_value: d("50"),
                },
                OpportunityConcentrationMapping {
                    catalog: id(8114),
                    instrument: id(8115),
                    category: "synthetic-category-a".into(),
                    position_value: d("50"),
                },
            ],
            mapping_fingerprint: "d".repeat(64),
        }),
    });
    let history = vec![
        ValuationFact::Candidate(candidate()),
        ValuationFact::Publication(publication()),
        ValuationFact::Observation(observation),
    ];
    let result = report(&history, &research(), &book(), &request()).unwrap();
    assert_eq!(result.status, OpportunityStatus::Risk);
    assert_eq!(
        result
            .gates
            .iter()
            .find(|gate| gate.name == "concentration")
            .unwrap()
            .state,
        GateState::Fail
    );
}
#[test]
fn immutable_revisions_preserve_old_calculation_and_require_new_opportunity_review() {
    let mut h = history();
    let old = publication();
    let mut c = candidate();
    c.id = id(8003);
    c.base_publication = Some(old.id.clone());
    c.created_ms = 85;
    c.scenarios[2].multiple = Some(d("14"));
    validate_append(
        &h,
        &ValuationFact::Candidate(c.clone()),
        &research(),
        &book(),
    )
    .unwrap();
    h.push(ValuationFact::Candidate(c.clone()));
    let cmd = PublishValuation {
        id: id(8011),
        candidate_id: c.id.clone(),
        expected_calculation_fingerprint: fingerprint(
            &calculate(&c, &research(), &book()).unwrap(),
        ),
        expected_review_fingerprint: review_fingerprint(&h, &research(), &c.id),
        confirmed_ms: 90,
        reason: "修订合成倍数假设".into(),
    };
    let next = prepare_publication(&h, &research(), &book(), &cmd, &human()).unwrap();
    assert_eq!(next.version, 2);
    h.push(ValuationFact::Publication(next));
    assert_eq!(
        report(&h, &research(), &book(), &request()).unwrap().status,
        OpportunityStatus::Review
    );
    let mut historical = request();
    historical.as_of_ms = 84;
    assert_eq!(
        report(&h, &research(), &book(), &historical)
            .unwrap()
            .status,
        OpportunityStatus::ReadyForReview
    );
    assert_eq!(h[1], ValuationFact::Publication(old));
}
#[test]
fn forged_frozen_results_wrong_scope_and_new_evidence_are_detected() {
    let mut updated = history();
    let mut newer = observation();
    newer.id = id(8021);
    newer.recorded_ms = 85;
    newer.thesis_health = ThesisHealth::Invalid;
    updated.push(ValuationFact::Observation(newer));
    assert_eq!(
        report(&updated, &research(), &book(), &request())
            .unwrap()
            .status,
        OpportunityStatus::Review
    );
    let mut h = history();
    let ValuationFact::Publication(p) = &mut h[1] else {
        panic!()
    };
    let CalculationStatus::Computed(v) = &mut p.calculation.status else {
        panic!()
    };
    v.scenarios[0] = d("999");
    assert!(validate_history(&h, &research(), &book()).is_err());
    let mut c = candidate();
    c.scope.owner = id(9999);
    assert!(calculate(&c, &research(), &book()).is_err());
    let mut r = research();
    let mut e = fixture::research_fixture::evidence(21);
    e.collected_ms = 85;
    r.push(nanfeng_core::research::ResearchFact::Evidence(e));
    let report = report(&history(), &r, &book(), &request()).unwrap();
    assert_eq!(report.status, OpportunityStatus::Review);
}

#[test]
fn transparent_fcff_multiple_has_independent_golden_range_and_matrix() {
    let r = calculate(&candidate(), &research(), &book()).unwrap();
    let CalculationStatus::Computed(v) = r.status else {
        panic!("expected transparent result")
    };
    // EV = 80*8 / 100*10 / 120*12; net cash = 50-20; diluted shares = 10+2.
    assert_eq!(v.scenarios, [d("55.833333"), d("85.833333"), d("122.5")]);
    assert_eq!(v.fair_range, [d("55.833333"), d("122.5")]);
    assert_eq!(v.ideal_range, [d("44.666667"), d("98")]);
    assert_eq!(v.attractive_price, d("33.5"));
    assert_eq!(
        v.sensitivity[0],
        [d("55.833333"), d("69.166667"), d("82.5")]
    );
    assert_eq!(v.sensitivity[2], [d("82.5"), d("102.5"), d("122.5")]);
    assert_eq!(r.candidate_fingerprint, fingerprint(&candidate()));
}

#[test]
fn direct_equity_pe_and_fcf_are_not_silently_enterprise_value_bridged() {
    for (model, values, multiples, expected, first_sensitivity, version) in [
        (
            ValuationModel::PriceEarnings,
            ["4", "5", "6"],
            ["10", "12", "14"],
            ["40", "60", "84"],
            ["40", "48", "56"],
            PE_FORWARD_VERSION,
        ),
        (
            ValuationModel::EquityFreeCashFlowMultiple,
            ["3", "4", "5"],
            ["8", "10", "12"],
            ["24", "40", "60"],
            ["24", "30", "36"],
            EQUITY_FCF_FORWARD_VERSION,
        ),
    ] {
        let mut c = candidate();
        c.model = model;
        c.monetary_unit = None;
        c.share_unit = None;
        c.excess_cash = None;
        c.interest_bearing_debt = None;
        c.basic_shares = None;
        c.incremental_dilution = None;
        c.per_share_scenarios = Some(std::array::from_fn(|index| PerShareScenario {
            value: Some(d(values[index])),
            multiple: Some(d(multiples[index])),
        }));
        let result = calculate(&c, &research(), &book()).unwrap();
        assert_eq!(result.formula_version, version);
        let CalculationStatus::Computed(v) = result.status else {
            panic!("{model:?} must compute")
        };
        assert_eq!(v.model, model);
        assert_eq!(v.diluted_shares, None);
        assert_eq!(v.net_cash, None);
        assert_eq!(v.scenarios, expected.map(d));
        assert_eq!(v.sensitivity[0], first_sensitivity.map(d));
        let mut bridged = c.clone();
        bridged.excess_cash = Some(d("1"));
        assert!(matches!(
            calculate(&bridged, &research(), &book()).unwrap().status,
            CalculationStatus::Unknown(_)
        ));
        let mut financial = c.clone();
        financial.applicability = Applicability::FinancialBusiness;
        assert!(matches!(
            calculate(&financial, &research(), &book()).unwrap().status,
            CalculationStatus::Computed(_)
        ));
    }
    let mut dcf = candidate();
    dcf.model = ValuationModel::FcffDcf;
    dcf.scenarios = std::array::from_fn(|_| Scenario {
        fcff: None,
        multiple: None,
    });
    dcf.dcf = Some(DcfInputs {
        discount_rate: Some(d("0.10")),
        scenarios: [
            DcfScenario {
                annual_fcff: vec![d("100")],
                terminal_growth: Some(d("0.02")),
            },
            DcfScenario {
                annual_fcff: vec![d("100")],
                terminal_growth: Some(d("0.03")),
            },
            DcfScenario {
                annual_fcff: vec![d("100")],
                terminal_growth: Some(d("0.04")),
            },
        ],
    });
    let result = calculate(&dcf, &research(), &book()).unwrap();
    assert_eq!(result.formula_version, FCFF_DCF_VERSION);
    let CalculationStatus::Computed(v) = result.status else {
        panic!("DCF must compute")
    };
    assert_eq!(v.model, ValuationModel::FcffDcf);
    // Fixture bridge: EV + (50 - 20) net cash, then divide by (10 + 2) diluted shares.
    assert_eq!(
        v.scenarios,
        [d("106.666667"), d("121.547619"), d("141.388889")]
    );
    assert_eq!(
        v.sensitivity[1],
        [d("141.388889"), d("121.547619"), d("106.666667")]
    );
    let mut invalid_growth = dcf.clone();
    invalid_growth.dcf.as_mut().unwrap().scenarios[1].terminal_growth = Some(d("0.10"));
    assert!(matches!(
        calculate(&invalid_growth, &research(), &book())
            .unwrap()
            .status,
        CalculationStatus::Unknown(_)
    ));
    let mut missing_inputs = dcf.clone();
    missing_inputs.dcf = None;
    assert!(matches!(
        calculate(&missing_inputs, &research(), &book())
            .unwrap()
            .status,
        CalculationStatus::Unknown(_)
    ));
    let mut overflow = dcf.clone();
    overflow.dcf.as_mut().unwrap().scenarios[1].annual_fcff[0] =
        d("79228162514264337593543950335");
    assert!(matches!(
        calculate(&overflow, &research(), &book()).unwrap().status,
        CalculationStatus::Unknown(_)
    ));
}

#[test]
fn legacy_fcff_candidates_decode_without_rewriting_their_model() {
    let mut legacy = serde_json::to_value(candidate()).unwrap();
    let fields = legacy.as_object_mut().unwrap();
    fields.remove("model");
    fields.remove("per_share_scenarios");
    fields.remove("dcf");
    let decoded: ValuationCandidate = serde_json::from_value(legacy).unwrap();
    assert_eq!(decoded.model, ValuationModel::FcffForwardMultiple);
    assert_eq!(decoded.per_share_scenarios, None);
    assert_eq!(decoded.dcf, None);
    assert_eq!(
        calculate(&decoded, &research(), &book())
            .unwrap()
            .formula_version,
        VALUATION_VERSION
    );
}
