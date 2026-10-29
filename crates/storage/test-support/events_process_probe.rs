//! Synthetic, independently launched SQLCipher crash/concurrency fixture only.
#[cfg(target_os = "windows")]
fn main() {
    if probe::run().is_err() {
        eprintln!("cash event process contract failed");
        std::process::exit(1)
    }
}
#[cfg(not(target_os = "windows"))]
fn main() {
    std::process::exit(1)
}
#[cfg(target_os = "windows")]
mod probe {
    use nanfeng_core::{accounts::AccountState, events::*};
    use nanfeng_storage::{
        accounts,
        credentials::{KeyId, WindowsKeyStore},
        events::*,
        vault::EncryptedDatabase,
    };
    use std::{
        io::{Read, Write},
        path::PathBuf,
    };
    fn id(n: u32) -> String {
        format!("{n:032x}")
    }
    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        if args.len() != 3 {
            return Err("invalid arguments".into());
        }
        let mode = args[0].to_str().ok_or("mode")?;
        if ![
            "read",
            "write",
            "before",
            "after",
            "conflict",
            "registry",
            "close-before",
            "close-after",
            "disable",
            "new",
        ]
        .contains(&mode)
        {
            return Err("invalid mode".into());
        }
        let key_id: KeyId = args[2].to_str().ok_or("id")?.parse()?;
        let key = WindowsKeyStore::new()?.load(&key_id)?;
        let mut db = EncryptedDatabase::open(&PathBuf::from(&args[1]), Some(&key))?;
        let c = AccountContext {
            owner: id(1),
            account: id(2),
            currency: "USD".into(),
        };
        if mode == "registry" {
            println!(
                "{}",
                serde_json::json!({"account":accounts::read_account(&db,&c.owner,&c.account)?,"currency":accounts::read_currency(&db,&c.owner,&c.currency)?,"audit":audit_cash_store(&db)?})
            );
            return Ok(());
        }
        if mode != "read" {
            println!("READY");
            std::io::stdout().flush()?;
            let mut signal = [0];
            std::io::stdin().read_exact(&mut signal)?;
            if signal != *b"G" {
                return Err("invalid start".into());
            }
            if mode == "close-before" {
                db.write(|tx| {
                    tx.execute("UPDATE cash_accounts SET state='closed',revision=3,changed_ms=300 WHERE owner=?1 AND account=?2 AND revision=2",rusqlite::params![c.owner,c.account])?;
                    let n:i64=tx.query_row("SELECT COUNT(*) FROM account_history",[],|r|r.get(0))?;
                    assert_eq!(n,3);
                    std::process::exit(61)
                })?;
            }
            if mode == "close-after" {
                accounts::set_account_state(
                    &mut db,
                    &c.owner,
                    &c.account,
                    2,
                    AccountState::Closed,
                    300,
                )?;
                std::process::exit(62)
            }
            if mode == "disable" {
                accounts::set_currency_enabled(&mut db, &c.owner, &c.currency, 2, false, 300)?;
                return Ok(());
            }
            let events = (if mode == "new" { 20..22 } else { 10..12 })
                .map(|n| NewEvent {
                    id: id(n),
                    evidence: Evidence {
                        source: "process-fixture".into(),
                        natural_key: format!("{n}"),
                        version: "1".into(),
                        raw: if mode == "conflict" {
                            vec![1]
                        } else {
                            vec![0, 255, 16, 128]
                        },
                    },
                    action: Action::Record {
                        fact: CashFact {
                            amount: "9007199254740993.12345678"
                                .parse()
                                .expect("fixture decimal"),
                            currency: "USD".into(),
                            effective_ms: 100,
                            order: n,
                            order_domain: "confirmed-process-order".into(),
                        },
                    },
                })
                .collect();
            let mut calls = 0;
            let receipt = append(
                &mut db,
                &Command {
                    context: c.clone(),
                    id: id(if mode == "new" { 60 } else { 50 }),
                    events,
                },
                || {
                    calls += 1;
                    // The first event has already been inserted in this transaction.
                    if mode == "before" && calls == 2 {
                        std::process::exit(41)
                    }
                    Ok(200)
                },
            )?;
            if mode == "after" {
                std::process::exit(42)
            }
            println!("{}", serde_json::to_string(&receipt)?);
        } else {
            db.verify_integrity()?;
            let journal = read_journal(&db, &c)?;
            println!("{}", serde_json::to_string(journal.records())?);
        }
        Ok(())
    }
}
