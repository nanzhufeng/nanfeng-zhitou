// One authenticated Runtime owns every response. No page-private ledger fixture.
#[test]
fn native_workspace_current_account_terminal_summary_reopen() {
    use crate::ledger::Request as F;
    let (_temp, mut r, p)=runtime();
    r.mode="offline".into();
    let send=|r:&mut Runtime<Keys>,stage:&str,input:serde_json::Value| {
        let operation=serde_json::from_value(input.clone()).unwrap();
        send_finance(r,&p,operation).unwrap();
        if std::env::var("NF_G01_WORKSPACE_WIRE").as_deref()==Ok("1") {
            println!("G01_WORKSPACE_INPUT_{stage}={input}");
            println!("G01_WORKSPACE_WIRE_{stage}={}",serde_json::to_string(r.finance_result.as_ref().unwrap()).unwrap());
        }
    };
    send(&mut r,"empty",serde_json::json!({"action":"open","create":false}));
    assert!(r.finance_result.as_ref().unwrap().accounts.is_empty(),"unconfirmed account is not inventory");
    let start=1767225600000i64;
    send_finance(&mut r,&p,F::Preview {input:Input::Account {label:"同源合成USD账户".into(),opening:"1000".parse().unwrap(),opening_ms:start-1000,evidence:"独立金标期初1000；非真实金融资料".into()},currency:Some("USD".into()),listing:None}).unwrap();
    let token=r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::Confirm {token}).unwrap();
    let account=r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().account.clone();
    send_finance(&mut r,&p,F::DefineSecurity {symbol:"CONS".into(),venue:"XNAS".into(),currency:"USD".into(),name:"同源合成证券".into(),evidence:"独立证券定义".into(),kind:nanfeng_core::securities::InstrumentKind::Stock,timezone:"America/New_York".into(),from_ms:start-1000}).unwrap();
    let listing=r.finance_result.as_ref().unwrap().securities.iter().find(|s|s.symbol=="CONS").unwrap().listing.clone();
    send_finance(&mut r,&p,F::Preview {input:Input::Trade {account:account.id.clone(),side:nanfeng_core::trade_executions::TradeSide::Buy,quantity:"2".parse().unwrap(),price:"100".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:start,settlement_ms:start+86400000,evidence:"独立金标2×100+1".into()},currency:None,listing:Some(listing)}).unwrap();
    let token=r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::Confirm {token}).unwrap();
    send(&mut r,"open",serde_json::json!({"action":"open","create":false}));
    send(&mut r,"scope",serde_json::json!({"action":"summary_scope_view"}));
    let query=serde_json::json!({"currency":"USD","at_ms":start+172800000,"known_ms":0,"market_offset":480,"market_max_age":300000,"fx_max_age":300000,"valuation_policy":"trade_date_v2","fund_scope":null});
    let mut expected=None;
    for stage in ["current","reopened"] {
        if stage=="reopened" {r.lock();assert!(send_finance(&mut r,&p,F::Read {account:account.id.clone()}).is_err());r.act(Request::Offline {key:p.key()}).unwrap();}
        send(&mut r,&format!("{stage}_read"),serde_json::json!({"action":"read","account":account.id}));
        let snapshot=r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().clone();
        assert_eq!(snapshot.view.cash.to_string(),"799");
        assert_eq!(snapshot.view.positions[0].settled_quantity.to_string(),"2");
        assert_eq!(snapshot.view.positions[0].book_cost.to_string(),"201");
        if let Some(prior)=&expected {g08_holding_snapshot_unchanged(&snapshot,prior);}else{expected=Some(snapshot.clone());}
        send(&mut r,&format!("{stage}_terminal"),serde_json::json!({"action":"terminal","account":account.id,"offset":480,"max_age":300000}));
        let terminal=r.finance_result.as_ref().unwrap().terminal.as_ref().unwrap();
        g08_holding_snapshot_unchanged(&terminal.ledger,&snapshot);
        assert_eq!(terminal.positions.len(),1);
        send(&mut r,&format!("{stage}_summary"),serde_json::json!({"action":"summary_read","query":query}));
        let report=r.finance_result.as_ref().unwrap().summary.as_ref().unwrap();
        let row=report.rows.iter().find(|row|row.account==account.id).unwrap();
        assert_eq!(row.cash.as_ref().unwrap().to_string(),"799");
        assert!(row.holdings.is_none(),"no quote means Unknown, not cost or zero");
        assert!(report.total.is_none());
        assert!(report.official_value.is_none());
        assert!(!report.external_verified);
        send(&mut r,&format!("{stage}_deposits"),serde_json::json!({"action":"term_deposit_read","account":account.id}));
        send(&mut r,&format!("{stage}_returns"),serde_json::json!({"action":"portfolio_return_history_page","offset":0}));
    }
}
