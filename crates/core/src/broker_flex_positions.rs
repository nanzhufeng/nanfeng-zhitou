//! Broker position snapshots are source evidence, never ledger calibration.
use crate::{broker_flex_month,decimal::DecimalValue};
use serde::{Serialize,Deserialize};
pub const VERSION:&str="ibkr-flex-position-source-v3-listing-exchange";
pub const PARTIAL_VERSION:&str="ibkr-flex-position-review-v4-listing-exchange";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Position {
 pub stable_id:String,pub account:String,pub conid:String,pub symbol:String,pub asset_category:String,
 pub currency:String,pub report_date:String,pub level_of_detail:String,pub side:String,
 #[serde(default,skip_serializing_if="Option::is_none")]
 pub listing_exchange:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")]
 pub description:Option<String>,
 pub quantity:DecimalValue,pub multiplier:DecimalValue,
 #[serde(default,skip_serializing_if="Option::is_none")]
 pub cost_basis_money:Option<DecimalValue>,
 pub mark_price:DecimalValue,pub position_value:DecimalValue,pub unrealized_pnl:Option<DecimalValue>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Preview{pub parser_version:String,pub raw_sha256:String,pub positions:Vec<Position>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub unsupported_positions:Vec<Position>,pub complete_numeric_schema_verified:bool}
#[derive(Debug,PartialEq,Eq)]pub enum Error{Envelope(broker_flex_month::Error),UnsupportedSchema,InvalidField(&'static str),AmbiguousIdentity}
pub fn preview_positions(raw:&[u8],period:&str,account:&str)->Result<Preview,Error>{
 preview_with_policy(raw,period,account,false)
}
/// Versioned StandardMonth review only. Unknown categories remain source evidence,
/// never supported Position mappings or ledger candidates. The strict API stays strict.
pub fn preview_partial_positions(raw:&[u8],period:&str,account:&str)->Result<Preview,Error>{
 preview_with_policy(raw,period,account,true)
}
fn preview_with_policy(raw:&[u8],period:&str,account:&str,partial:bool)->Result<Preview,Error>{
 use quick_xml::{Reader,events::Event};
 use std::collections::{BTreeMap,BTreeSet};
 let envelope=broker_flex_month::inspect(raw,period,account).map_err(Error::Envelope)?;
 let mut reader=Reader::from_reader(raw);let mut stack:Vec<Vec<u8>>=vec![];let mut positions=vec![];let mut unsupported_positions=vec![];let mut identities=BTreeSet::new();
 loop{match reader.read_event().map_err(|_|Error::UnsupportedSchema)?{
  event @ (Event::Start(_)|Event::Empty(_))=>{
   let empty=matches!(event,Event::Empty(_));let element=match event{Event::Start(e)|Event::Empty(e)=>e,_=>unreachable!()};let name=element.name().as_ref().to_vec();
   if stack.len()==4&&stack[3]==b"OpenPositions"{
    if name!=b"OpenPosition"||positions.len()+unsupported_positions.len()>=10000{return Err(Error::UnsupportedSchema)}
    let mut attributes=BTreeMap::new();
    for attr in element.attributes(){let attr=attr.map_err(|_|Error::UnsupportedSchema)?;let key=std::str::from_utf8(attr.key.as_ref()).map_err(|_|Error::UnsupportedSchema)?.to_owned();let value=attr.decoded_and_normalized_value(quick_xml::XmlVersion::Implicit1_0,reader.decoder()).map_err(|_|Error::UnsupportedSchema)?.into_owned();if attributes.insert(key,value).is_some(){return Err(Error::UnsupportedSchema)}}
    let record=position(&attributes,account,&envelope.to_date,partial)?;if !identities.insert(record.stable_id.clone()){return Err(Error::AmbiguousIdentity)}if record.asset_category=="STK"{positions.push(record)}else{unsupported_positions.push(record)}
   }else if stack.len()>4&&stack[3]==b"OpenPositions"{return Err(Error::UnsupportedSchema)}
   if !empty{stack.push(name)}
  },
  Event::End(_)=>{stack.pop();},
  Event::Decl(declaration)=>{if declaration.version().map_err(|_|Error::UnsupportedSchema)?.as_ref()!=b"1.0"{return Err(Error::UnsupportedSchema)}},
  Event::Eof=>break,_=>{},
 }}
 Ok(Preview{parser_version:if partial{PARTIAL_VERSION}else{VERSION}.into(),raw_sha256:envelope.sha256,positions,unsupported_positions,complete_numeric_schema_verified:false})
}
fn position(attributes:&std::collections::BTreeMap<String,String>,account:&str,end:&str,partial:bool)->Result<Position,Error>{
 use sha2::{Digest,Sha256};
 let field=|key:&'static str|->Result<String,Error>{let value=attributes.get(key).ok_or(Error::InvalidField(key))?;if value.is_empty()||value.len()>256||value.trim()!=value||value.chars().any(char::is_control){return Err(Error::InvalidField(key))}Ok(value.clone())};
 let decimal=|key:&'static str|->Result<DecimalValue,Error>{field(key)?.parse().map_err(|_|Error::InvalidField(key))};
 if field("accountId")?!=account{return Err(Error::InvalidField("accountId"))}
 let conid=field("conid")?;if !conid.bytes().all(|b|b.is_ascii_digit())||conid.bytes().all(|b|b==b'0'){return Err(Error::InvalidField("conid"))}
 let asset_category=field("assetCategory")?;if asset_category!="STK"&&!partial{return Err(Error::UnsupportedSchema)}
 if partial&&(asset_category.len()>16||!asset_category.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit())){return Err(Error::InvalidField("assetCategory"))}
 let currency=field("currency")?;if currency.len()!=3||!currency.bytes().all(|b|b.is_ascii_uppercase()){return Err(Error::InvalidField("currency"))}
 let level_of_detail=field("levelOfDetail")?;if level_of_detail!="SUMMARY"{return Err(Error::UnsupportedSchema)}
 let report_date=field("reportDate")?;if report_date!=end{return Err(Error::InvalidField("reportDate"))}
 let side=field("side")?;let quantity=decimal("position")?;
 if !matches!(side.as_str(),"Long"|"Short")||(side=="Long"&&quantity.decimal().is_sign_negative()&&!quantity.decimal().is_zero())||(side=="Short"&&quantity.is_positive()){return Err(Error::InvalidField("position"))}
 let multiplier=decimal("multiplier")?;if !multiplier.is_positive(){return Err(Error::InvalidField("multiplier"))}
 let mark_price=decimal("markPrice")?;if mark_price.decimal().is_sign_negative()&&!mark_price.decimal().is_zero(){return Err(Error::InvalidField("markPrice"))}
 let unrealized_pnl=match attributes.get("fifoPnlUnrealized"){None=>None,Some(value) if value.is_empty()=>None,Some(_)=>Some(decimal("fifoPnlUnrealized")?)};
 // Identity is the broker snapshot dimension, not monetary values or Raw hash.
 // Conflicting same-dimension rows are refused instead of replacing history.
 let identity=serde_json::to_vec(&("ibkr",account,"Position",&conid,&currency,&report_date,&level_of_detail)).map_err(|_|Error::UnsupportedSchema)?;
 let stable_id=format!("{:x}",Sha256::digest(identity));
 let cost_basis_money=attributes.get("costBasisMoney").filter(|v|!v.is_empty()).map(|_|decimal("costBasisMoney")).transpose()?;
 let listing_exchange=attributes.get("listingExchange").filter(|v|!v.is_empty()&&v.len()<=32&&v.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b"._-".contains(&b))).cloned();
 let description=attributes.get("description").filter(|v|!v.trim().is_empty()&&v.len()<=512).cloned();
 Ok(Position{stable_id,account:account.into(),conid,symbol:field("symbol")?,asset_category,currency,report_date,level_of_detail,side,listing_exchange,description,quantity,multiplier,cost_basis_money,mark_price,position_value:decimal("positionValue")?,unrealized_pnl})
}
