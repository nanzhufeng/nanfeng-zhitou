//! Encrypted observations from the app's confirmed holdings and public regular-session quotes.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger};
use chrono::{DateTime, Datelike, Duration, NaiveDateTime, Timelike};
use nanfeng_core::decimal::DecimalValue;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(crate) const SCHEMA: &str = "
 CREATE TABLE broker_holding_days (
   owner TEXT NOT NULL, account TEXT NOT NULL, date TEXT NOT NULL,
   payload TEXT NOT NULL, PRIMARY KEY(owner, account, date)
 );";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseQuote {
    pub symbol: String,
    pub price: DecimalValue,
    pub previous_close: DecimalValue,
    pub at_ms: i64,
    pub fetched_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CloseSource {
    pub account: String,
    pub basis_id: String,
    pub symbols: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldingDay {
    pub account: String,
    pub currency: String,
    pub date: String,
    pub captured_ms: i64,
    pub holdings_source: String,
    pub holdings_value: DecimalValue,
    pub market_movement: DecimalValue,
}

#[derive(Serialize, Deserialize)]
struct Observation {
    day: HoldingDay,
    quantities: BTreeMap<String, DecimalValue>,
    quotes: Vec<CloseQuote>,
}

fn source_gap() -> String {
    "持仓收盘记录的账户、日期或行情不完整".into()
}

fn market_time(at: i64) -> Result<NaiveDateTime, String> {
    let (_, offset) = nanfeng_core::market_sessions::iana_market_date_at(at, "America/New_York")
        .map_err(|_| source_gap())?;
    DateTime::from_timestamp_millis(at)
        .and_then(|time| {
            time.naive_utc()
                .checked_add_signed(Duration::minutes(i64::from(offset)))
        })
        .ok_or_else(source_gap)
}

#[derive(Deserialize)]
struct CashEquitySessions {
    closures: Vec<String>,
    early_closes: Vec<String>,
}

fn regular_close_hour(date: chrono::NaiveDate) -> Option<u32> {
    use std::sync::OnceLock;
    static SESSIONS: OnceLock<CashEquitySessions> = OnceLock::new();
    let sessions = SESSIONS.get_or_init(|| {
        serde_json::from_str(include_str!("../../core/src/us_cash_equity_sessions.json"))
            .expect("US cash-equity sessions must be valid")
    });
    let label = date.to_string();
    if date.weekday().num_days_from_monday() >= 5 || sessions.closures.contains(&label) {
        return None;
    }
    Some(if sessions.early_closes.contains(&label) {
        13
    } else {
        16
    })
}

fn is_regular_close(at: NaiveDateTime) -> bool {
    regular_close_hour(at.date()) == Some(at.hour()) && at.minute() == 0
}

fn most_recent_close(now: i64) -> Result<Option<(chrono::NaiveDate, i64)>, String> {
    let local = market_time(now)?;
    for date in [Some(local.date()), local.date().pred_opt()]
        .into_iter()
        .flatten()
    {
        let Some(hour) = regular_close_hour(date) else {
            continue;
        };
        // U.S. DST transitions occur outside the weekday cash-equity sessions.
        let anchor = date.and_hms_opt(hour, 0, 0).ok_or_else(source_gap)?;
        let utc_label = anchor.and_utc().timestamp_millis();
        let (_, offset) =
            nanfeng_core::market_sessions::iana_market_date_at(utc_label, "America/New_York")
                .map_err(|_| source_gap())?;
        let close_ms = utc_label - i64::from(offset) * 60_000;
        if close_ms <= now && now.saturating_sub(close_ms) <= 18 * 60 * 60 * 1000 {
            return Ok(Some((date, close_ms)));
        }
    }
    Ok(None)
}

fn us_symbol(symbol: &str) -> Option<String> {
    let symbol = symbol.to_ascii_uppercase().replace('.', "-");
    let (root, suffix) = symbol.split_once('-').unwrap_or((&symbol, ""));
    if root.is_empty()
        || root.len() > 12
        || !root.as_bytes()[0].is_ascii_uppercase()
        || !root
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        || (symbol.contains('-')
            && (suffix.len() != 1 || !suffix.as_bytes()[0].is_ascii_uppercase()))
    {
        return None;
    }
    Some(symbol)
}

fn supported_listing(venue: Option<&str>) -> bool {
    matches!(
        venue,
        Some(
            "NYSE"
                | "NASDAQ"
                | "AMEX"
                | "ARCA"
                | "NYSEARCA"
                | "NYSEAMERICAN"
                | "BATS"
                | "IEX"
                | "ISLAND"
                | "NASDAQ.NMS"
                | "NASDAQ.NGS"
                | "NASDAQ.NCM"
        )
    )
}

impl<K: KeyRepository> Ledger<K> {
    /// Discover each unsaved close from the newest verified origin for that account.
    pub fn broker_holding_close_sources(&mut self, now: i64) -> Result<Vec<CloseSource>, String> {
        self.broker_month_source_identity()?;
        let Some((date, close_ms)) = most_recent_close(now)? else {
            return Ok(Vec::new());
        };
        let date = date.to_string();
        let sources = self.vault.database().read(|db| {
            let mut stmt = db.prepare(
                "WITH raw_sources AS (
                    SELECT r.account, r.id, ROW_NUMBER() OVER (
                        PARTITION BY r.account ORDER BY r.period DESC, r.version DESC, r.id
                    ) AS rank
                    FROM broker_month_raw r JOIN broker_month_display_cache c
                    ON c.owner=r.owner AND c.raw_id=r.id AND c.raw_sha256=r.sha256
                    WHERE r.owner=?1
                ), screenshot_sources AS (
                    SELECT json_extract(payload,'$.account') AS account, id, ROW_NUMBER() OVER (
                        PARTITION BY json_extract(payload,'$.account') ORDER BY captured_ms DESC, id DESC
                    ) AS rank
                    FROM broker_asset_snapshots
                    WHERE owner=?1 AND json_extract(payload,'$.broker')='ibkr'
                ), preferred AS (
                    SELECT account,id FROM screenshot_sources WHERE rank=1
                    UNION ALL
                    SELECT raw.account,raw.id FROM raw_sources raw WHERE raw.rank=1
                    AND NOT EXISTS (SELECT 1 FROM screenshot_sources s WHERE s.account=raw.account)
                )
                SELECT account,id FROM preferred p
                WHERE NOT EXISTS (
                    SELECT 1 FROM broker_holding_days d WHERE d.owner=?1 AND d.account=p.account AND d.date=?2
                )
                ORDER BY account LIMIT 64",
            )?;
            let rows = stmt.query_map(params![self.owner, date], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            rows.collect::<Result<Vec<_>, _>>()
        }).map_err(|_| source_gap())?;
        let mut result = Vec::new();
        for (account, basis_id) in sources {
            if let Ok(holdings) = self.broker_close_holdings(&account, &basis_id, &date, close_ms) {
                if !holdings.is_empty() && holdings.len() <= 100 {
                    result.push(CloseSource {
                        account,
                        basis_id,
                        symbols: holdings.into_keys().collect(),
                    });
                }
            }
        }
        Ok(result)
    }

    fn broker_close_holdings(
        &mut self,
        account: &str,
        basis_id: &str,
        date: &str,
        close_ms: i64,
    ) -> Result<BTreeMap<String, DecimalValue>, String> {
        let mut holdings = BTreeMap::new();
        if let Some(saved) = self.ibkr_screenshot_read(account)? {
            if saved.id != basis_id
                || saved.snapshot.currency != "USD"
                || saved.snapshot.captured_ms > close_ms
                || saved
                    .snapshot
                    .source_date
                    .as_deref()
                    .is_none_or(|anchor| anchor > date)
            {
                return Err(source_gap());
            }
            for row in saved.snapshot.positions {
                let symbol = us_symbol(&row.symbol).ok_or_else(source_gap)?;
                let quantity = row
                    .quantity
                    .parse::<DecimalValue>()
                    .map_err(|_| source_gap())?;
                if holdings.insert(symbol, quantity).is_some() {
                    return Err(source_gap());
                }
            }
        } else {
            let statement = self.broker_month_display_read(basis_id)?;
            let source = &statement.parsed.source;
            if source.account != account
                || !source.unsupported_positions.is_empty()
                || source.nav_snapshots.len() != 1
                || source.nav_snapshots[0].base_currency != "USD"
            {
                return Err(source_gap());
            }
            let compact = date.replace('-', "");
            for row in &source.positions {
                if row.account != account
                    || row.currency != "USD"
                    || row.asset_category != "STK"
                    || !supported_listing(row.listing_exchange.as_deref())
                    || row.report_date > compact
                {
                    return Err(source_gap());
                }
                let symbol = us_symbol(&row.symbol).ok_or_else(source_gap)?;
                let quantity = row
                    .quantity
                    .checked_mul_lossless(row.multiplier)
                    .map_err(|_| source_gap())?;
                if holdings.insert(symbol, quantity).is_some() {
                    return Err(source_gap());
                }
            }
        }
        Ok(holdings)
    }

    /// Record the observable price movement for a verified holdings origin. The
    /// record contains no external flow, official return, or financial posting.
    pub fn broker_holding_day_record(
        &mut self,
        account: &str,
        basis_id: &str,
        quotes: &[CloseQuote],
        now: i64,
    ) -> Result<HoldingDay, String> {
        self.broker_month_source_identity()?;
        if !nanfeng_core::broker_pdf::valid_account(account)
            || quotes.is_empty()
            || quotes.len() > 100
        {
            return Err(source_gap());
        }
        let at = market_time(quotes[0].at_ms)?;
        let date = at.date().to_string();
        let Some((session_date, close_ms)) = most_recent_close(now)? else {
            return Err(source_gap());
        };
        if session_date != at.date() || !is_regular_close(at) {
            return Err(source_gap());
        }
        let mut prices = BTreeMap::new();
        for quote in quotes {
            let time = market_time(quote.at_ms)?;
            if time.date() != at.date()
                || !is_regular_close(time)
                || quote.at_ms > now
                || quote.at_ms > quote.fetched_ms
                || quote.fetched_ms > now.saturating_add(1_000)
                || now.saturating_sub(quote.fetched_ms) > 120_000
                || !quote.price.is_positive()
                || !quote.previous_close.is_positive()
                || prices
                    .insert(us_symbol(&quote.symbol).ok_or_else(source_gap)?, quote)
                    .is_some()
            {
                return Err(source_gap());
            }
        }
        let holdings = self.broker_close_holdings(account, basis_id, &date, close_ms)?;
        if holdings.len() != prices.len() || holdings.keys().ne(prices.keys()) {
            return Err(source_gap());
        }
        let mut values = Vec::with_capacity(holdings.len());
        let mut moves = Vec::with_capacity(holdings.len());
        for (symbol, quantity) in &holdings {
            let quote = prices[symbol];
            values.push(
                quote
                    .price
                    .checked_mul_lossless(*quantity)
                    .map_err(|_| source_gap())?,
            );
            moves.push(
                quote
                    .price
                    .checked_sub_exact(quote.previous_close)
                    .and_then(|delta| delta.checked_mul_lossless(*quantity))
                    .map_err(|_| source_gap())?,
            );
        }
        let record = HoldingDay {
            account: account.into(),
            currency: "USD".into(),
            date,
            captured_ms: now,
            holdings_source: basis_id.into(),
            holdings_value: DecimalValue::checked_sum_exact(&values).map_err(|_| source_gap())?,
            market_movement: DecimalValue::checked_sum_exact(&moves).map_err(|_| source_gap())?,
        };
        let observation = Observation {
            day: record,
            quantities: holdings,
            quotes: quotes.to_vec(),
        };
        let payload = serde_json::to_string(&observation).map_err(|_| source_gap())?;
        let saved: String = self
            .vault
            .database()
            .write(|tx| {
                tx.execute(
                    "INSERT OR IGNORE INTO broker_holding_days VALUES(?1,?2,?3,?4)",
                    params![self.owner, account, observation.day.date, payload],
                )?;
                tx.query_row(
                "SELECT payload FROM broker_holding_days WHERE owner=?1 AND account=?2 AND date=?3",
                params![self.owner, account, observation.day.date], |row| row.get(0),
            )
            })
            .map_err(|_| "持仓收盘记录保存待核对")?;
        serde_json::from_str::<Observation>(&saved)
            .map(|record| record.day)
            .map_err(|_| source_gap())
    }

    pub fn broker_holding_days(&mut self, account: &str) -> Result<Vec<HoldingDay>, String> {
        self.broker_month_read_identity()?;
        if !nanfeng_core::broker_pdf::valid_account(account) {
            return Err(source_gap());
        }
        let rows = self
            .vault
            .database()
            .read(|db| {
                let mut query = db.prepare(
                    "SELECT date,payload FROM broker_holding_days
                WHERE owner=?1 AND account=?2 ORDER BY date DESC LIMIT 370",
                )?;
                query
                    .query_map(params![self.owner, account], |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                    })?
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_err(|_| source_gap())?;
        rows.into_iter()
            .rev()
            .map(|(date, payload)| {
                let day = serde_json::from_str::<Observation>(&payload)
                    .map_err(|_| source_gap())?
                    .day;
                if day.account != account || day.date != date || day.currency != "USD" {
                    return Err(source_gap());
                }
                Ok(day)
            })
            .collect()
    }
}
