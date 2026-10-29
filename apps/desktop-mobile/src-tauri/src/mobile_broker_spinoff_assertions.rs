//! Source-bound SO through the existing Runtime, original proposal and replay.
use super::*;
fn deny_readonly_and_assert_locked(f:&mut Fixture,operation:Value){
 let request:Request=serde_json::from_value(json!({"action":"finance","key":profile().key(),"access_id":f.access,"operation":operation})).unwrap();
 let response=f.runtime.dispatch(request,&mut f.service).unwrap();
 assert!(response.error.as_deref().is_some_and(|e|e.contains("恢复工作区只读")));assert!(response.finance.is_none());
 assert!(response.profile.is_none());assert!(response.access_id.is_empty());assert_eq!(response.mode,"locked");
}
fn assert_replay_except_read_clock(actual:&Value,expected:&Value){
 let a=actual["request"]["known_ms"].as_i64().unwrap();let b=expected["request"]["known_ms"].as_i64().unwrap();assert!(a>=b);
 for path in ["/input_fingerprint","/position/input_fingerprint"] {
  let x=actual.pointer(path).unwrap().as_str().unwrap();let y=expected.pointer(path).unwrap().as_str().unwrap();
  assert_eq!(x.len(),64);assert_eq!(y.len(),64);assert!(x.bytes().chain(y.bytes()).all(|c|c.is_ascii_hexdigit()));
  if a==b{assert_eq!(x,y)}
 }
 let mut x=actual.clone();let mut y=expected.clone();
 for path in ["/request/known_ms","/input_fingerprint","/position/input_fingerprint"]{*x.pointer_mut(path).unwrap()=Value::Null;*y.pointer_mut(path).unwrap()=Value::Null;}
 assert!(x==y,"replay changed beyond the observed read clock and its two derived query fingerprints");
}
pub(super) fn run(){std::thread::Builder::new().name("m3-spinoff-source".into()).stack_size(8388608).spawn(||{
 use nanfeng_storage::broker_corporate_sources::{Review,SOURCE};
 use nanfeng_core::corporate_action_sources as sources;
 let d=|s:&str|s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
 let mut f=Fixture::new();
 let parent=f.send(F::DefineSecurity{symbol:"SYN_SO_PARENT".into(),venue:"XNAS".into(),currency:"USD".into(),name:"Synthetic SO parent".into(),evidence:"Independent parent identity".into(),kind:nanfeng_core::securities::InstrumentKind::Stock,timezone:"UTC".into(),from_ms:1}).securities.into_iter().find(|s|s.symbol=="SYN_SO_PARENT").unwrap();
 let child=f.send(F::DefineSecurity{symbol:"SYN_SO_CHILD".into(),venue:"XNAS".into(),currency:"USD".into(),name:"Synthetic SO child".into(),evidence:"Independent child identity and issuer terms".into(),kind:nanfeng_core::securities::InstrumentKind::Stock,timezone:"UTC".into(),from_ms:1}).securities.into_iter().find(|s|s.symbol=="SYN_SO_CHILD").unwrap();
 let p=f.send(F::Preview{input:Input::Trade{account:f.account.clone(),side:nanfeng_core::trade_executions::TradeSide::Buy,quantity:d("2"),price:d("100"),fee:d("1"),tax:d("0"),trade_ms:1788955200000,settlement_ms:1788955200000,evidence:"Independent original 2 shares, total cost201".into()},currency:None,listing:Some(parent.listing.clone())}).preview.unwrap();f.send(F::Confirm{token:p.token});let before=f.snapshot();assert_eq!(before.view.cash.to_string(),"799.25");
 let raw=r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_NATIVE_REVIEW" currency="USD"/><ChangeInNAV accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="999.25"/><CashReport/><Trades/><OpenPositions/><CashTransactions/><CorporateActions><CorporateAction accountId="U_SYN_NATIVE_REVIEW" transactionID="SO_PARENT" conid="123" symbol="SYN_SO_PARENT" assetCategory="STK" currency="USD" reportDate="20260910" dateTime="20260910;120000" type="SO" quantity="2" description="SYNTHETIC issuer group; explicit parent"/><CorporateAction accountId="U_SYN_NATIVE_REVIEW" transactionID="SO_CHILD" conid="456" symbol="SYN_SO_CHILD" assetCategory="STK" currency="USD" reportDate="20260910" dateTime="20260910;120000" type="SO" quantity="1" description="SYNTHETIC child leg; independent ratio and cost proof required"/></CorporateActions></FlexStatement></FlexStatements></FlexQueryResponse>"#;
 let raw=raw.replace("</CorporateActions>",r#"<CorporateAction accountId="U_SYN_NATIVE_REVIEW" transactionID="OTHER_SO" conid="999" symbol="SYN_UNRELATED" assetCategory="STK" currency="USD" reportDate="20260910" dateTime="20260910;120000" type="SO" quantity="7" description="SYNTHETIC different issuer same day; must not contaminate reviewed parent-child group"/></CorporateActions>"#);
 let request=months::Request{id:"7".repeat(32),account:"U_SYN_NATIVE_REVIEW".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:profile().user_id,id:"d".repeat(32),version:1},requested_ms:2};f.source=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().source;
 let lease=f.runtime.broker_month_begin_bound(&profile().key(),&f.access,request.clone(),&f.source,true).unwrap();f.runtime.broker_month_callback(&lease,Operation::Start).unwrap();f.runtime.broker_month_callback(&lease,Operation::Reference("876543210")).unwrap();f.runtime.broker_month_callback(&lease,Operation::Archive(raw.as_bytes())).unwrap();f.raw_id=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw[0].id.clone();
 let parsed=f.send(F::BrokerMonthParsedRebuild{raw_id:f.raw_id.clone(),source:f.source.clone(),confirmed:true}).broker_month_parsed.unwrap();let row=parsed.source.corporate_actions.iter().find(|r|r.conid=="123").unwrap();let mut legs=parsed.source.corporate_actions.iter().filter(|r|r.conid=="123"||r.conid=="456").map(|r|r.stable_id.clone()).collect::<Vec<_>>();legs.sort();
 let review=Review{successor_listing:Some(child.listing.clone()),successor_conid:Some("456".into()),raw_id:f.raw_id.clone(),raw_sha256:parsed.raw_sha256.clone(),parser_version:parsed.parser_version.clone(),parsed_sha256:parsed.parsed_sha256.clone(),stable_id:row.stable_id.clone(),account:f.account.clone(),listing:parent.listing.clone(),conid:"123".into(),offset_minutes:0,order:1,ratio_numerator:d("1"),ratio_denominator:d("2"),terms_reviewed:true,evidence:"SYNTHETIC issuer SO parent123 child456; new1 per parent2; independently supported child cost1/4".into(),group_id:Some("SYN-SO-ISSUER-20260910".into()),source_leg_ids:legs};
 let input=|r:&Review|sources::Input{listing:r.listing.clone(),source:SOURCE.into(),source_namespace:String::new(),version:String::new(),from_ms:0,to_ms:0,coverage:sources::Coverage::Partial,raw:vec![],reason:serde_json::to_string(r).unwrap()};
 let mut bad=review.clone();bad.successor_listing=Some(parent.listing.clone());f.deny(json!({"action":"corporate_source_prepare","input":input(&bad)}),"BROKER_CORPORATE_SO_SUCCESSOR_MISMATCH");
 bad=review.clone();bad.source_leg_ids.pop();f.deny(json!({"action":"corporate_source_prepare","input":input(&bad)}),"BROKER_CORPORATE_GROUP_LEGS_MISMATCH");
 for (key,access) in [(format!("{}-{}","1".repeat(32),"9".repeat(32)),f.access.clone()),(profile().key(),"wrong-access".into())]{let r=f.runtime.dispatch(Request::Finance{key,access_id:access,operation:Box::new(F::CorporateSourcePrepare{input:Box::new(input(&review))})},&mut f.service).unwrap();assert!(r.error.is_some());assert!(r.finance.is_none());f.reopen();}
 let source_preview=f.send(F::CorporateSourcePrepare{input:Box::new(input(&review))}).corporate_source_preview.unwrap();
 let frozen=f.send(F::CorporateSourceFinish{token:source_preview.token.clone(),publish:true,confirmed:true}).corporate_source_frozen.unwrap();
 let draft=json!({"source_id":frozen.body.context.id,"event_key":frozen.body.events[0].event.event_key,"account":f.account,"flat_at_ms":1,"history_through_ms":1790812740000i64,"history_evidence":"Independent complete parent history before original trade","withholding_tax":null,"reason":"Human reviews SO quantity and cost with separate evidence","spin_off":{"successor_listing":child.listing,"cost_numerator":"1","cost_denominator":"4"}});
 let mut bad_cost=draft.clone();bad_cost["spin_off"]["cost_numerator"]=json!("4");f.deny(json!({"action":"corporate_application_prepare","draft":bad_cost}),"SO后继证券或独立成本分配不匹配");
 let application=f.wire(json!({"action":"corporate_application_prepare","draft":draft})).corporate_application_preview.unwrap();
 match &application.candidate.proposal{nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal{settled_quantity_after,book_cost_after,successor_position:Some(s),cash_entitlement:None,..}=>{assert_eq!(settled_quantity_after.to_string(),"2");assert_eq!(book_cost_after.to_string(),"150.75");assert_eq!(s.quantity.to_string(),"1");assert_eq!(s.book_cost.to_string(),"50.25");assert_eq!(s.instrument,child.instrument);assert_eq!(s.listing.as_deref(),Some(child.listing.as_str()));},_=>panic!("SO must use original parent/child proposal")}
 let saved=f.send(F::CorporateApplicationFinish{token:application.token.clone(),confirmed:true}).corporate_application_saved.unwrap();assert_eq!(f.send(F::CorporateApplicationRead{token:application.token.clone()}).corporate_application_saved,Some(saved.clone()));assert_eq!(f.send(F::CorporateApplicationFinish{token:application.token.clone(),confirmed:true}).corporate_application_saved,Some(saved.clone()));
 let replay=f.wire(json!({"action":"corporate_application_inspect","token":application.token}));let replay=serde_json::to_value(replay).unwrap()["corporate_application_report"].clone();assert_eq!(replay["position"]["settled_quantity"],"2");assert_eq!(replay["position"]["book_cost"],"150.75");assert_eq!(replay["successor_positions"][0]["quantity"],"1");assert_eq!(replay["successor_positions"][0]["book_cost"],"50.25");assert_eq!(replay["successor_positions"][0]["position_booked"],false);
 assert_eq!(f.snapshot().trades,before.trades);assert_eq!(f.snapshot().cash_events,before.cash_events);assert_eq!(f.snapshot().view.cash.to_string(),"799.25");
 f.deny(json!({"action":"corporate_application_prepare","draft":draft}),"BROKER_CORPORATE_ALREADY_APPLIED");
 f.reopen();assert_eq!(f.send(F::CorporateSourceRead{id:frozen.body.context.id.clone()}).corporate_source_frozen.unwrap().body,frozen.body);assert_eq!(f.send(F::CorporateApplicationRead{token:application.token.clone()}).corporate_application_saved,Some(saved.clone()));

 let delivery_draft=json!({"application_token":application.token,"source_id":frozen.body.context.id,"observed_quantity":"1","observed_ms":1790812740000i64,"evidence":"Independent human-observed synthetic custody delivery, quantity1 and explicitly selected UTC cutoff"});
 let mut wrong_delivery=delivery_draft.clone();wrong_delivery["observed_quantity"]=json!("2");f.deny(json!({"action":"corporate_successor_prepare","draft":wrong_delivery}),"实际数量与原未交付权益不一致");
 let delivery=f.wire(json!({"action":"corporate_successor_prepare","draft":delivery_draft}));let delivery=serde_json::to_value(delivery).unwrap()["corporate_successor_preview"].clone();let delivery_token=delivery["token"].as_str().unwrap().to_string();
 for (key,access) in [(format!("{}-{}","1".repeat(32),"9".repeat(32)),f.access.clone()),(profile().key(),"wrong-access".into())] {
  let operation: F=serde_json::from_value(json!({"action":"corporate_successor_finish","token":delivery_token,"confirmed":true})).unwrap();
  let denied=f.runtime.dispatch(Request::Finance{key,access_id:access,operation:Box::new(operation)},&mut f.service).unwrap();
  assert!(denied.error.is_some());assert!(denied.finance.is_none());f.reopen();
 }
 let refreshed_delivery=f.wire(json!({"action":"corporate_successor_prepare","draft":delivery_draft}));
 let delivery=serde_json::to_value(refreshed_delivery).unwrap()["corporate_successor_preview"].clone();let delivery_token=delivery["token"].as_str().unwrap().to_string();
 if std::env::args().any(|a|a=="--spin-off-raw-revision") {
  let revised=raw.replace("type=\"SO\" quantity=\"1\"","type=\"SO\" quantity=\"2\"");assert_ne!(revised,raw);
  let revised_request=months::Request{id:"8".repeat(32),..request.clone()};f.source=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().source;
  let lease=f.runtime.broker_month_begin_bound(&profile().key(),&f.access,revised_request,&f.source,true).unwrap();
  f.runtime.broker_month_callback(&lease,Operation::Start).unwrap();f.runtime.broker_month_callback(&lease,Operation::Reference("987654321")).unwrap();f.runtime.broker_month_callback(&lease,Operation::Archive(revised.as_bytes())).unwrap();
  f.deny(json!({"action":"corporate_successor_finish","token":delivery_token,"confirmed":true}),"BROKER_ECONOMIC_SOURCE_REVISION_REVIEW_REQUIRED");
  let unchanged=serde_json::to_value(f.wire(json!({"action":"corporate_application_inspect","token":application.token}))).unwrap()["corporate_application_report"].clone();
  assert_replay_except_read_clock(&unchanged,&replay);assert_eq!(f.snapshot().trades,before.trades);assert_eq!(f.snapshot().cash_events,before.cash_events);
  assert!(serde_json::to_value(f.wire(json!({"action":"corporate_successor_read","token":delivery_token}))).unwrap()["corporate_successor_saved"].is_null());
  f.reopen();assert_eq!(f.send(F::CorporateSourceRead{id:frozen.body.context.id.clone()}).corporate_source_frozen.unwrap().body,frozen.body);
  assert_replay_except_read_clock(&serde_json::to_value(f.wire(json!({"action":"corporate_application_inspect","token":application.token}))).unwrap()["corporate_application_report"],&replay);
  println!("{}",json!({"contract":"native-corporate-source","normalSO":true,"pendingDeliveryRawRevisionDenied":true,"oldApplicationReplayUnchanged":true,"noDeliveryCommitted":true,"coldReadExact":true,"actualAppIPC":false,"fullM3Complete":false}));return;
 }
 assert!(serde_json::to_value(f.wire(json!({"action":"corporate_successor_finish","token":delivery_token,"confirmed":false}))).unwrap()["corporate_successor_saved"].is_null());
 let delivered=serde_json::to_value(f.wire(json!({"action":"corporate_successor_finish","token":delivery_token,"confirmed":true}))).unwrap()["corporate_successor_saved"].clone();assert_eq!(delivered["record"]["body"]["kind"],"deliver_successor_position");
 assert_eq!(serde_json::to_value(f.wire(json!({"action":"corporate_successor_read","token":delivery_token}))).unwrap()["corporate_successor_saved"],delivered);
 assert_eq!(serde_json::to_value(f.wire(json!({"action":"corporate_successor_finish","token":delivery_token,"confirmed":true}))).unwrap()["corporate_successor_saved"],delivered);
 f.deny(json!({"action":"corporate_successor_prepare","draft":delivery_draft}),"实际数量与原未交付权益不一致");
 let delivered_report=serde_json::to_value(f.wire(json!({"action":"corporate_application_inspect","token":application.token}))).unwrap()["corporate_application_report"].clone();assert_eq!(delivered_report["successor_positions"][0]["position_booked"],true);assert_eq!(delivered_report["successor_positions"][0]["quantity"],"1");assert_eq!(delivered_report["successor_positions"][0]["book_cost"],"50.25");assert_eq!(delivered_report["position"]["book_cost"],"150.75");
 assert_eq!(f.snapshot().trades,before.trades);assert_eq!(f.snapshot().cash_events,before.cash_events);
 f.reopen();assert_eq!(serde_json::to_value(f.wire(json!({"action":"corporate_successor_read","token":delivery_token}))).unwrap()["corporate_successor_saved"],delivered);
 let accounts=f.send(F::Accounts);if let Ok(path)=std::env::var("M3_NATIVE_CORPORATE_DTO"){std::fs::write(path,serde_json::to_vec(&json!({"parsed":parsed,"review":review,"source_preview":source_preview,"frozen":frozen,"draft":draft,"application":application,"saved":saved,"report":replay,"accounts":accounts.accounts,"securities":accounts.securities,"child":child,"delivery_draft":delivery_draft,"delivery":delivery,"delivered":delivered,"delivered_report":delivered_report})).unwrap()).unwrap();}
 let backup=f.send(F::Backup).backup.unwrap();let material=f.send(F::RevealRecovery{backup_id:backup.id}).recovery_code.unwrap();let backup_raw=std::fs::read(backup.package_path).unwrap();
 let restore=f.send(F::RecoveryPrepare{raw:backup_raw.clone(),recovery_code:material.clone()}).recovery_preview.unwrap();assert!(f.send(F::RecoveryConfirm{token:restore.token}).readonly);
 assert_eq!(f.send(F::CorporateApplicationRead{token:application.token.clone()}).corporate_application_saved,Some(saved.clone()));
 assert_eq!(f.send(F::CorporateSourceRead{id:frozen.body.context.id.clone()}).corporate_source_frozen.unwrap().body,frozen.body);
 assert_eq!(serde_json::to_value(f.wire(json!({"action":"corporate_successor_read","token":delivery_token}))).unwrap()["corporate_successor_saved"],delivered);
 assert_replay_except_read_clock(&serde_json::to_value(f.wire(json!({"action":"corporate_application_inspect","token":application.token}))).unwrap()["corporate_application_report"],&delivered_report);
 f.reopen();
 for operation in [json!({"action":"corporate_application_prepare","draft":draft}),json!({"action":"corporate_successor_prepare","draft":delivery_draft})]{
  let restore=f.send(F::RecoveryPrepare{raw:backup_raw.clone(),recovery_code:material.clone()}).recovery_preview.unwrap();assert!(f.send(F::RecoveryConfirm{token:restore.token}).readonly);
  deny_readonly_and_assert_locked(&mut f,operation);f.reopen();
 }
 f.reopen();
 let revised=raw.replace("type=\"SO\" quantity=\"1\"","type=\"SO\" quantity=\"2\"");assert_ne!(revised,raw);
 let revised_request=months::Request{id:"9".repeat(32),..request};f.source=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().source;
 let lease=f.runtime.broker_month_begin_bound(&profile().key(),&f.access,revised_request,&f.source,true).unwrap();f.runtime.broker_month_callback(&lease,Operation::Start).unwrap();f.runtime.broker_month_callback(&lease,Operation::Reference("987654321")).unwrap();f.runtime.broker_month_callback(&lease,Operation::Archive(revised.as_bytes())).unwrap();
 f.deny(json!({"action":"corporate_successor_prepare","draft":delivery_draft}),"BROKER_ECONOMIC_SOURCE_REVISION_REVIEW_REQUIRED");
 assert_eq!(serde_json::to_value(f.wire(json!({"action":"corporate_successor_read","token":delivery_token}))).unwrap()["corporate_successor_saved"],delivered);
 assert_replay_except_read_clock(&serde_json::to_value(f.wire(json!({"action":"corporate_application_inspect","token":application.token}))).unwrap()["corporate_application_report"],&delivered_report);
 println!("{}",json!({"contract":"native-corporate-source","normalSO":true,"originalReplay":true,"parentCost150_75Child50_25":true,"parentQuantity2Child1":true,"successorIndependentlyDelivered":true,"sameDayUnrelatedSOExcluded":true,"groupOmissionDenied":true,"actualQuantityChecked":true,"deliveryOwnerAccessDenied":true,"duplicateDeliveryDenied":true,"lateRawRevisionDeniedHistoricalReceiptExact":true,"noSyntheticTradeCash":true,"coldReadonlyRestoreExact":true,"actualAppIPC":false,"fullM3Complete":false}));
}).unwrap().join().unwrap();}
