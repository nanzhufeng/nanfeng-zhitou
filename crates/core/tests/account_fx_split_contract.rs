use nanfeng_core::account_fx_split::*;
fn d(s:&str)->nanfeng_core::decimal::DecimalValue{s.parse().unwrap()}
fn sample()->Input { Input {
    account:"account-a".into(),native_currency:"USD".into(),report_currency:"CNY".into(),
    opening:Value{native:d("100"),converted:d("700"),rate:d("7")},
    closing:Value{native:d("130"),converted:d("1040"),rate:d("8")},
    external_flows:vec![Flow{id:"deposit".into(),native:d("20"),converted:d("150")}],
    fx_observation_ids:vec!["opening-fx".into(),"closing-fx".into()],
    fx_context_ids:vec!["opening-context".into(),"closing-context".into()],expected_contribution:d("190")
}}
#[test] fn endpoint_split_has_independent_external_flow_golden(){
    let result=calculate("frozen",vec![sample()],d("190"));
    assert_eq!(result.issue,None); assert_eq!(result.native_change_at_closing_rate,Some(d("80")));
    assert_eq!(result.fx_change,Some(d("110"))); // 100*(8-7) + 20*8-150
    let mut native=sample();native.report_currency="USD".into();native.opening.rate=d("1");native.closing.rate=d("1");
    native.opening.converted=d("100");native.closing.converted=d("130");native.external_flows[0].converted=d("20");native.expected_contribution=d("10");
    let r=calculate("same-currency",vec![native],d("10")); assert_eq!(r.fx_change,Some(d("0")));assert_eq!(r.native_change_at_closing_rate,Some(d("10")));
}
#[test] fn endpoint_split_rejects_unproven_duplicate_mismatched_and_overflowing_inputs(){
    let mut missing=sample();missing.fx_context_ids.clear();
    let mut blank=sample();blank.fx_context_ids=vec![" ".into()];
    let mut wrong=sample();wrong.closing.converted=d("1041");
    let mut duplicate=sample();duplicate.external_flows.push(duplicate.external_flows[0].clone());
    let mut overflow=sample();overflow.closing.native=d("79228162514264337593543950335");
    for input in [missing,blank,wrong,duplicate,overflow] { let r=calculate("frozen",vec![input],d("190"));assert!(r.issue.is_some());assert_eq!(r.fx_change,None);assert!(r.items.is_empty()); }
    assert!(calculate("frozen",vec![sample(),sample()],d("380")).issue.is_some());
    assert!(calculate("frozen",vec![sample()],d("191")).issue.is_some());
}
