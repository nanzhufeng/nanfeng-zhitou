//! Pure monthly source normalization. No ledger writes or assumed UTC conversion.
use crate::decimal::DecimalValue;
use serde::{Deserialize,Serialize};
pub const VERSION:&str="ibkr-flex-source-trades-v1";
pub const PARTIAL_VERSION:&str="ibkr-flex-source-trades-v2-partial-review";
/// Structurally checked source text only; quantities/prices have no financial
/// interpretation and must never enter the stock projection or Ledger.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct UnsupportedTrade{
 pub stable_id:String,pub trade_id:String,pub account:String,pub conid:String,
 pub asset_category:String,pub symbol:String,pub currency:String,
 pub date_time_text:String,pub settlement_date_text:String,
 pub raw_fields:std::collections::BTreeMap<String,String>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct SourceMoney{pub currency:String,pub amount:DecimalValue}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct SourceTrade{
 pub stable_id:String,pub trade_id:String,pub account:String,pub conid:String,
 pub asset_category:String,pub symbol:String,pub exchange:String,pub side:String,
 pub currency:String,pub quantity:DecimalValue,pub price:DecimalValue,
 pub commission:SourceMoney,pub taxes:DecimalValue,pub date_time_text:String,pub settlement_date_text:String,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct TradePreview{pub parser_version:String,pub raw_sha256:String,pub account:String,pub period:String,pub trades:Vec<SourceTrade>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub unsupported_trades:Vec<UnsupportedTrade>,pub time_zone_confirmation_required:bool,pub complete_numeric_schema_verified:bool}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Error{Envelope(crate::broker_flex_month::Error),UnsupportedSchema,InvalidField(&'static str),AmbiguousTradeDetail,DuplicateIdentity}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeTimePolicy{pub offset_minutes:i32,pub settlement_clock:String,pub negative_commission:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ProjectedValues{pub quantity:String,pub fee:String,pub tax:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct TradeProjection{pub document:crate::broker_csv::Document,pub trade_times:Vec<(i64,i64)>,pub values:Vec<ProjectedValues>}
/// Replayable input projection for the existing file-review owner, never a financial confirmation.
pub fn project_trades(raw:&[u8],period:&str,account:&str,policy:&TradeTimePolicy)->Result<TradeProjection,Error>{
 let source=preview_trades(raw,period,account)?;
 if !(-840..=840).contains(&policy.offset_minutes){return Err(Error::InvalidField("offset_minutes"))}
 let timezone=jiff::tz::TimeZone::fixed(jiff::tz::Offset::from_seconds(policy.offset_minutes*60).map_err(|_|Error::InvalidField("offset_minutes"))?);
 let clock:&str=&policy.settlement_clock;
 if clock.len()!=8||clock.as_bytes()[2]!=b':'||clock.as_bytes()[5]!=b':'{return Err(Error::InvalidField("settlement_clock"))}
 let time=|date:&str,clock:&str|->Result<i64,Error>{
  let text=format!("{}-{}-{}T{}",&date[..4],&date[4..6],&date[6..],clock);
  let civil:jiff::civil::DateTime=text.parse().map_err(|_|Error::InvalidField("time_policy"))?;
  Ok(civil.to_zoned(timezone.clone()).map_err(|_|Error::InvalidField("time_policy"))?.timestamp().as_millisecond())
 };
 // Validate the declared clock even for a zero-trade month; never default midnight.
 time("20000101",clock)?;
 let mut rows=vec![];let mut trade_times=vec![];let mut values=vec![];
 for (index,trade) in source.trades.iter().enumerate(){
  if trade.commission.currency!=trade.currency{return Err(Error::InvalidField("ibCommissionCurrency"))}
  let fee=trade.commission.amount.to_string();
  if !trade.commission.amount.decimal().is_zero()&&(policy.negative_commission!=trade.commission.amount.decimal().is_sign_negative()){return Err(Error::InvalidField("commission_sign_policy"))}
  let parts:Vec<_>=trade.date_time_text.split(';').collect();let trade_clock=format!("{}:{}:{}",&parts[1][..2],&parts[1][2..4],&parts[1][4..]);
  trade_times.push((time(parts[0],&trade_clock)?,time(&trade.settlement_date_text,clock)?));
  let quantity=trade.quantity.to_string();values.push(ProjectedValues{quantity:quantity.strip_prefix('-').unwrap_or(&quantity).into(),fee:fee.strip_prefix('-').unwrap_or(&fee).into(),tax:trade.taxes.to_string()});
  rows.push(crate::broker_csv::TradeRow{line:index+1,source_account:trade.account.clone(),source_asset_class:trade.asset_category.clone(),reference:trade.stable_id.clone(),symbol:trade.symbol.clone(),venue:trade.exchange.clone(),currency:trade.currency.clone(),side:trade.side.to_ascii_lowercase(),quantity,price:trade.price.to_string(),fee,tax:trade.taxes.to_string(),trade_utc:trade.date_time_text.clone(),settlement_utc:trade.settlement_date_text.clone(),description:format!("IBKR Flex Trade {}; Conid {}",trade.trade_id,trade.conid)});
 }
 let document=serde_json::from_value(serde_json::json!({"version":VERSION,"rows":rows,"balances":[],"subtotal_lines":[],"issues":[]})).map_err(|_|Error::UnsupportedSchema)?;
 Ok(TradeProjection{document,trade_times,values})
}
pub fn preview_trades(raw:&[u8],period:&str,account:&str)->Result<TradePreview,Error>{
 preview_trade_rows(raw,period,account,false)
}
pub fn preview_partial_trades(raw:&[u8],period:&str,account:&str)->Result<TradePreview,Error>{
 preview_trade_rows(raw,period,account,true)
}
fn preview_trade_rows(raw:&[u8],period:&str,account:&str,partial:bool)->Result<TradePreview,Error>{
 use quick_xml::{Reader,events::Event};use std::collections::{BTreeMap,BTreeSet};
 let envelope=crate::broker_flex_month::inspect(raw,period,account).map_err(Error::Envelope)?;
 let mut reader=Reader::from_reader(raw);let mut stack:Vec<Vec<u8>>=vec![];let mut trades=vec![];let mut unsupported_trades=vec![];let mut identities=BTreeSet::new();
 loop{match reader.read_event().map_err(|_|Error::UnsupportedSchema)?{
  event @ (Event::Start(_)|Event::Empty(_))=>{
   let empty=matches!(event,Event::Empty(_));let element=match event{Event::Start(e)|Event::Empty(e)=>e,_=>unreachable!()};let name=element.name().as_ref().to_vec();
   if stack.len()==4&&stack[3]==b"Trades"{
    if name!=b"Trade"||trades.len()+unsupported_trades.len()>=10000{ return Err(Error::UnsupportedSchema)}let mut attributes=BTreeMap::new();
    for attribute in element.attributes(){let attribute=attribute.map_err(|_|Error::UnsupportedSchema)?;let key=std::str::from_utf8(attribute.key.as_ref()).map_err(|_|Error::UnsupportedSchema)?.to_owned();let value=attribute.decoded_and_normalized_value(quick_xml::XmlVersion::Implicit1_0,reader.decoder()).map_err(|_|Error::UnsupportedSchema)?.into_owned();if attributes.insert(key,value).is_some(){return Err(Error::UnsupportedSchema)}}
    let trade=source_trade(&attributes,account,&envelope.from_date,&envelope.to_date,partial)?;if !identities.insert(trade.stable_id.clone()){return Err(Error::DuplicateIdentity)}
    if trade.asset_category=="STK"{trades.push(trade)}else{unsupported_trades.push(UnsupportedTrade{stable_id:trade.stable_id,trade_id:trade.trade_id,account:trade.account,conid:trade.conid,asset_category:trade.asset_category,symbol:trade.symbol,currency:trade.currency,date_time_text:trade.date_time_text,settlement_date_text:trade.settlement_date_text,raw_fields:attributes})}
   }else if stack.len()>4&&stack[3]==b"Trades"{return Err(Error::UnsupportedSchema)}
   if !empty{stack.push(name)}
  },
  Event::End(_)=>{stack.pop();},Event::Decl(declaration)=>{if declaration.version().map_err(|_|Error::UnsupportedSchema)?.as_ref()!=b"1.0"{return Err(Error::UnsupportedSchema)}},Event::Eof=>break,_=>{},
 }}
 Ok(TradePreview{parser_version:if partial{PARTIAL_VERSION}else{VERSION}.into(),raw_sha256:envelope.sha256,account:account.into(),period:period.into(),trades,unsupported_trades,time_zone_confirmation_required:true,complete_numeric_schema_verified:false})
}
fn source_trade(attributes:&std::collections::BTreeMap<String,String>,account:&str,from:&str,to:&str,partial:bool)->Result<SourceTrade,Error>{
 use sha2::{Digest,Sha256};
 let field=|key:&'static str|->Result<String,Error>{let value=attributes.get(key).ok_or(Error::InvalidField(key))?;if value.is_empty()||value.len()>256||value.trim()!=value||value.chars().any(char::is_control){return Err(Error::InvalidField(key))}Ok(value.clone())};
 let decimal=|key:&'static str|->Result<DecimalValue,Error>{field(key)?.parse().map_err(|_|Error::InvalidField(key))};
 let currency=|key:&'static str|->Result<String,Error>{let value=field(key)?;if value.len()!=3||!value.bytes().all(|b|b.is_ascii_uppercase()){return Err(Error::InvalidField(key))}Ok(value)};
 if field("accountId")?!=account{return Err(Error::InvalidField("accountId"))}
 if field("levelOfDetail")?!="EXECUTION"{return Err(Error::AmbiguousTradeDetail)}
 let asset_category=field("assetCategory")?;if asset_category!="STK"&&!partial{return Err(Error::UnsupportedSchema)}
 if partial&&(asset_category.len()>16||!asset_category.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit())){return Err(Error::InvalidField("assetCategory"))}
 let trade_id=field("tradeID")?;let conid=field("conid")?;if !conid.bytes().all(|b|b.is_ascii_digit())||conid.bytes().all(|b|b==b'0'){return Err(Error::InvalidField("conid"))}
 let side=field("buySell")?;let quantity=decimal("quantity")?;
 if !(side=="BUY"&&quantity.is_positive()||side=="SELL"&&quantity.decimal().is_sign_negative()&&!quantity.decimal().is_zero()){return Err(Error::InvalidField("quantity"))}
 let price=decimal("tradePrice")?;if !price.is_positive(){return Err(Error::InvalidField("tradePrice"))}
 let date_time_text=field("dateTime")?;let parts:Vec<&str>=date_time_text.split(';').collect();
 if parts.len()!=2||!valid_date(parts[0])||parts[0]<from||parts[0]>to||parts[1].len()!=6||!parts[1].bytes().all(|b|b.is_ascii_digit())||parts[1][..2].parse::<u8>().unwrap()>23||parts[1][2..4].parse::<u8>().unwrap()>59||parts[1][4..].parse::<u8>().unwrap()>59{return Err(Error::InvalidField("dateTime"))}
 let settlement_date_text=field("settleDateTarget")?;if !valid_date(&settlement_date_text){return Err(Error::InvalidField("settleDateTarget"))}
 let stable_id=format!("{:x}",Sha256::digest(format!("ibkr-source-trade-v1\0{account}\0{trade_id}").as_bytes()));
 Ok(SourceTrade{stable_id,trade_id,account:account.into(),conid,asset_category,symbol:field("symbol")?,exchange:field("exchange")?,side,currency:currency("currency")?,quantity,price,commission:SourceMoney{currency:currency("ibCommissionCurrency")?,amount:decimal("ibCommission")?},taxes:decimal("taxes")?,date_time_text,settlement_date_text})
}
fn valid_date(value:&str)->bool{
 if value.len()!=8||!value.bytes().all(|b|b.is_ascii_digit()){return false}
 match crate::broker_flex_month::month_dates(&format!("{}-{}",&value[..4],&value[4..6])){Ok((from,to))=>value>=from.as_str()&&value<=to.as_str(),Err(_)=>false}
}
