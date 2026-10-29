use nanfeng_core::cloud_privacy::{
    OutboundClass, ResearchAuthorization, SanitizedResearchSummary, authorize,
};
use nanfeng_storage::{
    cloud_privacy::{self, record_denial, record_permit},
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};

fn fixture() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("privacy.db");
    let mut db = EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([9; 32]))).unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "cloud_privacy",
        sql: cloud_privacy::SCHEMA,
    }])
    .unwrap();
    (dir, db)
}
#[test]
fn only_permit_metadata_and_body_free_denials_are_immutable() {
    let (_dir, mut db) = fixture();
    let summary = SanitizedResearchSummary::new(1, true, "aggregate sector change".into()).unwrap();
    let auth =
        ResearchAuthorization::grant("00000000000000000000000000000011".into(), 10, 20).unwrap();
    let permit = authorize(
        OutboundClass::SanitizedResearchSummary,
        Some(&summary),
        Some(&auth),
        11,
    )
    .unwrap();
    record_permit(&mut db, &permit).unwrap();
    record_denial(&mut db, OutboundClass::CashEvent, 12).unwrap();
    let facts = db
        .read(|cn| cloud_privacy::audit_facts(cn).map_err(|_| rusqlite::Error::InvalidQuery))
        .unwrap();
    assert_eq!(facts.0, 2);
    assert!(!String::from_utf8_lossy(&facts.1).contains("aggregate sector change"));
    assert!(
        db.write(|tx| tx.execute("UPDATE cloud_privacy_records SET decided_ms=99", []))
            .is_err()
    );
}
