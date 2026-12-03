//! Source-bound comparison amounts and endpoint FX accounting. Native P&L is retained.
use crate::{financial_summary as summary, portfolio_returns::scoped::Sources};
use nanfeng_core::{account_analysis::funds::ReportingProfit, decimal::DecimalValue as D};
use std::collections::BTreeSet;

pub(super) fn profit(fx: &nanfeng_core::fx_reporting::FxInputs, owner: &str, source: &summary::Report, currency: &str, profit: Option<D>) -> Option<ReportingProfit> {
    Some(ReportingProfit { source: source.fingerprint.clone(), conversion: summary::conversion(fx, owner, currency, profit?, &source.query) })
}

/// The source owner classifies flows. A verified in-scope fund settlement is
/// internal to the portfolio but external to its cash/securities component,
/// matching the existing scoped account-FX capital-boundary policy.
pub(super) fn split(owner: &str, source: &Sources, accounts: &BTreeSet<String>, expected: Option<D>) -> nanfeng_core::account_fx_split::Report {
    use nanfeng_core::{account_fx_split::{self as split, Input, Value, Flow}, fx_reporting::ConversionStatus};
    let zero = "0".parse::<D>().unwrap();
    let calculate = || -> Result<Vec<Input>, &'static str> {
        expected.ok_or("fx_split_return_unavailable")?;
        if source.flows.iter().any(|f| f.fixed_external.is_none()) {
            return Err("fx_split_component_flow_unavailable");
        }
        let mut inputs = vec![];
        for account in accounts {
            let mut observations = BTreeSet::new(); let mut contexts = BTreeSet::new(); let mut currency = None;
            let mut endpoint = |report: &summary::Report| -> Result<Value, &'static str> {
                let rows = report.rows.iter().filter(|r| &r.account == account).collect::<Vec<_>>();
                if rows.len() != 1 { return Err("fx_split_account_missing"); }
                let row = rows[0];
                if !row.issues.is_empty() || currency.as_ref().is_some_and(|v| v != &row.currency) { return Err("fx_split_endpoint_unavailable"); }
                currency = Some(row.currency.clone());
                let mut parts = vec![(row.cash, row.converted_cash.as_ref()), (row.holdings, row.converted_holdings.as_ref())];
                if row.term_deposit_principal.is_some() { parts.push((row.term_deposit_principal, row.converted_term_deposit_principal.as_ref())); }
                let mut natives = vec![]; let mut converted = vec![]; let mut rate = None;
                for (native, value) in parts {
                    let value = value.ok_or("fx_split_conversion_missing")?;
                    if native != Some(value.native_amount) || value.request.amount != value.native_amount || value.request.owner != owner
                        || value.request.base != row.currency || value.request.quote != report.query.currency || value.request.at_ms != report.query.at_ms
                        || value.issue.is_some() || matches!(value.status, ConversionStatus::NotAvailable) { return Err("fx_split_conversion_invalid"); }
                    let r = if row.currency == report.query.currency && matches!(value.status, ConversionStatus::NativeCurrency) { "1".parse().unwrap() }
                        else { if value.observation_ids.is_empty() || value.context_ids.is_empty() { return Err("fx_split_proof_missing"); } value.rate.ok_or("fx_split_rate_missing")? };
                    if rate.is_some_and(|old| old != r) { return Err("fx_split_rate_mismatch"); }
                    rate = Some(r); natives.push(value.native_amount); converted.push(value.amount.ok_or("fx_split_conversion_missing")?);
                    observations.extend(value.observation_ids.iter().cloned()); contexts.extend(value.context_ids.iter().cloned());
                }
                Ok(Value { native: D::checked_sum_exact(&natives).map_err(|_| "fx_split_decimal_limit")?, converted: D::checked_sum_exact(&converted).map_err(|_| "fx_split_decimal_limit")?, rate: rate.ok_or("fx_split_rate_missing")? })
            };
            let opening = endpoint(&source.opening)?; let closing = endpoint(&source.closing)?;
            let currency = currency.ok_or("fx_split_currency_missing")?;
            let mut flows = vec![];
            for f in source.flows.iter().filter(|f| &f.account == account && (f.fixed_external == Some(true) || f.proof.as_deref().is_some_and(|p| p.starts_with("fund-settlement:")))) {
                if f.owner != owner || f.currency != currency || f.at_ms<=source.opening.query.at_ms || f.at_ms>source.closing.query.at_ms { return Err("fx_split_flow_invalid"); }
                flows.push(Flow { id: f.id.clone(), native: f.amount, converted: f.converted.ok_or("fx_split_flow_conversion_missing")? });
            }
            let converted_flows = D::checked_sum_exact(&flows.iter().map(|f| f.converted).collect::<Vec<_>>()).map_err(|_| "fx_split_decimal_limit")?;
            let contribution = closing.converted.checked_sub_exact(opening.converted).and_then(|v| v.checked_sub_exact(converted_flows)).map_err(|_| "fx_split_decimal_limit")?;
            inputs.push(Input { account: account.clone(), native_currency: currency, report_currency: source.closing.query.currency.clone(), opening, closing,
                external_flows: flows, fx_observation_ids: observations.into_iter().collect(), fx_context_ids: contexts.into_iter().collect(), expected_contribution: contribution });
        }
        Ok(inputs)
    };
    let mut report = match calculate() {
        Ok(inputs) => split::calculate(&source.fingerprint, inputs, expected.unwrap_or(zero)),
        Err(issue) => { let mut r = split::calculate(&source.fingerprint, vec![], zero); r.issue = Some(issue.into()); r }
    };
    report.from_ms = Some(source.opening.query.at_ms); report.to_ms = Some(source.closing.query.at_ms); report
}
