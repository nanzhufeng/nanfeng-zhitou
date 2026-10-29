#[path = "support/market_intake_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::market_intake::*;
#[test]
fn local_quote_and_calendar_make_a_reviewable_snapshot_without_financial_authority() {
    let records = records();
    let Some(Observation::Session(calendar)) = &records[0].observation else {
        panic!("calendar fixture must be a session observation")
    };
    assert_eq!(
        calendar.tzdb_ruleset,
        nanfeng_core::market_sessions::CURRENT_TZDB_RULESET
    );
    assert!(String::from_utf8(serde_json::to_vec(calendar).unwrap())
        .unwrap()
        .contains("\"tzdb_ruleset\""));
    let v = preview(&records, &book(), &query()).unwrap();
    assert_eq!(v.quality, Quality::DeclaredOfficialDelayed);
    assert_eq!(v.value.unwrap().to_string(), "12.5");
    assert!(!v.verified_external_source && !v.financial_write_allowed && !v.network_allowed);
    let s = confirm(&records, &book(), &command(&v), &human()).unwrap();
    assert_eq!(s.view, v);
}

#[test]
fn missing_calendar_closed_halted_and_missing_price_are_not_zero_or_inferred_trading() {
    use nanfeng_core::{
        market_prices::{Interval, PriceStatus},
        market_sessions::MarketSessionStatus as S,
    };
    let r = records();
    let v = preview(&r[1..], &book(), &query()).unwrap();
    assert_eq!(v.quality, Quality::Unknown);
    assert_eq!(v.value, None);
    let empty = preview(&[], &book(), &query()).unwrap();
    assert_eq!(empty.coverage, Coverage::Unknown);
    assert_eq!(empty.value, None);
    for (status, quality) in [
        (S::Holiday, Quality::MarketClosed),
        (S::Halted, Quality::Halted),
    ] {
        let mut r = records();
        r[0] = record(
            &r[0].request,
            &WireObservation::Session {
                effective_ms: DAY,
                status,
            },
        );
        let v = preview(&r, &book(), &query()).unwrap();
        assert_eq!(v.quality, quality);
        assert_eq!(v.value, None);
    }
    let mut r = records();
    r[1] = record(
        &r[1].request,
        &WireObservation::Quote {
            effective_ms: DAY + 100,
            price: None,
            status: PriceStatus::Missing,
            interval: Interval::Tick,
        },
    );
    let v = preview(&r, &book(), &query()).unwrap();
    assert_eq!(v.quality, Quality::Missing);
    assert_eq!(v.value, None);
}
#[test]
fn disagreeing_latest_sources_or_calendars_are_visible_conflicts() {
    use nanfeng_core::{
        market_prices::{Interval, PriceStatus},
        market_sessions::MarketSessionStatus,
    };
    let mut r = records();
    let mut req = input(15102, DataKind::Quote);
    req.source.name = "synthetic-other-source".into();
    r.push(record(
        &req,
        &WireObservation::Quote {
            effective_ms: DAY + 150,
            price: Some("13".parse().unwrap()),
            status: PriceStatus::OfficialDelayed,
            interval: Interval::Tick,
        },
    ));
    let v = preview(&r, &book(), &query()).unwrap();
    assert_eq!(v.quality, Quality::Conflict);
    assert_eq!(v.value, None);
    assert_eq!(v.selected_ids.len(), 2);
    assert_eq!(
        confirm(&r, &book(), &command(&v), &human())
            .unwrap()
            .view
            .quality,
        Quality::Conflict
    );
    let mut r = records();
    let mut req = r[0].request.clone();
    req.id = id(15103);
    req.source.name = "synthetic-calendar-b".into();
    r.push(record(
        &req,
        &WireObservation::Session {
            effective_ms: DAY,
            status: MarketSessionStatus::Closed,
        },
    ));
    let v = preview(&r, &book(), &query()).unwrap();
    assert!(v.session_conflict);
    assert_eq!(v.quality, Quality::Conflict);
}
#[test]
fn fund_nav_and_estimates_keep_their_own_kind_and_business_dates() {
    use nanfeng_core::{
        fund_nav::FundNavKind,
        market_prices::{Interval, PriceStatus},
    };
    let req = input(15110, DataKind::Nav);
    let nav = record(
        &req,
        &WireObservation::Nav {
            value: "1.2".parse().unwrap(),
            nav_kind: FundNavKind::OfficialDisclosed,
            nav_date_ms: Some(DAY),
            disclosure_date_ms: Some(DAY + 10),
            qdii: true,
        },
    );
    let mut q = query();
    q.kind = DataKind::Nav;
    let v = preview(std::slice::from_ref(&nav), &book(), &q).unwrap();
    assert_eq!(v.quality, Quality::DeclaredOfficialNav);
    assert_eq!(v.nav_date_ms, Some(DAY));
    assert_eq!(v.disclosure_date_ms, Some(DAY + 10));
    let estimate = record(
        &req,
        &WireObservation::Nav {
            value: "1.3".parse().unwrap(),
            nav_kind: FundNavKind::Estimate,
            nav_date_ms: None,
            disclosure_date_ms: None,
            qdii: true,
        },
    );
    let v = preview(std::slice::from_ref(&estimate), &book(), &q).unwrap();
    assert_eq!(v.quality, Quality::Estimate);
    assert_eq!(v.nav_date_ms, None);
    assert_eq!(
        confirm(&[estimate], &book(), &command(&v), &human())
            .unwrap()
            .view
            .quality,
        Quality::Estimate
    );
    let invalid = record(
        &req,
        &WireObservation::Nav {
            value: "1.3".parse().unwrap(),
            nav_kind: FundNavKind::Estimate,
            nav_date_ms: Some(DAY),
            disclosure_date_ms: None,
            qdii: true,
        },
    );
    assert!(invalid.observation.is_none());
    let quote_estimate = record(
        &input(15111, DataKind::Quote),
        &WireObservation::Quote {
            effective_ms: DAY + 100,
            price: Some("12.5".parse().unwrap()),
            status: PriceStatus::DerivedEstimate,
            interval: Interval::Tick,
        },
    );
    assert_eq!(preview(&[quote_estimate], &book(), &q).unwrap().value, None);
}
#[test]
fn dates_currency_timezone_and_future_knowledge_are_checked_from_explicit_inputs() {
    let mut q = query();
    q.market_date = "1970-01-03".into();
    assert!(preview(&records(), &book(), &q).is_err());
    for mode in 0..3 {
        let mut r = records();
        let mut req = r[1].request.clone();
        match mode {
            0 => req.currency = "EUR".into(),
            1 => req.timezone = "Asia/Shanghai".into(),
            _ => req.market_date = "1970-01-01".into(),
        };
        r[1] = record(&req, &quote());
        assert!(preview(&r, &book(), &query()).unwrap().blocked);
    }
    let original = preview(&records(), &book(), &query()).unwrap();
    let mut req = input(15112, DataKind::Quote);
    req.received_ms = DAY + 500;
    let mut r = records();
    r.push(record(&req, &quote()));
    assert_eq!(preview(&r, &book(), &query()).unwrap(), original);
    let req = input(15113, DataKind::Nav);
    let bad = record(
        &req,
        &WireObservation::Nav {
            value: "1.2".parse().unwrap(),
            nav_kind: nanfeng_core::fund_nav::FundNavKind::OfficialDisclosed,
            nav_date_ms: Some(DAY),
            disclosure_date_ms: Some(DAY + 500),
            qdii: true,
        },
    );
    assert!(bad.observation.is_none());
}
#[test]
fn permissions_coverage_delay_and_source_range_cannot_disappear_at_confirmation() {
    for permission in [Permission::Unknown, Permission::Denied] {
        let mut r = records();
        let mut req = r[1].request.clone();
        req.source.permission = permission;
        r[1] = record(&req, &quote());
        let v = preview(&r, &book(), &query()).unwrap();
        assert!(v.blocked);
        assert!(matches!(
            confirm(&r, &book(), &command(&v), &human()),
            Err(IntakeError::Blocked)
        ));
    }
    for coverage in [Coverage::Partial, Coverage::Unknown] {
        let mut r = records();
        let mut req = r[1].request.clone();
        req.source.coverage = coverage;
        r[1] = record(&req, &quote());
        let v = preview(&r, &book(), &query()).unwrap();
        assert_eq!(v.coverage, coverage);
        if coverage == Coverage::Unknown {
            assert_eq!(v.value, None);
        } else {
            assert_eq!(v.value.unwrap().to_string(), "12.5");
        }
    }
    for mode in 0..3 {
        let mut r = records();
        let mut req = r[1].request.clone();
        match mode {
            0 => req.source.delay_ms = None,
            1 => req.source.to_ms = DAY + 50,
            _ => req.source.allows_display = false,
        };
        r[1] = record(&req, &quote());
        assert!(preview(&r, &book(), &query()).unwrap().blocked);
    }
}
#[test]
fn stale_prices_remain_labeled_and_old_confirmed_snapshots_never_change() {
    let r = records();
    let v = preview(&r, &book(), &query()).unwrap();
    let s = confirm(&r, &book(), &command(&v), &human()).unwrap();
    let mut q = query();
    q.max_age_ms = 50;
    let stale = preview(&r, &book(), &q).unwrap();
    assert_eq!(stale.quality, Quality::Stale);
    assert_eq!(stale.value.unwrap().to_string(), "12.5");
    let mut next = r.clone();
    let mut req = input(15114, DataKind::Quote);
    req.received_ms = DAY + 250;
    next.push(record(
        &req,
        &WireObservation::Quote {
            effective_ms: DAY + 150,
            price: Some("13".parse().unwrap()),
            status: nanfeng_core::market_prices::PriceStatus::OfficialDelayed,
            interval: nanfeng_core::market_prices::Interval::Tick,
        },
    ));
    assert!(matches!(
        confirm(&next, &book(), &s.command, &human()),
        Err(IntakeError::Stale)
    ));
    validate_snapshot(&r, &book(), &s).unwrap();
    assert_eq!(s.view.value.unwrap().to_string(), "12.5");
    let mut forged = s.clone();
    forged.view.value = Some("99".parse().unwrap());
    assert!(validate_snapshot(&r, &book(), &forged).is_err());
}
#[test]
fn automated_actors_and_tampered_raw_records_cannot_create_confirmed_snapshots() {
    let r = records();
    let v = preview(&r, &book(), &query()).unwrap();
    for actor in [
        MarketActor::Automated,
        MarketActor::Human { user_id: id(999) },
    ] {
        assert!(matches!(
            confirm(&r, &book(), &command(&v), &actor),
            Err(IntakeError::HumanRequired)
        ));
    }
    let mut changed = r[1].clone();
    changed.raw.push(b' ');
    changed.raw_sha256 = nanfeng_core::research::bytes_hash(&changed.raw);
    assert!(validate_record(&changed).is_ok());
    changed.request.market_date = "1970-01-03".into();
    assert!(validate_record(&changed).is_err());
    let bad = ingest(
        &input(15115, DataKind::Quote),
        br#"{"kind":"quote","price":1.2}"#,
    )
    .unwrap();
    assert!(bad.observation.is_none());
    assert!(!bad.issues.is_empty());
}

#[test]
fn explicit_point_source_set_handles_mixed_offsets_without_rewriting_legacy(){
 use nanfeng_core::market_prices::{Interval,PriceStatus};
 let r=records();let legacy=confirm(&r,&book(),&command(&preview(&r,&book(),&query()).unwrap()),&human()).unwrap();let old=serde_json::to_vec(&legacy).unwrap();
 let mut all=r.clone();let mut req=input(15990,DataKind::Quote);req.utc_offset_minutes=480;
 all.push(record(&req,&WireObservation::Quote{effective_ms:DAY+100,price:Some("99".parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Tick}));
 assert!(preview(&all,&book(),&query()).unwrap().blocked);
 let mut q=query();q.input_ids=Some({let mut ids:Vec<_>=r.iter().map(|r|r.request.id.clone()).collect();ids.sort();ids});
 let v=preview(&all,&book(),&q).unwrap();assert!(!v.blocked);assert_eq!(v.value.unwrap().to_string(),"12.5");assert_eq!(v.version,"local-market-intake-v2-explicit-source-set");
 assert_eq!(v.unselected_input_ids,vec![id(15990)]);
 let mut cmd=command(&v);cmd.query=q.clone();cmd.expected_fingerprint=v.input_fingerprint.clone();let frozen=confirm(&all,&book(),&cmd,&human()).unwrap();validate_snapshot(&all,&book(),&frozen).unwrap();let mut forged=frozen.clone();forged.view.version="unknown-future-version".into();assert!(validate_snapshot(&all,&book(),&forged).is_err());
 for ids in [vec![],vec![r[0].request.id.clone(),r[0].request.id.clone()],vec![id(19999)],{let mut ids=q.input_ids.clone().unwrap();ids.reverse();ids}]{let mut bad=q.clone();bad.input_ids=Some(ids);assert!(preview(&all,&book(),&bad).is_err())}
 let mut future=q.clone();future.target_ms=DAY+150;future.known_at_ms=DAY+150;assert!(preview(&all,&book(),&future).is_err());
 let mut conflict=q.clone();let mut ids=conflict.input_ids.clone().unwrap();ids.push(id(15990));ids.sort();conflict.input_ids=Some(ids);assert!(preview(&all,&book(),&conflict).unwrap().blocked);
 let mut other=input(15991,DataKind::Quote);other.owner=id(19998);let foreign=record(&other,&WireObservation::Quote{effective_ms:DAY+100,price:Some("99".parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Tick});all.push(foreign);let mut bad=q.clone();bad.input_ids=Some(vec![id(15991)]);assert!(preview(&all,&book(),&bad).is_err());
 validate_snapshot(&r,&book(),&legacy).unwrap();assert_eq!(serde_json::to_vec(&legacy).unwrap(),old);
}

#[test]
fn pinned_v1_snapshot_bytes_replay_unchanged(){
 let bytes=include_bytes!("fixtures/market_snapshot_v1.json");
 let snapshot:MarketSnapshot=serde_json::from_slice(bytes).unwrap();
 validate_snapshot(&records(),&book(),&snapshot).unwrap();
 assert_eq!(serde_json::to_vec(&snapshot).unwrap(),bytes);
 assert!(snapshot.command.query.input_ids.is_none());
}
#[test]
fn explicit_source_limit_is_distinct_from_accumulated_history(){
 let mut all=records();for n in 16000..81537{all.push(record(&input(n,DataKind::Quote),&quote()));}
 assert!(preview(&all,&book(),&query()).is_err());
 let mut q=query();q.input_ids=Some(vec![id(15100),id(15101)]);
 let v=preview(&all,&book(),&q).unwrap();assert_eq!(v.value.unwrap().to_string(),"12.5");assert!(v.unselected_input_ids.is_empty());let proof=v.unselected_input_proof.as_ref().unwrap();assert_eq!(proof.count,65537);assert_eq!(v.version,"local-market-intake-v3-explicit-source-proof");let mut cmd=command(&v);cmd.query=q.clone();cmd.expected_fingerprint=v.input_fingerprint.clone();let frozen=confirm(&all,&book(),&cmd,&human()).unwrap();validate_snapshot(&all,&book(),&frozen).unwrap();let mut forged=frozen.clone();forged.view.unselected_input_proof.as_mut().unwrap().count-=1;assert!(validate_snapshot(&all,&book(),&forged).is_err());
 let mut excessive=q;let mut ids:Vec<_>=all.iter().map(|r|r.request.id.clone()).collect();ids.sort();excessive.input_ids=Some(ids);assert!(preview(&all,&book(),&excessive).is_err());
}
