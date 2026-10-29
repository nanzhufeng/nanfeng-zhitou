use nanfeng_core::auth::*;

fn id(n: u32) -> String {
    format!("{n:032x}")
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
        let (ticket, principal, reference) = proof;
        if ticket != "synthetic-ticket" {
            return Err(AuthenticationError::Rejected);
        }
        AuthenticatedSession::new(principal, "synthetic-test".into(), reference, verified_ms)
    }
}

#[test]
fn owner_namespace_cannot_become_an_authenticated_session_without_a_verified_adapter() {
    let owner = id(1);
    let principal = id(2);
    let mut directory = IdentityDirectory::default();
    directory
        .register(
            OwnerIdentity::register(
                owner.clone(),
                principal.clone(),
                "synthetic-test".into(),
                100,
            )
            .unwrap(),
        )
        .unwrap();

    let mut sessions = LocalSessionBook::default();
    assert!(
        sessions
            .authenticate_for_owner(&UnconfiguredAdapter, (), &directory, &owner, 101,)
            .is_err()
    );
    assert!(sessions.authorize(&directory, &id(9), &owner).is_err());

    let active = sessions
        .authenticate_for_owner(
            &SyntheticAdapter,
            ("synthetic-ticket", principal, id(3)),
            &directory,
            &owner,
            101,
        )
        .unwrap();
    assert_eq!(
        sessions
            .authorize(&directory, active.reference(), &owner)
            .unwrap()
            .owner(),
        owner
    );
    assert!(
        sessions
            .authorize(&directory, active.reference(), &id(4))
            .is_err()
    );
    sessions.sign_out(active.reference()).unwrap();
    assert!(
        sessions
            .authorize(&directory, active.reference(), &owner)
            .is_err()
    );
}

#[test]
fn revocation_invalidates_live_session_but_does_not_delete_identity_history() {
    let owner = id(10);
    let principal = id(11);
    let mut directory = IdentityDirectory::default();
    directory
        .register(
            OwnerIdentity::register(
                owner.clone(),
                principal.clone(),
                "synthetic-test".into(),
                100,
            )
            .unwrap(),
        )
        .unwrap();
    let mut sessions = LocalSessionBook::default();
    let active = sessions
        .authenticate_for_owner(
            &SyntheticAdapter,
            ("synthetic-ticket", principal.clone(), id(12)),
            &directory,
            &owner,
            101,
        )
        .unwrap();
    directory.revoke(&principal, 1, 102).unwrap();
    assert!(
        sessions
            .authorize(&directory, active.reference(), &owner)
            .is_err()
    );
    assert_eq!(directory.identity(&owner).unwrap().principal(), principal);
}
