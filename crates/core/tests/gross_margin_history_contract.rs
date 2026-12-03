use nanfeng_core::{cash_quality::*,company_financials::{*,history::*,gross_margin::*}};
#[test]
fn original_alibaba_archive_gross_margin_history_preserves_knowledge_and_ttm_boundary(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("fixtures/gross-margin-alibaba.json")).unwrap();
 let parents:Vec<CashSnapshot>=serde_json::from_value(fixture["parents"].clone()).unwrap();
 let supplements:Vec<FinancialSupplement>=serde_json::from_value(fixture["supplements"].clone()).unwrap();
 let p=parents.iter().filter(|p|p.period.kind==PeriodKind::Annual).max_by_key(|p|&p.period.end).unwrap();
 let mut q=CashQuery{series:p.series.clone(),window:CashWindow::Annual,period_end:p.period.end.clone(),as_of_ms:1794012860136,known_ms:1794012860136,near_zero:"1".parse().unwrap(),applicability:Applicability::Applicable};
 let cash=read_cash_history(&parents,&q).unwrap();let h=read_eps_history(&parents,&supplements,&q,&cash).unwrap();
 let usable:Vec<_>=h.points.iter().filter_map(|p|p.result.as_ref()?.gross_margin.as_ref().filter(|g|g.status==GrossMarginStatus::Available)).collect();
 assert_eq!(usable.len(),3);assert!(usable.iter().all(|g|g.basis==Some(GrossMarginBasis::RevenueLessCost)));
 assert_eq!(usable.last().unwrap().percent.unwrap().to_string(),"39.81107193");
 let independent=read_financial_history(&parents,&supplements,&FinancialQuery{series:q.series.clone(),kind:PeriodKind::Annual,period_end:q.period_end.clone(),as_of_ms:q.as_of_ms,known_ms:q.known_ms}).unwrap().unwrap();
 assert_eq!(independent.points.len(),5);assert_eq!(independent.points.last().unwrap().result.gross_margin.as_ref().unwrap().percent.unwrap().to_string(),"39.81107193");
 assert!(independent.points[2].gap_before);assert!(!independent.points[3].gap_before);
 if let Ok(path)=std::env::var("NANFENG_GROSS_REPLAY"){std::fs::write(path,serde_json::to_vec(&serde_json::json!({"history":read_financial_history(&parents,&supplements,&FinancialQuery{series:q.series.clone(),kind:PeriodKind::Annual,period_end:q.period_end.clone(),as_of_ms:q.as_of_ms,known_ms:q.known_ms}).unwrap().unwrap(),"cash":cash})).unwrap()).unwrap();}
 for s in supplements.iter().filter(|s|s.draft.values.contains_key(&FinancialField::CostOfRevenue)){
  let parent=parents.iter().find(|p|p.id==s.draft.cash_snapshot_id).unwrap();
  let r=read_disclosed_financials(&parents,&supplements,&FinancialQuery{series:parent.series.clone(),kind:parent.period.kind,period_end:parent.period.end.clone(),as_of_ms:q.as_of_ms,known_ms:s.recorded_ms-1}).unwrap();
  assert_eq!(r.gross_margin.unwrap().status,GrossMarginStatus::Missing);
 }
 q.window=CashWindow::Ttm;let cash=read_cash_history(&parents,&q).unwrap();let h=read_eps_history(&parents,&supplements,&q,&cash).unwrap();assert!(h.points.iter().all(|p|p.result.is_none()));
}
