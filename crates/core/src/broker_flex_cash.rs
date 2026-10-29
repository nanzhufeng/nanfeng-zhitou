//! Source-only cash normalization. Financial confirmation remains in Import/Ledger.
use crate::{broker_flex_normalize::SourceMoney,broker_flex_month};
use serde::{Serialize,Deserialize};
pub const VERSION:&str="ibkr-flex-cash-source-v2-report-date";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct CashRecord {
 pub stable_id:String,pub external_id:Option<String>,pub identity_basis:String,pub occurrence:u32,
 pub source_type:String,pub account:String,pub date_time_text:String,pub money:SourceMoney,
 #[serde(default,skip_serializing_if="Option::is_none")]
 pub report_date:Option<String>,
 pub description:String,pub conid:Option<String>,pub symbol:Option<String>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct CashPreview {
 pub parser_version:String,pub raw_sha256:String,pub account:String,pub period:String,
 pub cash_flows:Vec<CashRecord>,pub dividends:Vec<CashRecord>,pub fees:Vec<CashRecord>,pub interest:Vec<CashRecord>,
 pub time_zone_confirmation_required:bool,pub complete_numeric_schema_verified:bool,
}
#[derive(Debug,PartialEq,Eq)]pub enum Error{Envelope(broker_flex_month::Error),UnsupportedSchema,InvalidField(&'static str),DuplicateExternalIdentity}
pub fn preview_cash_transactions(raw:&[u8],period:&str,account:&str)->Result<CashPreview,Error>{
 use quick_xml::{Reader,events::Event};
 use std::collections::{BTreeMap,BTreeSet};
 let envelope=broker_flex_month::inspect(raw,period,account).map_err(Error::Envelope)?;
 let mut value=CashPreview{parser_version:VERSION.into(),raw_sha256:envelope.sha256,account:account.into(),period:period.into(),cash_flows:vec![],dividends:vec![],fees:vec![],interest:vec![],time_zone_confirmation_required:true,complete_numeric_schema_verified:false};
 let mut reader=Reader::from_reader(raw);let mut stack:Vec<Vec<u8>>=vec![];let mut identities=BTreeSet::new();let mut occurrences=BTreeMap::<String,u32>::new();let mut count=0;
 loop {match reader.read_event().map_err(|_|Error::UnsupportedSchema)? {
  event @ (Event::Start(_)|Event::Empty(_))=>{
   let empty=matches!(event,Event::Empty(_));let element=match event{Event::Start(e)|Event::Empty(e)=>e,_=>unreachable!()};let name=element.name().as_ref().to_vec();
   if stack.len()==4&&stack[3]==b"CashTransactions" {
    if name!=b"CashTransaction"||count>=10000{return Err(Error::UnsupportedSchema)}count+=1;
    let mut attributes=BTreeMap::new();
    for attribute in element.attributes(){let attribute=attribute.map_err(|_|Error::UnsupportedSchema)?;let key=std::str::from_utf8(attribute.key.as_ref()).map_err(|_|Error::UnsupportedSchema)?.to_owned();let data=attribute.decoded_and_normalized_value(quick_xml::XmlVersion::Implicit1_0,reader.decoder()).map_err(|_|Error::UnsupportedSchema)?.into_owned();if attributes.insert(key,data).is_some(){return Err(Error::UnsupportedSchema)}}
    let (kind,record)=cash_record(&attributes,account,&envelope.from_date,&envelope.to_date,&mut occurrences)?;
    if !identities.insert(record.stable_id.clone()){return Err(Error::DuplicateExternalIdentity)}
    match kind{"cash_flow"=>value.cash_flows.push(record),"dividend"=>value.dividends.push(record),"fee"=>value.fees.push(record),"interest"=>value.interest.push(record),_=>unreachable!()}
   } else if stack.len()>4&&stack[3]==b"CashTransactions" {return Err(Error::UnsupportedSchema)}
   if !empty{stack.push(name)}
  },
  Event::End(_)=>{stack.pop();},
  Event::Decl(declaration)=>{if declaration.version().map_err(|_|Error::UnsupportedSchema)?.as_ref()!=b"1.0"{return Err(Error::UnsupportedSchema)}},
  Event::Eof=>break,_=>{},
 }}
 Ok(value)
}
fn cash_record(attributes:&std::collections::BTreeMap<String,String>,account:&str,from:&str,to:&str,occurrences:&mut std::collections::BTreeMap<String,u32>)->Result<(&'static str,CashRecord),Error>{
 use sha2::{Digest,Sha256};
 let field=|key:&'static str|->Result<String,Error>{let text=attributes.get(key).ok_or(Error::InvalidField(key))?;if text.is_empty()||text.len()>2048||text.trim()!=text||text.chars().any(char::is_control){return Err(Error::InvalidField(key))}Ok(text.clone())};
 let optional=|key:&'static str|->Result<Option<String>,Error>{match attributes.get(key){None=>Ok(None),Some(text) if text.is_empty()=>Ok(None),Some(_)=>field(key).map(Some)}};
 if field("accountId")?!=account{return Err(Error::InvalidField("accountId"))}
 let source_type=field("type")?;
 let kind=match source_type.as_str(){
  "Deposits/Withdrawals"|"Internal Transfers"|"Withholding Tax"|"Other Withholding Taxes"=>"cash_flow",
  "Dividends"|"Payment In Lieu Of Dividends"=>"dividend",
  "Other Fees"|"Advisor Fees"|"Client Fees"|"Fees"=>"fee",
  "Broker Interest Paid"|"Broker Interest Received"|"Bond Interest Paid"|"Bond Interest Received"=>"interest",
  _=>return Err(Error::InvalidField("type")),
 };
 let currency=field("currency")?;if currency.len()!=3||!currency.bytes().all(|b|b.is_ascii_uppercase()){return Err(Error::InvalidField("currency"))}
 let amount:crate::decimal::DecimalValue=field("amount")?.parse().map_err(|_|Error::InvalidField("amount"))?;
 let date_time_text=field("dateTime")?;let parts:Vec<_>=date_time_text.split(';').collect();
 if parts.len()!=2||parts[0].len()!=8||parts[1].len()!=6||!parts[0].bytes().chain(parts[1].bytes()).all(|b|b.is_ascii_digit()){return Err(Error::InvalidField("dateTime"))}
 let civil=format!("{}-{}-{}T{}:{}:{}",&parts[0][..4],&parts[0][4..6],&parts[0][6..],&parts[1][..2],&parts[1][2..4],&parts[1][4..]);if civil.parse::<jiff::civil::DateTime>().is_err(){return Err(Error::InvalidField("dateTime"))}
 // Flex can post tax corrections this month for an older original event.
 // Keep both dates; an explicit reportDate anchors monthly inclusion, never
 // rewrite the event timestamp or silently use a date outside this report.
 let report_date=optional("reportDate")?;
 if let Some(date)=report_date.as_deref(){
  if date.len()!=8||!date.bytes().all(|b|b.is_ascii_digit())||date<from||date>to{return Err(Error::InvalidField("reportDate"))}
  let civil=format!("{}-{}-{}",&date[..4],&date[4..6],&date[6..]);if civil.parse::<jiff::civil::Date>().is_err(){return Err(Error::InvalidField("reportDate"))}
 }else if parts[0]<from||parts[0]>to{return Err(Error::InvalidField("dateTime"))}
 let conid=optional("conid")?;if conid.as_ref().is_some_and(|id|id.len()>256||!id.bytes().all(|b|b.is_ascii_digit())||id.bytes().all(|b|b==b'0')){return Err(Error::InvalidField("conid"))}
 let symbol=optional("symbol")?;if kind=="dividend"&&(conid.is_none()||symbol.is_none()){return Err(Error::InvalidField("dividend_security"))}
 let description=field("description")?;
 let (external_id,identity_basis)=if let Some(id)=optional("transactionID")?{(Some(id),"transaction_id")}else if let Some(id)=optional("tradeID")?{(Some(id),"trade_id")}else{(None,"fingerprint_occurrence")};
 let (identity,occurrence)=if let Some(id)=external_id.as_ref(){if id.len()>256{return Err(Error::InvalidField("external_id"))}(format!("{identity_basis}:{id}"),1)}else{
  // Canonical source values, never Raw hash or physical line order. Equal records
  // remain distinct occurrences for human review; no set-style deduplication.
  let canonical=serde_json::to_vec(&(kind,&source_type,account,&date_time_text,&currency,amount.decimal().normalize().to_string(),&description,&conid,&symbol)).map_err(|_|Error::UnsupportedSchema)?;
  let canonical=if let Some(date)=report_date.as_ref(){serde_json::to_vec(&(&canonical,date)).map_err(|_|Error::UnsupportedSchema)?}else{canonical};
  let fingerprint=format!("{:x}",Sha256::digest(canonical));let entry=occurrences.entry(fingerprint.clone()).or_default();*entry+=1;(format!("fingerprint:{fingerprint}:{}",*entry),*entry)
 };
 let stable_id=format!("{:x}",Sha256::digest(format!("ibkr-cash-source-id-v1\0{account}\0{kind}\0{identity}").as_bytes()));
 Ok((kind,CashRecord{stable_id,external_id,identity_basis:identity_basis.into(),occurrence,source_type,account:account.into(),date_time_text,money:SourceMoney{currency,amount},report_date,description,conid,symbol}))
}
