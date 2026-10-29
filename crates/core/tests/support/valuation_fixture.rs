#![allow(dead_code)]
#[path = "research_fixture.rs"]
pub mod research_fixture;
use nanfeng_core::{
    decimal::DecimalValue,
    research::{ResearchFact, fingerprint},
    valuation::*,
};
pub use research_fixture::{book, human, id, scope};
pub fn d(s: &str) -> DecimalValue {
    s.parse().unwrap()
}
pub fn research() -> Vec<ResearchFact> {
    let mut facts = research_fixture::facts();
    let p = nanfeng_core::research::prepare_publication(
        &facts,
        &research_fixture::publish_command(&facts),
        &human(),
        &book(),
    )
    .unwrap();
    facts.push(ResearchFact::Publication(p));
    facts
}
pub fn candidate() -> ValuationCandidate {
    let ResearchFact::Publication(p) = research().pop().unwrap() else {
        panic!()
    };
    ValuationCandidate {
        id: id(8001),
        scope: scope(),
        valuation_id: id(8002),
        base_publication: None,
        thesis: VersionAnchor {
            id: p.id.clone(),
            fingerprint: fingerprint(&p),
        },
        financial_evidence: vec![research_fixture::anchor(&research_fixture::evidence(20))],
        applicability: Applicability::NormalizedPositiveNonFinancial,
        applicability_reason: "合成非金融企业，使用下一年度正常化无杠杆 FCFF，非 FCFE".into(),
        model: ValuationModel::FcffForwardMultiple,
        currency: Some("USD".into()),
        monetary_unit: Some(Unit::Units),
        share_unit: Some(Unit::Units),
        as_of_ms: 60,
        forecast_start_ms: 60,
        forecast_end_ms: 31_536_000_060,
        created_ms: 60,
        valid_until_ms: 100,
        scenarios: [
            Scenario {
                fcff: Some(d("80")),
                multiple: Some(d("8")),
            },
            Scenario {
                fcff: Some(d("100")),
                multiple: Some(d("10")),
            },
            Scenario {
                fcff: Some(d("120")),
                multiple: Some(d("12")),
            },
        ],
        per_share_scenarios: None,
        dcf: None,
        excess_cash: Some(d("50")),
        interest_bearing_debt: Some(d("20")),
        basic_shares: Some(d("10")),
        incremental_dilution: Some(d("2")),
        ideal_margin: Some(d("0.2")),
        attractive_margin: Some(d("0.4")),
        assumptions: vec!["倍数为下一年度企业自由现金流 EV/FCFF，无额外折现".into()],
        risks: vec!["现金流不可持续风险".into()],
        author: human(),
        reason: "合成基准估值".into(),
    }
}
pub fn command(history: &[ValuationFact]) -> PublishValuation {
    PublishValuation {
        id: id(8010),
        candidate_id: id(8001),
        expected_calculation_fingerprint: fingerprint(
            &calculate(&candidate(), &research(), &book()).unwrap(),
        ),
        expected_review_fingerprint: review_fingerprint(history, &research(), &id(8001)),
        confirmed_ms: 70,
        reason: "人工审阅合成假设".into(),
    }
}
pub fn publication() -> ValuationPublication {
    let history = vec![ValuationFact::Candidate(candidate())];
    prepare_publication(&history, &research(), &book(), &command(&history), &human()).unwrap()
}
pub fn observation() -> OpportunityObservation {
    let p = publication();
    OpportunityObservation {
        id: id(8020),
        scope: scope(),
        valuation: VersionAnchor {
            id: p.id.clone(),
            fingerprint: fingerprint(&p),
        },
        recorded_ms: 80,
        observed_ms: 80,
        valid_until_ms: 100,
        price: Some(d("40")),
        currency: Some("USD".into()),
        price_evidence: Some(research_fixture::anchor(&research_fixture::evidence(20))),
        thesis_health: ThesisHealth::Valid,
        evidence_quality: EvidenceQuality::Complete,
        latest_financials_processed: Some(true),
        cooldown_elapsed: Some(true),
        order_budget: Some(d("100")),
        investable_cash: Some(d("300")),
        minimum_cash_reserve: Some(d("50")),
        liquidity_capacity: Some(d("200")),
        portfolio_value: Some(d("1000")),
        position_value: Some(d("50")),
        concentration_value: Some(d("100")),
        position_limit: Some(d("0.2")),
        concentration_limit: Some(d("0.3")),
        portfolio_source: None,
        assessment_reason:
            "合成资料人工核对，集中度口径为包含本证券的行业总暴露，金额均为 USD 原单位".into(),
        recorded_by: scope().owner,
    }
}
pub fn history() -> Vec<ValuationFact> {
    vec![
        ValuationFact::Candidate(candidate()),
        ValuationFact::Publication(publication()),
        ValuationFact::Observation(observation()),
    ]
}
pub fn request() -> OpportunityRequest {
    OpportunityRequest {
        scope: scope(),
        observation_id: id(8020),
        as_of_ms: 90,
    }
}
