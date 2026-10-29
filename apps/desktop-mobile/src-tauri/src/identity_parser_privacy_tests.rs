#[test]
fn native_fund_parse_feedback_does_not_echo_private_input() {
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    send_finance(&mut r, &p, serde_json::from_value(serde_json::json!({
        "action":"fund_configure", "platform":"southern", "enabled":true,
        "reason":"isolated parser privacy contract", "confirmed":true
    })).unwrap()).unwrap();
    let profile_id = r.finance_result.as_ref().unwrap().fund_profile.as_ref().unwrap().id.clone();
    let private = "synthetic-private-token-C:/private/account-123";
    let raw = serde_json::to_vec(&serde_json::json!({"version":private})).unwrap();
    let input = serde_json::json!({"action":"fund_archive", "profile_id":profile_id,
        "name":"isolated-invalid.json", "raw":raw, "authorized":true});
    send_finance(&mut r, &p, serde_json::from_value(input).unwrap()).unwrap();
    let response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let issues = &response["fund_file"]["issues"];
    assert!(!issues.as_array().unwrap().is_empty());
    assert!(!issues.to_string().contains(private), "ordinary parse feedback echoed private input");
    assert!(response["fund_file"]["parsed"].is_null());
    let id = response["fund_file"]["id"].as_str().unwrap().to_owned();
    assert!(send_finance(&mut r, &p, crate::ledger::Request::FundPrepare {file_id:id}).is_err());
    if std::env::var("NF_G16_PARSER_WIRE").as_deref() == Ok("1") {
        println!("G16_PARSER_RESPONSE={response}");
        println!("G16_PARSER_ISSUES={issues}");
    }
}

fn parser_order_fixture() -> (tempfile::TempDir, Runtime<Keys>, Profile) {
    let (temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let l = r.finance.as_mut().unwrap();
    let profile = l.configure_fund(nanfeng_core::fund_platforms::FundPlatform::Southern, true, "synthetic privacy fixture".into(), true, 100).unwrap();
    let f = l.archive_fund(&profile.id, "fixture.json".into(), br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec(), true, 170).unwrap();
    l.confirm_fund(&f.id, &f.raw_sha256, true, 180).unwrap();
    send_finance(&mut r, &p, serde_json::from_value(serde_json::json!({"action":"fund_order_prepare","draft":{"statement_id":f.id,"kind":"subscribe","currency":"CNY","amount":"20","shares":null,"order_ms":100,"estimate":null,"estimate_ms":null,"reason":"synthetic privacy contract"}})).unwrap()).unwrap();
    let token = r.fund_order_pending.as_ref().unwrap().id().to_owned();
    send_finance(&mut r, &p, crate::ledger::Request::FundOrderFinish {token, publish:true, confirmed:true}).unwrap();
    (temp, r, p)
}

#[test]
fn native_order_parse_feedback_does_not_echo_private_input() {
    let (_temp, mut r, p) = parser_order_fixture();
    let order = r.finance_result.as_ref().unwrap().fund_orders_view.as_ref().unwrap().rows[0].candidate.order.clone();
    let private = "synthetic-private-order-token-C:/private/account-456";
    let mut responses = Vec::new();
    let mut unsafe_feedback = Vec::new();
    // Each malformed value reaches the actual typed parser through the public operation.
    for (action, raw, field) in [
        ("fund_confirmation_archive", serde_json::json!({"order_id":order.id,"confirmation_ms":private}), "confirmation"),
        ("fund_termination_archive", serde_json::json!({"order_id":order.id,"kind":private}), "termination"),
    ] {
        let input = serde_json::json!({"action":action,"order_id":order.id,"name":"invalid.json","raw":serde_json::to_vec(&raw).unwrap(),"authorized":true});
        send_finance(&mut r, &p, serde_json::from_value(input.clone()).unwrap()).unwrap();
        let response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
        let file = if field == "confirmation" { &response["fund_confirmation_file"] } else { &response["fund_orders_view"]["facts"].as_array().unwrap().iter().find(|f| f["kind"] == "termination_file").unwrap()["file"] };
        assert!(!file["issues"].as_array().unwrap().is_empty());
        if file["issues"].to_string().contains(private) { unsafe_feedback.push(field); }
        assert!(file["wire"].is_null());
        if field == "confirmation" {
            assert!(send_finance(&mut r, &p, crate::ledger::Request::FundConfirmationPrepare {file_id:file["id"].as_str().unwrap().into()}).is_err());
        } else {
            let draft = serde_json::from_value(serde_json::json!({"order_id":order.id,"kind":"source_failed","reason":"synthetic rejection","effective_ms":185,"source_file":file["id"]})).unwrap();
            assert!(send_finance(&mut r, &p, crate::ledger::Request::FundTerminationPrepare {draft}).is_err());
        }
        responses.push(serde_json::json!({"input":input,"response":response}));
    }
    assert!(unsafe_feedback.is_empty(), "ordinary parse feedback echoed private input: {unsafe_feedback:?}");
    if std::env::var("NF_G16_ORDER_PARSER_WIRE").as_deref() == Ok("1") {
        println!("G16_ORDER_PARSER_RESPONSES={}", serde_json::json!(responses));
    }
}

#[test]
fn native_settlement_parse_feedback_does_not_echo_private_input() {
    let (_temp, mut r, p) = parser_order_fixture();
    let order = r.finance_result.as_ref().unwrap().fund_orders_view.as_ref().unwrap().rows[0].candidate.order.clone();
    let raw = serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":"10","value":"20","nav":"2","confirmation_ms":145,"nav_ms":140,"disclosure_ms":146,"status":"confirmed"})).unwrap();
    send_finance(&mut r, &p, crate::ledger::Request::FundConfirmationArchive {order_id:order.id.clone(),name:"confirm.json".into(),raw,authorized:true}).unwrap();
    let file_id = r.finance_result.as_ref().unwrap().fund_confirmation_file.as_ref().unwrap().id.clone();
    send_finance(&mut r, &p, crate::ledger::Request::FundConfirmationPrepare {file_id}).unwrap();
    let token = r.fund_order_pending.as_ref().unwrap().id().to_owned();
    send_finance(&mut r, &p, crate::ledger::Request::FundOrderFinish {token,publish:true,confirmed:true}).unwrap();
    let private = "synthetic-private-settlement-token-C:/private/account-789";
    let input = serde_json::json!({"action":"fund_settlement_archive","order_id":order.id,"name":"invalid.json","raw":serde_json::to_vec(&serde_json::json!({"settlement_ms":private})).unwrap(),"authorized":true});
    send_finance(&mut r, &p, serde_json::from_value(input.clone()).unwrap()).unwrap();
    let response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let file = &response["fund_settlement_view"]["files"][0];
    assert!(!file["issues"].as_array().unwrap().is_empty());
    assert!(!file["issues"].to_string().contains(private), "settlement ordinary parse feedback echoed private input");
    assert!(file["wire"].is_null());
    let draft = serde_json::from_value(serde_json::json!({"file_id":file["id"],"cash_account":"missing","choice":{"mode":"create","business_order":1,"order_domain":"synthetic"},"reason":"synthetic rejection"})).unwrap();
    assert!(send_finance(&mut r, &p, crate::ledger::Request::FundSettlementPrepare {draft}).is_err());
    if std::env::var("NF_G16_ORDER_PARSER_WIRE").as_deref() == Ok("1") {
        println!("G16_SETTLEMENT_PARSER_RESPONSE={}", serde_json::json!({"input":input,"response":response}));
    }
}
