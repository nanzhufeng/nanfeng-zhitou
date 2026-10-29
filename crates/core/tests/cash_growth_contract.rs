use nanfeng_core::{cash_quality::{*,growth::*},decimal::DecimalValue as D,research::ResearchScope};
fn d(v:&str)->D{v.parse().unwrap()}
fn ms(v:&str)->i64{format!("{v}T00:00:00Z").parse::<jiff::Timestamp>().unwrap().as_millisecond()}
fn series()->CashSeries{CashSeries{scope:ResearchScope{owner:"1".repeat(32),catalog:"2".repeat(32),entity:"3".repeat(32)},currency:"USD".into(),accounting_basis:"GAAP consolidated".into(),share_basis:"same diluted split-adjusted basis".into(),fiscal_definition:"December year end".into(),provider:"annual report".into(),income_comparable:true}}
fn annual(year:u32,fcf:&str,shares:&str)->CashSnapshot{CashSnapshot{id:format!("{year:032x}"),series:series(),period:CashPeriod{start:format!("{year}-01-01"),end:format!("{year}-12-31"),fiscal_year:format!("FY{year}"),kind:PeriodKind::Annual},amount_scale:UnitScale::Units,share_scale:UnitScale::Units,operating:Some(d(fcf).checked_add_exact(d("200")).unwrap()),cash_capex:Some(d("200")),diluted_shares:Some(d(shares)),share_compensation:None,net_income:None,revenue:None,source_record:"a".repeat(32),document_sha256:"b".repeat(64),observed_ms:ms("2025-03-01"),published_ms:None,recorded_ms:ms("2025-03-02"),quality:SourceQuality::Available}}
fn query()->CashQuery{CashQuery{series:series(),window:CashWindow::Annual,period_end:"2024-12-31".into(),as_of_ms:ms("2025-03-31"),known_ms:ms("2025-03-31"),near_zero:d("0.000001"),applicability:Applicability::Applicable}}
#[test]
fn annual_three_year_cagr_and_share_decomposition_use_exact_ratios(){
 let rows=vec![annual(2021,"1000","100"),annual(2022,"1200","100"),annual(2023,"1440","100"),annual(2024,"1728","100")];let before=serde_json::to_vec(&rows).unwrap();
 let bundle=read_cash_growth(&rows,&query()).unwrap();let result=&bundle.comparisons[1];
 assert_eq!(bundle.algorithm,"cash-growth-v1");assert_eq!(result.years,3);assert_eq!(result.status,GrowthStatus::Available);assert_eq!(result.baseline_end.as_deref(),Some("2021-12-31"));
 assert_eq!(result.free_cash.total_percent,Some(d("72.8")));assert_eq!(result.free_cash.annual_percent,Some(d("20")));assert_eq!(result.shares.annual_percent,Some(d("0")));assert_eq!(result.per_share.annual_percent,Some(d("20")));assert_eq!(before,serde_json::to_vec(&rows).unwrap());
 let equal_growth=read_cash_growth(&[annual(2023,"1000","100"),annual(2024,"1200","120")],&query()).unwrap();assert_eq!(equal_growth.comparisons[0].free_cash.total_percent,Some(d("20")));assert_eq!(equal_growth.comparisons[0].shares.total_percent,Some(d("20")));assert_eq!(equal_growth.comparisons[0].per_share.total_percent,Some(d("0")));
}
#[test]
fn declining_positive_three_year_endpoints_produce_negative_cagr_without_float(){
 let rows=vec![annual(2021,"1000","100"),annual(2022,"800","100"),annual(2023,"640","100"),annual(2024,"512","100")];let r=read_cash_growth(&rows,&query()).unwrap();assert_eq!(r.comparisons[1].free_cash.annual_percent,Some(d("-20")));assert_eq!(r.comparisons[1].per_share.annual_percent,Some(d("-20")));
}
#[test]
fn five_year_growth_uses_ratio_relationship_not_subtracting_percentages(){
 let rows=[("1000","100"),("2000","120"),("4000","144"),("8000","172.8"),("16000","207.36"),("32000","248.832")].into_iter().enumerate().map(|(i,(cash,shares))|annual(2019+i as u32,cash,shares)).collect::<Vec<_>>();
 let r=read_cash_growth(&rows,&query()).unwrap();let five=&r.comparisons[2];assert_eq!(five.free_cash.annual_percent,Some(d("100")));assert_eq!(five.shares.annual_percent,Some(d("20")));assert_eq!(five.per_share.annual_percent,Some(d("66.66666667")));assert_eq!(five.free_cash.total_percent,Some(d("3100")));
}
#[test]
fn nonpositive_and_near_zero_keep_changes_and_valid_share_growth(){
 let mut rows=vec![annual(2023,"1000","100"),annual(2024,"-100","120")];let r=read_cash_growth(&rows,&query()).unwrap();let one=&r.comparisons[0];assert_eq!(one.free_cash.state,GrowthMetricState::NonPositive);assert_eq!(one.free_cash.transition,Transition::TurnedNegative);assert_eq!(one.free_cash.absolute_change,Some(d("-1100")));assert_eq!(one.per_share.annual_percent,None);assert_eq!(one.shares.total_percent,Some(d("20")));
 rows[0]=annual(2023,"-100","100");rows[1]=annual(2024,"100","120");assert_eq!(read_cash_growth(&rows,&query()).unwrap().comparisons[0].per_share.transition,Transition::TurnedPositive);
 rows[0]=annual(2023,"0.000001","100");let r=read_cash_growth(&rows,&query()).unwrap();assert_eq!(r.comparisons[0].free_cash.state,GrowthMetricState::NearZero);assert_eq!(r.comparisons[0].per_share.state,GrowthMetricState::NearZero);
 rows[0].operating=None;let r=read_cash_growth(&rows,&query()).unwrap();assert_eq!(r.comparisons[0].free_cash.state,GrowthMetricState::Missing);assert_eq!(r.comparisons[0].free_cash.current,Some(d("100")));assert_eq!(r.comparisons[0].shares.total_percent,Some(d("20")));
}
#[test]
fn missing_periods_future_knowledge_and_conflicting_sources_never_make_comparable_years(){
 let rows=vec![annual(2020,"1000","100"),annual(2022,"1200","100"),annual(2023,"1440","100"),annual(2024,"1728","100")];assert_eq!(read_cash_growth(&rows,&query()).unwrap().comparisons[1].status,GrowthStatus::PeriodGap);
 let mut limited=rows[2..].to_vec();limited[0].recorded_ms=query().known_ms+1;let r=read_cash_growth(&limited,&query()).unwrap();assert_eq!(r.comparisons[0].status,GrowthStatus::InsufficientHistory);assert_eq!(r.comparisons[0].baseline_end,None);
 let mut conflict=rows[2..].to_vec();let mut duplicate=conflict[0].clone();duplicate.id="f".repeat(32);duplicate.source_record="e".repeat(32);conflict.push(duplicate);let r=read_cash_growth(&conflict,&query()).unwrap();assert_eq!(r.comparisons[0].status,GrowthStatus::SourceUnavailable);assert_eq!(r.comparisons[0].source_status,Some(OutcomeStatus::SourceConflict));
 let mut q=query();q.series.currency="HKD".into();assert_eq!(read_cash_growth(&rows,&q).unwrap().comparisons[0].status,GrowthStatus::InsufficientHistory);
}
#[test]
fn annual_growth_never_divides_rounded_per_share_displays_and_rounds_negative_halves_away(){
 let rows=vec![annual(2023,"1","100000000000000000000"),annual(2024,"2","100000000000000000000")];let r=read_cash_growth(&rows,&query()).unwrap();assert_eq!(r.comparisons[0].per_share.base,Some(d("0")));assert_eq!(r.comparisons[0].per_share.total_percent,Some(d("100")));
 let rows=vec![annual(2023,"20000000000","100"),annual(2024,"19999999999","100")];assert_eq!(read_cash_growth(&rows,&query()).unwrap().comparisons[0].free_cash.total_percent,Some(d("-0.00000001")));
}
#[test]
fn quarter_yoy_and_ttm_yoy_use_four_intervals_and_unrounded_day_weighted_shares(){
 let mut rows=vec![];for year in [2023,2024]{for (i,(start,end)) in [("01-01","03-31"),("04-01","06-30"),("07-01","09-30"),("10-01","12-31")].into_iter().enumerate(){let mut p=annual(year,"100",if year==2023{"100"}else{["100","200","300","400"][i]});p.id=format!("{:032x}",year*10+i as u32);p.period.start=format!("{year}-{start}");p.period.end=format!("{year}-{end}");p.period.kind=PeriodKind::IndependentQuarter;rows.push(p);}}
 let mut q=query();q.window=CashWindow::Quarter;let r=read_cash_growth(&rows,&q).unwrap();assert_eq!(r.comparisons[0].intervals,4);assert_eq!(r.comparisons[0].per_share.total_percent,Some(d("-75")));
 q.window=CashWindow::Ttm;let r=read_cash_growth(&rows,&q).unwrap();let one=&r.comparisons[0];assert_eq!(one.free_cash.total_percent,Some(d("0")));assert_eq!(one.shares.total_percent,Some(d("150.54644809")));assert_eq!(one.per_share.total_percent,Some(d("-60.087241")));
}
#[test]
fn intermediate_negative_and_missing_are_explicit_without_hiding_endpoint_changes(){
 let mut rows=vec![annual(2021,"1000","100"),annual(2022,"-10","100"),annual(2023,"1440","100"),annual(2024,"1728","100")];let r=read_cash_growth(&rows,&query()).unwrap();assert!(r.comparisons[1].intermediate_non_positive);assert_eq!(r.comparisons[1].free_cash.annual_percent,Some(d("20")));
 rows[2].operating=None;let r=read_cash_growth(&rows,&query()).unwrap();assert!(r.comparisons[1].intermediate_missing);assert_eq!(r.comparisons[1].free_cash.annual_percent,Some(d("20")));
}
