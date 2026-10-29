use nanfeng_core::fund_platforms::FundPlatformCapability;
use nanfeng_storage::{fund_platform_profiles, fund_statement_snapshots as store};
#[path = "../test-support/fund_reconciliation_fixture.rs"]
mod fixture;
use fixture::*;

#[test]
fn statement_is_immutable_and_exact_retry_is_idempotent() {
    let (_dir, mut db) = database();
    let s = snapshot();
    store::save(&mut db, &s).unwrap();
    store::save(&mut db, &s).unwrap();
    assert_eq!(
        store::list(&db, &s.owner, &s.account).unwrap(),
        vec![s.clone()]
    );
    for sql in [
        "UPDATE fund_statement_snapshots SET currency='USD'",
        "DELETE FROM fund_statement_snapshots",
        "INSERT OR REPLACE INTO fund_statement_snapshots SELECT * FROM fund_statement_snapshots",
        "REPLACE INTO fund_statement_snapshots SELECT * FROM fund_statement_snapshots",
    ] {
        assert!(db.write(|tx| tx.execute(sql, [])).is_err(), "{sql}");
    }
    let mut conflict = s.clone();
    conflict.shares = "11".parse().unwrap();
    assert!(store::save(&mut db, &conflict).is_err());
    conflict.id = id(11);
    assert!(store::save(&mut db, &conflict).is_err());
    assert_eq!(store::load(&db, &s.id).unwrap(), s);
}
#[test]
fn invalid_values_dates_sources_and_identity_never_enter_store() {
    let (_dir, mut db) = database();
    let mut cases = vec![];
    let mut s = snapshot();
    s.shares = "-1".parse().unwrap();
    cases.push(s);
    let mut s = snapshot();
    s.nav = "0".parse().unwrap();
    cases.push(s);
    let mut s = snapshot();
    s.as_of_ms = 104;
    cases.push(s);
    let mut s = snapshot();
    s.disclosure_date_ms = 199;
    cases.push(s);
    let mut s = snapshot();
    s.recorded_ms = 209;
    cases.push(s);
    let mut s = snapshot();
    s.nav_date_ms = -1;
    cases.push(s);
    let mut s = snapshot();
    s.evidence_fingerprint = "missing".into();
    cases.push(s);
    let mut s = snapshot();
    s.owner.clear();
    cases.push(s);
    let mut s = snapshot();
    s.currency = "cny".into();
    cases.push(s);
    let mut s = snapshot();
    s.source_dedup.clear();
    cases.push(s);
    for s in cases {
        assert!(store::save(&mut db, &s).is_err(), "{s:?}");
    }
    assert!(store::list(&db, &id(2), &id(3)).unwrap().is_empty());
    let mut zero = snapshot();
    zero.shares = "0".parse().unwrap();
    store::save(&mut db, &zero).unwrap();
}
#[test]
fn profile_gate_binds_account_capability_enabled_state_and_manual_reviewer() {
    let (_dir, mut db) = database();
    let mut disabled = profile();
    disabled.id = id(6);
    disabled.enabled = false;
    fund_platform_profiles::save(&mut db, &disabled).unwrap();
    let mut nav_only = profile();
    nav_only.id = id(7);
    nav_only.capabilities = vec![FundPlatformCapability::OfficialNav];
    fund_platform_profiles::save(&mut db, &nav_only).unwrap();
    for profile_id in [id(6), id(7), id(99)] {
        let mut s = snapshot();
        s.profile_id = profile_id;
        assert!(store::save(&mut db, &s).is_err());
    }
    let mut s = snapshot();
    s.account = id(99);
    assert!(store::save(&mut db, &s).is_err());
    s = snapshot();
    s.capability = FundPlatformCapability::OfficialNav;
    assert!(store::save(&mut db, &s).is_err());
    s.capability = FundPlatformCapability::ManualConfirmation;
    assert!(store::save(&mut db, &s).is_err());
    s.reviewer = Some(id(9));
    store::save(&mut db, &s).unwrap();
    assert_eq!(store::load(&db, &s.id).unwrap(), s);
}
#[test]
fn reads_reject_hash_key_canonical_and_profile_tampering() {
    for mutation in [
        "UPDATE fund_statement_snapshots SET snapshot_sha256=printf('%064d',0)",
        "UPDATE fund_statement_snapshots SET currency='USD'",
        "UPDATE fund_statement_snapshots SET snapshot_json=CAST(snapshot_json || ' ' AS BLOB)",
        "DROP TRIGGER fund_platform_profiles_no_update; UPDATE fund_platform_profiles SET recorded_ms=999",
    ] {
        let (_dir, mut db) = database();
        store::save(&mut db, &snapshot()).unwrap();
        db.write(|tx| {
            tx.execute_batch(&format!(
                "DROP TRIGGER fund_statement_snapshots_no_update; {mutation}"
            ))
        })
        .unwrap();
        assert!(store::load(&db, &id(10)).is_err(), "{mutation}");
    }
}

#[test]
fn import_and_manual_permissions_are_not_interchangeable() {
    for (granted, requested) in [
        (
            FundPlatformCapability::ImportFile,
            FundPlatformCapability::ManualConfirmation,
        ),
        (
            FundPlatformCapability::ManualConfirmation,
            FundPlatformCapability::ImportFile,
        ),
    ] {
        let (_dir, mut db) = database();
        let mut p = profile();
        p.id = id(40);
        p.capabilities = vec![granted];
        fund_platform_profiles::save(&mut db, &p).unwrap();
        let mut s = snapshot();
        s.profile_id = p.id;
        s.capability = requested;
        s.reviewer = Some(id(9));
        assert!(store::save(&mut db, &s).is_err());
        s.capability = granted;
        store::save(&mut db, &s).unwrap();
    }
}
#[test]
fn canonical_snapshot_encoding_is_required_even_with_a_recomputed_hash() {
    use sha2::{Digest, Sha256};
    let (_dir, mut db) = database();
    let s = snapshot();
    store::save(&mut db, &s).unwrap();
    let b = serde_json::to_vec_pretty(&s).unwrap();
    let h = format!("{:x}", Sha256::digest(&b));
    db.write(|tx| {
        tx.execute_batch("DROP TRIGGER fund_statement_snapshots_no_update")?;
        tx.execute(
            "UPDATE fund_statement_snapshots SET snapshot_json=?1,snapshot_sha256=?2",
            rusqlite::params![b, h],
        )
    })
    .unwrap();
    assert!(store::load(&db, &s.id).is_err());
    assert!(store::save(&mut db, &s).is_err());
}
