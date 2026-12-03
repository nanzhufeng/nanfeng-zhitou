//! Monthly source amounts and printed contracts, never a current-day valuation.
use super::{Allocation, Entry};
use crate::{broker_activity_pdf::{Report, NavRow, instruments::Contract}, decimal::DecimalValue as D};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Position {
    pub entry_id:String, pub symbol:String, pub currency:String,
    pub value:D, pub quantity:D, pub multiplier:D, pub contract:Option<Contract>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Source {
    pub sha256:String, pub period:String, pub nav:BTreeMap<String,NavRow>, pub positions:Vec<Position>,
}
pub fn calculate(account:&str,report:&Report)->Result<Allocation,String>{
    let date=format!("{}-01",report.period).parse::<jiff::civil::Date>().map_err(|_|"月报配置日期无效")?.last_of_month();
    let at=date.to_zoned(jiff::tz::TimeZone::UTC).map_err(|_|"月报配置日期无效")?.timestamp().as_millisecond();
    let mut entries=vec![];let mut positions=vec![];let mut issues=vec![];
    for p in &report.positions {
        let contract=crate::broker_activity_pdf::instruments::unique(report.instrument_information.as_ref(),&p.symbol,Some(p.multiplier)).cloned();
        if contract.is_none(){issues.push(format!("{}的原报合约身份缺失或有歧义，未合并集中度",p.symbol));}
        let id=format!("activity:{}:{}:{}",report.source_sha256,p.symbol,p.currency);
        let kind=match contract.as_ref().and_then(|c|c.instrument_type.as_deref()){Some("COMMON")=>"stock",Some("ETF")=>"etf",Some("ADR")=>"adr",_=>"security"};
        let value=(p.currency==report.currency).then_some(p.value);
        if value.is_none(){issues.push(format!("{}缺少原币到基准币汇率，保留原币金额",p.symbol));}
        entries.push(Entry{id:id.clone(),concentration_key:contract.as_ref().map(|c|format!("ibkr:{}",c.conid)),name:contract.as_ref().map(|c|c.description.clone()).unwrap_or_else(||p.symbol.clone()),kind:kind.into(),currency:p.currency.clone(),channel:account.into(),market:contract.as_ref().and_then(|c|c.listing_exchange.clone()),industry:None,source_date:at,disclosure_date:None,value,weight:None});
        positions.push(Position{entry_id:id,symbol:p.symbol.clone(),currency:p.currency.clone(),value:p.value,quantity:p.quantity,multiplier:p.multiplier,contract});
    }
    // The NAV table is explicitly in the report's base currency. Accruals remain
    // separate; subtracting holdings from NAV must never manufacture cash.
    for (name,row) in &report.nav {
        if name=="Total"||name=="Stock"{continue}
        entries.push(Entry{id:format!("activity:{}:nav:{}",report.source_sha256,name),concentration_key:None,name:name.clone(),kind:if name=="Cash"{"cash"}else{"accrual"}.into(),currency:report.currency.clone(),channel:account.into(),market:None,industry:None,source_date:at,disclosure_date:None,value:Some(row.closing),weight:None});
    }
    let net=report.nav.get("Total").ok_or("月报配置缺少原报净资产")?.closing;
    let cash=report.nav.get("Cash").map(|v|v.closing);
    let holdings=report.nav.get("Stock").map(|v|v.closing);
    let position_total=D::checked_sum_exact(&report.positions.iter().filter(|p|p.currency==report.currency).map(|p|p.value).collect::<Vec<_>>()).ok();
    let same_currency=report.positions.iter().all(|p|p.currency==report.currency);
    let components=D::checked_sum_exact(&report.nav.iter().filter(|(k,_)|k.as_str()!="Total").map(|(_,v)|v.closing).collect::<Vec<_>>()).ok();
    if !same_currency||position_total!=holdings {issues.push("原币持仓合计未与源报证券总值精确对齐，完整分布与集中度待补来源".into());}
    if components!=Some(net){issues.push("源报净资产与组成存在原打印差异，未调整原值".into());}
    // Keep the original allocation calculator from deriving financing from
    // negative cash. Reported totals below have their own explicit provenance.
    let mut out=super::calculate(at,&report.currency,entries,vec!["月报未单独披露融资余额，不从负现金推算融资".into()])?;
    out.net_assets=Some(net);out.cash=cash;out.holdings=holdings;out.financing=None;
    out.exposure=holdings.filter(|_|net.is_positive()).and_then(|h|super::Rat::decimal(h).div(&super::Rat::decimal(net)).and_then(|r|r.interval()).ok());
    if same_currency&&position_total==holdings&&components==Some(net) {
        let mut entries=std::mem::take(&mut out.entries);
        super::distribute(&mut out,&mut entries,net,holdings.unwrap_or("0".parse().unwrap()))?;
        out.entries=entries;
    }
    out.issues.extend(issues);out.reported_source=Some(Source{sha256:report.source_sha256.clone(),period:report.period.clone(),nav:report.nav.clone(),positions});
    Ok(out)
}
