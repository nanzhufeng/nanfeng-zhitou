#[path = "support/action_application_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{
    action_application::*,
    corporate_actions::*,
    corporate_action_proposals::CorporateActionProposal,
    portfolio_projection::{CostStatus, ProjectionActor},
    securities::InstrumentKind,
    trade_executions::TradeSide,
    research::fingerprint,
};
#[test]
fn split_then_partial_sale_preserves_cost_and_original_trades() {
    let raw = inputs();
    assert_eq!(
        replay(&request(), &raw).unwrap().status,
        CostStatus::Blocked
    );
    let (i, q) = applied();
    let r = replay(&q, &i).unwrap();
    assert_eq!(r.status, CostStatus::Ready, "{:?}", r.issue);
    let p = r.position.unwrap();
    assert_eq!(
        (
            p.settled_quantity.to_string(),
            p.book_cost.to_string(),
            p.realized_pnl.to_string()
        ),
        ("160".into(), "8008".into(), "395".into())
    );
    assert_eq!(p.average_cost.unwrap().to_string(), "50.05");
    assert_eq!(i.trades, raw.trades);
    assert!(!r.writes_trades_or_cash);
}

#[test]
fn reverse_split_keeps_total_cost_and_full_liquidation_has_no_residual() {
    let mut i = inputs();
    let q = request();
    i.trades = vec![
        trade(1, TradeSide::Buy, "300", "10", DAY + 10),
        trade(2, TradeSide::Sell, "100", "40", DAY + 100),
    ];
    i.observations[0].kind = CorporateActionKind::ReverseSplit;
    i.observations[0].terms.ratio_numerator = Some("1".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("3".parse().unwrap());
    let c = preview(&q, &i, &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .unwrap();
    assert!(
        matches!(&c.proposal,nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal{settled_quantity_after,book_cost_after,..} if settled_quantity_after.to_string()=="100" && book_cost_after.to_string()=="3000")
    );
    i.records
        .push(apply(&i, &command(&c, 1), &human()).unwrap());
    let mut q = q;
    q.known_ms = DAY + 600;
    let p = replay(&q, &i).unwrap().position.unwrap();
    assert_eq!(
        (
            p.settled_quantity.to_string(),
            p.book_cost.to_string(),
            p.realized_pnl.to_string()
        ),
        ("0".into(), "0".into(), "1000".into())
    );
}

#[test]
fn dividend_is_net_entitlement_without_cost_reduction_or_cash_booking() {
    let (mut i, mut q) = applied();
    let mut a = observation(2, CorporateActionKind::CashDividend, DAY + 150);
    a.terms.ratio_numerator = None;
    a.terms.ratio_denominator = None;
    a.terms.cash_per_unit = Some("1".parse().unwrap());
    i.observations.push(a);
    let mut d = details(DAY + 150);
    d.payable_ms = Some(DAY + 300);
    d.withholding_tax = Some("16".parse().unwrap());
    for missing in ["date", "tax", "currency"] {
        let mut invalid = d.clone();
        match missing {
            "date" => invalid.payable_ms = None,
            "tax" => invalid.withholding_tax = None,
            _ => invalid.currency = "EUR".into(),
        };
        assert!(preview(&q, &i, &id(19102), &invalid).unwrap().1.is_none());
    }
    let c = preview(&q, &i, &id(19102), &d).unwrap().1.unwrap();
    i.records
        .push(apply(&i, &command(&c, 2), &human()).unwrap());
    q.known_ms = DAY + 700;
    let r = replay(&q, &i).unwrap();
    assert_eq!(r.position.unwrap().book_cost.to_string(), "8008");
    let div = &r.dividends[0];
    assert_eq!(
        (
            div.gross.to_string(),
            div.tax.to_string(),
            div.net.to_string()
        ),
        ("160".into(), "16".into(), "144".into())
    );
    assert!(!div.cash_booked && !div.due);
    q.business_ms = DAY + 400;
    assert!(replay(&q, &i).unwrap().dividends[0].due);
}

#[test]
fn stock_dividend_uses_an_exact_total_ratio_without_fabricating_cash_or_trades() {
    let mut i = inputs();
    i.observations[0].kind = CorporateActionKind::StockDividend;
    i.observations[0].terms.ratio_numerator = Some("11".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("10".parse().unwrap());
    let q = request();

    let mut non_increasing = i.clone();
    non_increasing.observations[0].terms.ratio_numerator = Some("1".parse().unwrap());
    non_increasing.observations[0].terms.ratio_denominator = Some("1".parse().unwrap());
    let (blocked, candidate) =
        preview(&q, &non_increasing, &id(19101), &details(DAY + 50)).unwrap();
    assert!(candidate.is_none());
    assert_eq!(blocked.issue.as_deref(), Some("ratio_direction_invalid"));

    let candidate = preview(&q, &i, &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .expect("an exact stock dividend should be reviewable");
    assert!(
        matches!(&candidate.proposal,nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal{kind:CorporateActionKind::StockDividend,settled_quantity_after,book_cost_after,cash_entitlement:None,..} if settled_quantity_after.to_string()=="110" && book_cost_after.to_string()=="10010")
    );
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());

    let mut later = q;
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    let position = report.position.unwrap();
    assert_eq!(
        (
            position.settled_quantity.to_string(),
            position.book_cost.to_string(),
            position.realized_pnl.to_string(),
            position.average_cost.unwrap().to_string()
        ),
        ("70".into(), "6370".into(), "-1243".into(), "91".into())
    );
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn adr_ratio_change_replays_exact_units_and_cost_without_a_synthetic_trade() {
    let mut i = inputs();
    i.instrument.kind = InstrumentKind::DepositaryReceipt;
    i.observations[0].kind = CorporateActionKind::AdrRatio;
    i.observations[0].terms.ratio_numerator = Some("1".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    let q = request();

    let mut unchanged = i.clone();
    unchanged.observations[0].terms.ratio_numerator = Some("1".parse().unwrap());
    unchanged.observations[0].terms.ratio_denominator = Some("1".parse().unwrap());
    let (blocked, candidate) = preview(&q, &unchanged, &id(19101), &details(DAY + 50)).unwrap();
    assert!(candidate.is_none());
    assert_eq!(blocked.issue.as_deref(), Some("ratio_no_change"));

    let candidate = preview(&q, &i, &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .expect("an exact ADR ratio change should be reviewable");
    assert!(
        matches!(&candidate.proposal,nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal{kind:CorporateActionKind::AdrRatio,settled_quantity_after,book_cost_after,cash_entitlement:None,..} if settled_quantity_after.to_string()=="50" && book_cost_after.to_string()=="10010")
    );
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());

    let mut later = q;
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    let position = report.position.unwrap();
    assert_eq!(
        (
            position.settled_quantity.to_string(),
            position.book_cost.to_string(),
            position.realized_pnl.to_string(),
            position.average_cost.unwrap().to_string()
        ),
        ("10".into(), "2002".into(), "-5611".into(), "200.2".into())
    );
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn fund_split_replays_etf_units_and_cost_without_a_synthetic_trade_or_cash() {
    let mut i = inputs();
    i.instrument.kind = InstrumentKind::Etf;
    i.observations[0].kind = CorporateActionKind::FundSplit;
    i.observations[0].terms.ratio_numerator = Some("2".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("1".parse().unwrap());
    assert!(i.observations[0].validate().is_ok());

    let mut non_etf = i.clone();
    non_etf.instrument.kind = InstrumentKind::Stock;
    let (blocked, candidate) = preview(&request(), &non_etf, &id(19101), &details(DAY + 50))
        .unwrap();
    assert!(candidate.is_none());
    assert_eq!(blocked.issue.as_deref(), Some("fund_action_requires_etf"));

    let candidate = preview(&request(), &i, &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .expect("an exact fund split should be reviewable");
    assert!(matches!(
        &candidate.proposal,
        CorporateActionProposal::Proposal {
            kind: CorporateActionKind::FundSplit,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: None,
            ..
        } if settled_quantity_after.to_string() == "200" && book_cost_after.to_string() == "10010"
    ));
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());

    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    let position = report.position.expect("fund split should replay a position");
    assert_eq!(position.settled_quantity.to_string(), "160");
    assert_eq!(position.book_cost.to_string(), "8008");
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn fund_distribution_creates_only_an_etf_net_cash_entitlement() {
    let mut i = inputs();
    i.instrument.kind = InstrumentKind::Etf;
    i.observations[0].kind = CorporateActionKind::FundDistribution;
    i.observations[0].terms.ratio_numerator = None;
    i.observations[0].terms.ratio_denominator = None;
    i.observations[0].terms.cash_per_unit = Some("1".parse().unwrap());
    assert!(i.observations[0].validate().is_ok());

    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.withholding_tax = Some("10".parse().unwrap());
    let mut non_etf = i.clone();
    non_etf.instrument.kind = InstrumentKind::Stock;
    let (blocked, candidate) = preview(&request(), &non_etf, &id(19101), &details).unwrap();
    assert!(candidate.is_none());
    assert_eq!(blocked.issue.as_deref(), Some("fund_action_requires_etf"));

    let candidate = preview(&request(), &i, &id(19101), &details)
        .unwrap()
        .1
        .expect("an exact fund distribution should be reviewable");
    assert!(matches!(
        &candidate.proposal,
        CorporateActionProposal::Proposal {
            kind: CorporateActionKind::FundDistribution,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: Some(net),
            ..
        } if settled_quantity_after.to_string() == "100"
            && book_cost_after.to_string() == "10010"
            && net.to_string() == "90"
    ));
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());

    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    let position = report.position.expect("fund distribution should replay a position");
    assert_eq!(position.settled_quantity.to_string(), "60");
    assert_eq!(position.book_cost.to_string(), "6006");
    assert_eq!(report.dividends.len(), 1);
    let entitlement = &report.dividends[0];
    assert_eq!(
        (
            entitlement.gross.to_string(),
            entitlement.tax.to_string(),
            entitlement.net.to_string(),
            entitlement.due,
            entitlement.cash_booked,
        ),
        ("100".into(), "10".into(), "90".into(), true, false)
    );
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn unsupported_action_matrix_never_produces_permission_candidate() {
    for kind in [
        CorporateActionKind::SymbolExchangeChange,
    ] {
        let mut i = inputs();
        let a = &mut i.observations[0];
        a.kind = kind;
        match kind {
            CorporateActionKind::SymbolExchangeChange => {
                a.terms.successor_instrument = Some(id(19999));
                a.terms.ratio_numerator = None;
                a.terms.ratio_denominator = None;
            }
            _ => {}
        }
        assert!(a.validate().is_ok());
        let (r, c) = preview(&request(), &i, &id(19101), &details(DAY + 50)).unwrap();
        assert!(c.is_none(), "{kind:?}");
        assert_eq!(r.issue.as_deref(), Some("unsupported_action_kind"));
    }
}

#[test]
fn rights_issue_freezes_entitlement_without_booking_parent_position_or_cash() {
    let mut i = inputs();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19999));
    assert!(action.validate().is_ok());

    let mut confirmed = details(DAY + 50);
    confirmed.exercise_deadline_ms = Some(DAY + 90);
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let (before, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    assert_eq!(before.status, CostStatus::Ready);
    let candidate = candidate.expect("confirmed exact rights terms should be reviewable");
    assert!(matches!(
        &candidate.proposal,
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            kind: CorporateActionKind::Rights,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: None,
            rights_entitlement: Some(rights),
            ..
        } if settled_quantity_after.to_string() == "100"
            && book_cost_after.to_string() == "10010"
            && rights.deliverable_instrument == id(19999)
            && rights.deliverable_listing.as_deref() == Some(id(19996).as_str())
            && rights.deliverable_listing_revision == Some(1)
            && rights.quantity.to_string() == "20"
            && rights.subscription_price_per_unit.to_string() == "2.5"
            && rights.maximum_subscription_cash.to_string() == "50"
            && rights.exercise_deadline_ms == DAY + 90
    ));

    let original_trades = i.trades.clone();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    assert_eq!(report.status, CostStatus::Ready, "{:?}", report.issue);
    assert_eq!(report.rights_entitlements.len(), 1);
    let rights = &report.rights_entitlements[0];
    assert_eq!(rights.application_id, id(19401));
    assert_eq!(rights.deliverable_instrument, id(19999));
    assert_eq!(rights.deliverable_listing.as_deref(), Some(id(19996).as_str()));
    assert_eq!(rights.deliverable_listing_revision, Some(1));
    assert_eq!(rights.quantity.to_string(), "20");
    assert_eq!(rights.maximum_subscription_cash.to_string(), "50");
    assert!(!rights.exercise_booked);
    assert!(!rights.cash_booked);
    let position = report.position.expect("parent position remains replayable");
    assert_eq!(position.settled_quantity.to_string(), "60");
    assert_eq!(position.book_cost.to_string(), "6006");
    assert_eq!(i.trades, original_trades);
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn rights_issue_missing_identity_deadline_or_exact_units_never_becomes_a_candidate() {
    let rights_inputs = || {
        let mut i = inputs();
        let action = &mut i.observations[0];
        action.kind = CorporateActionKind::Rights;
        action.terms.ratio_numerator = Some("1".parse().unwrap());
        action.terms.ratio_denominator = Some("5".parse().unwrap());
        action.terms.cash_per_unit = Some("2.5".parse().unwrap());
        action.terms.successor_instrument = Some(id(19999));
        i
    };

    let i = rights_inputs();
    let (report, candidate) = preview(&request(), &i, &id(19101), &details(DAY + 50)).unwrap();
    assert!(candidate.is_none());
    assert_eq!(
        report.issue.as_deref(),
        Some("rights_exercise_deadline_missing")
    );

    let mut i = rights_inputs();
    i.observations[0].terms.successor_instrument = None;
    let mut confirmed = details(DAY + 50);
    confirmed.exercise_deadline_ms = Some(DAY + 90);
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let (report, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    assert!(candidate.is_none());
    assert_eq!(
        report.issue.as_deref(),
        Some("action_identity_date_or_duplicate_invalid")
    );

    let mut i = rights_inputs();
    i.observations[0].terms.ratio_denominator = Some("3".parse().unwrap());
    let (report, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    assert!(candidate.is_none());
    assert_eq!(report.issue.as_deref(), Some("rights_ratio_not_exact"));

    let i = rights_inputs();
    let mut mixed = confirmed;
    mixed.payable_ms = Some(DAY + 80);
    let (report, candidate) = preview(&request(), &i, &id(19101), &mixed).unwrap();
    assert!(candidate.is_none());
    assert_eq!(
        report.issue.as_deref(),
        Some("rights_dividend_terms_unsupported")
    );
}

#[test]
fn rights_abandonment_is_human_reversible_before_expiry_and_never_books_cash_or_securities() {
    let mut i = inputs();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19999));
    let mut confirmed = details(DAY + 50);
    confirmed.exercise_deadline_ms = Some(DAY + 90);
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.unwrap();
    i.records.push(apply(&i, &command(&candidate, 1), &human()).unwrap());

    let mut before_expiry = request();
    before_expiry.business_ms = DAY + 80;
    before_expiry.known_ms = DAY + 550;
    let pending = replay(&before_expiry, &i).unwrap();
    let rights = pending.rights_entitlements[0].clone();
    assert!(!rights.abandoned);
    assert!(!rights.expired);
    let abandonment = AbandonRightsEntitlement {
        id: id(19660), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&rights),
        recorded_ms: DAY + 560, evidence: "synthetic holder explicitly declines rights".into(),
    };
    let abandonment_record = abandon_rights_entitlement(&i, &abandonment, &human()).unwrap();
    i.records.push(abandonment_record.clone());
    before_expiry.known_ms = DAY + 570;
    let abandoned = replay(&before_expiry, &i).unwrap();
    assert!(abandoned.rights_entitlements[0].abandoned);
    assert!(!abandoned.rights_entitlements[0].expired);
    assert!(!abandoned.rights_entitlements[0].exercise_booked);
    assert!(!abandoned.rights_entitlements[0].cash_booked);
    assert!(!abandoned.writes_trades_or_cash);

    let revoke = RevokeRightsEntitlementAbandonment {
        id: id(19661), request: before_expiry.clone(), target: abandonment_record.id,
        recorded_ms: DAY + 580, reason: "synthetic holder corrected the decline".into(),
    };
    i.records.push(revoke_rights_entitlement_abandonment(&i, &revoke, &human()).unwrap());
    before_expiry.known_ms = DAY + 590;
    assert!(!replay(&before_expiry, &i).unwrap().rights_entitlements[0].abandoned);

    let mut after_expiry = before_expiry;
    after_expiry.business_ms = DAY + 91;
    after_expiry.known_ms = DAY + 600;
    let expired = replay(&after_expiry, &i).unwrap();
    assert!(expired.rights_entitlements[0].expired);
    assert!(!expired.rights_entitlements[0].abandoned);
    assert!(abandon_rights_entitlement(&i, &AbandonRightsEntitlement {
        id: id(19662), request: after_expiry, application_id: rights.application_id,
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&expired.rights_entitlements[0]),
        recorded_ms: DAY + 601, evidence: "late synthetic decline must fail".into(),
    }, &human()).is_err());
}

#[test]
fn rights_sale_is_human_reversible_and_excludes_exercise_or_abandonment() {
    let mut i = inputs();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19999));
    let mut confirmed = details(DAY + 50);
    confirmed.exercise_deadline_ms = Some(DAY + 90);
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let candidate = preview(&request(), &i, &id(19101), &confirmed).unwrap().1.unwrap();
    i.records.push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut before_expiry = request();
    before_expiry.business_ms = DAY + 80;
    before_expiry.known_ms = DAY + 550;
    let rights = replay(&before_expiry, &i).unwrap().rights_entitlements[0].clone();
    let sale = SellRightsEntitlement {
        id: id(19663), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&rights), quantity: Some("10".parse().unwrap()), cash_root: id(19664),
        recorded_ms: DAY + 560, evidence: "synthetic existing positive cash root confirms rights sale".into(),
    };
    assert!(sell_rights_entitlement(&i, &sale, &ProjectionActor::Automated).is_err());
    let sale_record = sell_rights_entitlement(&i, &sale, &human()).unwrap();
    i.records.push(sale_record.clone());
    before_expiry.known_ms = DAY + 570;
    let sold = replay(&before_expiry, &i).unwrap();
    let sold_rights = &sold.rights_entitlements[0];
    assert!(!sold_rights.sold);
    assert_eq!((sold_rights.sold_quantity.as_ref().unwrap().to_string(), sold_rights.quantity.to_string(), sold_rights.maximum_subscription_cash.to_string()), ("10".into(), "10".into(), "25".into()));
    assert_eq!((sold.successor_positions[0].quantity.to_string(), sold.successor_positions[0].book_cost.to_string()), ("10".into(), "25".into()));
    assert!(!sold_rights.abandoned && !sold_rights.exercise_booked && !sold_rights.cash_booked);
    assert!(!sold.writes_trades_or_cash);
    let abandonment = AbandonRightsEntitlement {
        id: id(19669), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(sold_rights), recorded_ms: DAY + 571,
        evidence: "remaining rights may be abandoned after a partial sale".into(),
    };
    let abandonment_record = abandon_rights_entitlement(&i, &abandonment, &human()).unwrap();
    i.records.push(abandonment_record.clone());
    before_expiry.known_ms = DAY + 572;
    assert!(revoke_rights_entitlement_sale(&i, &RevokeRightsEntitlementSale {
        id: id(19670), request: before_expiry.clone(), target: sale_record.id.clone(),
        recorded_ms: DAY + 573, reason: "cannot restore sold rights after abandoning the remainder".into(),
    }, &human()).is_err());
    i.records.push(revoke_rights_entitlement_abandonment(&i, &RevokeRightsEntitlementAbandonment {
        id: id(19671), request: before_expiry.clone(), target: abandonment_record.id,
        recorded_ms: DAY + 574, reason: "synthetic abandonment correction before sale correction".into(),
    }, &human()).unwrap());
    before_expiry.known_ms = DAY + 575;
    assert!(!replay(&before_expiry, &i).unwrap().rights_entitlements[0].abandoned);
    let exercise = ExerciseRightsEntitlement {
        id: id(19665), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(sold_rights), recorded_ms: DAY + 576,
        evidence: "remaining rights may be exercised after a partial sale".into(),
    };
    let exercise_record = exercise_rights_entitlement(&i, &exercise, &human()).unwrap();
    i.records.push(exercise_record);
    before_expiry.known_ms = DAY + 577;
    let exercised = replay(&before_expiry, &i).unwrap();
    assert!(exercised.rights_entitlements[0].exercise_booked);
    assert_eq!(exercised.rights_entitlements[0].quantity.to_string(), "10");
    assert!(revoke_rights_entitlement_sale(&i, &RevokeRightsEntitlementSale {
        id: id(19668), request: before_expiry.clone(), target: sale_record.id.clone(),
        recorded_ms: DAY + 578, reason: "cannot restore sold rights after exercising the remainder".into(),
    }, &human()).is_err());
    let revoke_exercise = RevokeRightsEntitlementExercise {
        id: id(19667), request: before_expiry.clone(), target: id(19665),
        recorded_ms: DAY + 579, reason: "synthetic exercise correction before sale correction".into(),
    };
    i.records.push(revoke_rights_entitlement_exercise(&i, &revoke_exercise, &human()).unwrap());
    before_expiry.known_ms = DAY + 580;
    assert!(!replay(&before_expiry, &i).unwrap().rights_entitlements[0].exercise_booked);
    let revoke = RevokeRightsEntitlementSale {
        id: id(19666), request: before_expiry.clone(), target: sale_record.id,
        recorded_ms: DAY + 581, reason: "synthetic sale correction".into(),
    };
    i.records.push(revoke_rights_entitlement_sale(&i, &revoke, &human()).unwrap());
    before_expiry.known_ms = DAY + 590;
    assert!(!replay(&before_expiry, &i).unwrap().rights_entitlements[0].sold);
}

#[test]
fn rights_exercise_confirmation_is_human_reversible_before_expiry_and_never_books_cash_or_securities() {
    let mut i = inputs();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19999));
    let mut confirmed = details(DAY + 50);
    confirmed.exercise_deadline_ms = Some(DAY + 90);
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.unwrap();
    i.records.push(apply(&i, &command(&candidate, 1), &human()).unwrap());

    let mut before_expiry = request();
    before_expiry.business_ms = DAY + 80;
    before_expiry.known_ms = DAY + 550;
    let rights = replay(&before_expiry, &i).unwrap().rights_entitlements[0].clone();
    let exercise = ExerciseRightsEntitlement {
        id: id(19670), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&rights),
        recorded_ms: DAY + 560,
        evidence: "synthetic holder confirms full rights exercise".into(),
    };
    assert!(exercise_rights_entitlement(&i, &exercise, &ProjectionActor::Automated).is_err());
    let exercise_record = exercise_rights_entitlement(&i, &exercise, &human()).unwrap();
    i.records.push(exercise_record.clone());
    before_expiry.known_ms = DAY + 570;
    let pending = replay(&before_expiry, &i).unwrap();
    let exercised = &pending.rights_entitlements[0];
    assert!(exercised.exercise_booked);
    assert!(!exercised.cash_booked);
    assert!(!exercised.abandoned);
    assert!(!pending.writes_trades_or_cash);

    let binding = BindRightsExerciseCash {
        id: id(19678), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(exercised), cash_root: id(19675),
        recorded_ms: DAY + 571, evidence: "synthetic existing subscription cash root matched to exercised rights".into(),
    };
    let binding_record = bind_rights_exercise_cash(&i, &binding, &human()).unwrap();
    i.records.push(binding_record.clone());
    before_expiry.known_ms = DAY + 572;
    let cash_booked = replay(&before_expiry, &i).unwrap();
    assert!(cash_booked.rights_entitlements[0].cash_booked);
    assert!(!cash_booked.writes_trades_or_cash);
    let revoke_binding = RevokeRightsExerciseCashBinding {
        id: id(19679), request: before_expiry.clone(), target: binding_record.id,
        recorded_ms: DAY + 573, reason: "synthetic subscription cash binding correction".into(),
    };
    i.records.push(revoke_rights_exercise_cash_binding(&i, &revoke_binding, &human()).unwrap());
    before_expiry.known_ms = DAY + 574;
    assert!(!replay(&before_expiry, &i).unwrap().rights_entitlements[0].cash_booked);

    let revoke = RevokeRightsEntitlementExercise {
        id: id(19671), request: before_expiry.clone(), target: exercise_record.id,
        recorded_ms: DAY + 580, reason: "synthetic holder corrected exercise confirmation".into(),
    };
    i.records.push(revoke_rights_entitlement_exercise(&i, &revoke, &human()).unwrap());
    before_expiry.known_ms = DAY + 590;
    let restored = replay(&before_expiry, &i).unwrap();
    assert!(!restored.rights_entitlements[0].exercise_booked);
    assert!(!restored.writes_trades_or_cash);

    let abandonment = AbandonRightsEntitlement {
        id: id(19672), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&restored.rights_entitlements[0]),
        recorded_ms: DAY + 591, evidence: "synthetic holder declines remaining rights".into(),
    };
    let mut abandoned_input = i.clone();
    abandoned_input.records.push(abandon_rights_entitlement(&i, &abandonment, &human()).unwrap());
    let mut after_abandon = before_expiry.clone();
    after_abandon.known_ms = DAY + 593;
    assert!(exercise_rights_entitlement(&abandoned_input, &ExerciseRightsEntitlement {
        id: id(19673), request: after_abandon, application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&restored.rights_entitlements[0]),
        recorded_ms: DAY + 594, evidence: "abandoned rights must not exercise".into(),
    }, &human()).is_err());

    let mut after_expiry = before_expiry;
    after_expiry.business_ms = DAY + 91;
    after_expiry.known_ms = DAY + 600;
    let expired = replay(&after_expiry, &i).unwrap();
    assert!(exercise_rights_entitlement(&i, &ExerciseRightsEntitlement {
        id: id(19674), request: after_expiry, application_id: rights.application_id,
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&expired.rights_entitlements[0]),
        recorded_ms: DAY + 601, evidence: "expired rights must not exercise".into(),
    }, &human()).is_err());
}

#[test]
fn legacy_non_rights_wire_omits_new_optional_fields() {
    let (report, candidate) =
        preview(&request(), &inputs(), &id(19101), &details(DAY + 50)).unwrap();
    let candidate = serde_json::to_value(candidate.unwrap()).unwrap();
    assert!(candidate["details"].get("exercise_deadline_ms").is_none());
    assert!(candidate["observations"][0]["terms"]
        .get("cash_in_lieu_per_fractional_successor_unit")
        .is_none());
    assert!(
        candidate["details"]
            .get("successor_cost_numerator")
            .is_none()
    );
    assert!(
        candidate["details"]
            .get("successor_cost_denominator")
            .is_none()
    );
    assert!(candidate["proposal"].get("rights_entitlement").is_none());
    assert!(candidate["proposal"].get("successor_position").is_none());
    let report = serde_json::to_value(report).unwrap();
    assert!(report.get("rights_entitlements").is_none());
    assert!(report.get("successor_positions").is_none());
}

#[test]
fn spin_off_freezes_child_quantity_and_cost_without_a_synthetic_trade() {
    let mut i = inputs();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::SpinOff;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("4".parse().unwrap());
    action.terms.successor_instrument = Some(id(19998));
    let mut confirmed = details(DAY + 50);
    confirmed.successor_cost_numerator = Some("1".parse().unwrap());
    confirmed.successor_cost_denominator = Some("5".parse().unwrap());
    confirmed.successor_listing = Some(id(19995));
    confirmed.successor_listing_revision = Some(1);

    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("exact spin-off terms should be reviewable");
    assert!(matches!(
        &candidate.proposal,
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            kind: CorporateActionKind::SpinOff,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: None,
            successor_position: Some(child),
            ..
        } if settled_quantity_after.to_string() == "100"
            && book_cost_after.to_string() == "8008"
            && child.instrument == id(19998)
            && child.listing.as_deref() == Some(id(19995).as_str())
            && child.listing_revision == Some(1)
            && child.quantity.to_string() == "25"
            && child.book_cost.to_string() == "2002"
    ));

    let original = i.trades.clone();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    let parent = report.position.expect("parent remains replayable");
    assert_eq!(parent.settled_quantity.to_string(), "60");
    assert_eq!(parent.book_cost.to_string(), "4804.8");
    assert_eq!(report.successor_positions.len(), 1);
    let child = &report.successor_positions[0];
    assert_eq!(child.application_id, id(19401));
    assert_eq!(child.instrument, id(19998));
    assert_eq!(child.listing.as_deref(), Some(id(19995).as_str()));
    assert_eq!(child.listing_revision, Some(1));
    assert_eq!(child.quantity.to_string(), "25");
    assert_eq!(child.book_cost.to_string(), "2002");
    assert!(!child.position_booked);
    assert_eq!(i.trades, original);
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn same_currency_multi_successor_spin_off_freezes_all_costs_and_requires_independent_delivery() {
    let mut i = inputs();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::SpinOff;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms {
            instrument: id(19998),
            ratio_numerator: "1".parse().unwrap(),
            ratio_denominator: "4".parse().unwrap(),
        },
        SuccessorTerms {
            instrument: id(19999),
            ratio_numerator: "1".parse().unwrap(),
            ratio_denominator: "2".parse().unwrap(),
        },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.successor_allocations = vec![
        SuccessorAllocation {
            instrument: id(19998),
            listing: id(19995),
            listing_revision: 1,
            cost_numerator: "1".parse().unwrap(),
            cost_denominator: "5".parse().unwrap(),
        },
        SuccessorAllocation {
            instrument: id(19999),
            listing: id(19994),
            listing_revision: 1,
            cost_numerator: "3".parse().unwrap(),
            cost_denominator: "10".parse().unwrap(),
        },
    ];

    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("exact multi-successor spin-off should be reviewable");
    assert!(matches!(
        &candidate.proposal,
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            kind: CorporateActionKind::SpinOff,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: None,
            successor_position: None,
            successor_positions,
            ..
        } if settled_quantity_after.to_string() == "100"
            && book_cost_after.to_string() == "5005"
            && successor_positions.len() == 2
            && successor_positions[0].instrument == id(19998)
            && successor_positions[0].quantity.to_string() == "25"
            && successor_positions[0].book_cost.to_string() == "2002"
            && successor_positions[1].instrument == id(19999)
            && successor_positions[1].quantity.to_string() == "50"
            && successor_positions[1].book_cost.to_string() == "3003"
    ));

    let original = i.trades.clone();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let before_deliveries = replay(&later, &i).unwrap();
    assert_eq!(before_deliveries.successor_positions.len(), 2);
    assert!(before_deliveries
        .successor_positions
        .iter()
        .all(|value| !value.position_booked));
    assert!(!before_deliveries.writes_trades_or_cash);

    for (n, entitlement) in before_deliveries.successor_positions.iter().enumerate() {
        i.records.push(
            deliver_successor_position(
                &i,
                &DeliverSuccessorPosition {
                    id: id(19410 + n as u32),
                    request: later.clone(),
                    application_id: id(19401),
                    expected_entitlement_fingerprint: fingerprint(entitlement),
                    recorded_ms: later.known_ms + 10 + n as i64,
                    evidence: "human confirmed exact multi-successor delivery".into(),
                },
                &human(),
            )
            .unwrap(),
        );
    }
    let mut delivered_query = later.clone();
    delivered_query.known_ms = DAY + 700;
    let delivered = replay(&delivered_query, &i).unwrap();
    assert!(delivered
        .successor_positions
        .iter()
        .all(|value| value.position_booked), "{:?}", delivered.successor_positions);
    assert_eq!(i.trades, original);
    assert!(delivered.dividends.is_empty());
    assert!(!delivered.writes_trades_or_cash);
}

#[test]
fn same_currency_multi_successor_merger_terminates_parent_and_requires_independent_delivery() {
    let mut i = inputs();
    i.trades.truncate(1);
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("exact multi-successor merger should be reviewable");
    assert!(matches!(
        &candidate.proposal,
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            kind: CorporateActionKind::MergerAcquisition,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: None,
            successor_position: None,
            successor_positions,
            ..
        } if settled_quantity_after.to_string() == "0"
            && book_cost_after.to_string() == "0"
            && successor_positions.len() == 2
            && successor_positions[0].quantity.to_string() == "150"
            && successor_positions[0].book_cost.to_string() == "8008"
            && successor_positions[1].quantity.to_string() == "50"
            && successor_positions[1].book_cost.to_string() == "2002"
    ));
    i.records.push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let pending = replay(&later, &i).unwrap();
    let parent = pending.position.unwrap();
    assert_eq!(parent.settled_quantity.to_string(), "0");
    assert_eq!(parent.book_cost.to_string(), "0");
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        i.records.push(deliver_successor_position(&i, &DeliverSuccessorPosition {
            id: id(19420 + n as u32), request: later.clone(), application_id: id(19401),
            expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610 + n as i64,
            evidence: "human confirmed exact multi-successor merger delivery".into(),
        }, &human()).unwrap());
    }
    later.known_ms = DAY + 700;
    let delivered = replay(&later, &i).unwrap();
    assert!(delivered.successor_positions.iter().all(|value| value.position_booked));
    assert!(delivered.dividends.is_empty());
    assert!(!delivered.writes_trades_or_cash);
}

#[test]
fn same_currency_multi_successor_cash_merger_freezes_cash_and_each_successor_without_a_trade() {
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.withholding_tax = Some("7".parse().unwrap());
    confirmed.withholding_tax_jurisdiction = Some("US".into());
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "10".parse().unwrap() },
    ];

    let (rejected, candidate) = preview(&request(), &input, &id(19101), &confirmed).unwrap();
    let candidate = candidate.unwrap_or_else(|| panic!("same-currency multi-successor cash consideration should be reviewable: {:?}", rejected.issue));
    assert_eq!(candidate.version, MULTI_SUCCESSOR_MERGER_CASH_VERSION);
    assert!(matches!(
        &candidate.proposal,
        CorporateActionProposal::Proposal {
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: Some(cash),
            successor_position: None,
            successor_positions,
            ..
        } if settled_quantity_after.to_string() == "0"
            && book_cost_after.to_string() == "0"
            && cash.to_string() == "93"
            && successor_positions.len() == 2
            && successor_positions[0].quantity.to_string() == "150"
            && successor_positions[0].book_cost.to_string() == "8008"
            && successor_positions[1].quantity.to_string() == "50"
            && successor_positions[1].book_cost.to_string() == "1001"
    ));

    let mut missing_jurisdiction = confirmed.clone();
    missing_jurisdiction.withholding_tax_jurisdiction = None;
    let (rejected, rejected_candidate) = preview(&request(), &input, &id(19101), &missing_jurisdiction).unwrap();
    assert!(rejected_candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("merger_cash_withholding_tax_jurisdiction_missing"));
    let mut full_successor_cost = confirmed.clone();
    full_successor_cost.successor_allocations[1].cost_numerator = "1".parse().unwrap();
    full_successor_cost.successor_allocations[1].cost_denominator = "5".parse().unwrap();
    let (rejected, rejected_candidate) = preview(&request(), &input, &id(19101), &full_successor_cost).unwrap();
    assert!(rejected_candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("multi_successor_merger_cash_cost_allocation_invalid"));

    let original = input.trades.clone();
    input.records.push(apply(&input, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let pending = replay(&later, &input).unwrap();
    assert_eq!(pending.position.unwrap().book_cost.to_string(), "0");
    assert_eq!(pending.merger_cash_receivables[0].amount.to_string(), "93");
    assert_eq!(pending.merger_cash_receivables[0].book_cost.to_string(), "1001");
    assert_eq!(pending.merger_cash_receivables[0].withholding_tax_jurisdiction.as_deref(), Some("US"));
    assert!(pending.successor_positions.iter().all(|value| !value.position_booked));
    assert_eq!(input.trades, original);
    assert!(!pending.writes_trades_or_cash);
}

#[test]
fn cross_currency_multi_successor_cash_merger_freezes_eur_successors_and_usd_receivable() {
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "10".parse().unwrap() },
    ];
    confirmed.successor_fx = Some(SuccessorFxProof {
        base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(),
        observation_id: id(19880), context_id: id(19881), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000,
    });

    let (rejected, candidate) = preview(&request(), &input, &id(19101), &confirmed).unwrap();
    let candidate = candidate.unwrap_or_else(|| panic!("cross-currency multi-successor cash merger should be reviewable: {:?}", rejected.issue));
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_VERSION);
    assert!(matches!(
        &candidate.proposal,
        CorporateActionProposal::Proposal { cash_entitlement: Some(cash), successor_positions, .. }
            if cash.to_string() == "100"
                && successor_positions.len() == 2
                && successor_positions[0].quantity.to_string() == "150"
                && successor_positions[0].book_cost.to_string() == "7207.2"
                && successor_positions[0].source_book_cost.as_ref().unwrap().to_string() == "8008"
                && successor_positions[0].cost_currency.as_deref() == Some("EUR")
                && successor_positions[1].quantity.to_string() == "50"
                && successor_positions[1].book_cost.to_string() == "900.9"
                && successor_positions[1].source_book_cost.as_ref().unwrap().to_string() == "1001"
                && successor_positions[1].cost_currency.as_deref() == Some("EUR")
    ));

    let mut tax = confirmed.clone();
    tax.withholding_tax = Some("7".parse().unwrap());
    tax.withholding_tax_jurisdiction = Some("US".into());
    let (rejected, candidate) = preview(&request(), &input, &id(19101), &tax).unwrap();
    let candidate = candidate.unwrap_or_else(|| panic!("cross-currency multi-successor cash tax merger should be reviewable: {:?}", rejected.issue));
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION);
    assert_eq!((candidate.cash_gross.unwrap().to_string(), candidate.cash_tax.unwrap().to_string(), candidate.cash_net.unwrap().to_string()), ("100".into(), "7".into(), "93".into()));
    let mut missing_jurisdiction = tax.clone();
    missing_jurisdiction.withholding_tax_jurisdiction = None;
    assert!(preview(&request(), &input, &id(19101), &missing_jurisdiction).unwrap().1.is_none());

    let mut multi_quote = confirmed.clone();
    multi_quote.successor_fx = None;
    multi_quote.successor_allocation_fx = vec![
        SuccessorAllocationFxProof { instrument: id(19997), listing: id(19996), listing_revision: 1, proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: id(19882), context_id: id(19883), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 } },
        SuccessorAllocationFxProof { instrument: id(19998), listing: id(19995), listing_revision: 1, proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: "HKD".into(), rate: "7.8".parse().unwrap(), observation_id: id(19884), context_id: id(19885), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 } },
    ];
    let (rejected, candidate) = preview(&request(), &input, &id(19101), &multi_quote).unwrap();
    let candidate = candidate.unwrap_or_else(|| panic!("multi-quote cash candidate rejected: {:?}", rejected.issue));
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION);
    let mut multi_quote_tax = multi_quote.clone();
    multi_quote_tax.withholding_tax = Some("7".parse().unwrap());
    multi_quote_tax.withholding_tax_jurisdiction = Some("US".into());
    let candidate = preview(&request(), &input, &id(19101), &multi_quote_tax).unwrap().1.unwrap();
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION);
    assert_eq!((candidate.cash_gross.unwrap().to_string(), candidate.cash_tax.unwrap().to_string(), candidate.cash_net.unwrap().to_string()), ("100".into(), "7".into(), "93".into()));
    let mut pure_input = input.clone();
    pure_input.observations[0].terms.cash_per_unit = None;
    let mut pure = multi_quote;
    pure.payable_ms = None;
    pure.successor_allocations[1].cost_numerator = "1".parse().unwrap();
    pure.successor_allocations[1].cost_denominator = "5".parse().unwrap();
    let candidate = preview(&request(), &pure_input, &id(19101), &pure).unwrap().1.unwrap();
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION);
}

#[test]
fn cross_currency_multi_successor_fractional_cash_merger_freezes_eur_successors_and_usd_receivable() {
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "1".parse().unwrap() },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "2".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "2".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    confirmed.successor_fx = Some(SuccessorFxProof {
        base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(),
        observation_id: id(19890), context_id: id(19891), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000,
    });
    let (rejected, candidate) = preview(&request(), &input, &id(19101), &confirmed).unwrap();
    let candidate = candidate.unwrap_or_else(|| panic!("cross-currency multi-successor fractional merger should be reviewable: {:?}", rejected.issue));
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION);
    assert_eq!((candidate.cash_gross.unwrap().to_string(), candidate.cash_tax.unwrap().to_string(), candidate.cash_net.unwrap().to_string()), ("105".into(), "0".into(), "105".into()));
    let CorporateActionProposal::Proposal { successor_positions, cash_entitlement: Some(cash), .. } = &candidate.proposal else { panic!("multi-successor fractional merger must freeze successors and cash"); };
    assert_eq!((successor_positions[0].quantity.to_string(), successor_positions[0].book_cost.to_string(), successor_positions[0].source_book_cost.as_ref().unwrap().to_string(), successor_positions[0].cost_currency.as_deref()), ("50".into(), "4549.5".into(), "5055".into(), Some("EUR")));
    assert_eq!((successor_positions[1].quantity.to_string(), successor_positions[1].book_cost.to_string(), successor_positions[1].source_book_cost.as_ref().unwrap().to_string(), successor_positions[1].cost_currency.as_deref(), cash.to_string()), ("101".into(), "3639.6".into(), "4044".into(), Some("EUR"), "105".into()));

    let mut tax = confirmed.clone();
    tax.withholding_tax = Some("5".parse().unwrap());
    tax.withholding_tax_jurisdiction = Some("US".into());
    let candidate = preview(&request(), &input, &id(19101), &tax).unwrap().1.expect("taxed cross-currency multi-successor fractional merger should be reviewable");
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION);
    assert_eq!((candidate.cash_gross.unwrap().to_string(), candidate.cash_tax.unwrap().to_string(), candidate.cash_net.unwrap().to_string()), ("105".into(), "5".into(), "100".into()));
    let mut missing_jurisdiction = tax.clone();
    missing_jurisdiction.withholding_tax_jurisdiction = None;
    assert!(preview(&request(), &input, &id(19101), &missing_jurisdiction).unwrap().1.is_none());
}

#[test]
fn cross_currency_multi_successor_fractional_cash_merger_freezes_each_distinct_quote_currency() {
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "1".parse().unwrap() },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "2".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "2".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    let proof = |instrument: u32, listing: u32, quote: &str, rate: &str, observation: u32, context: u32| SuccessorAllocationFxProof {
        instrument: id(instrument), listing: id(listing), listing_revision: 1,
        proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: quote.into(), rate: rate.parse().unwrap(), observation_id: id(observation), context_id: id(context), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 },
    };
    confirmed.successor_allocation_fx = vec![
        proof(19997, 19996, "EUR", "0.9", 19892, 19893),
        proof(19998, 19995, "HKD", "7.8", 19894, 19895),
    ];
    let candidate = preview(&request(), &input, &id(19101), &confirmed).unwrap().1.expect("two distinct direct successor proofs should be reviewable");
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_VERSION);
    let CorporateActionProposal::Proposal { successor_positions, cash_entitlement: Some(cash), .. } = &candidate.proposal else { panic!("distinct quote merger must freeze successors and cash"); };
    assert_eq!((successor_positions[0].book_cost.to_string(), successor_positions[0].cost_currency.as_deref(), successor_positions[1].book_cost.to_string(), successor_positions[1].cost_currency.as_deref(), cash.to_string()), ("4549.5".into(), Some("EUR"), "31543.2".into(), Some("HKD"), "105".into()));
    let mut two_fractional_successors = input.clone();
    two_fractional_successors.observations[0].terms.successors[1].ratio_denominator = "2".parse().unwrap();
    let (rejected, candidate) = preview(&request(), &two_fractional_successors, &id(19101), &confirmed).unwrap();
    assert!(candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("multi_successor_merger_multi_fractional_cross_currency_unsupported"));
    let mut tax = confirmed.clone(); tax.withholding_tax = Some("5".parse().unwrap()); tax.withholding_tax_jurisdiction = Some("US".into());
    let candidate = preview(&request(), &input, &id(19101), &tax).unwrap().1.expect("taxed distinct quote merger should be reviewable");
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION);
    assert_eq!((candidate.cash_gross.unwrap().to_string(), candidate.cash_tax.unwrap().to_string(), candidate.cash_net.unwrap().to_string()), ("105".into(), "5".into(), "100".into()));
    let mut missing = confirmed.clone(); missing.successor_allocation_fx.pop();
    assert!(preview(&request(), &input, &id(19101), &missing).unwrap().1.is_none());
    let mut same_quote = confirmed.clone(); same_quote.successor_allocation_fx[1].proof.quote_currency = "EUR".into();
    assert!(preview(&request(), &input, &id(19101), &same_quote).unwrap().1.is_none());
    let mut duplicate = confirmed.clone(); duplicate.successor_allocation_fx.push(duplicate.successor_allocation_fx[0].clone());
    assert!(preview(&request(), &input, &id(19101), &duplicate).unwrap().1.is_none());
    let mut wrong_target = confirmed.clone(); wrong_target.successor_allocation_fx[1].instrument = id(19997);
    assert!(preview(&request(), &input, &id(19101), &wrong_target).unwrap().1.is_none());
    let mut inverse = confirmed.clone(); inverse.successor_allocation_fx[1].proof.base_currency = "HKD".into(); inverse.successor_allocation_fx[1].proof.quote_currency = "USD".into();
    assert!(preview(&request(), &input, &id(19101), &inverse).unwrap().1.is_none());
    let mut mixed = confirmed.clone(); mixed.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: id(19896), context_id: id(19897), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    assert!(preview(&request(), &input, &id(19101), &mixed).unwrap().1.is_none());
}

#[test]
fn same_currency_multi_successor_cash_merger_with_one_fractional_successor_is_reviewable() {
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "1".parse().unwrap() },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.withholding_tax = Some("5".parse().unwrap());
    confirmed.withholding_tax_jurisdiction = Some("US".into());
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "2".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "2".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];

    let (rejected, candidate) = preview(&request(), &input, &id(19101), &confirmed).unwrap();
    let candidate = candidate.unwrap_or_else(|| panic!(
        "one fractional successor with explicit cash-in-lieu should be reviewable: {:?}",
        rejected.issue
    ));
    let frozen_candidate = candidate.clone();
    assert_eq!(candidate.version, MULTI_SUCCESSOR_MERGER_FRACTIONAL_CASH_VERSION);
    assert_eq!(candidate.cash_gross.unwrap().to_string(), "105");
    assert_eq!(candidate.cash_tax.unwrap().to_string(), "5");
    assert_eq!(candidate.cash_net.unwrap().to_string(), "100");
    let CorporateActionProposal::Proposal { successor_positions, cash_entitlement: Some(cash), .. } = &candidate.proposal else {
        panic!("multi-successor fractional merger must freeze successors and net cash");
    };
    assert_eq!(successor_positions.len(), 2);
    assert_eq!(successor_positions[0].quantity.to_string(), "50");
    assert_eq!(successor_positions[0].book_cost.to_string(), "5055");
    assert_eq!(successor_positions[1].quantity.to_string(), "101");
    assert_eq!(successor_positions[1].book_cost.to_string(), "4044");
    assert_eq!(cash.to_string(), "100");

    let mut without_cash_in_lieu = input.clone();
    without_cash_in_lieu.observations[0]
        .terms
        .cash_in_lieu_per_fractional_successor_unit = None;
    let (rejected, candidate) = preview(&request(), &without_cash_in_lieu, &id(19101), &confirmed).unwrap();
    assert!(candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("multi_successor_merger_quantity_invalid"));

    let mut no_fractional_successor = input.clone();
    no_fractional_successor.observations[0].terms.successors[0].ratio_denominator = "1".parse().unwrap();
    let (rejected, candidate) = preview(&request(), &no_fractional_successor, &id(19101), &confirmed).unwrap();
    assert!(candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("multi_successor_merger_fractional_successor_invalid"));

    let mut two_fractional_successors = input.clone();
    two_fractional_successors.observations[0].terms.successors[1].ratio_denominator = "2".parse().unwrap();
    let candidate = preview(&request(), &two_fractional_successors, &id(19101), &confirmed)
        .unwrap()
        .1
        .expect("two fractional successors sharing one frozen CIL price are reviewable");
    assert_eq!(candidate.version, MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_TAX_VERSION);
    assert_eq!(candidate.cash_gross.unwrap().to_string(), "109");
    assert_eq!(candidate.cash_net.unwrap().to_string(), "104");

    let mut untaxed = confirmed.clone();
    untaxed.withholding_tax = None;
    untaxed.withholding_tax_jurisdiction = None;
    let candidate = preview(&request(), &two_fractional_successors, &id(19101), &untaxed)
        .unwrap()
        .1
        .expect("untaxed two-fractional-successor merger should be reviewable");
    assert_eq!(candidate.version, MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_VERSION);
    assert_eq!(candidate.cash_gross.unwrap().to_string(), "109");
    assert_eq!(candidate.cash_tax.unwrap().to_string(), "0");
    assert_eq!(candidate.cash_net.unwrap().to_string(), "109");

    input.records.push(apply(&input, &command(&frozen_candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &input).unwrap();
    assert_eq!(report.position.unwrap().book_cost.to_string(), "0");
    assert_eq!(report.successor_positions[0].quantity.to_string(), "50");
    assert_eq!(report.successor_positions[0].book_cost.to_string(), "5055");
    assert_eq!(report.successor_positions[1].quantity.to_string(), "101");
    assert_eq!(report.successor_positions[1].book_cost.to_string(), "4044");
    assert_eq!(report.merger_cash_receivables[0].amount.to_string(), "100");
    assert_eq!(report.merger_cash_receivables[0].book_cost.to_string(), "1011");
    assert_eq!(report.merger_cash_receivables[0].withholding_tax_jurisdiction.as_deref(), Some("US"));
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn cross_currency_multi_successor_cash_merger_with_one_fractional_successor_freezes_each_target_and_net_tax_receivable() {
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "1".parse().unwrap() },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19993), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "2".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19992), listing_revision: 1, cost_numerator: "2".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    confirmed.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: id(19910), context_id: id(19911), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });

    let candidate = preview(&request(), &input, &id(19101), &confirmed).unwrap().1.expect("cross-currency multi-successor fractional cash merger should be reviewable");
    assert_eq!(candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION);
    assert_eq!((candidate.cash_gross.unwrap().to_string(), candidate.cash_tax.unwrap().to_string(), candidate.cash_net.unwrap().to_string()), ("105".into(), "0".into(), "105".into()));
    let mut two_fractional_successors = input.clone();
    two_fractional_successors.observations[0].terms.successors[1].ratio_denominator = "2".parse().unwrap();
    let (rejected, candidate) = preview(&request(), &two_fractional_successors, &id(19101), &confirmed).unwrap();
    assert!(candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("multi_successor_merger_multi_fractional_cross_currency_unsupported"));
    let mut taxed = confirmed.clone();
    taxed.withholding_tax = Some("5".parse().unwrap());
    taxed.withholding_tax_jurisdiction = Some("US".into());
    let taxed_candidate = preview(&request(), &input, &id(19101), &taxed).unwrap().1.expect("taxed cross-currency multi-successor fractional cash merger should be reviewable");
    assert_eq!(taxed_candidate.version, MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION);
    assert_eq!((taxed_candidate.cash_gross.unwrap().to_string(), taxed_candidate.cash_tax.unwrap().to_string(), taxed_candidate.cash_net.unwrap().to_string()), ("105".into(), "5".into(), "100".into()));
    input.records.push(apply(&input, &command(&taxed_candidate, 15), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &input).unwrap();
    assert_eq!(report.position.unwrap().book_cost.to_string(), "0");
    assert_eq!(
        report.successor_positions.iter().map(|value| (
            value.quantity.to_string(), value.book_cost.to_string(), value.source_book_cost.as_ref().unwrap().to_string(), value.cost_currency.clone()
        )).collect::<Vec<_>>(),
        vec![
            ("50".into(), "4549.5".into(), "5055".into(), "EUR".into()),
            ("101".into(), "3639.6".into(), "4044".into(), "EUR".into()),
        ]
    );
    let cash = &report.merger_cash_receivables[0];
    assert_eq!((cash.amount.to_string(), cash.book_cost.to_string(), cash.currency.clone(), cash.withholding_tax_jurisdiction.clone()), ("100".into(), "1011".into(), "USD".into(), Some("US".into())));
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn multi_successor_pure_exchange_projects_each_target_cost_in_one_frozen_quote_currency() {
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = None;
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(20000), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(20001), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(20000), listing: id(19993), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(20001), listing: id(19992), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    confirmed.successor_fx = Some(SuccessorFxProof {
        base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(),
        observation_id: id(19830), context_id: id(19831), effective_ms: DAY + 50,
        known_ms: DAY + 500, max_age_ms: 1_000,
    });
    let (rejected, candidate) = preview(&request(), &input, &id(19101), &confirmed).unwrap();
    let candidate = candidate.unwrap_or_else(|| panic!("frozen direct EUR FX should make the multi-successor exchange reviewable: {:?}", rejected.issue));
    assert_eq!(candidate.version, "corporate-action-application-v14-multi-successor-cross-currency-fx-proof");
    let CorporateActionProposal::Proposal { successor_positions, cash_entitlement: None, .. } = &candidate.proposal else {
        panic!("cross-currency multi-successor exchange must freeze only successor positions");
    };
    assert_eq!(successor_positions.len(), 2);
    assert_eq!(successor_positions[0].quantity.to_string(), "150");
    assert_eq!(successor_positions[0].book_cost.to_string(), "7207.2");
    assert_eq!(successor_positions[0].source_book_cost.as_ref().unwrap().to_string(), "8008");
    assert_eq!(successor_positions[0].cost_currency.as_deref(), Some("EUR"));
    assert_eq!(successor_positions[1].quantity.to_string(), "50");
    assert_eq!(successor_positions[1].book_cost.to_string(), "1801.8");
    assert_eq!(successor_positions[1].source_book_cost.as_ref().unwrap().to_string(), "2002");
    assert_eq!(successor_positions[1].cost_currency.as_deref(), Some("EUR"));
    input.records.push(apply(&input, &command(&candidate, 1), &human()).unwrap());
    let mut delivered_request = request();
    delivered_request.known_ms = DAY + 600;
    let pending = replay(&delivered_request, &input).unwrap();
    let entitlement = pending.successor_positions.first().unwrap();
    input.records.push(deliver_successor_position(&input, &DeliverSuccessorPosition {
        id: id(19492), request: delivered_request.clone(), application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610,
        evidence: "human confirmed frozen EUR multi-successor first-target delivery".into(),
    }, &human()).unwrap());
    delivered_request.known_ms = DAY + 700;
    let report = replay(&delivered_request, &input).unwrap();
    let target = SuccessorPositionRequest {
        context: delivered_request.scope.context.clone(), catalog: delivered_request.scope.catalog.clone(),
        instrument: id(20000), listing: id(19993), listing_revision: 1,
        business_ms: delivered_request.business_ms, known_ms: delivered_request.known_ms,
    };
    let split = SuccessorPositionEffect {
        id: id(19832), effective_ms: DAY + 100, numerator: "2".parse().unwrap(), denominator: "1".parse().unwrap(),
    };
    let mut sale = trade(100, TradeSide::Sell, "60", "80", DAY + 110);
    sale.instrument = id(20000); sale.listing = id(19993); sale.listing_revision = 1;
    sale.currency = "EUR".into(); sale.fee = "0".parse().unwrap(); sale.tax = "0".parse().unwrap();
    let view = replay_successor_position_with_trades_and_effects(
        &target, std::slice::from_ref(&report), std::slice::from_ref(&sale), std::slice::from_ref(&split),
    ).unwrap();
    let position = view.position.unwrap();
    assert_eq!(
        (position.currency, position.settled_quantity.to_string(), position.book_cost.to_string(), position.realized_pnl.to_string()),
        ("EUR".into(), "240".into(), "5765.76".into(), "3358.56".into()),
    );
    assert!(!view.writes_trades_or_cash);
}

#[test]
fn cross_currency_single_successor_requires_a_frozen_direct_fx_proof() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.observations[0].kind = CorporateActionKind::MergerAcquisition;
    i.observations[0].terms.ratio_numerator = Some("3".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    i.observations[0].terms.successor_instrument = Some(id(19997));
    let mut confirmed = details(DAY + 50);
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    confirmed.successor_fx = Some(SuccessorFxProof {
        base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(),
        observation_id: id(19830), context_id: id(19831), effective_ms: DAY + 50,
        known_ms: DAY + 500, max_age_ms: 1_000,
    });
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("direct frozen FX should make the cross-currency successor reviewable");
    assert_eq!(candidate.version, CROSS_CURRENCY_SUCCESSOR_VERSION);
    let CorporateActionProposal::Proposal { successor_position: Some(successor), .. } = &candidate.proposal else {
        panic!("cross-currency merger must freeze one successor plan");
    };
    assert_eq!(successor.book_cost.to_string(), "9009");
    let mut mixed = i.clone();
    mixed.observations[0].terms.cash_per_unit = Some("1".parse().unwrap());
    let (blocked, mixed_candidate) = preview(&request(), &mixed, &id(19101), &confirmed).unwrap();
    assert!(mixed_candidate.is_none());
    assert_eq!(blocked.issue.as_deref(), Some("merger_cash_payment_date_missing"));
    i.records.push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut delivered_request = request();
    delivered_request.known_ms = DAY + 600;
    let pending = replay(&delivered_request, &i).unwrap();
    let entitlement = pending.successor_positions.first().unwrap();
    assert_eq!(entitlement.source_book_cost.as_ref().unwrap().to_string(), "10010");
    assert_eq!(entitlement.cost_currency, "EUR");
    i.records.push(deliver_successor_position(&i, &DeliverSuccessorPosition {
        id: id(19491), request: delivered_request.clone(), application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610,
        evidence: "human confirmed frozen EUR successor delivery".into(),
    }, &human()).unwrap());
    delivered_request.known_ms = DAY + 700;
    let report = replay(&delivered_request, &i).unwrap();
    let target = SuccessorPositionRequest { context: delivered_request.scope.context.clone(), catalog: delivered_request.scope.catalog.clone(), instrument: id(19997), listing: id(19996), listing_revision: 1, business_ms: delivered_request.business_ms, known_ms: delivered_request.known_ms };
    let view = replay_successor_position(&target, std::slice::from_ref(&report)).unwrap();
    let position = view.position.expect("cross-currency delivery must project the frozen target cost");
    assert_eq!((position.currency, position.book_cost.to_string()), ("EUR".into(), "9009".into()));
    let mut sale = trade(99, TradeSide::Sell, "150", "80", DAY + 100);
    sale.instrument = id(19997);
    sale.listing = id(19996);
    sale.listing_revision = 1;
    sale.currency = "EUR".into();
    sale.fee = "0".parse().unwrap();
    sale.tax = "0".parse().unwrap();
    let view = replay_successor_position_with_trades(
        &target,
        std::slice::from_ref(&report),
        std::slice::from_ref(&sale),
    )
    .expect("a delivered EUR successor must replay an EUR target sale without USD cash or FX facts");
    let position = view.position.unwrap();
    assert_eq!(
        (position.currency, position.settled_quantity.to_string(), position.book_cost.to_string(), position.realized_pnl.to_string()),
        ("EUR".into(), "0".into(), "0".into(), "2991".into())
    );
    assert!(!view.writes_trades_or_cash);
    let effect = SuccessorPositionEffect { id: id(19832), effective_ms: DAY + 100, numerator: "2".parse().unwrap(), denominator: "1".parse().unwrap() };
    let view = replay_successor_position_with_trades_and_effects(
        &target,
        std::slice::from_ref(&report),
        &[],
        std::slice::from_ref(&effect),
    )
    .unwrap();
    let position = view.position.unwrap();
    assert_eq!(
        (position.currency, position.settled_quantity.to_string(), position.book_cost.to_string(), position.average_cost.unwrap().to_string(), position.realized_pnl.to_string()),
        ("EUR".into(), "300".into(), "9009".into(), "30.03".into(), "0".into())
    );
    assert!(!view.writes_trades_or_cash);
    let mut post_split_sale = trade(100, TradeSide::Sell, "60", "80", DAY + 110);
    post_split_sale.instrument = id(19997);
    post_split_sale.listing = id(19996);
    post_split_sale.listing_revision = 1;
    post_split_sale.currency = "EUR".into();
    post_split_sale.fee = "0".parse().unwrap();
    post_split_sale.tax = "0".parse().unwrap();
    let view = replay_successor_position_with_trades_and_effects(
        &target,
        &[report],
        &[post_split_sale],
        &[effect],
    )
    .expect("a frozen EUR successor must replay a split before its later EUR target sale");
    let position = view.position.unwrap();
    assert_eq!(
        (
            position.currency,
            position.settled_quantity.to_string(),
            position.book_cost.to_string(),
            position.average_cost.unwrap().to_string(),
            position.realized_pnl.to_string(),
        ),
        (
            "EUR".into(),
            "240".into(),
            "7207.2".into(),
            "30.03".into(),
            "2998.2".into(),
        )
    );
    assert!(!view.writes_trades_or_cash);
}

#[test]
fn cross_currency_stock_plus_cash_merger_freezes_eur_successor_and_usd_receivable() {
    let mut i = inputs();
    i.trades.truncate(1);
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_cost_numerator = Some("4".parse().unwrap());
    confirmed.successor_cost_denominator = Some("5".parse().unwrap());
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    confirmed.successor_fx = Some(SuccessorFxProof {
        base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(),
        observation_id: id(19830), context_id: id(19831), effective_ms: DAY + 50,
        known_ms: DAY + 500, max_age_ms: 1_000,
    });
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("a direct frozen USD/EUR stock-plus-cash merger should be reviewable");
    assert_eq!(candidate.version, "corporate-action-application-v15-cross-currency-successor-cash-merger");
    let CorporateActionProposal::Proposal {
        successor_position: Some(successor),
        cash_entitlement: Some(cash),
        ..
    } = &candidate.proposal else {
        panic!("cross-currency stock-plus-cash merger must freeze both successor and receivable");
    };
    assert_eq!(
        (
            successor.book_cost.to_string(),
            successor.source_book_cost.as_ref().unwrap().to_string(),
            successor.cost_currency.as_deref(),
            cash.to_string(),
        ),
        ("7207.2".into(), "8008".into(), Some("EUR"), "100".into())
    );
    i.records.push(apply(&i, &command(&candidate, 101), &human()).unwrap());
    let mut q = request();
    q.known_ms = DAY + 600;
    let report = replay(&q, &i).unwrap();
    let successor = report.successor_positions.first().unwrap();
    let receivable = report.merger_cash_receivables.first().unwrap();
    assert_eq!(
        (
            successor.book_cost.to_string(),
            successor.source_book_cost.as_ref().unwrap().to_string(),
            successor.cost_currency.as_str(),
            receivable.currency.as_str(),
            receivable.amount.to_string(),
            receivable.book_cost.to_string(),
        ),
        ("7207.2".into(), "8008".into(), "EUR", "USD", "100".into(), "2002".into())
    );
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn multi_successor_merger_targets_replay_independent_trade_and_effect_timelines() {
    let mut i = inputs();
    i.trades.truncate(1);
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    let mut confirmed = details(DAY + 50);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    let candidate = preview(&request(), &i, &id(19101), &confirmed).unwrap().1.unwrap();
    i.records.push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut q = request();
    q.known_ms = DAY + 600;
    for (n, entitlement) in replay(&q, &i).unwrap().successor_positions.iter().enumerate() {
        i.records.push(deliver_successor_position(&i, &DeliverSuccessorPosition {
            id: id(19440 + n as u32), request: q.clone(), application_id: entitlement.application_id.clone(),
            expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610 + n as i64,
            evidence: "human confirmed independent multi-successor delivery".into(),
        }, &human()).unwrap());
    }
    q.known_ms = DAY + 700;
    let report = replay(&q, &i).unwrap();
    let first = SuccessorPositionRequest { context: q.scope.context.clone(), catalog: q.scope.catalog.clone(), instrument: id(19997), listing: id(19996), listing_revision: 1, business_ms: q.business_ms, known_ms: q.known_ms };
    let second = SuccessorPositionRequest { context: q.scope.context.clone(), catalog: q.scope.catalog.clone(), instrument: id(19998), listing: id(19995), listing_revision: 1, business_ms: q.business_ms, known_ms: q.known_ms };
    let mut sale = trade(109, TradeSide::Sell, "150", "80", DAY + 100);
    sale.instrument = id(19997); sale.listing = id(19996); sale.listing_revision = 1;
    sale.fee = "0".parse().unwrap(); sale.tax = "0".parse().unwrap();
    let split = SuccessorPositionEffect { id: id(19810), effective_ms: DAY + 100, numerator: "2".parse().unwrap(), denominator: "1".parse().unwrap() };
    let first_view = replay_successor_position_with_trades_and_effects(&first, std::slice::from_ref(&report), std::slice::from_ref(&sale), &[]).unwrap();
    let second_view = replay_successor_position_with_trades_and_effects(&second, std::slice::from_ref(&report), &[], std::slice::from_ref(&split)).unwrap();
    let first_position = first_view.position.unwrap();
    assert_eq!((first_position.settled_quantity.to_string(), first_position.book_cost.to_string(), first_position.realized_pnl.to_string()), ("0".into(), "0".into(), "3992".into()));
    let second_position = second_view.position.unwrap();
    assert_eq!((second_position.settled_quantity.to_string(), second_position.book_cost.to_string(), second_position.realized_pnl.to_string()), ("100".into(), "2002".into(), "0".into()));
    assert!(!first_view.writes_trades_or_cash && !second_view.writes_trades_or_cash);
}

#[test]
fn spin_off_missing_or_inexact_allocation_never_changes_the_parent() {
    let spin_off_inputs = || {
        let mut i = inputs();
        let action = &mut i.observations[0];
        action.kind = CorporateActionKind::SpinOff;
        action.terms.ratio_numerator = Some("1".parse().unwrap());
        action.terms.ratio_denominator = Some("4".parse().unwrap());
        action.terms.successor_instrument = Some(id(19998));
        i
    };

    let i = spin_off_inputs();
    let (report, candidate) = preview(&request(), &i, &id(19101), &details(DAY + 50)).unwrap();
    assert!(candidate.is_none());
    assert_eq!(
        report.issue.as_deref(),
        Some("spin_off_cost_allocation_missing")
    );

    let mut invalid = details(DAY + 50);
    invalid.successor_cost_numerator = Some("5".parse().unwrap());
    invalid.successor_cost_denominator = Some("5".parse().unwrap());
    let (report, candidate) = preview(&request(), &i, &id(19101), &invalid).unwrap();
    assert!(candidate.is_none());
    assert_eq!(
        report.issue.as_deref(),
        Some("spin_off_cost_allocation_invalid")
    );

    let mut fractional = spin_off_inputs();
    fractional.observations[0].terms.ratio_denominator = Some("3".parse().unwrap());
    let mut allocation = details(DAY + 50);
    allocation.successor_cost_numerator = Some("1".parse().unwrap());
    allocation.successor_cost_denominator = Some("5".parse().unwrap());
    allocation.successor_listing = Some(id(19995));
    allocation.successor_listing_revision = Some(1);
    let (report, candidate) = preview(&request(), &fractional, &id(19101), &allocation).unwrap();
    assert!(candidate.is_none());
    assert_eq!(report.issue.as_deref(), Some("spin_off_ratio_not_exact"));

    let mut cash_mixed = spin_off_inputs();
    cash_mixed.observations[0].terms.cash_per_unit = Some("1".parse().unwrap());
    let (report, candidate) = preview(&request(), &cash_mixed, &id(19101), &allocation).unwrap();
    assert!(candidate.is_none());
    assert_eq!(
        report.issue.as_deref(),
        Some("spin_off_cash_or_date_terms_unsupported")
    );
}

#[test]
fn stock_for_stock_merger_terminates_parent_and_freezes_successor_without_trade_or_cash() {
    let mut i = inputs();
    i.trades.truncate(1);
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));

    let mut confirmed = details(DAY + 50);
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("exact stock merger should be reviewable");
    assert!(matches!(
        &candidate.proposal,
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            kind: CorporateActionKind::MergerAcquisition,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: None,
            successor_position: Some(child),
            ..
        } if settled_quantity_after.to_string() == "0"
            && book_cost_after.to_string() == "0"
            && child.instrument == id(19997)
            && child.listing.as_deref() == Some(id(19996).as_str())
            && child.listing_revision == Some(1)
            && child.quantity.to_string() == "150"
            && child.book_cost.to_string() == "10010"
    ));

    let original = i.trades.clone();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    let parent = report.position.expect("terminated parent remains explicit");
    assert_eq!(parent.settled_quantity.to_string(), "0");
    assert_eq!(parent.book_cost.to_string(), "0");
    assert!(parent.average_cost.is_none());
    assert_eq!(report.successor_positions.len(), 1);
    let child = &report.successor_positions[0];
    assert_eq!(child.instrument, id(19997));
    assert_eq!(child.listing.as_deref(), Some(id(19996).as_str()));
    assert_eq!(child.listing_revision, Some(1));
    assert_eq!(child.quantity.to_string(), "150");
    assert_eq!(child.book_cost.to_string(), "10010");
    assert!(!child.position_booked);
    assert_eq!(i.trades, original);
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn pure_cash_merger_freezes_a_confirmable_receivable_without_cash_booking() {
    let mut i = inputs();
    i.trades.truncate(1);
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("2".parse().unwrap());
    action.terms.successor_instrument = None;
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("pure cash merger should be reviewable as a receivable");
    assert!(matches!(
        &candidate.proposal,
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            kind: CorporateActionKind::MergerAcquisition,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: Some(cash),
            successor_position: None,
            ..
        } if settled_quantity_after.to_string() == "0"
            && book_cost_after.to_string() == "0"
            && cash.to_string() == "200"
    ));
    i.records.push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    let receivable = &report.merger_cash_receivables[0];
    assert_eq!(receivable.amount.to_string(), "200");
    assert_eq!(receivable.book_cost.to_string(), "10010");
    assert!(!receivable.receivable_confirmed);
    assert!(!receivable.cash_booked);
    assert!(report.successor_positions.is_empty());
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn same_currency_merger_cash_withholding_freezes_exact_gross_tax_and_net_receivable() {
    let mut pure_cash = inputs();
    pure_cash.trades.truncate(1);
    let action = &mut pure_cash.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("2".parse().unwrap());
    action.terms.successor_instrument = None;
    let mut pure_details = details(DAY + 50);
    pure_details.payable_ms = Some(DAY + 60);
    pure_details.withholding_tax = Some("15".parse().unwrap());
    let (missing_jurisdiction, missing_candidate) = preview(&request(), &pure_cash, &id(19101), &pure_details).unwrap();
    assert!(missing_candidate.is_none());
    assert_eq!(missing_jurisdiction.issue.as_deref(), Some("merger_cash_withholding_tax_jurisdiction_missing"));
    pure_details.withholding_tax_jurisdiction = Some("US".into());
    let (_, candidate) = preview(&request(), &pure_cash, &id(19101), &pure_details).unwrap();
    let candidate = candidate.expect("same-currency net merger cash should be reviewable");
    assert_eq!(candidate.version, MERGER_CASH_TAX_JURISDICTION_VERSION);
    assert_eq!(candidate.cash_gross.unwrap().to_string(), "200");
    assert_eq!(candidate.cash_tax.unwrap().to_string(), "15");
    assert_eq!(candidate.cash_net.unwrap().to_string(), "185");
    pure_cash
        .records
        .push(apply(&pure_cash, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &pure_cash).unwrap();
    assert_eq!(report.merger_cash_receivables[0].amount.to_string(), "185");
    assert_eq!(report.merger_cash_receivables[0].book_cost.to_string(), "10010");
    assert_eq!(report.merger_cash_receivables[0].withholding_tax_jurisdiction.as_deref(), Some("US"));
    assert!(!report.writes_trades_or_cash);

    let mut mixed = inputs();
    mixed.trades.truncate(1);
    let action = &mut mixed.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    let mut mixed_details = details(DAY + 50);
    mixed_details.payable_ms = Some(DAY + 60);
    mixed_details.withholding_tax = Some("7".parse().unwrap());
    mixed_details.withholding_tax_jurisdiction = Some("CA".into());
    mixed_details.successor_cost_numerator = Some("4".parse().unwrap());
    mixed_details.successor_cost_denominator = Some("5".parse().unwrap());
    mixed_details.successor_listing = Some(id(19996));
    mixed_details.successor_listing_revision = Some(1);
    let (_, candidate) = preview(&request(), &mixed, &id(19101), &mixed_details).unwrap();
    let candidate = candidate.expect("mixed merger net cash should be reviewable");
    assert_eq!(candidate.cash_gross.unwrap().to_string(), "100");
    assert_eq!(candidate.cash_tax.unwrap().to_string(), "7");
    assert_eq!(candidate.cash_net.unwrap().to_string(), "93");
    mixed
        .records
        .push(apply(&mixed, &command(&candidate, 1), &human()).unwrap());
    let report = replay(&later, &mixed).unwrap();
    assert_eq!(report.merger_cash_receivables[0].amount.to_string(), "93");
    assert_eq!(report.merger_cash_receivables[0].book_cost.to_string(), "2002");
    assert_eq!(report.merger_cash_receivables[0].withholding_tax_jurisdiction.as_deref(), Some("CA"));
    assert_eq!(report.successor_positions[0].book_cost.to_string(), "8008");

    let mut overtax = pure_cash.clone();
    overtax.records.clear();
    pure_details.withholding_tax = Some("200".parse().unwrap());
    let (rejected, candidate) = preview(&request(), &overtax, &id(19101), &pure_details).unwrap();
    assert!(candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("merger_cash_withholding_tax_invalid"));

    let mut invalid_jurisdiction = details(DAY + 50);
    invalid_jurisdiction.payable_ms = Some(DAY + 60);
    invalid_jurisdiction.withholding_tax = Some("15".parse().unwrap());
    invalid_jurisdiction.withholding_tax_jurisdiction = Some("USA".into());
    let (rejected, candidate) = preview(&request(), &overtax, &id(19101), &invalid_jurisdiction).unwrap();
    assert!(candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("merger_cash_withholding_tax_jurisdiction_invalid"));

    let mut zero_tax = details(DAY + 50);
    zero_tax.payable_ms = Some(DAY + 60);
    zero_tax.withholding_tax = Some("0".parse().unwrap());
    zero_tax.withholding_tax_jurisdiction = Some("US".into());
    let (rejected, candidate) = preview(&request(), &pure_cash, &id(19101), &zero_tax).unwrap();
    assert!(candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("merger_cash_withholding_tax_jurisdiction_unexpected"));
}

#[test]
fn frozen_legacy_merger_tax_record_without_jurisdiction_replays_read_only() {
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("2".parse().unwrap());
    action.terms.successor_instrument = None;
    let mut current_details = details(DAY + 50);
    current_details.payable_ms = Some(DAY + 60);
    current_details.withholding_tax = Some("15".parse().unwrap());
    current_details.withholding_tax_jurisdiction = Some("US".into());
    let mut legacy = preview(&request(), &input, &id(19101), &current_details).unwrap().1.unwrap();
    legacy.version = MERGER_VERSION.into();
    legacy.details.withholding_tax_jurisdiction = None;
    let source = fingerprint(&(MERGER_VERSION, &legacy.request.scope, &legacy.observations, &legacy.details, &legacy.before));
    let CorporateActionProposal::Proposal { source_fingerprint, .. } = &mut legacy.proposal else { panic!("legacy cash proposal required") };
    *source_fingerprint = source;
    let command = command(&legacy, 91);
    let record = ActionRecord {
        id: command.id.clone(), scope: command.request.scope.clone(), operator: command.request.scope.context.owner.clone(), recorded_ms: command.recorded_ms,
        body: ActionRecordBody::Apply { candidate: Box::new(legacy), review: Box::new(command.review.clone()), authorization: Box::new(command.authorization.clone()) },
    };
    assert!(record_valid(&record));
    validate_applied_record(&input, &command, &record, &human()).unwrap();
    input.records.push(record);
    let mut later = request(); later.known_ms = DAY + 600;
    let report = replay(&later, &input).unwrap();
    assert_eq!(report.merger_cash_receivables[0].withholding_tax_jurisdiction, None);
    assert_eq!(report.merger_cash_receivables[0].amount.to_string(), "185");
}

#[test]
fn fractional_stock_merger_uses_a_separate_cash_in_lieu_rate_without_a_synthetic_sale() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.trades[0].quantity = "101".parse().unwrap();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = None;
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_cost_numerator = Some("1".parse().unwrap());
    confirmed.successor_cost_denominator = Some("2".parse().unwrap());
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("fractional successor with an explicit cash-in-lieu rate should be reviewable");
    assert_eq!(candidate.version, MERGER_FRACTIONAL_CASH_VERSION);
    assert_eq!(candidate.cash_gross.unwrap().to_string(), "4");
    assert_eq!(candidate.cash_tax.unwrap().to_string(), "0");
    assert_eq!(candidate.cash_net.unwrap().to_string(), "4");
    let original = i.trades.clone();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    let parent = report.position.unwrap();
    assert_eq!(parent.settled_quantity.to_string(), "0");
    assert_eq!(parent.book_cost.to_string(), "0");
    assert_eq!(report.successor_positions[0].quantity.to_string(), "50");
    assert_eq!(report.successor_positions[0].book_cost.to_string(), "5055");
    assert_eq!(report.merger_cash_receivables[0].amount.to_string(), "4");
    assert_eq!(report.merger_cash_receivables[0].book_cost.to_string(), "5055");
    assert!(!report.writes_trades_or_cash);
    assert_eq!(i.trades, original);
}

#[test]
fn cash_plus_stock_merger_can_add_fractional_cash_in_lieu_to_the_same_receivable() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.trades[0].quantity = "101".parse().unwrap();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_cost_numerator = Some("1".parse().unwrap());
    confirmed.successor_cost_denominator = Some("2".parse().unwrap());
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("mixed cash and fractional cash-in-lieu should be reviewable");
    assert_eq!(candidate.version, MERGER_FRACTIONAL_CASH_VERSION);
    assert_eq!(candidate.cash_gross.unwrap().to_string(), "105");
    assert_eq!(candidate.cash_tax.unwrap().to_string(), "0");
    assert_eq!(candidate.cash_net.unwrap().to_string(), "105");
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    assert_eq!(report.successor_positions[0].quantity.to_string(), "50");
    assert_eq!(report.successor_positions[0].book_cost.to_string(), "5055");
    assert_eq!(report.merger_cash_receivables[0].amount.to_string(), "105");
    assert_eq!(report.merger_cash_receivables[0].book_cost.to_string(), "5055");
    assert!(!report.writes_trades_or_cash);
}

#[test]
fn cross_currency_stock_merger_with_fractional_cash_in_lieu_freezes_eur_successor_and_usd_receivable() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.trades[0].quantity = "101".parse().unwrap();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("1".parse().unwrap()); action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap()); action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60); confirmed.successor_cost_numerator = Some("1".parse().unwrap()); confirmed.successor_cost_denominator = Some("2".parse().unwrap());
    confirmed.successor_listing = Some(id(19996)); confirmed.successor_listing_revision = Some(1);
    confirmed.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: id(19910), context_id: id(19911), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    let (rejected, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.unwrap_or_else(|| panic!("cross-currency fractional cash merger should be reviewable: {:?}", rejected.issue));
    assert_eq!(candidate.version, CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION);
    assert_eq!((candidate.cash_gross.unwrap().to_string(), candidate.cash_net.unwrap().to_string()), ("105".into(), "105".into()));
    let CorporateActionProposal::Proposal { successor_position: Some(successor), cash_entitlement: Some(cash), .. } = &candidate.proposal else { panic!("expected frozen successor and receivable"); };
    assert_eq!((successor.quantity.to_string(), successor.book_cost.to_string(), successor.source_book_cost.as_ref().unwrap().to_string(), successor.cost_currency.as_deref(), cash.to_string()), ("50".into(), "4549.5".into(), "5055".into(), Some("EUR"), "105".into()));
    let mut tax = confirmed.clone();
    tax.withholding_tax = Some("5".parse().unwrap()); tax.withholding_tax_jurisdiction = Some("US".into());
    let candidate = preview(&request(), &i, &id(19101), &tax).unwrap().1.expect("cross-currency fractional cash tax merger should be reviewable");
    assert_eq!(candidate.version, CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION);
    assert_eq!((candidate.cash_gross.unwrap().to_string(), candidate.cash_tax.unwrap().to_string(), candidate.cash_net.unwrap().to_string()), ("105".into(), "5".into(), "100".into()));
}

#[test]
fn fractional_cash_in_lieu_merger_freezes_positive_tax_jurisdiction_on_the_net_receivable() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.trades[0].quantity = "101".parse().unwrap();
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));

    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_cost_numerator = Some("1".parse().unwrap());
    confirmed.successor_cost_denominator = Some("2".parse().unwrap());
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    confirmed.withholding_tax = Some("5".parse().unwrap());

    let (missing_jurisdiction, missing_candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    assert!(missing_candidate.is_none());
    assert_eq!(missing_jurisdiction.issue.as_deref(), Some("merger_cash_withholding_tax_jurisdiction_missing"));

    confirmed.withholding_tax_jurisdiction = Some("US".into());
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("fractional cash-in-lieu tax with a jurisdiction should be reviewable");
    assert_eq!(candidate.version, MERGER_CASH_TAX_JURISDICTION_VERSION);
    assert_eq!(candidate.cash_gross.unwrap().to_string(), "105");
    assert_eq!(candidate.cash_tax.unwrap().to_string(), "5");
    assert_eq!(candidate.cash_net.unwrap().to_string(), "100");

    let original = i.trades.clone();
    i.records.push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    assert_eq!(report.successor_positions[0].quantity.to_string(), "50");
    assert_eq!(report.successor_positions[0].book_cost.to_string(), "5055");
    assert_eq!(report.merger_cash_receivables[0].amount.to_string(), "100");
    assert_eq!(report.merger_cash_receivables[0].withholding_tax_jurisdiction.as_deref(), Some("US"));
    assert!(!report.writes_trades_or_cash);
    assert_eq!(i.trades, original);

    let mut invalid = confirmed.clone();
    invalid.withholding_tax_jurisdiction = Some("USA".into());
    let (rejected, candidate) = preview(&request(), &i, &id(19101), &invalid).unwrap();
    assert!(candidate.is_none());
    assert_eq!(rejected.issue.as_deref(), Some("merger_cash_withholding_tax_jurisdiction_invalid"));
}

#[test]
fn frozen_legacy_fractional_merger_tax_without_jurisdiction_replays_read_only() {
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    let mut current_details = details(DAY + 50);
    current_details.payable_ms = Some(DAY + 60);
    current_details.successor_cost_numerator = Some("1".parse().unwrap());
    current_details.successor_cost_denominator = Some("2".parse().unwrap());
    current_details.successor_listing = Some(id(19996));
    current_details.successor_listing_revision = Some(1);
    current_details.withholding_tax = Some("5".parse().unwrap());
    current_details.withholding_tax_jurisdiction = Some("US".into());
    let mut legacy = preview(&request(), &input, &id(19101), &current_details).unwrap().1.unwrap();
    legacy.version = MERGER_FRACTIONAL_CASH_VERSION.into();
    legacy.details.withholding_tax_jurisdiction = None;
    let source = fingerprint(&(MERGER_FRACTIONAL_CASH_VERSION, &legacy.request.scope, &legacy.observations, &legacy.details, &legacy.before));
    let CorporateActionProposal::Proposal { source_fingerprint, .. } = &mut legacy.proposal else { panic!("legacy fractional cash proposal required") };
    *source_fingerprint = source;
    let command = command(&legacy, 92);
    let record = ActionRecord {
        id: command.id.clone(), scope: command.request.scope.clone(), operator: command.request.scope.context.owner.clone(), recorded_ms: command.recorded_ms,
        body: ActionRecordBody::Apply { candidate: Box::new(legacy), review: Box::new(command.review.clone()), authorization: Box::new(command.authorization.clone()) },
    };
    assert!(record_valid(&record));
    validate_applied_record(&input, &command, &record, &human()).unwrap();
    input.records.push(record);
    let mut later = request(); later.known_ms = DAY + 600;
    let report = replay(&later, &input).unwrap();
    assert_eq!(report.successor_positions[0].quantity.to_string(), "50");
    assert_eq!(report.merger_cash_receivables[0].amount.to_string(), "100");
    assert_eq!(report.merger_cash_receivables[0].withholding_tax_jurisdiction, None);
}

#[test]
fn cash_plus_stock_merger_freezes_successor_and_cash_receivable_without_a_trade() {
    let mut i = inputs();
    i.trades.truncate(1);
    let action = &mut i.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_cost_numerator = Some("4".parse().unwrap());
    confirmed.successor_cost_denominator = Some("5".parse().unwrap());
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let (_, candidate) = preview(&request(), &i, &id(19101), &confirmed).unwrap();
    let candidate = candidate.expect("exact mixed merger should be reviewable");
    assert!(matches!(
        &candidate.proposal,
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            kind: CorporateActionKind::MergerAcquisition,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: Some(cash),
            successor_position: Some(child),
            ..
        } if settled_quantity_after.to_string() == "0"
            && book_cost_after.to_string() == "0"
            && cash.to_string() == "100"
            && child.quantity.to_string() == "150"
            && child.book_cost.to_string() == "8008"
    ));
    let original = i.trades.clone();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    let parent = report.position.unwrap();
    assert_eq!(parent.settled_quantity.to_string(), "0");
    assert_eq!(parent.book_cost.to_string(), "0");
    assert_eq!(report.successor_positions[0].book_cost.to_string(), "8008");
    assert_eq!(report.merger_cash_receivables.len(), 1);
    let receivable = &report.merger_cash_receivables[0];
    assert_eq!(receivable.amount.to_string(), "100");
    assert_eq!(receivable.book_cost.to_string(), "2002");
    assert!(!receivable.receivable_confirmed);
    assert!(!receivable.cash_booked);
    assert!(report.dividends.is_empty());
    assert_eq!(i.trades, original);
    assert!(!report.writes_trades_or_cash);

    let confirmation = ConfirmMergerCashReceivable {
        id: id(19640),
        request: later.clone(),
        application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(receivable),
        recorded_ms: DAY + 601,
        evidence: "synthetic confirmed exact merger cash receivable".into(),
    };
    assert!(confirm_merger_cash_receivable(&i, &confirmation, &ProjectionActor::Automated).is_err());
    let record = confirm_merger_cash_receivable(&i, &confirmation, &human()).unwrap();
    i.records.push(record.clone());
    later.known_ms = DAY + 610;
    let confirmed = replay(&later, &i).unwrap();
    assert!(confirmed.merger_cash_receivables[0].receivable_confirmed);
    assert!(!confirmed.merger_cash_receivables[0].cash_booked);
    i.records.push(ActionRecord {
        id: id(19642), scope: later.scope.clone(), operator: later.scope.context.owner.clone(), recorded_ms: DAY + 611,
        body: ActionRecordBody::BindMergerCashReceivableCash { application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&confirmed.merger_cash_receivables[0]), cash_root: id(19643), evidence: "synthetic existing cash root binding".into() },
    });
    later.known_ms = DAY + 612;
    assert!(replay(&later, &i).unwrap().merger_cash_receivables[0].cash_booked);
    i.records.push(ActionRecord { id: id(19644), scope: later.scope.clone(), operator: later.scope.context.owner.clone(), recorded_ms: DAY + 613, body: ActionRecordBody::RevokeMergerCashReceivableCashBinding { target: id(19642), reason: "synthetic cash binding correction".into() } });
    later.known_ms = DAY + 614;
    assert!(!replay(&later, &i).unwrap().merger_cash_receivables[0].cash_booked);
    let revocation = RevokeMergerCashReceivable {
        id: id(19641),
        request: later.clone(),
        target: record.id,
        recorded_ms: DAY + 615,
        reason: "synthetic custodian correction".into(),
    };
    i.records
        .push(revoke_merger_cash_receivable(&i, &revocation, &human()).unwrap());
    later.known_ms = DAY + 620;
    assert!(!replay(&later, &i).unwrap().merger_cash_receivables[0].receivable_confirmed);
}

#[test]
fn merger_mixed_cash_fractional_successor_and_later_parent_trade_fail_closed() {
    let merger_inputs = || {
        let mut i = inputs();
        let action = &mut i.observations[0];
        action.kind = CorporateActionKind::MergerAcquisition;
        action.terms.ratio_numerator = Some("3".parse().unwrap());
        action.terms.ratio_denominator = Some("2".parse().unwrap());
        action.terms.successor_instrument = Some(id(19997));
        i
    };

    let mut mixed = merger_inputs();
    mixed.trades.truncate(1);
    mixed.observations[0].terms.cash_per_unit = Some("1".parse().unwrap());
    let (report, candidate) = preview(&request(), &mixed, &id(19101), &details(DAY + 50)).unwrap();
    assert!(candidate.is_none());
    assert_eq!(
        report.issue.as_deref(),
        Some("merger_cash_payment_date_missing")
    );

    let mut fractional = merger_inputs();
    fractional.trades.truncate(1);
    fractional.observations[0].terms.ratio_numerator = Some("1".parse().unwrap());
    fractional.observations[0].terms.ratio_denominator = Some("3".parse().unwrap());
    let (report, candidate) =
        preview(&request(), &fractional, &id(19101), &details(DAY + 50)).unwrap();
    assert!(candidate.is_none());
    assert_eq!(report.issue.as_deref(), Some("merger_ratio_not_exact"));

    let mut later_trade = merger_inputs();
    let mut confirmed = details(DAY + 50);
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let candidate = preview(&request(), &later_trade, &id(19101), &confirmed)
        .unwrap()
        .1
        .unwrap();
    later_trade
        .records
        .push(apply(&later_trade, &command(&candidate, 1), &human()).unwrap());
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &later_trade).unwrap();
    assert_eq!(report.status, CostStatus::Blocked);
    assert_eq!(report.issue.as_deref(), Some("position_replay_failed"));
    assert!(report.position.is_none());
    assert!(report.successor_positions.is_empty());
}

#[test]
fn successor_listing_identity_is_required_and_frozen_for_new_multi_security_actions() {
    for kind in [CorporateActionKind::SpinOff, CorporateActionKind::MergerAcquisition] {
        let mut i = inputs();
        i.trades.truncate(1);
        i.observations[0].kind = kind;
        i.observations[0].terms.ratio_numerator = Some("1".parse().unwrap());
        i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
        i.observations[0].terms.successor_instrument = Some(id(19997));
        let mut d = details(DAY + 50);
        if kind == CorporateActionKind::SpinOff {
            d.successor_cost_numerator = Some("1".parse().unwrap());
            d.successor_cost_denominator = Some("5".parse().unwrap());
        }
        let (missing, candidate) = preview(&request(), &i, &id(19101), &d).unwrap();
        assert!(candidate.is_none());
        assert_eq!(
            missing.issue.as_deref(),
            Some("successor_listing_identity_missing")
        );

        d.successor_listing = Some(id(19996));
        let (partial, candidate) = preview(&request(), &i, &id(19101), &d).unwrap();
        assert!(candidate.is_none());
        assert_eq!(
            partial.issue.as_deref(),
            Some("successor_listing_identity_missing")
        );

        d.successor_listing_revision = Some(1);
        let candidate = preview(&request(), &i, &id(19101), &d)
            .unwrap()
            .1
            .expect("complete successor listing identity should be frozen");
        assert_eq!(candidate.version, SUCCESSOR_IDENTITY_VERSION);
    }
}

#[test]
fn frozen_legacy_merger_record_replays_but_cannot_be_created_as_a_new_command() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.trades[0].execution_price = "99".parse().unwrap();
    i.trades[0].fee = "0".parse().unwrap();
    i.observations[0].kind = CorporateActionKind::MergerAcquisition;
    i.observations[0].terms.ratio_numerator = Some("3".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    i.observations[0].terms.successor_instrument = Some(id(19997));

    let mut current_details = details(DAY + 50);
    current_details.successor_listing = Some(id(19996));
    current_details.successor_listing_revision = Some(1);
    let mut legacy = preview(&request(), &i, &id(19101), &current_details)
        .unwrap()
        .1
        .unwrap();
    legacy.version = MERGER_VERSION.into();
    legacy.details.successor_listing = None;
    legacy.details.successor_listing_revision = None;
    let source = nanfeng_core::research::fingerprint(&(
        MERGER_VERSION,
        &legacy.request.scope,
        &legacy.observations,
        &legacy.details,
        &legacy.before,
    ));
    let nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
        successor_position: Some(successor),
        source_fingerprint,
        ..
    } = &mut legacy.proposal
    else {
        panic!("legacy successor proposal required")
    };
    successor.listing = None;
    successor.listing_revision = None;
    *source_fingerprint = source;

    let cmd = command(&legacy, 1);
    assert_eq!(apply(&i, &cmd, &human()), Err(ActionError::Stale));
    let record = ActionRecord {
        id: cmd.id.clone(),
        scope: cmd.request.scope.clone(),
        operator: cmd.request.scope.context.owner.clone(),
        recorded_ms: cmd.recorded_ms,
        body: ActionRecordBody::Apply {
            candidate: Box::new(legacy),
            review: Box::new(cmd.review.clone()),
            authorization: Box::new(cmd.authorization.clone()),
        },
    };
    assert!(record_valid(&record));
    validate_applied_record(&i, &cmd, &record, &human()).unwrap();
    i.records.push(record);
    let mut later = request();
    later.known_ms = DAY + 600;
    let report = replay(&later, &i).unwrap();
    assert_eq!(report.status, CostStatus::Ready, "{:?}", report.issue);
    assert!(report.successor_positions[0].listing.is_none());
    assert_eq!(
        report.position.unwrap().settled_quantity.to_string(),
        "0"
    );
}

#[test]
fn human_successor_delivery_is_append_only_reversible_and_never_fabricates_a_trade() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.observations[0].kind = CorporateActionKind::MergerAcquisition;
    i.observations[0].terms.ratio_numerator = Some("3".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    i.observations[0].terms.successor_instrument = Some(id(19997));
    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = preview(&request(), &i, &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());

    let mut later = request();
    later.known_ms = DAY + 600;
    let before = replay(&later, &i).unwrap();
    let entitlement = before.successor_positions[0].clone();
    assert!(!entitlement.position_booked);
    let delivery = DeliverSuccessorPosition {
        id: id(19601),
        request: later.clone(),
        application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement),
        recorded_ms: DAY + 601,
        evidence: "synthetic custodian confirmation of exact successor delivery".into(),
    };
    assert!(deliver_successor_position(&i, &delivery, &ProjectionActor::Automated).is_err());
    let record = deliver_successor_position(&i, &delivery, &human()).unwrap();
    i.records.push(record.clone());
    later.known_ms = DAY + 610;
    let delivered = replay(&later, &i).unwrap();
    assert!(delivered.successor_positions[0].position_booked);
    assert_eq!(i.trades.len(), 1);
    assert!(!delivered.writes_trades_or_cash);

    let revocation = RevokeSuccessorPositionDelivery {
        id: id(19602),
        request: request(),
        target: record.id,
        recorded_ms: DAY + 602,
        reason: "synthetic custodian correction".into(),
    };
    i.records
        .push(revoke_successor_position_delivery(&i, &revocation, &human()).unwrap());
    assert!(!replay(&later, &i).unwrap().successor_positions[0].position_booked);

    let mut forged = delivery;
    forged.id = id(19603);
    forged.expected_entitlement_fingerprint = id(1);
    assert!(deliver_successor_position(&i, &forged, &human()).is_err());
}

#[test]
fn cross_currency_stock_plus_cash_merger_freezes_usd_net_receivable_tax() {
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.successor_instrument = Some(id(20000));
    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.successor_cost_numerator = Some("4".parse().unwrap());
    confirmed.successor_cost_denominator = Some("5".parse().unwrap());
    confirmed.successor_listing = Some(id(19993));
    confirmed.successor_listing_revision = Some(1);
    confirmed.withholding_tax = Some("7".parse().unwrap());
    confirmed.withholding_tax_jurisdiction = Some("US".into());
    confirmed.successor_fx = Some(SuccessorFxProof {
        base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(),
        observation_id: id(19890), context_id: id(19891), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000,
    });
    let (rejected, candidate) = preview(&request(), &input, &id(19101), &confirmed).unwrap();
    let candidate = candidate.unwrap_or_else(|| panic!("cross-currency stock-plus-cash tax merger should be reviewable: {:?}", rejected.issue));
    assert_eq!(candidate.version, CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION);
    assert!(matches!(
        &candidate.proposal,
        CorporateActionProposal::Proposal { cash_entitlement: Some(cash), successor_position: Some(successor), .. }
            if cash.to_string() == "93"
                && successor.quantity.to_string() == "150"
                && successor.book_cost.to_string() == "7207.2"
                && successor.source_book_cost.as_ref().unwrap().to_string() == "8008"
                && successor.cost_currency.as_deref() == Some("EUR")
    ));
    let mut missing_jurisdiction = confirmed.clone();
    missing_jurisdiction.withholding_tax_jurisdiction = None;
    assert!(preview(&request(), &input, &id(19101), &missing_jurisdiction).unwrap().1.is_none());
}

#[test]
fn delivered_successor_entitlement_replays_as_a_target_listing_position_without_a_trade() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.observations[0].kind = CorporateActionKind::MergerAcquisition;
    i.observations[0].terms.ratio_numerator = Some("3".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    i.observations[0].terms.successor_instrument = Some(id(19997));
    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = preview(&request(), &i, &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut parent_query = request();
    parent_query.known_ms = DAY + 600;
    let entitlement = replay(&parent_query, &i).unwrap().successor_positions[0].clone();
    let delivery = DeliverSuccessorPosition {
        id: id(19605),
        request: parent_query.clone(),
        application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement),
        recorded_ms: DAY + 601,
        evidence: "synthetic confirmed successor delivery".into(),
    };
    i.records
        .push(deliver_successor_position(&i, &delivery, &human()).unwrap());
    parent_query.known_ms = DAY + 610;

    let target = SuccessorPositionRequest {
        context: parent_query.scope.context.clone(),
        catalog: id(19000),
        instrument: id(19997),
        listing: id(19996),
        listing_revision: 1,
        business_ms: DAY + 250,
        known_ms: DAY + 610,
    };
    let view = replay_successor_position(&target, &[replay(&parent_query, &i).unwrap()]).unwrap();
    assert_eq!(view.status, CostStatus::Ready, "{:?}", view.issue);
    let position = view.position.unwrap();
    assert_eq!(position.settled_quantity.to_string(), "150");
    assert_eq!(position.book_cost.to_string(), "10010");
    assert_eq!(position.average_cost.unwrap().to_string(), "66.7333333333333333");
    assert_eq!(position.realized_pnl.to_string(), "0");
    assert_eq!(i.trades.len(), 1);
}

#[test]
fn target_listing_trade_replays_after_delivered_successor_opening_without_synthetic_buy() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.observations[0].kind = CorporateActionKind::MergerAcquisition;
    i.observations[0].terms.ratio_numerator = Some("3".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    i.observations[0].terms.successor_instrument = Some(id(19997));
    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = preview(&request(), &i, &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut parent_query = request();
    parent_query.known_ms = DAY + 600;
    let entitlement = replay(&parent_query, &i).unwrap().successor_positions[0].clone();
    let delivery = DeliverSuccessorPosition {
        id: id(19606),
        request: parent_query.clone(),
        application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement),
        recorded_ms: DAY + 601,
        evidence: "synthetic confirmed successor delivery".into(),
    };
    i.records
        .push(deliver_successor_position(&i, &delivery, &human()).unwrap());
    parent_query.known_ms = DAY + 610;
    let target = SuccessorPositionRequest {
        context: parent_query.scope.context.clone(),
        catalog: id(19000),
        instrument: id(19997),
        listing: id(19996),
        listing_revision: 1,
        business_ms: DAY + 250,
        known_ms: DAY + 610,
    };
    let mut sale = trade(99, TradeSide::Sell, "150", "80", DAY + 100);
    sale.instrument = id(19997);
    sale.listing = id(19996);
    sale.listing_revision = 1;
    sale.fee = "0".parse().unwrap();
    sale.tax = "0".parse().unwrap();
    let report = replay(&parent_query, &i).unwrap();
    let view = replay_successor_position_with_trades(&target, std::slice::from_ref(&report), std::slice::from_ref(&sale)).unwrap();
    assert_eq!(view.status, CostStatus::Ready, "{:?}", view.issue);
    let position = view.position.unwrap();
    assert_eq!(position.settled_quantity.to_string(), "0");
    assert_eq!(position.book_cost.to_string(), "0");
    assert!(position.average_cost.is_none());
    assert_eq!(position.realized_pnl.to_string(), "1990");
}

#[test]
fn reversed_target_listing_trade_restores_delivered_opening_without_a_synthetic_trade() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.observations[0].kind = CorporateActionKind::MergerAcquisition;
    i.observations[0].terms.ratio_numerator = Some("3".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    i.observations[0].terms.successor_instrument = Some(id(19997));
    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = preview(&request(), &i, &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut parent_query = request();
    parent_query.known_ms = DAY + 600;
    let entitlement = replay(&parent_query, &i).unwrap().successor_positions[0].clone();
    let delivery = DeliverSuccessorPosition {
        id: id(19607),
        request: parent_query.clone(),
        application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement),
        recorded_ms: DAY + 601,
        evidence: "synthetic confirmed successor delivery".into(),
    };
    i.records
        .push(deliver_successor_position(&i, &delivery, &human()).unwrap());
    parent_query.known_ms = DAY + 610;
    let target = SuccessorPositionRequest {
        context: parent_query.scope.context.clone(),
        catalog: id(19000),
        instrument: id(19997),
        listing: id(19996),
        listing_revision: 1,
        business_ms: DAY + 250,
        known_ms: DAY + 610,
    };
    let mut sale = trade(100, TradeSide::Sell, "150", "80", DAY + 100);
    sale.instrument = id(19997);
    sale.listing = id(19996);
    sale.listing_revision = 1;
    sale.fee = "0".parse().unwrap();
    sale.tax = "0".parse().unwrap();
    let mut reversal = sale.clone();
    reversal.id = id(19700);
    reversal.dedup_id = "synthetic-successor-sale-reversal".into();
    reversal.recorded_ms += 1;
    reversal.reverses = Some(sale.id.clone());
    let report = replay(&parent_query, &i).unwrap();
    let view = replay_successor_position_with_trades(&target, &[report], &[sale, reversal]).unwrap();
    assert_eq!(view.status, CostStatus::Ready, "{:?}", view.issue);
    let position = view.position.unwrap();
    assert_eq!(position.settled_quantity.to_string(), "150");
    assert_eq!(position.book_cost.to_string(), "10010");
    assert_eq!(position.realized_pnl.to_string(), "0");
}

#[test]
fn partial_target_listing_sale_and_later_buy_replay_exact_cost_and_net_pnl() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.trades[0].execution_price = "99".parse().unwrap();
    i.trades[0].fee = "0".parse().unwrap();
    i.observations[0].kind = CorporateActionKind::MergerAcquisition;
    i.observations[0].terms.ratio_numerator = Some("3".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    i.observations[0].terms.successor_instrument = Some(id(19997));
    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = preview(&request(), &i, &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut parent_query = request();
    parent_query.known_ms = DAY + 600;
    let entitlement = replay(&parent_query, &i).unwrap().successor_positions[0].clone();
    let delivery = DeliverSuccessorPosition {
        id: id(19608),
        request: parent_query.clone(),
        application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement),
        recorded_ms: DAY + 601,
        evidence: "synthetic confirmed successor delivery".into(),
    };
    i.records
        .push(deliver_successor_position(&i, &delivery, &human()).unwrap());
    parent_query.known_ms = DAY + 610;
    let target = SuccessorPositionRequest {
        context: parent_query.scope.context.clone(),
        catalog: id(19000),
        instrument: id(19997),
        listing: id(19996),
        listing_revision: 1,
        business_ms: DAY + 250,
        known_ms: DAY + 610,
    };
    let mut sale = trade(101, TradeSide::Sell, "60", "80", DAY + 100);
    sale.instrument = id(19997);
    sale.listing = id(19996);
    sale.listing_revision = 1;
    sale.fee = "1".parse().unwrap();
    sale.tax = "1".parse().unwrap();
    let report = replay(&parent_query, &i).unwrap();
    let view = replay_successor_position_with_trades(&target, std::slice::from_ref(&report), std::slice::from_ref(&sale)).unwrap();
    assert_eq!(view.status, CostStatus::Ready, "{:?}", view.issue);
    let position = view.position.unwrap();
    assert_eq!(position.settled_quantity.to_string(), "90");
    assert_eq!(position.book_cost.to_string(), "5940");
    assert_eq!(position.average_cost.unwrap().to_string(), "66");
    assert_eq!(position.realized_pnl.to_string(), "838");

    let mut buy = trade(103, TradeSide::Buy, "30", "69", DAY + 110);
    buy.instrument = id(19997);
    buy.listing = id(19996);
    buy.listing_revision = 1;
    buy.fee = "0".parse().unwrap();
    buy.tax = "0".parse().unwrap();
    let view = replay_successor_position_with_trades(&target, &[report], &[sale, buy]).unwrap();
    let position = view.position.unwrap();
    assert_eq!(position.settled_quantity.to_string(), "120");
    assert_eq!(position.book_cost.to_string(), "8010");
    assert_eq!(position.average_cost.unwrap().to_string(), "66.75");
    assert_eq!(position.realized_pnl.to_string(), "838");
}

#[test]
fn delivered_successor_position_replays_a_later_target_split_without_a_synthetic_buy() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.observations[0].kind = CorporateActionKind::MergerAcquisition;
    i.observations[0].terms.ratio_numerator = Some("3".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    i.observations[0].terms.successor_instrument = Some(id(19997));
    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = preview(&request(), &i, &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut parent_query = request();
    parent_query.known_ms = DAY + 600;
    let entitlement = replay(&parent_query, &i).unwrap().successor_positions[0].clone();
    let delivery = DeliverSuccessorPosition {
        id: id(19610),
        request: parent_query.clone(),
        application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement),
        recorded_ms: DAY + 601,
        evidence: "synthetic confirmed successor delivery".into(),
    };
    i.records
        .push(deliver_successor_position(&i, &delivery, &human()).unwrap());
    parent_query.known_ms = DAY + 610;
    let target = SuccessorPositionRequest {
        context: parent_query.scope.context.clone(),
        catalog: id(19000),
        instrument: id(19997),
        listing: id(19996),
        listing_revision: 1,
        business_ms: DAY + 250,
        known_ms: DAY + 610,
    };
    let split = SuccessorPositionEffect {
        id: id(19800),
        effective_ms: DAY + 100,
        numerator: "2".parse().unwrap(),
        denominator: "1".parse().unwrap(),
    };
    let report = replay(&parent_query, &i).unwrap();
    let view = replay_successor_position_with_trades_and_effects(&target, std::slice::from_ref(&report), &[], std::slice::from_ref(&split)).unwrap();
    let position = view.position.unwrap();
    assert_eq!(position.settled_quantity.to_string(), "300");
    assert_eq!(position.book_cost.to_string(), "10010");
    assert_eq!(position.average_cost.unwrap().to_string(), "33.3666666666666667");
    assert_eq!(position.realized_pnl.to_string(), "0");

    let mut trade = trade(104, TradeSide::Buy, "1", "1", DAY + 110);
    trade.instrument = id(19997);
    trade.listing = id(19996);
    trade.listing_revision = 1;
    let combined = replay_successor_position_with_trades_and_effects(
        &target,
        std::slice::from_ref(&report),
        std::slice::from_ref(&trade),
        std::slice::from_ref(&split),
    )
    .unwrap();
    let position = combined.position.unwrap();
    assert_eq!(position.settled_quantity.to_string(), "301");
    assert_eq!(position.book_cost.to_string(), "10011");
    assert_eq!(position.realized_pnl.to_string(), "0");
}

#[test]
fn delivered_successor_position_replays_settled_trades_then_a_split_then_later_trade() {
    let mut i = inputs();
    i.trades.truncate(1);
    i.trades[0].execution_price = "99".parse().unwrap();
    i.trades[0].fee = "0".parse().unwrap();
    i.observations[0].kind = CorporateActionKind::MergerAcquisition;
    i.observations[0].terms.ratio_numerator = Some("3".parse().unwrap());
    i.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    i.observations[0].terms.successor_instrument = Some(id(19997));
    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = preview(&request(), &i, &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    i.records
        .push(apply(&i, &command(&candidate, 1), &human()).unwrap());
    let mut parent_query = request();
    parent_query.known_ms = DAY + 600;
    let entitlement = replay(&parent_query, &i).unwrap().successor_positions[0].clone();
    let delivery = DeliverSuccessorPosition {
        id: id(19610),
        request: parent_query.clone(),
        application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement),
        recorded_ms: DAY + 601,
        evidence: "synthetic confirmed successor delivery".into(),
    };
    i.records
        .push(deliver_successor_position(&i, &delivery, &human()).unwrap());
    parent_query.known_ms = DAY + 610;
    let target = SuccessorPositionRequest {
        context: parent_query.scope.context.clone(),
        catalog: id(19000),
        instrument: id(19997),
        listing: id(19996),
        listing_revision: 1,
        business_ms: DAY + 250,
        known_ms: DAY + 610,
    };
    let mut sale = trade(105, TradeSide::Sell, "60", "80", DAY + 80);
    sale.instrument = id(19997);
    sale.listing = id(19996);
    sale.listing_revision = 1;
    sale.fee = "1".parse().unwrap();
    sale.tax = "1".parse().unwrap();
    let split = SuccessorPositionEffect {
        id: id(19801),
        effective_ms: DAY + 100,
        numerator: "2".parse().unwrap(),
        denominator: "1".parse().unwrap(),
    };
    let mut buy = trade(106, TradeSide::Buy, "30", "69", DAY + 110);
    buy.instrument = id(19997);
    buy.listing = id(19996);
    buy.listing_revision = 1;
    let report = replay(&parent_query, &i).unwrap();
    let view = replay_successor_position_with_trades_and_effects(
        &target,
        std::slice::from_ref(&report),
        &[sale.clone(), buy.clone()],
        std::slice::from_ref(&split),
    )
    .unwrap();
    let position = view.position.unwrap();
    assert_eq!(position.settled_quantity.to_string(), "210");
    assert_eq!(position.book_cost.to_string(), "8010");
    assert_eq!(position.average_cost.unwrap().to_string(), "38.1428571428571429");
    assert_eq!(position.realized_pnl.to_string(), "838");

    let mut unsettled = trade(107, TradeSide::Buy, "1", "1", DAY + 99);
    unsettled.instrument = id(19997);
    unsettled.listing = id(19996);
    unsettled.listing_revision = 1;
    assert!(replay_successor_position_with_trades_and_effects(
        &target,
        std::slice::from_ref(&report),
        &[sale.clone(), unsettled],
        std::slice::from_ref(&split),
    )
    .is_err());

    let mut same_time = trade(108, TradeSide::Buy, "1", "1", DAY + 100);
    same_time.instrument = id(19997);
    same_time.listing = id(19996);
    same_time.listing_revision = 1;
    assert!(replay_successor_position_with_trades_and_effects(
        &target,
        std::slice::from_ref(&report),
        &[sale, same_time],
        std::slice::from_ref(&split),
    )
    .is_err());
}

#[test]
fn missing_scope_fractional_units_and_source_conflict_are_explicit() {
    for case in [
        "history",
        "unit",
        "currency",
        "date",
        "unconfirmed",
        "fraction",
        "conflict",
        "unknown",
        "duplicate",
    ] {
        let mut i = inputs();
        let mut q = request();
        let mut d = details(DAY + 50);
        match case {
            "history" => q.scope.history = None,
            "unit" => d.unit = "adr_unit".into(),
            "currency" => d.currency = "EUR".into(),
            "date" => d.entitlement_ms += 1,
            "unconfirmed" => d.confirmed = false,
            "fraction" => {
                i.observations[0].kind = CorporateActionKind::ReverseSplit;
                i.observations[0].terms.ratio_numerator = Some("1".parse().unwrap());
                i.observations[0].terms.ratio_denominator = Some("3".parse().unwrap());
            }
            "conflict" => {
                let mut a = i.observations[0].clone();
                a.id = id(19199);
                a.terms.ratio_numerator = Some("3".parse().unwrap());
                i.observations.push(a);
            }
            "unknown" => i.observations[0].state = CorporateActionState::Unknown,
            _ => i.observations.push(i.observations[0].clone()),
        }
        let (r, c) = preview(&q, &i, &id(19101), &d).unwrap();
        assert!(c.is_none(), "{case}");
        assert_ne!(r.status, CostStatus::Ready, "{case}");
        assert!(r.position.is_none());
    }
}

#[test]
fn human_once_permission_and_append_only_revocation_chains_are_enforced() {
    let mut i = inputs();
    let q = request();
    let c = preview(&q, &i, &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .unwrap();
    let cmd = command(&c, 1);
    assert_eq!(
        apply(&i, &cmd, &ProjectionActor::Automated),
        Err(ActionError::HumanRequired)
    );
    assert_eq!(
        apply(&i, &cmd, &ProjectionActor::Human { user_id: id(999) }),
        Err(ActionError::HumanRequired)
    );
    let mut invalid = cmd.clone();
    invalid.review.supersedes = Some(id(12));
    assert!(apply(&i, &invalid, &human()).is_err());
    i.records.push(apply(&i, &cmd, &human()).unwrap());
    assert!(apply(&i, &cmd, &human()).is_err());
    let revoked = revoke(
        &i,
        &id(19510),
        &cmd.id,
        DAY + 650,
        "explicit synthetic reversal",
        &human(),
    )
    .unwrap();
    i.records.push(revoked.clone());
    assert!(revoke(&i, &id(19511), &cmd.id, DAY + 651, "duplicate", &human()).is_err());
    assert!(
        revoke(
            &i,
            &id(19512),
            &revoked.id,
            DAY + 652,
            "revoke reversal",
            &human()
        )
        .is_err()
    );
    let mut q = q;
    q.known_ms = DAY + 700;
    assert_eq!(replay(&q, &i).unwrap().status, CostStatus::Blocked);
    let c = preview(&q, &i, &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .unwrap();
    let mut again = command(&c, 2);
    again.authorization.id = cmd.authorization.id;
    assert!(apply(&i, &again, &human()).is_err());
    let record = apply(&i, &command(&c, 3), &human()).unwrap();
    i.records.push(record);
    q.known_ms = DAY + 800;
    assert_eq!(replay(&q, &i).unwrap().status, CostStatus::Ready);
}

#[test]
fn later_trade_correction_requires_fresh_review_and_preserves_old_knowledge() {
    let (mut i, old_q) = applied();
    let frozen = replay(&old_q, &i).unwrap();
    let mut reverse = i.trades[0].clone();
    reverse.id = id(19500);
    reverse.dedup_id = "reverse-buy".into();
    reverse.recorded_ms = DAY + 800;
    reverse.reverses = Some(i.trades[0].id.clone());
    let mut fixed = i.trades[0].clone();
    fixed.id = id(19501);
    fixed.dedup_id = "fixed-buy".into();
    fixed.execution_price = "120".parse().unwrap();
    fixed.recorded_ms = DAY + 801;
    i.trades.extend([reverse, fixed]);
    assert_eq!(replay(&old_q, &i).unwrap(), frozen);
    let mut q = old_q;
    q.known_ms = DAY + 900;
    assert_eq!(
        replay(&q, &i).unwrap().issue.as_deref(),
        Some("application_requires_review_after_source_change")
    );
    i.records.push(
        revoke(
            &i,
            &id(19502),
            &id(19401),
            DAY + 901,
            "correction requires review",
            &human(),
        )
        .unwrap(),
    );
    q.known_ms = DAY + 902;
    let c = preview(&q, &i, &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .unwrap();
    i.records
        .push(apply(&i, &command(&c, 2), &human()).unwrap());
    q.known_ms = DAY + 906;
    let p = replay(&q, &i).unwrap().position.unwrap();
    assert_eq!(
        (p.book_cost.to_string(), p.realized_pnl.to_string()),
        ("9608".into(), "-5".into())
    );
}

#[test]
fn unsettled_entitlements_same_time_order_and_ambiguous_units_block_application() {
    for case in [
        "settlement",
        "trade_time",
        "multiple_actions",
        "zero",
        "fractional_trade",
        "listing",
    ] {
        let mut i = inputs();
        match case {
            "settlement" => i.trades[0].settlement_ms = DAY + 51,
            "trade_time" => {
                i.trades[0].trade_ms = DAY + 50;
                i.trades[0].settlement_ms = DAY + 51;
                i.trades[0].recorded_ms = DAY + 52;
            }
            "multiple_actions" => {
                let mut a = i.observations[0].clone();
                a.id = id(19199);
                a.kind = CorporateActionKind::ReverseSplit;
                a.terms.ratio_numerator = Some("1".parse().unwrap());
                a.terms.ratio_denominator = Some("2".parse().unwrap());
                i.observations.push(a);
            }
            "zero" => i.trades[0].quantity = "0".parse().unwrap(),
            "fractional_trade" => i.trades[0].quantity = "100.5".parse().unwrap(),
            _ => i.observations[0].listing_revision = 2,
        }
        assert!(
            preview(&request(), &i, &id(19101), &details(DAY + 50))
                .unwrap()
                .1
                .is_none(),
            "{case}"
        );
    }
}
