#[test]
fn native_database_health_is_authenticated_readonly_and_content_free() {
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let input = serde_json::json!({"action":"database_health"});
    let mut other = p.clone(); other.user_id = "dddddddddddddddddddddddddddddddd".into();
    assert!(send_finance(&mut r, &other, serde_json::from_value(input.clone()).unwrap()).is_err());
    let access = r.access_id.clone(); r.access_id = "stale-health-lease".into();
    assert!(r.act(Request::Finance {key:p.key(),access_id:access.clone(),operation:Box::new(serde_json::from_value(input.clone()).unwrap())}).is_err());
    r.access_id = access;
    let operation = serde_json::from_value(input.clone())
        .expect("normal authenticated database health command must exist");
    send_finance(&mut r, &p, operation).unwrap();
    let wire = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let health = &wire["database_health"];
    assert_eq!(health["schema"], "nanfeng-database-health-v1");
    assert_eq!(health["database"], "verified");
    assert_eq!(health["attachments"], "not_checked");
    assert_eq!(health["financial_truth"], "not_checked");
    assert!(health["checked_ms"].as_i64().unwrap() > 0);
    assert_eq!(health.as_object().unwrap().len(), 5);
    assert!(wire["accounts"].as_array().unwrap().is_empty());
    assert!(wire["files"].as_array().unwrap().is_empty());
    assert_eq!(wire["location"], "");
    if std::env::var("NF_G16_DATABASE_WIRE").as_deref() == Ok("1") {
        println!("G16_DATABASE_INPUT={input}");
        println!("G16_DATABASE_WIRE={}", serde_json::to_string(r.finance_result.as_ref().unwrap()).unwrap());
    }
    let (raw, code) = g14_absent_backup(&mut r, &p);
    send_finance(&mut r, &p, crate::ledger::Request::RecoveryPrepare {raw,recovery_code:code.to_string()}).unwrap();
    let token = r.finance_result.as_ref().unwrap().recovery_preview.as_ref().unwrap().token.clone();
    send_finance(&mut r, &p, crate::ledger::Request::RecoveryConfirm {token}).unwrap();
    send_finance(&mut r, &p, serde_json::from_value(input.clone()).unwrap()).unwrap();
    let readonly = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    assert_eq!(readonly["readonly"], true);
    assert_eq!(readonly["database_health"]["database"], "verified");
    assert!(readonly["accounts"].as_array().unwrap().is_empty());
    if std::env::var("NF_G16_DATABASE_WIRE").as_deref() == Ok("1") {
        println!("G16_DATABASE_READONLY={}", serde_json::to_string(r.finance_result.as_ref().unwrap()).unwrap());
    }
    r.lock();
    assert!(send_finance(&mut r, &p, serde_json::from_value(input.clone()).unwrap()).is_err());
    r.act(Request::Offline {key:p.key()}).unwrap();
    r.finance = None;
    assert!(send_finance(&mut r, &p, serde_json::from_value(input).unwrap()).unwrap_err().contains("尚未打开"));
    assert!(r.finance.is_none(), "health must not implicitly open or create a vault");
}
