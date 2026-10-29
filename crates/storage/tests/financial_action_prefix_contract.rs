#[path = "../test-support/action_application_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_storage::{action_application as store, vault::{DatabaseKey, EncryptedDatabase}};

#[test]
fn financial_prefix_reads_share_the_callers_transaction_without_committing_it() {
    let (_dir, mut db) = database();
    populate(&mut db);
    let prefix = db.read(store::FinancialPrefix::capture).unwrap();
    let mut query = current_request();
    query.known_ms = DAY + 1000;
    let expected = store::financial_position_at(&db, query.clone(), &prefix).unwrap();
    let before = counts(&db);
    let (actual, still_owned, rejected, still_owned_after_rejection) = db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let actual = store::financial_position_at(&db, query.clone(), &prefix);
        let still_owned = !cn.is_autocommit();
        let mut invalid = prefix.clone();
        invalid.applications = i64::MAX;
        let rejected = store::financial_position_at(&db, query, &invalid).is_err();
        let still_owned_after_rejection = !cn.is_autocommit();
        tx.rollback()?;
        Ok((actual, still_owned, rejected, still_owned_after_rejection))
    }).unwrap();
    assert_eq!(actual.unwrap(), expected);
    assert!(still_owned && rejected && still_owned_after_rejection);
    assert!(db.read(|cn| Ok(cn.is_autocommit())).unwrap());
    assert_eq!(counts(&db), before);
}

#[test]
fn frozen_split_prefix_survives_revocation_trade_correction_and_reopen() {
    let (dir, mut db) = database();
    populate(&mut db);
    let prefix = db.read(store::FinancialPrefix::capture).unwrap();
    let before = counts(&db);
    let mut query = current_request();
    query.known_ms = DAY + 1000;
    let frozen = store::inspect_financial_prefix(&db, &query, &prefix).unwrap();
    let projected = store::financial_position_at(&db, query.clone(), &prefix).unwrap();
    assert_eq!(projected.position, frozen.position);
    assert_eq!(projected.action_report.as_ref(), Some(&frozen));
    let position = frozen.position.as_ref().unwrap();
    // 100 @ 100 + fee 10; split 2:1; sell 40 @ 60 - fee 2 - tax 1.
    // Unit cost 50.05; removed cost 2002; net sale 2397.
    assert_eq!(position.settled_quantity.to_string(), "160");
    assert_eq!(position.book_cost.to_string(), "8008");
    assert_eq!(position.realized_pnl.to_string(), "395");
    let bytes = serde_json::to_vec(&frozen).unwrap();
    assert_eq!(counts(&db), before);
    store::revoke(&mut db, &revoke_command(), &human()).unwrap();
    // Revoking the application leaves the observed split unresolved, rather
    // than silently pretending there was no corporate action.
    assert!(store::inspect(&db, &query).unwrap().position.is_none());
    correct(&mut db);
    assert_eq!(serde_json::to_vec(&store::inspect_financial_prefix(&db, &query, &prefix).unwrap()).unwrap(), bytes);
    let mut invalid = prefix.clone(); invalid.applications = i64::MAX;
    assert!(store::inspect_financial_prefix(&db, &query, &invalid).is_err());
    let mut foreign = query.clone(); foreign.scope.context.owner = id(29999);
    assert!(store::inspect_financial_prefix(&db, &foreign, &prefix).is_err());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(serde_json::to_vec(&store::inspect_financial_prefix(&db, &query, &prefix).unwrap()).unwrap(), bytes);
}

#[test]
fn dividend_prefix_preserves_entitlement_without_inventing_cash_income() {
    let (dir, mut db) = database();
    let mut input = inputs();
    let action = &mut input.observations[0];
    action.kind = nanfeng_core::corporate_actions::CorporateActionKind::CashDividend;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    prepare_inputs(&mut db, &input);
    let mut detail = details(DAY + 50); detail.payable_ms = Some(DAY + 60);
    detail.withholding_tax = Some("0".parse().unwrap());
    let candidate = store::preview(&db, &request(), &id(19101), &detail).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let prefix = db.read(store::FinancialPrefix::capture).unwrap();
    let mut query = current_request(); query.known_ms = DAY + 1000;
    let before = counts(&db);
    let result = store::inspect_financial_prefix(&db, &query, &prefix).unwrap();
    assert_eq!(store::financial_position_at(&db, query.clone(), &prefix).unwrap().position, result.position);
    assert_eq!(result.dividends.len(), 1);
    assert_eq!(result.dividends[0].gross.to_string(), "100");
    assert_eq!(result.dividends[0].net.to_string(), "100");
    assert!(!result.dividends[0].cash_booked);
    assert_eq!(result.position.as_ref().unwrap().book_cost.to_string(), "6006");
    assert_eq!(result.position.as_ref().unwrap().realized_pnl.to_string(), "-1607");
    assert_eq!(counts(&db), before);
    store::revoke(&mut db, &revoke_command(), &human()).unwrap();
    assert_eq!(store::inspect_financial_prefix(&db, &query, &prefix).unwrap(), result);
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect_financial_prefix(&db, &query, &prefix).unwrap(), result);
}

#[test]
fn legacy_summary_cursor_does_not_gain_a_current_action_prefix_on_roundtrip() {
    let cursor: nanfeng_storage::financial_summary::Cursor = serde_json::from_value(serde_json::json!({
        "accounts": 1, "trades": 2, "listings": 3, "market": 4, "decisions": 5,
        "fx": 6, "contexts": 7, "cash": {}, "funds": null
    })).unwrap();
    assert!(cursor.corporate_actions.is_none());
    let bytes = serde_json::to_vec(&cursor).unwrap();
    assert!(!String::from_utf8(bytes.clone()).unwrap().contains("corporate_actions"));
    let restored: nanfeng_storage::financial_summary::Cursor = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(&restored).unwrap(), bytes);
}

#[test]
fn financial_position_prefix_preserves_proven_pre_trade_zero_and_liquidated_realized() {
    let (_,mut db)=database();
    let mut input=inputs(); input.observations.clear();
    input.trades[1].quantity="100".parse().unwrap(); input.trades[1].execution_price="120".parse().unwrap();
    prepare_inputs(&mut db,&input);
    let prefix=db.read(store::FinancialPrefix::capture).unwrap();
    let mut opening=current_request(); opening.business_ms=DAY+1;
    let o=store::financial_position_at(&db,opening,&prefix).unwrap();
    assert_eq!(o.position.as_ref().unwrap().settled_quantity.to_string(),"0");
    assert_eq!(o.position.as_ref().unwrap().book_cost.to_string(),"0");
    let c=store::financial_position_at(&db,current_request(),&prefix).unwrap();
    assert_eq!(c.position.as_ref().unwrap().settled_quantity.to_string(),"0");
    assert_eq!(c.position.as_ref().unwrap().book_cost.to_string(),"0");
    assert_eq!(c.position.as_ref().unwrap().realized_pnl.to_string(),"1987");
    assert!(!o.position.as_ref().unwrap().input_fingerprint.is_empty());
}
