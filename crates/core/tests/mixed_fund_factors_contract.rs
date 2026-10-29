use nanfeng_core::{fx_reporting::{convert, ConversionRequest, FxInputs}, mixed_fund_factors::{self as m, Coverage, Endpoint, Item, Report}};

fn report() -> Report {
    let d=|s:&str|s.parse().unwrap();
    let endpoint=|at| {
        let conversion=convert(&FxInputs{rates:vec![],contexts:vec![]}, &ConversionRequest{owner:"11111111111111111111111111111111".into(),base:"USD".into(),quote:"USD".into(),amount:d("100"),at_ms:at,known_ms:30,max_age_ms:100});
        Endpoint {native:d("100"),units:None,nav:None,nav_observation:None,source_refs:vec![format!("source-{at}")],conversion}
    };
    Report {version:"frozen-fund-cash-factors-v1".into(), frozen_id:"frozen".into(), from_ms:10,to_ms:20,known_ms:30,
        currency:"USD".into(),source_fingerprint:"sources".into(),opening_source_fingerprint:"opening".into(),closing_source_fingerprint:"closing".into(),
        opening_prefix:"opening-prefix".into(),closing_prefix:"closing-prefix".into(),coverage_status:"human_declared_complete_period".into(),
        coverage:Some(Coverage{owner:"11111111111111111111111111111111".into(),scope_id:"scope".into(),source_fingerprint:"sources".into(),from_ms:10,to_ms:20,known_ms:30,declared_ms:40,
            complete_period_declared:true,source_refs:vec!["opening".into(),"closing".into()],evidence:"I reviewed the complete period".into()}),
        items:vec![Item{id:"cash".into(),account:"account".into(),catalog:None,fund:None,native_currency:"USD".into(),opening:endpoint(10),closing:endpoint(20),
            capital_legs:vec![],reinvestment_legs:vec![],distribution:None,dividend:None,fee:None,tax:None,nav_change:None,fx_change:None,total:None}],nav_change:None,fx_change:None,total:None,issue:None,dividend:None,fee:None,tax:None}
}

#[test]
fn public_calculation_rejects_mismatched_coverage_and_fx_and_clears_prior_amounts() {
    let zero="0".parse().unwrap();
    let valid=m::calculate(report(),Some(zero),None);
    assert_eq!(valid.total,Some(zero));
    let wire=serde_json::to_value(&valid).unwrap();
    assert!(wire.get("dividend").is_none());
    assert!(wire["items"][0].get("dividend").is_none());
    assert!(wire["items"][0].get("reinvestment_legs").is_none());
    for mutation in 0..9 {
        let mut r=valid.clone();
        match mutation {
            0=>r.coverage.as_mut().unwrap().source_fingerprint="other".into(),
            1=>r.coverage.as_mut().unwrap().from_ms=11,
            2=>r.coverage.as_mut().unwrap().known_ms=31,
            3=>r.items[0].closing.conversion.request.owner="other".into(),
            4=>r.items[0].closing.conversion.request.at_ms=21,
            5=>r.items[0].closing.conversion.request.amount="99".parse().unwrap(),
            6=>r.items[0].closing.conversion.issue=Some("unavailable".into()),
            7=>r.coverage.as_mut().unwrap().evidence.clear(),
            _=>{r.items[0].opening.conversion.amount=Some("101".parse().unwrap());r.items[0].closing.conversion.amount=Some("101".parse().unwrap());},
        }
        let rejected=m::calculate(r,Some(zero),None);
        assert!(rejected.issue.is_some(),"mutation {mutation} accepted");
        assert_eq!(rejected.total,None,"mutation {mutation} retained total");
        assert!(rejected.items.iter().all(|i|i.total.is_none() && i.nav_change.is_none() && i.fx_change.is_none()));
    }
}
