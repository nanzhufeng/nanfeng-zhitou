//! Bounded multi-day source evidence. Independent of StandardMonth; never ledger events.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub const VERSION: &str = "ibkr-flex-multiday-evidence-v1";
pub const MAX_BYTES: usize = 32 * 1024 * 1024;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Row {
    pub section: String,
    pub kind: String,
    pub attributes: BTreeMap<String, String>,
    pub byte_start: usize,
    pub byte_end: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Day {
    pub date: String,
    pub generated_text: String,
    #[serde(default)]
    pub sections: BTreeSet<String>,
    pub rows: Vec<Row>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Report {
    pub version: String,
    pub sha256: String,
    pub account: String,
    pub days: Vec<Day>,
    pub authenticity_verified: bool,
    pub time_zone_confirmation_required: bool,
}
fn bad() -> String { "多日报表的账户、结构或日期不完整".into() }
fn day(s: &str) -> Result<String, String> {
    if s.len()!=8 || !s.bytes().all(|b|b.is_ascii_digit()) { return Err(bad()); }
    let d=format!("{}-{}-{}",&s[..4],&s[4..6],&s[6..]);
    d.parse::<jiff::civil::Date>().map_err(|_|bad())?; Ok(d)
}
/// Select exactly one explicitly supplied account; retain original bytes separately.
/// Repeated prior-day equity observations remain evidence, never extra return points.
pub fn inspect(raw: &[u8], account: &str) -> Result<Report, String> {
    use quick_xml::{events::Event, Reader};
    if raw.is_empty() || raw.len()>MAX_BYTES || !crate::broker_pdf::valid_account(account) { return Err(bad()); }
    let mut reader=Reader::from_reader(raw);
    let mut stack:Vec<String>=vec![];
    let mut days=vec![]; let mut dates=BTreeSet::new();
    let mut current:Option<(String,Day)>=None;
    let mut roots=0; let mut containers=0; let mut declared=None; let mut statements=0usize; let mut rows=0usize;
    loop {
        let start=reader.buffer_position() as usize;
        let event=reader.read_event().map_err(|_|bad())?;
        let end=reader.buffer_position() as usize;
        match event {
            ev @ (Event::Start(_)|Event::Empty(_)) => {
                let empty=matches!(ev,Event::Empty(_));
                let e=match ev {Event::Start(e)|Event::Empty(e)=>e,_=>unreachable!()};
                let name=std::str::from_utf8(e.name().as_ref()).map_err(|_|bad())?.to_owned();
                let mut attrs=BTreeMap::new();
                for a in e.attributes() {
                    let a=a.map_err(|_|bad())?;
                    let key=std::str::from_utf8(a.key.as_ref()).map_err(|_|bad())?.to_owned();
                    let value=a.decoded_and_normalized_value(quick_xml::XmlVersion::Implicit1_0,reader.decoder()).map_err(|_|bad())?.into_owned();
                    if attrs.len()>=256 || key.len()>128 || value.len()>4096 || attrs.insert(key,value).is_some() { return Err(bad()); }
                }
                match stack.len() {
                    0=>{ roots+=1; if roots!=1 || name!="FlexQueryResponse" || attrs.get("type").map(String::as_str)!=Some("AF") || empty {return Err(bad());} }
                    1=>{containers+=1; if containers!=1 || name!="FlexStatements" || empty {return Err(bad());} declared=Some(attrs.get("count").ok_or_else(bad)?.parse::<usize>().map_err(|_|bad())?);}
                    2=>{
                        if name!="FlexStatement" || empty || current.is_some() {return Err(bad());}
                        statements+=1; if statements>4096 {return Err(bad());}
                        let id=attrs.get("accountId").ok_or_else(bad)?.clone();
                        if !crate::broker_pdf::valid_account(&id) {return Err(bad());}
                        let from=day(attrs.get("fromDate").ok_or_else(bad)?)?;
                        if from!=day(attrs.get("toDate").ok_or_else(bad)?)? {return Err("多日来源须按日报表分段".into());}
                        if id==account && !dates.insert(from.clone()) {return Err("同账户存在重复日报日期".into());}
                        current=Some((id,Day{date:from,generated_text:attrs.get("whenGenerated").cloned().unwrap_or_default(),sections:BTreeSet::new(),rows:vec![]}));
                    }
                    _=>{
                        if stack.len()>5 {return Err(bad());}
                        let (id,d)=current.as_mut().ok_or_else(bad)?;
                        if stack.len()==3&&!d.sections.insert(name.clone()){return Err("同日报来源区段重复".into());}
                        if attrs.get("accountId").is_some_and(|v|v!=id) {return Err("原件来源行账户不匹配".into());}
                        if !attrs.is_empty() {
                            rows+=1; if rows>200_000 {return Err(bad());}
                            if id==account { d.rows.push(Row{section:if stack.len()==3{name.clone()}else{stack[3].clone()},kind:name.clone(),attributes:attrs,byte_start:start,byte_end:end}); }
                        }
                    }
                }
                if !empty {stack.push(name);}
            }
            Event::End(e)=>{
                let name=std::str::from_utf8(e.name().as_ref()).map_err(|_|bad())?.to_owned();
                if stack.pop().as_deref()!=Some(name.as_str()) {return Err(bad());}
                if name=="FlexStatement" {let (id,d)=current.take().ok_or_else(bad)?;if id==account {days.push(d);}}
            }
            Event::DocType(_) | Event::GeneralRef(_)=>return Err(bad()),
            Event::Text(t)=>{if !t.as_ref().iter().all(u8::is_ascii_whitespace){return Err(bad());}}
            Event::CData(_)=>return Err(bad()),
            Event::Eof=>break,
            _=>{}
        }
    }
    if roots!=1 || containers!=1 || declared!=Some(statements) || !stack.is_empty() || current.is_some() || days.is_empty() {return Err(bad());}
    days.sort_by(|a,b|a.date.cmp(&b.date));
    Ok(Report{version:VERSION.into(),sha256:crate::research::bytes_hash(raw),account:account.into(),days,authenticity_verified:false,time_zone_confirmation_required:true})
}

pub mod allocation;
pub mod amounts;
pub mod history;

pub mod recent;
