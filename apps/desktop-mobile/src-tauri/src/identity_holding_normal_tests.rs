fn g08_holding_wire(r: &Runtime<Keys>, stage: &str) {
    if std::env::var("NF_G08_HOLDING_WIRE").as_deref() == Ok("1") {
        println!("G08_HOLDING_WIRE_{stage}={}", serde_json::to_string(r.finance_result.as_ref().unwrap()).unwrap());
    }
}
fn g08_holding_input(r: &mut Runtime<Keys>, p: &Profile, stage: &str, input: serde_json::Value) -> Result<(), String> {
    let operation = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;
    if std::env::var("NF_G08_HOLDING_WIRE").as_deref() == Ok("1") {
        println!("G08_HOLDING_INPUT_{stage}={input}");
    }
    send_finance(r, p, operation)
}
fn g08_holding_snapshot_unchanged(actual:&nanfeng_storage::ledger_workflow::Snapshot, expected:&nanfeng_storage::ledger_workflow::Snapshot) {
    assert!(actual.as_of_ms>=expected.as_of_ms,"normal reads advance their current read timestamp");
    let mut current_expected=expected.clone();
    current_expected.as_of_ms=actual.as_of_ms;
    // Read uses read_at(now, now): the v2 fingerprint includes both time coordinates.
    // Reproject the original complete trade inputs, never copy the actual fingerprint.
    for position in &mut current_expected.view.positions {
        let inputs: Vec<_> = expected.trades.iter().filter(|trade|
            trade.catalog==position.catalog && trade.instrument==position.instrument
        ).cloned().collect();
        *position=nanfeng_core::position_projection::project_at(
            &inputs,actual.as_of_ms,actual.as_of_ms
        ).unwrap();
    }
    assert_eq!(serde_json::to_vec(actual).unwrap(),serde_json::to_vec(&current_expected).unwrap(),"all financial facts, original inputs and source bindings remain exact at the normal current read time");
}

#[test]
fn native_holding_security_single_authenticated_request() {
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    send_finance(&mut r,&p,crate::ledger::Request::DefineSecurity {
        symbol:"ABC".into(),venue:"XNAS".into(),currency:"USD".into(),name:"合成ABC".into(),
        evidence:"合成最小正常证券定义".into(),kind:nanfeng_core::securities::InstrumentKind::Stock,
        timezone:"America/New_York".into(),from_ms:1767225600000,
    }).unwrap();
    assert_eq!(r.finance_result.as_ref().unwrap().securities.iter().filter(|s|s.symbol=="ABC"&&s.currency=="USD").count(),1);
}

#[test]
fn native_holding_narrow_routes_identity_lease_lock_and_revocation() {
    let (_temp, mut r, p)=runtime();
    r.mode="offline".into();
    let inputs=vec![
        serde_json::json!({"action":"define_security","symbol":"ABC","venue":"XNAS","currency":"USD","name":"合成ABC","evidence":"合成门禁","kind":"stock","timezone":"America/New_York","from_ms":1767225600000i64}),
        serde_json::json!({"action":"holding_archive_from_file","file_id":"synthetic-missing","cutoff_ms":1767225600000i64,"offset_minutes":0}),
        serde_json::json!({"action":"activity_cash_mapping","source_account":"U_SYN","currency":"USD"}),
        serde_json::json!({"action":"holding_compare","request":{"file_id":"synthetic-missing","scopes":[],"mappings":[],"basis":"trade_date","cost_compatible":false,"evidence":"合成门禁"}}),
        serde_json::json!({"action":"holding_sources","offset":0}),
        serde_json::json!({"action":"holding_reports_page","offset":0}),
        serde_json::json!({"action":"holding_reports"}),
        serde_json::json!({"action":"holding_source","id":"synthetic-missing"}),
        serde_json::json!({"action":"holding_archive","name":"synthetic.csv","raw":[],"cutoff_ms":1767225600000i64,"offset_minutes":0}),
    ];
    let invoke=|r:&mut Runtime<Keys>,key:String,access_id:String,input:&serde_json::Value| {
        r.act(Request::Finance {key,access_id,operation:Box::new(serde_json::from_value(input.clone()).unwrap())})
    };
    for input in &inputs {
        let access=r.access_id.clone();
        assert_eq!(invoke(&mut r,"another-owner".into(),access,input).unwrap_err(),"IDENTITY_MISMATCH");
        assert_eq!(invoke(&mut r,p.key(),"stale-lease".into(),input).unwrap_err(),"IDENTITY_MISMATCH");
    }
    r.denied.insert(p.key());
    for input in &inputs {
        let access=r.access_id.clone();
        assert_eq!(invoke(&mut r,p.key(),access,input).unwrap_err(),"DEVICE_REVOKED");
    }
    r.denied.clear();
    r.cache.set_state(&p.key(),"revoked",false).unwrap();
    for input in &inputs {
        let access=r.access_id.clone();
        assert!(invoke(&mut r,p.key(),access,input).is_err(),"cached revocation must deny {input}");
    }
    r.lock();
    for input in &inputs {
        assert_eq!(invoke(&mut r,p.key(),"old-lease".into(),input).unwrap_err(),"IDENTITY_MISMATCH");
    }
}

#[test]
fn native_holding_normal_sources_reports_reopen_readonly() {
    use crate::ledger::Request as F;
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let send = |r: &mut Runtime<Keys>, operation| send_finance(r, &p, operation);
    let d = |v: &str| v.parse().unwrap();
    let day = |n: i64| 1767225600000 + (n-1)*86400000;
    send(&mut r, F::Preview { input: Input::Account { label: "本人合成持仓USD".into(), opening: d("1000"), opening_ms: day(1)-1000, evidence: "合成期初1000；非真实券商账户".into() }, currency: Some("USD".into()), listing: None }).unwrap();
    let token = r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
    send(&mut r, F::Confirm { token }).unwrap();
    let account = r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().account.clone();
    send(&mut r, F::DefineSecurity { symbol: "ABC".into(), venue: "XNAS".into(), currency: "USD".into(), name: "合成ABC".into(), evidence: "合成独立证券映射".into(), kind: nanfeng_core::securities::InstrumentKind::Stock, timezone: "America/New_York".into(), from_ms: day(1)-1000 }).unwrap();
    let listing = r.finance_result.as_ref().unwrap().securities.iter().find(|s|s.symbol=="ABC"&&s.currency=="USD"&&s.venue=="XNAS").unwrap().listing.clone();
    send(&mut r, F::Preview { input: Input::Trade { account: account.id.clone(), side: nanfeng_core::trade_executions::TradeSide::Buy, quantity: d("2"), price: d("100"), fee: d("1"), tax: d("0"), trade_ms: day(1), settlement_ms: day(2), evidence: "本人独立合成规范成交2×100+费1；不是活动报表聚合订单".into() }, currency: None, listing: Some(listing.clone()) }).unwrap();
    let token = r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
    send(&mut r, F::Confirm { token }).unwrap();
    let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 2026 - 一月 6, 2026\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,2026-01-03,Synthetic deposit,5\n未平仓持仓,Header,DataDiscriminator,资产分类,货币,代码,数量\n未平仓持仓,Data,Summary,股票,USD,ABC,3\n".as_bytes().to_vec();
    g08_holding_input(&mut r, &p, "archived", serde_json::json!({"action":"file_archive_activity","name":"synthetic-holding-activity.csv","raw":raw})).unwrap();
    g08_holding_wire(&r,"archived");
    let file = r.finance_result.as_ref().unwrap().file.as_ref().unwrap().clone();
    send(&mut r, F::ActivityCashImportPreview { file_id: file.id.clone(), source_line: 8, account: account.id.clone(), effective_ms: day(3), offset_minutes: 0, mapping_evidence: "本人合成U_SYN/USD明确归属".into() }).unwrap();
    let token = r.finance_result.as_ref().unwrap().activity_cash_import_preview.as_ref().unwrap().token.clone();
    send(&mut r, F::ActivityCashImportConfirm { token, distinct_reason: String::new() }).unwrap();
    g08_holding_wire(&r,"cash_confirmed");
    send(&mut r, F::Read { account: account.id.clone() }).unwrap();
    g08_holding_wire(&r,"seeded");
    let snapshot = r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().clone();
    assert_eq!(snapshot.view.cash.to_string(),"804","1000-2*100-1+5");
    assert_eq!(snapshot.trades.len(),1,"aggregate Order is inventory only");
    assert_eq!(snapshot.view.positions[0].settled_quantity.to_string(),"2");
    assert_eq!(snapshot.view.positions[0].book_cost.to_string(),"201");
    let activity_input = serde_json::json!({"action":"holding_archive_from_file","file_id":file.id,"cutoff_ms":day(6),"offset_minutes":0});
    g08_holding_input(&mut r,&p,"activity_source",activity_input.clone()).unwrap();
    g08_holding_wire(&r,"activity_source");
    let activity = r.finance_result.as_ref().unwrap().holding_source.as_ref().unwrap().clone();
    assert_eq!(activity.raw_sha256,file.raw_sha256);
    assert_eq!(activity.document.rows[0].line,10);
    assert!(activity.document.rows[0].conid.is_empty());
    g08_holding_input(&mut r,&p,"activity_retry",activity_input).unwrap();
    assert_eq!(r.finance_result.as_ref().unwrap().holding_source.as_ref().unwrap().id,activity.id);
    g08_holding_input(&mut r,&p,"mapping",serde_json::json!({"action":"activity_cash_mapping","source_account":"U_SYN","currency":"USD"})).unwrap();
    g08_holding_wire(&r,"mapping");
    let compare = |source: &nanfeng_storage::holding_checks::Source, cost, evidence: &str| serde_json::json!({"action":"holding_compare","request":{"file_id":source.id,"scopes":[{"source_account":"U_SYN","account":account.id,"complete":true}],"mappings":[{"line":source.document.rows[0].line,"listing":listing}],"basis":"trade_date","cost_compatible":cost,"evidence":evidence}});
    let activity_compare = compare(&activity,false,"本人核对完整合成范围及证券；活动报表无合约号/成本，数量差异须解释");
    g08_holding_input(&mut r,&p,"activity_compared",activity_compare.clone()).unwrap();
    g08_holding_wire(&r,"activity_compared");
    let report = r.finance_result.as_ref().unwrap().holding_report.as_ref().unwrap();
    assert_eq!(report.status,"unknown");
    assert_eq!(report.rows[0].quantity.status,"difference");
    assert_eq!(report.rows[0].quantity.derived.unwrap().to_string(),"2");
    assert_eq!(report.rows[0].quantity.stated.unwrap().to_string(),"3");
    assert_eq!(report.rows[0].quantity.difference.unwrap().to_string(),"-1","local 2 minus stated 3");
    assert_eq!(report.rows[0].cost.status,"unknown");
    let flex_raw=b"ClientAccountID,CurrencyPrimary,AssetClass,Symbol,Conid,ReportDate,Quantity,CostBasisMoney,LevelOfDetail\nU_SYN,USD,STK,ABC,123,20260106,2,201,SUMMARY\n".to_vec();
    g08_holding_input(&mut r,&p,"flex_source",serde_json::json!({"action":"holding_archive","name":"synthetic-holding-flex.csv","raw":flex_raw,"cutoff_ms":day(6),"offset_minutes":0})).unwrap();
    g08_holding_wire(&r,"flex_source");
    let flex = r.finance_result.as_ref().unwrap().holding_source.as_ref().unwrap().clone();
    let flex_compare=compare(&flex,true,"本人独立金标数量2/移动平均含费成本201；明确合成完整范围");
    g08_holding_input(&mut r,&p,"flex_compared",flex_compare.clone()).unwrap();
    g08_holding_wire(&r,"flex_compared");
    let matched=r.finance_result.as_ref().unwrap().holding_report.as_ref().unwrap();
    assert_eq!(matched.status,"matched");
    assert_eq!(matched.rows[0].cost.derived.unwrap().to_string(),"201");
    assert_eq!(matched.rows[0].cost.status,"matched");
    g08_holding_input(&mut r,&p,"reports",serde_json::json!({"action":"holding_reports_page","offset":0})).unwrap();
    g08_holding_wire(&r,"reports");
    let reports=serde_json::to_vec(&r.finance_result.as_ref().unwrap().holding_reports).unwrap();
    assert_eq!(r.finance_result.as_ref().unwrap().holding_reports.len(),2);
    send(&mut r,F::HoldingSources {offset:0}).unwrap();g08_holding_wire(&r,"sources");
    let sources=serde_json::to_vec(r.finance_result.as_ref().unwrap().holding_sources.as_ref().unwrap()).unwrap();
    send(&mut r,F::FileSource {file_id:file.id.clone()}).unwrap();g08_holding_wire(&r,"file_source");
    let file_bytes=serde_json::to_vec(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap();
    send(&mut r,F::Read {account:account.id.clone()}).unwrap();
    g08_holding_wire(&r,"unchanged_snapshot");
    g08_holding_snapshot_unchanged(r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap(),&snapshot);
    r.lock();assert!(send(&mut r,F::HoldingReportsPage {offset:0}).is_err());
    r.act(Request::Offline {key:p.key()}).unwrap();
    let verify=|r:&mut Runtime<Keys>,stage:&str| {
        send(r,F::HoldingReportsPage {offset:0}).unwrap();g08_holding_wire(r,&format!("{stage}_reports"));
        assert_eq!(serde_json::to_vec(&r.finance_result.as_ref().unwrap().holding_reports).unwrap(),reports);
        send(r,F::HoldingReports).unwrap();g08_holding_wire(r,&format!("{stage}_reports_legacy"));
        assert_eq!(serde_json::to_vec(&r.finance_result.as_ref().unwrap().holding_reports).unwrap(),reports);
        send(r,F::ActivityCashMapping {source_account:"U_SYN".into(),currency:"USD".into()}).unwrap();g08_holding_wire(r,&format!("{stage}_mapping"));
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().activity_cash_mapping.as_ref().unwrap()).unwrap(),serde_json::json!({"source_account":"U_SYN","currency":"USD","account":account.id}));
        send(r,F::HoldingSources {offset:0}).unwrap();g08_holding_wire(r,&format!("{stage}_sources"));
        assert_eq!(serde_json::to_vec(r.finance_result.as_ref().unwrap().holding_sources.as_ref().unwrap()).unwrap(),sources);
        for (label,source) in [("activity",&activity),("flex",&flex)] {
            send(r,F::HoldingSource {id:source.id.clone()}).unwrap();g08_holding_wire(r,&format!("{stage}_{label}"));
            assert_eq!(serde_json::to_vec(r.finance_result.as_ref().unwrap().holding_source.as_ref().unwrap()).unwrap(),serde_json::to_vec(source).unwrap());
        }
        send(r,F::FileSource {file_id:file.id.clone()}).unwrap();g08_holding_wire(r,&format!("{stage}_file"));
        assert_eq!(serde_json::to_vec(r.finance_result.as_ref().unwrap().file.as_ref().unwrap()).unwrap(),file_bytes);
        send(r,F::Read {account:account.id.clone()}).unwrap();g08_holding_wire(r,&format!("{stage}_snapshot"));
        g08_holding_snapshot_unchanged(r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap(),&snapshot);
    };
    verify(&mut r,"reopened");
    let (backup_raw,code)=g14_absent_backup(&mut r,&p);
    send(&mut r,F::RecoveryPrepare {raw:backup_raw,recovery_code:code.to_string()}).unwrap();
    let token=r.finance_result.as_ref().unwrap().recovery_preview.as_ref().unwrap().token.clone();
    send(&mut r,F::RecoveryConfirm {token}).unwrap();
    let workspace=r.finance_workspace.clone().unwrap();
    verify(&mut r,"readonly");assert!(r.finance_result.as_ref().unwrap().readonly);
    assert!(send(&mut r,F::DefineSecurity {symbol:"BLOCKED".into(),venue:"XNAS".into(),currency:"USD".into(),name:"合成拒写".into(),evidence:"恢复只读不得定义证券".into(),kind:nanfeng_core::securities::InstrumentKind::Stock,timezone:"America/New_York".into(),from_ms:day(1)}).unwrap_err().contains("只读"));
    for input in [activity_compare,flex_compare,serde_json::json!({"action":"holding_archive_from_file","file_id":file.id,"cutoff_ms":day(6),"offset_minutes":0}),serde_json::json!({"action":"holding_archive","name":"blocked.csv","raw":flex_raw,"cutoff_ms":day(6),"offset_minutes":0})] {
        let operation=serde_json::from_value(input).unwrap();
        assert!(send(&mut r,operation).unwrap_err().contains("只读"));
    }
    r.lock();r.act(Request::Offline {key:p.key()}).unwrap();
    send(&mut r,F::RecoveryList).unwrap();send(&mut r,F::RecoveryOpen {workspace:Some(workspace)}).unwrap();
    verify(&mut r,"readonly_reopened");assert!(r.finance_result.as_ref().unwrap().readonly);
}
