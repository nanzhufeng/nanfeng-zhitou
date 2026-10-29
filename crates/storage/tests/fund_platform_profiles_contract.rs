use nanfeng_core::fund_platforms::{FundPlatform, FundPlatformCapability, FundPlatformProfile};
use nanfeng_storage::{fund_platform_profiles, vault::*};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn profile(enabled: bool) -> FundPlatformProfile {
    FundPlatformProfile {
        id: id(1),
        platform: FundPlatform::Southern,
        account_reference: id(2),
        capabilities: vec![
            FundPlatformCapability::ImportFile,
            FundPlatformCapability::OfficialNav,
        ],
        enabled,
        consent_version: "v1".into(),
        recorded_ms: 1,
        source_summary: "local user approved profile".into(),
    }
}
#[test]
fn profile_is_opaque_immutable_and_never_implies_connection() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("p.db"),
        Some(&DatabaseKey::from_bytes([8; 32])),
    )
    .unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "profiles",
        sql: fund_platform_profiles::SCHEMA,
    }])
    .unwrap();
    let off = profile(false);
    fund_platform_profiles::save(&mut db, &off).unwrap();
    assert!(
        fund_platform_profiles::authorize(&db, &off.id, FundPlatformCapability::ImportFile)
            .is_err()
    );
    assert!(
        db.write(|tx| tx.execute("UPDATE fund_platform_profiles SET recorded_ms=2", []))
            .is_err()
    );
    let mut on = profile(true);
    on.id = id(3);
    fund_platform_profiles::save(&mut db, &on).unwrap();
    fund_platform_profiles::authorize(&db, &on.id, FundPlatformCapability::OfficialNav).unwrap();
    assert!(
        fund_platform_profiles::authorize(&db, &on.id, FundPlatformCapability::ManualConfirmation)
            .is_err()
    );
}
