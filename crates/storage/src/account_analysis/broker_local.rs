//! Resolve a broker analysis source through the existing confirmed account relation.
use crate::{credentials::KeyRepository, financial_summary, ledger_workflow::Ledger};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct BrokerLocalSummary {
    pub broker_account: String,
    pub local_account: String,
    pub label: String,
    pub summary: financial_summary::Report,
}

impl<K: KeyRepository> Ledger<K> {
    pub fn broker_local_analysis_summary(
        &mut self,
        broker: &str,
        currency: &str,
        now: i64,
    ) -> Result<Option<BrokerLocalSummary>, String> {
        self.broker_month_read_identity()?;
        if !nanfeng_core::broker_pdf::valid_account(broker) {
            return Err("券商账户无效".into());
        }
        let Some(account) = crate::financial_files::confirmed_broker_account_at(
            self.vault.database(),
            &self.owner,
            broker,
            currency,
            now,
            None,
        )?
        else {
            return Ok(None);
        };
        let zone = match currency {
            "USD" => "America/New_York",
            "HKD" => "Asia/Hong_Kong",
            "CNY" => "Asia/Shanghai",
            _ => return Ok(None),
        };
        let (_, market_offset) = nanfeng_core::market_sessions::iana_market_date_at(now, zone)
            .map_err(|_| "账户时区无效")?;
        let inventory = self.fund_portfolio_inventory()?;
        let mut matching = inventory.scopes.iter().filter(|scope| {
            scope.groups.is_empty() && scope.cash_accounts.as_slice() == [account.as_str()]
        });
        let fund_scope = match (matching.next(), matching.next()) {
            (Some(scope), None) => Some(financial_summary::FundScopeQuery {
                id: scope.id.clone(),
                nav_max_age_ms: 4 * 86_400_000,
            }),
            _ => None,
        };
        let valuation_policy = if fund_scope.is_some() {
            financial_summary::ValuationPolicy::FundSessionInstantV5
        } else {
            financial_summary::ValuationPolicy::TradeSessionInstantV6
        };
        let query = financial_summary::Query {
            currency: currency.into(),
            at_ms: now,
            known_ms: now,
            market_offset,
            market_max_age: financial_summary::MAX_SOURCE_AGE_MS,
            fx_max_age: financial_summary::MAX_SOURCE_AGE_MS,
            valuation_policy,
            fund_scope,
        };
        let summary = self.reporting_summary(&query)?;
        let row = summary
            .rows
            .iter()
            .find(|row| row.account == account && row.currency == currency)
            .ok_or("已确认的本地账户与估值范围已变化")?;
        Ok(Some(BrokerLocalSummary {
            broker_account: broker.into(),
            local_account: account,
            label: row.label.clone(),
            summary,
        }))
    }
}
