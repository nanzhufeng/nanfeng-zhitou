use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::ai_routing::FrozenPlan;
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("ai_routing.sql");
#[derive(Debug, thiserror::Error)]
pub enum RoutingStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("invalid id or time")]
    Invalid,
}
pub fn save(
    db: &mut EncryptedDatabase,
    id: &str,
    plan: &FrozenPlan,
    created_ms: i64,
) -> Result<(), RoutingStoreError> {
    if id.len() != 32
        || !id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        || created_ms < 0
    {
        return Err(RoutingStoreError::Invalid);
    }
    plan.validate().map_err(|_| RoutingStoreError::Invalid)?;
    let bytes = serde_json::to_vec(plan)?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    db.write(|tx| {
        tx.execute(
            "INSERT INTO ai_frozen_plans VALUES(?1,?2,?3,?4)",
            params![id, bytes, hash, created_ms],
        )?;
        Ok(())
    })?;
    Ok(())
}
pub fn read(db: &EncryptedDatabase, id: &str) -> Result<FrozenPlan, RoutingStoreError> {
    Ok(db.read(|cn| {
        let (bytes, hash): (Vec<u8>, String) = cn.query_row(
            "SELECT plan_json,plan_sha256 FROM ai_frozen_plans WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if format!("{:x}", Sha256::digest(&bytes)) != hash {
            return Err(rusqlite::Error::InvalidQuery);
        };
        {
            let plan: FrozenPlan =
                serde_json::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?;
            plan.validate().map_err(|_| rusqlite::Error::InvalidQuery)?;
            Ok(plan)
        }
    })?)
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>), RoutingStoreError> {
    let rows = cn
        .prepare("SELECT id,plan_json,plan_sha256,created_ms FROM ai_frozen_plans ORDER BY id")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Vec<u8>>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (_, bytes, hash, _) in &rows {
        if format!("{:x}", Sha256::digest(bytes)) != *hash {
            return Err(RoutingStoreError::Invalid);
        }
        let plan: FrozenPlan = serde_json::from_slice(bytes)?;
        plan.validate().map_err(|_| RoutingStoreError::Invalid)?;
    }
    let mut v = b"nanfeng/ai-routing-audit/v1".to_vec();
    v.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, v))
}

#[cfg(test)]
mod tests {
    use super::{SCHEMA, audit_facts};
    use crate::vault::{DatabaseKey, EncryptedDatabase, Migration};
    use nanfeng_core::ai_routing::{FrozenPlan, Mode, Risk};
    use sha2::{Digest, Sha256};

    fn test_plan() -> FrozenPlan {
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
    fn audit_rejects_a_rehashed_p0_conclusion_flag() {
        let directory = tempfile::tempdir().unwrap();
        let mut db = EncryptedDatabase::create(
            &directory.path().join("routing-audit.db"),
            Some(&DatabaseKey::from_bytes([4; 32])),
        )
        .unwrap();
        db.migrate(&[Migration {
            version: 1,
            name: "routing",
            sql: SCHEMA,
        }])
        .unwrap();
        let mut forged = test_plan();
        forged.preparation_stage.may_produce_investment_conclusion = true;
        let bytes = serde_json::to_vec(&forged).unwrap();
        let hash = format!("{:x}", Sha256::digest(&bytes));
        db.write(|transaction| {
            transaction.execute(
                "INSERT INTO ai_frozen_plans VALUES(?1, ?2, ?3, ?4)",
                rusqlite::params!["00000000000000000000000000000004", bytes, hash, 100],
            )?;
            Ok(())
        })
        .unwrap();
        assert!(db
        .read(|connection| audit_facts(connection).map_err(|_| rusqlite::Error::InvalidQuery))
        .is_err());
    }
}
