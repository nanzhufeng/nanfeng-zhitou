//! Shared synthetic data for independently launched cash recovery contracts.
use nanfeng_core::events::*;
#[path = "cash_analysis_fixture.rs"]
mod cash_analysis_fixture;
#[path = "registry_fixture.rs"]
mod registry_fixture;
#[path = "securities_fixture.rs"]
mod securities_fixture;
use nanfeng_storage::{
    events::*,
    vault::{EncryptedDatabase, Migration},
};
use registry_fixture::ready_account as register_account;
fn id(n: u32) -> String {
    format!("{n:032x}")
}
pub fn context(n: u32) -> AccountContext {
    AccountContext {
        owner: id(n),
        account: id(n + 100),
        currency: "USD".into(),
    }
}
pub fn command(n: u32) -> Command {
    Command {
        context: context(n),
        id: id(n + 200),
        events: vec![NewEvent {
            id: id(n + 300),
            evidence: Evidence {
                source: "cash-recovery-fixture".into(),
                natural_key: format!("{n}"),
                version: "1".into(),
                raw: vec![0, 255, 16, 128],
            },
            action: Action::Record {
                fact: CashFact {
                    amount: "9007199254740993.12345678".parse().unwrap(),
                    currency: "USD".into(),
                    effective_ms: 100,
                    order: 1,
                    order_domain: "confirmed".into(),
                },
            },
        }],
    }
}
pub fn catalog() -> [Migration<'static>; 5] {
    [
        Migration {
            version: 1,
            name: "cash_recovery_fixture",
            sql: SCHEMA,
        },
        Migration {
            version: 2,
            name: "account_registry",
            sql: nanfeng_storage::accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "security_identity",
            sql: nanfeng_storage::securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "cash_analysis",
            sql: nanfeng_storage::cash_analysis::SCHEMA,
        },
        Migration {
            version: 5,
            name: "local_identity_access",
            sql: nanfeng_storage::identity_access::SCHEMA,
        },
    ]
}
pub fn populate(db: &mut EncryptedDatabase) {
    db.migrate(&catalog()).unwrap();
    securities_fixture::populate(db).unwrap();
    for n in [1, 2] {
        register_account(db, &context(n)).unwrap();
        nanfeng_storage::identity_access::register_owner_identity(
            db,
            &nanfeng_core::auth::OwnerIdentity::register(
                context(n).owner.clone(),
                id(800 + n),
                "synthetic-test".into(),
                100,
            )
            .unwrap(),
        )
        .unwrap();
        append(db, &command(n), || Ok(200)).unwrap();
    }
    let mut revision = command(1);
    revision.id = id(500);
    revision.events[0].id = id(501);
    revision.events[0].evidence.version = "2".into();
    let fact = revision.events[0].action.fact().unwrap().clone();
    revision.events[0].action = Action::Revise {
        target: id(301),
        fact,
        reason: "correction fixture".into(),
    };
    append(db, &revision, || Ok(200)).unwrap();
    let mut reverse = command(2);
    reverse.id = id(600);
    reverse.events[0].id = id(601);
    reverse.events[0].evidence.version = "2".into();
    reverse.events[0].action = Action::Reverse {
        target: id(302),
        reason: "cancel fixture".into(),
    };
    append(db, &reverse, || Ok(199)).unwrap();
    // Histories and old command receipts remain readable after write access ends.
    nanfeng_storage::accounts::set_account_state(
        db,
        &context(1).owner,
        &context(1).account,
        2,
        nanfeng_core::accounts::AccountState::Closed,
        300,
    )
    .unwrap();
    nanfeng_storage::accounts::set_currency_enabled(db, &context(2).owner, "USD", 2, false, 300)
        .unwrap();
    cash_analysis_fixture::populate(db, &context(1)).unwrap();
}
