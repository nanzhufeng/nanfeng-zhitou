use nanfeng_core::securities::*;
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn evidence(n: u32) -> IdentityEvidence {
    IdentityEvidence {
        catalog: id(1),
        id: id(n),
        source: "synthetic-reference".into(),
        record_key: format!("{n}"),
        source_version: "1".into(),
        raw: vec![0, 255, 16, 128],
        recorded_ms: 100,
    }
}
fn instrument(n: u32, kind: InstrumentKind) -> Instrument {
    Instrument {
        catalog: id(1),
        id: id(n),
        kind,
        name: format!("Synthetic {n}"),
        evidence: id(2),
        recorded_ms: 100,
    }
}
fn listing(n: u32, instrument: u32, symbol: &str) -> ListingVersion {
    ListingVersion {
        catalog: id(1),
        id: id(n),
        instrument: id(instrument),
        venue: "XSYN".into(),
        currency: "USD".into(),
        timezone: "Etc/UTC".into(),
        revision: 1,
        periods: vec![SymbolPeriod {
            symbol: symbol.into(),
            from_ms: 100,
            to_ms: None,
        }],
        evidence: id(2),
        reason: "initial fixture".into(),
        recorded_ms: 200,
    }
}
fn book() -> IdentityBook {
    let mut b = IdentityBook::new(LocalCatalog {
        id: id(1),
        label: "Local synthetic reference".into(),
    })
    .unwrap();
    b.add_evidence(evidence(2)).unwrap();
    b.add_instrument(instrument(10, InstrumentKind::Stock))
        .unwrap();
    b.add_instrument(instrument(11, InstrumentKind::DepositaryReceipt))
        .unwrap();
    b
}
#[test]
fn symbols_need_market_currency_time_and_do_not_merge_instruments() {
    let mut b = book();
    b.put_listing(listing(20, 10, "SYN")).unwrap();
    assert!(b.put_listing(listing(21, 11, "SYN")).is_err());
    let mut other = listing(21, 11, "SYN");
    other.venue = "YSYN".into();
    b.put_listing(other).unwrap();
    assert_eq!(
        b.resolve_listing("XSYN", "USD", "SYN", 150)
            .unwrap()
            .unwrap()
            .instrument,
        id(10)
    );
    assert_eq!(
        b.resolve_listing("YSYN", "USD", "SYN", 150)
            .unwrap()
            .unwrap()
            .instrument,
        id(11)
    );
    assert!(
        b.resolve_listing("XSYN", "USD", "SYN", 99)
            .unwrap()
            .is_none()
    );
    assert_eq!(b.snapshot().instruments.len(), 2);
}
#[test]
fn symbol_corrections_keep_known_history_and_half_open_boundaries() {
    let mut b = book();
    let first = listing(20, 10, "OLD");
    b.put_listing(first.clone()).unwrap();
    let mut changed = first.clone();
    changed.revision = 2;
    changed.reason = "documented code change".into();
    changed.periods[0].to_ms = Some(200);
    changed.periods.push(SymbolPeriod {
        symbol: "NEW".into(),
        from_ms: 200,
        to_ms: None,
    });
    b.put_listing(changed.clone()).unwrap();
    assert!(
        b.resolve_listing("XSYN", "USD", "OLD", 200)
            .unwrap()
            .is_none()
    );
    assert!(
        b.resolve_listing("XSYN", "USD", "NEW", 200)
            .unwrap()
            .is_some()
    );
    assert_eq!(b.listing_version(&id(20), 1).unwrap(), &first);
    changed.revision = 3;
    changed.periods[1].from_ms = 199;
    assert!(b.put_listing(changed).is_err());
}
#[test]
fn high_confidence_mapping_stays_pending_until_explicit_review_and_never_merges_ids() {
    let mut b = book();
    let m = MappingVersion::propose(MappingProposal {
        catalog: id(1),
        id: id(30),
        left: id(11),
        right: id(10),
        relation: Relation::DepositaryUnderlying,
        evidence: id(2),
        confidence: Confidence::High,
        recorded_ms: 200,
    })
    .unwrap();
    b.put_mapping(m.clone()).unwrap();
    assert_eq!(b.mapping(&id(30)).unwrap().state, MappingState::Pending);
    let confirmed = m
        .review(
            1,
            MappingState::Confirmed,
            ManualDecision {
                reviewer: id(40),
                reason: "checked fixture sources".into(),
                recorded_ms: 300,
            },
        )
        .unwrap();
    b.put_mapping(confirmed.clone()).unwrap();
    assert_eq!(b.snapshot().instruments.len(), 2);
    let revoked = confirmed
        .review(
            2,
            MappingState::Revoked,
            ManualDecision {
                reviewer: id(40),
                reason: "fixture correction".into(),
                recorded_ms: 400,
            },
        )
        .unwrap();
    b.put_mapping(revoked).unwrap();
    assert_eq!(b.mapping(&id(30)).unwrap().state, MappingState::Revoked);
    let mut forged = serde_json::to_value(instrument(12, InstrumentKind::Stock)).unwrap();
    forged["owner"] = "pretend global authority".into();
    assert!(serde_json::from_value::<Instrument>(forged).is_err());
    let mut foreign = instrument(12, InstrumentKind::Stock);
    foreign.catalog = id(9);
    assert!(b.add_instrument(foreign).is_err());
}

#[test]
fn code_reuse_snapshot_preserves_publication_order_instead_of_sorting_by_id() {
    let mut b = book();
    let mut old = listing(90, 10, "REUSE");
    b.put_listing(old.clone()).unwrap();
    old.revision = 2;
    old.periods[0].to_ms = Some(200);
    b.put_listing(old).unwrap();
    let mut next = listing(20, 11, "REUSE");
    next.periods[0].from_ms = 200;
    b.put_listing(next).unwrap();
    let snapshot = b.snapshot();
    let mut replay = IdentityBook::new(snapshot.catalog.clone()).unwrap();
    for e in &snapshot.evidence {
        replay.add_evidence(e.clone()).unwrap();
    }
    for i in &snapshot.instruments {
        replay.add_instrument(i.clone()).unwrap();
    }
    for l in &snapshot.listing_versions {
        replay.put_listing(l.clone()).unwrap();
    }
    assert_eq!(replay.snapshot(), snapshot);
    assert_eq!(
        replay
            .resolve_listing("XSYN", "USD", "REUSE", 199)
            .unwrap()
            .unwrap()
            .instrument,
        id(10)
    );
    assert_eq!(
        replay
            .resolve_listing("XSYN", "USD", "REUSE", 200)
            .unwrap()
            .unwrap()
            .instrument,
        id(11)
    );
}
