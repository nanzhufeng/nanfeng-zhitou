use nanfeng_market_data::{ECB_URL, parse_ecb};

const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<gesmes:Envelope xmlns:gesmes="http://www.gesmes.org/xml/2002-08-01" xmlns="http://www.ecb.int/vocabulary/2002-08-01/eurofxref">
<gesmes:subject>Reference rates</gesmes:subject><gesmes:Sender><gesmes:name>European Central Bank</gesmes:name></gesmes:Sender>
<Cube><Cube time="2026-09-01"><Cube currency="USD" rate="1.2500"/><Cube currency="CNY" rate="7.12345678901234567890"/></Cube></Cube></gesmes:Envelope>"#;

#[test]
fn frozen_official_payload_matches_independently_recorded_facts() {
    let observation = parse_ecb(
        include_bytes!("fixtures/ecb-20260901.xml"),
        "2026-09-02T09:11:00Z",
    )
    .unwrap();
    assert_eq!(
        observation.raw_sha256,
        "384fd0f800250f4d37c646546e73185b2ca3d1c16a1d18cfccb6cfbe43245017"
    );
    assert_eq!(observation.provider_date, "2026-09-01");
    assert_eq!(observation.rates.len(), 29);
    assert_eq!(observation.rates["USD"].source_text, "1.1590");
    assert_eq!(observation.rates["CNY"].source_text, "7.7911");
    assert_eq!(observation.rates["HKD"].source_text, "9.0877");
}

#[test]
fn official_reference_shape_preserves_direction_precision_and_distinct_times() {
    let observation = parse_ecb(XML.as_bytes(), "2026-09-02T12:00:00Z").unwrap();
    assert_eq!(observation.source_url, ECB_URL);
    assert_eq!(observation.base, "EUR");
    assert_eq!(observation.quote_convention, "quote_per_base");
    assert_eq!(observation.usage, "reference_only");
    assert_eq!(observation.provider_date, "2026-09-01");
    assert_eq!(observation.fetched_at, "2026-09-02T12:00:00Z");
    assert_eq!(observation.published_at, None);
    assert_eq!(observation.rates["USD"].value.to_string(), "1.25");
    assert_eq!(observation.rates["USD"].source_text, "1.2500");
    assert_eq!(
        observation.rates["CNY"].value.to_string(),
        "7.1234567890123456789"
    );
    assert!(!observation.rates.contains_key("HKD"));
    let json = serde_json::to_value(observation).unwrap();
    assert!(json["rates"]["USD"]["value"].is_string());
}

#[test]
fn malformed_foreign_duplicate_and_inexact_inputs_are_rejected() {
    let now = "2026-09-02T12:00:00Z";
    for bad in [
        XML.replace("rate=\"1.2500\"", "rate=\"0\""),
        XML.replace("rate=\"1.2500\"", "rate=\"-1\""),
        XML.replace("rate=\"1.2500\"", "rate=\"1e2\""),
        XML.replace(
            "rate=\"1.2500\"",
            "rate=\"0.12345678901234567890123456789\"",
        ),
        XML.replace("currency=\"CNY\"", "currency=\"USD\""),
        XML.replace("currency=\"USD\"", "currency=\"EUR\""),
        XML.replace("2026-09-01", "2026-09-03"),
        XML.replace("2026-09-01", "2026-02-30"),
        XML.replace("http://www.ecb.int/", "https://foreign.invalid/"),
        XML.replace(
            "<Cube><Cube",
            "<!DOCTYPE Cube SYSTEM 'file:///private'><Cube><Cube",
        ),
        XML.replace("</gesmes:Envelope>", ""),
        format!("{XML}{XML}"),
        " ".repeat(65_537),
    ] {
        assert!(parse_ecb(bad.as_bytes(), now).is_err());
    }
    assert!(parse_ecb(&[0xff], now).is_err());
    assert!(parse_ecb(XML.as_bytes(), "2026-09-02T20:00:00+08:00").is_err());
}

#[test]
fn encrypted_reference_round_trip_retains_raw_evidence_and_cache_semantics() {
    use nanfeng_market_data::repository::{self, IMMUTABLE_GUARDS_SQL, SCHEMA_SQL};
    use nanfeng_storage::vault::{DatabaseKey, EncryptedDatabase, Migration};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("references.db");
    let key = DatabaseKey::from_bytes([71; 32]);
    let mut db = EncryptedDatabase::create(&path, Some(&key)).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "reference-test",
            sql: SCHEMA_SQL,
        },
        Migration {
            version: 2,
            name: "reference-immutable-guards",
            sql: IMMUTABLE_GUARDS_SQL,
        },
    ])
    .unwrap();
    assert!(
        repository::latest(&db, "2026-09-02T12:00:00Z")
            .unwrap()
            .is_none()
    );
    repository::append(&mut db, XML.as_bytes(), "2026-09-02T12:00:00Z").unwrap();
    drop(db);
    let mut db = EncryptedDatabase::open(&path, Some(&key)).unwrap();
    let restored = repository::latest(&db, "2026-09-02T12:05:00Z")
        .unwrap()
        .unwrap();
    assert_eq!(
        restored.observation.rates["CNY"].source_text,
        "7.12345678901234567890"
    );
    assert_eq!(restored.record_count, 1);
    assert_eq!(restored.state, "lastKnownReference");
    let raw: Vec<u8> = db
        .read(|c| {
            c.query_row(
                "SELECT raw_xml FROM reference_probe_observations",
                [],
                |r| r.get(0),
            )
        })
        .unwrap();
    assert_eq!(raw, XML.as_bytes());
    repository::append(&mut db, XML.as_bytes(), "2026-09-02T12:00:00Z").unwrap();
    assert!(repository::append(&mut db, b"<broken>", "2026-09-02T12:06:00Z").is_err());
    assert_eq!(
        repository::latest(&db, "2026-09-02T12:07:00Z")
            .unwrap()
            .unwrap()
            .record_count,
        1
    );
    assert_eq!(
        repository::latest(&db, "2026-09-05T12:00:00Z")
            .unwrap()
            .unwrap()
            .state,
        "staleReference"
    );
    assert_eq!(
        repository::latest(&db, "2026-09-01T12:00:00Z")
            .unwrap()
            .unwrap()
            .state,
        "clockInvalid"
    );
    let revised = XML.replace("1.2500", "1.2600");
    repository::append(&mut db, revised.as_bytes(), "2026-09-02T12:08:00Z").unwrap();
    let conflict = repository::latest(&db, "2026-09-02T12:09:00Z")
        .unwrap()
        .unwrap();
    assert_eq!(conflict.record_count, 2);
    assert_eq!(conflict.state, "sourceRevisionPending");
    let newer = XML.replace("2026-09-01", "2026-09-02");
    repository::append(&mut db, newer.as_bytes(), "2026-09-02T16:00:00Z").unwrap();
    repository::append(&mut db, XML.as_bytes(), "2026-09-02T16:01:00Z").unwrap();
    assert_eq!(
        repository::latest(&db, "2026-09-02T16:02:00Z")
            .unwrap()
            .unwrap()
            .observation
            .provider_date,
        "2026-09-02"
    );
    assert!(db
        .write(|tx| tx.execute("UPDATE reference_probe_observations SET metadata_json='{}' WHERE provider_date='2026-09-02'", []))
        .is_err());
    db.write(|tx| {
        tx.execute_batch("DROP TRIGGER reference_probe_no_update;")?;
        tx.execute(
            "UPDATE reference_probe_observations SET metadata_json='{}' WHERE provider_date='2026-09-02'",
            [],
        )?;
        tx.execute_batch("CREATE TRIGGER reference_probe_no_update BEFORE UPDATE ON reference_probe_observations BEGIN SELECT RAISE(ABORT,'immutable reference observation'); END;")
    })
    .unwrap();
    assert!(repository::latest(&db, "2026-09-02T16:02:00Z").is_err());
}

#[test]
fn guard_migration_preserves_existing_observation_and_blocks_replace_or_delete() {
    use nanfeng_market_data::repository::{self, IMMUTABLE_GUARDS_SQL, SCHEMA_SQL};
    use nanfeng_storage::vault::{DatabaseKey, EncryptedDatabase, Migration};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("guard-upgrade.db");
    let mut db =
        EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([73; 32]))).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "reference-v1",
        sql: SCHEMA_SQL,
    }])
    .unwrap();
    repository::append(&mut db, XML.as_bytes(), "2026-09-02T12:00:00Z").unwrap();
    let before = repository::latest(&db, "2026-09-02T12:05:00Z")
        .unwrap()
        .unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "reference-v1",
            sql: SCHEMA_SQL,
        },
        Migration {
            version: 2,
            name: "reference-immutable-guards",
            sql: IMMUTABLE_GUARDS_SQL,
        },
    ])
    .unwrap();
    assert_eq!(
        repository::latest(&db, "2026-09-02T12:05:00Z")
            .unwrap()
            .unwrap()
            .observation,
        before.observation
    );
    assert!(
        db.write(|tx| tx.execute("DELETE FROM reference_probe_observations", []))
            .is_err()
    );
    assert!(db.write(|tx| tx.execute("INSERT OR REPLACE INTO reference_probe_observations SELECT * FROM reference_probe_observations", [])).is_err());
}
