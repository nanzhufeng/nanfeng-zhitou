use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::connector_capabilities::{
    CapabilityError, ConnectorCapability, VerificationStatus,
};
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("connector_capabilities.sql");
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] CapabilityError),
    #[error("连接器能力事实已损坏或无效")]
    Invalid,
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn valid_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|value| value.is_ascii_hexdigit() && !value.is_ascii_uppercase())
}
fn validate_offline(value: &ConnectorCapability) -> Result<(), StoreError> {
    value.validate()?;
    // This stage has no adapter or response-capture chain.  A future verified record must have
    // its own evidence model; it cannot be smuggled into a declared capability fact.
    if value.verification_status != VerificationStatus::Declared {
        return Err(StoreError::Invalid);
    }
    Ok(())
}

pub fn save(
    db: &mut EncryptedDatabase,
    id: &str,
    capability: &ConnectorCapability,
    recorded_ms: i64,
) -> Result<(), StoreError> {
    if !valid_id(id) || recorded_ms < 0 {
        return Err(StoreError::Invalid);
    }
    validate_offline(capability)?;
    let bytes = serde_json::to_vec(capability)?;
    let digest = hash(&bytes);
    db.write(|tx| {
        tx.execute(
            "INSERT INTO connector_capability_facts VALUES(?1,?2,?3,?4)",
            params![id, bytes, digest, recorded_ms],
        )?;
        Ok(())
    })?;
    Ok(())
}
pub fn read(db: &EncryptedDatabase, id: &str) -> Result<ConnectorCapability, StoreError> {
    if !valid_id(id) {
        return Err(StoreError::Invalid);
    }
    db.read(|cn| read_connection(cn, id).map_err(|_| rusqlite::Error::InvalidQuery))
        .map_err(Into::into)
}
fn read_connection(cn: &Connection, id: &str) -> Result<ConnectorCapability, StoreError> {
    let (bytes, digest): (Vec<u8>, String) = cn.query_row(
        "SELECT capability_json,capability_sha256 FROM connector_capability_facts WHERE id=?1",
        [id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    if hash(&bytes) != digest {
        return Err(StoreError::Invalid);
    }
    let value: ConnectorCapability = serde_json::from_slice(&bytes)?;
    validate_offline(&value)?;
    Ok(value)
}
pub(crate) fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let rows = cn.prepare("SELECT id,capability_json,capability_sha256,recorded_ms FROM connector_capability_facts ORDER BY id")?
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?, row.get::<_, String>(2)?, row.get::<_, i64>(3)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    for (id, bytes, digest, recorded_ms) in &rows {
        if !valid_id(id) || *recorded_ms < 0 || hash(bytes) != *digest {
            return Err(StoreError::Invalid);
        }
        let value: ConnectorCapability = serde_json::from_slice(bytes)?;
        validate_offline(&value)?;
    }
    let mut canonical = b"nanfeng/connector-capability-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, canonical))
}

#[cfg(test)]
mod tests {
    use super::{SCHEMA, audit_facts};
    use crate::vault::{DatabaseKey, EncryptedDatabase, Migration};
    use nanfeng_core::connector_capabilities::{
        ConnectorKind, VerificationStatus, declared_capability,
    };
    use sha2::{Digest, Sha256};

    #[test]
    fn audit_rejects_a_rehashed_verified_claim_without_a_verification_chain() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = EncryptedDatabase::create(
            &dir.path().join("connector-audit.db"),
            Some(&DatabaseKey::from_bytes([6; 32])),
        )
        .unwrap();
        db.migrate(&[Migration {
            version: 1,
            name: "connector",
            sql: SCHEMA,
        }])
        .unwrap();
        let mut forged = declared_capability(ConnectorKind::IbkrFlex);
        forged.verification_status = VerificationStatus::Verified;
        forged.raw_response_fingerprint = Some("0".repeat(64));
        let bytes = serde_json::to_vec(&forged).unwrap();
        let digest = format!("{:x}", Sha256::digest(&bytes));
        db.write(|tx| {
            tx.execute(
                "INSERT INTO connector_capability_facts VALUES(?1,?2,?3,1)",
                rusqlite::params!["00000000000000000000000000000001", bytes, digest],
            )?;
            Ok(())
        })
        .unwrap();
        assert!(
            db.read(|cn| audit_facts(cn).map_err(|_| rusqlite::Error::InvalidQuery))
                .is_err()
        );
    }
}
