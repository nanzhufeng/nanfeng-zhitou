//! Confirmed account capital history, independent of position cost and chart window.
use crate::decimal::DecimalValue as D;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    pub at_ms: i64,
    pub amount: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceFlow {
    pub date: String,
    pub amount: D,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceHistory {
    pub start_date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub through_date: Option<String>,
    pub opening: D,
    pub flows: Vec<SourceFlow>,
}
impl SourceHistory {
    pub fn bind(
        &self,
        account: &str,
        currency: &str,
        through: &str,
        source: &str,
    ) -> Result<Basis, String> {
        let day = |v: &str| {
            v.parse::<jiff::civil::Date>()
                .map_err(|_| "本金日期无效".to_owned())?
                .to_zoned(jiff::tz::TimeZone::UTC)
                .map(|d| d.timestamp().as_millisecond())
                .map_err(|_| "本金日期无效".to_owned())
        };
        let through_ms = day(self.through_date.as_deref().unwrap_or(through))?;
        let basis = Basis {
            account: account.into(),
            currency: currency.into(),
            source: source.into(),
            from_ms: day(&self.start_date)?,
            through_ms,
            opening: self.opening,
            flows: self
                .flows
                .iter()
                .map(|f| {
                    Ok(Flow {
                        at_ms: day(&f.date)?,
                        amount: f.amount,
                    })
                })
                .collect::<Result<_, String>>()?,
        };
        basis.principal_at(basis.through_ms)?;
        Ok(basis)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Basis {
    pub account: String,
    pub currency: String,
    pub source: String,
    pub from_ms: i64,
    pub through_ms: i64,
    pub opening: D,
    pub flows: Vec<Flow>,
}
impl Basis {
    pub fn principal_at(&self, at: i64) -> Result<D, String> {
        if self.account.is_empty()
            || self.source.is_empty()
            || self.currency.len() != 3
            || !self.currency.bytes().all(|b| b.is_ascii_uppercase())
            || self.from_ms < 0
            || self.through_ms < self.from_ms
            || at < self.from_ms
            || at > self.through_ms
            || !self.opening.is_positive()
            || self.flows.len() > 2000
            || self
                .flows
                .iter()
                .any(|f| f.at_ms <= self.from_ms || f.at_ms > self.through_ms)
            || self.flows.windows(2).any(|w| w[0].at_ms > w[1].at_ms)
        {
            return Err("本金起点、逐笔投入日期或覆盖范围无效".into());
        }
        self.flows
            .iter()
            .filter(|f| f.at_ms <= at)
            .try_fold(self.opening, |v, f| {
                v.checked_add_exact(f.amount)
                    .map_err(|_| "本金超过精确范围".into())
            })
    }
}
