use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, TimeZone};
use nanfeng_core::{broker_csv, decimal::DecimalValue};
use nanfeng_storage::financial_files::{NormalizedFile, NormalizedValues};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub date_format: String,
    pub offset_minutes: i32,
    pub negative_commission: bool,
    pub settlement_clock: String,
}
pub fn normalize(raw: &[u8], policy: &Policy) -> Result<NormalizedFile, String> {
    let document = broker_csv::parse(raw)?;
    let flex = document.version.starts_with("ibkr-");
    if !["%Y%m%d;%H%M%S", "%Y-%m-%d %H:%M:%S", "rfc3339"].contains(&policy.date_format.as_str())
        || !(-840..=840).contains(&policy.offset_minutes)
    {
        return Err("请明确报表时间格式与UTC偏移".into());
    }
    let offset = FixedOffset::east_opt(policy.offset_minutes * 60).ok_or("时区偏移无效")?;
    let parse = |s: &str, settle: bool| -> Result<i64, String> {
        if !flex || policy.date_format == "rfc3339" {
            return DateTime::parse_from_rfc3339(s)
                .map(|v| v.timestamp_millis())
                .map_err(|_| "必须提供带时区的完整时间；交收日缺失不能猜测".into());
        }
        let dt = if settle {
            let date =
                NaiveDate::parse_from_str(s, if s.len() == 8 { "%Y%m%d" } else { "%Y-%m-%d" })
                    .map_err(|_| "Flex交收日期缺失或格式不支持")?;
            let time = chrono::NaiveTime::parse_from_str(&policy.settlement_clock, "%H:%M:%S")
                .map_err(|_| "请明确交收日采用的截止时刻")?;
            date.and_time(time)
        } else {
            NaiveDateTime::parse_from_str(s, &policy.date_format)
                .map_err(|_| "Flex成交时间格式不匹配")?
        };
        offset
            .from_local_datetime(&dt)
            .single()
            .map(|v| v.timestamp_millis())
            .ok_or("日期无法唯一解释".into())
    };
    let mut times = vec![];
    let mut values = vec![];
    for r in &document.rows {
        let t = parse(&r.trade_utc, false).map_err(|e| format!("第{}行：{e}", r.line))?;
        let s = parse(&r.settlement_utc, true).map_err(|e| format!("第{}行：{e}", r.line))?;
        times.push((t, s));
        let mut quantity = r.quantity.clone();
        let mut fee = r.fee.clone();
        if flex {
            if r.side == "sell" {
                quantity = quantity.strip_prefix('-').unwrap_or(&quantity).into();
            }
            if policy.negative_commission {
                if fee.starts_with('-') {
                    fee = fee[1..].into();
                } else if fee
                    .parse::<DecimalValue>()
                    .is_ok_and(|v| v.to_string() != "0")
                {
                    return Err(format!(
                        "第{}行正佣金可能为返佣，不能按负费用规则导入",
                        r.line
                    ));
                }
            }
        }
        values.push(NormalizedValues {
            quantity,
            fee,
            tax: r.tax.clone(),
        });
    }
    let balances = document
        .balances
        .iter()
        .map(|b| parse(&b.as_of_utc, false))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(NormalizedFile {
        document,
        trade_times: times,
        balance_times: balances,
        values,
        policy: serde_json::to_value(policy).map_err(|_| "映射策略无效")?,
    })
}
pub fn inventory_activity(raw: &[u8]) -> Result<NormalizedFile, String> {
    let document = broker_csv::parse(raw)?;
    if document.version != broker_csv::ACTIVITY_V5 {
        return Err("只读活动报表入口仅接受已识别的 IBKR 中文活动报表；其他 CSV 请走明确时间解释的正式导入入口".into());
    }
    Ok(NormalizedFile {
        document,
        trade_times: vec![],
        balance_times: vec![],
        values: vec![],
        policy: serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v3"}),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_inventory_requires_the_identified_readonly_format() {
        let activity = b"\xe4\xba\xa4\xe6\x98\x93,Header,Kind\n\xe4\xba\xa4\xe6\x98\x93,Order,Orders\n\xe6\x9c\xaa\xe5\xb9\xb3\xe4\xbb\x93\xe6\x8c\x81\xe4\xbb\x93,Header,Kind\n\xe6\x9c\xaa\xe5\xb9\xb3\xe4\xbb\x93\xe6\x8c\x81\xe4\xbb\x93,Data,Summary\n";
        let inventory = inventory_activity(activity).unwrap();
        assert_eq!(inventory.document.version, broker_csv::ACTIVITY_V5);
        assert!(inventory.trade_times.is_empty());
        assert!(inventory.values.is_empty());
        assert!(inventory_activity(b"Trades,Header,Reference\n").is_err());
    }
    const HEADER: &str = "Description,TradeID,ClientAccountID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,LevelofDetail\n";
    fn policy() -> Policy {
        Policy {
            date_format: "%Y%m%d;%H%M%S".into(),
            offset_minutes: -240,
            negative_commission: true,
            settlement_clock: "16:00:00".into(),
        }
    }
    #[test]
    fn canonical_csv_uses_embedded_timestamps_without_flex_policy_interpretation() {
        let raw = format!(
            "Trades,Header,{}\nTrades,Data,T1,AAPL,XNAS,USD,buy,2,25,0,0,2026-09-01T16:00:00Z,2026-09-02T20:00:00Z,synthetic\n",
            broker_csv::HEADER.join(",")
        );
        let explicit = Policy {
            date_format: "rfc3339".into(),
            offset_minutes: 0,
            negative_commission: false,
            settlement_clock: "00:00:00".into(),
        };
        let mut different_unused_fields = explicit.clone();
        different_unused_fields.offset_minutes = 480;
        different_unused_fields.negative_commission = true;
        different_unused_fields.settlement_clock = "23:59:59".into();
        let first = normalize(raw.as_bytes(), &explicit).unwrap();
        let second = normalize(raw.as_bytes(), &different_unused_fields).unwrap();
        assert!(first.document.issues.is_empty());
        assert_eq!(first.trade_times, second.trade_times);
        assert_eq!(first.values[0].fee, second.values[0].fee);
        assert_eq!(first.trade_times[0].0, DateTime::parse_from_rfc3339("2026-09-01T16:00:00Z").unwrap().timestamp_millis());
    }
    #[test]
    fn flex_named_columns_quoted_description_and_explicit_times() {
        let raw = format!(
            "{}\"Apple, synthetic\nonly\",T1,U_SYN,USD,STK,AAPL,NASDAQ,SELL,-2,100,-1,USD,0,20260901;120000,20260902,Executions\n",
            HEADER
        );
        let n = normalize(raw.as_bytes(), &policy()).unwrap();
        assert!(n.document.issues.is_empty());
        assert_eq!(n.document.rows[0].source_account, "U_SYN");
        assert_eq!(n.document.rows[0].line, 2);
        assert_eq!(n.values[0].quantity, "2");
        assert_eq!(n.values[0].fee, "1");
        assert_eq!(
            n.trade_times[0].0,
            DateTime::parse_from_rfc3339("2026-09-01T16:00:00Z")
                .unwrap()
                .timestamp_millis()
        );
        assert_eq!(
            n.trade_times[0].1,
            DateTime::parse_from_rfc3339("2026-09-02T20:00:00Z")
                .unwrap()
                .timestamp_millis()
        );
        assert!(normalize(raw.replace("20260902", "").as_bytes(), &policy()).is_err());
        assert!(
            !normalize(raw.replace("U_SYN", "").as_bytes(), &policy())
                .unwrap()
                .document
                .issues
                .is_empty()
        );
        assert!(
            !normalize(raw.replace(",STK,", ",OPT,").as_bytes(), &policy())
                .unwrap()
                .document
                .issues
                .is_empty()
        );
    }
}
