use nanfeng_core::account_analysis::{
    benchmarks::Comparison,
    performance::Performance,
    risk::{self, Benchmark, Observation, Report},
};
pub(super) fn read(
    account: &str,
    currency: &str,
    performance: &Performance,
    comparisons: &[Comparison],
) -> Report {
    read_with_calendar(account,currency,performance,comparisons,&[])
}
pub(super) fn read_with_calendar(account:&str,currency:&str,performance:&Performance,comparisons:&[Comparison],closed:&[risk::ClosedDate])->Report {
    let mut own = risk::observations(performance);
    if performance.account != account || performance.currency != currency {
        for o in &mut own {
            o.certified = false
        }
    }
    let benchmarks = comparisons
        .iter()
        .map(|b| Benchmark {
            id: b.id.clone(),
            currency: b.currency.clone(),
            observations: b
                .points
                .iter()
                .filter_map(|p| {
                    Some(Observation {
                        from_ms: p.from_ms,
                        to_ms: p.at_ms,
                        rate: p.period_twr.clone()?,
                        source: b.source.clone(),
                        certified: b.issue.is_none() && p.risk_dates_aligned,
                    })
                })
                .collect(),
        })
        .collect::<Vec<_>>();
    let mut report = risk::calculate_sessions(currency, &own, &benchmarks, closed);
    if performance.account == account && performance.currency == currency {
        report.reported_daily = performance.reported_daily.as_ref().map(risk::reported_daily);
    }
    report
}
