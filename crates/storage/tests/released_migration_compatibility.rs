use nanfeng_storage::{
    ledger_workflow::financial_migrations,
    vault::{DatabaseKey, EncryptedDatabase, Migration, VaultError},
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
#[derive(Deserialize)]
struct Evidence {
    migrations: Vec<Released>,
    financial_catalog: Vec<CatalogEntry>,
}
#[derive(Deserialize)]
struct CatalogEntry {
    version: u32,
    name: String,
    released_sha256: String,
    current_sha256: String,
}
#[derive(Deserialize)]
struct Released {
    current_sha256: String,
    released_sha256: String,
    crlf_lines: Vec<usize>,
}
fn evidence() -> Evidence {
    serde_json::from_str(include_str!("fixtures/windows_release_migrations.json")).unwrap()
}
fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn released_sql(sql: &str, rows: &[Released]) -> String {
    let Some(record) = rows.iter().find(|r| r.current_sha256 == hash(sql)) else {
        return sql.into();
    };
    let restored = sql
        .split('\n')
        .enumerate()
        .map(|(i, line)| {
            format!(
                "{line}{}",
                if record.crlf_lines.contains(&i) {
                    "\r"
                } else {
                    ""
                }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        hash(&restored),
        record.released_sha256,
        "fixture must reproduce the exact shipped bytes"
    );
    restored
}
fn snapshot(db: &EncryptedDatabase) -> (Vec<(u32, String, String)>, Vec<(String, String)>, String) {
    db.read(|c| {
        let migrations = c
            .prepare("SELECT version,name,checksum FROM __nf_schema_migrations ORDER BY version")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let schema = c
            .prepare("SELECT name,sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY name")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let value = c.query_row("SELECT balance FROM portability_probe", [], |r| r.get(0))?;
        Ok((migrations, schema, value))
    })
    .unwrap()
}
#[test]
fn shipped_windows_financial_catalog_reopens_without_rewriting_metadata_or_values() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("released.db");
    let key = DatabaseKey::from_bytes([61; 32]);
    let current = financial_migrations();
    let fixture = evidence();
    let shipped_count=fixture.financial_catalog.len();
    assert_eq!(shipped_count,73,"the immutable Windows release evidence must stay at its actual shipped catalog");
    assert!(current.len()>=shipped_count,"current catalog cannot omit released migrations");
    for (migration, recorded) in current.iter().zip(&fixture.financial_catalog) {
        assert_eq!(
            (migration.version, migration.name),
            (recorded.version, recorded.name.as_str())
        );
        assert_eq!(hash(migration.sql), recorded.current_sha256);
        assert_eq!(
            hash(&released_sql(migration.sql, &fixture.migrations)),
            recorded.released_sha256,
            "must reproduce every actual released migration, including composed SQL"
        );
    }
    let records = fixture.migrations;
    let sql: Vec<_> = current[..shipped_count]
        .iter()
        .map(|m| released_sql(m.sql, &records))
        .collect();
    assert!(
        current
            .iter()
            .zip(&sql)
            .filter(|(m, s)| m.sql != s.as_str())
            .count()
            >= 13
    );
    let released: Vec<_> = current
        .iter()
        .zip(&sql)
        .map(|(m, s)| Migration {
            version: m.version,
            name: m.name,
            sql: s,
        })
        .collect();
    let mut db = EncryptedDatabase::create(&path, Some(&key)).unwrap();
    db.migrate(&released).unwrap();
    db.write(|t|t.execute_batch("CREATE TABLE portability_probe(balance TEXT NOT NULL);INSERT INTO portability_probe VALUES('72574.52');")).unwrap();
    let before = snapshot(&db);
    drop(db);
    let mut reopened = EncryptedDatabase::open(&path, Some(&key)).unwrap();
    reopened
        .migrate(&current)
        .expect("the installed Windows catalog must open on the Mac build");
    let upgraded=snapshot(&reopened);
    assert_eq!(upgraded.0.len(),current.len());
    assert_eq!(&upgraded.0[..shipped_count],before.0.as_slice(),"all shipped migration metadata stays byte-identical");
    for original in &before.1 {assert!(upgraded.1.contains(original),"existing schema cannot change during append-only upgrade");}
    assert_eq!(upgraded.2,before.2,"existing financial value preserved");
    reopened.migrate(&current).unwrap();
    assert_eq!(snapshot(&reopened),upgraded);
    let alias_index = current
        .iter()
        .position(|m| records.iter().any(|r| r.current_sha256 == hash(m.sql)))
        .unwrap();
    let modified = format!("{}\n-- not a released script", current[alias_index].sql);
    let mut changed = financial_migrations();
    changed[alias_index] = Migration {
        version: current[alias_index].version,
        name: current[alias_index].name,
        sql: &modified,
    };
    assert!(matches!(
        reopened.migrate(&changed),
        Err(VaultError::MigrationMismatch)
    ));
    assert_eq!(snapshot(&reopened), upgraded);
    reopened
        .write(|t| {
            t.execute(
                "UPDATE __nf_schema_migrations SET checksum=?1 WHERE version=1",
                ["0".repeat(64)],
            )
        })
        .unwrap();
    let tampered = snapshot(&reopened);
    assert!(matches!(
        reopened.migrate(&current),
        Err(VaultError::MigrationMismatch)
    ));
    assert_eq!(snapshot(&reopened), tampered);
}

#[test]
fn lf_created_catalog_reopens_with_the_audited_windows_variant() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("lf.db");
    let key = DatabaseKey::from_bytes([62; 32]);
    let current = financial_migrations();
    let sql: Vec<_> = current
        .iter()
        .map(|m| released_sql(m.sql, &evidence().migrations))
        .collect();
    let released: Vec<_> = current
        .iter()
        .zip(&sql)
        .map(|(m, s)| Migration {
            version: m.version,
            name: m.name,
            sql: s,
        })
        .collect();
    let mut db = EncryptedDatabase::create(&path, Some(&key)).unwrap();
    db.migrate(&current).unwrap();
    db.write(|tx| tx.execute_batch("CREATE TABLE portability_probe(balance TEXT NOT NULL); INSERT INTO portability_probe VALUES('215911.66');")).unwrap();
    let before = snapshot(&db);
    drop(db);
    let mut db = EncryptedDatabase::open(&path, Some(&key)).unwrap();
    db.migrate(&released).unwrap();
    assert_eq!(snapshot(&db), before);
}
