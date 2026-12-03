//! Independent costs are explanatory components; net confirmations already
//! include distribution deductions. Only additional settlement fees adjust PNL.
use crate::{financial_summary::Report, fund_portfolio::Group, vault::EncryptedDatabase};
use nanfeng_core::{decimal::DecimalValue as D, fund_distribution_entitlements as rights};
use std::collections::BTreeMap;
pub(super) struct Costs {
    pub fees: Option<D>,
    pub taxes: Option<D>,
    pub settlement_fee: D,
}
fn add(a: D, b: D) -> Result<D, String> {
    a.checked_add_exact(b)
        .map_err(|_| "基金费税超过精确范围".into())
}
pub(super) fn read(
    db: &EncryptedDatabase,
    owner: &str,
    summary: &Report,
    group: &Group,
    at: i64,
) -> Result<Costs, String> {
    let prefix = summary
        .cursor
        .funds
        .as_ref()
        .ok_or("基金费税来源前缀缺失")?;
    let known = summary.query.known_ms;
    let zero: D = "0".parse().unwrap();
    let (sources, receipts) = db
        .read(|cn| {
            Ok((
                crate::fund_distribution_entitlements::publications(
                    cn,
                    owner,
                    prefix.distribution_entitlements.unwrap_or(0),
                ),
                crate::fund_settlements::receipts_prefix(cn, owner, prefix.settlements),
            ))
        })
        .map_err(|_| "基金费税来源读取失败")?;
    let mut fees = None;
    let mut taxes = None;
    let mut settlement_fee = zero;
    let mut chains: BTreeMap<String, Vec<_>> = BTreeMap::new();
    for p in &sources? {
        if p.identity.owner == owner
            && p.identity.account == group.account
            && p.identity.catalog == group.catalog
            && p.identity.fund == group.fund
            && p.known_ms <= known
            && p.published_ms <= known
        {
            chains
                .entry(p.rights.distribution_ref.clone())
                .or_default()
                .push(p.clone());
        }
    }
    for chain in chains.values() {
        let refs = chain.iter().collect::<Vec<_>>();
        let p = rights::resolve(&refs)?;
        if p.rights.effective_ms > at {
            continue;
        }
        let (fee, tax) = if let Some(events) = &p.cost_events {
            rights::cost_totals_at(events, at)?
        } else {
            (
                if p.rights.fee_effective_ms.is_some_and(|t| t <= at) {
                    p.rights.fee
                } else {
                    zero
                },
                if p.rights.tax_effective_ms.is_some_and(|t| t <= at) {
                    p.rights.tax
                } else {
                    zero
                },
            )
        };
        fees = Some(add(fees.unwrap_or(zero), fee)?);
        taxes = Some(add(taxes.unwrap_or(zero), tax)?);
    }
    for r in receipts? {
        let o = &r.preview.order;
        if r.recorded_ms > known
            || r.preview.amounts.settlement_ms > at
            || o.owner != owner
            || o.account != group.account
            || o.catalog != group.catalog
            || o.fund != group.fund
        {
            continue;
        }
        if let Some(fee) = r.preview.amounts.fee_amount {
            fees = Some(add(fees.unwrap_or(zero), fee)?);
            settlement_fee = add(settlement_fee, fee)?;
        }
    }
    let negative = |v: Option<D>| {
        v.map(|v| {
            zero.checked_sub_exact(v)
                .map_err(|_| "基金费税超过精确范围".to_owned())
        })
        .transpose()
    };
    Ok(Costs {
        fees: negative(fees)?,
        taxes: negative(taxes)?,
        settlement_fee,
    })
}
