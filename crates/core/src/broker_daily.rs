//! Official PortfolioAnalyst daily evidence; never ledger facts or certified returns.
use crate::decimal::DecimalValue as D;
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,BTreeSet};
pub const VERSION:&str="ibkr-pa-daily-evidence-v1";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Point {pub date:String,pub nav:D,pub nav_text:String,pub daily_percent:Option<D>,pub daily_percent_text:String,pub cumulative_percent:Option<D>,pub cumulative_percent_text:String,pub nav_line:usize,pub daily_line:usize,pub cumulative_line:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct Report {pub version:String,pub sha256:String,pub account:String,pub currency:String,pub measure:String,pub analysis_period:String,pub points:Vec<Point>,pub authenticity_verified:bool}
fn bad()->String{"日级报表的账户、日期或原数字段不完整".into()}
fn date(s:&str,compact:bool)->Result<String,String>{
 let text=if compact {if s.len()!=8||!s.bytes().all(|c|c.is_ascii_digit()){return Err(bad())}format!("{}-{}-{}",&s[..4],&s[4..6],&s[6..])}else{let p=s.split('/').collect::<Vec<_>>();if p.len()!=3||p[2].len()!=2||p.iter().any(|s|!s.bytes().all(|b|b.is_ascii_digit())){return Err(bad())}format!("20{}-{:02}-{:02}",p[2],p[0].parse::<u8>().map_err(|_|bad())?,p[1].parse::<u8>().map_err(|_|bad())?)};
 text.parse::<jiff::civil::Date>().map_err(|_|bad())?;Ok(text)
}
fn decimal(s:&str)->Result<Option<D>,String>{if s=="-"{return Ok(None)}if s.is_empty()||s.len()>80{return Err(bad())}s.parse().map(Some).map_err(|_|bad())}
/// Strictly recognize only the account-separated Daily layout. Preserve all raw bytes elsewhere.
pub fn inspect(raw:&[u8])->Result<Report,String>{
 if raw.is_empty()||raw.len()>2*1024*1024{return Err("日级CSV超出2MiB限制".into())}
 let text=std::str::from_utf8(raw).map_err(|_|bad())?.trim_start_matches('\u{feff}');
 // Disclosure prose can contain broker-unescaped quotes. Parse only financial
 // table lines, strictly and independently, preserving original physical lines.
 let mut records=vec![];
 for (index,line) in text.lines().enumerate(){if ["Introduction,","Allocation by Asset Class,","Time Period Performance Statistics,","Cumulative Performance Statistics,"].iter().any(|p|line.starts_with(p)) {let mut one=crate::broker_csv::records(line.as_bytes())?;if one.len()!=1{return Err(bad())}one[0].line=index+1;records.extend(one);}}

 let relevant=BTreeSet::from(["Introduction","Allocation by Asset Class","Time Period Performance Statistics","Cumulative Performance Statistics"]);
 let mut headers:BTreeMap<String,Vec<String>>=BTreeMap::new();let mut tables:BTreeMap<String,Vec<(usize,BTreeMap<String,String>)>>=BTreeMap::new();
 for record in records{let f=record.fields;if f.len()<2||!relevant.contains(f[0].as_str()){continue}match f[1].as_str(){
 "Header"=>{if f.len()<3||headers.contains_key(&f[0])||f[2..].iter().collect::<BTreeSet<_>>().len()!=f.len()-2{return Err(bad())}headers.insert(f[0].clone(),f[2..].to_vec());},
 "Data"=>{let h=headers.get(&f[0]).ok_or_else(bad)?;if h.len()!=f.len()-2{return Err(bad())}tables.entry(f[0].clone()).or_default().push((record.line,h.iter().cloned().zip(f[2..].iter().cloned()).collect()));},_=>{}}}
 let intro=tables.get("Introduction").filter(|v|v.len()==1).and_then(|v|v.first()).ok_or_else(bad)?;
 let get=|key:&str|intro.1.get(key).cloned().ok_or_else(bad);
 let account=get("Account")?;let currency=get("BaseCurrency")?;let measure=get("PerformanceMeasure")?;let analysis_period=get("AnalysisPeriod")?;
 if !crate::broker_pdf::valid_account(&account)||currency.len()!=3||!currency.bytes().all(|b|b.is_ascii_uppercase())||!matches!(measure.as_str(),"TWR"|"MWR")||!analysis_period.ends_with(" (Daily)"){return Err(bad())}
 let rates=|section:&str|->Result<BTreeMap<String,(usize,String,Option<D>)>,String>{let rows=tables.get(section).ok_or_else(bad)?;let mut out=BTreeMap::new();let mut last=None;for (line,row)in rows{if row.get("Account")!=Some(&account){return Err(bad())}let day=date(row.get("Date").ok_or_else(bad)?,false)?;if last.as_ref().is_some_and(|old|old>=&day){return Err(bad())}last=Some(day.clone());let text=row.get("Total").ok_or_else(bad)?.clone();let value=decimal(&text)?;if out.insert(day,(*line,text,value)).is_some(){return Err(bad())}}Ok(out)};
 let daily=rates("Time Period Performance Statistics")?;let cumulative=rates("Cumulative Performance Statistics")?;
 let rows=tables.get("Allocation by Asset Class").ok_or_else(bad)?;if rows.is_empty()||rows.len()>10000||rows.len()!=daily.len()||rows.len()!=cumulative.len(){return Err(bad())}
 let mut points=vec![];let mut last=None;
 for (line,row)in rows{let day=date(row.get("Date").ok_or_else(bad)?,true)?;if last.as_ref().is_some_and(|old|old>=&day){return Err(bad())}last=Some(day.clone());let nav_text=row.get("NAV").ok_or_else(bad)?.clone();let nav=decimal(&nav_text)?.ok_or_else(bad)?;let (daily_line,daily_percent_text,daily_percent)=daily.get(&day).ok_or_else(bad)?.clone();let(cumulative_line,cumulative_percent_text,cumulative_percent)=cumulative.get(&day).ok_or_else(bad)?.clone();points.push(Point{date:day,nav,nav_text,daily_percent,daily_percent_text,cumulative_percent,cumulative_percent_text,nav_line:*line,daily_line,cumulative_line});}
 Ok(Report{version:VERSION.into(),sha256:crate::research::bytes_hash(raw),account,currency,measure,analysis_period,points,authenticity_verified:false})
}

pub mod analysis;
