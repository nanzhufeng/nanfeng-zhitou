use nanfeng_core::research::{decisions::{self, Body, staged_purchase}, DecisionStage};

fn body() -> Body {
    serde_json::from_value(serde_json::json!({
        "currency":"USD","listing":"55555555555555555555555555555555","listing_revision":1,
        "title":"Human staged purchase","stage":"plan","action":"buy","planned_price":"10",
        "planned_quantity":"10","planned_amount":"100","target_weight":"0.1","missing_values":"",
        "reason":"Human rationale","assumptions":"Source verified by user","risks":"Thesis changes",
        "invalidation":"Metric reverses","alternatives":"Wait","opportunity_cost":"Cash",
        "validation_ms":500,"validation_metric":"Next report","confidence":60,"revision_reason":"Initial"
    })).unwrap()
}
fn with_rule() -> Body {
    let mut value=serde_json::to_value(body()).unwrap();
    value["staged_purchase"]=serde_json::json!({"version":"price-budget-tranches-v1","tranches":[
        {"allocation":"0.25","max_price":"10","condition":"Review original evidence"},
        {"allocation":"0.35","max_price":"9","condition":"Review next report"},
        {"allocation":"0.4","max_price":"8","condition":"Review cash and thesis"}
    ]});
    serde_json::from_value(value).unwrap()
}

#[test]
fn declared_fractions_split_only_the_gross_plan_budget() {
    let b=with_rule();
    assert!(decisions::validate_body(&b,200).is_ok());
    let rows=staged_purchase::budgets(&b).unwrap().unwrap();
    assert_eq!(rows.iter().map(|row|row.amount.to_string()).collect::<Vec<_>>(),["25","35","40"]);
    assert_eq!(rows[1].max_price.to_string(),"9");
    assert_eq!(rows[1].allocation.to_string(),"0.35");
    assert_eq!(rows[1].condition,"Review next report");
}

#[test]
fn invalid_rules_or_inexact_budgets_fail_before_publication() {
    for case in 0..7 {
        let mut b=with_rule();
        match case {
            0=>b.staged_purchase.as_mut().unwrap().tranches[0].allocation="0.2".parse().unwrap(),
            1=>b.staged_purchase.as_mut().unwrap().tranches[0].max_price="0".parse().unwrap(),
            2=>b.staged_purchase.as_mut().unwrap().tranches[0].condition.clear(),
            3=>b.action=decisions::Action::Sell,
            4=>b.planned_amount=None,
            5=>b.planned_amount=Some("0.0000000000000000000000000001".parse().unwrap()),
            _=>b.staged_purchase.as_mut().unwrap().version="unknown".into(),
        }
        assert!(decisions::validate_body(&b,200).is_err(),"case {case}");
    }
}

#[test]
fn old_body_bytes_and_execution_permissions_are_not_rewritten() {
    let original=body();
    let bytes=serde_json::to_vec(&original).unwrap();
    assert!(!String::from_utf8(bytes.clone()).unwrap().contains("staged_purchase"));
    let decoded:Body=serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(&decoded).unwrap(),bytes);
    assert_eq!(staged_purchase::budgets(&decoded).unwrap(),None);
    let mut planned=with_rule();
    planned.stage=DecisionStage::ExecutionFact;
    assert!(decisions::validate_body(&planned,200).is_err());
}

#[test]
fn price_caps_flag_only_strict_breaches_without_lossy_subtraction() {
    let d=|value:&str|value.parse().unwrap();
    assert!(!staged_purchase::exceeds_price_cap(d("10"),d("10")));
    assert!(!staged_purchase::exceeds_price_cap(d("9.999999999999999999999999999"),d("10")));
    assert!(staged_purchase::exceeds_price_cap(d("10.000000000000000000000000001"),d("10")));
    assert!(staged_purchase::exceeds_price_cap(d("79228162514264337593543950335"),d("0.0000000000000000000000000001")));
}
