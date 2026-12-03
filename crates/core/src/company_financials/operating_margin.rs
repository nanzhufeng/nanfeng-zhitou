//! Disclosed operating income divided by revenue from the exact same report.
use super::*;
use rust_decimal::Decimal;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatingMarginStatus { Available, Missing, NonPositiveRevenue, Overflow }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperatingMargin {
    pub status: OperatingMarginStatus,
    pub percent: Option<DecimalValue>,
}

/// The caller has already selected the source and correction at both query times.
/// No net-income substitution, period annualization, tax estimate or unit conversion.
pub(super) fn read_operating_margin(parent:&CashSnapshot, supplement:&FinancialSupplement) -> OperatingMargin {
    let absent = |status| OperatingMargin { status, percent:None };
    let Some(revenue) = parent.revenue.map(|v|v.decimal()) else { return absent(OperatingMarginStatus::Missing) };
    if revenue <= Decimal::ZERO { return absent(OperatingMarginStatus::NonPositiveRevenue) }
    let Some(income) = supplement.draft.values.get(&FinancialField::OperatingIncome) else { return absent(OperatingMarginStatus::Missing) };
    match income.decimal().checked_div(revenue).and_then(|v|v.checked_mul(Decimal::from(100))) {
        Some(value) => OperatingMargin { status:OperatingMarginStatus::Available, percent:Some(DecimalValue::from_decimal(value.round_dp(8))) },
        None => absent(OperatingMarginStatus::Overflow),
    }
}
