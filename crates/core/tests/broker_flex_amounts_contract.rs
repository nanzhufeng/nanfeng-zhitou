use nanfeng_core::broker_flex_daily::{self as flex,amounts};
fn source(gap:bool)->flex::Report{
 let mut attributes=std::collections::BTreeMap::new();
 for key in amounts::COMPONENTS {attributes.insert((*key).into(),"0".into());}
 for(key,value)in [("accountId","U1234567"),("currency","USD"),("fromDate","20261002"),("toDate","20261002"),("startingValue","100"),("endingValue",if gap{"120.000000001"}else{"120"}),("depositsWithdrawals","10"),("mtm","12"),("commissions","-2")]{attributes.insert(key.into(),value.into());}
 let row=|section:&str,kind:&str,attributes|flex::Row{section:section.into(),kind:kind.into(),attributes,byte_start:20,byte_end:90};
 let attrs=|pairs:&[(&str,&str)]|pairs.iter().map(|(k,v)|(k.to_string(),v.to_string())).collect();
 flex::Report{version:flex::VERSION.into(),sha256:"a".repeat(64),account:"U1234567".into(),authenticity_verified:false,time_zone_confirmation_required:true,days:vec![flex::Day{date:"2026-10-02".into(),generated_text:"original EST".into(),sections:["ChangeInNAV","CashReport","CashTransactions","Trades","EquitySummaryInBase"].map(String::from).into_iter().collect(),rows:vec![row("ChangeInNAV","ChangeInNAV",attributes),row("CashReport","CashReportCurrency",attrs(&[("currency","BASE_SUMMARY"),("levelOfDetail","BaseCurrency"),("fromDate","20261002"),("toDate","20261002"),("depositWithdrawals","8"),("accountTransfers","2"),("internalTransfers","0"),("commissions","-2")])),row("CashTransactions","CashTransaction",attrs(&[("currency","HKD"),("amount","64"),("fxRateToBase","0.125"),("type","Deposits/Withdrawals"),("transactionID","cash1"),("reportDate","20261002"),("dateTime","20261001"),("settleDate","20261005")])),row("Trades","Trade",attrs(&[("currency","HKD"),("fxRateToBase","0.125"),("ibCommissionCurrency","USD"),("ibCommission","-2"),("tradeID","trade1"),("ibExecID","exec1"),("levelOfDetail","EXECUTION"),("dateTime","20261001;21:47:27 EST"),("tradeDate","20261002"),("reportDate","20261002")])),row("EquitySummaryInBase","EquitySummaryByReportDateInBase",attrs(&[("currency","USD"),("reportDate","20261001"),("total","100")])),row("EquitySummaryInBase","EquitySummaryByReportDateInBase",attrs(&[("currency","USD"),("reportDate","20261002"),("total",if gap{"120.000000001"}else{"120"})]))]}]}
}
#[test]fn same_source_account_amount_deducts_capital_once_and_never_deducts_commission_twice(){
 let r=source(false);let day=amounts::calculate(&r,"USD",&["2026-10-02".into()]).unwrap().days.remove(0);
 assert_eq!(day.nav_profit.unwrap().to_string(),"10");assert_eq!(day.profit.unwrap().to_string(),"10");assert_eq!(day.component_gap.unwrap().to_string(),"0");assert_eq!(day.cash_flow_gap.unwrap().to_string(),"0");assert_eq!(day.commission_gap.unwrap().to_string(),"0");assert_eq!(day.cash[0].attributes["settleDate"],"20261005");assert_eq!(day.executions[0].attributes["dateTime"],"20261001;21:47:27 EST");
}
#[test]fn exact_source_discrepancy_is_retained_and_never_tolerated_into_shared_profit(){
 let day=amounts::calculate(&source(true),"USD",&["2026-10-02".into()]).unwrap().days.remove(0);
 assert!(day.profit.is_none());assert_eq!(day.component_gap.unwrap().to_string(),"0.000000001");assert_eq!(day.nav_profit.unwrap().to_string(),"10.000000001");
}
#[test]fn missing_fx_ambiguous_ids_or_transfer_classification_never_become_zero_or_profit(){
 let original=source(false);
 for mode in 0..5{let mut r=original.clone();match mode{0=>{r.days[0].rows[2].attributes.remove("fxRateToBase");},1=>{let repeated=r.days[0].rows[2].clone();r.days[0].rows.push(repeated);},2=>{r.days[0].rows[0].attributes.insert("assetTransfers".into(),"1".into());},3=>{r.days[0].rows[0].attributes.remove("interest");},_=>{r.days[0].sections.remove("CashTransactions");}}
 assert!(amounts::calculate(&r,"USD",&["2026-10-02".into()]).unwrap().days[0].profit.is_none());}
 assert!(amounts::calculate(&original,"HKD",&["2026-10-02".into()]).is_err());
 assert!(amounts::calculate(&original,"USD",&["2026-10-01".into()]).unwrap().days.is_empty());
}
fn pa()->nanfeng_core::broker_daily::analysis::Projection{
 let raw=b"Introduction,Header,Name,Account,Alias,BaseCurrency,AccountType,AnalysisPeriod,PerformanceMeasure\nIntroduction,Data,Synthetic,U1234567,,USD,Individual,October 2026 (Daily),TWR\nAllocation by Asset Class,Header,Date,Equities,Cash,NAV\nAllocation by Asset Class,Data,20261002,480,20,500.000000009\nAllocation by Asset Class,Data,20261005,490,20,510.000000009\nTime Period Performance Statistics,Header,Date,Account,Long,Short,Total\nTime Period Performance Statistics,Data,10/02/26,U1234567,0,-,0\nTime Period Performance Statistics,Data,10/05/26,U1234567,2,-,2\nCumulative Performance Statistics,Header,Date,Account,Long,Short,Total\nCumulative Performance Statistics,Data,10/02/26,U1234567,0,-,0\nCumulative Performance Statistics,Data,10/05/26,U1234567,2,-,2\n";
 nanfeng_core::broker_daily::analysis::project(&nanfeng_core::broker_daily::inspect(raw).unwrap(),None,None,None).unwrap()
}
fn two_days()->flex::Report{
 let mut r=source(false);let mut second=r.days[0].clone();second.date="2026-10-05".into();
 for row in &mut second.rows{for key in ["fromDate","toDate","reportDate"]{if row.attributes.get(key).is_some_and(|v|v=="20261002"){row.attributes.insert(key.into(),"20261005".into());}}}
 second.rows[0].attributes.insert("startingValue".into(),"120".into());second.rows[0].attributes.insert("endingValue".into(),"140".into());second.rows[2].attributes.insert("transactionID".into(),"cash2".into());second.rows[3].attributes.insert("tradeID".into(),"trade2".into());second.rows[3].attributes.insert("ibExecID".into(),"exec2".into());second.rows[4].attributes.insert("reportDate".into(),"20261002".into());second.rows[4].attributes.insert("total".into(),"120".into());second.rows[5].attributes.insert("total".into(),"140".into());r.days.push(second);r
}
#[test]
fn confirmed_capital_and_verified_movements_project_daily_principal_without_crossing_unclear_flows() {
 let mut report=two_days();
 let last=&mut report.days[1];
 last.rows[1].attributes.insert("depositWithdrawals".into(),"10".into());
 last.rows[1].attributes.insert("accountTransfers".into(),"0".into());
 last.rows[2].attributes.insert("amount".into(),"80".into());
 let rates=amounts::principal_returns_from_anchor(&report,"USD","2026-10-05","110".parse().unwrap()).unwrap();
 assert_eq!(rates.len(),2);
 assert_eq!(rates["2026-10-02"].principal.unwrap().to_string(),"100");
 assert_eq!(rates["2026-10-02"].rate.as_ref().unwrap().lower.to_string(),"0.2");
 assert_eq!(rates["2026-10-05"].net_profit.unwrap().to_string(),"30");
 assert!(amounts::principal_returns_from_anchor(&report,"USD","2026-10-03","100".parse().unwrap()).unwrap().is_empty(),"an intervening deposit prevents rolling a weekend anchor back to Friday");

 report.days[1].rows[2].attributes.insert("transactionID".into(),"cash1".into());
 let rates=amounts::principal_returns_from_anchor(&report,"USD","2026-10-05","110".parse().unwrap()).unwrap();
 assert_eq!(rates.keys().collect::<Vec<_>>(),["2026-10-05"]);
}
#[test]
fn original_amounts_can_agree_at_display_precision_without_becoming_exact() {
 let mut projected = pa();
 amounts::apply(&source(true), &mut projected.performance, &mut projected.calendar).unwrap();
 let day = &projected.calendar.days[0];
 assert!(day.profit.is_none());
 assert_eq!(day.source_profit_display.unwrap().to_string(), "10");
 assert!(projected.performance.points[0].profit.is_none());
 assert!(projected.performance.points[0].source_profit_display.is_some());

 let mut missing = source(true);
 missing.days[0].sections.retain(|name| name != "CashReport");
 let mut projected = pa();
 amounts::apply(&missing, &mut projected.performance, &mut projected.calendar).unwrap();
 assert!(projected.calendar.days[0].source_profit_display.is_none());
}
#[test]fn shared_amounts_require_continuous_exact_sources_and_keep_PA_NAV_rates_and_certification_independent(){
 let r=two_days();let mut p=pa();let original=serde_json::to_value(&p.performance.reported_daily.as_ref().unwrap().points).unwrap();amounts::apply(&r,&mut p.performance,&mut p.calendar).unwrap();
 assert_eq!(p.performance.points[1].profit.unwrap().to_string(),"20");assert_eq!(p.calendar.stage[0].profit.unwrap().to_string(),"20");assert_eq!(p.performance.points[1].net_assets.unwrap().to_string(),"510.000000009");assert_eq!(serde_json::to_value(&p.performance.reported_daily.as_ref().unwrap().points).unwrap(),original);assert!(p.performance.points.iter().all(|x|matches!(x.twr,nanfeng_core::strict_returns::StrictTwrStatus::NotAvailable{..})&&x.mwr_period.is_none()));
 let mut discontinuous=r.clone();discontinuous.days[1].rows[0].attributes.insert("startingValue".into(),"121".into());discontinuous.days[1].rows[0].attributes.insert("endingValue".into(),"141".into());discontinuous.days[1].rows[4].attributes.insert("total".into(),"121".into());discontinuous.days[1].rows[5].attributes.insert("total".into(),"141".into());let mut p=pa();amounts::apply(&discontinuous,&mut p.performance,&mut p.calendar).unwrap();assert!(p.calendar.days[1].profit.is_some());assert!(p.calendar.stage[0].profit.is_none());assert!(p.performance.points[1].profit.is_none());
 let mut repeated=r;repeated.days[1].rows[2].attributes.insert("transactionID".into(),"cash1".into());assert!(amounts::calculate(&repeated,"USD",&["2026-10-02".into(),"2026-10-05".into()]).unwrap().days.iter().all(|d|d.profit.is_none()));
}
