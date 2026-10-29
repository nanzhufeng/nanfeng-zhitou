//! Strict monthly XML envelope inspection. This is not numeric/schema coverage,
//! a parsed ledger candidate, broker connectivity or a reconciliation receipt.
//! No HTTP, credentials, archive or ledger writes.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct MonthEnvelope {
    pub account: String,
    pub from_date: String,
    pub to_date: String,
    pub sha256: String,
    pub trade_count: usize,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error { InvalidMonth, InvalidAccount, Empty, TooLarge, InvalidXml, WrongAccount, WrongMonth, InvalidSchema }
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum FlexReply { Reference(String), Failure(u16) }
/// Reads only protocol identifiers. ErrorMessage and response URL are deliberately ignored.
pub fn flex_reply(raw:&[u8])->Result<FlexReply,Error>{
 use quick_xml::{Reader,events::Event};use std::collections::BTreeMap;
 if raw.is_empty()||raw.len()>65536{return Err(Error::InvalidXml)}
 let text=std::str::from_utf8(raw).map_err(|_|Error::InvalidXml)?;let mut reader=Reader::from_str(text);
 let mut stack:Vec<Vec<u8>>=vec![];let mut fields=BTreeMap::new();let mut roots=0;
 loop {match reader.read_event().map_err(|_|Error::InvalidXml)?{
  Event::Start(e)=>{if stack.is_empty(){roots+=1;if roots!=1||e.name().as_ref()!=b"FlexStatementResponse"{return Err(Error::InvalidSchema)}}if stack.len()>8{return Err(Error::InvalidXml)}stack.push(e.name().as_ref().to_vec());},
  Event::Text(t) if stack.len()==2&&[b"Status".as_slice(),b"ReferenceCode",b"ErrorCode"].contains(&stack[1].as_slice())=>{
   let value=std::str::from_utf8(t.as_ref()).map_err(|_|Error::InvalidXml)?.trim();if value.len()>128||fields.insert(stack[1].clone(),value.to_owned()).is_some(){return Err(Error::InvalidSchema)}
  },
  Event::End(e)=>{if stack.pop().as_deref()!=Some(e.name().as_ref()){return Err(Error::InvalidXml)}},
  Event::Eof=>break,Event::DocType(_)=>return Err(Error::InvalidXml),Event::Empty(_)|Event::Text(_)|Event::Comment(_)|Event::Decl(_)=>{},_=>return Err(Error::InvalidXml),
 }}
 if roots!=1||!stack.is_empty(){return Err(Error::InvalidXml)}
 match fields.get(b"Status".as_slice()).map(String::as_str){
  Some("Success")=>{if fields.contains_key(b"ErrorCode".as_slice()){return Err(Error::InvalidSchema)}let reference=fields.remove(b"ReferenceCode".as_slice()).ok_or(Error::InvalidSchema)?;if reference.is_empty()||!reference.bytes().all(|b|b.is_ascii_digit()){return Err(Error::InvalidSchema)}Ok(FlexReply::Reference(reference))},
  Some("Fail")=>{if fields.contains_key(b"ReferenceCode".as_slice()){return Err(Error::InvalidSchema)}let code=fields.get(b"ErrorCode".as_slice()).ok_or(Error::InvalidSchema)?.parse::<u16>().map_err(|_|Error::InvalidSchema)?;Ok(FlexReply::Failure(code))},
  _=>Err(Error::InvalidSchema),
 }
}
pub fn month_dates(month:&str)->Result<(String,String),Error>{
 if month.len()!=7 || month.as_bytes()[4]!=b'-' || !month[..4].bytes().all(|b|b.is_ascii_digit()) || !month[5..].bytes().all(|b|b.is_ascii_digit()) {return Err(Error::InvalidMonth)}
 let year=month[..4].parse::<u16>().map_err(|_|Error::InvalidMonth)?;let number=month[5..].parse::<u8>().map_err(|_|Error::InvalidMonth)?;
 if !(1970..=9999).contains(&year) || !(1..=12).contains(&number){return Err(Error::InvalidMonth)}
 let leap=year%4==0&&(year%100!=0||year%400==0);
 let days=match number {2=>if leap{29}else{28},4|6|9|11=>30,_=>31};
 Ok((format!("{year:04}{number:02}01"),format!("{year:04}{number:02}{days:02}")))
}
pub fn inspect(raw:&[u8],month:&str,account:&str)->Result<MonthEnvelope,Error>{
 use quick_xml::{events::Event,Reader};use sha2::{Digest,Sha256};use std::collections::{BTreeSet,BTreeMap};
 let (from_date,to_date)=month_dates(month)?;
 if account.is_empty()||account.len()>128||!account.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'){return Err(Error::InvalidAccount)}
 if raw.is_empty(){return Err(Error::Empty)}if raw.len()>2*1024*1024{return Err(Error::TooLarge)}
 let text=std::str::from_utf8(raw).map_err(|_|Error::InvalidXml)?;
 let mut reader=Reader::from_str(text);let mut stack:Vec<Vec<u8>>=vec![];
 let mut roots=0;let mut wrappers=0;let mut statements=0;let mut section_names=BTreeSet::new();let mut trades=BTreeSet::new();
 loop {
  match reader.read_event().map_err(|_|Error::InvalidXml)? {
   event @ (Event::Start(_)|Event::Empty(_))=>{
    let empty=matches!(event,Event::Empty(_));let element=match event{Event::Start(e)|Event::Empty(e)=>e,_=>unreachable!()};
    let name=element.name().as_ref().to_vec();if stack.len()>=64{return Err(Error::InvalidXml)}
    let mut attrs=BTreeMap::new();for attr in element.attributes(){let attr=attr.map_err(|_|Error::InvalidXml)?;let key=attr.key.as_ref().to_vec();let value=attr.decode_and_unescape_value(reader.decoder()).map_err(|_|Error::InvalidXml)?.into_owned();if attrs.insert(key,value).is_some(){return Err(Error::InvalidXml)}}
    let get=|key:&[u8]|attrs.get(key).map(String::as_str).ok_or(Error::InvalidSchema);
    if name==b"FlexQueryResponse"&& !stack.is_empty()
      ||name==b"FlexStatements"&&stack.len()!=1
      ||name==b"FlexStatement"&&stack.len()!=2
      ||name==b"Trade"&&(stack.len()!=4||stack[3]!=b"Trades") {return Err(Error::InvalidSchema)}
    match stack.len(){
     0=>{roots+=1;if roots!=1||name!=b"FlexQueryResponse"||get(b"type")?!="AF"{return Err(Error::InvalidSchema)}},
     1=>{wrappers+=1;if wrappers!=1||name!=b"FlexStatements"||get(b"count")?!="1"{return Err(Error::InvalidSchema)}},
     2=>{
      if stack[1]!=b"FlexStatements"||name!=b"FlexStatement"{return Err(Error::InvalidSchema)}
      statements+=1;if statements!=1{return Err(Error::InvalidSchema)}
      if get(b"accountId")?!=account{return Err(Error::WrongAccount)}
      if get(b"fromDate")?!=from_date||get(b"toDate")?!=to_date{return Err(Error::WrongMonth)}
     },
     3=>{if !section_names.insert(name.clone()){return Err(Error::InvalidSchema)}},
     4 if stack[3]==b"Trades"&&name==b"Trade"=>{let id=get(b"tradeID")?;if id.is_empty()||id.len()>256||id.chars().any(char::is_control)||!trades.insert(id.to_owned()){return Err(Error::InvalidSchema)}},
     _=>{},
    }
    if !empty{stack.push(name)}
   },
   Event::End(e)=>{if stack.pop().as_deref()!=Some(e.name().as_ref()){return Err(Error::InvalidXml)}},
   Event::Text(t)=>{if !t.as_ref().iter().all(u8::is_ascii_whitespace){return Err(Error::InvalidSchema)}},
   Event::Comment(_)=>{},Event::Decl(_) if roots==0=>{},
   Event::Eof=>break,
   _=>return Err(Error::InvalidXml),
  }
 }
 if !stack.is_empty()||roots!=1||wrappers!=1||statements!=1{return Err(Error::InvalidSchema)}
 for required in [b"AccountInformation".as_slice(),b"ChangeInNAV",b"CashReport",b"Trades",b"OpenPositions",b"CashTransactions"]{
  if !section_names.contains(required){return Err(Error::InvalidSchema)}
 }
 Ok(MonthEnvelope{account:account.into(),from_date,to_date,sha256:format!("{:x}",Sha256::digest(raw)),trade_count:trades.len()})
}
