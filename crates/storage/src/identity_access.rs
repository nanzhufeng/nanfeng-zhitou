//! SQLCipher persistence for the local identity/authentication boundary.
//!
//! This module is not an authentication provider. It persists only immutable
//! bindings, revocation history and non-secret session correlation audits.

use crate::{
    events,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{
    auth::{
        AuthenticatedSession, AuthenticationAdapter, AuthenticationError, IdentityDirectory,
        LocalSessionBook, OwnerIdentity, PrincipalState, PrincipalStatus,
    },
    events::{AccountContext, Command, Journal},
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const SCHEMA: &str = include_str!("identity_access.sql");

#[derive(Debug, thiserror::Error)]
pub enum IdentityAccessError {
    #[error(transparent)]
    Authentication(#[from] AuthenticationError),
    #[error(transparent)]
    Journal(#[from] Box<events::JournalError>),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Encoding(#[from] serde_json::Error),
    #[error("身份注册表不完整或不一致")]
    Corrupt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AccessRecord {
    seq: i64,
    owner: String,
    principal: String,
    action: String,
    session_reference: Option<String>,
    recorded_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IdentityAuditSnapshot {
    identities: Vec<OwnerIdentity>,
    statuses: Vec<PrincipalStatus>,
    records: Vec<AccessRecord>,
}

pub(crate) struct IdentityAuditFacts {
    pub principals: u64,
    pub bindings: u64,
    pub access_records: u64,
    pub canonical: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityAccessAudit {
    pub principals: u64,
    pub bindings: u64,
    pub access_records: u64,
    pub facts_sha256: String,
}

fn snapshot(
    cn: &Connection,
) -> Result<(IdentityDirectory, IdentityAuditSnapshot), IdentityAccessError> {
    let identities = cn.prepare("SELECT b.owner,p.id,p.adapter,b.registered_ms FROM auth_owner_bindings b JOIN auth_principals p ON p.id=b.principal ORDER BY b.owner")?
            .query_map([], |r| OwnerIdentity::register(r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?).map_err(|_| rusqlite::Error::InvalidQuery))?
            .collect::<Result<Vec<_>, _>>()?;
    let history = cn.prepare("SELECT principal,revision,state,changed_ms FROM auth_principal_states ORDER BY principal,revision")?
            .query_map([], |r| {
                let state: String=r.get(2)?;
                let state=match state.as_str() { "active"=>PrincipalState::Active, "revoked"=>PrincipalState::Revoked, _=>return Err(rusqlite::Error::InvalidQuery) };
                Ok(PrincipalStatus { principal:r.get(0)?,revision:r.get(1)?,state,changed_ms:r.get(3)? })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    let mut grouped = BTreeMap::<String, Vec<PrincipalStatus>>::new();
    for status in &history {
        grouped
            .entry(status.principal.clone())
            .or_default()
            .push(status.clone());
    }
    let mut statuses = Vec::with_capacity(grouped.len());
    for records in grouped.values() {
        if !matches!(
            records.as_slice(),
            [PrincipalStatus {
                revision: 1,
                state: PrincipalState::Active,
                ..
            }] | [
                PrincipalStatus {
                    revision: 1,
                    state: PrincipalState::Active,
                    ..
                },
                PrincipalStatus {
                    revision: 2,
                    state: PrincipalState::Revoked,
                    ..
                }
            ]
        ) || records
            .windows(2)
            .any(|pair| pair[1].changed_ms < pair[0].changed_ms)
        {
            return Err(IdentityAccessError::Corrupt);
        }
        statuses.push(records.last().expect("nonempty state history").clone());
    }
    let records = cn.prepare("SELECT seq,owner,principal,action,session_reference,recorded_ms FROM auth_access_records ORDER BY seq")?
            .query_map([], |r| Ok(AccessRecord { seq:r.get(0)?, owner:r.get(1)?, principal:r.get(2)?, action:r.get(3)?, session_reference:r.get(4)?, recorded_ms:r.get(5)? }))?
            .collect::<Result<Vec<_>, _>>()?;
    Ok((
        IdentityDirectory::from_records(identities.clone(), statuses.clone())?,
        IdentityAuditSnapshot {
            identities,
            statuses: history,
            records,
        },
    ))
}

fn directory_snapshot(
    db: &EncryptedDatabase,
) -> Result<(IdentityDirectory, IdentityAuditSnapshot), IdentityAccessError> {
    Ok(db.read(|cn| snapshot(cn).map_err(|_| rusqlite::Error::InvalidQuery))?)
}

pub fn read_directory(db: &EncryptedDatabase) -> Result<IdentityDirectory, IdentityAccessError> {
    Ok(directory_snapshot(db)?.0)
}

fn record(
    db: &mut EncryptedDatabase,
    owner: &str,
    principal: &str,
    action: &str,
    session_reference: Option<&str>,
    recorded_ms: i64,
) -> Result<(), IdentityAccessError> {
    db.write(|tx| {
        tx.execute("INSERT INTO auth_access_records(owner,principal,action,session_reference,recorded_ms) VALUES(?1,?2,?3,?4,?5)", params![owner,principal,action,session_reference,recorded_ms])?;
        Ok(())
    })?;
    Ok(())
}

pub fn register_owner_identity(
    db: &mut EncryptedDatabase,
    identity: &OwnerIdentity,
) -> Result<(), IdentityAccessError> {
    identity.validate()?;
    db.write(|tx| {
        tx.execute("INSERT INTO auth_principals(id,adapter,created_ms) VALUES(?1,?2,?3)", params![identity.principal(),identity.adapter(),identity.registered_ms()])?;
        tx.execute("INSERT INTO auth_owner_bindings(owner,principal,registered_ms) VALUES(?1,?2,?3)", params![identity.owner(),identity.principal(),identity.registered_ms()])?;
        tx.execute("INSERT INTO auth_principal_states(principal,revision,state,changed_ms) VALUES(?1,1,'active',?2)", params![identity.principal(),identity.registered_ms()])?;
        tx.execute("INSERT INTO auth_access_records(owner,principal,action,session_reference,recorded_ms) VALUES(?1,?2,'bound',NULL,?3)", params![identity.owner(),identity.principal(),identity.registered_ms()])?;
        Ok(())
    })?;
    read_directory(db)?;
    Ok(())
}

pub fn authenticate_owner<A: AuthenticationAdapter>(
    db: &mut EncryptedDatabase,
    sessions: &mut LocalSessionBook,
    adapter: &A,
    proof: A::Proof,
    owner: &str,
    verified_ms: i64,
) -> Result<AuthenticatedSession, IdentityAccessError> {
    let directory = read_directory(db)?;
    let session =
        sessions.authenticate_for_owner(adapter, proof, &directory, owner, verified_ms)?;
    record(
        db,
        owner,
        session.principal(),
        "authenticated",
        Some(session.reference()),
        verified_ms,
    )?;
    Ok(session)
}

pub fn sign_out_owner(
    db: &mut EncryptedDatabase,
    sessions: &mut LocalSessionBook,
    reference: &str,
    recorded_ms: i64,
) -> Result<(), IdentityAccessError> {
    let session = sessions.session(reference)?.clone();
    let directory = read_directory(db)?;
    let owner = directory
        .identities()
        .find(|i| i.principal() == session.principal())
        .ok_or(IdentityAccessError::Corrupt)?;
    record(
        db,
        owner.owner(),
        session.principal(),
        "signed_out",
        Some(reference),
        recorded_ms,
    )?;
    sessions.sign_out(reference)?;
    Ok(())
}

pub fn revoke_principal(
    db: &mut EncryptedDatabase,
    principal: &str,
    expected_revision: u32,
    changed_ms: i64,
) -> Result<(), IdentityAccessError> {
    let directory = read_directory(db)?;
    let owner = directory
        .identities()
        .find(|i| i.principal() == principal)
        .ok_or(AuthenticationError::Unbound)?;
    let next = directory
        .status(principal)?
        .revoke(expected_revision, changed_ms)?;
    db.write(|tx| {
        tx.execute("INSERT INTO auth_principal_states(principal,revision,state,changed_ms) VALUES(?1,?2,'revoked',?3)", params![principal,next.revision,changed_ms])?;
        tx.execute("INSERT INTO auth_access_records(owner,principal,action,session_reference,recorded_ms) VALUES(?1,?2,'revoked',NULL,?3)", params![owner.owner(),principal,changed_ms])?;
        Ok(())
    })?;
    read_directory(db)?;
    Ok(())
}

fn check_context(owner: &str, context: &AccountContext) -> Result<(), IdentityAccessError> {
    if owner != context.owner {
        Err(AuthenticationError::Session.into())
    } else {
        Ok(())
    }
}

pub fn read_authenticated(
    db: &EncryptedDatabase,
    sessions: &LocalSessionBook,
    reference: &str,
    owner: &str,
    context: &AccountContext,
) -> Result<Journal, IdentityAccessError> {
    let directory = read_directory(db)?;
    let authorized = sessions.authorize(&directory, reference, owner)?;
    check_context(authorized.owner(), context)?;
    events::read_journal(db, context).map_err(|error| IdentityAccessError::Journal(Box::new(error)))
}

pub fn append_authenticated(
    db: &mut EncryptedDatabase,
    sessions: &LocalSessionBook,
    reference: &str,
    command: &Command,
    clock: impl FnMut() -> Result<i64, events::JournalError>,
) -> Result<events::Receipt, IdentityAccessError> {
    let directory = read_directory(db)?;
    let authorized = sessions.authorize(&directory, reference, &command.context.owner)?;
    check_context(authorized.owner(), &command.context)?;
    events::append(db, command, clock)
        .map_err(|error| IdentityAccessError::Journal(Box::new(error)))
}

pub fn audit_identity_access(
    db: &EncryptedDatabase,
) -> Result<IdentityAccessAudit, IdentityAccessError> {
    let facts = db.read(|cn| audit_facts(cn).map_err(|_| rusqlite::Error::InvalidQuery))?;
    Ok(IdentityAccessAudit {
        principals: facts.principals,
        bindings: facts.bindings,
        access_records: facts.access_records,
        facts_sha256: format!("{:x}", Sha256::digest(facts.canonical)),
    })
}

pub(crate) fn audit_facts(cn: &Connection) -> Result<IdentityAuditFacts, IdentityAccessError> {
    let (directory, snapshot) = snapshot(cn)?;
    let mut canonical = b"nanfeng/local-identity-audit/v1".to_vec();
    canonical.extend(serde_json::to_vec(&snapshot)?);
    Ok(IdentityAuditFacts {
        principals: directory.statuses().count() as u64,
        bindings: directory.identities().count() as u64,
        access_records: snapshot.records.len() as u64,
        canonical,
    })
}
