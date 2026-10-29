use nanfeng_core::{
    cash_projection::BusinessPoint,
    events::{AccountContext, Evidence},
    liabilities::{
        LiabilityAction, LiabilityEvent, LiabilityFact, LiabilityHistory, LiabilityKind,
        LiabilitySpec,
    },
};
use nanfeng_storage::{liabilities as store, vault::*};

const DAY: i64 = 86_400_000;

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn context() -> AccountContext {
    AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    }
}

fn evidence(n: u32) -> Evidence {
    Evidence {
        source: "liability process probe".into(),
        natural_key: format!("liability-process-{n}"),
        version: "1".into(),
        raw: format!("synthetic liability process evidence {n}").into_bytes(),
    }
}

fn borrow() -> LiabilityEvent {
    LiabilityEvent {
        id: id(101),
        context: context(),
        evidence: evidence(1),
        action: LiabilityAction::Record {
            fact: LiabilityFact {
                kind: LiabilityKind::Borrow,
                amount: "1000".parse().unwrap(),
                at: BusinessPoint {
                    effective_ms: DAY,
                    order: 1,
                    order_domain: "confirmed-liability-sequence".into(),
                },
            },
        },
        recorded_ms: DAY + 100,
    }
}

fn spec() -> LiabilitySpec {
    LiabilitySpec {
        context: context(),
        history: Some(LiabilityHistory {
            flat_at: BusinessPoint {
                effective_ms: 0,
                order: 0,
                order_domain: "confirmed-liability-sequence".into(),
            },
            recorded_ms: 50,
            evidence: evidence(90),
        }),
        to: BusinessPoint {
            effective_ms: 60 * DAY,
            order: u32::MAX,
            order_domain: "confirmed-liability-sequence".into(),
        },
        known_ms: 70 * DAY,
    }
}

fn main() {
    if run().is_err() {
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = arguments[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&arguments[1]),
        Some(&DatabaseKey::from_bytes([43; 32])),
    )?;
    match mode {
        "before" => db.write(|connection| {
            connection.execute(
                "INSERT INTO liability_events VALUES(?1,?2,?3,'USD',86400100,'record',86400000,1,'confirmed-liability-sequence','1000',NULL,X'7B7D',?4)",
                rusqlite::params![id(101), id(1), id(2), "0".repeat(64)],
            )?;
            std::process::exit(121)
        })?,
        "after" => {
            store::save(&mut db, &borrow())?;
            std::process::exit(122)
        }
        "read" => {
            let events = store::list(&db, &context())?;
            let report = store::project(&db, &spec())?;
            println!(
                "{}:{}:{}",
                events.len(),
                report.outstanding_principal,
                report.cash_effect
            );
        }
        _ => return Err("mode".into()),
    }
    Ok(())
}
