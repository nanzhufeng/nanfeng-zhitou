//! Broker-shaped activity CSV v2. This parser never writes or calculates money.
use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};
pub const VERSION: &str = "nanfeng-exchange-csv-v2";
pub const ACTIVITY_V1: &str = "ibkr-activity-statement-csv-v1";
pub const ACTIVITY_V2: &str = "ibkr-activity-statement-csv-v2";
pub const ACTIVITY_V3: &str = "ibkr-activity-statement-csv-v3";
pub const ACTIVITY_V4: &str = "ibkr-activity-statement-csv-v4";
pub const ACTIVITY_V5: &str = "ibkr-activity-statement-csv-v5";
pub const FLEX_V1: &str = "ibkr-trade-confirmation-flex-csv-v1";
pub const FLEX_V2: &str = "ibkr-trade-confirmation-flex-csv-v2";
pub const FLEX_V3: &str = "ibkr-trade-confirmation-flex-csv-v3";
pub const HEADER: [&str; 12] = [
    "Reference",
    "Symbol",
    "Exchange",
    "Currency",
    "Side",
    "Quantity",
    "Price",
    "Fee",
    "Tax",
    "TradeUTC",
    "SettlementUTC",
    "Description",
];
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub line: usize,
    pub fields: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TradeRow {
    pub line: usize,
    pub source_account: String,
    pub source_asset_class: String,
    pub reference: String,
    pub symbol: String,
    pub venue: String,
    pub currency: String,
    pub side: String,
    pub quantity: String,
    pub price: String,
    pub fee: String,
    pub tax: String,
    pub trade_utc: String,
    pub settlement_utc: String,
    pub description: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BalanceRow {
    pub line: usize,
    pub currency: String,
    pub as_of_utc: String,
    pub closing: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivitySectionSummary {
    pub name: String,
    pub first_line: usize,
    pub header_rows: usize,
    pub order_rows: usize,
    pub data_rows: usize,
    pub subtotal_rows: usize,
    pub total_rows: usize,
    pub other_rows: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub order_aggregate_rows: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityPositionSourceRow {
    pub line: usize,
    pub asset_class: String,
    pub currency: String,
    pub symbol: String,
    pub quantity: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivitySettledCashSourceRow {
    pub line: usize,
    pub currency: String,
    pub total: String,
    pub securities: String,
    pub futures: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityCashFlowSourceRow {
    pub line: usize,
    pub currency: String,
    pub settlement_date: String,
    pub description: String,
    pub amount: String,
}
fn is_zero(value: &usize) -> bool { *value == 0 }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    pub version: String,
    pub rows: Vec<TradeRow>,
    pub balances: Vec<BalanceRow>,
    pub subtotal_lines: Vec<usize>,
    pub issues: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activity_sections: Vec<ActivitySectionSummary>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activity_positions: Vec<ActivityPositionSourceRow>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub activity_position_unreadable_rows: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activity_settled_cash: Vec<ActivitySettledCashSourceRow>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub activity_settled_cash_unreadable_rows: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activity_cash_flows: Vec<ActivityCashFlowSourceRow>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub activity_cash_flow_summary_rows: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub activity_cash_flow_unreadable_rows: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activity_cash_flow_summary_lines: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activity_cash_flow_unreadable_lines: Vec<usize>,
}
pub fn records(raw: &[u8]) -> Result<Vec<Record>, String> {
    if raw.len() > 2 * 1024 * 1024 {
        return Err("CSV超出2MiB限制".into());
    }
    let text = std::str::from_utf8(raw)
        .map_err(|_| "只支持UTF-8 CSV")?
        .trim_start_matches('\u{feff}');
    let mut chars = text.chars().peekable();
    let mut quoted = false;
    let mut closed = false;
    let mut field = String::new();
    let mut row = vec![];
    let mut out = vec![];
    let mut line = 1;
    let mut start = 1;
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                    closed = true;
                }
            } else {
                field.push(c);
                if c == '\n' {
                    line += 1;
                }
            }
            continue;
        }
        match c {
            '"' if field.is_empty() && !closed => quoted = true,
            ',' => {
                row.push(std::mem::take(&mut field));
                closed = false;
            }
            '\r' | '\n' => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                if row.iter().any(|s| !s.is_empty()) {
                    out.push(Record {
                        line: start,
                        fields: std::mem::take(&mut row),
                    });
                } else {
                    row.clear();
                }
                line += 1;
                start = line;
                closed = false;
            }
            _ if closed || c == '"' => return Err(format!("第{line}行引号格式错误")),
            _ => field.push(c),
        }
    }
    if quoted {
        return Err("CSV引号未闭合".into());
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        out.push(Record {
            line: start,
            fields: row,
        });
    }
    if out.len() > 1024 {
        return Err("CSV超过1024记录限制".into());
    }
    Ok(out)
}
pub fn parse(raw: &[u8]) -> Result<Document, String> {
    parse_inner(raw, None)
}
// Archived Flex and activity inventories must replay with their original parser semantics.
// New imports always use parse(), including stricter source classification.
pub fn replay(raw: &[u8], archived_version: &str) -> Result<Document, String> {
    if matches!(archived_version, FLEX_V1 | FLEX_V2 | ACTIVITY_V1 | ACTIVITY_V2 | ACTIVITY_V3 | ACTIVITY_V4) {
        parse_inner(raw, Some(archived_version))
    } else {
        parse(raw)
    }
}
fn parse_inner(raw: &[u8], archived_version: Option<&str>) -> Result<Document, String> {
    let records = records(raw)?;
    if let Some(version @ (ACTIVITY_V1 | ACTIVITY_V2 | ACTIVITY_V3 | ACTIVITY_V4)) = archived_version {
        if !is_ibkr_chinese_activity(&records, version) { return Err("旧版活动报表归档格式与原文不符".into()); }
        return Ok(activity_inventory(&records, version));
    }
    if is_ibkr_chinese_activity(&records, ACTIVITY_V5) {
        if archived_version.is_some() { return Err("旧版 Flex 归档格式与原文不符".into()); }
        return Ok(activity_inventory(&records, ACTIVITY_V5));
    }
    if records.first().is_some_and(|r| {
        r.fields.iter().any(|s| s == "ClientAccountID")
            && r.fields.iter().any(|s| s == "CurrencyPrimary")
            && r.fields.iter().any(|s| s == "Buy/Sell" || s == "Date/Time")
    }) {
        return flex(records, archived_version.unwrap_or(FLEX_V3));
    }
    if archived_version.is_some() { return Err("旧版 Flex 归档格式与原文不符".into()); }
    let mut d = Document {
        version: VERSION.into(),
        rows: vec![],
        balances: vec![],
        subtotal_lines: vec![],
        issues: vec![],
        activity_sections: vec![],
        activity_positions: vec![],
        activity_position_unreadable_rows: 0,
        activity_settled_cash: vec![],
        activity_settled_cash_unreadable_rows: 0,
        activity_cash_flows: vec![],
        activity_cash_flow_summary_rows: 0,
        activity_cash_flow_unreadable_rows: 0,
        activity_cash_flow_summary_lines: vec![],
        activity_cash_flow_unreadable_lines: vec![],
    };
    let mut header = false;
    let mut balance_header = false;
    for r in records {
        let f = &r.fields;
        match (f.first().map(String::as_str), f.get(1).map(String::as_str)) {
            (Some("Trades"), Some("Header")) => {
                header = f.len() == 14 && f[2..].iter().map(String::as_str).eq(HEADER);
                if !header {
                    d.issues.push(format!("第{}行交易表头不支持", r.line));
                }
            }
            (Some("Trades"), Some("SubTotal")) => d.subtotal_lines.push(r.line),
            (Some("Trades"), Some("Data")) if header && f.len() == 14 => {
                let v = TradeRow {
                    line: r.line,
                    source_account: String::new(),
                    source_asset_class: String::new(),
                    reference: f[2].clone(),
                    symbol: f[3].clone(),
                    venue: f[4].clone(),
                    currency: f[5].clone(),
                    side: f[6].to_lowercase(),
                    quantity: f[7].clone(),
                    price: f[8].clone(),
                    fee: f[9].clone(),
                    tax: f[10].clone(),
                    trade_utc: f[11].clone(),
                    settlement_utc: f[12].clone(),
                    description: f[13].clone(),
                };
                if [&v.reference, &v.symbol, &v.venue, &v.currency]
                    .iter()
                    .any(|s| {
                        s.trim().is_empty() || s.len() > 100 || s.chars().any(char::is_control)
                    })
                {
                    d.issues
                        .push(format!("第{}行缺少明确证券/币种/引用", r.line));
                }
                d.rows.push(v);
            }
            (Some("CashReport"), Some("Header")) => {
                balance_header = f.iter().skip(2).map(String::as_str).eq([
                    "Currency",
                    "AsOfUTC",
                    "ClosingCash",
                ]);
                if !balance_header {
                    d.issues.push(format!("第{}行余额表头不支持", r.line));
                }
            }
            (Some("CashReport"), Some("Data")) if balance_header && f.len() == 5 => {
                d.balances.push(BalanceRow {
                    line: r.line,
                    currency: f[2].clone(),
                    as_of_utc: f[3].clone(),
                    closing: f[4].clone(),
                });
            }
            (Some("CashReport"), Some("Data")) => {
                d.issues.push(format!("第{}行缺少合法余额表头或字段数量不匹配", r.line));
            }
            _ => d
                .issues
                .push(format!("第{}行分节/记录格式不支持，未导入", r.line)),
        }
    }
    if d.rows.is_empty() {
        d.issues.push("文件没有受支持的交易行".into());
    }
    Ok(d)
}
fn is_activity_section(name: &str, version: &str) -> bool {
    matches!(name, "交易" | "未平仓持仓" | "存取款" | "费用" | "股息" | "代扣税" | "利息" | "金融产品信息" | "现金报告" | "净资产" | "表现总结")
        || version != ACTIVITY_V1 && matches!(name,
            "存款和取款" | "净资产值" | "净资产值变更" | "已实现和未实现的表现总结"
            | "按市值计算的表现总结" | "外汇结余" | "应计利息" | "应计股息的变化"
            | "账户信息" | "代码")
}
fn is_ibkr_chinese_activity(records: &[Record], version: &str) -> bool {
    let headers: std::collections::BTreeSet<_> = records.iter()
        .filter(|r| r.fields.get(1).is_some_and(|value| value == "Header"))
        .filter_map(|r| r.fields.first().map(String::as_str))
        .filter(|name| is_activity_section(name, version))
        .collect();
    headers.contains("交易") && headers.len() >= 2
}
fn activity_inventory(records: &[Record], version: &str) -> Document {
    let mut sections: BTreeMap<String, ActivitySectionSummary> = BTreeMap::new();
    let mut positions = vec![];
    let mut unreadable_positions = 0;
    let mut position_columns: Option<[usize; 4]> = None;
    let mut settled_cash = vec![];
    let mut unreadable_settled_cash = 0;
    let mut settled_cash_header = false;
    let mut cash_flow_header = false;
    let mut cash_flows = vec![];
    let mut cash_flow_summary_rows = 0;
    let mut cash_flow_unreadable_rows = 0;
    let mut cash_flow_summary_lines = vec![];
    let mut cash_flow_unreadable_lines = vec![];
    for record in records {
        let Some(name) = record.fields.first() else { continue };
        if !is_activity_section(name, version) { continue; }
        let entry = sections.entry(name.clone()).or_insert_with(|| ActivitySectionSummary {
            name: name.clone(), first_line: record.line, header_rows: 0, order_rows: 0,
            data_rows: 0, subtotal_rows: 0, total_rows: 0, other_rows: 0, order_aggregate_rows: 0,
        });
        match record.fields.get(1).map(String::as_str) {
            Some("Header") => {
                entry.header_rows += 1;
                if matches!(version, ACTIVITY_V3 | ACTIVITY_V4 | ACTIVITY_V5) && name == "未平仓持仓" {
                    let index = |column: &str| record.fields.iter().position(|value| value == column);
                    position_columns = match (index("资产分类"), index("货币"), index("代码"), index("数量")) {
                        (Some(asset), Some(currency), Some(symbol), Some(quantity)) => Some([asset, currency, symbol, quantity]),
                        _ => None,
                    };
                }
                if matches!(version, ACTIVITY_V4 | ACTIVITY_V5) && name == "现金报告" {
                    settled_cash_header = record.fields.get(2..7).is_some_and(|columns| {
                        columns.iter().map(String::as_str).eq(["货币总结", "货币", "总数", "证券", "期货"])
                    });
                }
                if version == ACTIVITY_V5 && name == "存款和取款" {
                    cash_flow_header = record.fields.get(2..6).is_some_and(|columns| {
                        columns.iter().map(String::as_str).eq(["货币", "结算日期", "描述", "金额"])
                    });
                }
            }
            Some("Order") => entry.order_rows += 1,
            Some("Data") => {
                entry.data_rows += 1;
                if version != ACTIVITY_V1 && name == "交易" && record.fields.get(2).is_some_and(|value| value == "Order") {
                    entry.order_aggregate_rows += 1;
                }
                if matches!(version, ACTIVITY_V3 | ACTIVITY_V4 | ACTIVITY_V5) && name == "未平仓持仓" {
                    if let Some([asset, currency, symbol, quantity]) = position_columns {
                        let fields = [asset, currency, symbol, quantity].map(|index| record.fields.get(index).map(String::as_str).unwrap_or(""));
                        if fields.iter().all(|value| !value.trim().is_empty() && value.len() <= 100 && !value.chars().any(char::is_control)) {
                            positions.push(ActivityPositionSourceRow {
                                line: record.line, asset_class: fields[0].into(), currency: fields[1].into(),
                                symbol: fields[2].into(), quantity: fields[3].into(),
                            });
                        } else { unreadable_positions += 1; }
                    } else { unreadable_positions += 1; }
                }
                if matches!(version, ACTIVITY_V4 | ACTIVITY_V5) && name == "现金报告" && record.fields.get(2).is_some_and(|value| value == "期末已结算现金") {
                    let fields = &record.fields;
                    let currency = fields.get(3).map(String::as_str).unwrap_or("");
                    if currency == "基础货币总结" { continue; }
                    let amounts = [4, 5, 6].map(|index| fields.get(index).map(String::as_str).unwrap_or(""));
                    if settled_cash_header && currency.len() == 3 && currency.bytes().all(|byte| byte.is_ascii_uppercase())
                        && amounts.iter().all(|value| value.parse::<crate::decimal::DecimalValue>().is_ok()) {
                        settled_cash.push(ActivitySettledCashSourceRow {
                            line: record.line, currency: currency.into(), total: amounts[0].into(),
                            securities: amounts[1].into(), futures: amounts[2].into(),
                        });
                    } else { unreadable_settled_cash += 1; }
                }
                if version == ACTIVITY_V5 && name == "存款和取款" {
                    let fields = &record.fields;
                    let currency = fields.get(2).map(String::as_str).unwrap_or("");
                    let date = fields.get(3).map(String::as_str).unwrap_or("");
                    let description = fields.get(4).map(String::as_str).unwrap_or("");
                    let amount = fields.get(5).map(String::as_str).unwrap_or("");
                    let currency_code = currency.len() == 3 && currency.bytes().all(|byte| byte.is_ascii_uppercase());
                    let amount_valid = amount.parse::<crate::decimal::DecimalValue>().is_ok();
                    if cash_flow_header && fields.len() == 6 && !date.is_empty() && currency_code
                        && crate::market_sessions::valid_date(date) && amount_valid
                        && !description.trim().is_empty() && description.len() <= 1024
                        && !description.chars().any(char::is_control)
                    {
                        cash_flows.push(ActivityCashFlowSourceRow { line:record.line, currency:currency.into(),
                            settlement_date:date.into(), description:description.into(), amount:amount.into() });
                    } else if cash_flow_header && fields.len() == 6 && date.is_empty() && !currency_code
                        && description.is_empty() && amount_valid && !currency.is_empty() && currency.len() <= 32
                    {
                        cash_flow_summary_rows += 1;
                        cash_flow_summary_lines.push(record.line);
                    } else {
                        cash_flow_unreadable_rows += 1;
                        cash_flow_unreadable_lines.push(record.line);
                    }
                }
            }
            Some("SubTotal") => entry.subtotal_rows += 1,
            Some("Total") => entry.total_rows += 1,
            _ => entry.other_rows += 1,
        }
    }
    Document {
        version: version.into(), rows: vec![], balances: vec![], subtotal_lines: vec![],
        issues: vec![if version == ACTIVITY_V1 {
            "IBKR中文活动报表已按分节只读归档；Order 是聚合订单，持仓和现金段是不同视图。尚无逐行候选、时间/费税及对账确认合同，不能确认入账。"
        } else {
            "IBKR中文活动报表已按分节只读归档；交易段 Data 行中的 Order 是聚合订单，不是带独立成交 ID 的执行。持仓、现金及表现段各有独立口径；尚不能确认入账。"
        }.into()],
        activity_sections: sections.into_values().collect(),
        activity_positions: positions,
        activity_position_unreadable_rows: unreadable_positions,
        activity_settled_cash: settled_cash,
        activity_settled_cash_unreadable_rows: unreadable_settled_cash,
        activity_cash_flows: cash_flows,
        activity_cash_flow_summary_rows: cash_flow_summary_rows,
        activity_cash_flow_unreadable_rows: cash_flow_unreadable_rows,
        activity_cash_flow_summary_lines: cash_flow_summary_lines,
        activity_cash_flow_unreadable_lines: cash_flow_unreadable_lines,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_deposit_details_are_source_candidates_not_summary_cash_events() {
        let raw = "交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,2026-01-02,入金,100.00\n存款和取款,Data,总计,,,100.00\n存款和取款,Data,USD,2026-02-29,错误日期,2\n存款和取款,Data,USD,2026-03-02,出金,-25\n";
        let parsed = parse(raw.as_bytes()).unwrap();
        assert_eq!(parsed.version, ACTIVITY_V5);
        assert_eq!(parsed.activity_cash_flows.len(), 2);
        assert_eq!((parsed.activity_cash_flows[0].line, parsed.activity_cash_flows[0].settlement_date.as_str(), parsed.activity_cash_flows[0].currency.as_str(), parsed.activity_cash_flows[0].amount.as_str()), (4, "2026-01-02", "USD", "100.00"));
        assert_eq!((parsed.activity_cash_flows[1].line, parsed.activity_cash_flows[1].amount.as_str()), (7, "-25"));
        assert_eq!(parsed.activity_cash_flow_summary_rows, 1);
        assert_eq!(parsed.activity_cash_flow_unreadable_rows, 1);
        assert_eq!(parsed.activity_cash_flow_summary_lines, vec![5]);
        assert_eq!(parsed.activity_cash_flow_unreadable_lines, vec![6]);
        assert!(parsed.rows.is_empty() && parsed.balances.is_empty(), "read-only source candidates cannot be posted as trades or cash");
        let old = replay(raw.as_bytes(), ACTIVITY_V4).unwrap();
        assert_eq!(old.version, ACTIVITY_V4);
        assert!(!serde_json::to_string(&old).unwrap().contains("activity_cash_flows"));
    }
    #[test]
    fn activity_cash_report_exposes_only_original_currency_settled_snapshot_rows() {
        let raw = "交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n现金报告,Header,货币总结,货币,总数,证券,期货,\n现金报告,Data,期末已结算现金,基础货币总结,300,300,0,\n现金报告,Data,期末已结算现金,HKD,100,100,0,\n现金报告,Data,期末已结算现金,USD,200,200,0,\n现金报告,Data,期末已结算现金,EUR,not-a-number,0,0,\n现金报告,Data,期末现金,USD,210,210,0,\n";
        let parsed = parse(raw.as_bytes()).unwrap();
        assert_eq!(parsed.version, ACTIVITY_V5);
        assert!(parsed.rows.is_empty() && parsed.balances.is_empty());
        assert_eq!(parsed.activity_settled_cash.len(), 2);
        assert_eq!(parsed.activity_settled_cash_unreadable_rows, 1);
        assert_eq!((parsed.activity_settled_cash[0].line, parsed.activity_settled_cash[0].currency.as_str(), parsed.activity_settled_cash[0].total.as_str()), (5,"HKD","100"));
        assert_eq!((parsed.activity_settled_cash[1].line, parsed.activity_settled_cash[1].currency.as_str(), parsed.activity_settled_cash[1].total.as_str()), (6,"USD","200"));
        let old = replay(raw.as_bytes(), ACTIVITY_V3).unwrap();
        assert_eq!(old.version, ACTIVITY_V3);
        assert!(!serde_json::to_string(&old).unwrap().contains("activity_settled_cash"));
    }
    #[test]
    fn ibkr_chinese_activity_statement_is_a_readonly_section_inventory() {
        let raw = "\u{feff}报表,Header,字段\n交易,Header,层级,代码,代码,数量\n交易,Order,Order,AAPL,X,2\n交易,SubTotal,USD,2\n未平仓持仓,Header,层级,代码,数量\n未平仓持仓,Data,Summary,AAPL,2\n存取款,Header,层级,币种,金额\n存取款,Data,Detail,USD,100\n";
        let parsed = parse(raw.as_bytes()).unwrap();
        assert_eq!(parsed.version, ACTIVITY_V5);
        assert!(parsed.rows.is_empty(), "Order aggregates and positions are not executions");
        assert!(parsed.balances.is_empty(), "cash sections are not confirmed cash events");
        assert_eq!(parsed.activity_sections.iter().find(|s| s.name == "交易").unwrap().order_rows, 1);
        assert_eq!(parsed.activity_sections.iter().find(|s| s.name == "未平仓持仓").unwrap().data_rows, 1);
        assert_eq!(parsed.issues.len(), 1, "one actionable boundary replaces hundreds of generic row errors");
        assert!(parsed.issues[0].contains("不能确认入账"));
    }
    #[test]
    fn activity_position_source_preview_is_not_a_ledger_position() {
        let raw = "交易,Header,DataDiscriminator,资产分类,货币,代码,日期/时间,数量\n交易,Data,Order,股票,USD,ABC,2026-01-01,2\n未平仓持仓,Header,DataDiscriminator,资产分类,货币,代码,数量\n未平仓持仓,Data,Summary,股票,USD,ABC,2\n未平仓持仓,Data,Summary,股票,USD,XYZ,3\n";
        let parsed = parse(raw.as_bytes()).unwrap();
        assert_eq!(parsed.version, ACTIVITY_V5);
        assert_eq!(parsed.activity_positions.len(), 2);
        assert_eq!(parsed.activity_positions[0].symbol, "ABC");
        assert_eq!(parsed.activity_positions[0].quantity, "2");
        assert_eq!(parsed.activity_positions[0].line, 4);
        assert!(parsed.rows.is_empty(), "source positions must not become trades");
        assert!(parsed.balances.is_empty(), "source positions must not become cash");
        assert!(replay(raw.as_bytes(), ACTIVITY_V1).unwrap().activity_positions.is_empty(), "historic v1 archive keeps its original inventory shape");
        let old_v2 = replay(raw.as_bytes(), ACTIVITY_V2).unwrap();
        assert_eq!(old_v2.version, ACTIVITY_V2);
        assert!(old_v2.activity_positions.is_empty());
        assert!(!serde_json::to_string(&old_v2).unwrap().contains("activity_positions"));
    }
    #[test]
    fn actual_activity_shapes_keep_aggregate_data_rows_separate_from_cash_and_replay_v1() {
        let raw = "交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,AAPL\n交易,Data,Order,外汇,USD,USD.JPY\n未平仓持仓,Header,DataDiscriminator,代码,数量\n未平仓持仓,Data,Summary,AAPL,2\n存款和取款,Header,货币,金额\n存款和取款,Data,USD,100\n";
        let current = parse(raw.as_bytes()).unwrap();
        assert_eq!(current.version, ACTIVITY_V5);
        assert!(current.rows.is_empty());
        assert!(current.balances.is_empty());
        let trade = current.activity_sections.iter().find(|section| section.name == "交易").unwrap();
        assert_eq!(trade.data_rows, 2);
        assert_eq!(trade.order_aggregate_rows, 2);
        assert_eq!(current.activity_sections.iter().find(|section| section.name == "存款和取款").unwrap().data_rows, 1);
        let old = replay(raw.as_bytes(), ACTIVITY_V1).unwrap();
        assert_eq!(old.version, ACTIVITY_V1);
        assert!(old.activity_sections.iter().all(|section| section.name != "存款和取款"));
        assert!(!serde_json::to_string(&old).unwrap().contains("order_aggregate_rows"));
    }
    #[test]
    #[ignore = "requires the previously authorized, locally retained IBKR sample; never part of routine CI"]
    fn authorized_activity_sample_matches_anonymized_section_contract() {
        use sha2::{Digest, Sha256};
        let directory = std::env::var("NANFENG_IBKR_ACTIVITY_SAMPLE_DIR").expect("set the authorized sample directory");
        let expected = "c4f88523f1bdcbf4b0466406eb544bdd90571753accd12806b7ae78229a06bc6";
        let raw = std::fs::read_dir(directory).unwrap().filter_map(Result::ok)
            .filter(|entry| entry.metadata().is_ok_and(|metadata| metadata.is_file() && metadata.len() == 60352))
            .filter_map(|entry| std::fs::read(entry.path()).ok())
            .find(|bytes| format!("{:x}", Sha256::digest(bytes)) == expected)
            .expect("authorized sample hash was not found");
        let lines = records(&raw).unwrap();
        assert_eq!(lines.len(), 589);
        let parsed = parse(&raw).unwrap();
        assert_eq!(parsed.version, ACTIVITY_V5);
        assert!(parsed.rows.is_empty() && parsed.balances.is_empty());
        let trade = parsed.activity_sections.iter().find(|section| section.name == "交易").unwrap();
        assert_eq!((trade.header_rows, trade.data_rows, trade.order_aggregate_rows, trade.subtotal_rows, trade.total_rows), (2, 180, 180, 27, 3));
        assert_eq!(parsed.activity_sections.iter().find(|section| section.name == "存款和取款").unwrap().data_rows, 9);
        assert_eq!(parsed.activity_sections.iter().find(|section| section.name == "未平仓持仓").unwrap().data_rows, 10);
        assert_eq!(parsed.activity_positions.len(), 10);
        assert_eq!(parsed.activity_position_unreadable_rows, 0);
        assert_eq!(parsed.activity_settled_cash.len(), 2, "only original-currency settled closing cash rows are previewed");
        assert_eq!(parsed.activity_settled_cash_unreadable_rows, 0);
        assert_eq!(parsed.activity_cash_flows.len(), 7, "only dated deposit/withdrawal details are source candidates");
        assert_eq!(parsed.activity_cash_flow_summary_rows, 2);
        assert_eq!(parsed.activity_cash_flow_unreadable_rows, 0);
        assert!(parsed.issues.iter().any(|issue| issue.contains("不能确认入账")));
    }
    #[test]
    fn existing_exchange_document_serialization_does_not_gain_an_empty_activity_field() {
        let raw = format!("Trades,Header,{}\nTrades,Data,R1,AAPL,XNAS,USD,buy,1,10,0,0,2026-09-01T10:00:00Z,2026-09-02T10:00:00Z,synthetic\n", HEADER.join(","));
        let document = parse(raw.as_bytes()).unwrap();
        assert!(document.activity_sections.is_empty());
        assert!(!serde_json::to_string(&document).unwrap().contains("activity_sections"), "old normalized archive hashes must not change");
        assert!(!serde_json::to_string(&document).unwrap().contains("activity_positions"));
    }
    #[test]
    fn quotes_sections_and_source_lines() {
        let raw = format!(
            "Trades,Header,{}\r\nTrades,Data,R1,AAPL,XNAS,USD,buy,1,10,0,0,2026-09-01T10:00:00Z,2026-09-02T10:00:00Z,\"Apple, \"\"quoted\"\"\nname\"\r\nTrades,SubTotal,USD,10\r\n",
            HEADER.join(",")
        );
        let d = parse(raw.as_bytes()).unwrap();
        assert!(d.issues.is_empty());
        assert_eq!(d.rows[0].description, "Apple, \"quoted\"\nname");
        assert_eq!(d.subtotal_lines, vec![4]);
        assert!(records(b"a,\"unfinished").is_err());
    }

    #[test]
    fn cash_balance_requires_its_declared_header() {
        let raw = format!(
            "Trades,Header,{}\nTrades,Data,R1,AAPL,XNAS,USD,buy,1,10,0,0,2026-09-01T10:00:00Z,2026-09-02T10:00:00Z,Apple\nCashReport,Data,USD,2026-09-03T00:00:00Z,90\n",
            HEADER.join(",")
        );
        let parsed = parse(raw.as_bytes()).unwrap();
        assert!(parsed.balances.is_empty(), "untyped cash rows cannot become source balances");
        assert!(parsed.issues.iter().any(|issue| issue.contains("余额表头")));

        let wrong_header = raw.replace(
            "CashReport,Data,USD",
            "CashReport,Header,Currency,AsOfUTC,AvailableCash\nCashReport,Data,USD",
        );
        let parsed = parse(wrong_header.as_bytes()).unwrap();
        assert!(parsed.balances.is_empty(), "a different cash column must not be treated as ClosingCash");
        assert!(parsed.issues.iter().any(|issue| issue.contains("余额表头不支持")));
    }

    #[test]
    fn flex_requires_execution_detail_without_changing_archived_v2_replay() {
        let raw = b"ClientAccountID,TradeID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,Description\nU_SYN,T1,USD,STK,AAPL,NASDAQ,BUY,1,100,-1,USD,0,20260901;120000,20260902,synthetic\n";
        let current = parse(raw).unwrap();
        assert!(current.rows.is_empty(), "an unlabelled row cannot prove it is an execution");
        assert!(current.issues.iter().any(|issue| issue.contains("LevelofDetail")));
        let archived = replay(raw, FLEX_V2).unwrap();
        assert_eq!(archived.version, FLEX_V2);
        assert_eq!(archived.rows.len(), 1, "old encrypted archives must retain their original parser meaning");

        let execution = String::from_utf8(raw.to_vec()).unwrap()
            .replace("SettleDate,Description\n", "SettleDate,Description,LevelofDetail\n")
            .replace("20260902,synthetic\n", "20260902,synthetic,Executions\n");
        let parsed = parse(execution.as_bytes()).unwrap();
        assert_eq!(parsed.rows.len(), 1);
        assert!(parsed.issues.is_empty());
        let order = execution.replace(",Executions\n", ",Orders\n");
        let parsed_order = parse(order.as_bytes()).unwrap();
        assert!(parsed_order.rows.is_empty());
        assert!(parsed_order.issues.iter().any(|issue| issue.contains("不是逐笔成交")));
    }

    #[test]
    fn official_ibkr_example_with_missing_money_and_trade_fields_is_identified_as_flex() {
        // IBKR GetStatement documents configurable Flex CSVs; its public example omits
        // TradeID, commission, tax, settlement and LevelofDetail. None may be guessed.
        let raw = b"ClientAccountID,CurrencyPrimary,Symbol,Conid,Date/Time,Exchange,Buy/Sell,Quantity,Price,OrigTradeID,OrderID\nDU5240685,USD,AAPL,265598,20260806;112923,IEX,BUY,80,309.96,,734329156\n";
        let parsed = parse(raw).unwrap();
        assert_eq!(parsed.version, FLEX_V3);
        assert!(parsed.rows.is_empty());
        assert!(parsed.issues.iter().any(|issue| issue.contains("Flex交易确认字段缺失")));
    }

    #[test]
    fn flex_correction_aliases_never_become_new_trade_candidates() {
        for correction_column in ["OriginalTradeID", "OrigTradeID", "OriginalTradePrice", "OriginalTradeDate"] {
            let raw = format!(
                "ClientAccountID,TradeID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,Description,LevelofDetail,{correction_column}\nU_SYN,T2,USD,STK,AAPL,NASDAQ,BUY,1,100,-1,USD,0,20260901;120000,20260902,corrected,Executions,T1\n"
            );
            let parsed = parse(raw.as_bytes()).unwrap();
            assert!(parsed.rows.is_empty(), "{correction_column} must not produce a new trade");
            assert!(parsed.issues.iter().any(|issue| issue.contains("撤销/更正")));
        }
    }

    #[test]
    fn legacy_flex_replay_preserves_archived_v1_bytes_without_reopening_import() {
        let raw = b"ClientAccountID,TradeID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,Description,OrigTradeID\nU_SYN,T2,USD,STK,AAPL,NASDAQ,BUY,1,100,-1,USD,0,20260901;120000,20260902,corrected,T1\n";
        let old = replay(raw, "ibkr-trade-confirmation-flex-csv-v1").unwrap();
        assert_eq!(old.version, "ibkr-trade-confirmation-flex-csv-v1");
        assert_eq!(old.rows.len(), 1, "historic v1 archive must still replay as originally stored");
        let current = parse(raw).unwrap();
        assert_eq!(current.version, FLEX_V3);
        assert!(current.rows.is_empty());
    }
}

fn flex(records: Vec<Record>, version: &str) -> Result<Document, String> {
    let header = &records[0].fields;
    let mut d = Document {
        version: version.into(),
        rows: vec![],
        balances: vec![],
        subtotal_lines: vec![],
        issues: vec![],
        activity_sections: vec![],
        activity_positions: vec![],
        activity_position_unreadable_rows: 0,
        activity_settled_cash: vec![],
        activity_settled_cash_unreadable_rows: 0,
        activity_cash_flows: vec![],
        activity_cash_flow_summary_rows: 0,
        activity_cash_flow_unreadable_rows: 0,
        activity_cash_flow_summary_lines: vec![],
        activity_cash_flow_unreadable_lines: vec![],
    };
    let required = [
        "ClientAccountID",
        "TradeID",
        "CurrencyPrimary",
        "AssetClass",
        "Symbol",
        "ListingExchange",
        "Buy/Sell",
        "Quantity",
        "Price",
        "Commission",
        "CommissionCurrency",
        "Tax",
        "Date/Time",
        "SettleDate",
        "Description",
    ];
    if required
        .iter()
        .any(|name| header.iter().filter(|h| h.as_str() == *name).count() != 1)
    {
        d.issues.push("Flex交易确认字段缺失/重复；须含TradeID、证券/币种、买卖、数量/价格、费税及成交/交收日期".into());
        return Ok(d);
    }
    if version == FLEX_V3 && header.iter().filter(|name| name.as_str() == "LevelofDetail").count() != 1 {
        d.issues.push("Flex缺少唯一的LevelofDetail字段；请在IBKR交易确认查询中加入该字段并选择Executions逐笔成交，原文件已留档但不能确认".into());
        return Ok(d);
    }
    let col = |name: &str| header.iter().position(|h| h == name).unwrap();
    for record in records.iter().skip(1) {
        let f = &record.fields;
        if f == header {
            continue;
        }
        if f.len() != header.len() {
            d.issues.push(format!("第{}行字段数量不匹配", record.line));
            continue;
        }
        let value = |name: &str| f[col(name)].clone();
        if [
            "ClientAccountID",
            "TradeID",
            "Symbol",
            "ListingExchange",
            "CurrencyPrimary",
        ]
        .iter()
        .any(|name| value(name).trim().is_empty())
        {
            d.issues
                .push(format!("第{}行缺少账户或证券来源标识", record.line));
            continue;
        }

        if !matches!(value("AssetClass").as_str(), "STK" | "ETF") {
            d.issues
                .push(format!("第{}行资产类别暂不支持", record.line));
            continue;
        }
        if value("CommissionCurrency") != value("CurrencyPrimary") {
            d.issues
                .push(format!("第{}行佣金币种不同，不能自动换汇", record.line));
        }
        if let Some(i) = header.iter().position(|h| h == "LevelofDetail")
            && !matches!(f[i].as_str(), "EXECUTION" | "Executions")
        {
            d.issues.push(format!(
                "第{}行不是逐笔成交，订单/汇总不能入账",
                record.line
            ));
            continue;
        }
        // IBKR documents OriginalTrade*; its GetStatement CSV example also uses OrigTradeID.
        // A nonempty original-trade field marks a correction, not a fresh execution.
        if header.iter().zip(f).any(|(name, value)| {
            (name == "OriginalTradeID" || version != FLEX_V1 && matches!(name.as_str(), "OrigTradeID" | "OriginalTradePrice" | "OriginalTradeDate"))
                && !value.trim().is_empty()
        }) {
            d.issues
                .push(format!("第{}行撤销/更正需专项流程", record.line));
            continue;
        }
        d.rows.push(TradeRow {
            line: record.line,
            source_account: value("ClientAccountID"),
            source_asset_class: value("AssetClass"),
            reference: value("TradeID"),
            symbol: value("Symbol"),
            venue: value("ListingExchange"),
            currency: value("CurrencyPrimary"),
            side: value("Buy/Sell").to_lowercase(),
            quantity: value("Quantity"),
            price: value("Price"),
            fee: value("Commission"),
            tax: value("Tax"),
            trade_utc: value("Date/Time"),
            settlement_utc: value("SettleDate"),
            description: value("Description"),
        });
    }
    if d.rows.is_empty() {
        d.issues.push("没有可解析逐笔成交".into());
    }
    Ok(d)
}
