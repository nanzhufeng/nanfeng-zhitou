//! Versioned, read-only source positions. No writes to trade or position facts.
use crate::{broker_csv::{self, records, Record}, decimal::DecimalValue};
use serde::{Deserialize, Serialize};
pub const VERSION: &str = "ibkr-open-positions-flex-csv-v1";
pub const ACTIVITY_VERSION: &str = "ibkr-chinese-activity-positions-csv-v1";
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HoldingRow {
    pub line: usize,
    pub account: String,
    pub currency: String,
    pub asset_class: String,
    pub symbol: String,
    pub conid: String,
    pub report_date: String,
    pub quantity: Option<DecimalValue>,
    pub cost: Option<DecimalValue>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HoldingDocument {
    pub version: String,
    pub rows: Vec<HoldingRow>,
    pub issues: Vec<String>,
}
pub fn parse(raw: &[u8]) -> Result<HoldingDocument, String> {
    let rows = records(raw)?;
    if broker_csv::parse(raw)?.version == broker_csv::ACTIVITY_V5 {
        return parse_activity(&rows);
    }
    let mut doc = HoldingDocument {
        version: VERSION.into(),
        rows: vec![],
        issues: vec![],
    };
    let header = &rows.first().ok_or("持仓文件为空")?.fields;
    let required = [
        "ClientAccountID",
        "CurrencyPrimary",
        "AssetClass",
        "Symbol",
        "Conid",
        "ReportDate",
        "Quantity",
        "CostBasisMoney",
        "LevelOfDetail",
    ];
    if required
        .iter()
        .any(|name| header.iter().filter(|v| v.as_str() == *name).count() != 1)
    {
        return Err("持仓Flex必需字段缺失或重复".into());
    }
    let col = |name: &str| header.iter().position(|v| v == name).unwrap();
    for r in rows.iter().skip(1) {
        if r.fields == *header {
            continue;
        }
        if r.fields.len() != header.len() {
            doc.issues.push(format!("第{}行列数错误", r.line));
            continue;
        }
        let val = |n: &str| r.fields[col(n)].trim().to_string();
        let mut issues = vec![];
        if val("LevelOfDetail") != "SUMMARY" {
            issues.push("非汇总持仓；LOT不能与SUMMARY混算".into());
        }
        if !matches!(val("AssetClass").as_str(), "STK" | "ETF") {
            issues.push("不支持的持仓资产类别".into());
        }
        if [
            "ClientAccountID",
            "CurrencyPrimary",
            "Symbol",
            "Conid",
            "ReportDate",
        ]
        .iter()
        .any(|n| val(n).is_empty())
        {
            issues.push("来源身份或日期缺失".into());
        }
        let quantity = val("Quantity").parse::<DecimalValue>().ok();
        if quantity.is_none() {
            issues.push("数量无效".into());
        }
        let cost = val("CostBasisMoney").parse::<DecimalValue>().ok();
        doc.rows.push(HoldingRow {
            line: r.line,
            account: val("ClientAccountID"),
            currency: val("CurrencyPrimary"),
            asset_class: val("AssetClass"),
            symbol: val("Symbol"),
            conid: val("Conid"),
            report_date: val("ReportDate"),
            quantity,
            cost,
            issues,
        });
    }
    if doc.rows.is_empty() {
        doc.issues
            .push("文件无持仓行；不能自动推定任何账户为空仓".into());
    }
    Ok(doc)
}
fn activity_date(value: &str) -> Option<String> {
    let (month_name, rest) = value.split_once(' ')?;
    let (day, year) = rest.split_once(", ")?;
    let month = ["一月", "二月", "三月", "四月", "五月", "六月", "七月", "八月", "九月", "十月", "十一月", "十二月"]
        .iter().position(|name| *name == month_name)? + 1;
    let day = day.parse::<u8>().ok()?;
    let year = year.parse::<u16>().ok()?;
    if !(1970..=9999).contains(&year) { return None; }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if day == 0 || day > month_days[month - 1] { return None; }
    Some(format!("{year:04}{month:02}{day:02}"))
}
fn activity_period_end(value: &str) -> Option<String> {
    let (start, end) = value.split_once(" - ")?;
    let start = activity_date(start)?;
    let end = activity_date(end)?;
    (start <= end).then_some(end)
}
fn activity_account(rows: &[Record]) -> Option<String> {
    let accounts: Vec<&str> = rows.iter()
        .filter(|row| row.fields.first().is_some_and(|value| value == "账户信息")
            && row.fields.get(1).is_some_and(|value| value == "Data")
            && row.fields.get(2).is_some_and(|value| value == "账户"))
        .filter_map(|row| row.fields.get(3).map(String::as_str))
        .filter(|value| !value.trim().is_empty() && value.len() <= 100 && !value.chars().any(char::is_control))
        .collect();
    if accounts.len() == 1 { Some(accounts[0].into()) } else { None }
}
fn activity_report_date(rows: &[Record]) -> Option<String> {
    let periods: Vec<Option<String>> = rows.iter()
        .filter(|row| row.fields.first().is_some_and(|value| value == "Statement")
            && row.fields.get(1).is_some_and(|value| value == "Data")
            && row.fields.get(2).is_some_and(|value| value == "Period"))
        .map(|row| row.fields.get(3).and_then(|value| activity_period_end(value)))
        .collect();
    if periods.len() == 1 { periods.into_iter().next().flatten() } else { None }
}
pub fn activity_scope(raw: &[u8]) -> Result<(String, String), String> {
    let rows = records(raw)?;
    let account = activity_account(&rows).ok_or("活动报表账户信息缺少唯一账户")?;
    let report_date = activity_report_date(&rows).ok_or("活动报表 Statement Period 缺少可识别的唯一结束日期")?;
    Ok((account, report_date))
}
/// Historical receipts verify their immutable source account without reopening a
/// previously accepted statement period for any new import or comparison.
pub fn activity_source_account(raw: &[u8]) -> Result<String, String> {
    let rows = records(raw)?;
    activity_account(&rows).ok_or("活动报表账户信息缺少唯一账户".into())
}
fn parse_activity(rows: &[Record]) -> Result<HoldingDocument, String> {
    let account = activity_account(rows).unwrap_or_default();
    let report_date = activity_report_date(rows).unwrap_or_default();
    let mut doc = HoldingDocument { version: ACTIVITY_VERSION.into(), rows: vec![], issues: vec![
        "中文活动报表未提供逐行合约编号；仅按本人明确映射比较报表数量，整体结果保持未知，不把来源持仓当作已确认账本持仓。".into(),
    ] };
    if account.is_empty() { doc.issues.push("账户信息缺少唯一账户；不能映射来源范围".into()); }
    if report_date.is_empty() { doc.issues.push("Statement Period 缺少可识别的唯一结束日期；不能建立截止快照".into()); }
    let mut columns: Option<[usize; 5]> = None;
    for row in rows.iter().filter(|row| row.fields.first().is_some_and(|value| value == "未平仓持仓")) {
        match row.fields.get(1).map(String::as_str) {
            Some("Header") => {
                let col = |name: &str| row.fields.iter().position(|value| value == name);
                columns = match (col("DataDiscriminator"), col("资产分类"), col("货币"), col("代码"), col("数量")) {
                    (Some(kind), Some(asset), Some(currency), Some(symbol), Some(quantity)) => Some([kind, asset, currency, symbol, quantity]),
                    _ => None,
                };
                if columns.is_none() { doc.issues.push(format!("第{}行未平仓持仓表头缺少必要字段", row.line)); }
            }
            Some("Data") => {
                let Some([kind, asset, currency, symbol, quantity]) = columns else {
                    doc.issues.push(format!("第{}行未平仓持仓没有可用表头", row.line));
                    continue;
                };
                let val = |index: usize| row.fields.get(index).map(String::as_str).unwrap_or("").trim();
                let mut issues = vec![];
                if val(kind) != "Summary" { issues.push("非汇总持仓不能与汇总行混算".into()); }
                let asset_class = match val(asset) {
                    "股票" => "STK",
                    "ETF" => "ETF",
                    _ => { issues.push("不支持的持仓资产类别".into()); "" },
                };
                if account.is_empty() || report_date.is_empty() || val(currency).is_empty() || val(symbol).is_empty() {
                    issues.push("来源账户、日期、币种或证券代码缺失".into());
                }
                let parsed_quantity = val(quantity).parse::<DecimalValue>().ok();
                if parsed_quantity.is_none() { issues.push("数量无效".into()); }
                doc.rows.push(HoldingRow {
                    line: row.line, account: account.clone(), currency: val(currency).into(), asset_class: asset_class.into(),
                    symbol: val(symbol).into(), conid: String::new(), report_date: report_date.clone(),
                    quantity: parsed_quantity, cost: None, issues,
                });
            }
            _ => {}
        }
    }
    if doc.rows.is_empty() { doc.issues.push("报表无可识别未平仓持仓行；不能推定空仓".into()); }
    Ok(doc)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chinese_activity_positions_are_source_rows_not_ledger_facts() {
        let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"九月 1, 2026 - 九月 12, 2026\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n未平仓持仓,Header,DataDiscriminator,资产分类,货币,代码,数量,成本基础\n未平仓持仓,Data,Summary,股票,USD,ABC,2,201\n";
        let doc = parse(raw.as_bytes()).unwrap();
        assert_eq!(doc.version, "ibkr-chinese-activity-positions-csv-v1");
        assert_eq!(doc.rows.len(), 1);
        assert_eq!(doc.rows[0].account, "U_SYN");
        assert_eq!(doc.rows[0].report_date, "20260912");
        assert_eq!(doc.rows[0].quantity.unwrap().to_string(), "2");
        assert!(doc.issues.iter().any(|issue| issue.contains("合约编号")));
    }
    #[test]
    fn activity_with_multiple_period_fields_cannot_claim_a_cutoff() {
        let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"九月 1, 2026 - 九月 12, 2026\"\nStatement,Data,Period,invalid\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n未平仓持仓,Header,DataDiscriminator,资产分类,货币,代码,数量\n未平仓持仓,Data,Summary,股票,USD,ABC,2\n";
        let doc = parse(raw.as_bytes()).unwrap();
        assert!(doc.issues.iter().any(|issue| issue.contains("结束日期")));
        assert!(doc.rows[0].report_date.is_empty());
    }
    #[test]
    fn activity_scope_rejects_impossible_or_reversed_statement_periods() {
        let source = |period: &str| format!("Statement,Header,Field,Value\nStatement,Data,Period,\"{period}\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n未平仓持仓,Header,DataDiscriminator,资产分类,货币,代码,数量\n未平仓持仓,Data,Summary,股票,USD,ABC,2\n");
        for period in [
            "二月 1, 2026 - 二月 29, 2026",
            "二月 30, 2024 - 三月 1, 2024",
            "九月 13, 2026 - 九月 12, 2026",
        ] {
            let raw = source(period);
            assert!(activity_scope(raw.as_bytes()).is_err(), "invalid period accepted: {period}");
            assert_eq!(activity_source_account(raw.as_bytes()).unwrap(), "U_SYN", "old source ownership must remain readable");
            let doc = parse(raw.as_bytes()).unwrap();
            assert!(doc.rows[0].report_date.is_empty(), "invalid holding cutoff accepted: {period}");
        }
        assert_eq!(activity_scope(source("二月 1, 2024 - 二月 29, 2024").as_bytes()).unwrap(), ("U_SYN".into(), "20240229".into()));
    }
    #[test]
    #[ignore = "requires the previously authorized local sample; never part of routine CI"]
    fn authorized_activity_sample_has_ten_readonly_position_rows() {
        use sha2::{Digest, Sha256};
        let directory = std::env::var("NANFENG_IBKR_ACTIVITY_SAMPLE_DIR").expect("set the authorized sample directory");
        let expected = "c4f88523f1bdcbf4b0466406eb544bdd90571753accd12806b7ae78229a06bc6";
        let raw = std::fs::read_dir(directory).unwrap().filter_map(Result::ok)
            .filter(|entry| entry.metadata().is_ok_and(|metadata| metadata.is_file() && metadata.len() == 60352))
            .filter_map(|entry| std::fs::read(entry.path()).ok())
            .find(|bytes| format!("{:x}", Sha256::digest(bytes)) == expected)
            .expect("authorized sample hash was not found");
        let doc = parse(&raw).unwrap();
        assert_eq!(doc.version, ACTIVITY_VERSION);
        assert_eq!(doc.rows.len(), 10);
        assert!(doc.rows.iter().all(|row| !row.account.is_empty() && row.report_date.len() == 8 && row.quantity.is_some() && row.cost.is_none()));
        assert!(doc.issues.iter().any(|issue| issue.contains("合约编号")));
    }
    #[test]
    fn explicit_fields_do_not_drop_bad_or_lot_rows() {
        let raw=b"Symbol,ClientAccountID,CurrencyPrimary,AssetClass,Conid,ReportDate,Quantity,CostBasisMoney,LevelOfDetail\nAAPL,U_SYN,USD,STK,123,20260903,2,201,SUMMARY\n0700,U_SYN,HKD,STK,456,20260903,bad,3005,LOT\n";
        let d = parse(raw).unwrap();
        assert_eq!(d.rows.len(), 2);
        assert!(d.rows[0].issues.is_empty());
        assert_eq!(d.rows[1].issues.len(), 2);
        assert_eq!(d.rows[1].line, 3);
    }
}
