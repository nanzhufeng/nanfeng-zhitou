//! Read Yahoo's public quote-page JSON without evaluating HTML or scripts.
use serde_json::{Value, json};

const PAGE_BASE: &str = "https://finance.yahoo.com/quote/";
const SUMMARY_BASE: &str = "https://query1.finance.yahoo.com/v10/finance/quoteSummary/";
pub(crate) const PAGE_MAX_BYTES: usize = 2 * 1024 * 1024;
const UNAVAILABLE: &str = "夜盘行情暂不可用。";

pub(crate) fn page_url(symbol: &str) -> Option<String> {
    if symbol.len() > 24
        || !symbol
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_uppercase)
        || !symbol.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
        })
    {
        return None;
    }
    Some(format!("{PAGE_BASE}{symbol}/"))
}

pub(crate) fn page_symbol(url: &str) -> Option<&str> {
    let symbol = url.strip_prefix(PAGE_BASE)?.strip_suffix('/')?;
    page_url(symbol).map(|_| symbol)
}

pub(crate) fn parse_page(html: &str, symbol: &str, fetched_ms: u64) -> Result<String, String> {
    if html.len() > PAGE_MAX_BYTES || page_url(symbol).is_none() {
        return Err(UNAVAILABLE.into());
    }
    let expected = format!("{SUMMARY_BASE}{symbol}");
    for script in html.split("<script ").skip(1) {
        let Some((attributes, content)) = script.split_once('>') else {
            continue;
        };
        let mut is_json = false;
        let mut is_fetched = false;
        let mut is_summary = false;
        for attribute in attributes.split_ascii_whitespace() {
            is_json |= attribute == "type=\"application/json\"";
            is_fetched |= attribute == "data-sveltekit-fetched";
            let Some(url) = attribute
                .strip_prefix("data-url=\"")
                .and_then(|value| value.strip_suffix('"'))
            else {
                continue;
            };
            is_summary |= url
                .split_once('?')
                .is_some_and(|(path, _)| path == expected);
        }
        if !(is_json && is_fetched && is_summary) {
            continue;
        }
        let Some((data, _)) = content.split_once("</script>") else {
            continue;
        };
        if let Some(quote) = parse_script(data, symbol, fetched_ms) {
            return Ok(quote.to_string());
        }
    }
    Err(UNAVAILABLE.into())
}

fn parse_script(data: &str, symbol: &str, fetched_ms: u64) -> Option<Value> {
    let wrapper: Value = serde_json::from_str(data).ok()?;
    let body: Value = serde_json::from_str(wrapper.get("body")?.as_str()?).ok()?;
    let summary = body.get("quoteSummary")?;
    let results = summary.get("result")?.as_array()?;
    if !summary.get("error")?.is_null() || results.len() != 1 {
        return None;
    }
    let quote = results[0].get("price")?;
    if quote.get("symbol")?.as_str()? != symbol
        || quote.get("currency")?.as_str()? != "USD"
        || !matches!(quote.get("quoteType")?.as_str()?, "EQUITY" | "ETF")
        || quote.get("marketState")?.as_str()? != "OVERNIGHT"
        || quote.get("overnightMarketSource")?.as_str()? != "BOATS Real Time Price"
    {
        return None;
    }
    let time = quote.get("overnightMarketTime")?.as_u64()?;
    let regular_time = quote.get("regularMarketTime")?.as_u64()?;
    let age = (fetched_ms / 1000).checked_sub(time)?;
    if regular_time == 0
        || time <= regular_time
        || time - regular_time > 4 * 86400
        || age > 8 * 3600
    {
        return None;
    }
    let raw = |name: &str| {
        quote
            .get(name)?
            .get("raw")?
            .as_f64()
            .filter(|value| value.is_finite())
    };
    let price = raw("overnightMarketPrice")?;
    let reference = raw("regularMarketPrice")?;
    let amount = raw("overnightMarketChange")?;
    let ratio = raw("overnightMarketChangePercent")?;
    if price <= 0.0
        || reference <= 0.0
        || (amount - (price - reference)).abs() > 0.005
        || (ratio - (price - reference) / reference).abs() > 0.0001
    {
        return None;
    }
    Some(
        json!({"symbol": symbol, "currency": "USD", "time": time, "price": price,
        "referencePrice": reference, "changeRatio": ratio}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    const FETCHED: u64 = 1796349660000;

    fn price() -> Value {
        json!({
            "symbol":"MSFT", "currency":"USD", "quoteType":"EQUITY", "marketState":"OVERNIGHT",
            "overnightMarketSource":"BOATS Real Time Price", "regularMarketTime":1796331601,
            "overnightMarketTime":1796349609, "regularMarketPrice":{"raw":467.11},
            "overnightMarketPrice":{"raw":466.09}, "overnightMarketChange":{"raw":-1.019989},
            "overnightMarketChangePercent":{"raw":-0.0021836164}
        })
    }

    fn page(route: &str, price: Value) -> String {
        let summary = json!({"quoteSummary":{"error":null,"result":[{"price":price}]}});
        let outer = json!({"body":summary.to_string()});
        format!(
            r#"<script type="application/json" data-sveltekit-fetched data-url="{SUMMARY_BASE}{route}?modules=price">{outer}</script>"#
        )
    }

    #[test]
    fn fixed_origin_accepts_only_us_ticker_path_segments() {
        assert_eq!(
            page_url("BRK-B").as_deref(),
            Some("https://finance.yahoo.com/quote/BRK-B/")
        );
        assert_eq!(
            page_symbol("https://finance.yahoo.com/quote/MSFT/"),
            Some("MSFT")
        );
        for bad in [
            "",
            "0700.HK",
            "../MSFT",
            "MSFT?token=x",
            "MSFT%2F",
            "MSFT-",
            "A--B",
            "aapl",
        ] {
            assert!(page_url(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn extracts_only_the_scoped_boats_quote_and_never_uses_postmarket() {
        let quote: Value =
            serde_json::from_str(&parse_page(&page("MSFT", price()), "MSFT", FETCHED).unwrap())
                .unwrap();
        assert_eq!(
            quote,
            json!({"symbol":"MSFT","currency":"USD","time":1796349609,
            "price":466.09,"referencePrice":467.11,"changeRatio":-0.0021836164})
        );
        assert!(parse_page(&page("AAPL", price()), "MSFT", FETCHED).is_err());
        assert!(parse_page(&page("MSFT", price()), "MSFT", FETCHED - 60_000).is_err());
        assert!(parse_page(&page("MSFT", price()), "MSFT", FETCHED + 29_000_000).is_err());
        for (key, value) in [
            ("symbol", json!("AAPL")),
            ("currency", json!("HKD")),
            ("marketState", json!("POST")),
            ("overnightMarketSource", json!("Nasdaq")),
            ("overnightMarketPrice", Value::Null),
            ("overnightMarketChangePercent", json!({"raw":0.0})),
        ] {
            let mut invalid = price();
            invalid[key] = value;
            assert!(
                parse_page(&page("MSFT", invalid), "MSFT", FETCHED).is_err(),
                "{key}"
            );
        }
    }

    #[test]
    fn saved_live_page_replay_when_requested() {
        let Some(path) = std::env::var_os("NANFENG_OFFLINE_YAHOO_PAGE") else {
            return;
        };
        let html = std::fs::read_to_string(path).unwrap();
        let quote: Value =
            serde_json::from_str(&parse_page(&html, "MSFT", FETCHED).unwrap()).unwrap();
        assert_eq!(quote["price"], 466.09);
        assert_eq!(quote["referencePrice"], 467.11);
        assert_eq!(quote["time"], 1796349609);
    }
}
