use nanfeng_core::fx_rates::{FxRateObservation, FxStatus};
use nanfeng_storage::{
    fx_rates::{self, list, save},
    vault::*,
};

fn rate(id: u32, base: &str, quote: &str, value: &str) -> FxRateObservation {
    FxRateObservation {
        id: format!("{id:032x}"),
        base_currency: base.into(),
        quote_currency: quote.into(),
        rate: Some(value.parse().unwrap()),
        effective_ms: 10,
        recorded_ms: 20,
        source: "fixture".into(),
        semantic_version: "v1".into(),
        status: FxStatus::Official,
    }
}

fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let directory = tempfile::tempdir().unwrap();
    let mut database = EncryptedDatabase::create(
        &directory.path().join("x.db"),
        Some(&DatabaseKey::from_bytes([9; 32])),
    )
    .unwrap();
    database
        .migrate(&[Migration {
            version: 1,
            name: "fx",
            sql: fx_rates::SCHEMA,
        }])
        .unwrap();
    (directory, database)
}

#[test]
fn fx_is_append_only_and_zero_is_rejected() {
    let (_directory, mut database) = database();
    let observation = rate(1, "EUR", "USD", "1.2");
    assert!(save(&mut database, &observation).unwrap());
    assert!(!save(&mut database, &observation).unwrap());
    assert!(save(&mut database, &rate(2, "EUR", "USD", "0")).is_err());
    assert!(
        database
            .write(|tx| tx.execute("UPDATE fx_rate_observations SET source='x'", []))
            .is_err()
    );
    assert!(
        database
            .write(|tx| tx.execute("DELETE FROM fx_rate_observations", []))
            .is_err()
    );
    assert!(
        database
            .write(|tx| tx.execute(
                "INSERT OR REPLACE INTO fx_rate_observations SELECT * FROM fx_rate_observations",
                []
            ))
            .is_err()
    );
    assert_eq!(list(&database).unwrap(), vec![observation]);
}

#[test]
fn integrity_read_rejects_relational_metadata_tampering_after_guard_removal() {
    let (_directory, mut database) = database();
    save(&mut database, &rate(3, "EUR", "USD", "1.2")).unwrap();
    database
        .write(|tx| {
            tx.execute("DROP TRIGGER fx_rate_observations_no_update", [])?;
            tx.execute("UPDATE fx_rate_observations SET source='tampered'", [])
        })
        .unwrap();
    assert!(list(&database).is_err());
}
