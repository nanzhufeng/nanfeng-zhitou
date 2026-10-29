#[test]
fn native_versioned_net_worth_json_confirmation_lock_reopen() {
    use nanfeng_core::liabilities::LiabilityKind;
    use nanfeng_storage::ledger_workflow::{LiabilityDraft, LiabilityHistoryDraft};
    let (_temp, mut r, person) = runtime();
    r.mode = "offline".into();
    let d = |s: &str| s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let l = r.finance.as_mut().unwrap();
    let p = l.preview_mapped(Input::Account { label: "frozen native USD".into(), opening: d("1000"),
        opening_ms: 1, evidence: "independent opening".into() }, 100, Some("USD".into()), None).unwrap();
    let account = l.confirm(&p.token, 101).unwrap().result.account.id;
    let p = l.preview_liability_history(LiabilityHistoryDraft { account: account.clone(), effective_ms: 1,
        order: 1, evidence: "zero debt evidence".into(), target: None, reason: None }, 110).unwrap();
    l.confirm_liability_history(&p.token, 111).unwrap();
    for (kind, amount, at) in [(LiabilityKind::Borrow, "100", 120), (LiabilityKind::InterestAccrual, "10", 140)] {
        let p = l.preview_liability(LiabilityDraft { account: account.clone(), kind, amount: d(amount),
            effective_ms: at, order: 1, evidence: "independent debt statement".into(), history: None }, 145).unwrap();
        l.confirm_liability(&p.token, 146).unwrap();
    }
    l.archive_fx_file(br#"{"base":"USD","quote":"EUR","rate":"0.9","effective_ms":150,"source":"independent native direct FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"}"#,
        "fixture local use".into(), true, 220).unwrap();
    let send = |r: &mut Runtime<Keys>, operation: serde_json::Value| {
        r.act(serde_json::from_value(serde_json::json!({"action":"finance","key":person.key(),
            "access_id":r.access_id,"operation":operation})).unwrap())
    };
    let read = serde_json::json!({"action":"summary_read","query":{"currency":"EUR","at_ms":200,
        "known_ms":0,"market_offset":0,"market_max_age":1000,"fx_max_age":1000,
        "valuation_policy":"trade_date_v2","fund_scope":null}});
    send(&mut r, read.clone()).unwrap();
    let preview = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    assert_eq!(preview["net_worth"]["net_assets"], "801");
    assert_eq!(preview["summary_net_worth_preview"]["report"], preview["net_worth"]);
    let mut confirm = serde_json::json!({"action":"summary_freeze","query":preview["summary"]["query"],
        "expected":preview["summary"]["fingerprint"],
        "expected_net_worth":preview["summary_net_worth_preview"]["fingerprint"],"confirmed":false});
    assert!(send(&mut r, confirm.clone()).is_err());
    confirm["confirmed"] = serde_json::json!(true);
    send(&mut r, confirm).unwrap();
    let frozen = serde_json::to_value(r.finance_result.as_ref().unwrap().summary_frozen.as_ref().unwrap()).unwrap();
    assert_eq!(frozen["net_worth"]["report"]["net_assets"], "801");
    assert_eq!(frozen["net_worth"]["report"]["asset_total"], "900");
    assert_eq!(frozen["net_worth"]["report"]["liability_total"], "99");
    assert_eq!(frozen["net_worth"], preview["summary_net_worth_preview"]);
    let bytes = serde_json::to_vec(&frozen).unwrap();
    r.lock();
    assert!(send(&mut r, serde_json::json!({"action":"summary_history"})).is_err());
    r.act(Request::Offline { key: person.key() }).unwrap();
    send(&mut r, serde_json::json!({"action":"summary_history"})).unwrap();
    let history = serde_json::to_value(r.finance_result.as_ref().unwrap().summary_history.as_ref().unwrap()).unwrap();
    assert_eq!(serde_json::to_vec(&history[0]).unwrap(), bytes);
    assert_eq!(r.finance.as_mut().unwrap().read(&account, 300).unwrap().view.cash, d("1000"));
    println!("G10_FROZEN_NET_WORTH_NATIVE={}", serde_json::json!({"preview":preview,"frozen":frozen,"history":history}));
}
