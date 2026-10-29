//! Mandatory domain gate for cash journal restoration. The generic recovery
//! transport still serves other domains; cash callers use this typed wrapper.
use crate::{
    credentials::KeyRepository,
    events::{CashStoreAudit, audit_cash_store},
    managed::ManagedVault,
    recovery::{RecoveryError, VerifiedBackup},
    vault::VaultError,
};
use std::{path::Path, sync::Arc};

pub struct VerifiedCashBackup {
    backup: VerifiedBackup,
    audit: CashStoreAudit,
}
impl VerifiedCashBackup {
    /// Reject inconsistent commands, receipts or facts before creating a target.
    pub fn new(backup: VerifiedBackup) -> Result<Self, RecoveryError> {
        // Transport policy is supplied by its caller. It cannot grant this
        // domain implementation support for another data/algorithm contract.
        if !matches!(backup.manifest().data_version, 2..=57)
            || backup.manifest().algorithm_version != 1
        {
            return Err(RecoveryError::Incompatible);
        }
        let audit = backup
            .validate_domain(|db| audit_cash_store(db).map_err(|_| VaultError::InvalidVault))?;
        if audit.audit_version != backup.manifest().data_version {
            return Err(RecoveryError::Incompatible);
        }
        Ok(Self { backup, audit })
    }
    pub fn audit(&self) -> &CashStoreAudit {
        &self.audit
    }
    /// After re-encryption, all facts must still match the frozen source audit.
    /// ManagedVault publishes its new head only after this callback succeeds.
    pub fn restore_to_new<K: KeyRepository>(
        self,
        target: &Path,
        keys: Arc<K>,
    ) -> Result<ManagedVault<K>, RecoveryError> {
        let expected = self.audit;
        self.backup.restore_to_new(target, keys, move |db| {
            let actual = audit_cash_store(db).map_err(|_| VaultError::InvalidVault)?;
            if actual != expected {
                return Err(VaultError::InvalidVault);
            }
            Ok(())
        })
    }
}
