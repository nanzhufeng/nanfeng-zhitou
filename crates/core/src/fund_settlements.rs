//! Independent settlement evidence is not inferred from a fund confirmation.
use crate::{
    cash_analysis::FlowKind,
    decimal::DecimalValue,
    events::AccountContext,
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind, MAX_TIME_MS},
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementWire {
    pub order_id: String,
    pub confirmation_id: String,
    pub order_source_fingerprint: String,
    pub confirmation_evidence_fingerprint: String,
    pub currency: String,
    pub source: String,
    pub source_ref: String,
    pub status: String,
    pub settlement_ms: Option<i64>,
    pub actual_amount: Option<DecimalValue>,
    pub fee_amount: Option<DecimalValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split: Option<SettlementSplit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge: Option<SettlementMerge>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementSplit {
    pub part_index: u32,
    pub part_count: u32,
    pub total_actual_amount: DecimalValue,
    pub total_fee_amount: Option<DecimalValue>,
}
/// One bank cash movement allocated to several independently confirmed orders.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementMerge {
    pub allocation_index: u32,
    pub allocation_count: u32,
    pub cash_source: String,
    pub cash_source_ref: String,
    pub total_actual_amount: DecimalValue,
    pub total_fee_amount: Option<DecimalValue>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettlementAmounts {
    pub confirmed_amount: DecimalValue,
    pub actual_amount: DecimalValue,
    pub cash_amount: DecimalValue,
    pub fee_amount: Option<DecimalValue>,
    pub difference_from_confirmation: DecimalValue,
    pub unexplained_difference: Option<DecimalValue>,
    pub settlement_ms: i64,
    pub confirmation_ms: i64,
    pub cash_account_flow: FlowKind,
    pub portfolio_flow: FlowKind,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Assessment {
    Ready { amounts: SettlementAmounts },
    Unknown { reason: String },
    Blocked { reason: String },
}
/// Audited allocations sharing one actual Journal cash event. Amounts come from assess.
pub struct CashAllocation<'a> {
    pub wire: &'a SettlementWire,
    pub order_id: &'a str,
    pub context: &'a AccountContext,
    pub cash_event_id: &'a str,
    pub amounts: &'a SettlementAmounts,
}
pub fn merged_cash_complete(rows: &[CashAllocation<'_>]) -> bool {
    let Some(first) = rows.first() else { return false };
    let Some(merge) = first.wire.merge.as_ref() else { return false };
    if rows.len() != merge.allocation_count as usize { return false }
    let mut indices = std::collections::BTreeSet::new();
    let mut orders = std::collections::BTreeSet::new();
    let mut sources = std::collections::BTreeSet::new();
    let mut actual: DecimalValue = "0".parse().unwrap();
    let mut fees = actual;
    for row in rows {
        let Some(m) = row.wire.merge.as_ref() else { return false };
        if row.wire.split.is_some() || m.allocation_count < 2 || m.allocation_count > 100
            || m.allocation_index == 0 || m.allocation_index > m.allocation_count
            || m.cash_source != merge.cash_source || m.cash_source_ref != merge.cash_source_ref
            || m.allocation_count != merge.allocation_count || m.total_actual_amount != merge.total_actual_amount
            || m.total_fee_amount != merge.total_fee_amount || row.context != first.context
            || row.cash_event_id != first.cash_event_id
            || row.amounts.settlement_ms != first.amounts.settlement_ms
            || row.amounts.cash_amount != first.amounts.cash_amount
            || !indices.insert(m.allocation_index) || !orders.insert(row.order_id)
            || !sources.insert((&row.wire.source, &row.wire.source_ref))
        { return false }
        let Ok(next) = actual.checked_add_exact(row.amounts.actual_amount) else { return false };
        actual = next;
        match (merge.total_fee_amount, row.wire.fee_amount) {
            (Some(_), Some(fee)) => {
                let Ok(next) = fees.checked_add_exact(fee) else { return false };
                fees = next;
            },
            (None, None) => {},
            _ => return false,
        }
    }
    actual == merge.total_actual_amount && merge.total_fee_amount.is_none_or(|total| total == fees)
}
pub fn assess(
    owner: &str,
    order: &FundOrder,
    confirmation: Option<&FundOrderConfirmation>,
    terminated: bool,
    wire: &SettlementWire,
    cash: &AccountContext,
    now: i64,
) -> Assessment {
    let blocked = |s: &str| Assessment::Blocked { reason: s.into() };
    let unknown = |s: &str| Assessment::Unknown { reason: s.into() };
    if order.validate().is_err()
        || cash.validate().is_err()
        || cash.owner != owner
        || order.owner != owner
        || cash.currency != order.currency
        || wire.currency != order.currency
        || wire.order_id != order.id
        || wire.order_source_fingerprint != order.source_fingerprint
        || !(0..=MAX_TIME_MS).contains(&now)
    {
        return blocked("identity_currency_or_source_mismatch");
    }
    if terminated {
        return blocked("terminated_order");
    }
    if order.reverses.is_some() {
        return blocked("reversal_requires_review");
    }
    if order.kind == FundOrderKind::OpeningPosition {
        return blocked("opening_position_has_no_external_cash");
    }
    if order.kind == FundOrderKind::ReinvestDividend {
        return blocked("internal_reinvestment_has_no_external_cash");
    }
    let Some(c) = confirmation else {
        return unknown("missing_confirmation");
    };
    if c.validate_for(order).is_err()
        || wire.confirmation_id != c.id
        || wire.confirmation_evidence_fingerprint != c.evidence_fingerprint
    {
        return blocked("confirmation_source_mismatch");
    }
    if c.confirmation_date_ms > now || c.disclosure_date_ms > now {
        return unknown("confirmation_not_yet_available");
    }
    let label = |s: &str| {
        !s.is_empty() && s.len() <= 256 && s.trim() == s && !s.chars().any(char::is_control)
    };
    if !label(&wire.source) || !label(&wire.source_ref) {
        return blocked("missing_stable_settlement_source");
    }
    if wire.status != "settled" {
        return unknown("settlement_not_confirmed");
    }
    let (Some(at), Some(actual), Some(confirmed)) =
        (wire.settlement_ms, wire.actual_amount, c.confirmed_value)
    else {
        return unknown("missing_actual_date_amount_or_confirmed_value");
    };
    if !(0..=now).contains(&at)
        || actual.decimal() <= rust_decimal::Decimal::ZERO
        || wire
            .fee_amount
            .is_some_and(|x| x.decimal() < rust_decimal::Decimal::ZERO)
    {
        return blocked("invalid_settlement_date_amount_or_fee");
    }
    if let Some(split) = &wire.split {
        if split.part_count < 2
            || split.part_count > 100
            || split.part_index == 0
            || split.part_index > split.part_count
            || split.total_actual_amount.decimal() <= rust_decimal::Decimal::ZERO
            || split.total_actual_amount.decimal() < actual.decimal()
            || split.total_fee_amount.is_some_and(|x| x.decimal() < rust_decimal::Decimal::ZERO)
            || split.total_fee_amount.is_some() != wire.fee_amount.is_some()
            || split.total_fee_amount.is_some_and(|x| wire.fee_amount.is_some_and(|fee| x.decimal() < fee.decimal()))
        {
            return blocked("invalid_split_settlement");
        }
    }
    if let Some(merge) = &wire.merge {
        if wire.split.is_some()
            || merge.allocation_count < 2
            || merge.allocation_count > 100
            || merge.allocation_index == 0
            || merge.allocation_index > merge.allocation_count
            || !label(&merge.cash_source)
            || !label(&merge.cash_source_ref)
            || (merge.cash_source == wire.source && merge.cash_source_ref == wire.source_ref)
            || merge.total_actual_amount.decimal() <= actual.decimal()
            || merge.total_fee_amount.is_some_and(|x| x.decimal() < rust_decimal::Decimal::ZERO)
            || merge.total_fee_amount.is_some() != wire.fee_amount.is_some()
            || merge.total_fee_amount.is_some_and(|x| wire.fee_amount.is_some_and(|fee| x.decimal() < fee.decimal()))
        {
            return blocked("invalid_merged_settlement");
        }
    }
    let zero: DecimalValue = "0".parse().unwrap();
    let calculate = || -> Result<SettlementAmounts, crate::decimal::DecimalOverflow> {
        let out = order.kind == FundOrderKind::Subscribe;
        let cash_actual = wire.merge.as_ref().map_or(actual, |m| m.total_actual_amount);
        let cash_amount = if out {
            zero.checked_sub_exact(cash_actual)?
        } else {
            cash_actual
        };
        let comparison_actual = wire.split.as_ref().map_or(actual, |s| s.total_actual_amount);
        let comparison_fee = wire.split.as_ref().map_or(wire.fee_amount, |s| s.total_fee_amount);
        let expected = comparison_fee
            .map(|fee| {
                if out {
                    confirmed.checked_add_exact(fee)
                } else {
                    confirmed.checked_sub_exact(fee)
                }
            })
            .transpose()?;
        Ok(SettlementAmounts {
            confirmed_amount: confirmed,
            actual_amount: actual,
            cash_amount,
            fee_amount: wire.fee_amount,
            difference_from_confirmation: comparison_actual.checked_sub_exact(confirmed)?,
            unexplained_difference: expected.map(|x| comparison_actual.checked_sub_exact(x)).transpose()?,
            settlement_ms: at,
            confirmation_ms: c.confirmation_date_ms,
            cash_account_flow: FlowKind::External,
            portfolio_flow: FlowKind::Uncertain,
        })
    };
    match calculate() {
        Ok(amounts) => Assessment::Ready { amounts },
        Err(_) => blocked("numeric_limit"),
    }
}
