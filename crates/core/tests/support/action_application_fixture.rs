#![allow(dead_code)]
#[path = "portfolio_projection_fixture.rs"]
mod portfolio;
use nanfeng_core::{
    action_application::*,
    corporate_action_apply_authorizations::*,
    corporate_action_reviews::*,
    corporate_actions::*,
    events::AccountContext,
    portfolio_projection::ProjectionActor,
    research::fingerprint,
    trade_executions::{TradeExecution, TradeSide},
};
pub use portfolio::{DAY, id};
pub fn book() -> nanfeng_core::securities::IdentitySnapshot {
    let mut b = portfolio::book();
    b.catalog.id = id(19000);
    b.catalog.label = "synthetic independent action identity".into();
    for e in &mut b.evidence {
        e.catalog = id(19000);
        e.id = id(19004);
        e.source = "synthetic-action-identity".into();
    }
    for i in &mut b.instruments {
        i.catalog = id(19000);
        i.id = id(19002);
        i.evidence = id(19004);
    }
    for l in &mut b.listing_versions {
        l.catalog = id(19000);
        l.id = id(19003);
        l.instrument = id(19002);
        l.evidence = id(19004);
    }
    let parent_instrument = b.instruments[0].clone();
    let parent_listing = b.listing_versions[0].clone();
    for (instrument_id, listing_id, name) in [
        (19997, 19996, "synthetic merger successor"),
        (19998, 19995, "synthetic spin-off successor"),
        (19999, 19994, "synthetic second spin-off successor"),
        (20000, 19993, "synthetic cross-currency successor"),
        (20001, 19992, "synthetic second cross-currency successor"),
        (20002, 19991, "synthetic HKD cross-currency successor"),
    ] {
        let mut instrument = parent_instrument.clone();
        instrument.id = id(instrument_id);
        instrument.name = name.into();
        b.instruments.push(instrument);
        let mut listing = parent_listing.clone();
        listing.id = id(listing_id);
        listing.instrument = id(instrument_id);
        if listing_id == 19993 || listing_id == 19992 { listing.currency = "EUR".into(); }
        if listing_id == 19991 { listing.currency = "HKD".into(); }
        for period in &mut listing.periods {
            period.symbol = format!("NF{instrument_id}");
        }
        b.listing_versions.push(listing);
    }
    b
}
pub fn human() -> ProjectionActor {
    ProjectionActor::Human { user_id: id(15000) }
}
pub fn request() -> ActionRequest {
    ActionRequest {
        scope: ActionScope {
            context: AccountContext {
                owner: id(15000),
                account: id(19001),
                currency: "USD".into(),
            },
            catalog: id(19000),
            instrument: id(19002),
            listing: id(19003),
            listing_revision: 1,
            unit: "listing_unit".into(),
            history: Some(ActionHistory {
                flat_at_ms: DAY,
                actions_through_ms: DAY + 1000,
                recorded_ms: DAY + 200,
                evidence: "synthetic complete action and trade history from flat".into(),
            }),
        },
        business_ms: DAY + 250,
        known_ms: DAY + 500,
    }
}
pub fn trade(n: u32, side: TradeSide, q: &str, p: &str, at: i64) -> TradeExecution {
    let mut t = portfolio::trade(n, side, q, p, at);
    t.account = id(19001);
    t.catalog = id(19000);
    t.instrument = id(19002);
    t.listing = id(19003);
    t.id = id(19010 + n);
    t.source = "synthetic-action-cost".into();
    t
}
pub fn observation(n: u32, kind: CorporateActionKind, at: i64) -> CorporateActionObservation {
    CorporateActionObservation {
        id: id(19100 + n),
        catalog: id(19000),
        instrument: id(19002),
        listing: id(19003),
        listing_revision: 1,
        kind,
        terms: CorporateActionTerms {
            ratio_numerator: Some("2".parse().unwrap()),
            ratio_denominator: Some("1".parse().unwrap()),
            cash_per_unit: None,
            cash_in_lieu_per_fractional_successor_unit: None,
            successor_instrument: None,
            successors: vec![],
        },
        state: CorporateActionState::Pending,
        effective_ms: at,
        recorded_ms: at + 10,
        source: "synthetic-action".into(),
        semantic_version: "v1".into(),
        raw: b"local confirmed synthetic action".to_vec(),
    }
}
pub fn inputs() -> ActionInputs {
    let b = book();
    let mut buy = trade(1, TradeSide::Buy, "100", "100", DAY + 10);
    buy.fee = "10".parse().unwrap();
    let mut sell = trade(2, TradeSide::Sell, "40", "60", DAY + 100);
    sell.fee = "2".parse().unwrap();
    sell.tax = "1".parse().unwrap();
    ActionInputs {
        instrument: b.instruments[0].clone(),
        listing: b.listing_versions[0].clone(),
        trades: vec![buy, sell],
        observations: vec![observation(1, CorporateActionKind::Split, DAY + 50)],
        records: vec![],
    }
}
pub fn details(at: i64) -> ActionDetails {
    ActionDetails {
        confirmed: true,
        currency: "USD".into(),
        unit: "listing_unit".into(),
        entitlement_ms: at,
        payable_ms: None,
        exercise_deadline_ms: None,
        successor_cost_numerator: None,
        successor_cost_denominator: None,
        successor_listing: None,
        successor_listing_revision: None,
        successor_allocations: vec![],
        successor_fx: None,
        successor_allocation_fx: vec![],
        withholding_tax: None,
        withholding_tax_jurisdiction: None,
        evidence: "synthetic whole settled listing units and exact entitlement boundary".into(),
    }
}
pub fn command(c: &ActionCandidate, n: u32) -> ApplyAction {
    let (action_id, position_id, source) = match &c.proposal {
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            action_id,
            position_id,
            source_fingerprint,
            ..
        } => (
            action_id.clone(),
            position_id.clone(),
            source_fingerprint.clone(),
        ),
        _ => panic!("ready proposal required"),
    };
    let review = CorporateActionReview {
        id: id(19200 + n),
        action_id: action_id.clone(),
        position_id: position_id.clone(),
        proposal_input_fingerprint: source.clone(),
        proposal_output_fingerprint: proposal_output_fingerprint(&c.proposal),
        decision: ReviewDecision::Approve,
        reviewer: id(15000),
        reason: "human reviewed exact synthetic candidate".into(),
        recorded_ms: c.request.known_ms + 1,
        supersedes: None,
    };
    let authorization = CorporateActionApplyAuthorization {
        id: id(19300 + n),
        review_id: review.id.clone(),
        action_id: action_id.clone(),
        position_id,
        proposal_input_fingerprint: source,
        proposal_output_fingerprint: review.proposal_output_fingerprint.clone(),
        operator: id(15000),
        reason: "explicit single use projection application".into(),
        recorded_ms: c.request.known_ms + 2,
    };
    ApplyAction {
        id: id(19400 + n),
        request: c.request.clone(),
        action_id,
        details: c.details.clone(),
        expected_fingerprint: fingerprint(c),
        review,
        authorization,
        recorded_ms: c.request.known_ms + 3,
    }
}
pub fn applied() -> (ActionInputs, ActionRequest) {
    let mut i = inputs();
    let q = request();
    let c = preview(&q, &i, &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .unwrap();
    i.records
        .push(apply(&i, &command(&c, 1), &human()).unwrap());
    let mut later = q;
    later.known_ms = DAY + 600;
    (i, later)
}
