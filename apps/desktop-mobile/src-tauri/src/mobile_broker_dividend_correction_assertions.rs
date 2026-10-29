//! Actual mobile Runtime Finance seam; synthetic Raw remains in an isolated vault.
use super::*;
use crate::ledger::{Request as F,Response as Finance};
use nanfeng_storage::{broker_dividend_receipts as bridge,portfolio_returns::scoped as returns,financial_summary as summary};
#[path="mobile_broker_dividend_mixed_period_assertions.rs"]mod mixed_period;
fn send(r:&mut Runtime<Keys>,a:&str,o:F,s:&mut Service)->Finance{
 let action=match &o{F::PortfolioReturnDeclaredDividendCash{..}=>"portfolio_return_declared_dividend_cash",F::PortfolioReturnById{..}=>"portfolio_return_by_id",_=>"other_original_finance_action"};
 let v=r.dispatch(Request::Finance{key:profile().key(),access_id:a.into(),operation:Box::new(o)},s).unwrap();
 assert!(v.error.is_none(),"Native correction operation {action} rejected: {:?}",v.error);*v.finance.unwrap()
}
fn frozen(r:&mut Runtime<Keys>,a:&str,s:&mut Service,query:returns::Query)->Box<returns::Frozen>{
 let sources=send(r,a,F::PortfolioReturnSources{query:query.clone()},s).portfolio_return_sources.unwrap();
 let draft=returns::Draft{query,choices:sources.flows.iter().map(|flow|returns::Choice{id:flow.id.clone(),kind:returns::Kind::Within{category:sources.income_classifications.get(&flow.id).cloned().unwrap_or(returns::IncomeExpense::Dividend),source_ref:flow.proof.clone().unwrap(),not_transfer_confirmed:true},reason:"Human selected original exact paid dividend cash, paid-receipt correction or independently classified PIL".into()}).collect(),points:vec![],reviewed:true,approximate_requested:false,reason:"Isolated Native source-bound paid correction".into()};
 let p=send(r,a,F::PortfolioReturnPrepare{draft:Box::new(draft)},s).portfolio_return_preview.unwrap();
 let coverage=if std::env::args().any(|v|v=="--dividend-paid-general-period"){
  let q=&p.report.draft.query;let sources=&p.report.sources;
  let mut refs=std::collections::BTreeSet::from([sources.opening.fingerprint.clone(),sources.closing.fingerprint.clone()]);
  for side in [&sources.opening,&sources.closing]{for row in &side.fund_portfolio.as_ref().unwrap().rows{refs.extend(row.sources.clone());}}
  let refs=refs.into_iter().collect();
  Some(nanfeng_core::mixed_fund_factors::Coverage{owner:p.owner.clone(),scope_id:sources.closing.fund_portfolio.as_ref().unwrap().scope.id.clone(),source_fingerprint:sources.fingerprint.clone(),from_ms:q.from_ms,to_ms:q.summary.at_ms,known_ms:q.summary.known_ms,declared_ms:chrono::Utc::now().timestamp_millis(),complete_period_declared:true,source_refs:refs,evidence:"Human declared complete isolated synthetic original account period; no real broker or provider coverage claim".into()})
 }else{None};
 send(r,a,F::PortfolioReturnFinish{token:p.id,publish:true,confirmed:true,period_coverage:coverage},s).portfolio_return_frozen.unwrap()
}
pub(super) fn run(r:&mut Runtime<Keys>,a:&mut String,s:&mut Service,paid:&bridge::Receipt,request:months::Request,account:String,from:i64,through:i64,base:std::path::PathBuf,keys:Arc<Keys>)->Option<Readback>{
 use nanfeng_core::market_intake::{SourceContract,DataKind,Permission,Coverage,QuoteActionBasis};
 let d=|v:&str|v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
 // Market ingestion is not an Android Finance action. Only explicit synthetic
 // quote/session fixtures are archived via Storage; dividends use Runtime.
 let location=send(r,a,F::Accounts,s).location;send(r,a,F::Close,s);
 let mut vault=nanfeng_storage::managed::ManagedVault::open(std::path::Path::new(&location),keys.clone()).unwrap();
 let security=paid.draft.mapping.security.as_ref().unwrap();let quote_ms=through-1000;let now=chrono::Utc::now().timestamp_millis();
 let contract=SourceContract{name:"ISOLATED SYNTHETIC unchanged post-dividend quote".into(),version:"1".into(),kind:DataKind::Quote,permission:Permission::LocalUseDeclared,allows_cache:true,allows_display:true,coverage:Coverage::Partial,from_ms:from,to_ms:through,delay_ms:Some(0)};
 let mut input=nanfeng_core::market_intake::InputRequest{id:"6".repeat(32),owner:profile().user_id,catalog:security.catalog.clone(),instrument:security.instrument.clone(),listing:security.listing.clone(),listing_revision:security.revision,currency:security.currency.clone(),timezone:security.timezone.clone(),utc_offset_minutes:0,market_date:"2026-09-30".into(),received_ms:now,source:contract};
 let raw=serde_json::to_vec(&json!({"kind":"quote","effective_ms":quote_ms,"price":"100","status":"derived_estimate","interval":"tick"})).unwrap();
 nanfeng_storage::market_intake::archive_input(vault.database(),&input,&raw).unwrap();
 input.id="7".repeat(32);input.source.kind=DataKind::Session;input.source.coverage=Coverage::Complete;
 let raw=serde_json::to_vec(&json!({"kind":"session","effective_ms":quote_ms,"status":"trading"})).unwrap();
 nanfeng_storage::market_intake::archive_input(vault.database(),&input,&raw).unwrap();drop(vault);
 *a=r.dispatch(Request::Offline{key:profile().key()},s).unwrap().access_id;
 let p=send(r,a,F::SummaryScopePrepare{draft:nanfeng_storage::fund_portfolio::Draft{label:"Isolated Native original paid correction scope".into(),cash_accounts:vec![account.clone()],groups:vec![],reason:"Human selected original account only".into()}},s).summary_scope_preview.unwrap();
 let scope=send(r,a,F::SummaryScopeFinish{token:p.id,publish:true,confirmed:true},s).summary_scope.unwrap();
 let mut query=returns::Query{summary:summary::Query{currency:"USD".into(),at_ms:through,known_ms:chrono::Utc::now().timestamp_millis(),market_offset:0,market_max_age:86400000,fx_max_age:86400000,valuation_policy:summary::ValuationPolicy::FundAssetsV3,fund_scope:Some(summary::FundScopeQuery{id:scope.id,nav_max_age_ms:86400000})},from_ms:from+1};
 let quotes=send(r,a,F::PortfolioReturnSources{query:query.clone()},s).portfolio_return_sources.unwrap();let market=quotes.closing.rows[0].markets[0].clone();
 let location=send(r,a,F::Accounts,s).location;send(r,a,F::Close,s);
 let mut vault=nanfeng_storage::managed::ManagedVault::open(std::path::Path::new(&location),keys.clone()).unwrap();
 nanfeng_storage::market_intake::confirm_snapshot(vault.database(),&nanfeng_core::market_intake::ConfirmMarket{id:"9".repeat(32),query:market.query,expected_fingerprint:market.input_fingerprint,confirmed_by:profile().user_id,confirmed_ms:chrono::Utc::now().timestamp_millis(),quote_action_basis:QuoteActionBasis::PostCorporateActions,reason:"Human reviewed explicit synthetic unadjusted endpoint quote".into()},&nanfeng_core::market_intake::MarketActor::Human{user_id:profile().user_id}).unwrap();drop(vault);
 *a=r.dispatch(Request::Offline{key:profile().key()},s).unwrap().access_id;query.summary.known_ms=chrono::Utc::now().timestamp_millis();
 if std::env::args().any(|v|v=="--dividend-paid-mixed-period"||v=="--dividend-paid-general-period") {return Some(mixed_period::run(r,a,s,paid,request,account,query));}
 let old=frozen(r,a,s,query.clone());let old_contribution=send(r,a,F::PortfolioReturnContribution{id:old.id.clone()},s).portfolio_return_contribution.unwrap();
 assert_eq!(old.report.result.money_pnl,Some(d("7.75")));assert_eq!(old_contribution.security_attribution.as_ref().unwrap().dividend,Some(d("8.75")));
 let source=r.broker_month_view(&profile().key(),a).unwrap().source;
 let mut request=request;request.id="4".repeat(32);request.requested_ms=chrono::Utc::now().timestamp_millis();
 let lease=r.broker_month_begin_bound(&profile().key(),a,request,&source,true).unwrap();r.broker_month_callback(&lease,Operation::Start).unwrap();r.broker_month_callback(&lease,Operation::Reference("123456780")).unwrap();
 let raw=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_DIV" currency="USD"/><ChangeInNAV accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="799"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_DIV" transactionID="DIV_CORRECTION_1" type="Dividends" currency="USD" amount="-8.75" dateTime="20260911;120000" conid="100700" symbol="SYN_DIV" description="ISOLATED SYNTHETIC explicit original paid correction"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
 r.broker_month_callback(&lease,Operation::Archive(raw)).unwrap();
 let raw_id=r.broker_month_view(&profile().key(),a).unwrap().raw[0].id.clone();
 let parsed=send(r,a,F::BrokerMonthParsedRebuild{raw_id:raw_id.clone(),source:source.clone(),confirmed:true},s).broker_month_parsed.unwrap();
 let view=send(r,a,F::DividendReceiptView{account:account.clone(),business_ms:through},s).dividend_receipt_view.unwrap();
 let canonical=view.choices.iter().find_map(|c|c.paid_receipt.as_ref()).unwrap();assert_eq!(canonical.receipt,paid.association);
 let mut draft=paid.draft.clone();draft.raw_id=raw_id;draft.stable_id=parsed.source.dividends[0].stable_id.clone();draft.cash_root=paid.association.cash_root.clone();draft.net=d("-8.75");draft.cash_mode=Some(bridge::CashMode::CorrectionOfPaidReceipt{receipt_token:canonical.token.clone()});
 let before=send(r,a,F::Read{account:account.clone()},s).snapshot.unwrap();
 let p=send(r,a,F::BrokerDividendPrepare{source:source.clone(),draft:Box::new(draft.clone())},s).broker_dividend_preview.unwrap();
 send(r,a,F::BrokerDividendCancel{source:source.clone(),token:p.token.clone()},s);assert!(send(r,a,F::BrokerDividendReceipt{source:source.clone(),token:p.token},s).broker_dividend_receipt.is_none());
 assert_eq!(send(r,a,F::Read{account:account.clone()},s).snapshot.unwrap().cash_events,before.cash_events);
 let p=send(r,a,F::BrokerDividendPrepare{source:source.clone(),draft:Box::new(draft)},s).broker_dividend_preview.unwrap();let token=p.token.clone();assert_eq!(p.association.receipt,paid.association);
 if std::env::args().any(|v|v=="--dividend-paid-correction-ttl"){
  let observed=chrono::Utc::now().timestamp_millis();let start=std::time::Instant::now();let wait=p.expires_ms.checked_sub(observed).unwrap().max(0) as u64+100;
  std::thread::sleep(std::time::Duration::from_millis(wait));let confirmed_after=chrono::Utc::now().timestamp_millis();assert!(confirmed_after>p.expires_ms);
  let denied=r.dispatch(Request::Finance{key:profile().key(),access_id:a.clone(),operation:Box::new(F::BrokerDividendConfirm{source:source.clone(),token:token.clone(),confirmed:true})},s).unwrap();assert_eq!(denied.error.as_deref(),Some("BROKER_DIVIDEND_CORRECTION_PREVIEW_STALE"));assert!(denied.finance.is_none());
  *a=r.dispatch(Request::Offline{key:profile().key()},s).unwrap().access_id;let fresh=r.broker_month_view(&profile().key(),a).unwrap().source;
  assert!(send(r,a,F::BrokerDividendReceipt{source:fresh,token:token.clone()},s).broker_dividend_receipt.is_none());
  let after=send(r,a,F::Read{account:account.clone()},s).snapshot.unwrap();assert_eq!(after.cash_events,before.cash_events);assert_eq!(after.trades,before.trades);
  let path=std::path::PathBuf::from(std::env::var("NANFENG_M3_NATIVE_DIVIDEND_WIRE").unwrap());assert!(path.parent().unwrap().ends_with(".runtime/android-identity-qa/service"));assert!(!path.exists());std::fs::write(path,serde_json::to_vec(&json!({"producer":"mobile-runtime","valuation_fixture_producer":"storage-ledger-sdk","observed_ms":observed,"server_expires_ms":p.expires_ms,"confirmation_ms":confirmed_after,"elapsed_ms":start.elapsed().as_millis(),"error":denied.error,"original_preview":p,"cash_unchanged":true,"receipt_absent":true})).unwrap()).unwrap();return None;
 }
 // Lose the whole confirmation response, then read the same source/token.
 drop(send(r,a,F::BrokerDividendConfirm{source:source.clone(),token:token.clone(),confirmed:true},s));
 let correction=send(r,a,F::BrokerDividendReceipt{source:source.clone(),token:token.clone()},s).broker_dividend_receipt.unwrap();assert_eq!(correction.association,paid.association);
 assert_eq!(serde_json::to_value(send(r,a,F::BrokerDividendConfirm{source:source.clone(),token:token.clone(),confirmed:true},s).broker_dividend_receipt.unwrap()).unwrap(),serde_json::to_value(&correction).unwrap());
 let after=send(r,a,F::Read{account:account.clone()},s).snapshot.unwrap();assert_eq!(after.cash_events.len(),2);assert_eq!(&after.cash_events[..1],before.cash_events.as_slice());assert_eq!(after.trades,before.trades);assert_eq!(after.view.cash,d("799"));
 // A later Raw in the same authorized scope must not prevent archived paid readback.
 assert_eq!(serde_json::to_value(send(r,a,F::BrokerDividendReceipt{source:source.clone(),token:paid.token.clone()},s).broker_dividend_receipt.unwrap()).unwrap(),serde_json::to_value(paid).unwrap());
 query.summary.known_ms=chrono::Utc::now().timestamp_millis();let current=frozen(r,a,s,query);
 let declared=send(r,a,F::PortfolioReturnDeclaredDividendCash{id:current.id.clone()},s).portfolio_return_declared_dividend_cash.unwrap();
 let contribution=send(r,a,F::PortfolioReturnContribution{id:current.id.clone()},s).portfolio_return_contribution.unwrap();
 assert_eq!(current.report.result.money_pnl,Some(d("-1")));assert_eq!(declared.total,Some(d("0")));assert_eq!(declared.items.len(),2);assert_eq!(declared.paid_dividend_corrections.len(),1);
 let attribution=contribution.security_attribution.as_ref().unwrap();assert!(attribution.issue.is_none());assert_eq!(attribution.version,"frozen-security-cash-additive-v3-paid-dividend-correction");assert_eq!(attribution.dividend,Some(d("0")));assert_eq!(attribution.total,Some(d("-1")));
 assert_eq!(serde_json::to_value(&attribution.paid_dividend_corrections).unwrap(),serde_json::to_value(&declared.paid_dividend_corrections).unwrap());
 assert_eq!(serde_json::to_value(&declared.paid_dividend_corrections[0].paid_receipt).unwrap(),serde_json::to_value(&paid.association).unwrap());
 assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnById{id:old.id.clone()},s).portfolio_return_frozen.unwrap()).unwrap(),serde_json::to_value(&old).unwrap());
 assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnContribution{id:old.id.clone()},s).portfolio_return_contribution.unwrap()).unwrap(),serde_json::to_value(&old_contribution).unwrap());
 Some(Readback{source,token,correction:serde_json::to_value(correction).unwrap(),wire:json!({"producer":"mobile-runtime","valuation_fixture_producer":"storage-ledger-sdk","frozen":current,"declared":declared,"contribution":contribution})})
}
pub(super) struct Readback{source:String,token:String,correction:Value,wire:Value}
pub(super) fn cold(r:&mut Runtime<Keys>,a:&mut String,s:&mut Service,data:Readback)->Readback{
 let stale=r.dispatch(Request::Finance{key:profile().key(),access_id:a.clone(),operation:Box::new(F::BrokerDividendReceipt{source:data.source.clone(),token:data.token.clone()})},s).unwrap();assert_eq!(stale.error.as_deref(),Some("BROKER_MONTH_SOURCE_MISMATCH"));assert!(stale.finance.is_none());
 *a=r.dispatch(Request::Offline{key:profile().key()},s).unwrap().access_id;let fresh=r.broker_month_view(&profile().key(),a).unwrap().source;
 assert_eq!(serde_json::to_value(send(r,a,F::BrokerDividendReceipt{source:fresh,token:data.token.clone()},s).broker_dividend_receipt.unwrap()).unwrap(),data.correction);
 let id=data.wire["frozen"]["id"].as_str().unwrap().to_string();
 assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnDeclaredDividendCash{id:id.clone()},s).portfolio_return_declared_dividend_cash.unwrap()).unwrap(),data.wire["declared"]);
 assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnContribution{id},s).portfolio_return_contribution.unwrap()).unwrap(),data.wire["contribution"]);mixed_period::verify(r,a,s,&data.wire);data
}
pub(super) fn finish(r:&mut Runtime<Keys>,a:&mut String,s:&mut Service,mut data:Readback){
 let known:Box<returns::Frozen>=serde_json::from_value(data.wire["frozen"].clone()).unwrap();
 let report:Box<nanfeng_core::contribution_attribution::ContributionReport>=serde_json::from_value(data.wire["contribution"].clone()).unwrap();
 let attribution=if data.wire["general_paid_period"]==true{report.general_mixed_factors.as_ref().unwrap().accounts.as_ref().unwrap()}else{report.security_attribution.as_ref().unwrap()};
 let semantic=attribution.paid_dividend_corrections.iter().map(|p|nanfeng_core::contribution_attribution::PaidDividendCorrectionProof{cash_event_id:p.cash_event_id.clone(),source_ref:p.source_ref.clone(),original_paid_receipt:p.original_paid_token.clone(),account:p.account.clone(),currency:p.currency.clone(),original_net:p.original_net}).collect::<Vec<_>>();
 let unavailable=nanfeng_core::security_attribution::calculate_with_paid_dividend_corrections(report.security_pnl.as_ref().unwrap(),&known.report.draft.query.summary.currency,report.account_fx_split.as_ref().unwrap(),attribution.cash.clone(),attribution.trades.clone(),known.report.draft.query.summary.known_ms,report.total_money_contribution.unwrap(),Some("attribution_quote_missing"),&semantic);
 assert!(unavailable.issue.is_some()&&unavailable.total.is_none()&&unavailable.dividend.is_none()&&unavailable.paid_dividend_corrections.is_empty());assert_eq!(unavailable.version,"frozen-security-cash-additive-v3-paid-dividend-correction");
 data.wire["core_unknown_producer"]=json!("nanfeng_core::security_attribution::calculate_with_paid_dividend_corrections");data.wire["core_unknown_attribution"]=serde_json::to_value(unavailable).unwrap();
 let declared_known:Box<nanfeng_core::contribution_attribution::DeclaredDividendReport>=serde_json::from_value(data.wire["declared"].clone()).unwrap();
 let unavailable=nanfeng_core::contribution_attribution::declared_dividend_cash_with_paid_corrections(&known.id,known.report.draft.query.from_ms,known.report.draft.query.summary.at_ms,&known.report.draft.query.summary.currency,declared_known.items.clone(),Some("declared_dividend_fx_missing"),&semantic);
 assert!(unavailable.total.is_none()&&unavailable.items.is_empty()&&unavailable.paid_dividend_corrections.is_empty());assert_eq!(unavailable.version,"frozen-declared-paid-dividend-correction-v2");
 data.wire["core_unknown_declared_producer"]=json!("nanfeng_core::contribution_attribution::declared_dividend_cash_with_paid_corrections");data.wire["core_unknown_declared"]=serde_json::to_value(unavailable).unwrap();
 // No EUR FX source was supplied. Actual Runtime freezes Unknown, never zero.
 let mut query=known.report.draft.query.clone();query.summary.currency="EUR".into();query.summary.known_ms=chrono::Utc::now().timestamp_millis();
 let unknown=frozen(r,a,s,query);assert!(unknown.report.result.money_pnl.is_none()&&!unknown.report.result.issues.is_empty());
 let declared=send(r,a,F::PortfolioReturnDeclaredDividendCash{id:unknown.id.clone()},s).portfolio_return_declared_dividend_cash.unwrap();let contribution=send(r,a,F::PortfolioReturnContribution{id:unknown.id.clone()},s).portfolio_return_contribution.unwrap();
 assert!(declared.total.is_none()&&declared.items.is_empty()&&declared.paid_dividend_corrections.is_empty());assert_eq!(serde_json::to_value(&declared).unwrap()["status"],"unknown");assert_eq!(serde_json::to_value(&contribution).unwrap()["status"],"not_available");
 data.wire["unknown_native"]=json!({"frozen":unknown,"declared":declared,"contribution":contribution});
 // The newly enabled actions are reads behind the existing identity lease.
 for (key,access) in [("f".repeat(64),a.clone()),(profile().key(),"invalid-access".into())]{
  let denied=r.dispatch(Request::Finance{key,access_id:access,operation:Box::new(F::PortfolioReturnDeclaredDividendCash{id:known.id.clone()})},s).unwrap();assert!(denied.error.is_some()&&denied.finance.is_none());
  *a=r.dispatch(Request::Offline{key:profile().key()},s).unwrap().access_id;
 }
 let package=send(r,a,F::Backup,s).backup.unwrap();let code=send(r,a,F::RevealRecovery{backup_id:package.id},s).recovery_code.unwrap();
 let p=send(r,a,F::RecoveryPrepare{raw:std::fs::read(package.package_path).unwrap(),recovery_code:code},s).recovery_preview.unwrap();assert!(send(r,a,F::RecoveryConfirm{token:p.token},s).readonly);
 assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnById{id:known.id.clone()},s).portfolio_return_frozen.unwrap()).unwrap(),data.wire["frozen"]);
 assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnDeclaredDividendCash{id:known.id.clone()},s).portfolio_return_declared_dividend_cash.unwrap()).unwrap(),data.wire["declared"]);
 assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnContribution{id:known.id.clone()},s).portfolio_return_contribution.unwrap()).unwrap(),data.wire["contribution"]);
 mixed_period::verify(r,a,s,&data.wire);
 let denied=r.dispatch(Request::Finance{key:profile().key(),access_id:a.clone(),operation:Box::new(F::BrokerDividendConfirm{source:data.source.clone(),token:data.token.clone(),confirmed:true})},s).unwrap();assert!(denied.error.is_some()&&denied.finance.is_none());
 *a=r.dispatch(Request::Offline{key:profile().key()},s).unwrap().access_id;assert!(!send(r,a,F::RecoveryOpen{workspace:None},s).readonly);
 data.wire["readonly_backup_restored_proof_preserved"]=json!(true);data.wire["wrong_key_and_access_refused"]=json!(true);
 let path=std::path::PathBuf::from(std::env::var("NANFENG_M3_NATIVE_DIVIDEND_WIRE").unwrap());assert!(path.parent().unwrap().ends_with(".runtime/android-identity-qa/service"));assert!(!path.exists());std::fs::write(path,serde_json::to_vec(&data.wire).unwrap()).unwrap();
}
