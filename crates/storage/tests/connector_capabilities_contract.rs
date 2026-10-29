use nanfeng_core::connector_capabilities::{
    Authorization, AuthorizationDecision, CONNECTOR_CAPABILITY_VERSION, ConnectorCapability,
    ConnectorKind, Field, Format, Market, Operation, UpdateFrequency, VerificationStatus,
};
use nanfeng_storage::{
    connector_capabilities::{self, read, save},
    vault::*,
};
use rusqlite::params;
use sha2::{Digest, Sha256};

fn capability() -> ConnectorCapability {
    ConnectorCapability {
        version: CONNECTOR_CAPABILITY_VERSION.into(),
        kind: ConnectorKind::IbkrOfficialExport,
        markets: vec![Market::Us],
        formats: vec![Format::Csv],
        fields: vec![Field::CashBalance, Field::Position, Field::Trade],
        time_coverage: "statement_period_declared_by_file".into(),
        update_frequency: UpdateFrequency::OnDemandFile,
        authorization: Authorization::UserSelectedLocalFile,
        allowed_operations: vec![Operation::ImportFile],
        verification_status: VerificationStatus::Declared,
        raw_response_fingerprint: None,
    }
}
#[test]
fn capability_is_immutable_read_only_and_rehashed_write_intent_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("connector.db"),
        Some(&DatabaseKey::from_bytes([6; 32])),
    )
    .unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "connector",
        sql: connector_capabilities::SCHEMA,
    }])
    .unwrap();
    let id = "00000000000000000000000000000001";
    save(&mut db, id, &capability(), 1).unwrap();
    assert_eq!(read(&db, id).unwrap(), capability());
    assert_eq!(
        capability().authorize(Operation::TransferFunds),
        AuthorizationDecision::DeniedForbidden
    );
    let mut falsely_verified = capability();
    falsely_verified.verification_status = VerificationStatus::Verified;
    falsely_verified.raw_response_fingerprint = Some("0".repeat(64));
    assert!(
        save(
            &mut db,
            "00000000000000000000000000000002",
            &falsely_verified,
            2,
        )
        .is_err()
    );
    assert!(
        db.write(|tx| tx.execute("UPDATE connector_capability_facts SET recorded_ms=2", []))
            .is_err()
    );
    let mut forged = capability();
    forged.allowed_operations = vec![Operation::WriteAccount];
    let bytes = serde_json::to_vec(&forged).unwrap();
    let hash = format!("{:x}", Sha256::digest(&bytes));
    db.write(|tx| {
        tx.execute_batch("DROP TRIGGER connector_capability_facts_no_update")?;
        tx.execute(
            "UPDATE connector_capability_facts SET capability_json=?1, capability_sha256=?2",
            params![bytes, hash],
        )?;
        Ok(())
    })
    .unwrap();
    assert!(read(&db, id).is_err());
    let verified_bytes = serde_json::to_vec(&falsely_verified).unwrap();
    let verified_hash = format!("{:x}", Sha256::digest(&verified_bytes));
    db.write(|tx| {
        tx.execute(
            "UPDATE connector_capability_facts SET capability_json=?1, capability_sha256=?2",
            params![verified_bytes, verified_hash],
        )?;
        Ok(())
    })
    .unwrap();
    assert!(read(&db, id).is_err());
}
