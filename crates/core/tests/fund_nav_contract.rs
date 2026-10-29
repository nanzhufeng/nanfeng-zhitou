use nanfeng_core::fund_nav::{FundNavKind, FundNavObservation, FundNavResolution, resolve};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn nav(n: u32, kind: FundNavKind, value: &str) -> FundNavObservation {
    FundNavObservation {
        id: id(n),
        catalog: id(1),
        fund: id(2),
        currency: "CNY".into(),
        kind,
        nav: value.parse().unwrap(),
        nav_date_ms: matches!(kind, FundNavKind::OfficialDisclosed).then_some(10),
        disclosure_date_ms: matches!(kind, FundNavKind::OfficialDisclosed).then_some(20),
        collected_ms: i64::from(n),
        qdii: true,
        source: "fixture".into(),
        raw_fingerprint: "a".repeat(64),
        confidence: "source".into(),
    }
}
#[test]
fn official_wins_and_conflict_is_unknown() {
    let o = nav(30, FundNavKind::OfficialDisclosed, "1");
    let e = nav(40, FundNavKind::Estimate, "2");
    assert!(matches!(
        resolve(&[o.clone(), e], &id(1), &id(2), "CNY", 50),
        FundNavResolution::Official { .. }
    ));
    let b = nav(31, FundNavKind::OfficialDisclosed, "3");
    assert!(matches!(
        resolve(&[o, b], &id(1), &id(2), "CNY", 50),
        FundNavResolution::Unknown { .. }
    ));
}
#[test]
fn estimate_never_becomes_official() {
    assert!(matches!(
        resolve(
            &[nav(30, FundNavKind::Estimate, "2")],
            &id(1),
            &id(2),
            "CNY",
            50
        ),
        FundNavResolution::Estimate { .. }
    ));
}

#[test]
fn portfolio_cutoff_exact_value_rejects_stale_future_and_estimated_nav() {
    use nanfeng_core::{fund_nav::value_at_cutoff,fund_position_projection::{FundPositionProjection,FundPositionProjectionResult}};
    let mut p=FundPositionProjection{owner:id(1),account:id(2),catalog:id(3),fund:id(4),as_of_ms:200,confirmed_shares:"10".parse().unwrap(),book_cost:"20".parse().unwrap(),average_cost:Some("2".parse().unwrap()),realized_pnl:"0".parse().unwrap(),cash_dividend_entitlement:"0".parse().unwrap(),confirmed_nav:"2".parse().unwrap(),nav_date_ms:140,estimated_value:"20".parse().unwrap(),input_fingerprint:"a".repeat(64),input_count:2,version:"fund-moving-average-v2".into()};
    let nav=FundNavResolution::Official{observation_id:id(5),nav:"2".parse().unwrap(),nav_date_ms:140,disclosure_date_ms:160};
    let ready=FundPositionProjectionResult::Ready{projection:p.clone()};
    assert_eq!(value_at_cutoff(&ready,&nav,200,60).confirmed_value.unwrap().to_string(),"20");
    assert!(value_at_cutoff(&ready,&nav,200,59).confirmed_value.is_none());
    assert!(value_at_cutoff(&ready,&FundNavResolution::Official{observation_id:id(5),nav:"2".parse().unwrap(),nav_date_ms:201,disclosure_date_ms:201},200,60).confirmed_value.is_none());
    assert!(value_at_cutoff(&ready,&FundNavResolution::Estimate{observation_id:id(5),nav:"2".parse().unwrap(),collected_ms:190},200,60).confirmed_value.is_none());
    p.confirmed_shares="0".parse().unwrap();assert_eq!(value_at_cutoff(&FundPositionProjectionResult::Ready{projection:p},&FundNavResolution::Unknown{reason:"missing_nav".into()},200,0).confirmed_value.unwrap().to_string(),"0");
}

#[test]
fn portfolio_known_disclosure_is_versioned_without_changing_legacy_lifecycle() {
    use nanfeng_core::fund_orders::{FundOrder,FundOrderConfirmation,FundOrderKind,OrderLifecycle,lifecycle,lifecycle_at_known};
    let o=FundOrder{id:id(1),owner:id(2),account:id(3),catalog:id(4),fund:id(5),currency:"CNY".into(),profile_id:None,profile_capability:None,kind:FundOrderKind::Subscribe,requested_amount:Some("20".parse().unwrap()),requested_shares:None,estimated_value:None,estimate_as_of_ms:None,order_date_ms:100,disclosure_date_ms:None,source:"synthetic".into(),source_dedup:"same".into(),source_fingerprint:"a".repeat(64),reverses:None};
    let c=FundOrderConfirmation{id:id(6),order_id:o.id.clone(),confirmed_shares:Some("10".parse().unwrap()),confirmed_value:Some("20".parse().unwrap()),confirmed_nav:Some("2".parse().unwrap()),confirmation_date_ms:140,nav_date_ms:Some(140),disclosure_date_ms:160,evidence_fingerprint:"b".repeat(64),official:true,reviewer:Some(id(2))};
    assert!(matches!(lifecycle(&[o.clone()],&[c.clone()],&[],150,170).unwrap().get(&o.id),Some(OrderLifecycle::Pending)));
    assert!(matches!(lifecycle_at_known(&[o.clone()],&[c.clone()],&[],150,170).unwrap().get(&o.id),Some(OrderLifecycle::Confirmed)));
    assert!(matches!(lifecycle_at_known(&[o.clone()],&[c],&[],150,150).unwrap().get(&o.id),Some(OrderLifecycle::Pending)));
}
