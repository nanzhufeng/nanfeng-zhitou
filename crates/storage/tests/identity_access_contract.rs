use nanfeng_core::{
    accounts::AccountState,
    auth::{
        AdapterState, AuthenticatedSession, AuthenticationAdapter, AuthenticationError,
        LocalSessionBook, OwnerIdentity,
    },
    events::{Action, CashFact, Command, Evidence, NewEvent},
};
use nanfeng_storage::{
    accounts, events,
    identity_access::*,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};

fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn owner() -> String {
    id(1)
}
fn command() -> Command {
    Command {
        context: nanfeng_core::events::AccountContext {
            owner: owner(),
            account: id(2),
            currency: "USD".into(),
        },
        id: id(3),
        events: vec![NewEvent {
            id: id(4),
            evidence: Evidence {
                source: "synthetic-auth-fixture".into(),
                natural_key: "one".into(),
                version: "1".into(),
                raw: vec![0, 255],
            },
            action: Action::Record {
                fact: CashFact {
                    amount: "12.34".parse().unwrap(),
                    currency: "USD".into(),
                    effective_ms: 100,
                    order: 1,
                    order_domain: "confirmed".into(),
                },
            },
        }],
    }
}
fn catalog() -> [Migration<'static>; 3] {
    [
        Migration {
            version: 1,
            name: "cash",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "account_registry",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "local_identity",
            sql: SCHEMA,
        },
    ]
}
fn fixture() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("identity.db"),
        Some(&DatabaseKey::from_bytes([5; 32])),
    )
    .unwrap();
    db.migrate(&catalog()).unwrap();
    accounts::register_currency(&mut db, &owner(), "USD", 2, 100).unwrap();
    accounts::set_currency_enabled(&mut db, &owner(), "USD", 1, true, 100).unwrap();
    accounts::open_account(&mut db, &owner(), &id(2), "USD", 100).unwrap();
    accounts::set_account_state(&mut db, &owner(), &id(2), 1, AccountState::Active, 100).unwrap();
    (dir, db)
}

struct SyntheticAdapter;
impl AuthenticationAdapter for SyntheticAdapter {
    type Proof = (&'static str, String, String);
    fn state(&self) -> AdapterState {
        AdapterState::Ready {
            adapter: "synthetic-test".into(),
        }
    }
    fn authenticate(
        &self,
        proof: Self::Proof,
        verified_ms: i64,
    ) -> Result<AuthenticatedSession, AuthenticationError> {
        if proof.0 != "synthetic-ticket" {
            return Err(AuthenticationError::Rejected);
        }
        AuthenticatedSession::new(proof.1, "synthetic-test".into(), proof.2, verified_ms)
    }
}

#[test]
fn verified_session_is_required_for_protected_journal_access_and_signout_keeps_history() {
    let (_, mut db) = fixture();
    let principal = id(10);
    register_owner_identity(
        &mut db,
        &OwnerIdentity::register(owner(), principal.clone(), "synthetic-test".into(), 101).unwrap(),
    )
    .unwrap();
    let mut sessions = LocalSessionBook::default();
    assert!(read_authenticated(&db, &sessions, &id(99), &owner(), &command().context).is_err());
    let session = authenticate_owner(
        &mut db,
        &mut sessions,
        &SyntheticAdapter,
        ("synthetic-ticket", principal, id(11)),
        &owner(),
        102,
    )
    .unwrap();
    append_authenticated(&mut db, &sessions, session.reference(), &command(), || {
        Ok(102)
    })
    .unwrap();
    assert_eq!(
        read_authenticated(
            &db,
            &sessions,
            session.reference(),
            &owner(),
            &command().context
        )
        .unwrap()
        .records()
        .len(),
        1
    );
    sign_out_owner(&mut db, &mut sessions, session.reference(), 103).unwrap();
    assert!(
        append_authenticated(&mut db, &sessions, session.reference(), &command(), || Ok(
            104
        ))
        .is_err()
    );
    assert_eq!(
        events::read_journal(&db, &command().context)
            .unwrap()
            .records()
            .len(),
        1
    );
}

#[test]
fn owner_and_principal_bindings_are_immutable_and_revocation_is_audited() {
    let (_, mut db) = fixture();
    let principal = id(20);
    register_owner_identity(
        &mut db,
        &OwnerIdentity::register(owner(), principal.clone(), "synthetic-test".into(), 101).unwrap(),
    )
    .unwrap();
    assert!(
        register_owner_identity(
            &mut db,
            &OwnerIdentity::register(id(21), principal.clone(), "synthetic-test".into(), 102)
                .unwrap()
        )
        .is_err()
    );
    assert!(
        db.write(|tx| tx.execute("UPDATE auth_principals SET adapter='forged'", []))
            .is_err()
    );
    assert!(
        db.write(|tx| tx.execute(
            "INSERT OR REPLACE INTO auth_owner_bindings SELECT * FROM auth_owner_bindings",
            []
        ))
        .is_err()
    );
    let before = audit_identity_access(&db).unwrap();
    let store_before = events::audit_cash_store(&db).unwrap();
    revoke_principal(&mut db, &principal, 1, 103).unwrap();
    let after = audit_identity_access(&db).unwrap();
    assert_eq!(
        (before.principals, before.bindings, before.access_records),
        (1, 1, 1)
    );
    assert_eq!(
        (
            store_before.audit_version,
            store_before.authenticated_principals,
            store_before.authenticated_owner_bindings,
            store_before.identity_access_records
        ),
        (5, 1, 1, 1)
    );
    assert_eq!(after.access_records, 2);
    assert_ne!(before.facts_sha256, after.facts_sha256);
    assert_ne!(
        store_before.facts_sha256,
        events::audit_cash_store(&db).unwrap().facts_sha256
    );
    let mut sessions = LocalSessionBook::default();
    assert!(
        authenticate_owner(
            &mut db,
            &mut sessions,
            &SyntheticAdapter,
            ("synthetic-ticket", principal, id(22)),
            &owner(),
            104
        )
        .is_err()
    );
}

#[test]
fn identity_audit_rejects_a_tampered_state_history_even_when_the_latest_row_looks_valid() {
    let (_, mut db) = fixture();
    let principal = id(30);
    register_owner_identity(
        &mut db,
        &OwnerIdentity::register(owner(), principal.clone(), "synthetic-test".into(), 101).unwrap(),
    )
    .unwrap();
    revoke_principal(&mut db, &principal, 1, 102).unwrap();
    db.write(|tx| {
        tx.execute_batch("DROP TRIGGER auth_principal_states_no_delete;")?;
        tx.execute(
            "DELETE FROM auth_principal_states WHERE principal=?1 AND revision=1",
            [&principal],
        )?;
        tx.execute_batch("CREATE TRIGGER auth_principal_states_no_delete BEFORE DELETE ON auth_principal_states BEGIN SELECT RAISE(ABORT,'immutable identity state'); END;")
    })
    .unwrap();
    assert!(audit_identity_access(&db).is_err());
    assert!(events::audit_cash_store(&db).is_err());
}
