//! Printed contract evidence, independent of the monthly binding protocol.
use super::{history::{Origin, Unreadable}, number, symbol};
use crate::{broker_pdf::Inspection, decimal::DecimalValue as D};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contract {
    pub symbol: String,
    pub description: String,
    pub conid: String,
    pub security_id: Option<String>,
    pub underlying: Option<String>,
    pub listing_exchange: Option<String>,
    pub multiplier: D,
    pub instrument_type: Option<String>,
    pub source: Origin,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Information {
    pub version: String,
    pub rows: Vec<Contract>,
    pub unreadable: Vec<Unreadable>,
}
fn optional(s: &str) -> Option<String> {
    (!s.is_empty() && s != "--").then(|| s.to_owned())
}
fn id(s: &str) -> bool { !s.is_empty() && s.len() <= 24 && s.bytes().all(|c|c.is_ascii_digit()) && s.bytes().any(|c|c!=b'0') }
fn header(s: &str) -> bool { matches!(s,"Symbol"|"Description"|"Conid"|"Security ID"|"Underlying"|"Listing Exch"|"Multiplier"|"Type"|"Code"|"Stocks") }
pub(super) fn read(frozen: &Inspection) -> Information {
    let mut out=Information{version:"ibkr-activity-instrument-evidence-v1".into(),rows:vec![],unreadable:vec![]};
    let (mut active,mut stocks)=(false,false);
    for page in &frozen.text_pages {
        let raw:Vec<_>=page.text.lines().collect();
        let origin=|a:usize,z:usize|Origin{sha256:frozen.sha256.clone(),page:page.page,line:a+1,end_line:z,raw_lines:raw[a..z].iter().map(|s|(*s).into()).collect()};
        let mut i=0;
        while i<raw.len() {
            let t=raw[i].trim();
            if t=="Financial Instrument Information" {active=true;i+=1;continue}
            if super::history::section(t) {active=false;stocks=false;i+=1;continue}
            if active&&t=="Stocks" {stocks=true;i+=1;continue}
            if !active||!stocks||!symbol(t)||header(t) {i+=1;continue}
            // Description may wrap. Conid is a printed numeric cell, never inferred from a ticker.
            let conid=(i+2..(i+7).min(raw.len())).find(|&j|id(raw[j].trim()));
            if let Some(c)=conid {
                let end=c+6;
                if end<=raw.len() && raw[i+1..c].iter().all(|s|!header(s.trim())&&!super::history::section(s.trim())) {
                    let fields:Vec<_>=raw[c..end].iter().map(|s|s.trim()).collect();
                    if let Some(multiplier)=number(fields[4]).filter(|v|v.is_positive()) {
                        if fields[5].is_empty()||fields[5]=="--"||fields[5].bytes().all(|b|b.is_ascii_uppercase()||b==b' ') {
                            out.rows.push(Contract{symbol:t.into(),description:raw[i+1..c].join("\n"),conid:fields[0].into(),security_id:optional(fields[1]),underlying:optional(fields[2]),listing_exchange:optional(fields[3]),multiplier,instrument_type:optional(fields[5]),source:origin(i,end)});
                            i=end;continue;
                        }
                    }
                }
            }
            let end=(i+8).min(raw.len());
            out.unreadable.push(Unreadable{section:"Financial Instrument Information".into(),reason:"合约资料字段不完整，未用于证券身份或分类".into(),source:origin(i,end)});
            i=end;
        }
    }
    out
}

/// A source match, never a canonical instrument or permission to edit it.
pub fn unique<'a>(info:Option<&'a Information>,symbol:&str,multiplier:Option<D>)->Option<&'a Contract>{
    let mut rows=info.into_iter().flat_map(|i|&i.rows).filter(|c|c.symbol==symbol&&multiplier.is_none_or(|m|c.multiplier==m));
    let first=rows.next()?;
    rows.next().is_none().then_some(first)
}
pub fn category(contract:&Contract)->&'static str {
    match contract.instrument_type.as_deref(){Some("COMMON")=>"STK",Some("ETF")=>"ETF",Some("ADR")=>"ADR",_=>"SECURITY"}
}
