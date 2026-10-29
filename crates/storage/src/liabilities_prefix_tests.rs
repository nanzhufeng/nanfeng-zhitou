use super::*;
const OWNER: &str = "11111111111111111111111111111111";
const ACCOUNT: &str = "22222222222222222222222222222222";
fn fixture() -> rusqlite::Connection {
    let cn=rusqlite::Connection::open_in_memory().unwrap();
    cn.execute_batch("CREATE TABLE cash_accounts(owner TEXT,account TEXT,currency TEXT,state TEXT,revision INTEGER,currency_revision INTEGER,changed_ms INTEGER,PRIMARY KEY(owner,account));").unwrap();
    cn.execute("INSERT INTO cash_accounts VALUES(?1,?2,'USD','active',1,1,0)",params![OWNER,ACCOUNT]).unwrap();
    cn.execute_batch(SCHEMA).unwrap();cn.execute_batch(HISTORY_SCHEMA).unwrap();
    cn.execute_batch("DROP TRIGGER liability_events_no_update;").unwrap();cn
}
fn insert(cn:&rusqlite::Connection,n:u8,owner:&str,recorded_ms:i64){
    let e=LiabilityEvent{id:format!("{n:032x}"),context:AccountContext{owner:owner.into(),account:ACCOUNT.into(),currency:"USD".into()},
        evidence:nanfeng_core::events::Evidence{source:"fixture".into(),natural_key:format!("{n}"),version:"v1".into(),raw:b"independent statement".to_vec()},
        action:LiabilityAction::Record{fact:core::LiabilityFact{kind:core::LiabilityKind::Borrow,amount:"100".parse().unwrap(),
            at:nanfeng_core::cash_projection::BusinessPoint{effective_ms:1,order:1,order_domain:"fixture".into()}}},recorded_ms};
    let bytes=serde_json::to_vec(&e).unwrap();
    cn.execute("INSERT INTO liability_events VALUES(?1,?2,?3,'USD',?4,'record',1,1,'fixture','100',NULL,?5,?6)",
        params![e.id,owner,ACCOUNT,recorded_ms,bytes,hash(&bytes)]).unwrap();
}
#[test]
fn net_worth_prefix_audits_current_global_damage_and_frozen_source_identity(){
    let cn=fixture();insert(&cn,1,OWNER,100);let frozen=sources(&cn,OWNER,None).unwrap().prefix;
    insert(&cn,2,OWNER,200);
    assert_eq!(sources(&cn,OWNER,Some((&frozen,200))).unwrap().events.len(),1);
    cn.execute("UPDATE liability_events SET event_sha256=?1 WHERE id=?2",params!["0".repeat(64),format!("{:032x}",2)]).unwrap();
    assert!(sources(&cn,OWNER,Some((&frozen,200))).is_err(),"damage beyond frozen prefix cannot be hidden");
    let cn=fixture();insert(&cn,1,OWNER,100);let frozen=sources(&cn,OWNER,None).unwrap().prefix;
    let raw:Vec<u8>=cn.query_row("SELECT event_json FROM liability_events",[],|r|r.get(0)).unwrap();
    let mut changed:LiabilityEvent=serde_json::from_slice(&raw).unwrap();changed.evidence.raw=b"self-consistent replacement".to_vec();
    let bytes=serde_json::to_vec(&changed).unwrap();
    cn.execute("UPDATE liability_events SET event_json=?1,event_sha256=?2",params![bytes,hash(&bytes)]).unwrap();
    assert!(sources(&cn,OWNER,None).is_ok());
    assert!(sources(&cn,OWNER,Some((&frozen,200))).is_err(),"saved canonical prefix must reject coherent body replacement");
}
#[test]
fn net_worth_prefix_rejects_foreign_and_backdated_tail(){
    let cn=fixture();insert(&cn,1,OWNER,100);let frozen=sources(&cn,OWNER,None).unwrap().prefix;
    insert(&cn,2,OWNER,199);assert!(sources(&cn,OWNER,Some((&frozen,200))).is_err());
    let cn=fixture();insert(&cn,1,OWNER,100);let frozen=sources(&cn,OWNER,None).unwrap().prefix;
    cn.execute("INSERT INTO cash_accounts VALUES(?1,?2,'USD','active',1,1,0)",
        params!["33333333333333333333333333333333",ACCOUNT]).unwrap();
    insert(&cn,2,"33333333333333333333333333333333",200);
    assert!(sources(&cn,OWNER,Some((&frozen,200))).is_err());
}

fn insert_history(cn: &rusqlite::Connection, n: u8, recorded_ms: i64) {
    let evidence = nanfeng_core::events::Evidence { source: "history fixture".into(),
        natural_key: format!("{n}"), version: "v1".into(), raw: b"zero debt statement".to_vec() };
    let history = LiabilityHistory {
        flat_at: nanfeng_core::cash_projection::BusinessPoint { effective_ms: 1, order: 1, order_domain: "fixture".into() },
        recorded_ms, evidence: evidence.clone() };
    let action = if n == 1 { LiabilityHistoryAction::Declare { history } }
        else { LiabilityHistoryAction::Revise { target: format!("{:032x}", 1), history, reason: "later statement".into() } };
    let event = LiabilityHistoryEvent { id: format!("{n:032x}"),
        context: AccountContext { owner: OWNER.into(), account: ACCOUNT.into(), currency: "USD".into() },
        evidence: evidence.clone(), recorded_ms,
        action };
    let bytes = serde_json::to_vec(&event).unwrap();
    let target = if n == 1 { None } else { Some(format!("{:032x}", 1)) };
    cn.execute("INSERT INTO liability_history_events VALUES(?1,?2,?3,'USD',?4,?5,1,1,'fixture',?6,?7,?8)",
        params![event.id, OWNER, ACCOUNT, recorded_ms, if n == 1 { "declare" } else { "revise" }, target, bytes, hash(&bytes)]).unwrap();
}

#[test]
fn net_worth_prefix_rejects_noncanonical_event_and_history_original_bytes() {
    for history in [false, true] {
        let cn = fixture();
        if history { insert_history(&cn, 1, 100); cn.execute_batch("DROP TRIGGER liability_history_no_update;").unwrap(); }
        else { insert(&cn, 1, OWNER, 100); }
        let frozen = sources(&cn, OWNER, None).unwrap().prefix;
        let table = if history { "liability_history_events" } else { "liability_events" };
        let raw: Vec<u8> = cn.query_row(&format!("SELECT event_json FROM {table}"), [], |r| r.get(0)).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&raw).unwrap();
        let altered = serde_json::to_vec_pretty(&value).unwrap();
        assert_ne!(raw, altered);
        cn.execute(&format!("UPDATE {table} SET event_json=?1,event_sha256=?2"), params![altered, hash(&altered)]).unwrap();
        assert!(sources(&cn, OWNER, None).is_err(), "current noncanonical bytes must fail: {table}");
        assert!(sources(&cn, OWNER, Some((&frozen, 200))).is_err(), "frozen noncanonical bytes must fail: {table}");
    }
}

#[test]
fn net_worth_prefix_audits_history_tail_damage_and_time_floor() {
    let cn = fixture(); insert_history(&cn, 1, 100);
    let frozen = sources(&cn, OWNER, None).unwrap().prefix;
    insert_history(&cn, 2, 200);
    assert_eq!(sources(&cn, OWNER, Some((&frozen, 200))).unwrap().history.len(), 1);
    cn.execute_batch("DROP TRIGGER liability_history_no_update;").unwrap();
    cn.execute("UPDATE liability_history_events SET event_sha256=?1 WHERE id=?2",
        params!["0".repeat(64), format!("{:032x}", 2)]).unwrap();
    assert!(sources(&cn, OWNER, Some((&frozen, 200))).is_err(), "history damage beyond saved prefix must fail");
    let cn = fixture(); insert_history(&cn, 1, 100);
    let frozen = sources(&cn, OWNER, None).unwrap().prefix;
    insert_history(&cn, 2, 199);
    assert!(sources(&cn, OWNER, Some((&frozen, 200))).is_err(), "backdated history tail must fail");
}
