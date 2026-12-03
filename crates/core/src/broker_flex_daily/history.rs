//! Source-owned execution/cash history. No ledger events or inferred security P&L.
use super::{amounts::Evidence, Report, Row};
use crate::{account_analysis::activity::Profit, decimal::DecimalValue as D};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const VERSION: &str = "ibkr-flex-security-history-v1";
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Contract {
    pub date: String,
    pub conid: String,
    pub symbol: String,
    pub description: String,
    pub currency: String,
    pub asset_category: String,
    pub sub_category: String,
    pub multiplier: D,
    pub security_id: Option<String>,
    pub security_id_type: Option<String>,
    pub row: Evidence,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record { pub date: String, pub row: Evidence, pub issues: Vec<String> }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Security {
    pub version: String, pub sha256: String, pub contracts: Vec<Contract>,
    pub executions: Vec<Record>, pub cash: Vec<Record>, pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct History {
    pub version: String, pub sha256: String, pub dates: Vec<String>,
    pub unlinked_executions: Vec<Record>, pub unlinked_cash: Vec<Record>,
}
fn text<'a>(r: &'a Row, key: &str) -> Option<&'a str> {
    r.attributes.get(key).filter(|v| !v.is_empty()).map(String::as_str)
}
fn contract(r: &Row, date: &str) -> Option<Contract> {
    let conid = text(r, "conid")?;
    let currency = text(r, "currency")?;
    let multiplier: D = text(r, "multiplier")?.parse().ok()?;
    if conid.len() > 24 || !conid.bytes().all(|b| b.is_ascii_digit())
        || !conid.bytes().any(|b| b != b'0') || !multiplier.is_positive()
        || currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase())
        || text(r, "assetCategory")? != "STK" { return None; }
    let sub = text(r, "subCategory")?;
    if !["COMMON", "ETF", "ADR"].contains(&sub) { return None; }
    Some(Contract {
        date: date.into(), conid: conid.into(), symbol: text(r, "symbol")?.into(),
        description: text(r, "description").unwrap_or(text(r, "symbol")?).into(),
        currency: currency.into(), asset_category: "STK".into(), sub_category: sub.into(),
        multiplier, security_id: text(r, "securityID").map(str::to_owned),
        security_id_type: text(r, "securityIDType").map(str::to_owned), row: r.into(),
    })
}
fn key(c: &Contract) -> String {
    serde_json::json!([c.conid,c.asset_category,c.sub_category,c.multiplier,c.currency,c.security_id,c.security_id_type]).to_string()
}
fn matches_record(c: &Contract, r: &Row) -> bool {
    text(r,"conid") == Some(c.conid.as_str()) && text(r,"symbol") == Some(c.symbol.as_str())
        && text(r,"assetCategory") == Some(c.asset_category.as_str())
        && text(r,"subCategory") == Some(c.sub_category.as_str())
        && text(r,"currency") == Some(c.currency.as_str())
        && text(r,"multiplier").and_then(|s|s.parse::<D>().ok()) == Some(c.multiplier)
        && text(r,"securityID") == c.security_id.as_deref()
        && text(r,"securityIDType") == c.security_id_type.as_deref()
}
fn matches_month(c: &Contract, p: &Profit) -> bool {
    !p.activity_instruments.is_empty() && p.activity_instruments.iter().all(|m|
        m.conid == c.conid && m.multiplier == c.multiplier
        && m.instrument_type.as_deref() == Some(c.sub_category.as_str())
        && m.security_id == c.security_id)
}
fn new_profit(c: &Contract) -> Profit {
    Profit {
        conid: format!("flex:contract:{}", key(c)), symbol: c.symbol.clone(), name: c.description.clone(),
        currency: c.currency.clone(), category: match c.sub_category.as_str(){"ETF"=>"ETF","ADR"=>"ADR",_=>"STK"}.into(),
        profit_basis: "reported_execution".into(), closed: false, profit: None, realized: None,
        unrealized_change: None, dividends: None, fees: None, taxes: None, value: None,
        quantity: None, capital: None, purchases: None, rate: None, records: vec![],
        issues: vec!["原报执行与现金记录；尚未认证完整逐笔盈亏、累计收益或期末持仓".into()],
        activity_instruments: vec![], activity_trade_sources: vec![], flex_history: None,
    }
}
/// Keep monthly MTM rows intact. Attach exact source contracts, adding evidence-only
/// securities where no unique monthly identity exists. PA dates remain the only range.
pub fn apply(report: &Report, account: &str, dates: &[String], rows: &mut Vec<Profit>) -> Result<History, String> {
    if report.version != super::VERSION || report.authenticity_verified || report.account != account
        || dates.len() > 4096 || dates.iter().any(|d| d.parse::<jiff::civil::Date>().is_err()) {
        return Err("Flex证券历史来源账户、版本或日期无效".into());
    }
    let selected: BTreeSet<_> = dates.iter().collect();
    if selected.len() != dates.len() { return Err("Flex证券历史日期重复".into()); }
    rows.retain(|p|p.profit_basis != "reported_execution");
    for row in rows.iter_mut() { row.flex_history = None; }
    let mut history = History { version: VERSION.into(), sha256: report.sha256.clone(), dates: vec![],
        unlinked_executions: vec![], unlinked_cash: vec![] };
    // Count against the entire selected original, so repeated IDs outside a UI
    // subrange still retain their revision/duplicate warning.
    let mut ids = BTreeMap::new();
    for r in report.days.iter().flat_map(|d|&d.rows) {
        let fields: &[&str] = if r.section=="Trades" && text(r,"levelOfDetail")==Some("EXECUTION") { &["tradeID","ibExecID"] }
            else if r.section=="CashTransactions" { &["transactionID"] } else { &[] };
        for k in fields { if let Some(id)=text(r,k) { *ids.entry((r.section.as_str(),*k,id)).or_insert(0usize)+=1; } }
    }
    let mut groups: BTreeMap<String, Security> = BTreeMap::new();
    for day in report.days.iter().filter(|d|selected.contains(&d.date)) {
        history.dates.push(day.date.clone());
        let contracts=day.rows.iter().filter(|r|r.section=="SecuritiesInfo"&&r.kind=="SecurityInfo")
            .filter_map(|r|contract(r,&day.date)).collect::<Vec<_>>();
        for r in &day.rows {
            let execution=r.section=="Trades"&&r.kind=="Trade"&&text(r,"levelOfDetail")==Some("EXECUTION");
            let cash=r.section=="CashTransactions"&&r.kind=="CashTransaction";
            if !execution && !cash { continue; }
            let mut record=Record{date:day.date.clone(),row:r.into(),issues:vec![]};
            if text(r,"reportDate")!=Some(day.date.replace('-',"").as_str()) {
                record.issues.push("原报告日期与日报段不一致，保留原文".into());
            }
            let fields: &[&str]=if execution { &["tradeID","ibExecID"] } else { &["transactionID"] };
            if fields.iter().any(|k|text(r,k).is_none_or(|id|ids.get(&(r.section.as_str(),*k,id))!=Some(&1))) {
                record.issues.push("原ID缺失或重复，修订关系尚未核对".into());
            }
            // All cancellation, pairing and revision attributes remain verbatim.
            // They are never netted or treated as new financial events here.
            let matched=contracts.iter().filter(|c|matches_record(c,r)).collect::<Vec<_>>();
            let same_conid=day.rows.iter().filter(|c|c.section=="SecuritiesInfo"&&c.kind=="SecurityInfo"&&text(r,"conid")==text(c,"conid")&&text(r,"currency")==text(c,"currency")).count();
            let unique=(matched.len()==1&&same_conid==1&&record.issues.is_empty()).then(||matched[0]);
            if let Some(c)=unique {
                let group=groups.entry(key(c)).or_insert_with(||Security {version:VERSION.into(),sha256:report.sha256.clone(),contracts:vec![],executions:vec![],cash:vec![],issues:vec!["执行、现金与月度MTM分别保留；FIFO原报值不作为本软件认证累计收益。时刻及各日期保持原报含义。".into()]});
                if !group.contracts.iter().any(|p|p.date==c.date&&p.row.byte_start==c.row.byte_start) {group.contracts.push(c.clone());}
                if execution {group.executions.push(record)} else {group.cash.push(record)}
            } else {
                record.issues.push(if text(r,"assetCategory")==Some("CASH") {"外汇执行，不作为股票交易"} else {"未找到唯一一致的同日证券合约；不按代码或摘要猜归属"}.into());
                if execution {history.unlinked_executions.push(record)} else {history.unlinked_cash.push(record)}
            }
        }
    }
    // A monthly base-currency row cannot choose between multiple otherwise
    // matching source identities (for example differing trading currencies).
    let month_owners=rows.iter().map(|p|groups.values().filter(|g|
        g.contracts.last().is_some_and(|c|matches_month(c,p))).count()).collect::<Vec<_>>();
    for (_,group) in groups {
        let c=group.contracts.last().unwrap();
        let matches=rows.iter().enumerate().filter(|(i,p)|month_owners.get(*i)==Some(&1)&&matches_month(c,p)).map(|(i,_)|i).collect::<Vec<_>>();
        if matches.len()==1 && rows[matches[0]].flex_history.is_none() {
            rows[matches[0]].flex_history=Some(group);
        } else {
            let mut p=new_profit(c);p.flex_history=Some(group);rows.push(p);
        }
    }
    Ok(history)
}
