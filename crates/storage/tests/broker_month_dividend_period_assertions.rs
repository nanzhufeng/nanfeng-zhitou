//! Same original paid receipt across immutable Raw versions and frozen periods.
use super::*;
use nanfeng_storage::{broker_dividend_receipts as bridge,portfolio_returns::scoped as returns};
use serde_json::{Value,json};
pub(super) fn run(ledger:&mut Ledger<TestKeys>,original:&bridge::Receipt,request:broker_months::Request,account:&str,old:&returns::Frozen,now:i64)->Value{
 let d=|v:&str|v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
 let old_value=serde_json::to_value(old).unwrap();let old_contribution=serde_json::to_value(ledger.portfolio_return_contribution(&old.id).unwrap()).unwrap();
 let view=ledger.dividend_receipt_view(account,old.report.draft.query.summary.at_ms,now+100).unwrap();
 let canonical=view.choices.iter().find_map(|c|c.paid_receipt.as_ref()).unwrap();assert_eq!(canonical.receipt,original.association);let original_paid_token=canonical.token.clone();
 refuse_changed_raw_scope(ledger,original,&request,account,&original_paid_token,now);
 let mut first=None;let mut full=None;let mut narrow=None;
 for (i,(amount,date,cash)) in [("-3.25","20260911;120000","804.5"),("-5.5","20260920;120000","799"),("-0.01","20260921;120000","799")].into_iter().enumerate(){
  let at=now+300+i as i64*100;
  let raw=format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_DIV" currency="USD"/><ChangeInNAV accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="799"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_DIV" transactionID="ISOLATED_PARTIAL_{i}" type="Dividends" currency="USD" amount="{amount}" dateTime="{date}" conid="100700" symbol="SYN_DIV" description="ISOLATED SYNTHETIC explicitly reviewed partial correction"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#);
  let mut request=request.clone();request.id=format!("{:032x}",4100+i);request.requested_ms=at;
  ledger.broker_month_prepare(request.clone()).unwrap();ledger.broker_month_start_send(&request.id).unwrap();ledger.broker_month_save_reference(&request.id,"123456780").unwrap();
  let meta=ledger.broker_month_archive(&request.id,raw.as_bytes(),at+1).unwrap();let parsed=ledger.broker_month_rebuild_parsed(&meta.id).unwrap();
  let mut draft=original.draft.clone();draft.raw_id=meta.id;draft.stable_id=parsed.source.dividends[0].stable_id.clone();draft.cash_root=original.association.cash_root.clone();draft.net=d(amount);draft.cash_mode=Some(bridge::CashMode::CorrectionOfPaidReceipt{receipt_token:original_paid_token.clone()});
  let before=ledger.read(account,at+2).unwrap();
  if i==0{
   let other=ledger.preview_mapped(Input::Account{label:"ISOLATED other existing USD account".into(),opening:d("0"),opening_ms:old.report.draft.query.from_ms-1,evidence:"Synthetic wrong-account refusal fixture".into()},at+2,Some("USD".into()),None).unwrap();let other=ledger.confirm(&other.token,at+3).unwrap().result.account.id;
   let mut missing=draft.clone();missing.cash_mode=Some(bridge::CashMode::CorrectionOfPaidReceipt{receipt_token:"a".repeat(64)});assert_eq!(ledger.prepare_broker_dividend(missing,at+4).unwrap_err(),"BROKER_DIVIDEND_CORRECTION_ORIGINAL_PAID_RECEIPT_MISSING");
   let mut wrong=draft.clone();wrong.cash_root="f".repeat(32);assert_eq!(ledger.prepare_broker_dividend(wrong,at+5).unwrap_err(),"BROKER_DIVIDEND_CORRECTION_ORIGINAL_SCOPE_MISMATCH");
   let mut wrong=draft.clone();wrong.gross=d("11");assert_eq!(ledger.prepare_broker_dividend(wrong,at+6).unwrap_err(),"BROKER_DIVIDEND_CORRECTION_ORIGINAL_PAYMENT_CHANGED");
   let mut wrong=draft.clone();wrong.mapping.account=other;assert!(ledger.prepare_broker_dividend(wrong,at+7).is_err());
   assert_eq!(ledger.read(account,at+8).unwrap().cash_events,before.cash_events);
  }
  if i==2{
   assert_eq!(ledger.prepare_broker_dividend(draft,at+3).unwrap_err(),"BROKER_DIVIDEND_CORRECTION_EXCEEDS_ORIGINAL_PAID_NET","writer ceiling uses all history even when a narrow Frozen selects only -5.5");
   assert_eq!(ledger.read(account,at+4).unwrap().cash_events,before.cash_events);break;
  }
  let p=ledger.prepare_broker_dividend(draft.clone(),at+10).unwrap();let receipt=ledger.finish_broker_dividend(&p.token,true,at+11).unwrap().unwrap();assert_eq!(receipt.association,original.association);
  assert_eq!(ledger.finish_broker_dividend(&p.token,true,at+12).unwrap(),Some(receipt.clone()));assert!(ledger.prepare_broker_dividend(draft,at+13).is_err());
  let after=ledger.read(account,at+14).unwrap();assert_eq!(after.view.cash,d(cash));assert_eq!(after.cash_events.len(),before.cash_events.len()+1);assert_eq!(&after.cash_events[..before.cash_events.len()],before.cash_events.as_slice());assert_eq!(after.trades,before.trades);
  let mut query=old.report.draft.query.clone();query.summary.known_ms=at+15;
  let wide=freeze(ledger,old,query.clone(),at+16);
  let declared=ledger.portfolio_return_declared_dividend_cash(&wide.id).unwrap();let contribution=ledger.portfolio_return_contribution(&wide.id).unwrap();
  assert_eq!(declared.total,Some(d(if i==0{"5.5"}else{"0"})));assert_eq!(declared.paid_dividend_corrections.len(),i+1);
  assert_eq!(wide.report.result.money_pnl,Some(d(if i==0{"4.5"}else{"-1"})));assert_eq!(contribution.security_attribution.as_ref().unwrap().dividend,declared.total);
  for proof in &declared.paid_dividend_corrections{assert_eq!(proof.original_paid_token,original_paid_token);assert_eq!(proof.original_net,d("8.75"));assert_eq!(proof.negative_total_scope,"selected_frozen_period");assert_eq!(proof.cumulative_negative_native_amount,d(if i==0{"-3.25"}else{"-8.75"}));assert_eq!(proof.paid_receipt,serde_json::to_value(&original.association).unwrap());}
  if i==0{first=Some(json!({"frozen":wide,"declared":declared,"contribution":contribution}));}
  else{
   full=Some(json!({"frozen":wide,"declared":declared,"contribution":contribution}));
   query.from_ms=nanfeng_core::broker_cash_time::utc_ms("20260912;000000",0).unwrap();let selected=freeze(ledger,old,query,at+19);
   let declared=ledger.portfolio_return_declared_dividend_cash(&selected.id).unwrap();let contribution=ledger.portfolio_return_contribution(&selected.id).unwrap();
   assert_eq!(declared.total,Some(d("-5.5")));assert_eq!(declared.items.len(),1);assert_eq!(declared.paid_dividend_corrections.len(),1);assert_eq!(declared.paid_dividend_corrections[0].cumulative_negative_native_amount,d("-5.5"));assert_eq!(declared.paid_dividend_corrections[0].original_paid_token,original_paid_token);assert_eq!(declared.paid_dividend_corrections[0].paid_receipt,serde_json::to_value(&original.association).unwrap());
   // No historical opening quote was supplied for Sep 12. Declaration is
   // independently known; portfolio attribution must remain unavailable.
   assert!(selected.report.result.money_pnl.is_none());assert_eq!(serde_json::to_value(&contribution).unwrap()["status"],"not_available");
   narrow=Some(json!({"frozen":selected,"declared":declared,"contribution":contribution}));
  }
 }
 let wire=json!({"producer":"storage-ledger-sdk","old":{"frozen":old_value,"contribution":old_contribution},"first":first.unwrap(),"full":full.unwrap(),"narrow":narrow.unwrap(),"writer_all_history_excess_refused":true});
 verify(ledger,&wire);wire
}
fn freeze(ledger:&mut Ledger<TestKeys>,old:&returns::Frozen,query:returns::Query,now:i64)->returns::Frozen{
 let sources=ledger.portfolio_return_sources(&query).unwrap();let mut draft=old.report.draft.clone();draft.query=query;draft.choices=sources.flows.iter().map(|flow|returns::Choice{id:flow.id.clone(),kind:returns::Kind::Within{category:returns::IncomeExpense::Dividend,source_ref:flow.proof.clone().unwrap(),not_transfer_confirmed:true},reason:"Human reviewed exact paid receipt partial correction source in this period".into()}).collect();
 let p=ledger.prepare_portfolio_return(draft,now).unwrap();ledger.finish_portfolio_return(&p,true,now+1).unwrap().unwrap()
}
pub(super) fn verify(ledger:&mut Ledger<TestKeys>,wire:&Value){
 for name in ["old","first","full","narrow"]{
  let row=&wire[name];let id=row["frozen"]["id"].as_str().unwrap();assert_eq!(serde_json::to_value(ledger.portfolio_return_by_id(id).unwrap()).unwrap(),row["frozen"]);assert_eq!(serde_json::to_value(ledger.portfolio_return_contribution(id).unwrap()).unwrap(),row["contribution"]);
  if name!="old"{assert_eq!(serde_json::to_value(ledger.portfolio_return_declared_dividend_cash(id).unwrap()).unwrap(),row["declared"]);}
 }
}
fn refuse_changed_raw_scope(ledger:&mut Ledger<TestKeys>,original:&bridge::Receipt,request:&broker_months::Request,account:&str,paid_token:&str,now:i64){
 let before=ledger.read(account,now+100).unwrap();
 for (i,(conid,currency,expected)) in [("100701","USD","BROKER_DIVIDEND_CORRECTION_ORIGINAL_SOURCE_MISMATCH"),("100700","EUR","BROKER_DIVIDEND_CORRECTION_SOURCE_SCOPE_INVALID")].into_iter().enumerate(){
  let at=now+120+i as i64*30;
  let raw=format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_DIV" currency="USD"/><ChangeInNAV accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="799"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_DIV" transactionID="ISOLATED_SCOPE_REFUSAL_{i}" type="Dividends" currency="{currency}" amount="-1" dateTime="20260911;120000" conid="{conid}" symbol="SYN_DIV" description="ISOLATED SYNTHETIC wrong source scope refusal"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#);
  let mut request=request.clone();request.id=format!("{:032x}",5200+i);request.requested_ms=at;ledger.broker_month_prepare(request.clone()).unwrap();ledger.broker_month_start_send(&request.id).unwrap();ledger.broker_month_save_reference(&request.id,"123456780").unwrap();let meta=ledger.broker_month_archive(&request.id,raw.as_bytes(),at+1).unwrap();let parsed=ledger.broker_month_rebuild_parsed(&meta.id).unwrap();
  let mut draft=original.draft.clone();draft.raw_id=meta.id;draft.stable_id=parsed.source.dividends[0].stable_id.clone();draft.cash_root=original.association.cash_root.clone();draft.net="-1".parse().unwrap();draft.cash_mode=Some(bridge::CashMode::CorrectionOfPaidReceipt{receipt_token:paid_token.into()});
  assert_eq!(ledger.prepare_broker_dividend(draft,at+2).unwrap_err(),expected);assert_eq!(ledger.read(account,at+3).unwrap().cash_events,before.cash_events);
 }
}
