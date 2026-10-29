use nanfeng_core::securities::*;
use nanfeng_storage::{securities::*, vault::*};
#[test]
fn security_reads_share_callers_transaction_and_preserve_rejection() {
    let (_dir, _key, db) = fixture();
    let expected = read_book(&db, &id(1)).unwrap().snapshot();
    let (actual, rejected, owned) = db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let actual = read_book(&db, &id(1)).map(|b| b.snapshot());
        let rejected = read_book(&db, &id(999)).is_err();
        let owned = !cn.is_autocommit();
        tx.rollback()?;
        Ok((actual, rejected, owned))
    }).unwrap();
    assert_eq!(actual.unwrap(), expected);
    assert!(rejected && owned);
    assert!(db.read(|cn| Ok(cn.is_autocommit())).unwrap());
}

fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn source() -> IdentityEvidence {
    IdentityEvidence {
        catalog: id(1),
        id: id(2),
        source: "synthetic".into(),
        record_key: "reference-1".into(),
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
fn listing(n: u32, inst: u32) -> ListingVersion {
    ListingVersion {
        catalog: id(1),
        id: id(n),
        instrument: id(inst),
        venue: "XSYN".into(),
        currency: "USD".into(),
        timezone: "Etc/UTC".into(),
        revision: 1,
        periods: vec![SymbolPeriod {
            symbol: "SYN".into(),
            from_ms: 100,
            to_ms: None,
        }],
        evidence: id(2),
        reason: "fixture".into(),
        recorded_ms: 200,
    }
}
fn fixture() -> (tempfile::TempDir, DatabaseKey, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::generate().unwrap();
    let mut db = EncryptedDatabase::create(&dir.path().join("identity.db"), Some(&key)).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "security_identity",
        sql: SCHEMA,
    }])
    .unwrap();
    create_catalog(
        &mut db,
        LocalCatalog {
            id: id(1),
            label: "Local evidence only".into(),
        },
    )
    .unwrap();
    save_evidence(&mut db, source()).unwrap();
    save_instrument(&mut db, instrument(10, InstrumentKind::Stock)).unwrap();
    save_instrument(&mut db, instrument(11, InstrumentKind::DepositaryReceipt)).unwrap();
    (dir, key, db)
}
#[test]
fn identity_timeline_and_manual_candidate_history_survive_reopen() {
    let (dir, key, mut db) = fixture();
    let first = listing(20, 10);
    save_listing(&mut db, first.clone()).unwrap();
    assert!(!save_listing(&mut db, first.clone()).unwrap());
    let mut revised = first;
    revised.revision = 2;
    revised.periods[0].to_ms = Some(200);
    revised.periods.push(SymbolPeriod {
        symbol: "NEW".into(),
        from_ms: 200,
        to_ms: None,
    });
    save_listing(&mut db, revised).unwrap();
    let candidate = MappingVersion::propose(MappingProposal {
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
    save_mapping(&mut db, candidate.clone()).unwrap();
    let approved = candidate
        .review(
            1,
            MappingState::Confirmed,
            ManualDecision {
                reviewer: id(40),
                reason: "reviewed fixture".into(),
                recorded_ms: 300,
            },
        )
        .unwrap();
    save_mapping(&mut db, approved).unwrap();
    let before = read_book(&db, &id(1)).unwrap().snapshot();
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("identity.db"), Some(&key)).unwrap();
    let book = read_book(&db, &id(1)).unwrap();
    assert_eq!(book.snapshot(), before);
    assert_eq!(book.snapshot().instruments.len(), 2);
    assert_eq!(
        book.mapping(&id(30)).unwrap().state,
        MappingState::Confirmed
    );
    assert_eq!(book.snapshot().evidence[0].raw, vec![0, 255, 16, 128]);
}
#[test]
fn new_listing_rejects_unresolvable_iana_timezone_before_persistence() {
    let (_, _, mut db) = fixture();
    let mut invalid = listing(20, 10);
    invalid.timezone = "Not/AZone".into();

    assert!(save_listing(&mut db, invalid).is_err());
    assert!(
        read_book(&db, &id(1))
            .unwrap()
            .current_listings()
            .next()
            .is_none()
    );
}
#[test]
fn new_listing_accepts_the_existing_utc_timezone_label() {
    let (_, _, mut db) = fixture();
    let mut value = listing(20, 10);
    value.timezone = "UTC".into();

    assert!(save_listing(&mut db, value.clone()).unwrap());
    assert_eq!(
        read_book(&db, &id(1))
            .unwrap()
            .current_listings()
            .next()
            .unwrap()
            .timezone,
        value.timezone
    );
}
#[test]
fn global_market_timezones_survive_encrypted_reopen_without_inference() {
    const ZONES: [&str; 19] = [
        "UTC",
        "America/New_York",
        "America/Chicago",
        "America/Toronto",
        "America/Mexico_City",
        "America/Sao_Paulo",
        "Europe/London",
        "Europe/Paris",
        "Europe/Zurich",
        "Africa/Johannesburg",
        "Asia/Dubai",
        "Asia/Kolkata",
        "Asia/Shanghai",
        "Asia/Hong_Kong",
        "Asia/Singapore",
        "Asia/Tokyo",
        "Asia/Seoul",
        "Australia/Sydney",
        "Pacific/Auckland",
    ];

    let (dir, key, mut db) = fixture();
    for (index, timezone) in ZONES.into_iter().enumerate() {
        let instrument_number = 1_000 + index as u32;
        save_instrument(
            &mut db,
            instrument(instrument_number, InstrumentKind::Stock),
        )
        .unwrap();
        let mut value = listing(2_000 + index as u32, instrument_number);
        value.periods[0].symbol = format!("TZ{index:02}");
        value.timezone = timezone.into();
        assert!(save_listing(&mut db, value).unwrap());
    }

    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("identity.db"), Some(&key)).unwrap();
    let book = read_book(&db, &id(1)).unwrap();
    let reopened: Vec<_> = book
        .current_listings()
        .map(|listing| listing.timezone.as_str())
        .collect();
    assert_eq!(reopened.len(), ZONES.len());
    for timezone in ZONES {
        assert!(reopened.contains(&timezone), "missing timezone {timezone}");
    }
}
#[test]
fn references_duplicates_and_replace_cannot_override_local_identity() {
    let (_, _, mut db) = fixture();
    save_listing(&mut db, listing(20, 10)).unwrap();
    assert!(save_listing(&mut db, listing(21, 11)).is_err());
    let mut bad = listing(22, 99);
    bad.periods[0].symbol = "OTHER".into();
    assert!(save_listing(&mut db, bad).is_err());
    let mut redefined = instrument(10, InstrumentKind::FundUnit);
    redefined.name = "attempted overwrite".into();
    assert!(save_instrument(&mut db, redefined).is_err());
    for table in [
        "security_catalogs",
        "identity_evidence",
        "instruments",
        "listings",
        "listing_versions",
        "listing_periods",
        "listing_commits",
    ] {
        assert!(
            db.write(|tx| tx.execute(
                &format!("INSERT OR REPLACE INTO {table} SELECT * FROM {table}"),
                []
            ))
            .is_err(),
            "{table}"
        );
    }
    assert!(db.write(|tx|tx.execute("INSERT INTO listing_periods SELECT catalog,listing,revision,ordinal+1,'ADDED',200,NULL FROM listing_periods",[])).is_err());
}
#[test]
fn direct_sql_cannot_publish_overlapping_codes_or_unreviewed_confirmation() {
    let (_, _, mut db) = fixture();
    save_listing(&mut db, listing(20, 10)).unwrap();
    let result=db.write(|tx| {
        tx.execute("INSERT INTO listings(catalog,id,instrument,venue,currency,timezone) VALUES (?1,?2,?3,'XSYN','USD','Etc/UTC')",[id(1),id(21),id(11)])?;
        tx.execute("INSERT INTO listing_versions(catalog,listing,revision,evidence,reason,recorded_ms) VALUES (?1,?2,1,?3,'conflict fixture',200)",[id(1),id(21),id(2)])?;
        tx.execute("INSERT INTO listing_periods VALUES (?1,?2,1,0,'SYN',100,NULL)",[id(1),id(21)])?;
        tx.execute("INSERT INTO listing_commits(seq,catalog,listing,revision,period_count,periods_sha) VALUES (2,?1,?2,1,1,zeroblob(32))",[id(1),id(21)])
    });
    assert!(result.is_err());
    let error = format!("{:?}", result.unwrap_err());
    assert!(error.contains("ambiguous listing code"), "{error}");
    assert_eq!(
        read_book(&db, &id(1)).unwrap().current_listings().count(),
        1
    );
    assert!(db.write(|tx|tx.execute("INSERT INTO identity_mappings(catalog,id,revision,left_id,right_id,relation,evidence,confidence,state,reviewer,reason,reviewed_ms,created_ms) VALUES (?1,?2,1,?3,?4,'depositary_underlying',?5,'high','confirmed',?6,'fake initial approval',300,200)",[id(1),id(30),id(11),id(10),id(2),id(40)])).is_err());
}

#[test]
fn direct_sql_rejects_foreign_references_null_review_and_replacing_decisions() {
    let (_dir, _key, mut db) = fixture();
    create_catalog(
        &mut db,
        LocalCatalog {
            id: id(9),
            label: "another local catalog".into(),
        },
    )
    .unwrap();
    assert!(
        db.write(|tx| tx.execute(
            "INSERT INTO instruments VALUES (?1,?2,'stock','foreign reference',?3,100)",
            [id(9), id(12), id(2)]
        ))
        .is_err()
    );
    assert!(
        db.write(|tx| tx.execute(
            "INSERT INTO listings VALUES (?1,?2,?3,'XSYN','USD','Etc/UTC')",
            [id(9), id(20), id(10)]
        ))
        .is_err()
    );
    let p = MappingVersion::propose(MappingProposal {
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
    save_mapping(&mut db, p).unwrap();
    assert!(db.write(|tx|tx.execute("INSERT INTO identity_mappings SELECT catalog,id,2,left_id,right_id,relation,evidence,confidence,'confirmed',NULL,'no reviewer',300,created_ms FROM identity_mappings",[])).is_err());
    assert!(
        db.write(|tx| tx.execute(
            "INSERT OR REPLACE INTO identity_mappings SELECT * FROM identity_mappings",
            []
        ))
        .is_err()
    );
    assert!(db.write(|tx|tx.execute("INSERT INTO identity_mappings SELECT ?1,?2,1,left_id,right_id,relation,evidence,confidence,state,reviewer,reason,reviewed_ms,created_ms FROM identity_mappings",[id(9),id(31)])).is_err());
    assert_eq!(
        read_book(&db, &id(1))
            .unwrap()
            .mapping(&id(30))
            .unwrap()
            .state,
        MappingState::Pending
    );
}
#[test]
fn sql_replay_keeps_code_reuse_order_and_rejects_unsealed_or_corrupt_history() {
    let (dir, key, mut db) = fixture();
    let mut first = listing(90, 10);
    save_listing(&mut db, first.clone()).unwrap();
    first.revision = 2;
    first.periods[0].to_ms = Some(200);
    save_listing(&mut db, first).unwrap();
    let mut next = listing(20, 11);
    next.periods[0].from_ms = 200;
    save_listing(&mut db, next).unwrap();
    let expected = read_book(&db, &id(1)).unwrap().snapshot();
    drop(db);
    let mut db = EncryptedDatabase::open(&dir.path().join("identity.db"), Some(&key)).unwrap();
    assert_eq!(read_book(&db, &id(1)).unwrap().snapshot(), expected);
    // A caller bypassing publication can leave an unsealed version; the reader
    // must fail closed rather than silently presenting a previous current head.
    db.write(|tx|tx.execute("INSERT INTO listing_versions SELECT catalog,listing,3,evidence,'unsealed',400 FROM listing_versions WHERE listing=?1 AND revision=2",[id(90)])).unwrap();
    assert!(read_book(&db, &id(1)).is_err());
    let (_dir, _key, mut corrupt) = fixture();
    save_listing(&mut corrupt, listing(20, 10)).unwrap();
    corrupt.write(|tx|tx.execute_batch("DROP TRIGGER listing_commits_no_update; UPDATE listing_commits SET periods_sha=zeroblob(32);")).unwrap();
    assert!(read_book(&corrupt, &id(1)).is_err());
}
