//! Typed monthly source evidence. No currency conversion or ledger confirmation.
use crate::{broker_flex_normalize::{SourceTrade,SourceMoney},broker_flex_positions::Position,broker_flex_cash::CashRecord,decimal::DecimalValue};
use serde::{Serialize,Deserialize};
use std::collections::BTreeMap;
pub const VERSION:&str="ibkr-flex-standard-source-v5-cash-report-date";
// NAV-only arithmetic coverage. This does not certify the full Flex statement.
pub const NAV_COMPONENT_FIELDS:[&str;27]=["markToMarket","realized","changeInUnrealized","depositsWithdrawals","internalCashTransfers","assetTransfers","dividends","withholdingTax","withholding871m","changeInDividendAccruals","interest","changeInInterestAccruals","advisorFees","clientFees","otherFees","feesReceivable","commissions","commissionsReceivable","forexCommissions","transactionTax","taxReceivables","salesTax","softDollars","netForexTrading","forexTranslation","linkingAdjustments","other"];
// Native Flex XML spellings differ from the review model's legacy names.
// Keep one canonical monetary field, and reject disagreeing duplicate spellings.
const NAV_NATIVE_ALIASES:[(&str,&str);5]=[("mtm","markToMarket"),("fxTranslation","forexTranslation"),("netFxTrading","netForexTrading"),("feesReceivables","feesReceivable"),("commissionReceivables","commissionsReceivable")];
const NAV_EXTRA_COMPONENT_FIELDS:[&str;22]=["mtmAtPaxos","costAdjustments","transferredPnlAdjustments","carbonCredits","donations","paxosTransfers","excessFundSweep","debitCardActivity","billPay","grantActivity","withholdingTaxCollected","changeInLiteSurchargeAccruals","changeInCGTWithholdingAccruals","changeInIncentiveCouponAccruals","brokerFees","changeInBrokerFeeAccruals","otherIncome","commissionsAtPaxos","referralFee","commissionCreditsRedemption","billableSalesTax","corporateActionProceeds"];
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct CorporateAction {
 pub stable_id:String,pub external_id:Option<String>,pub identity_basis:String,pub occurrence:u32,
 pub account:String,pub conid:String,pub symbol:String,pub asset_category:String,pub source_type:String,
 pub report_date:String,pub date_time_text:String,pub description:String,pub currency:String,
 pub amount:Option<DecimalValue>,pub proceeds:Option<DecimalValue>,pub value:Option<DecimalValue>,pub quantity:Option<DecimalValue>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct NAVSnapshot {
 pub stable_id:String,pub account:String,pub base_currency:String,pub from_date:String,pub to_date:String,
 pub starting:SourceMoney,pub ending:SourceMoney,pub components:BTreeMap<String,DecimalValue>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct StandardMonth {
 pub broker:String,pub account:String,pub period:String,pub parser_version:String,pub raw_sha256:String,
 pub trades:Vec<SourceTrade>,pub positions:Vec<Position>,pub cash_flows:Vec<CashRecord>,pub dividends:Vec<CashRecord>,pub fees:Vec<CashRecord>,pub interest:Vec<CashRecord>,
 #[serde(default,skip_serializing_if="Vec::is_empty")]pub unsupported_positions:Vec<Position>,
 #[serde(default,skip_serializing_if="Vec::is_empty")]pub unsupported_trades:Vec<crate::broker_flex_normalize::UnsupportedTrade>,
 pub corporate_actions:Vec<CorporateAction>,pub nav_snapshots:Vec<NAVSnapshot>,
 pub time_zone_confirmation_required:bool,pub complete_numeric_schema_verified:bool,
}
#[derive(Debug,PartialEq,Eq)]
pub enum Error{Envelope(crate::broker_flex_month::Error),Trade(crate::broker_flex_normalize::Error),Position(crate::broker_flex_positions::Error),Cash(crate::broker_flex_cash::Error),UnsupportedSchema,InvalidField(&'static str),DuplicateIdentity}
pub fn preview_statement(raw:&[u8],period:&str,account:&str)->Result<StandardMonth,Error>{
 use std::collections::{BTreeSet,BTreeMap};
 let envelope=crate::broker_flex_month::inspect(raw,period,account).map_err(Error::Envelope)?;
 let trades=crate::broker_flex_normalize::preview_partial_trades(raw,period,account).map_err(Error::Trade)?;
 let positions=crate::broker_flex_positions::preview_partial_positions(raw,period,account).map_err(Error::Position)?;
 let cash=crate::broker_flex_cash::preview_cash_transactions(raw,period,account).map_err(Error::Cash)?;
 let account_rows=section_rows(raw,b"AccountInformation",b"AccountInformation")?;
 if account_rows.len()!=1{return Err(Error::InvalidField("AccountInformation"))}let information=&account_rows[0];
 if field(information,"accountId")?!=account{return Err(Error::InvalidField("accountId"))}let base_currency=currency(information)?;
 let nav_rows=section_rows(raw,b"ChangeInNAV",b"ChangeInNAV")?;if nav_rows.len()!=1{return Err(Error::InvalidField("ChangeInNAV"))}
 let nav=nav_snapshot(&nav_rows[0],account,&base_currency,&envelope.from_date,&envelope.to_date)?;
 let mut corporate_actions=vec![];let mut identities=BTreeSet::new();let mut occurrences=BTreeMap::new();
 for row in section_rows(raw,b"CorporateActions",b"CorporateAction")?{
  let action=corporate_action(&row,account,&envelope.from_date,&envelope.to_date,&mut occurrences)?;
  if !identities.insert(action.stable_id.clone()){return Err(Error::DuplicateIdentity)}corporate_actions.push(action);
 }
 Ok(StandardMonth{broker:"ibkr".into(),account:account.into(),period:period.into(),parser_version:VERSION.into(),raw_sha256:envelope.sha256,trades:trades.trades,unsupported_trades:trades.unsupported_trades,positions:positions.positions,unsupported_positions:positions.unsupported_positions,cash_flows:cash.cash_flows,dividends:cash.dividends,fees:cash.fees,interest:cash.interest,corporate_actions,nav_snapshots:vec![nav],time_zone_confirmation_required:true,complete_numeric_schema_verified:false})
}
type Attributes=BTreeMap<String,String>;
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct CashBalance {pub currency:String,pub ending:DecimalValue,pub settled:Option<DecimalValue>}
/// Preserve the provider's BASE_SUMMARY separately from the currency breakdown.
/// Cash is never inferred by subtracting securities from NAV (accruals differ).
pub fn cash_balances(raw:&[u8],period:&str,account:&str)->Result<Vec<CashBalance>,Error>{
 let envelope=crate::broker_flex_month::inspect(raw,period,account).map_err(Error::Envelope)?;
 let mut result=vec![];let mut currencies=std::collections::BTreeSet::new();
 for row in section_rows(raw,b"CashReport",b"CashReportCurrency")? {
  if field(&row,"accountId")?!=account{return Err(Error::InvalidField("accountId"))}
  if field(&row,"fromDate")?!=envelope.from_date||field(&row,"toDate")?!=envelope.to_date{return Err(Error::InvalidField("CashReportDate"))}
  let code=field(&row,"currency")?;
  if code!="BASE_SUMMARY"&&(code.len()!=3||!code.bytes().all(|b|b.is_ascii_uppercase())){return Err(Error::InvalidField("currency"))}
  if !currencies.insert(code.clone()){return Err(Error::DuplicateIdentity)}
  result.push(CashBalance{currency:code,ending:number(&row,"endingCash")?,settled:optional_number(&row,"endingSettledCash")?});
 }
 Ok(result)
}
fn field(row:&Attributes,key:&'static str)->Result<String,Error>{
 let value=row.get(key).ok_or(Error::InvalidField(key))?;
 if value.is_empty()||value.len()>2048||value.trim()!=value||value.chars().any(char::is_control){return Err(Error::InvalidField(key))}Ok(value.clone())
}
fn optional(row:&Attributes,key:&'static str)->Result<Option<String>,Error>{match row.get(key){None=>Ok(None),Some(s) if s.is_empty()=>Ok(None),Some(_)=>field(row,key).map(Some)}}
fn number(row:&Attributes,key:&'static str)->Result<DecimalValue,Error>{field(row,key)?.parse().map_err(|_|Error::InvalidField(key))}
fn optional_number(row:&Attributes,key:&'static str)->Result<Option<DecimalValue>,Error>{optional(row,key)?.map(|s|s.parse().map_err(|_|Error::InvalidField(key))).transpose()}
fn currency(row:&Attributes)->Result<String,Error>{let value=field(row,"currency")?;if value.len()!=3||!value.bytes().all(|b|b.is_ascii_uppercase()){return Err(Error::InvalidField("currency"))}Ok(value)}
fn section_rows(raw:&[u8],section:&[u8],child:&[u8])->Result<Vec<Attributes>,Error>{
 use quick_xml::{Reader,events::Event};
 let mut reader=Reader::from_reader(raw);let mut stack:Vec<Vec<u8>>=vec![];let mut rows=vec![];let mut present=false;
 loop{match reader.read_event().map_err(|_|Error::UnsupportedSchema)?{
  event @ (Event::Start(_)|Event::Empty(_))=>{
   let empty=matches!(event,Event::Empty(_));let e=match event{Event::Start(e)|Event::Empty(e)=>e,_=>unreachable!()};let name=e.name().as_ref().to_vec();
   let root=stack.len()==3&&name==section;let record=stack.len()==4&&stack[3]==section;
   if root{present=true}if record&&name!=child||stack.len()>4&&stack[3]==section{return Err(Error::UnsupportedSchema)}
   if record||root&&section==child{
    let mut attributes=BTreeMap::new();for attr in e.attributes(){let attr=attr.map_err(|_|Error::UnsupportedSchema)?;let key=std::str::from_utf8(attr.key.as_ref()).map_err(|_|Error::UnsupportedSchema)?.to_owned();let value=attr.decoded_and_normalized_value(quick_xml::XmlVersion::Implicit1_0,reader.decoder()).map_err(|_|Error::UnsupportedSchema)?.into_owned();if attributes.insert(key,value).is_some(){return Err(Error::UnsupportedSchema)}}
    if record||attributes.contains_key("accountId")||attributes.contains_key("startingValue"){if rows.len()>=10000{return Err(Error::UnsupportedSchema)}rows.push(attributes)}
   }
   if !empty{stack.push(name)}
  },Event::End(_)=>{stack.pop();},Event::Eof=>break,_=>{},
 }}
 if !present{return Err(Error::UnsupportedSchema)}Ok(rows)
}
fn civil_time(value:&str,from:&str,to:&str)->Result<(),Error>{
 let p:Vec<_>=value.split(';').collect();if p.len()!=2||p[0].len()!=8||p[1].len()!=6||!p[0].bytes().chain(p[1].bytes()).all(|b|b.is_ascii_digit())||p[0]<from||p[0]>to{return Err(Error::InvalidField("dateTime"))}
 let text=format!("{}-{}-{}T{}:{}:{}",&p[0][..4],&p[0][4..6],&p[0][6..],&p[1][..2],&p[1][2..4],&p[1][4..]);text.parse::<jiff::civil::DateTime>().map_err(|_|Error::InvalidField("dateTime"))?;Ok(())
}
fn corporate_action(row:&Attributes,account:&str,from:&str,to:&str,occurrences:&mut BTreeMap<String,u32>)->Result<CorporateAction,Error>{
 use sha2::{Digest,Sha256};
 if field(row,"accountId")?!=account{return Err(Error::InvalidField("accountId"))}
 let conid=field(row,"conid")?;if !conid.bytes().all(|b|b.is_ascii_digit())||conid.bytes().all(|b|b==b'0'){return Err(Error::InvalidField("conid"))}
 let currency=currency(row)?;let source_type=field(row,"type")?;if source_type.len()!=2||!source_type.bytes().all(|b|b.is_ascii_uppercase()){return Err(Error::InvalidField("type"))}
 let report_date=field(row,"reportDate")?;if report_date.len()!=8||!report_date.bytes().all(|b|b.is_ascii_digit())||report_date.as_str()<from||report_date.as_str()>to{return Err(Error::InvalidField("reportDate"))}
 civil_time(&format!("{report_date};000000"),from,to)?;
 let date_time_text=field(row,"dateTime")?;civil_time(&date_time_text,from,to)?;
 let symbol=field(row,"symbol")?;let asset_category=field(row,"assetCategory")?;let description=field(row,"description")?;
 let amount=optional_number(row,"amount")?;let proceeds=optional_number(row,"proceeds")?;let value=optional_number(row,"value")?;let quantity=optional_number(row,"quantity")?;
 if amount.is_none()&&proceeds.is_none()&&value.is_none()&&quantity.is_none(){return Err(Error::InvalidField("corporate_values"))}
 let external_id=optional(row,"transactionID")?;
 let (identity_basis,identity,occurrence)=if let Some(id)=external_id.as_ref(){if id.len()>256{return Err(Error::InvalidField("transactionID"))}("transaction_id",format!("transaction:{id}"),1)}else{
  let normalized=|n:&Option<DecimalValue>|n.as_ref().map(|n|n.decimal().normalize().to_string());
  let canonical=serde_json::to_vec(&(&source_type,&report_date,&date_time_text,&currency,&conid,&symbol,&asset_category,&description,normalized(&amount),normalized(&proceeds),normalized(&value),normalized(&quantity))).map_err(|_|Error::UnsupportedSchema)?;
  let fingerprint=format!("{:x}",Sha256::digest(canonical));let occurrence=occurrences.entry(fingerprint.clone()).or_default();*occurrence+=1;("fingerprint_occurrence",format!("fingerprint:{fingerprint}:{}",*occurrence),*occurrence)
 };
 let stable_id=format!("{:x}",Sha256::digest(format!("ibkr\0{account}\0CorporateAction\0{identity}").as_bytes()));
 Ok(CorporateAction{stable_id,external_id,identity_basis:identity_basis.into(),occurrence,account:account.into(),conid,symbol,asset_category,source_type,report_date,date_time_text,description,currency,amount,proceeds,value,quantity})
}
fn nav_snapshot(row:&Attributes,account:&str,base:&str,from:&str,to:&str)->Result<NAVSnapshot,Error>{
 use sha2::{Digest,Sha256};
 if field(row,"accountId")?!=account{return Err(Error::InvalidField("accountId"))}if field(row,"fromDate")?!=from||field(row,"toDate")?!=to{return Err(Error::InvalidField("nav_period"))}
 if optional(row,"currency")?.is_some_and(|s|s!=base){return Err(Error::InvalidField("nav_currency"))}
 let mut components=BTreeMap::new();
 for key in NAV_COMPONENT_FIELDS{if let Some(value)=optional_number(row,key)?{components.insert(key.into(),value);}}
 for (native,canonical) in NAV_NATIVE_ALIASES{if let Some(value)=optional_number(row,native)?{if components.get(canonical).is_some_and(|prior|*prior!=value){return Err(Error::InvalidField("nav_alias_conflict"))}components.insert(canonical.into(),value);}}
 for key in NAV_EXTRA_COMPONENT_FIELDS{if let Some(value)=optional_number(row,key)?{components.insert(key.into(),value);}}
 let stable_id=format!("{:x}",Sha256::digest(format!("ibkr\0{account}\0NAVSnapshot\0{from}\0{to}\0{base}").as_bytes()));
 Ok(NAVSnapshot{stable_id,account:account.into(),base_currency:base.into(),from_date:from.into(),to_date:to.into(),starting:SourceMoney{currency:base.into(),amount:number(row,"startingValue")?},ending:SourceMoney{currency:base.into(),amount:number(row,"endingValue")?},components})
}

#[cfg(test)]mod display_cash_tests{
 use super::*;
 fn raw(cash:&str)->Vec<u8>{format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN" fromDate="20260901" toDate="20260930"><AccountInformation/><ChangeInNAV/><CashReport>{cash}</CashReport><Trades/><OpenPositions/><CashTransactions/></FlexStatement></FlexStatements></FlexQueryResponse>"#).into_bytes()}
 #[test]fn cash_balances_keep_base_summary_currency_breakdown_and_settlement_distinct(){
  let row=r#"<CashReportCurrency accountId="U_SYN" currency="BASE_SUMMARY" fromDate="20260901" toDate="20260930" endingCash="100.123456789" endingSettledCash="99"/>"#;
  let breakdown=r#"<CashReportCurrency accountId="U_SYN" currency="EUR" fromDate="20260901" toDate="20260930" endingCash="80"/>"#;
  let values=cash_balances(&raw(&format!("{row}{breakdown}")),"2026-09","U_SYN").unwrap();
  assert_eq!(values.len(),2);assert_eq!(values[0].ending.to_string(),"100.123456789");assert_eq!(values[0].settled.unwrap().to_string(),"99");assert!(values[1].settled.is_none());
  assert!(cash_balances(&raw(&format!("{row}{row}")),"2026-09","U_SYN").is_err());
  assert!(cash_balances(&raw(&row.replace("U_SYN","U_OTHER")),"2026-09","U_SYN").is_err());
  assert!(cash_balances(&raw(&row.replace("20260930","20260929")),"2026-09","U_SYN").is_err());
  assert!(cash_balances(&raw(""),"2026-09","U_SYN").unwrap().is_empty());
 }
}
