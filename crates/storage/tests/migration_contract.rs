use nanfeng_storage::vault::{DatabaseKey, EncryptedDatabase, Migration};

fn initial() -> Migration<'static> {
    Migration {
        version: 1,
        name: "sample_accounts",
        sql: "CREATE TABLE accounts(id INTEGER PRIMARY KEY, balance TEXT NOT NULL); INSERT INTO accounts VALUES (1, '200.50');",
    }
}

#[test]
fn failed_or_incompatible_upgrades_preserve_the_last_good_schema() {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::from_bytes([32; 32]);
    let mut database =
        EncryptedDatabase::create(&dir.path().join("upgrade.db"), Some(&key)).unwrap();
    database.migrate(&[initial()]).unwrap();
    let broken = Migration {
        version: 2,
        name: "broken",
        sql: "UPDATE accounts SET balance='999'; CREATE TABLE partial(value TEXT); INSERT INTO missing_table VALUES (1);",
    };
    assert!(database.migrate(&[initial(), broken]).is_err());
    let result: (String, i64) = database
        .read(|conn| {
            Ok((
                conn.query_row("SELECT balance FROM accounts WHERE id=1", [], |r| r.get(0))?,
                conn.query_row(
                    "SELECT count(*) FROM sqlite_master WHERE name='partial'",
                    [],
                    |r| r.get(0),
                )?,
            ))
        })
        .unwrap();
    assert_eq!(result, ("200.50".into(), 0));
    assert!(database.migrate(&[]).is_err());
    assert!(
        database
            .migrate(&[Migration {
                version: 1,
                name: "sample_accounts",
                sql: "DROP TABLE accounts"
            }])
            .is_err()
    );
    assert!(
        database
            .migrate(&[
                initial(),
                Migration {
                    version: 3,
                    name: "gap",
                    sql: "DROP TABLE accounts"
                }
            ])
            .is_err()
    );
    database
        .migrate(&[initial()])
        .expect("failed migration did not advance the version");
}

#[test]
fn migration_is_repeatable_and_preserves_existing_values_across_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("migrations.db");
    let key = DatabaseKey::from_bytes([31; 32]);
    let mut database = EncryptedDatabase::create(&path, Some(&key)).unwrap();
    database.migrate(&[initial()]).unwrap();
    database
        .write(|tx| tx.execute("UPDATE accounts SET balance='201.25' WHERE id=1", []))
        .unwrap();
    drop(database);
    let mut database = EncryptedDatabase::open(&path, Some(&key)).unwrap();
    database
        .migrate(&[
            initial(),
            Migration {
                version: 2,
                name: "account_note",
                sql: "ALTER TABLE accounts ADD COLUMN note TEXT NOT NULL DEFAULT '';",
            },
        ])
        .unwrap();
    database
        .migrate(&[
            initial(),
            Migration {
                version: 2,
                name: "account_note",
                sql: "ALTER TABLE accounts ADD COLUMN note TEXT NOT NULL DEFAULT '';",
            },
        ])
        .unwrap();
    let restored: (String, String) = database
        .read(|conn| {
            conn.query_row("SELECT balance, note FROM accounts WHERE id=1", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
        })
        .unwrap();
    assert_eq!(restored, ("201.25".into(), "".into()));
}
