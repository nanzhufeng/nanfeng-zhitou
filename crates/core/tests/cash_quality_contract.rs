use nanfeng_core::{cash_quality::*,decimal::DecimalValue as D,research::ResearchScope};
fn d(s:&str)->D{s.parse().unwrap()}
fn ms(s:&str)->i64{format!("{s}T00:00:00Z").parse::<jiff::Timestamp>().unwrap().as_millisecond()}
fn series()->CashSeries{CashSeries{scope:ResearchScope{owner:"1".repeat(32),catalog:"2".repeat(32),entity:"3".repeat(32)},currency:"USD".into(),accounting_basis:"US GAAP consolidated".into(),share_basis:"diluted weighted average; split adjusted v1".into(),fiscal_definition:"December year end".into(),provider:"annual report".into(),income_comparable:true}}
fn point(n:u32,start:&str,end:&str,kind:PeriodKind)->CashSnapshot{CashSnapshot{id:format!("{n:032x}"),series:series(),period:CashPeriod{start:start.into(),end:end.into(),fiscal_year:"FY2024".into(),kind},amount_scale:UnitScale::Units,share_scale:UnitScale::Units,operating:Some(d("1200")),cash_capex:Some(d("200")),diluted_shares:Some(d("100")),share_compensation:Some(d("100")),net_income:Some(d("500")),revenue:Some(d("2000")),source_record:"a".repeat(32),document_sha256:"b".repeat(64),observed_ms:ms("2025-03-01"),published_ms:Some(ms("2025-02-28")),recorded_ms:ms("2025-03-02"),quality:SourceQuality::Available}}
fn annual()->CashSnapshot{point(1,"2024-01-01","2024-12-31",PeriodKind::Annual)}
fn query(kind:CashWindow)->CashQuery{CashQuery{series:series(),window:kind,period_end:"2024-12-31".into(),as_of_ms:ms("2025-03-31"),known_ms:ms("2025-03-31"),near_zero:d("0.000001"),applicability:Applicability::Applicable}}
fn quarters()->Vec<CashSnapshot>{[("2024-01-01","2024-03-31","100"),("2024-04-01","2024-06-30","200"),("2024-07-01","2024-09-30","300"),("2024-10-01","2024-12-31","400")].into_iter().enumerate().map(|(i,(start,end,shares))|{let mut p=point(i as u32+1,start,end,PeriodKind::IndependentQuarter);p.operating=Some(d("200"));p.cash_capex=Some(d("100"));p.diluted_shares=Some(d(shares));p}).collect()}

#[test]
fn history_preserves_actual_periods_negative_values_and_gaps_without_filling(){
 let mut rows=vec![];for y in [2019,2020,2022,2023,2024]{let mut p=point(y,&format!("{y}-01-01"),&format!("{y}-12-31"),PeriodKind::Annual);p.period.fiscal_year=format!("FY{y}");if y==2022{p.operating=Some(d("100"));}rows.push(p);}
 let before=serde_json::to_vec(&rows).unwrap();let h=read_cash_history(&rows,&query(CashWindow::Annual)).unwrap();
 assert_eq!(h.from,"2019-12-31");assert_eq!(h.three_year_from,"2021-12-31");assert_eq!(h.points.len(),4);assert!(!h.points[0].gap_before);assert!(h.points[1].gap_before);assert!(!h.points[2].gap_before);assert_eq!(h.points[1].outcome.values.as_ref().unwrap().per_share.value,Some(d("-1")));assert_eq!(before,serde_json::to_vec(&rows).unwrap());
}
#[test]
fn history_ttm_uses_core_four_quarters_and_does_not_hide_insufficient_points(){
 let rows=quarters();let h=read_cash_history(&rows,&query(CashWindow::Ttm)).unwrap();assert_eq!(h.points.len(),4);assert_eq!(h.points[0].outcome.status,OutcomeStatus::InsufficientHistory);assert!(h.points[3].gap_before);assert_eq!(h.points[3].outcome.values.as_ref().unwrap().per_share.value,Some(d("1.59651036")));
}
#[test]
fn history_respects_known_time_series_and_selected_end_even_if_no_source(){
 let mut q=query(CashWindow::Annual);let mut hidden=annual();hidden.recorded_ms=q.known_ms+1;let h=read_cash_history(&[hidden],&q).unwrap();assert_eq!(h.points.len(),1);assert_eq!(h.points[0].outcome.status,OutcomeStatus::Missing);
 q.period_end="2024-02-29".into();let h=read_cash_history(&[],&q).unwrap();assert_eq!(h.from,"2019-02-28");assert_eq!(h.three_year_from,"2021-02-28");
}

#[test]
fn annual_standard_fcf_and_cash_ratios_are_not_issuer_adjusted_or_end_shares(){
 let original=annual();let before=serde_json::to_vec(&original).unwrap();let r=calculate_cash_quality(&[original.clone()],&query(CashWindow::Annual)).unwrap();
 assert_eq!(r.status,OutcomeStatus::Ready);let v=r.values.unwrap();
 assert_eq!(v.operating,Some(d("1200")));assert_eq!(v.free_cash,Some(d("1000")));assert_eq!(v.per_share.value,Some(d("10")));assert_eq!(v.sbc_to_fcf_percent.value,Some(d("10")));assert_eq!(v.cfo_to_income.value,Some(d("2.4")));assert_eq!(v.fcf_to_income.value,Some(d("2")));assert_eq!(v.capex_to_revenue_percent.value,Some(d("10")));
 assert_eq!(r.inputs[0].source_record,"a".repeat(32));assert_eq!(r.algorithm,ALGORITHM);assert_eq!(before,serde_json::to_vec(&original).unwrap());
}
#[test]
fn ttm_sums_four_independent_quarters_and_weights_actual_leap_year_days(){
 let rows=quarters();let r=calculate_cash_quality(&rows,&query(CashWindow::Ttm)).unwrap();assert_eq!(r.days,366);assert_eq!(r.inputs.len(),4);let v=r.values.unwrap();assert_eq!(v.free_cash,Some(d("400")));assert_eq!(v.diluted_shares,Some(d("250.54644809")));assert_eq!(v.per_share.value,Some(d("1.59651036")),"divide by the exact weighted denominator, not its rounded display");
}
#[test]
fn amount_and_share_scales_are_normalized_before_dividing(){
 let mut p=annual();p.amount_scale=UnitScale::Millions;p.share_scale=UnitScale::Millions;p.operating=Some(d("120"));p.cash_capex=Some(d("20"));p.diluted_shares=Some(d("5"));let r=calculate_cash_quality(&[p],&query(CashWindow::Annual)).unwrap().values.unwrap();assert_eq!(r.free_cash,Some(d("100000000")));assert_eq!(r.diluted_shares,Some(d("5000000")));assert_eq!(r.per_share.value,Some(d("20")));
}
#[test]
fn ytd_duplicate_overlapping_and_gapped_quarters_never_manufacture_ttm(){
 let rows=quarters();
 let mut ytd=rows.clone();ytd[3].period.kind=PeriodKind::YearToDate;ytd[3].period.start="2024-01-01".into();assert_eq!(calculate_cash_quality(&ytd,&query(CashWindow::Ttm)).unwrap().status,OutcomeStatus::InsufficientHistory);
 for start in ["2024-10-02","2024-09-30"]{let mut changed=rows.clone();changed[3].period.start=start.into();assert_eq!(calculate_cash_quality(&changed,&query(CashWindow::Ttm)).unwrap().status,OutcomeStatus::InsufficientHistory);}
 let mut duplicate=rows.clone();duplicate.push(rows[3].clone());assert_eq!(calculate_cash_quality(&duplicate,&query(CashWindow::Ttm)).unwrap().inputs.len(),4);
}
#[test]
fn revisions_are_point_in_time_and_same_observed_sources_cannot_be_arbitrarily_picked(){
 let old=annual();let mut revision=old.clone();revision.id="c".repeat(32);revision.operating=Some(d("2200"));revision.observed_ms=ms("2025-03-20");revision.recorded_ms=ms("2025-03-21");
 let mut q=query(CashWindow::Annual);q.as_of_ms=ms("2025-03-10");assert_eq!(calculate_cash_quality(&[old.clone(),revision.clone()],&q).unwrap().values.unwrap().free_cash,Some(d("1000")));
 q.as_of_ms=ms("2025-03-31");q.known_ms=ms("2025-03-20");assert_eq!(calculate_cash_quality(&[old.clone(),revision.clone()],&q).unwrap().values.unwrap().free_cash,Some(d("1000")));
 q.known_ms=ms("2025-03-31");assert_eq!(calculate_cash_quality(&[old.clone(),revision.clone()],&q).unwrap().values.unwrap().free_cash,Some(d("2000")));
 revision.observed_ms=old.observed_ms;assert_eq!(calculate_cash_quality(&[old,revision],&q).unwrap().status,OutcomeStatus::SourceConflict);
}
#[test]
fn series_currency_share_and_accounting_scope_never_mix(){
 let rows=quarters();for mode in 0..5{let mut changed=rows.clone();match mode{0=>changed[0].series.currency="HKD".into(),1=>changed[0].series.share_basis="unadjusted-v0".into(),2=>changed[0].series.accounting_basis="non GAAP".into(),3=>changed[0].series.scope.entity="f".repeat(32),_=>changed[0].series.fiscal_definition="June year end".into()};assert_eq!(calculate_cash_quality(&changed,&query(CashWindow::Ttm)).unwrap().status,OutcomeStatus::InsufficientHistory);}
}
#[test]
fn unavailable_source_quality_blocks_values_without_silent_fallback(){
 for (quality,status) in [(SourceQuality::Missing,OutcomeStatus::Missing),(SourceQuality::Stale,OutcomeStatus::Stale),(SourceQuality::Conflict,OutcomeStatus::SourceConflict),(SourceQuality::Unavailable,OutcomeStatus::Missing)]{let mut p=annual();p.quality=quality;let r=calculate_cash_quality(&[p],&query(CashWindow::Annual)).unwrap();assert_eq!(r.status,status);assert!(r.values.is_none());}
}
#[test]
fn missing_is_not_zero_but_true_zero_capex_is_retained(){
 let mut p=annual();p.cash_capex=None;let v=calculate_cash_quality(&[p.clone()],&query(CashWindow::Annual)).unwrap();assert_eq!(v.status,OutcomeStatus::Partial);let v=v.values.unwrap();assert_eq!(v.operating,Some(d("1200")));assert_eq!(v.free_cash,None);assert_eq!(v.per_share.state,MetricState::Missing);
 p.cash_capex=Some(d("0"));let v=calculate_cash_quality(&[p],&query(CashWindow::Annual)).unwrap().values.unwrap();assert_eq!(v.free_cash,Some(d("1200")));assert_eq!(v.per_share.value,Some(d("12")));
}
#[test]
fn negative_and_near_zero_denominators_do_not_become_cash_ratings(){
 let mut p=annual();p.operating=Some(d("100"));p.cash_capex=Some(d("200"));p.net_income=Some(d("-50"));let v=calculate_cash_quality(&[p.clone()],&query(CashWindow::Annual)).unwrap().values.unwrap();assert_eq!(v.per_share.value,Some(d("-1")));assert_eq!(v.sbc_to_fcf_percent.state,MetricState::NonPositiveDenominator);assert_eq!(v.fcf_to_income.state,MetricState::NonPositiveDenominator);
 p.net_income=Some(d("0.00000001"));assert_eq!(calculate_cash_quality(&[p],&query(CashWindow::Annual)).unwrap().values.unwrap().cfo_to_income.state,MetricState::NearZeroDenominator);
}
#[test]
fn unsupported_or_unknown_industry_and_incomparable_income_are_explicit(){
 for (app,status) in [(Applicability::Financial,OutcomeStatus::NotApplicable),(Applicability::Reit,OutcomeStatus::NotApplicable),(Applicability::OtherUnsupported,OutcomeStatus::NotApplicable),(Applicability::Unknown,OutcomeStatus::ApplicabilityUnknown)]{let mut q=query(CashWindow::Annual);q.applicability=app;let r=calculate_cash_quality(&[annual()],&q).unwrap();assert_eq!(r.status,status);assert!(r.values.is_none());}
 let mut p=annual();p.series.income_comparable=false;let mut q=query(CashWindow::Annual);q.series=p.series.clone();let r=calculate_cash_quality(&[p],&q).unwrap();assert_eq!(r.values.unwrap().fcf_to_income.state,MetricState::NotComparable);
}
#[test]
fn malformed_period_identity_amounts_and_duplicate_ids_are_rejected(){
 for mode in 0..7{let mut p=annual();match mode{0=>p.period.end="2024-02-30".into(),1=>p.diluted_shares=Some(d("0")),2=>p.cash_capex=Some(d("-1")),3=>p.document_sha256="not-a-sha".into(),4=>p.published_ms=Some(p.observed_ms+1),5=>p.period.start="2024-12-31".into(),_=>p.source_record="bad".into()};assert!(calculate_cash_quality(&[p],&query(CashWindow::Annual)).is_err());}
 let mut other=annual();other.net_income=Some(d("123"));assert!(calculate_cash_quality(&[annual(),other],&query(CashWindow::Annual)).is_err());
}
#[test]
fn source_boundaries_reject_invalid_queries_and_overflow_instead_of_fabricating_values(){
 let mut q=query(CashWindow::Annual);q.near_zero=d("0");assert!(calculate_cash_quality(&[annual()],&q).is_err());
 let mut p=annual();p.operating=Some(d("79228162514264337593543950335"));p.amount_scale=UnitScale::Billions;assert!(calculate_cash_quality(&[p],&query(CashWindow::Annual)).is_err());
}
#[test]
fn quarter_query_uses_only_requested_independent_quarter_and_missing_ttm_field_stays_unknown(){
 let rows=quarters();let r=calculate_cash_quality(&rows,&query(CashWindow::Quarter)).unwrap();assert_eq!(r.days,92);assert_eq!(r.inputs.len(),1);assert_eq!(r.values.unwrap().per_share.value,Some(d("0.25")));
 let mut q=query(CashWindow::Quarter);q.period_end="2024-11-30".into();assert_eq!(calculate_cash_quality(&rows,&q).unwrap().status,OutcomeStatus::Missing);
 let mut partial=rows;partial[1].operating=None;let r=calculate_cash_quality(&partial,&query(CashWindow::Ttm)).unwrap();assert_eq!(r.status,OutcomeStatus::Partial);let v=r.values.unwrap();assert_eq!(v.operating,None);assert_eq!(v.free_cash,None);assert_eq!(v.cash_capex,Some(d("400")));assert_eq!(v.per_share.state,MetricState::Missing);
}
