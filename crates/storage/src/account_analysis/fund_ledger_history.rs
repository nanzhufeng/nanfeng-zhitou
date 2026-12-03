//! Read-only history over a fixed identity, source prefix and knowledge cutoff.
use crate::{
    credentials::KeyRepository,
    financial_summary::{self, Report},
    ledger_workflow::Ledger,
};
use nanfeng_core::{
    account_analysis::{
        calendar::{self, Calendar},
        performance::{self, Segment},
    },
    decimal::DecimalValue as D,
    portfolio_returns::scoped::Input,
};
use std::collections::BTreeSet;
const DAY: i64 = 86_400_000;
fn sum(values: impl Iterator<Item = Option<D>>) -> Option<D> {
    D::checked_sum_exact(&values.collect::<Option<Vec<_>>>()?).ok()
}
pub(super) struct History {
    pub segments: Vec<Segment>,
    pub performance: performance::Performance,
    pub calendar: Calendar,
    pub issues: Vec<String>,
}
impl<K: KeyRepository> Ledger<K> {
    pub(super) fn fund_ledger_history(
        &mut self,
        summary: &Report,
        accounts: &[String],
        from: Option<&str>,
        end: i64,
        nav_source: &super::FundNavSource,
        nav_observations: &[nanfeng_core::fund_nav::FundNavObservation],
    ) -> Result<History, String> {
        let portfolio = summary.fund_portfolio.as_ref().ok_or("基金历史范围缺失")?;
        let scope = &portfolio.scope;
        let selected: BTreeSet<_> = accounts.iter().map(String::as_str).collect();
        let account = selected.iter().copied().collect::<Vec<_>>().join(":");
        let currency = &summary.query.currency;
        let mut result = History {
            segments: vec![],
            performance: performance::calculate(&account, currency, &[])?,
            calendar: calendar::build_nav_dates(&account, currency, &[], &[])?,
            issues: vec![],
        };
        if scope.cash_accounts.is_empty() {
            result
                .issues
                .push("当前统计范围仅含所选基金持仓，不含现金账户".into());
        }
        // Cash is explicitly shared by this scope. A channel subset cannot silently
        // inherit another channel's cash without an independently confirmed mapping.
        if scope
            .groups
            .iter()
            .any(|g| !selected.contains(g.account.as_str()))
        {
            result
                .issues
                .push("所选渠道与已确认现金范围不一致，请使用完整统计范围".into());
            return Ok(result);
        }
        let prefix = summary
            .cursor
            .funds
            .as_ref()
            .ok_or("基金历史来源前缀缺失")?;
        let sources = self
            .vault
            .database()
            .read(|cn| {
                let ids = cn
                    .prepare("SELECT id FROM fund_statement_snapshots WHERE rowid<=?1")?
                    .query_map([prefix.statements], |r| r.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()?;
                ids.iter()
                    .map(|id| {
                        crate::fund_statement_snapshots::load_connection(cn, id)
                            .map_err(|_| rusqlite::Error::InvalidQuery)
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_err(|_| "基金历史声明校验失败")?;
        let mut candidates = BTreeSet::new();
        for group in scope
            .groups
            .iter()
            .filter(|g| selected.contains(g.account.as_str()))
        {
            for source in sources.iter().filter(|s| {
                s.owner == self.owner
                    && s.account == group.account
                    && s.catalog == group.catalog
                    && s.fund == group.fund
                    && s.recorded_ms <= summary.query.known_ms
                    && s.disclosure_date_ms <= summary.query.known_ms
                    && s.as_of_ms <= end
                    && s.status == nanfeng_core::fund_reconciliation::FundSnapshotStatus::Confirmed
            }) {
                candidates.insert(source.nav_date_ms / DAY * DAY);
            }
            // Every row is hash/canonical-validated, even if it is not yet disclosed.
            if let Some(currency) = portfolio
                .rows
                .iter()
                .find(|r| r.group.id == group.id)
                .and_then(|r| r.currency.as_deref())
            {
                for nav in nav_observations.iter().filter(|v|v.catalog==group.catalog && v.fund==group.fund && v.currency==currency && v.kind==nanfeng_core::fund_nav::FundNavKind::OfficialDisclosed) {
                    if nav.collected_ms <= summary.query.known_ms
                        && nav
                            .disclosure_date_ms
                            .is_some_and(|d| d <= summary.query.known_ms)
                        && nav.nav_date_ms.is_some_and(|d| d <= end)
                    {
                        candidates.insert(nav.nav_date_ms.unwrap() / DAY * DAY);
                    }
                }
            }
        }
        let order_sources = self.fund_profit_order_source_book(summary)?;
        for group in scope
            .groups
            .iter()
            .filter(|g| selected.contains(g.account.as_str()))
        {
            let mut offset = 0;
            loop {
                let page = order_sources.page(&group.id, offset)?;
                if page.total > 2000 {
                    return Err("基金订单超过本次读取范围".into());
                }
                for source in page.rows {
                    if source.lifecycle == "confirmed" {
                        for c in source.confirmations {
                            let at = c.nav_date_ms.unwrap_or(c.confirmation_date_ms);
                            if at <= end {
                                candidates.insert(at / DAY * DAY);
                            }
                        }
                    }
                }
                let Some(next) = page.next_offset else { break };
                offset = next;
            }
        }
        if candidates.len() > 1201 {
            return Err("基金历史超过本次读取范围，请缩小范围".into());
        }
        let cash_accounts=scope.cash_accounts.iter().cloned().collect::<BTreeSet<_>>();
        let trades=super::securities_ledger::trades_at(self.vault.database(),&self.owner,summary,&cash_accounts,end)?;
        let mut templates=std::collections::BTreeMap::new();
        for t in trades {templates.entry((t.account.clone(),t.catalog.clone(),t.instrument.clone())).or_insert(t);}
        let security_cash=if templates.is_empty(){vec![]}else{super::securities_cash::read(self.vault.database(),&self.owner,summary,&templates,&cash_accounts,0,end)?.records};
        let mut values = vec![];
        for date in candidates {
            let mut query = summary.query.clone();
            query.at_ms = super::valuation_time::end(&summary.query,date,end);
            let report = financial_summary::compute(
                self.vault.database(),
                &self.owner,
                &query,
                &summary.cursor,
            )?;
            let report=super::fund_ledger_nav::project(report,nav_source,nav_observations)?;
            let profit =
                crate::fund_performance::current(self.vault.database(), &self.owner, &report)?;
            let rows = report
                .fund_portfolio
                .as_ref()
                .ok_or("基金历史估值未衔接")?
                .rows
                .iter()
                .filter(|r| selected.contains(r.group.account.as_str()))
                .collect::<Vec<_>>();
            let exact=rows.iter().all(|r|r.issues.is_empty()&&r.currency.as_deref()==Some(currency)&&(r.confirmed_shares==Some("0".parse().unwrap())||matches!(r.nav,nanfeng_core::fund_nav::FundNavResolution::Official{nav_date_ms,..}if nav_date_ms/DAY*DAY==date)));
            if !exact || rows.is_empty() {
                continue;
            }
            // Ordinary assets share the allocation valuation owner. Every nonzero
            // security must have a quote on this exact observation date.
            let cash_accounts=scope.cash_accounts.iter().cloned().collect::<BTreeSet<_>>();
            let (ordinary,ordinary_issues)=super::securities_history::ordinary_entries(
                self.vault.database(),&self.owner,&report,&cash_accounts,date)?;
            if !ordinary_issues.is_empty() || ordinary.iter().any(|e|e.source_date!=date || e.value.is_none()) {
                continue;
            }
            let Some(total)=sum(rows.iter().map(|r|r.value).chain(ordinary.iter().map(|e|e.value))) else {continue};
            let mut group_profit = std::collections::BTreeMap::new();
            for row in &rows {
                let costs = super::fund_ledger_costs::read(
                    self.vault.database(),
                    &self.owner,
                    &report,
                    &row.group,
                    report.query.at_ms,
                )?;
                let value = profit
                    .rows
                    .iter()
                    .find(|r| r.group_id == row.group.id)
                    .and_then(|r| r.cumulative)
                    .map(|v| {
                        v.checked_sub_exact(costs.settlement_fee)
                            .map_err(|_| "基金贡献超过精确范围")
                    })
                    .transpose()?;
                group_profit.insert(
                    row.group.id.clone(),
                    (value, row.confirmed_shares == Some("0".parse().unwrap())),
                );
            }
            let prices = rows
                .iter()
                .filter_map(|r| match &r.nav {
                    nanfeng_core::fund_nav::FundNavResolution::Official { nav, .. } => Some((
                        (
                            r.group.account.clone(),
                            r.group.catalog.clone(),
                            r.group.fund.clone(),
                        ),
                        *nav,
                    )),
                    _ => None,
                })
                .collect::<std::collections::BTreeMap<_, _>>();
            let positions=if templates.is_empty(){None}else{Some(super::securities_ledger::project(self.vault.database(),&self.owner,&report,&templates,&cash_accounts)?)};
            values.push((date, total, group_profit, report.fingerprint, prices,positions));
        }
        let mut full = vec![];
        let mut interval_sources = std::collections::BTreeMap::new();
        for pair in values.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            // The established scope owner classifies actual cash records against the
            // same frozen prefix. In-scope settlements are internal; omitted cash legs
            // remain external. Unknown cash is never inferred from a matching balance.
            let mut query = summary.query.clone();
            query.at_ms = super::valuation_time::end(&summary.query,b.0,end);
            let source = crate::portfolio_returns::scoped::source(
                self.vault.database(),
                &self.owner,
                &crate::portfolio_returns::scoped::Query {
                    summary: query,
                    from_ms: super::valuation_time::end(&summary.query,a.0,end),
                },
                &summary.cursor,
            )?;
            interval_sources.insert((a.0,b.0),source.clone());
            let mut flows = source
                .flows
                .iter()
                .map(|f| nanfeng_core::portfolio_returns::scoped::Flow {
                    id: f.id.clone(),
                    at_ms: super::valuation_time::key(&summary.query,f.at_ms),
                    amount: f.converted,
                    external: f.fixed_external,
                })
                .collect::<Vec<_>>();
            let mut points = vec![];
            let external = source
                .flows
                .iter()
                .filter(|f| f.fixed_external == Some(true))
                .collect::<Vec<_>>();
            // Only same-NAV-date, explicitly zero-fee actual settlements establish a
            // before/after boundary without extra user valuations. A net balance match
            // or an unitemized fee never proves this condition.
            let same_nav_zero_fee = !external.is_empty()
                && external.iter().all(|f| {
                    let Ok(r) = serde_json::from_str::<crate::fund_settlements::Receipt>(&f.source)
                    else {
                        return false;
                    };
                    let p = &r.preview;
                    f.proof.as_deref() == Some(format!("fund-only-settlement:{}", p.id).as_str())
                        && p.amounts.fee_amount == Some("0".parse().unwrap())
                        && p.amounts.actual_amount == p.amounts.confirmed_amount
                        && super::valuation_time::key(&summary.query,f.at_ms) == b.0
                        && p.confirmation
                            .nav_date_ms
                            .is_some_and(|ms| ms / DAY * DAY == b.0)
                        && b.4.get(&(
                            p.order.account.clone(),
                            p.order.catalog.clone(),
                            p.order.fund.clone(),
                        )) == p.confirmation.confirmed_nav.as_ref()
                });
            if same_nav_zero_fee {
                if let Some(net) = sum(flows
                    .iter()
                    .filter(|f| f.external == Some(true))
                    .map(|f| f.amount))
                {
                    if let Ok(before) = b.1.checked_sub_exact(net) {
                        let id = if external.len() == 1 {
                            external[0].id.clone()
                        } else {
                            format!("fund-nav-{}", source.fingerprint)
                        };
                        flows.retain(|f| f.external != Some(true));
                        flows.push(nanfeng_core::portfolio_returns::scoped::Flow {
                            id: id.clone(),
                            at_ms: b.0,
                            amount: Some(net),
                            external: Some(true),
                        });
                        points.push(nanfeng_core::portfolio_returns::scoped::Point {
                            flow_id: id,
                            before,
                            after: b.1,
                            evidence: format!(
                                "same official NAV date, explicit zero settlement fee: {}",
                                source.fingerprint
                            ),
                        });
                    }
                }
            }
            // This read version has independently verified both exact same-date
            // endpoint values above. The legacy scope owner still classifies flows,
            // but its statement-only price availability does not own these new values.
            // All cash, fee/tax, identity and external-boundary disputes remain.
            let mut issues = source.issues.into_iter().filter(|issue|!matches!(issue.as_str(),"opening_scope_value_incomplete"|"closing_scope_value_incomplete")).collect::<Vec<_>>();
            if flows.iter().any(|f| f.external.is_none()) {
                issues.push("现金资金流边界尚未确认，请核对出入金或收支类别".into());
            }
            full.push(Segment {
                account: account.clone(),
                currency: currency.clone(),
                source: format!("{}:{}", b.3, source.fingerprint),
                input: Input {
                    from_ms: a.0,
                    to_ms: b.0,
                    opening: Some(a.1),
                    closing: Some(b.1),
                    flows,
                    points,
                    reviewed: issues.is_empty(),
                    approximate_requested: false,
                    issues,
                    fee_tax_proofs: vec![],
                },
            });
        }
        let requested = from
            .map(|f| {
                chrono::NaiveDate::parse_from_str(f, "%Y-%m-%d")
                    .map_err(|_| "基金起点日期无效")
                    .map(|d| d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis() - DAY)
            })
            .transpose()?;
        let visible = full
            .iter()
            .filter(|s| requested.is_none_or(|opening| s.input.from_ms >= opening))
            .cloned()
            .collect::<Vec<_>>();
        if requested
            .is_some_and(|opening| visible.first().is_none_or(|s| s.input.from_ms != opening))
        {
            result
                .issues
                .push("所选起点缺少前一日正式净值，收益从范围内首个可核对区间开始".into());
        }
        result.performance = performance::calculate(&account, currency, &visible)?;
        result.segments = visible.clone();
        result.calendar = calendar::build_nav_dates(&account, currency, &full, &[])?;
        result.calendar.stage = calendar::build_nav_dates(&account, currency, &visible, &[])?.stage;
        let fx=financial_summary::fx_inputs(self.vault.database(),&self.owner,&summary.cursor)?;
        for cell in result
            .calendar
            .days
            .iter_mut()
            .chain(&mut result.calendar.weeks)
            .chain(&mut result.calendar.months)
            .chain(&mut result.calendar.years)
            .chain(&mut result.calendar.stage)
        {
            let Some(a) = values.iter().find(|v| v.0 == cell.from_ms - DAY) else {
                continue;
            };
            let Some(b) = values.iter().find(|v| v.0 == cell.to_ms) else {
                continue;
            };
            if let (Some(begin),Some(closing))=(&a.5,&b.5){
                super::securities_history::add_contributions(&self.owner,begin,closing,&security_cash,cell)?;
            }
            for group in &scope.groups {
                let before = a.2.get(&group.id).and_then(|v| v.0);
                let after = b.2.get(&group.id).and_then(|v| v.0);
                let profit = after
                    .zip(before)
                    .map(|(a, b)| a.checked_sub_exact(b).map_err(|_| "基金贡献超过精确范围"))
                    .transpose()?;
                cell.contributions.push(calendar::Contribution {
                    reporting_profit:None,
                    id: group.id.clone(),
                    symbol: group.fund_code.clone(),
                    name: group.fund_code.clone(),
                    currency: currency.clone(),
                    profit,
                    rate: None,
                    closed: b.2.get(&group.id).is_some_and(|v| v.1),
                });
            }
            let key=(a.0,b.0);
            if !interval_sources.contains_key(&key) {
                let mut q=summary.query.clone();q.at_ms=super::valuation_time::end(&summary.query,b.0,end);
                let source=crate::portfolio_returns::scoped::source(self.vault.database(),&self.owner,&crate::portfolio_returns::scoped::Query{summary:q,from_ms:super::valuation_time::end(&summary.query,a.0,end)},&summary.cursor)?;
                interval_sources.insert(key,source);
            }
            let source=&interval_sources[&key];
            for contribution in &mut cell.contributions {contribution.reporting_profit=super::reporting::profit(&fx,&self.owner,&source.closing,&contribution.currency,contribution.profit);}
            if !cash_accounts.is_empty() {
                let funds=sum(cell.contributions.iter().filter(|r|scope.groups.iter().any(|g|g.id==r.id)).map(|r|r.profit));
                let ordinary=cell.profit.zip(funds).and_then(|(p,f)|p.checked_sub_exact(f).ok());
                cell.fx_split=Some(super::reporting::split(&self.owner,source,&cash_accounts,ordinary));
            }
        }
        if full.is_empty() {
            result
                .issues
                .push("至少需要两个所有所选基金均有正式净值且现金范围可核对的日期".into());
        }
        Ok(result)
    }
}
