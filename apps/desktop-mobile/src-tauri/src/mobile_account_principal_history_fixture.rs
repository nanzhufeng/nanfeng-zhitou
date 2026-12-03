//! Original public principal history through the authenticated Native finance route.
use super::*;
pub(super) fn run()->Value {
 let mut open=public_source_fixture::open();drop(open.runtime);
 let mut cache=nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"),open.keys.clone()).unwrap();let grant=cache.offline(&profile().key()).unwrap();drop(cache);
 let mut l=nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"),open.keys.clone(),&grant).unwrap();
 let (summary,account)=fund_series_fixture::arrange(&mut l);let scope=summary.fund_portfolio.as_ref().unwrap().scope.id.clone();
 let original=l.account_principal_history(&scope,"CNY").unwrap();assert_eq!(original.records.len(),1);
 let before=l.fund_ledger_account_analysis(&summary,&[account.clone()],None,None).unwrap();assert_eq!(before.principal_return.principal.unwrap().to_string(),"1100");drop(l);
 open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 let history=|o:&mut public_source_fixture::Opened,currency:&str|send(o,F::AccountPrincipalHistory{scope_id:scope.clone(),currency:currency.into()})["account_principal_history"].clone();
 assert_eq!(history(&mut open,"CNY"),serde_json::to_value(&original).unwrap());assert_eq!(history(&mut open,"USD")["records"].as_array().unwrap().len(),0);
 let h=nanfeng_core::account_analysis::principal::SourceHistory{start_date:"2026-09-28".into(),through_date:Some("2026-09-30".into()),opening:"1000".parse().unwrap(),flows:vec![nanfeng_core::account_analysis::principal::SourceFlow{date:"2026-09-29".into(),amount:"200".parse().unwrap()}]};
 let id="49".repeat(16);let record=send(&mut open,F::AccountPrincipalRecord{id:id.clone(),scope_id:scope.clone(),currency:"CNY".into(),history:h.clone(),evidence:"独立本金资料：期初1000，9月29日追加200".into(),confirmed:true})["account_principal_record"].clone();
 let recovered=history(&mut open,"CNY");assert_eq!(recovered["records"][0],record);assert_eq!(recovered["records"][1],serde_json::to_value(&original.records[0]).unwrap());
 let retry=send(&mut open,F::AccountPrincipalRecord{id,scope_id:scope.clone(),currency:"CNY".into(),history:h,evidence:"独立本金资料：期初1000，9月29日追加200".into(),confirmed:true});assert_eq!(retry["account_principal_record"],record);assert_eq!(history(&mut open,"CNY"),recovered);
 let analysis=|o:&mut public_source_fixture::Opened,s:nanfeng_storage::financial_summary::Report|send(o,F::FundLedgerAccountAnalysis{risk_reference:None,nav_source:None,benchmark_histories:vec![],summary:Box::new(s),accounts:vec![account.clone()],from_date:None,to_date:None})["fund_account_analysis"].clone();
 assert_eq!(analysis(&mut open,summary.clone()),serde_json::to_value(&before).unwrap());
 let mut query=summary.query.clone();query.known_ms=record["recorded_ms"].as_i64().unwrap();let current=send(&mut open,F::SummaryRead{query});let current:nanfeng_storage::financial_summary::Report=serde_json::from_value(current["summary"].clone()).unwrap();
 let report=analysis(&mut open,current.clone());assert_eq!(report["principal_return"]["principal"],"1200");assert_eq!(report["principal_return"]["net_profit"],"-68.5");
 drop(open.runtime);open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();open.access=open.runtime.dispatch(login(),&mut open.service).unwrap().access_id;
 assert_eq!(history(&mut open,"CNY"),recovered);assert_eq!(analysis(&mut open,summary.clone()),serde_json::to_value(&before).unwrap());assert_eq!(analysis(&mut open,current.clone()),report);
 json!({"original_history":original,"recovered_history":recovered,"original_summary":summary,"current_summary":current,"analysis":report,"scope":scope,"account":account,"old_source_unchanged":true,"exact_retry":true,"runtime_reopen_equal":true})
}
