use nanfeng_core::{cash_quality::*, company_financials::*};
use serde_json::{json, Value};

fn fixture() -> (CashSnapshot, FinancialSupplement, FinancialQuery) {
    let p: CashSnapshot = serde_json::from_value(json!({
        "id":"1".repeat(32),"series":{"scope":{"owner":"2".repeat(32),"catalog":"3".repeat(32),"entity":"4".repeat(32)},"currency":"CNY","accounting_basis":"reported","share_basis":"ordinary","fiscal_definition":"March year end","provider":"original report","income_comparable":false},
        "period":{"start":"2025-04-01","end":"2026-03-31","fiscal_year":"2026","kind":"annual"},
        "amount_scale":"units","share_scale":"units","operating":null,"cash_capex":null,"diluted_shares":null,"share_compensation":null,"net_income":null,"revenue":"1023670000000",
        "source_record":"5".repeat(32),"document_sha256":"6".repeat(64),"observed_ms":1780000000000i64,"recorded_ms":1780000000001i64,"published_ms":1780000000000i64,"quality":"available"
    })).unwrap();
    let s: FinancialSupplement = serde_json::from_value(json!({"draft":{"id":"7".repeat(32),"scope":p.series.scope,"cash_snapshot_id":p.id,"previous_id":null,"values":{"operating_income":"50150000000"},"eps":null},"recorded_ms":1780000000010i64})).unwrap();
    let q = FinancialQuery { series:p.series.clone(), kind:PeriodKind::Annual, period_end:p.period.end.clone(), as_of_ms:1780000001000, known_ms:1780000001000 };
    (p,s,q)
}
fn read(p:&CashSnapshot,s:&FinancialSupplement,q:&FinancialQuery) -> Value {
    serde_json::to_value(read_disclosed_financials(&[p.clone()], &[s.clone()], q).unwrap()).unwrap()
}
#[test]
fn original_report_operating_margin_is_a_source_bound_decimal_result() {
    let (p,s,q)=fixture();
    // Independent archived values: CNY50,150m / CNY1,023,670m × 100.
    assert_eq!(read(&p,&s,&q)["operating_margin"],json!({"status":"available","percent":"4.89903973"}));
}

#[test]
fn quarter_loss_zero_and_missing_inputs_are_not_annualized_or_filled() {
    let (mut p,mut s,mut q)=fixture();
    p.period.kind=PeriodKind::IndependentQuarter;p.period.start="2026-01-01".into();q.kind=p.period.kind;
    p.revenue=Some("200".parse().unwrap());s.draft.values.insert(FinancialField::OperatingIncome,"-25".parse().unwrap());
    for scale in [UnitScale::Units,UnitScale::Thousands,UnitScale::Millions,UnitScale::Billions] {
        p.amount_scale=scale;
        assert_eq!(read(&p,&s,&q)["operating_margin"],json!({"status":"available","percent":"-12.5"}));
    }
    s.draft.values.insert(FinancialField::OperatingIncome,"0".parse().unwrap());
    assert_eq!(read(&p,&s,&q)["operating_margin"]["percent"],"0");
    // A net profit or cash-flow value must never substitute for operating income.
    s.draft.values.remove(&FinancialField::OperatingIncome);s.draft.values.insert(FinancialField::TotalAssets,"100".parse().unwrap());p.net_income=Some("999".parse().unwrap());
    assert_eq!(read(&p,&s,&q)["operating_margin"],json!({"status":"missing","percent":null}));
    for revenue in ["0","-1"] {p.revenue=Some(revenue.parse().unwrap());assert_eq!(read(&p,&s,&q)["operating_margin"]["status"],"non_positive_revenue");}
    p.revenue=None;assert_eq!(read(&p,&s,&q)["operating_margin"]["status"],"missing");
}

#[test]
fn corrections_time_and_foreign_series_keep_the_original_provenance() {
    let (p,s,mut q)=fixture();let mut corrected=s.clone();corrected.draft.id="8".repeat(32);corrected.draft.previous_id=Some(s.draft.id.clone());corrected.recorded_ms+=10;corrected.draft.values.insert(FinancialField::OperatingIncome,"0".parse().unwrap());
    let rows=[s.clone(),corrected.clone()];
    q.known_ms=corrected.recorded_ms-1;
    let old=read_disclosed_financials(&[p.clone()],&rows,&q).unwrap();assert_eq!(serde_json::to_value(&old).unwrap()["operating_margin"]["percent"],"4.89903973");assert_eq!(old.supplement,Some(s.clone()));
    q.known_ms=corrected.recorded_ms;
    assert_eq!(serde_json::to_value(read_disclosed_financials(&[p.clone()],&rows,&q).unwrap()).unwrap()["operating_margin"]["percent"],"0");
    q.series.currency="USD".into();assert!(read(&p,&s,&q).get("operating_margin").is_none());
    q.series=p.series.clone();q.as_of_ms=p.observed_ms-1;assert!(read(&p,&s,&q).get("operating_margin").is_none());
    q.as_of_ms=1780000001000;let mut stale=p.clone();stale.quality=SourceQuality::Stale;assert!(read(&stale,&s,&q).get("operating_margin").is_none());
    let mut conflict=p.clone();conflict.id="9".repeat(32);let result=read_disclosed_financials(&[p,conflict],&rows,&q).unwrap();assert_eq!(result.status,FinancialReadStatus::SourceConflict);assert!(serde_json::to_value(result).unwrap().get("operating_margin").is_none());
}

#[test]
fn archived_alibaba_reports_replay_through_the_production_reader_without_changing_sources() {
    let archive:Value=serde_json::from_str(include_str!("fixtures/gross-margin-alibaba.json")).unwrap();
    let parents:Vec<CashSnapshot>=serde_json::from_value(archive["parents"].clone()).unwrap();
    let points:Vec<FinancialSupplement>=serde_json::from_value(archive["supplements"].clone()).unwrap();
    let p=parents.iter().filter(|p|p.period.kind==PeriodKind::Annual).max_by_key(|p|&p.period.end).unwrap();
    let q=FinancialQuery{series:p.series.clone(),kind:p.period.kind,period_end:p.period.end.clone(),as_of_ms:1794012860136,known_ms:1794012860136};
    let result=read_disclosed_financials(&parents,&points,&q).unwrap();
    assert_eq!(serde_json::to_value(&result).unwrap()["operating_margin"]["percent"],"4.89903973");
    if let Ok(path)=std::env::var("NANFENG_OPERATING_REPLAY") {std::fs::write(path,serde_json::to_vec(&json!({"query":q,"result":result,"parents":parents,"supplements":points})).unwrap()).unwrap();}
    // Optional local acceptance artifact: replay a preserved ordinary Native archive,
    // never connect to Android or write back to the source archive.
    if let (Ok(source),Ok(output))=(std::env::var("NANFENG_OPERATING_ARCHIVE"),std::env::var("NANFENG_OPERATING_ARCHIVE_REPLAY")) {
        let bytes=std::fs::read(&source).unwrap();let archive:Value=serde_json::from_slice(&bytes).unwrap();
        let parents:Vec<CashSnapshot>=serde_json::from_value(archive["cash"].clone()).unwrap();
        let points:Vec<FinancialSupplement>=serde_json::from_value(archive["financial"].clone()).unwrap();
        let known=parents.iter().map(|p|p.recorded_ms).chain(points.iter().map(|p|p.recorded_ms)).max().unwrap();
        let mut rows=Vec::new();
        for parent in &parents {
            let q=FinancialQuery{series:parent.series.clone(),kind:parent.period.kind,period_end:parent.period.end.clone(),as_of_ms:known,known_ms:known};
            let result=read_disclosed_financials(&parents,&points,&q).unwrap();
            if parent.period.kind==PeriodKind::IndependentQuarter&&parent.period.end=="2026-06-30" {
                assert_eq!(serde_json::to_value(&result).unwrap()["operating_margin"]["percent"],"5.63704439");
            }
            rows.push(json!({"query":q,"result":result}));
        }
        assert_eq!(std::fs::read(&source).unwrap(),bytes);
        std::fs::write(output,serde_json::to_vec(&rows).unwrap()).unwrap();
    }
}
