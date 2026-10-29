//! Native-currency security subledger P&L. This is not full portfolio attribution.
use crate::{decimal::DecimalValue as D, position_projection::PositionProjection};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Endpoint {
    pub position: PositionProjection,
    pub price: Option<D>,
    pub market_ids: Vec<String>,
    pub market_fingerprint: Option<String>,
    pub post_action_quote_id: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub account: String,
    pub catalog: String,
    pub instrument: String,
    pub currency: String,
    pub opening: Option<Endpoint>,
    pub closing: Option<Endpoint>,
    pub realized_change: Option<D>,
    pub unrealized_change: Option<D>,
    pub security_pnl: Option<D>,
    pub issue: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub version: String,
    pub frozen_id: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub items: Vec<Item>,
    pub issue: Option<String>,
}
/// Net security P&L translated at the frozen account's closing rate. This is
/// an endpoint accounting view; trade costs are already included in native P&L.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportingItem {
    pub account: String,
    pub catalog: String,
    pub instrument: String,
    pub source: crate::account_fx_split::Input,
    pub realized_change: D,
    pub unrealized_change: D,
    pub security_pnl: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportingReport {
    pub version: String,
    pub frozen_id: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub report_currency: String,
    pub items: Vec<ReportingItem>,
    pub issue: Option<String>,
}
pub fn reporting(native: &Report, currency: &str, fx: &crate::account_fx_split::Report) -> ReportingReport {
    let mut report = ReportingReport { version: "frozen-security-closing-rate-pnl-v1".into(),
        frozen_id: native.frozen_id.clone(), from_ms: native.from_ms, to_ms: native.to_ms,
        report_currency: currency.into(), items: vec![], issue: None };
    let compute = || -> Result<Vec<ReportingItem>, &'static str> {
        if native.issue.is_some() || native.frozen_id.is_empty() || native.from_ms >= native.to_ms {
            return Err("security_reporting_native_source_missing");
        }
        if fx.frozen_id != native.frozen_id || fx.issue.is_some()
            || fx.from_ms!=Some(native.from_ms) || fx.to_ms!=Some(native.to_ms) || currency.len()!=3
            || !currency.bytes().all(|b|b.is_ascii_uppercase()) {
            return Err("security_reporting_fx_source_missing");
        }
        let expected = D::checked_sum_exact(&fx.items.iter().map(|i|i.source.expected_contribution).collect::<Vec<_>>())
            .map_err(|_|"security_reporting_decimal_limit")?;
        let mut checked = crate::account_fx_split::calculate(&fx.frozen_id, fx.items.iter().map(|i|i.source.clone()).collect(), expected);
        checked.from_ms=fx.from_ms;checked.to_ms=fx.to_ms;
        if &checked != fx { return Err("security_reporting_fx_source_invalid"); }
        let mut keys = std::collections::BTreeSet::new();
        let mut items = vec![];
        for item in &native.items {
            let opening=item.opening.as_ref().ok_or("security_reporting_native_source_missing")?;
            let recomputed=calculate(&opening.position.owner,native.from_ms,native.to_ms,item.clone());
            if &recomputed!=item || item.account.is_empty() || item.catalog.is_empty() || item.instrument.is_empty() {
                return Err("security_reporting_native_source_invalid");
            }
            if !keys.insert((&item.account,&item.catalog,&item.instrument)) || item.issue.is_some() {
                return Err("security_reporting_native_source_invalid");
            }
            let source = &fx.items.iter().find(|i|i.source.account==item.account)
                .ok_or("security_reporting_account_missing")?.source;
            if source.native_currency!=item.currency || source.report_currency!=currency {
                return Err("security_reporting_currency_mismatch");
            }
            let realized = item.realized_change.ok_or("security_reporting_native_source_missing")?;
            let unrealized = item.unrealized_change.ok_or("security_reporting_native_source_missing")?;
            let net = item.security_pnl.ok_or("security_reporting_native_source_missing")?;
            let amounts = (|| -> Result<(D,D,D), crate::decimal::DecimalOverflow> {
                if realized.checked_add_exact(unrealized)? != net { return Err(crate::decimal::DecimalOverflow); }
                let r=realized.checked_mul_lossless(source.closing.rate)?;
                let u=unrealized.checked_mul_lossless(source.closing.rate)?;
                let n=net.checked_mul_lossless(source.closing.rate)?;
                if r.checked_add_exact(u)?!=n { return Err(crate::decimal::DecimalOverflow); }
                Ok((r,u,n))
            })().map_err(|_|"security_reporting_decimal_limit")?;
            items.push(ReportingItem {account:item.account.clone(),catalog:item.catalog.clone(),instrument:item.instrument.clone(),
                source:source.clone(),realized_change:amounts.0,unrealized_change:amounts.1,security_pnl:amounts.2});
        }
        Ok(items)
    };
    match compute() { Ok(items)=>report.items=items, Err(issue)=>report.issue=Some(issue.into()) }
    report
}
fn unrealized(e: &Endpoint) -> Result<D, &'static str> {
    let quantity = e.position.settled_quantity.checked_add_exact(e.position.unsettled_quantity)
        .map_err(|_| "security_decimal_limit")?;
    let value = if quantity == "0".parse::<D>().unwrap() { quantity } else {
        if e.market_ids.is_empty() || e.market_fingerprint.as_ref().is_none_or(|f| f.is_empty()) {
            return Err("security_quote_missing");
        }
        quantity.checked_mul_lossless(e.price.ok_or("security_quote_missing")?)
            .map_err(|_| "security_decimal_limit")?
    };
    value.checked_sub_exact(e.position.book_cost).map_err(|_| "security_decimal_limit")
}
pub fn calculate(owner: &str, from_ms: i64, to_ms: i64, mut item: Item) -> Item {
    let result: Result<(D,D,D), &'static str> = (|| {
        let o = item.opening.as_ref().ok_or("security_opening_missing")?;
        let c = item.closing.as_ref().ok_or("security_closing_missing")?;
        for (e, at) in [(o, from_ms), (c, to_ms)] {
            let p = &e.position;
            if p.owner != owner || p.account != item.account || p.catalog != item.catalog
                || p.instrument != item.instrument || p.currency != item.currency || p.as_of_ms != at
                || p.input_fingerprint.is_empty() || p.cost_basis_version.is_empty() || from_ms >= to_ms {
                return Err("security_position_binding_invalid");
            }
        }
        let realized = c.position.realized_pnl.checked_sub_exact(o.position.realized_pnl).map_err(|_| "security_decimal_limit")?;
        let unrealized = unrealized(c)?.checked_sub_exact(unrealized(o)?).map_err(|_| "security_decimal_limit")?;
        let total = realized.checked_add_exact(unrealized).map_err(|_| "security_decimal_limit")?;
        Ok((realized, unrealized, total))
    })();
    item.realized_change = None; item.unrealized_change = None; item.security_pnl = None;
    match result {
        Ok((r,u,t)) if item.issue.is_none() => { item.realized_change=Some(r); item.unrealized_change=Some(u); item.security_pnl=Some(t); },
        Ok(_) => (),
        Err(issue) => { if item.issue.is_none() { item.issue=Some(issue.into()); } },
    }
    item
}
