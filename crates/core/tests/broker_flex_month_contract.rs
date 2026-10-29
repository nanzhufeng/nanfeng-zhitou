use nanfeng_core::broker_flex_month::{inspect,month_dates,Error};
// Entirely synthetic, isolated protocol source. No real account, Token or provider I/O.
const RAW:&[u8]=br#"<FlexQueryResponse queryName="SYNTHETIC M3 ONLY" type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_M3" fromDate="20260901" toDate="20260930"><AccountInformation/><ChangeInNAV/><CashReport/><Trades><Trade tradeID="SYN_M3_T1"/></Trades><OpenPositions/><CashTransactions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
#[test]
fn manual_month_inspects_original_account_full_period_and_hash_without_writing(){
 let actual=inspect(RAW,"2026-09","U_SYN_M3").expect("valid synthetic monthly original must be inspectable");
 assert_eq!(actual.account,"U_SYN_M3");assert_eq!(actual.from_date,"20260901");assert_eq!(actual.to_date,"20260930");assert_eq!(actual.trade_count,1);
 assert_eq!(actual.sha256,"cdddc4e6ca77ab7c87dded7c093cf98568920c953cf5aebeaeb5f355df8d550e");assert_eq!(RAW[0],b'<');
 assert_eq!(inspect(RAW,"2026-08","U_SYN_M3"),Err(Error::WrongMonth));
 assert_eq!(inspect(RAW,"2026-09","U_DIFFERENT_SYN"),Err(Error::WrongAccount));
 assert_eq!(inspect(b"","2026-09","U_SYN_M3"),Err(Error::Empty));
}
#[test]
fn complete_calendar_months_are_explicit_not_template_last_month(){
 assert_eq!(month_dates("2024-02"),Ok(("20240201".into(),"20240229".into())));
 assert_eq!(month_dates("2100-02"),Ok(("21000201".into(),"21000228".into())));
 assert_eq!(month_dates("2000-02"),Ok(("20000201".into(),"20000229".into())));
 assert_eq!(month_dates("2026-12"),Ok(("20261201".into(),"20261231".into())));
 for bad in ["","2026-00","2026-13","2026-9","20é-09","2026-09x"]{assert_eq!(month_dates(bad),Err(Error::InvalidMonth));}
}
#[test]
fn failed_partial_ambiguous_or_hostile_sources_cannot_be_month_envelopes(){
 let text=std::str::from_utf8(RAW).unwrap();
 let cases=[
  text.replace("count=\"1\"","count=\"2\""),
  text.replace("<FlexStatements count=\"1\">","<FlexStatements count=\"1\"/><FlexStatements count=\"1\">"),
  text.replace("fromDate=\"20260901\"","fromDate=\"20260902\""),
  text.replace("<CashReport/>",""),
  text.replace("<CashReport/>","<CashReport/><CashReport/>"),
  text.replace("<Trade tradeID=\"SYN_M3_T1\"/>","<Trade/><Trade/>"),
  text.replace("<Trade tradeID=\"SYN_M3_T1\"/>","<Trade tradeID=\"SYN_M3_T1\"/><Trade tradeID=\"SYN_M3_T1\"/>"),
  text.replace("<AccountInformation/>","<AccountInformation><FlexStatement accountId=\"OTHER\"/></AccountInformation>"),
  format!("{text}{text}"),
  format!("<!DOCTYPE x [<!ENTITY x SYSTEM 'file:///private'>]>{text}"),
  "<FlexStatementResponse><Status>Fail</Status><ErrorCode>1012</ErrorCode></FlexStatementResponse>".into(),
  text[..text.len()-20].to_owned(),
 ];
 for raw in cases {assert!(inspect(raw.as_bytes(),"2026-09","U_SYN_M3").is_err());}
 assert_eq!(inspect(&vec![b' ';2*1024*1024+1],"2026-09","U_SYN_M3"),Err(Error::TooLarge));
 assert_eq!(inspect(RAW,"2026-09","U_SYN_M3\n"),Err(Error::InvalidAccount));
}
#[test]
fn zero_trade_month_remains_a_source_envelope_not_fake_ledger_or_connection(){
 let text=std::str::from_utf8(RAW).unwrap().replace("<Trade tradeID=\"SYN_M3_T1\"/>","");
 let before=text.as_bytes().to_vec();let result=inspect(&before,"2026-09","U_SYN_M3").unwrap();
 assert_eq!(result.trade_count,0);assert_eq!(before,text.as_bytes());
 assert_ne!(result.sha256,"cdddc4e6ca77ab7c87dded7c093cf98568920c953cf5aebeaeb5f355df8d550e");
}
