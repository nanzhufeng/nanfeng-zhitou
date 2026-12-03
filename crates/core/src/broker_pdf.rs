//! Read-only Activity PDF inspection. Template matching never authenticates a broker.
use serde::{Deserialize,Serialize};
use lopdf::{Document,LoadOptions,Object};
pub const PARSER_VERSION:&str="lopdf-0.45.0-ibkr-activity-bounded-v1";
pub const MAX_BYTES:usize=2*1024*1024;
const MAX_TEXT:usize=200*1024;
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Classification{Matched,AccountMismatch,PeriodMismatch,Unrecognized,UnsafeOrUnsupported}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct TextPage{pub page:u32,pub text:String}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inspection{pub sha256:String,pub parser_version:String,pub classification:Classification,pub recognized_account:Option<String>,pub recognized_period:Option<String>,pub page_count:u32,pub template_matched:bool,pub authenticity_verified:bool,pub text:String,#[serde(default)]pub text_pages:Vec<TextPage>}
fn bad()->String{"BROKER_PDF_INVALID_OR_LIMIT".into()}
fn active(o:&Object,depth:usize)->bool{
 if depth>32{return true}
 match o{
  Object::Array(a)=>a.len()>4096||a.iter().any(|o|active(o,depth+1)),
  Object::Dictionary(d)=>d.len()>4096||d.iter().any(|(k,v)|[b"JavaScript".as_slice(),b"JS",b"AA",b"OpenAction",b"Launch",b"EmbeddedFiles",b"EmbeddedFile",b"XFA",b"RichMedia",b"AcroForm"].contains(&k.as_slice())||matches!(v,Object::Name(n) if [b"JavaScript".as_slice(),b"Launch",b"SubmitForm",b"ImportData",b"GoToR",b"EmbeddedFile"].contains(&n.as_slice()))||active(v,depth+1)),
  Object::Stream(s)=>active(&Object::Dictionary(s.dict.clone()),depth+1),
  Object::String(s,_)=>s.len()>MAX_TEXT,
  _=>false
 }
}
pub fn valid_account(value:&str)->bool{value.len()>=2&&value.len()<=128&&value.bytes().all(|c|c.is_ascii_alphanumeric()||b"_-".contains(&c))}
fn account_from(text:&str)->Option<String>{
 let mut accounts=std::collections::BTreeSet::new();
 for (at,_) in text.match_indices("Account"){
  if at>2000||!(at==0||text[..at].chars().next_back().is_some_and(char::is_whitespace)||text[..at].ends_with("Activity Statement")){continue}
  let tail=text[at+7..].trim_start_matches(|c:char|c.is_whitespace()||c==':'||c=='#');
  let digits=tail.bytes().skip(1).take(32).take_while(u8::is_ascii_digit).count();
  if !(2..=31).contains(&digits){continue}
  let rest=&tail[digits+1..];let boundary=rest.is_empty()||rest.chars().next().is_some_and(char::is_whitespace)||["Statement Period","Account Alias","Base Currency","Name:","Type:"].iter().any(|v|rest.starts_with(v));
  if boundary&&tail.as_bytes().first().is_some_and(|c|matches!(c,b'U'|b'F'|b'I')){accounts.insert(tail[..digits+1].to_string());}
 }
 (accounts.len()==1).then(||accounts.into_iter().next()).flatten()
}
fn date(text:&str)->Option<(i32,u32,u32)>{
 let t=text.trim();
 if t.len()==10&&t.as_bytes()[4]==b'-'&&t.as_bytes()[7]==b'-'{return Some((t[..4].parse().ok()?,t[5..7].parse().ok()?,t[8..].parse().ok()?))}
 let words:Vec<_>=t.split_whitespace().collect();if words.len()!=3{return None}
 let month=["January","February","March","April","May","June","July","August","September","October","November","December"].iter().position(|m|m.eq_ignore_ascii_case(words[0]))? as u32+1;
 Some((words[2].parse().ok()?,month,words[1].trim_end_matches(',').parse().ok()?))
}
fn period_from(text:&str)->Option<String>{
 let mut periods=std::collections::BTreeSet::new();
 // PDF text operators may concatenate physically separated lines. Consume exact
 // date prefixes rather than assuming extraction preserves display line breaks.
 let mut starts:Vec<usize>=text.match_indices("Statement Period").filter(|(i,_)|*i<=2000).map(|(i,_)|i+16).collect();
 starts.extend(text.match_indices("Activity Statement").filter(|(i,_)|*i<=512).map(|(i,_)|i+18));
 if starts.len()>512{return None}
 for start in starts{
  let tail=text[start..].trim_start_matches(|c:char|c.is_whitespace()||c==':');let end=tail.char_indices().nth(120).map(|(i,_)|i).unwrap_or(tail.len());let tail=&tail[..end];
  let first=if tail.len()>=10&&tail.as_bytes()[4]==b'-'&&tail.as_bytes()[7]==b'-'{tail.get(..10)}else{tail.find(',').and_then(|comma|{let rest=tail[comma+1..].trim_start();let count=tail.len()-rest.len()+4;tail.get(..count)})};
  let Some(a)=first else{continue};let rest=tail[a.len()..].trim_start();
  let Some(rest)=rest.strip_prefix('-').or_else(||rest.strip_prefix('–'))else{continue};let rest=rest.trim_start();
  let second=if rest.len()>=10&&rest.as_bytes()[4]==b'-'&&rest.as_bytes()[7]==b'-'{rest.get(..10)}else{rest.find(',').and_then(|comma|{let after=rest[comma+1..].trim_start();rest.get(..rest.len()-after.len()+4)})};
  if let Some(b)=second{if let (Some((year,month,1)),Some((end_year,end_month,last)))=(date(a),date(b)){
   let candidate=format!("{year:04}-{month:02}");
   if year==end_year&&month==end_month{if let Ok((_,end))=crate::broker_flex_month::month_dates(&candidate){
    if end.ends_with(&format!("{last:02}")){periods.insert(candidate);}
   }}
  }}
 }
 (periods.len()==1).then(||periods.into_iter().next()).flatten()
}
pub fn inspect(raw:&[u8],expected_account:&str,expected_period:&str)->Result<Inspection,String>{
 if raw.is_empty()||raw.len()>MAX_BYTES||!raw.starts_with(b"%PDF-")||!valid_account(expected_account)||crate::broker_flex_month::month_dates(expected_period).is_err(){return Err(bad())}
 // Bound eagerly expanded xref/object streams before handing bytes to the loader.
 if raw.windows(6).filter(|s|*s==b"stream").count()>32{return Err(bad())}
 let mut result=Inspection{sha256:crate::research::bytes_hash(raw),parser_version:PARSER_VERSION.into(),classification:Classification::UnsafeOrUnsupported,recognized_account:None,recognized_period:None,page_count:0,template_matched:false,authenticity_verified:false,text:String::new(),text_pages:vec![]};
 let options=LoadOptions{strict:true,max_decompressed_size:Some(2*1024*1024),..Default::default()};
 let Ok(doc)=Document::load_mem_with_options(raw,options)else{return Ok(result)};
 if doc.is_encrypted()||doc.objects.len()>4096||doc.objects.values().any(|o|active(o,0)){return Ok(result)}
 let pages=doc.get_pages();if pages.is_empty()||pages.len()>64{return Ok(result)}
 for id in pages.values(){let Ok(page)=doc.get_object(*id).and_then(Object::as_dict)else{return Ok(result)};
  if let Ok(Object::Array(boxes))=page.get(b"MediaBox"){if boxes.len()!=4||boxes.iter().any(|n|n.as_float().map(|v|!v.is_finite()||v.abs()>16384.0).unwrap_or(true)){return Ok(result)}}
 }
 let numbers:Vec<_>=pages.keys().copied().collect();
 let Ok(text)=doc.extract_text_with_limit(&numbers,200*1024)else{return Ok(result)};
 if text.len()>MAX_TEXT||text.contains('\0'){return Ok(result)}
 let mut text_pages=Vec::new();let mut page_text_bytes=0usize;
 for page in &numbers{let Ok(text)=doc.extract_text_with_limit(&[*page],MAX_TEXT)else{return Ok(result)};page_text_bytes=page_text_bytes.saturating_add(text.len());if page_text_bytes>MAX_TEXT||text.contains('\0'){return Ok(result)}text_pages.push(TextPage{page:*page,text});}
 result.text_pages=text_pages;
 result.page_count=pages.len() as u32;
 result.template_matched=text.contains("Interactive Brokers")&&text.contains("Activity Statement");
 result.recognized_account=account_from(&text);result.recognized_period=period_from(&text);
 result.classification=if !result.template_matched||result.recognized_account.is_none()||result.recognized_period.is_none(){Classification::Unrecognized}else if result.recognized_account.as_deref()!=Some(expected_account){Classification::AccountMismatch}else if result.recognized_period.as_deref()!=Some(expected_period){Classification::PeriodMismatch}else{Classification::Matched};
 result.text=text;Ok(result)
}
