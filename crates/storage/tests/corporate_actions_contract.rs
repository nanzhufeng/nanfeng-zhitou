use nanfeng_core::{
    corporate_actions::{
        CorporateActionKind, CorporateActionObservation, CorporateActionResolution,
        CorporateActionState, CorporateActionTerms,
    },
    securities::*,
};
use nanfeng_storage::{
    corporate_actions::{self, CorporateActionQuery, list, resolve, save},
    events::audit_cash_store,
    securities::*,
    vault::*,
};

fn id(value: u32) -> String {
    format!("{value:032x}")
}

fn fixture() -> (tempfile::TempDir, EncryptedDatabase) {
    let directory = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &directory.path().join("corporate-actions.db"),
        Some(&DatabaseKey::from_bytes([6; 32])),
    )
    .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "events",
            sql: nanfeng_storage::events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "accounts",
            sql: nanfeng_storage::accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "security",
            sql: nanfeng_storage::securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "corporate actions",
            sql: corporate_actions::SCHEMA,
        },
    ])
    .unwrap();
    let owner = id(99);
    nanfeng_storage::accounts::register_currency(&mut db, &owner, "USD", 2, 1).unwrap();
    nanfeng_storage::accounts::set_currency_enabled(&mut db, &owner, "USD", 1, true, 1).unwrap();
    create_catalog(
        &mut db,
        LocalCatalog {
            id: id(1),
            label: "local".into(),
        },
    )
    .unwrap();
    save_evidence(
        &mut db,
        IdentityEvidence {
            catalog: id(1),
            id: id(2),
            source: "synthetic".into(),
            record_key: "corporate-action".into(),
            source_version: "1".into(),
            raw: vec![1],
            recorded_ms: 1,
        },
    )
    .unwrap();
    save_instrument(
        &mut db,
        Instrument {
            catalog: id(1),
            id: id(3),
            kind: InstrumentKind::Stock,
            name: "synthetic".into(),
            evidence: id(2),
            recorded_ms: 1,
        },
    )
    .unwrap();
    save_listing(
        &mut db,
        ListingVersion {
            catalog: id(1),
            id: id(4),
            instrument: id(3),
            venue: "XSYN".into(),
            currency: "USD".into(),
            timezone: "Asia/Shanghai".into(),
            revision: 1,
            periods: vec![SymbolPeriod {
                symbol: "SYN".into(),
                from_ms: 1,
                to_ms: None,
            }],
            evidence: id(2),
            reason: "fixture".into(),
            recorded_ms: 2,
        },
    )
    .unwrap();
    (directory, db)
}

fn action(number: u32, kind: CorporateActionKind) -> CorporateActionObservation {
    CorporateActionObservation {
        id: id(number),
        catalog: id(1),
        instrument: id(3),
        listing: id(4),
        listing_revision: 1,
        kind,
        state: CorporateActionState::Pending,
        effective_ms: 100,
        recorded_ms: 200,
        source: "synthetic".into(),
        semantic_version: "v1".into(),
        raw: vec![number as u8],
        terms: CorporateActionTerms {
            ratio_numerator: Some("2".parse().unwrap()),
            ratio_denominator: Some("1".parse().unwrap()),
            cash_per_unit: None,
            cash_in_lieu_per_fractional_successor_unit: None,
            successor_instrument: None,
            successors: vec![],
        },
    }
}

#[test]
fn source_facts_are_immutable_relation_bound_and_do_not_change_cash_ledger() {
    let (_directory, mut db) = fixture();
    let before = audit_cash_store(&db).unwrap();
    let split = action(10, CorporateActionKind::Split);
    assert!(save(&mut db, &split).unwrap());
    assert!(!save(&mut db, &split).unwrap());
    let after = audit_cash_store(&db).unwrap();
    assert_eq!(
        (before.commands, before.events),
        (after.commands, after.events)
    );
    assert_eq!(
        (after.audit_version, after.corporate_action_observations),
        (11, 1)
    );
    assert_eq!(list(&db, &id(1), &id(4), 1).unwrap(), vec![split]);
    assert!(
        db.write(|tx| tx.execute(
            "UPDATE corporate_action_observations SET state='unknown'",
            []
        ))
        .is_err()
    );
    assert!(
        db.write(|tx| tx.execute("DELETE FROM corporate_action_observations", []))
            .is_err()
    );
    let mut mismatch = action(11, CorporateActionKind::Split);
    mismatch.instrument = id(5);
    assert!(save(&mut db, &mismatch).is_err());
}

#[test]
fn invalid_or_ambiguous_facts_are_rejected_or_explicitly_unresolved() {
    let (_directory, mut db) = fixture();
    let mut invalid = action(20, CorporateActionKind::Split);
    invalid.terms.ratio_numerator = Some("0".parse().unwrap());
    assert!(save(&mut db, &invalid).is_err());

    let first = action(21, CorporateActionKind::Split);
    let mut contradictory = action(22, CorporateActionKind::Split);
    contradictory.terms.ratio_numerator = Some("3".parse().unwrap());
    contradictory.recorded_ms = 201;
    save(&mut db, &first).unwrap();
    save(&mut db, &contradictory).unwrap();
    assert_eq!(
        resolve(
            &db,
            CorporateActionQuery {
                catalog: &id(1),
                instrument: &id(3),
                listing: &id(4),
                listing_revision: 1,
                kind: CorporateActionKind::Split,
                effective_ms: 100,
                as_of_ms: 300,
            },
        )
        .unwrap(),
        CorporateActionResolution::Conflict
    );

    let mut unknown = action(23, CorporateActionKind::CashDividend);
    unknown.state = CorporateActionState::Unknown;
    unknown.terms = CorporateActionTerms {
        ratio_numerator: None,
        ratio_denominator: None,
        cash_per_unit: None,
        cash_in_lieu_per_fractional_successor_unit: None,
        successor_instrument: None,
        successors: vec![],
    };
    unknown.effective_ms = 101;
    unknown.recorded_ms = 202;
    save(&mut db, &unknown).unwrap();
    assert_eq!(
        resolve(
            &db,
            CorporateActionQuery {
                catalog: &id(1),
                instrument: &id(3),
                listing: &id(4),
                listing_revision: 1,
                kind: CorporateActionKind::CashDividend,
                effective_ms: 101,
                as_of_ms: 300,
            },
        )
        .unwrap(),
        CorporateActionResolution::Unknown
    );
}

#[test]
fn relational_or_raw_hash_tampering_is_detected_on_read() {
    let (_directory, mut db) = fixture();
    save(&mut db, &action(30, CorporateActionKind::Split)).unwrap();
    db.write(|tx| {
        tx.execute("DROP TRIGGER corporate_action_observations_no_update", [])?;
        tx.execute(
            "UPDATE corporate_action_observations SET raw_sha256=?1",
            [&"0".repeat(64)],
        )
    })
    .unwrap();
    assert!(list(&db, &id(1), &id(4), 1).is_err());
}
