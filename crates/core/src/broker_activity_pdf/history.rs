//! Source rows only. No execution identities, UTC conversion or journal facts.
use super::{number, symbol};
use crate::{broker_pdf::Inspection, decimal::DecimalValue as D};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    pub sha256: String,
    pub page: u32,
    pub line: usize,
    pub end_line: usize,
    pub raw_lines: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trade {
    pub category: String,
    pub currency: String,
    pub symbol: String,
    pub date_time_as_printed: String,
    pub reported_time_zone: Option<String>,
    pub quantity: D,
    pub trade_price: D,
    pub close_price: Option<D>,
    pub proceeds: D,
    pub commission: D,
    pub basis: Option<D>,
    pub realized_profit: Option<D>,
    pub mtm_profit: D,
    pub codes: String,
    pub source: Origin,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cash {
    pub section: String,
    pub currency: String,
    pub date_as_printed: String,
    pub description_as_printed: String,
    pub amount: D,
    pub source: Origin,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Unreadable {
    pub section: String,
    pub reason: String,
    pub source: Origin,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct History {
    pub version: String,
    pub trades: Vec<Trade>,
    pub cash: Vec<Cash>,
    pub unreadable: Vec<Unreadable>,
}
fn date(s: &str) -> bool { s.len() == 10 && s.parse::<jiff::civil::Date>().is_ok() }
fn date_like(s: &str) -> bool { s.len() >= 10 && s.as_bytes()[..4].iter().all(u8::is_ascii_digit) && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-' }
fn time(s: &str) -> bool {
    s.split_once(',').is_some_and(|(d,t)| date(d) && t.trim().parse::<jiff::civil::Time>().is_ok())
}
fn currency(s: &str) -> bool { s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase()) }
fn cash_section(s: &str) -> bool {
    matches!(s, "Withholding Tax" | "Dividends" | "Fees" | "Deposits & Withdrawals" | "Interest")
}
pub(super) fn section(s: &str) -> bool {
    cash_section(s) || matches!(s, "Account Information" | "Net Asset Value" | "Change in NAV" | "Mark-to-Market Performance Summary" | "Realized & Unrealized Performance Summary" | "Cash Report" | "Open Positions" | "Forex Balances" | "Trades" | "Change in Dividend Accruals" | "Interest Accruals" | "Financial Instrument Information" | "Codes" | "Notes/Legal Notes")
}
pub(super) fn read(frozen: &Inspection) -> History {
    let mut out = History {version: "ibkr-activity-history-evidence-v1".into(), trades: vec![], cash: vec![], unreadable: vec![]};
    let zone = frozen.text.lines().any(|s| s.trim() == "Trade execution times are displayed in Eastern Time.").then(|| "Eastern Time".to_owned());
    let (mut table, mut category, mut unit) = (String::new(), String::new(), String::new());
    for page in &frozen.text_pages {
        let raw: Vec<_> = page.text.lines().collect();
        let origin = |a: usize, z: usize| Origin {sha256: frozen.sha256.clone(), page: page.page, line: a+1, end_line: z, raw_lines: raw[a..z].iter().map(|s| (*s).to_owned()).collect()};
        let mut i = 0;
        while i < raw.len() {
            let t = raw[i].trim();
            if section(t) {
                if table != t { unit.clear(); category.clear(); }
                table = t.into();
                // A cash summary elsewhere in the report is never a dated table.
                if cash_section(t) && !raw[i+1..].iter().find(|s| !s.trim().is_empty()).is_some_and(|s| s.trim() == "Date") {table.clear();}
                i += 1; continue;
            }
            if table == "Trades" && matches!(t, "Stocks" | "Forex") {category=t.into();unit.clear();i+=1;continue;}
            let next = raw.get(i+1).map(|s|s.trim()).unwrap_or("");
            if currency(t) && (cash_section(&table) || (table == "Trades" && !date_like(next))) {unit=t.into();i+=1;continue;}
            if table == "Trades" && symbol(t) && date_like(next) {
                let end=(i+11).min(raw.len());
                let fields = raw.get(i+2..i+10);
                let values=fields.and_then(|v| v.iter().enumerate().map(|(j,s)| {
                    if category == "Forex" && matches!(j,2|5|6) && s.trim().is_empty() {Some(None)} else {number(s.trim()).map(Some)}
                }).collect::<Option<Vec<_>>>());
                if let Some(v)=values.filter(|_|time(next) && !unit.is_empty() && matches!(category.as_str(),"Stocks"|"Forex") && raw.get(i+10).is_some_and(|s|!s.trim().is_empty() && !section(s.trim()))) {
                    out.trades.push(Trade{category:category.clone(),currency:unit.clone(),symbol:t.into(),date_time_as_printed:next.into(),reported_time_zone:zone.clone(),quantity:v[0].unwrap(),trade_price:v[1].unwrap(),close_price:v[2],proceeds:v[3].unwrap(),commission:v[4].unwrap(),basis:v[5],realized_profit:v[6],mtm_profit:v[7].unwrap(),codes:raw[i+10].trim().into(),source:origin(i,i+11)});
                    i+=11;continue;
                }
                out.unreadable.push(Unreadable{section:table.clone(),reason:"交易来源行字段或币种不完整，未作为成交解释".into(),source:origin(i,end)});
            } else if cash_section(&table) && date_like(t) {
                let mut end=i+1;
                // Descriptions may wrap, but dates, headers and totals terminate a row.
                while end<raw.len() && end<i+10 && !date_like(raw[end].trim()) && !section(raw[end].trim()) && !raw[end].trim().starts_with("Total") && number(raw[end].trim()).is_none() {end+=1;}
                let amount=raw.get(end).and_then(|s|number(s.trim()));
                if let Some(amount)=amount.filter(|_|date(t) && !unit.is_empty() && end>i+1) {
                    out.cash.push(Cash{section:table.clone(),currency:unit.clone(),date_as_printed:t.into(),description_as_printed:raw[i+1..end].join("\n"),amount,source:origin(i,end+1)});
                    i=end+1;continue;
                }
                out.unreadable.push(Unreadable{section:table.clone(),reason:"现金来源行字段或币种不完整，未作为现金事件解释".into(),source:origin(i,end.max(i+1))});
            }
            i+=1;
        }
    }
    out
}
