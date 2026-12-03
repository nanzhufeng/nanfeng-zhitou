use nanfeng_core::account_analysis::allocation::{calculate, Entry};
use serde_json::json;

fn entry(id: &str, identity: Option<&str>, amount: &str) -> Entry {
    serde_json::from_value(json!({
        "id":id,"concentration_key":identity,"name":"相同显示名称",
        "kind":"fund","currency":"CNY","channel":id,
        "source_date":0,"disclosure_date":null,"value":amount,"weight":null
    })).unwrap()
}

#[test]
fn same_confirmed_asset_across_accounts_is_one_concentration_without_merging_rows() {
    // Six independently held assets: A is 40 split across two accounts;
    // B..F are 12 each. Top five assets = 88, not top five rows = 76.
    let mut rows=vec![entry("a1",Some("A"),"20"),entry("a2",Some("A"),"20")];
    rows.extend(["B","C","D","E","F"].map(|id|entry(id,Some(id),"12")));
    let result=calculate(0,"CNY",rows,vec![]).unwrap();
    assert_eq!(result.top_five.unwrap().lower.to_string(),"0.88");
    assert_eq!(result.net_assets.unwrap().to_string(),"100");
    assert_eq!(result.entries.len(),7);
    assert_eq!(result.dimensions["channel"].len(),7);
    assert_eq!(result.entries[0].weight.as_ref().unwrap().lower.to_string(),"0.2");
}

#[test]
fn display_names_and_unmapped_ids_do_not_establish_common_identity() {
    let rows=(0..6).map(|n|entry(&format!("row{n}"),None,"10")).collect();
    let result=calculate(0,"CNY",rows,vec![]).unwrap();
    assert_eq!(result.top_five.unwrap().lower.to_string(),"0.833333333333");
}

#[test]
fn financing_does_not_change_long_concentration_and_missing_values_do_not_certify_it() {
    let mut cash=entry("cash",None,"-20");cash.kind="cash".into();
    let rows=vec![entry("a",Some("A"),"60"),entry("b",Some("A"),"60"),cash];
    let result=calculate(0,"CNY",rows.clone(),vec![]).unwrap();
    assert_eq!(result.top_five.unwrap().lower.to_string(),"1");
    assert_eq!(result.net_assets.unwrap().to_string(),"100");
    assert_eq!(result.financing.unwrap().to_string(),"20");
    let mut incomplete=rows;incomplete[1].value=None;
    let result=calculate(0,"CNY",incomplete,vec![]).unwrap();
    assert!(!result.complete);assert!(result.top_five.is_none());
}
