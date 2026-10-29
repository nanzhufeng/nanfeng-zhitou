use nanfeng_core::ai_routing::{DisplayModel, FrozenPlan, Mode, Risk};
use nanfeng_storage::{
    ai_routing::{self, read, save},
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
use rusqlite::params;
use sha2::{Digest, Sha256};

fn plan() -> FrozenPlan {
    FrozenPlan::new(
        "policy-v1".into(),
        Mode::AutoDeep,
        vec![Risk::ConflictingEvidence],
        100,
        "prompt-v1".into(),
        "schema-v1".into(),
        "privacy-v1".into(),
        "budget-v1".into(),
        "price-v1".into(),
    )
    .unwrap()
}

#[test]
fn frozen_route_is_immutable_and_tampering_is_detected() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("routing.db"),
        Some(&DatabaseKey::from_bytes([8; 32])),
    )
    .unwrap();
    db.migrate(&[Migration {
        version: 1,
        name: "routing",
        sql: ai_routing::SCHEMA,
    }])
    .unwrap();
    let id = "00000000000000000000000000000001";
    save(&mut db, id, &plan(), 101).unwrap();
    assert_eq!(read(&db, id).unwrap(), plan());
    assert!(
        db.write(|tx| tx.execute("UPDATE ai_frozen_plans SET created_ms=9", []))
            .is_err()
    );

    let mut forged = plan();
    forged.stages[0].display_model = DisplayModel::ClaudeFable5;
    let forged_bytes = serde_json::to_vec(&forged).unwrap();
    let forged_hash = format!("{:x}", Sha256::digest(&forged_bytes));
    db.write(|tx| {
        tx.execute_batch("DROP TRIGGER ai_frozen_plans_no_update;")?;
        tx.execute(
            "UPDATE ai_frozen_plans SET plan_json=?1, plan_sha256=?2",
            params![forged_bytes, forged_hash],
        )?;
        tx.execute_batch(
            "CREATE TRIGGER ai_frozen_plans_no_update BEFORE UPDATE ON ai_frozen_plans BEGIN SELECT RAISE(ABORT,'immutable AI plan'); END;",
        )?;
        Ok(())
    })
    .unwrap();
    assert!(read(&db, id).is_err());
}
