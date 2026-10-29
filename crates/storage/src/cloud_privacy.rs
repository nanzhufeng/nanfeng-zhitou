//! SQLCipher persistence for future cloud privacy decisions.  No transport.
use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::cloud_privacy::{OutboundClass, OutboundPermit};
use rusqlite::{Connection, params};

pub const SCHEMA: &str = include_str!("cloud_privacy.sql");
#[derive(Debug, thiserror::Error)]
pub enum CloudPrivacyError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
}
pub fn record_permit(
    db: &mut EncryptedDatabase,
    permit: &OutboundPermit,
) -> Result<(), CloudPrivacyError> {
    db.write(|tx| { tx.execute("INSERT INTO cloud_privacy_records(outcome,data_class,policy_id,summary_sha256,redaction_version,decided_ms) VALUES('permitted','sanitized_research_summary',?1,?2,?3,?4)",params![permit.policy_id(),permit.summary_fingerprint(),permit.redaction_version(),permit.authorized_at_ms()])?; Ok(()) })?;
    Ok(())
}
pub fn record_denial(
    db: &mut EncryptedDatabase,
    class: OutboundClass,
    decided_ms: i64,
) -> Result<(), CloudPrivacyError> {
    db.write(|tx| { tx.execute("INSERT INTO cloud_privacy_records(outcome,data_class,decided_ms) VALUES('denied',?1,?2)",params![class_name(class),decided_ms])?; Ok(()) })?;
    Ok(())
}
fn class_name(value: OutboundClass) -> &'static str {
    match value {
        OutboundClass::CashEvent => "cash_event",
        OutboundClass::Account => "account",
        OutboundClass::Principal => "principal",
        OutboundClass::Session => "session",
        OutboundClass::RecoveryMaterial => "recovery_material",
        OutboundClass::RawFile => "raw_file",
        OutboundClass::RawOcr => "raw_ocr",
        OutboundClass::Portfolio => "portfolio",
        OutboundClass::ReidentifiableData => "reidentifiable_data",
        OutboundClass::SanitizedResearchSummary => "sanitized_research_summary",
    }
}
pub fn audit_facts(cn: &Connection) -> Result<(u64, Vec<u8>), CloudPrivacyError> {
    let rows=cn.prepare("SELECT outcome,data_class,policy_id,summary_sha256,redaction_version,decided_ms FROM cloud_privacy_records ORDER BY seq")?.query_map([],|r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,Option<String>>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,Option<u16>>(4)?,r.get::<_,i64>(5)?)))?.collect::<Result<Vec<_>,_>>()?;
    let mut canonical = b"nanfeng/cloud-privacy-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&rows).map_err(|_| rusqlite::Error::InvalidQuery)?);
    Ok((rows.len() as u64, canonical))
}
