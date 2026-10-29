#[test]
fn native_workspace_normal_account_cash_confirm_reopen() {
    use crate::ledger::Request as F;
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let send = |r: &mut Runtime<Keys>, stage: &str, input: serde_json::Value| {
        let operation = serde_json::from_value(input.clone()).unwrap();
        send_finance(r, &p, operation).unwrap();
        if std::env::var("NF_G01_WRITE_WIRE").as_deref() == Ok("1") {
            println!("G01_WRITE_INPUT_{stage}={input}");
            println!("G01_WRITE_WIRE_{stage}={}", serde_json::to_string(r.finance_result.as_ref().unwrap()).unwrap());
        }
    };
    let start = 1767225600000i64;
    let query = serde_json::json!({"currency":"USD","at_ms":start+120000,"known_ms":0,"market_offset":480,"market_max_age":300000,"fx_max_age":300000,"valuation_policy":"trade_date_v2","fund_scope":null});
    send(&mut r, "empty", serde_json::json!({"action":"open","create":false}));
    assert!(r.finance_result.as_ref().unwrap().accounts.is_empty());
    send(&mut r, "empty_scope", serde_json::json!({"action":"summary_scope_view"}));
    send(&mut r, "account_preview", serde_json::json!({"action":"preview","input":{"kind":"account","label":"正常写入合成账户","opening":"1000","opening_ms":start,"evidence":"独立合成期初1000；非真实金融资料"},"currency":"USD","listing":null}));
    let account_preview = r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().clone();
    assert!(r.finance_result.as_ref().unwrap().accounts.is_empty());
    let account_token = account_preview.token.clone();
    send(&mut r, "account_confirm", serde_json::json!({"action":"confirm","token":account_token}));
    let account = r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().account.clone();
    assert_eq!(account.opening.to_string(), "1000");
    assert!(r.finance_result.as_ref().unwrap().receipt.as_ref().unwrap().committed);
    send(&mut r, "account_scope", serde_json::json!({"action":"summary_scope_view"}));
    send(&mut r, "account_summary", serde_json::json!({"action":"summary_read","query":query}));
    assert_eq!(r.finance_result.as_ref().unwrap().summary.as_ref().unwrap().rows[0].cash.as_ref().unwrap().to_string(), "1000");
    send(&mut r, "cash_preview", serde_json::json!({"action":"preview","input":{"kind":"cash","account":account.id,"amount":"25.5","effective_ms":start+60000,"order":1,"evidence":"独立合成现金到账25.5；非成交交收"},"currency":"USD","listing":null}));
    let cash_token = r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
    send(&mut r, "before_cash_read", serde_json::json!({"action":"read","account":account.id}));
    assert_eq!(r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().view.cash.to_string(), "1000");
    send(&mut r, "cash_confirm", serde_json::json!({"action":"confirm","token":cash_token}));
    let committed = r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().clone();
    assert_eq!(committed.view.cash.to_string(), "1025.5");
    assert_eq!(committed.cash_events.len(), 1);
    send(&mut r, "cash_retry", serde_json::json!({"action":"confirm","token":cash_token}));
    assert!(r.finance_result.as_ref().unwrap().already_confirmed);
    assert_eq!(r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().cash_events.len(), 1);
    send(&mut r, "receipt", serde_json::json!({"action":"receipt"}));
    assert_eq!(r.finance_result.as_ref().unwrap().receipt.as_ref().unwrap().token, cash_token);
    for stage in ["current", "reopened"] {
        if stage == "reopened" {
            r.lock();
            assert!(send_finance(&mut r, &p, F::Read {account:account.id.clone()}).is_err());
            r.act(Request::Offline {key:p.key()}).unwrap();
        }
        send(&mut r, &format!("{stage}_open"), serde_json::json!({"action":"open","create":false}));
        send(&mut r, &format!("{stage}_read"), serde_json::json!({"action":"read","account":account.id}));
        let snapshot = r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().clone();
        g08_holding_snapshot_unchanged(&snapshot, &committed);
        send(&mut r, &format!("{stage}_scope"), serde_json::json!({"action":"summary_scope_view"}));
        send(&mut r, &format!("{stage}_summary"), serde_json::json!({"action":"summary_read","query":query}));
        let report = r.finance_result.as_ref().unwrap().summary.as_ref().unwrap();
        assert_eq!(report.rows[0].cash.as_ref().unwrap().to_string(), "1025.5");
        assert!(!report.external_verified);
        send(&mut r, &format!("{stage}_terminal"), serde_json::json!({"action":"terminal","account":account.id,"offset":480,"max_age":300000}));
        g08_holding_snapshot_unchanged(&r.finance_result.as_ref().unwrap().terminal.as_ref().unwrap().ledger, &snapshot);
        send(&mut r, &format!("{stage}_deposits"), serde_json::json!({"action":"term_deposit_read","account":account.id}));
        send(&mut r, &format!("{stage}_returns"), serde_json::json!({"action":"portfolio_return_history_page","offset":0}));
    }
}
