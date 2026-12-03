use crate::{
    financial_summary::{self, Report},
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    account_analysis::allocation::{self, Allocation, Entry},
    decimal::DecimalValue as D,
    fund_nav::FundNavResolution,
};
pub(super) fn funds(
    db: &EncryptedDatabase,
    owner: &str,
    report: &Report,
    accounts: &std::collections::BTreeSet<&str>,
) -> Result<Allocation, String> {
    let portfolio = report.fund_portfolio.as_ref().ok_or("资产配置范围缺失")?;
    let fx = financial_summary::fx_inputs(db, owner, &report.cursor)?;
    let mut entries = vec![];
    let mut issues = vec![];
    let at = super::valuation_time::key(&report.query,report.query.at_ms);
    let full = portfolio
        .scope
        .groups
        .iter()
        .all(|g| accounts.contains(g.account.as_str()));
    if !full {
        issues.push("所选子渠道尚无独立现金映射，配置不合并其他渠道现金".into())
    }
    for r in &portfolio.rows {
        if !accounts.contains(r.group.account.as_str()) {
            continue;
        }
        let (date, disclosure) = match r.nav {
            FundNavResolution::Official {
                nav_date_ms,
                disclosure_date_ms,
                ..
            } => (nav_date_ms, Some(disclosure_date_ms)),
            _ => (at, None),
        };
        if !r.issues.is_empty() {
            issues.push(format!("{}的估值来源尚未完整", r.group.fund_code))
        }
        let currency = r.currency.clone().unwrap_or_default();
        let value = r.value.and_then(|v| {
            financial_summary::conversion(&fx, owner, &currency, v, &report.query).amount
        });
        entries.push(Entry {
            id: r.group.id.clone(),
            concentration_key: Some(serde_json::to_string(&("fund", &r.group.catalog, &r.group.fund)).map_err(|e|e.to_string())?),
            name: r.group.fund_code.clone(),
            kind: "fund".into(),
            currency,
            channel: r.group.label.clone(),
            market: None,
            industry: None,
            source_date: if r.confirmed_shares == Some("0".parse::<D>().unwrap()) {
                at
            } else {
                date
            },
            disclosure_date: disclosure,
            value,
            weight: None,
        });
    }
    let mut security_classifications=vec![];let mut security_classification_issues=vec![];
    if full {
        let selected=report.rows.iter().map(|r|r.account.clone()).collect();
        let (mut ordinary,ordinary_issues)=super::securities_history::ordinary_entries(db,owner,report,&selected,at)?;
        let mapping=report.rows.iter().flat_map(|row|row.security_positions.iter().flatten().map(|p|(format!("{}:{}:{}",row.account,p.request.scope.catalog,p.request.scope.instrument),row.account.clone()))).collect();
        (security_classifications,security_classification_issues)=super::classification::apply_at_prefix(db,owner,&mut ordinary,&mapping,"security",at,report.query.known_ms,report.cursor.asset_classifications.unwrap_or(0))?;
        entries.extend(ordinary);issues.extend(ordinary_issues);
    }
    let accounts_map=portfolio.scope.groups.iter().filter(|g|accounts.contains(g.account.as_str())).map(|g|(g.id.clone(),g.account.clone())).collect();
    let (classification_sources,classification_issues)=super::classification::apply_at_prefix(db,owner,&mut entries,&accounts_map,"fund",at,report.query.known_ms,report.cursor.asset_classifications.unwrap_or(0))?;
    let mut allocation=allocation::calculate(at,&report.query.currency,entries,issues)?;
    allocation.classifications=classification_sources;allocation.classifications.extend(security_classifications);allocation.issues.extend(classification_issues);allocation.issues.extend(security_classification_issues);
    // Legacy reports without this cursor cannot certify any disclosure's
    // publication order. Only a fresh source may attach those facts.
    let ids=db.read(|cn|{let mut q=cn.prepare("SELECT id FROM fund_overlap_facts WHERE kind='disclosure' AND rowid<=?1 ORDER BY rowid LIMIT 2001")?;q.query_map([report.cursor.fund_disclosures.unwrap_or(0)],|r|r.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()}).map_err(|_|"穿透披露来源读取失败")?;
    if ids.len()>2000 {allocation.issues.push("穿透披露超过单次读取范围".into());return Ok(allocation)}
    let disclosures=ids.iter().map(|id|crate::fund_overlap::load_disclosure(db,id).map_err(|_|"穿透披露完整性校验失败")).collect::<Result<Vec<_>,_>>()?;
    for row in portfolio.rows.iter().filter(|r|accounts.contains(r.group.account.as_str())) {
      let eligible=disclosures.iter().filter(|d|d.fund_catalog.as_deref().unwrap_or(&d.catalog)==row.group.catalog && d.fund==row.group.fund && d.as_of_ms<=at && d.published_ms<=report.query.known_ms && d.evidence.recorded_ms<=report.query.known_ms).collect::<Vec<_>>();
      let Some(date)=eligible.iter().map(|d|d.as_of_ms).max() else{continue};let latest=eligible.iter().copied().filter(|d|d.as_of_ms==date).collect::<Vec<_>>();
      let d=latest[0];if latest.iter().any(|other|other.components!=d.components || other.coverage!=d.coverage){allocation.issues.push(format!("{}同披露日持仓存在冲突，穿透暂不合并",row.group.fund_code));continue}
      let identities=crate::securities::read_book(db,&d.catalog).map_err(|_|"穿透证券身份读取失败")?.snapshot();
      let value=allocation.entries.iter().find(|e|e.id==row.group.id).and_then(|e|e.value);
      let same_catalog=disclosures.iter().filter(|other|other.catalog==d.catalog).cloned().collect::<Vec<_>>();
      let expanded=nanfeng_core::fund_overlap::expand_disclosure(d,&identities,&same_catalog,report.query.known_ms).map_err(|_|"递归披露来源无效")?;
      let underlying=expanded.components.iter().map(|c|nanfeng_core::account_analysis::allocation::LookThroughComponent{instrument:c.instrument.clone(),name:identities.instruments.iter().find(|i|i.id==c.instrument).map(|i|i.name.clone()).unwrap_or_else(||c.instrument.clone()),weight:c.weight,value:value.zip(c.weight).and_then(|(v,w)|v.checked_mul_lossless(w).ok()),nested:false}).collect();
      let sources=expanded.disclosure_ids.iter().filter_map(|id|disclosures.iter().find(|d|&d.id==id)).map(|d|nanfeng_core::account_analysis::allocation::LookThroughSource{id:d.id.clone(),as_of_ms:d.as_of_ms,published_ms:d.published_ms,collected_ms:d.evidence.recorded_ms,source:d.evidence.source.clone()}).collect();
      allocation.lookthrough.push(nanfeng_core::account_analysis::allocation::LookThrough{underlying,sources,issues:expanded.issues,group:row.group.id.clone(),fund:row.group.fund_code.clone(),as_of_ms:d.as_of_ms,published_ms:d.published_ms,collected_ms:d.evidence.recorded_ms,source:d.evidence.source.clone(),coverage:serde_json::to_value(d.coverage).map_err(|e|e.to_string())?.as_str().unwrap_or("unknown").into(),quality:serde_json::to_value(d.quality).map_err(|e|e.to_string())?.as_str().unwrap_or("unknown").into(),components:d.components.iter().map(|c|nanfeng_core::account_analysis::allocation::LookThroughComponent{instrument:c.instrument.clone(),name:identities.instruments.iter().find(|i|i.id==c.instrument).map(|i|i.name.clone()).unwrap_or_else(||c.instrument.clone()),weight:c.nav_weight,value:value.zip(c.nav_weight).and_then(|(v,w)|v.checked_mul_lossless(w).ok()),nested:c.nested_fund.is_some()}).collect()});
    }
    Ok(allocation)
}

pub(super) fn broker(db:&crate::vault::EncryptedDatabase,owner:&str,s: &crate::ibkr_screenshot::Snapshot) -> Result<Allocation, String> {
    let day = |v: &str| {
        chrono::NaiveDate::parse_from_str(v, "%Y-%m-%d")
            .map(|v| v.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis())
            .map_err(|_| "配置来源日期无效".to_owned())
    };
    let date = s.source_date.as_deref().ok_or("持仓配置缺少来源日期")?;
    let at = day(date)?;
    let mut issues = vec![];
    let mut entries = s
        .positions
        .iter()
        .map(|p| Entry {
            id: p.symbol.clone(),
            concentration_key: None,
            name: p.name.clone(),
            kind: "security".into(),
            currency: s.currency.clone(),
            channel: s.account.clone(),
            market: None,
            industry: None,
            source_date: at,
            disclosure_date: None,
            value: p.market_value.parse().ok(),
            weight: None,
        })
        .collect::<Vec<_>>();
    if let Some(a) = &s.account_summary {
        let cash = a
            .cash_balance
            .as_ref()
            .and_then(|v| v.parse::<D>().ok())
            .or_else(|| {
                a.net_asset
                    .parse::<D>()
                    .ok()
                    .zip(
                        a.securities_value
                            .as_ref()
                            .and_then(|v| v.parse::<D>().ok()),
                    )
                    .and_then(|(net, hold)| net.checked_sub_exact(hold).ok())
            });
        let cash_date = a
            .source_date
            .as_deref()
            .and_then(|v| day(v).ok())
            .unwrap_or(-86400000);
        entries.push(Entry {
            id: "cash".into(),
            concentration_key: None,
            name: "账户净现金".into(),
            kind: "cash".into(),
            currency: s.currency.clone(),
            channel: s.account.clone(),
            market: None,
            industry: None,
            source_date: cash_date,
            disclosure_date: None,
            value: cash,
            weight: None,
        });
    } else {
        issues.push("账户摘要尚未提供同日现金与净资产".into())
    }
    let mapping=entries.iter().map(|e|(e.id.clone(),s.account.clone())).collect();
    let (classification_sources,classification_issues)=super::classification::apply(db,owner,&mut entries,&mapping,"broker",at,i64::MAX)?;
    let mut result = allocation::calculate(at, &s.currency, entries, issues)?;
    result.classifications=classification_sources;result.issues.extend(classification_issues);
    if let Some(a) = &s.account_summary {
        if result.complete {
            if result.net_assets != a.net_asset.parse::<D>().ok() {
                result.complete = false;
                result
                    .issues
                    .push("持仓和现金与同日账户净资产未核平".into());
                result.net_assets = None;
                result.exposure = None;
                for e in &mut result.entries {
                    e.weight = None
                }
                result.dimensions.clear();
            } else if let Some(value) = a.financing.as_ref().and_then(|v| v.parse::<D>().ok()) {
                result.financing = Some(value);
            }
        }
    }
    Ok(result)
}

/// Monthly NAV, positions and explicit CashReport balances remain readable even
/// when the user never imported a separate screenshot. No cash is inferred.
pub(super) fn broker_statement(month:&nanfeng_core::broker_flex_statement::StandardMonth,cash:&[nanfeng_core::broker_flex_statement::CashBalance],cash_available:bool)->Result<Allocation,String>{
 let nav=month.nav_snapshots.first().ok_or("月报净资产来源缺失")?;
 if nav.account!=month.account||nav.ending.currency!=nav.base_currency{return Err("月报配置账户或币种不一致".into())}
 let at=chrono::NaiveDate::parse_from_str(&nav.to_date,"%Y%m%d").map_err(|_|"月报配置日期无效")?.and_hms_opt(0,0,0).ok_or("月报配置日期无效")?.and_utc().timestamp_millis();
 let mut issues=vec![];if !month.unsupported_positions.is_empty(){issues.push("月报含未支持的持仓类别，配置尚未完整".into())}
 let mut entries=vec![];
 for p in &month.positions{
  if p.account!=month.account{return Err("月报持仓账户不一致".into())}
  if p.report_date!=nav.to_date{issues.push("月报持仓日期与期末不一致".into())}
  let value=(p.currency==nav.base_currency).then_some(p.position_value);
  if value.is_none(){issues.push("外币持仓缺少月报基币换算依据".into())}
  entries.push(Entry{id:p.conid.clone(),concentration_key:Some(format!("ibkr:{}",p.conid)),name:p.description.clone().unwrap_or_else(||p.symbol.clone()),kind:"security".into(),currency:p.currency.clone(),channel:month.account.clone(),market:p.listing_exchange.clone(),industry:None,source_date:at,disclosure_date:None,value,weight:None});
 }
 let known_holdings=if month.unsupported_positions.is_empty()&&entries.iter().all(|e|e.value.is_some()) {Some(D::checked_sum_exact(&entries.iter().filter_map(|e|e.value).collect::<Vec<_>>()).map_err(|_|"月报持仓金额超过精确范围")?)}else{None};
 let balance=if cash_available{cash.iter().find(|c|c.currency=="BASE_SUMMARY").or_else(||(cash.len()==1).then(||&cash[0]).filter(|c|c.currency==nav.base_currency)).map(|c|c.ending)}else{None};
 if balance.is_none(){issues.push("月报缺少可核对的基币现金余额".into())}
 let financing_known=cash_available&&cash.iter().all(|c|c.currency=="BASE_SUMMARY"||c.currency==nav.base_currency);
 if !financing_known&&balance.is_some(){issues.push("多币种现金的融资部分缺少逐币种换算依据".into())}
 entries.push(Entry{id:"cash".into(),concentration_key:None,name:"月报净现金".into(),kind:"cash".into(),currency:nav.base_currency.clone(),channel:month.account.clone(),market:None,industry:None,source_date:at,disclosure_date:None,value:balance,weight:None});
 let mut out=allocation::calculate(at,&nav.base_currency,entries,issues)?;
 if out.complete&&out.net_assets!=Some(nav.ending.amount){out.complete=false;out.issues.push("月报持仓和现金与净资产尚未核平，可能另含应计项目".into());out.exposure=None;out.top_five=None;out.dimensions.clear();for entry in &mut out.entries{entry.weight=None;}}
 // These are independently source-reported values, not inferred residuals.
 out.net_assets=Some(nav.ending.amount);out.holdings=known_holdings;out.cash=balance;
 out.financing=balance.filter(|_|financing_known).map(|v|if v.is_positive(){Ok("0".parse::<D>().unwrap())}else{"0".parse::<D>().unwrap().checked_sub_exact(v)}).transpose().map_err(|_|"月报融资金额超过精确范围")?;
 Ok(out)
}

#[cfg(test)]
mod broker_statement_allocation_tests {
 use super::*;
 fn statement()->nanfeng_core::broker_flex_statement::StandardMonth{
  let raw=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="SYN" fromDate="20261001" toDate="20261031"><AccountInformation accountId="SYN" currency="USD"/><ChangeInNAV accountId="SYN" fromDate="20261001" toDate="20261031" startingValue="80" endingValue="80"/><CashReport/><Trades/><OpenPositions><OpenPosition accountId="SYN" conid="101" symbol="MSFT" assetCategory="STK" currency="USD" reportDate="20261031" levelOfDetail="SUMMARY" side="Long" position="1" multiplier="1" markPrice="100" positionValue="100"/></OpenPositions><CashTransactions/><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
  nanfeng_core::broker_flex_statement::preview_statement(raw,"2026-10","SYN").unwrap()
 }
 fn cash(currency:&str,amount:&str)->nanfeng_core::broker_flex_statement::CashBalance{nanfeng_core::broker_flex_statement::CashBalance{currency:currency.into(),ending:amount.parse().unwrap(),settled:None}}
 #[test]fn exact_statement_assets_reach_analysis_without_screenshot(){let a=broker_statement(&statement(),&[cash("USD","-20")],true).unwrap();assert!(a.complete);assert_eq!(a.net_assets.unwrap().to_string(),"80");assert_eq!(a.holdings.unwrap().to_string(),"100");assert_eq!(a.cash.unwrap().to_string(),"-20");assert_eq!(a.financing.unwrap().to_string(),"20");assert_eq!(a.entries[0].id,"101");}
 #[test]fn missing_cash_keeps_source_nav_and_never_infers_the_residual(){let a=broker_statement(&statement(),&[],false).unwrap();assert!(!a.complete);assert_eq!(a.net_assets.unwrap().to_string(),"80");assert_eq!(a.holdings.unwrap().to_string(),"100");assert!(a.cash.is_none());assert!(a.financing.is_none());assert!(a.exposure.is_none());}
 #[test]fn foreign_position_or_cash_cannot_create_a_fake_base_value_or_financing(){let mut m=statement();m.positions[0].currency="HKD".into();let a=broker_statement(&m,&[cash("BASE_SUMMARY","-20"),cash("HKD","-200")],true).unwrap();assert!(!a.complete);assert!(a.holdings.is_none());assert!(a.financing.is_none());assert!(a.entries[0].value.is_none());assert_eq!(a.cash.unwrap().to_string(),"-20");assert_eq!(a.net_assets.unwrap().to_string(),"80");assert!(a.entries.iter().all(|e|e.weight.is_none()));}
}
