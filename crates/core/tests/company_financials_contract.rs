use nanfeng_core::{cash_quality::*,company_financials::*,research::ResearchScope};
fn parent()->CashSnapshot{serde_json::from_value(serde_json::json!({"id":"1".repeat(32),"series":{"scope":{"owner":"2".repeat(32),"catalog":"3".repeat(32),"entity":"4".repeat(32)},"currency":"USD","accounting_basis":"reported","share_basis":"weighted average","fiscal_definition":"December year end","provider":"annual report","income_comparable":false},"period":{"start":"2024-01-01","end":"2024-12-31","fiscal_year":"2024","kind":"annual"},"amount_scale":"millions","share_scale":"millions","operating":null,"cash_capex":null,"diluted_shares":null,"share_compensation":null,"net_income":null,"revenue":null,"source_record":"5".repeat(32),"document_sha256":"6".repeat(64),"observed_ms":1740000000000i64,"recorded_ms":1740000000001i64,"published_ms":1740000000000i64,"quality":"available"})).unwrap()}
fn point(n:u32,parent:&CashSnapshot,previous:Option<String>,time:i64,value:&str)->FinancialSupplement{FinancialSupplement{draft:FinancialSupplementDraft{id:format!("{n:032x}"),scope:parent.series.scope.clone(),cash_snapshot_id:parent.id.clone(),previous_id:previous,values:[(FinancialField::DilutedEps,value.parse().unwrap())].into_iter().collect(),eps:Some(EpsBasis{accounting:EpsAccounting::Reported,unit:EpsUnit::HundredthsCurrencyPerShare})},recorded_ms:time}}
fn query(p:&CashSnapshot,known:i64)->FinancialQuery{FinancialQuery{series:p.series.clone(),kind:PeriodKind::Annual,period_end:p.period.end.clone(),as_of_ms:1740000001000,known_ms:known}}
#[test]
fn later_correction_does_not_rewrite_earlier_knowledge_and_eps_is_not_scaled_or_inferred(){
 let p=parent();let a=point(10,&p,None,1740000000010,"125.75");let b=point(11,&p,Some(a.draft.id.clone()),1740000000020,"-2.5");let rows=vec![b.clone(),a.clone()];
 let earlier=read_disclosed_financials(&[p.clone()],&rows,&query(&p,1740000000015)).unwrap();assert_eq!(earlier.supplement,Some(a));assert_eq!(earlier.status,FinancialReadStatus::Available);
 let later=read_disclosed_financials(&[p.clone()],&rows,&query(&p,1740000000030)).unwrap();assert_eq!(later.supplement,Some(b));assert_eq!(read_disclosed_financials(&[p.clone()],&rows,&query(&p,1740000000005)).unwrap().status,FinancialReadStatus::NoSupplement);
 // The parent has neither income nor share count; source EPS is still readable, and monetary millions never scale it.
 assert!(later.snapshot.unwrap().net_income.is_none());
}
#[test]
fn source_time_series_period_and_conflicts_never_fall_back_to_a_convenient_report(){
 let p=parent();let a=point(10,&p,None,1740000000010,"1");let mut q=query(&p,1740000000030);
 q.as_of_ms=p.observed_ms-1;assert_eq!(read_disclosed_financials(&[p.clone()],&[a.clone()],&q).unwrap().status,FinancialReadStatus::NoSource);
 q=query(&p,1740000000030);q.kind=PeriodKind::IndependentQuarter;assert_eq!(read_disclosed_financials(&[p.clone()],&[a.clone()],&q).unwrap().status,FinancialReadStatus::NoSource);
 q=query(&p,1740000000030);q.series.currency="HKD".into();assert_eq!(read_disclosed_financials(&[p.clone()],&[a.clone()],&q).unwrap().status,FinancialReadStatus::NoSource);
 q=query(&p,1740000000030);let mut conflict=p.clone();conflict.id="9".repeat(32);assert_eq!(read_disclosed_financials(&[p.clone(),conflict],&[a.clone()],&q).unwrap().status,FinancialReadStatus::SourceConflict);
 let mut stale=p.clone();stale.quality=SourceQuality::Stale;assert_eq!(read_disclosed_financials(&[stale],&[a],&q).unwrap().status,FinancialReadStatus::SourceUnavailable);
 assert!(serde_json::from_value::<FinancialQuery>(serde_json::json!({"series":p.series,"kind":"ttm","period_end":"2024-12-31","as_of_ms":1740000001000i64,"known_ms":1740000001000i64})).is_err());
}
#[test]
fn broken_or_forked_corrections_are_rejected_even_when_the_query_would_use_the_first_record(){
 let p=parent();let a=point(10,&p,None,1740000000010,"1");let b=point(11,&p,Some(a.draft.id.clone()),1740000000020,"2");let c=point(12,&p,Some(a.draft.id.clone()),1740000000030,"3");
 assert!(read_disclosed_financials(&[p.clone()],&[a.clone(),b.clone(),c],&query(&p,1740000000015)).is_err());assert!(read_disclosed_financials(&[p.clone()],&[b],&query(&p,1740000001000)).is_err());
 let mut foreign=a.clone();foreign.draft.scope=ResearchScope{owner:"f".repeat(32),..a.draft.scope.clone()};assert!(read_disclosed_financials(&[p.clone()],&[foreign],&query(&p,1740000001000)).is_err());
}

#[test]
fn cumulative_eps_and_independent_quarter_eps_remain_separate_source_values(){
 let mut cumulative=parent();cumulative.period.kind=PeriodKind::YearToDate;cumulative.period.end="2024-09-30".into();let a=point(10,&cumulative,None,1740000000010,"2.75");
 let mut quarter=cumulative.clone();quarter.id="9".repeat(32);quarter.period.kind=PeriodKind::IndependentQuarter;quarter.period.start="2024-07-01".into();let b=point(11,&quarter,None,1740000000010,"0.7");
 let mut q=query(&cumulative,1740000000030);q.kind=PeriodKind::YearToDate;assert_eq!(read_disclosed_financials(&[cumulative.clone(),quarter.clone()],&[a.clone(),b.clone()],&q).unwrap().supplement,Some(a.clone()));q.kind=PeriodKind::IndependentQuarter;assert_eq!(read_disclosed_financials(&[cumulative,quarter],&[a,b.clone()],&q).unwrap().supplement,Some(b));
}

#[test]
fn gross_margin_uses_same_source_and_preserves_negative_profit_and_corrections(){
 use nanfeng_core::company_financials::gross_margin::*;
 let mut p=parent();p.revenue=Some("1023670".parse().unwrap());
 let mut a=point(10,&p,None,1740000000010,"1");a.draft.values.insert(FinancialField::CostOfRevenue,"616136".parse().unwrap());
 let r=read_disclosed_financials(&[p.clone()],&[a.clone()],&query(&p,1740000000015)).unwrap().gross_margin.unwrap();
 assert_eq!(r.percent.unwrap().to_string(),"39.81107193");assert_eq!(r.basis,Some(GrossMarginBasis::RevenueLessCost));
 let mut b=a.clone();b.draft.id=format!("{:032x}",11);b.draft.previous_id=Some(a.draft.id.clone());b.recorded_ms=1740000000020;b.draft.values.insert(FinancialField::CostOfRevenue,"2047340".parse().unwrap());
 let rows=[a,b];assert_eq!(read_disclosed_financials(&[p.clone()],&rows,&query(&p,1740000000015)).unwrap().gross_margin.unwrap(),r);
 assert_eq!(read_disclosed_financials(&[p.clone()],&rows,&query(&p,1740000000030)).unwrap().gross_margin.unwrap().percent.unwrap().to_string(),"-100");
 for scale in [UnitScale::Units,UnitScale::Thousands,UnitScale::Billions]{p.amount_scale=scale;assert_eq!(read_disclosed_financials(&[p.clone()],&rows,&query(&p,1740000000015)).unwrap().gross_margin.unwrap(),r);}
}
#[test]
fn gross_margin_missing_nonpositive_conflict_and_disclosed_basis_are_explicit(){
 use nanfeng_core::company_financials::gross_margin::*;
 let mut p=parent();let mut a=point(10,&p,None,1740000000010,"1");
 let read=|p:&CashSnapshot,a:&FinancialSupplement|read_disclosed_financials(&[p.clone()],&[a.clone()],&query(p,1740000000030)).unwrap().gross_margin.unwrap();
 assert_eq!(read(&p,&a).status,GrossMarginStatus::Missing);
 for revenue in ["0","-1"]{p.revenue=Some(revenue.parse().unwrap());assert_eq!(read(&p,&a).status,GrossMarginStatus::NonPositiveRevenue);}
 p.revenue=Some("100".parse().unwrap());assert_eq!(read(&p,&a).status,GrossMarginStatus::Missing);
 a.draft.values.insert(FinancialField::GrossProfit,"25".parse().unwrap());let r=read(&p,&a);assert_eq!(r.basis,Some(GrossMarginBasis::DisclosedProfit));assert_eq!(r.percent.unwrap().to_string(),"25");
 a.draft.values.insert(FinancialField::CostOfRevenue,"75".parse().unwrap());assert_eq!(read(&p,&a),r);
 a.draft.values.insert(FinancialField::CostOfRevenue,"76".parse().unwrap());assert_eq!(read(&p,&a).status,GrossMarginStatus::ConflictingProfit);
 a.draft.values.insert(FinancialField::CostOfRevenue,"-1".parse().unwrap());assert_eq!(read(&p,&a).status,GrossMarginStatus::InvalidCost);
}
