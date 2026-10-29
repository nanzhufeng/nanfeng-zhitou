#[test]
fn sell_m36_to_m37_preserves_all_columns_and_immutable_guards() {
    use nanfeng_storage::{
        research::sell_followup as m,
        vault::{DatabaseKey, EncryptedDatabase, Migration},
    };
    let root = tempfile::tempdir().unwrap();
    let key = DatabaseKey::from_bytes([91; 32]);
    let mut db = EncryptedDatabase::create(&root.path().join("migration.db"), Some(&key)).unwrap();
    let mut catalog: Vec<_> = (1..34)
        .map(|version| Migration {
            version,
            name: "isolated prior placeholder",
            sql: "",
        })
        .collect();
    catalog.push(Migration {
        version: 34,
        name: "identity natural-month sell followups",
        sql: m::SCHEMA,
    });
    db.migrate(&catalog).unwrap();
    db.write(|tx|{tx.execute("INSERT INTO sell_followups(rowid,id,owner,root,version,trade_id,body,sha256) VALUES(7,'p','owner','p',0,'key',?1,'hash-p'),(19,'a','owner','candidate',1,NULL,?2,'hash-a')",rusqlite::params![vec![0u8,13,10,255],b"original opaque archive".to_vec()])?;Ok(())}).unwrap();
    fn rows(
        db: &EncryptedDatabase,
    ) -> Vec<(
        i64,
        String,
        String,
        String,
        u32,
        Option<String>,
        Vec<u8>,
        String,
    )> {
        db.read(|cn|cn.prepare("SELECT rowid,id,owner,root,version,trade_id,body,sha256 FROM sell_followups ORDER BY rowid")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?)))?.collect()).unwrap()
    }
    let before = rows(&db);
    catalog.push(Migration {
        version: 35,
        name: "isolated prior placeholder",
        sql: "",
    });
    catalog.push(Migration {
        version: 36,
        name: "isolated prior placeholder",
        sql: "",
    });
    catalog.push(Migration {
        version: 37,
        name: "identity sell plan lifecycle",
        sql: m::LIFECYCLE_SCHEMA,
    });
    db.migrate(&catalog).unwrap();
    assert_eq!(rows(&db), before);
    db.write(|tx| {
        tx.execute(
            "INSERT INTO sell_followups VALUES('next','owner','p',1,'key',X'01','new-hash')",
            [],
        )?;
        Ok(())
    })
    .unwrap();
    for sql in [
        "UPDATE sell_followups SET sha256='changed' WHERE id='p'",
        "DELETE FROM sell_followups WHERE id='p'",
        "INSERT OR REPLACE INTO sell_followups VALUES('p','owner','p',0,'key',X'01','bad')",
        "INSERT INTO sell_followups VALUES('duplicate','owner','p',1,NULL,X'01','bad')",
    ] {
        assert!(
            db.write(|tx| {
                tx.execute(sql, [])?;
                Ok(())
            })
            .is_err()
        );
    }
    assert_eq!(&rows(&db)[..2], before.as_slice());
    drop(db);
    let db = EncryptedDatabase::open(&root.path().join("migration.db"), Some(&key)).unwrap();
    assert_eq!(&rows(&db)[..2], before.as_slice());
}
