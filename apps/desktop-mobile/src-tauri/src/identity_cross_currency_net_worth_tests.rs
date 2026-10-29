// Disposable identity/keys; actual finance JSON boundary, no provider or platform credentials.
#[test]
fn native_cross_currency_net_worth_json_lock_reopen_and_asset_freeze() {
    use nanfeng_core::liabilities::LiabilityKind;
    use nanfeng_storage::ledger_workflow::{LiabilityDraft, LiabilityHistoryDraft};
    let (_temp, mut r, person) = runtime();
    r.mode = "offline".into();
    let d = |v: &str| v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let l = r.finance.as_mut().unwrap();
    let p = l.preview_mapped(Input::Account { label: "native USD debt".into(),
        opening: d("1000"), opening_ms: 1, evidence: "independent synthetic cash opening".into() },
        100, Some("USD".into()), None).unwrap();
    let account = l.confirm(&p.token, 101).unwrap().result.account.id;
    let p = l.preview_liability_history(LiabilityHistoryDraft { account: account.clone(),
        effective_ms: 1, order: 1, evidence: "independent zero-debt statement".into(),
        target: None, reason: None }, 110).unwrap();
    l.confirm_liability_history(&p.token, 111).unwrap();
    for (kind, amount, at) in [(LiabilityKind::Borrow, "100", 120),
        (LiabilityKind::InterestAccrual, "10", 140)] {
        let p = l.preview_liability(LiabilityDraft { account: account.clone(), kind,
            amount: d(amount), effective_ms: at, order: 1,
            evidence: "independent synthetic debt statement".into(), history: None }, 145).unwrap();
        l.confirm_liability(&p.token, 146).unwrap();
    }
    let context = l.archive_fx_file(br#"{"base":"USD","quote":"EUR","rate":"0.9","effective_ms":150,"source":"native synthetic direct FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"}"#,
        "explicit synthetic local use".into(), true, 220).unwrap();
    let send = |r: &mut Runtime<Keys>, operation: serde_json::Value| {
        let request = serde_json::from_value(serde_json::json!({"action":"finance",
            "key":person.key(), "access_id":r.access_id, "operation":operation})).unwrap();
        r.act(request)
    };
    let query = serde_json::json!({"currency":"EUR","at_ms":200,"known_ms":0,
        "market_offset":0,"market_max_age":1000,"fx_max_age":1000,
        "valuation_policy":"trade_date_v2","fund_scope":null});
    let read = serde_json::json!({"action":"summary_read","query":query});
    send(&mut r, read.clone()).unwrap();
    let dto = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    // Independent golden: assets=1000*.9=900; debt=(100+10)*.9=99; net=801.
    assert_eq!(dto["summary"]["total"], "900");
    assert_eq!(dto["net_worth"]["asset_total"], "900");
    assert_eq!(dto["net_worth"]["liability_total"], "99");
    assert_eq!(dto["net_worth"]["net_assets"], "801");
    assert_eq!(dto["net_worth"]["asset_fingerprint"], dto["summary"]["fingerprint"]);
    assert_eq!(dto["net_worth"]["known_ms"], dto["summary"]["query"]["known_ms"]);
    assert_eq!(dto["net_worth"]["rows"][0]["converted_liability"]["observation_ids"],
        serde_json::json!([context.observation_id]));
    assert_eq!(dto["net_worth"]["rows"][0]["converted_liability"]["context_ids"],
        serde_json::json!([context.id]));
    assert_eq!(dto["summary_fx_sources"][0]["context_id"],
        dto["net_worth"]["rows"][0]["converted_liability"]["context_ids"][0]);
    println!("G10_NET_WORTH_NATIVE={}", serde_json::to_string(&dto).unwrap());
    send(&mut r, serde_json::json!({"action":"summary_freeze",
        "query":dto["summary"]["query"], "expected":dto["summary"]["fingerprint"],
        "confirmed":true})).unwrap();
    let frozen_bytes = serde_json::to_vec(r.finance_result.as_ref().unwrap().summary_frozen.as_ref().unwrap()).unwrap();
    r.lock();
    assert!(send(&mut r, read.clone()).is_err());
    r.act(Request::Offline { key: person.key() }).unwrap();
    send(&mut r, read).unwrap();
    let reopened = r.finance_result.as_ref().unwrap().net_worth.as_ref().unwrap();
    assert_eq!(reopened.net_assets, Some(d("801")));
    assert_eq!(reopened.liability_total, Some(d("99")));
    assert_eq!(r.finance.as_mut().unwrap().read(&account, 300).unwrap().view.cash, d("1000"));
    send(&mut r, serde_json::json!({"action":"summary_history"})).unwrap();
    assert_eq!(serde_json::to_vec(&r.finance_result.as_ref().unwrap().summary_history.as_ref().unwrap()[0]).unwrap(), frozen_bytes);
}
