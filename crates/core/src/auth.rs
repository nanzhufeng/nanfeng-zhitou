//! Local identity and authentication ports.
//!
//! An account `owner` remains only a data namespace. This module establishes
//! the separate, verified-principal boundary needed before a caller may use a
//! protected local-data entry point. It deliberately owns neither passwords,
//! OAuth tokens, device secrets, nor provider configuration.

use crate::identity::valid_id;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AuthenticationError {
    #[error("身份或时间无效")]
    Invalid,
    #[error("认证适配器尚未配置")]
    Unconfigured,
    #[error("认证凭据被拒绝")]
    Rejected,
    #[error("主体或所有者未绑定")]
    Unbound,
    #[error("主体已被撤销")]
    Revoked,
    #[error("会话不存在、已退出或不属于该主体")]
    Session,
    #[error("身份绑定已存在或冲突")]
    Conflict,
    #[error("身份状态版本已变化")]
    Revision,
}

fn valid_time(value: i64) -> bool {
    (0..=253_402_300_799_999).contains(&value)
}

fn valid_adapter(value: &str) -> bool {
    (1..=64).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Provider status is explicit so absence of a real provider cannot turn into
/// a fabricated local login.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdapterState {
    Unconfigured,
    Ready { adapter: String },
}

/// A future provider owns the proof representation and its secret lifecycle.
/// The core only consumes the verified, non-secret session correlation it gets
/// back from that provider.
pub trait AuthenticationAdapter {
    type Proof;

    fn state(&self) -> AdapterState;
    fn authenticate(
        &self,
        proof: Self::Proof,
        verified_ms: i64,
    ) -> Result<AuthenticatedSession, AuthenticationError>;
}

/// Default runtime state before an approved provider is configured.
pub struct UnconfiguredAdapter;

impl AuthenticationAdapter for UnconfiguredAdapter {
    type Proof = ();

    fn state(&self) -> AdapterState {
        AdapterState::Unconfigured
    }

    fn authenticate(
        &self,
        _proof: Self::Proof,
        _verified_ms: i64,
    ) -> Result<AuthenticatedSession, AuthenticationError> {
        Err(AuthenticationError::Unconfigured)
    }
}

/// Immutable local binding. `principal` identifies an authenticated person at
/// a provider; `owner` scopes financial records. They are intentionally
/// separate concepts even when a future provider chooses equal identifier text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerIdentity {
    owner: String,
    principal: String,
    adapter: String,
    #[serde(with = "crate::integer_text")]
    registered_ms: i64,
}

impl OwnerIdentity {
    pub fn register(
        owner: String,
        principal: String,
        adapter: String,
        registered_ms: i64,
    ) -> Result<Self, AuthenticationError> {
        let value = Self {
            owner,
            principal,
            adapter,
            registered_ms,
        };
        value.validate()?;
        Ok(value)
    }

    pub fn validate(&self) -> Result<(), AuthenticationError> {
        if !valid_id(&self.owner)
            || !valid_id(&self.principal)
            || !valid_adapter(&self.adapter)
            || !valid_time(self.registered_ms)
        {
            return Err(AuthenticationError::Invalid);
        }
        Ok(())
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }
    pub fn principal(&self) -> &str {
        &self.principal
    }
    pub fn adapter(&self) -> &str {
        &self.adapter
    }
    pub fn registered_ms(&self) -> i64 {
        self.registered_ms
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrincipalState {
    Active,
    Revoked,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrincipalStatus {
    pub principal: String,
    pub revision: u32,
    pub state: PrincipalState,
    #[serde(with = "crate::integer_text")]
    pub changed_ms: i64,
}

impl PrincipalStatus {
    pub fn initial(principal: String, changed_ms: i64) -> Result<Self, AuthenticationError> {
        let value = Self {
            principal,
            revision: 1,
            state: PrincipalState::Active,
            changed_ms,
        };
        value.validate()?;
        Ok(value)
    }

    pub fn revoke(&self, expected: u32, changed_ms: i64) -> Result<Self, AuthenticationError> {
        self.validate()?;
        if expected != self.revision {
            return Err(AuthenticationError::Revision);
        }
        if self.state != PrincipalState::Active {
            return Err(AuthenticationError::Revoked);
        }
        if !valid_time(changed_ms) {
            return Err(AuthenticationError::Invalid);
        }
        Ok(Self {
            principal: self.principal.clone(),
            revision: self
                .revision
                .checked_add(1)
                .ok_or(AuthenticationError::Invalid)?,
            state: PrincipalState::Revoked,
            changed_ms,
        })
    }

    pub fn validate(&self) -> Result<(), AuthenticationError> {
        if !valid_id(&self.principal)
            || !matches!(
                (self.revision, self.state),
                (1, PrincipalState::Active) | (2, PrincipalState::Revoked)
            )
            || !valid_time(self.changed_ms)
        {
            return Err(AuthenticationError::Invalid);
        }
        Ok(())
    }
}

/// Replayable local identity facts. It stores no credential or live session.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityDirectory {
    identities: BTreeMap<String, OwnerIdentity>,
    statuses: BTreeMap<String, PrincipalStatus>,
}

impl IdentityDirectory {
    pub fn from_records(
        identities: impl IntoIterator<Item = OwnerIdentity>,
        statuses: impl IntoIterator<Item = PrincipalStatus>,
    ) -> Result<Self, AuthenticationError> {
        let mut value = Self::default();
        for identity in identities {
            identity.validate()?;
            if value
                .identities
                .insert(identity.owner.clone(), identity)
                .is_some()
            {
                return Err(AuthenticationError::Conflict);
            }
        }
        for status in statuses {
            status.validate()?;
            if value
                .statuses
                .insert(status.principal.clone(), status)
                .is_some()
            {
                return Err(AuthenticationError::Conflict);
            }
        }
        value.validate()?;
        Ok(value)
    }

    pub fn register(&mut self, identity: OwnerIdentity) -> Result<(), AuthenticationError> {
        identity.validate()?;
        if self.identities.contains_key(identity.owner())
            || self
                .identities
                .values()
                .any(|item| item.principal() == identity.principal())
        {
            return Err(AuthenticationError::Conflict);
        }
        let status = PrincipalStatus::initial(identity.principal.clone(), identity.registered_ms)?;
        self.statuses.insert(identity.principal.clone(), status);
        self.identities.insert(identity.owner.clone(), identity);
        Ok(())
    }

    pub fn identity(&self, owner: &str) -> Result<&OwnerIdentity, AuthenticationError> {
        self.identities
            .get(owner)
            .ok_or(AuthenticationError::Unbound)
    }

    pub fn status(&self, principal: &str) -> Result<&PrincipalStatus, AuthenticationError> {
        self.statuses
            .get(principal)
            .ok_or(AuthenticationError::Unbound)
    }

    pub fn revoke(
        &mut self,
        principal: &str,
        expected: u32,
        changed_ms: i64,
    ) -> Result<&PrincipalStatus, AuthenticationError> {
        let next = self.status(principal)?.revoke(expected, changed_ms)?;
        self.statuses.insert(principal.into(), next);
        self.status(principal)
    }

    pub fn identities(&self) -> impl Iterator<Item = &OwnerIdentity> {
        self.identities.values()
    }

    pub fn statuses(&self) -> impl Iterator<Item = &PrincipalStatus> {
        self.statuses.values()
    }

    pub fn validate(&self) -> Result<(), AuthenticationError> {
        for identity in self.identities.values() {
            identity.validate()?;
            let status = self.status(identity.principal())?;
            status.validate()?;
            if status.principal != identity.principal() {
                return Err(AuthenticationError::Invalid);
            }
        }
        if self.identities.len() != self.statuses.len() {
            return Err(AuthenticationError::Invalid);
        }
        Ok(())
    }
}

/// Provider-authenticated, in-memory session metadata. `reference` is a
/// non-secret correlation ID. A real session token remains owned by the future
/// provider/platform boundary and must never be serialized here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthenticatedSession {
    principal: String,
    adapter: String,
    reference: String,
    verified_ms: i64,
}

impl AuthenticatedSession {
    pub fn new(
        principal: String,
        adapter: String,
        reference: String,
        verified_ms: i64,
    ) -> Result<Self, AuthenticationError> {
        let value = Self {
            principal,
            adapter,
            reference,
            verified_ms,
        };
        value.validate()?;
        Ok(value)
    }
    fn validate(&self) -> Result<(), AuthenticationError> {
        if !valid_id(&self.principal)
            || !valid_adapter(&self.adapter)
            || !valid_id(&self.reference)
            || !valid_time(self.verified_ms)
        {
            return Err(AuthenticationError::Invalid);
        }
        Ok(())
    }
    pub fn principal(&self) -> &str {
        &self.principal
    }
    pub fn adapter(&self) -> &str {
        &self.adapter
    }
    pub fn reference(&self) -> &str {
        &self.reference
    }
    pub fn verified_ms(&self) -> i64 {
        self.verified_ms
    }
}

/// Capability supplied only after the directory and live session agree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorizedOwner {
    owner: String,
    principal: String,
    session_reference: String,
}

impl AuthorizedOwner {
    pub fn owner(&self) -> &str {
        &self.owner
    }
    pub fn principal(&self) -> &str {
        &self.principal
    }
    pub fn session_reference(&self) -> &str {
        &self.session_reference
    }
}

/// Runtime-only session lifecycle. Restarting the application intentionally
/// empties this book; the next access must authenticate again through an
/// adapter or follow a separately approved offline-unlock policy.
#[derive(Default)]
pub struct LocalSessionBook {
    sessions: BTreeMap<String, AuthenticatedSession>,
}

impl LocalSessionBook {
    pub fn session(&self, reference: &str) -> Result<&AuthenticatedSession, AuthenticationError> {
        self.sessions
            .get(reference)
            .ok_or(AuthenticationError::Session)
    }

    pub fn authenticate_for_owner<A: AuthenticationAdapter>(
        &mut self,
        adapter: &A,
        proof: A::Proof,
        directory: &IdentityDirectory,
        owner: &str,
        verified_ms: i64,
    ) -> Result<AuthenticatedSession, AuthenticationError> {
        let AdapterState::Ready {
            adapter: configured,
        } = adapter.state()
        else {
            return Err(AuthenticationError::Unconfigured);
        };
        if !valid_adapter(&configured) {
            return Err(AuthenticationError::Invalid);
        }
        let session = adapter.authenticate(proof, verified_ms)?;
        session.validate()?;
        let identity = directory.identity(owner)?;
        let status = directory.status(identity.principal())?;
        if status.state == PrincipalState::Revoked {
            return Err(AuthenticationError::Revoked);
        }
        if session.principal != identity.principal()
            || session.adapter != configured
            || session.adapter != identity.adapter()
            || self.sessions.contains_key(session.reference())
        {
            return Err(AuthenticationError::Session);
        }
        self.sessions
            .insert(session.reference.clone(), session.clone());
        Ok(session)
    }

    pub fn authorize(
        &self,
        directory: &IdentityDirectory,
        reference: &str,
        owner: &str,
    ) -> Result<AuthorizedOwner, AuthenticationError> {
        let session = self.session(reference)?;
        let identity = directory.identity(owner)?;
        let status = directory.status(identity.principal())?;
        if status.state == PrincipalState::Revoked {
            return Err(AuthenticationError::Revoked);
        }
        if session.principal != identity.principal() || session.adapter != identity.adapter() {
            return Err(AuthenticationError::Session);
        }
        Ok(AuthorizedOwner {
            owner: owner.into(),
            principal: session.principal.clone(),
            session_reference: session.reference.clone(),
        })
    }

    pub fn sign_out(
        &mut self,
        reference: &str,
    ) -> Result<AuthenticatedSession, AuthenticationError> {
        self.sessions
            .remove(reference)
            .ok_or(AuthenticationError::Session)
    }
}
