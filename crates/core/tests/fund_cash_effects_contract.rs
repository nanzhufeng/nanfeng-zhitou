use nanfeng_core::{
    fund_cash_effects::{FundCashEffectKind, FundCashEffectReason, FundCashEffects, derive},
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind},
};

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn order(n: u32, kind: FundOrderKind) -> FundOrder {
    FundOrder {
        id: id(n),
        owner: id(1),
        account: id(2),
        catalog: id(3),
        fund: id(4),
        currency: "CNY".into(),
        profile_id: None,
        profile_capability: None,
        kind,
        requested_amount: Some("10".parse().unwrap()),
        requested_shares: Some("1".parse().unwrap()),
        estimated_value: Some("999".parse().unwrap()),
        estimate_as_of_ms: Some(1),
        order_date_ms: 1,
        disclosure_date_ms: Some(1),
        source: "fixture".into(),
        source_dedup: n.to_string(),
        source_fingerprint: "a".repeat(64),
        reverses: None,
    }
}

fn confirmation(n: u32, order: &FundOrder) -> FundOrderConfirmation {
    FundOrderConfirmation {
        id: id(n),
        order_id: order.id.clone(),
        confirmed_shares: Some("1".parse().unwrap()),
        confirmed_value: Some("10".parse().unwrap()),
        confirmed_nav: Some("10".parse().unwrap()),
        confirmation_date_ms: i64::from(n),
        nav_date_ms: Some(i64::from(n) - 1),
        disclosure_date_ms: i64::from(n),
        evidence_fingerprint: "b".repeat(64),
        official: true,
        reviewer: None,
    }
}

#[test]
fn confirmed_effects_keep_internal_reinvestment_distinct_from_external_cash() {
    let subscribe = order(10, FundOrderKind::Subscribe);
    let redeem = order(11, FundOrderKind::Redeem);
    let reinvest = order(12, FundOrderKind::ReinvestDividend);
    let pending = order(13, FundOrderKind::CashDividend);
    let result = derive(
        &[subscribe.clone(), redeem.clone(), reinvest.clone(), pending],
        &[
            confirmation(20, &subscribe),
            confirmation(21, &redeem),
            confirmation(22, &reinvest),
        ],
        100,
    );
    let FundCashEffects::Ready { effects, .. } = result else {
        panic!("effects should be ready")
    };
    assert_eq!(effects.len(), 3);
    assert_eq!(effects[0].kind, FundCashEffectKind::ExternalOutflow);
    assert_eq!(effects[1].kind, FundCashEffectKind::ExternalInflow);
    assert_eq!(effects[2].kind, FundCashEffectKind::InternalReinvestment);
    assert!(effects.iter().all(|effect| effect.currency == "CNY"));
}

#[test]
fn confirmed_opening_position_changes_holdings_but_never_creates_cash_flow() {
    let mut opening = order(70, FundOrderKind::OpeningPosition);
    opening.estimated_value = None;
    opening.estimate_as_of_ms = None;
    let mut reviewed = confirmation(71, &opening);
    reviewed.official = false;
    reviewed.reviewer = Some(opening.owner.clone());
    reviewed.nav_date_ms = Some(0);
    assert!(opening.validate().is_ok());
    assert!(reviewed.validate_for(&opening).is_ok());
    let FundCashEffects::Ready { effects, .. } = derive(&[opening.clone()], &[reviewed.clone()], 100) else {
        panic!("opening must produce a valid empty cash effect set")
    };
    assert!(effects.is_empty());
    let position = nanfeng_core::fund_position_projection::project(
        &[opening.clone()], &[reviewed], &opening.owner, &opening.account,
        &opening.catalog, &opening.fund, 100,
    );
    let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready { projection } = position else {
        panic!("confirmed opening must enter the position projection")
    };
    assert_eq!(projection.confirmed_shares.to_string(), "1");
    assert_eq!(projection.book_cost.to_string(), "10");
    let context = nanfeng_core::events::AccountContext {
        owner: opening.owner.clone(), account: id(90), currency: opening.currency.clone(),
    };
    let wire = nanfeng_core::fund_settlements::SettlementWire {
        order_id: opening.id.clone(), confirmation_id: id(71),
        order_source_fingerprint: opening.source_fingerprint.clone(),
        confirmation_evidence_fingerprint: "b".repeat(64),
        currency: opening.currency.clone(), source: "bank".into(), source_ref: "attempt".into(),
        status: "settled".into(), settlement_ms: Some(80),
        actual_amount: Some("10".parse().unwrap()), fee_amount: None, split: None, merge: None,
    };
    let result = nanfeng_core::fund_settlements::assess(
        &opening.owner, &opening, None, false, &wire, &context, 100,
    );
    assert!(matches!(result, nanfeng_core::fund_settlements::Assessment::Blocked { reason }
        if reason == "opening_position_has_no_external_cash"));
}

#[test]
fn confirmed_opening_cost_correction_replays_without_cash_or_rewriting_the_old_view() {
    let mut opening = order(80, FundOrderKind::OpeningPosition);
    opening.estimated_value = None;
    opening.estimate_as_of_ms = None;
    let mut original = confirmation(81, &opening);
    original.official = false;
    original.reviewer = Some(opening.owner.clone());
    original.nav_date_ms = Some(0);
    let mut correction = opening.clone();
    correction.id = id(82);
    correction.source_dedup = "reviewed-opening-cost-correction".into();
    correction.requested_amount = Some("18".parse().unwrap());
    correction.reverses = Some(opening.id.clone());
    let mut revised = confirmation(83, &correction);
    revised.confirmed_value = Some("18".parse().unwrap());
    revised.official = false;
    revised.reviewer = Some(opening.owner.clone());
    revised.nav_date_ms = Some(0);
    assert!(correction.validate().is_ok());
    assert!(revised.validate_for(&correction).is_ok());
    let previous = nanfeng_core::fund_position_projection::project(
        &[opening.clone()], &[original.clone()], &opening.owner, &opening.account,
        &opening.catalog, &opening.fund, 100,
    );
    let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready { projection: old } = previous else { panic!("the original opening should project") };
    assert_eq!(old.book_cost.to_string(), "10");
    let pending = nanfeng_core::fund_position_projection::project(
        &[opening.clone(), correction.clone()], &[original.clone()], &opening.owner,
        &opening.account, &opening.catalog, &opening.fund, 100,
    );
    let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready { projection: pending } = pending else { panic!("unconfirmed correction must not replace opening") };
    assert_eq!(pending.book_cost.to_string(), "10");
    let corrected = nanfeng_core::fund_position_projection::project(
        &[opening.clone(), correction.clone()], &[original.clone(), revised.clone()],
        &opening.owner, &opening.account, &opening.catalog, &opening.fund, 100,
    );
    let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready { projection: updated } = corrected else { panic!("confirmed correction should replay from the original date: {corrected:?}") };
    assert_eq!(updated.confirmed_shares.to_string(), "1");
    assert_eq!(updated.book_cost.to_string(), "18");
    let mut second = correction.clone();
    second.id = id(84);
    second.source_dedup = "second-reviewed-opening-cost-correction".into();
    second.reverses = Some(correction.id.clone());
    second.requested_amount = Some("16".parse().unwrap());
    let mut second_confirmation = confirmation(85, &second);
    second_confirmation.confirmed_value = Some("16".parse().unwrap());
    second_confirmation.official = false;
    second_confirmation.reviewer = Some(opening.owner.clone());
    second_confirmation.nav_date_ms = Some(0);
    let chained = nanfeng_core::fund_position_projection::project(
        &[opening.clone(), correction.clone(), second.clone()],
        &[original.clone(), revised.clone(), second_confirmation.clone()],
        &opening.owner, &opening.account, &opening.catalog, &opening.fund, 100,
    );
    let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready { projection: chained } = chained else { panic!("a linear correction chain must replay") };
    assert_eq!(chained.book_cost.to_string(), "16");
    let mut fork = second;
    fork.id = id(86);
    fork.source_dedup = "forked-opening-cost-correction".into();
    fork.reverses = Some(opening.id.clone());
    let mut fork_confirmation = second_confirmation;
    fork_confirmation.id = id(87);
    fork_confirmation.order_id = fork.id.clone();
    assert!(matches!(nanfeng_core::fund_position_projection::project(
        &[opening.clone(), correction.clone(), fork],
        &[original.clone(), revised.clone(), fork_confirmation],
        &opening.owner, &opening.account, &opening.catalog, &opening.fund, 100,
    ), nanfeng_core::fund_position_projection::FundPositionProjectionResult::Blocked {
        reason: nanfeng_core::fund_position_projection::FundProjectionBlocked::ReversalChain, ..
    }));
    let nanfeng_core::fund_cash_effects::FundCashEffects::Ready { effects, .. } = derive(
        &[opening, correction], &[original, revised], 100,
    ) else { panic!("opening correction must not post cash") };
    assert!(effects.is_empty());
}

#[test]
fn confirmed_reversal_and_missing_value_are_explicit() {
    let source = order(30, FundOrderKind::Subscribe);
    let reversal = FundOrder {
        id: id(31),
        source_dedup: "reverse".into(),
        reverses: Some(source.id.clone()),
        ..source.clone()
    };
    assert!(matches!(
        derive(
            &[source.clone(), reversal.clone()],
            &[confirmation(40, &source), confirmation(41, &reversal)],
            100
        ),
        FundCashEffects::Blocked {
            reason: FundCashEffectReason::ReversalChain,
            ..
        }
    ));
    let missing = FundOrderConfirmation {
        confirmed_value: None,
        ..confirmation(42, &source)
    };
    assert!(matches!(
        derive(&[source], &[missing], 100),
        FundCashEffects::Unknown {
            reason: FundCashEffectReason::MissingConfirmedValue,
            ..
        }
    ));
}

#[test]
fn independent_settlement_dates_fees_and_flow_boundaries(){
 use nanfeng_core::{fund_settlements::{SettlementWire,Assessment,assess},events::AccountContext,cash_analysis::FlowKind};
 for (kind,actual,fee,expected) in [(FundOrderKind::Subscribe,"12",Some("2"),"-12"),(FundOrderKind::Redeem,"9",Some("1"),"9"),(FundOrderKind::Redeem,"9",None,"9")] {
  let o=order(10,kind);let c=confirmation(20,&o);let context=AccountContext{owner:o.owner.clone(),account:id(90),currency:o.currency.clone()};let mut wire=SettlementWire{order_id:o.id.clone(),confirmation_id:c.id.clone(),order_source_fingerprint:o.source_fingerprint.clone(),confirmation_evidence_fingerprint:c.evidence_fingerprint.clone(),currency:o.currency.clone(),source:"bank".into(),source_ref:"id-1".into(),status:"settled".into(),settlement_ms:Some(15),actual_amount:Some(actual.parse().unwrap()),fee_amount:fee.map(|x|x.parse().unwrap()),split:None,merge:None};
  let mut wrong=context.clone();wrong.owner=id(99);assert!(matches!(assess(&o.owner,&o,Some(&c),false,&wire,&wrong,50),Assessment::Blocked{..}));wrong=context.clone();wrong.currency="USD".into();assert!(matches!(assess(&o.owner,&o,Some(&c),false,&wire,&wrong,50),Assessment::Blocked{..}));
  let a=assess(&o.owner,&o,Some(&c),false,&wire,&context,50);let Assessment::Ready{amounts}=a else{panic!("{a:?}")};assert_eq!(amounts.cash_amount.to_string(),expected);assert_eq!(amounts.confirmation_ms,20);assert_eq!(amounts.settlement_ms,15);assert_eq!(amounts.cash_account_flow,FlowKind::External);assert_eq!(amounts.portfolio_flow,FlowKind::Uncertain);assert_eq!(amounts.unexplained_difference.map(|x|x.to_string()),fee.map(|_|"0".into()));
  assert!(matches!(assess(&o.owner,&o,None,false,&wire,&context,50),Assessment::Unknown{..}));assert!(matches!(assess(&o.owner,&o,Some(&c),true,&wire,&context,50),Assessment::Blocked{..}));wire.status="pending".into();assert!(matches!(assess(&o.owner,&o,Some(&c),false,&wire,&context,50),Assessment::Unknown{..}));wire.status="settled".into();wire.settlement_ms=None;assert!(matches!(assess(&o.owner,&o,Some(&c),false,&wire,&context,50),Assessment::Unknown{..}));wire.settlement_ms=Some(15);wire.confirmation_evidence_fingerprint="f".repeat(64);assert!(matches!(assess(&o.owner,&o,Some(&c),false,&wire,&context,50),Assessment::Blocked{..}));
  let mut internal=o.clone();internal.kind=FundOrderKind::ReinvestDividend;assert!(matches!(assess(&o.owner,&internal,Some(&c),false,&wire,&context,50),Assessment::Blocked{..}));
 }
}

#[test]
fn split_settlement_requires_explicit_total_and_keeps_each_cash_leg_independent() {
 use nanfeng_core::{fund_settlements::{SettlementWire,SettlementSplit,Assessment,assess},events::AccountContext};
 let o=order(10,FundOrderKind::Subscribe);let c=confirmation(20,&o);
 let context=AccountContext{owner:o.owner.clone(),account:id(90),currency:o.currency.clone()};
 let mut wire=SettlementWire{order_id:o.id.clone(),confirmation_id:c.id.clone(),order_source_fingerprint:o.source_fingerprint.clone(),confirmation_evidence_fingerprint:c.evidence_fingerprint.clone(),currency:o.currency.clone(),source:"bank".into(),source_ref:"leg-1".into(),status:"settled".into(),settlement_ms:Some(15),actual_amount:Some("6".parse().unwrap()),fee_amount:Some("1".parse().unwrap()),split:Some(SettlementSplit{part_index:1,part_count:2,total_actual_amount:"12".parse().unwrap(),total_fee_amount:Some("2".parse().unwrap())}),merge:None};
 let Assessment::Ready{amounts}=assess(&o.owner,&o,Some(&c),false,&wire,&context,50) else{panic!("split part should be ready")};
 assert_eq!(amounts.cash_amount.to_string(),"-6");
 assert_eq!(amounts.difference_from_confirmation.to_string(),"2");
 assert_eq!(amounts.unexplained_difference.unwrap().to_string(),"0");
 wire.split.as_mut().unwrap().part_index=3;
 assert!(matches!(assess(&o.owner,&o,Some(&c),false,&wire,&context,50),Assessment::Blocked{reason} if reason=="invalid_split_settlement"));
 wire.split.as_mut().unwrap().part_index=1;
 wire.split.as_mut().unwrap().total_actual_amount="5".parse().unwrap();
 assert!(matches!(assess(&o.owner,&o,Some(&c),false,&wire,&context,50),Assessment::Blocked{reason} if reason=="invalid_split_settlement"));
}

#[test]
fn merged_debit_allocates_one_cash_root_without_inventing_order_cash() {
 use nanfeng_core::{fund_settlements::{SettlementWire,SettlementMerge,Assessment,assess},events::AccountContext};
 let o=order(10,FundOrderKind::Subscribe);let c=confirmation(20,&o);
 let context=AccountContext{owner:o.owner.clone(),account:id(90),currency:o.currency.clone()};
 let mut wire=SettlementWire{order_id:o.id.clone(),confirmation_id:c.id.clone(),order_source_fingerprint:o.source_fingerprint.clone(),confirmation_evidence_fingerprint:c.evidence_fingerprint.clone(),currency:o.currency.clone(),source:"allocation".into(),source_ref:"first-order".into(),status:"settled".into(),settlement_ms:Some(15),actual_amount:Some("11".parse().unwrap()),fee_amount:Some("1".parse().unwrap()),split:None,merge:Some(SettlementMerge{allocation_index:1,allocation_count:2,cash_source:"bank".into(),cash_source_ref:"one-debit".into(),total_actual_amount:"22".parse().unwrap(),total_fee_amount:Some("2".parse().unwrap())})};
 let Assessment::Ready{amounts}=assess(&o.owner,&o,Some(&c),false,&wire,&context,50) else {panic!("merged allocation should be ready")};
 assert_eq!(amounts.actual_amount.to_string(),"11");
 assert_eq!(amounts.cash_amount.to_string(),"-22");
 assert_eq!(amounts.difference_from_confirmation.to_string(),"1");
 assert_eq!(amounts.unexplained_difference.unwrap().to_string(),"0");
 wire.merge.as_mut().unwrap().allocation_index=3;
 assert!(matches!(assess(&o.owner,&o,Some(&c),false,&wire,&context,50),Assessment::Blocked{reason} if reason=="invalid_merged_settlement"));
}
