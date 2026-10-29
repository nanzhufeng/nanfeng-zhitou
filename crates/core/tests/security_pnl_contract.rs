#[path = "support/action_application_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{position_projection::project_at, security_pnl::{self as pnl, Endpoint, Item}};
fn sample() -> Item {
    let inputs=inputs();
    let q=request();
    let opening=project_at(&inputs.trades, DAY+25, q.known_ms).unwrap();
    let (actions,mut q)=applied(); q.business_ms=DAY+250;
    let closing=nanfeng_core::action_application::replay(&q,&actions).unwrap().position.unwrap();
    let endpoint=|position,price:&str| Endpoint {position,price:Some(price.parse().unwrap()),market_ids:vec![id(19100)],market_fingerprint:Some("frozen-market-proof".into()),post_action_quote_id:Some(id(19101))};
    Item {account:q.scope.context.account,catalog:q.scope.catalog,instrument:q.scope.instrument,currency:"USD".into(),
        opening:Some(endpoint(opening,"100")),closing:Some(endpoint(closing,"55")),realized_change:None,unrealized_change:None,security_pnl:None,issue:None}
}
#[test]
fn paid_dividend_correction_with_pil_preserves_both_income_kinds_and_rejects_forged_proof() {
    use nanfeng_core::{security_attribution as a,account_fx_split::{self as fx,Input,Value},contribution_attribution::PaidDividendCorrectionProof};
    let d=|s:&str|s.parse().unwrap();
    let item=pnl::calculate(&id(15000),DAY+25,DAY+250,sample());
    let native=pnl::Report{version:"frozen-native-security-pnl-v1".into(),frozen_id:id(28000),from_ms:DAY+25,to_ms:DAY+250,items:vec![item.clone()],issue:None};
    let source=Input{account:item.account.clone(),native_currency:"USD".into(),report_currency:"CNY".into(),opening:Value{native:d("10000"),converted:d("60000"),rate:d("6")},closing:Value{native:d("11290"),converted:d("79030"),rate:d("7")},external_flows:vec![],fx_observation_ids:vec!["fx-open".into(),"fx-close".into()],fx_context_ids:vec!["fx-proof".into()],expected_contribution:d("19030")};
    let mut rates=fx::calculate(&native.frozen_id,vec![source],d("19030"));rates.from_ms=Some(native.from_ms);rates.to_ms=Some(native.to_ms);
    let paid="a".repeat(64);let token="b".repeat(64);
    let cash=vec![
        a::Cash{id:"paid-cash".into(),account:item.account.clone(),currency:"USD".into(),at_ms:DAY+155,amount:d("8.75"),kind:a::CashKind::Dividend,source:format!("{paid}:original paid receipt"),security:None},
        a::Cash{id:"b".repeat(32),account:item.account.clone(),currency:"USD".into(),at_ms:DAY+160,amount:d("-8.75"),kind:a::CashKind::Dividend,source:format!("{token}:exact paid correction"),security:None},
        a::Cash{id:"pil-cash".into(),account:item.account.clone(),currency:"USD".into(),at_ms:DAY+160,amount:d("100"),kind:a::CashKind::PaymentInLieu,source:"explicit PIL source".into(),security:Some(a::SecurityIncomeSource{catalog:item.catalog.clone(),instrument:item.instrument.clone(),listing:inputs().trades[0].listing.clone(),listing_revision:1,symbol:"SYN_PIL".into(),raw_id:id(28001),raw_sha256:"c".repeat(64),stable_id:"explicit-pil-id".into()})},
        a::Cash{id:"fee".into(),account:item.account.clone(),currency:"USD".into(),at_ms:DAY+160,amount:d("-5"),kind:a::CashKind::Fee,source:"frozen fee source".into(),security:None},
        a::Cash{id:"tax".into(),account:item.account.clone(),currency:"USD".into(),at_ms:DAY+160,amount:d("-2"),kind:a::CashKind::Tax,source:"frozen tax source".into(),security:None},
    ];
    let proof=PaidDividendCorrectionProof{cash_event_id:"b".repeat(32),source_ref:token,original_paid_receipt:paid,account:item.account.clone(),currency:"USD".into(),original_net:d("8.75")};
    let checked=|proofs:&[PaidDividendCorrectionProof]|a::calculate_with_paid_dividend_corrections(&native,"CNY",&rates,cash.clone(),inputs().trades,DAY+500,d("19030"),None,proofs);
    let report=checked(std::slice::from_ref(&proof));assert!(report.issue.is_none(),"{:?}",report.issue);
    assert_eq!(report.version,"frozen-security-cash-additive-v3-paid-dividend-correction");
    assert_eq!([report.price,report.dividend,report.payment_in_lieu,report.fee,report.tax,report.fx,report.total],[Some(d("8400")),Some(d("0")),Some(d("700")),Some(d("-49")),Some(d("-21")),Some(d("10000")),Some(d("19030"))]);
    assert_eq!(report.payment_in_lieu_items.len(),1);assert_eq!(report.payment_in_lieu_items[0].cash_event_id,"pil-cash");
    assert!(a::calculate(&native,"CNY",&rates,cash.clone(),inputs().trades,DAY+500,d("19030"),None).total.is_none());
    for invalid in [PaidDividendCorrectionProof{cash_event_id:"foreign".into(),..proof.clone()},PaidDividendCorrectionProof{account:"foreign".into(),..proof.clone()},PaidDividendCorrectionProof{currency:"EUR".into(),..proof.clone()},PaidDividendCorrectionProof{source_ref:"d".repeat(64),..proof.clone()},PaidDividendCorrectionProof{original_paid_receipt:proof.source_ref.clone(),..proof.clone()},PaidDividendCorrectionProof{original_net:d("8"),..proof.clone()}]{let denied=checked(&[invalid]);assert!(denied.total.is_none());assert!(denied.payment_in_lieu.is_none());assert!(denied.payment_in_lieu_items.is_empty());}
    assert!(checked(&[proof.clone(),proof]).total.is_none());
}
#[test]
fn additive_price_dividend_cost_and_fx_have_no_overlap() {
    use nanfeng_core::{security_attribution as a,account_fx_split::{self as fx,Input,Value}};
    let d=|s:&str|s.parse().unwrap();
    let item=pnl::calculate(&id(15000),DAY+25,DAY+250,sample());
    let native=pnl::Report{version:"frozen-native-security-pnl-v1".into(),frozen_id:id(28000),
        from_ms:DAY+25,to_ms:DAY+250,items:vec![item.clone()],issue:None};
    let source=Input{account:item.account.clone(),native_currency:"USD".into(),report_currency:"CNY".into(),
        opening:Value{native:d("10000"),converted:d("60000"),rate:d("6")},
        closing:Value{native:d("11290"),converted:d("79030"),rate:d("7")},external_flows:vec![],
        fx_observation_ids:vec!["fx-open".into(),"fx-close".into()],fx_context_ids:vec!["fx-proof".into()],expected_contribution:d("19030")};
    let mut fx=fx::calculate(&native.frozen_id,vec![source],d("19030"));
    fx.from_ms=Some(native.from_ms);fx.to_ms=Some(native.to_ms);
    let costs=inputs().trades;
    let cash=[("dividend","100",a::CashKind::Dividend),("fee","-5",a::CashKind::Fee),("tax","-2",a::CashKind::Tax)]
        .into_iter().map(|(id,amount,kind)|a::Cash{id:id.into(),account:item.account.clone(),currency:"USD".into(),
            at_ms:DAY+160,amount:d(amount),kind,source:"frozen-owner-declaration".into(),security:None}).collect::<Vec<_>>();
    let calculate=|cash,costs,expected,issue|a::calculate(&native,"CNY",&fx,cash,costs,DAY+500,expected,issue);
    let report=calculate(cash.clone(),costs.clone(),d("19030"),None);
    assert!(report.issue.is_none(),"{:?}",report.issue);
    let legacy=serde_json::to_value(&report).unwrap();assert_eq!(report.version,"frozen-security-cash-additive-v1");assert!(legacy.get("payment_in_lieu").is_none()&&legacy.get("payment_in_lieu_items").is_none());assert!(legacy["cash"].as_array().unwrap().iter().all(|c|c.get("security").is_none()));
    assert_eq!([report.price,report.dividend,report.interest,report.fee,report.tax,report.fx,report.total],
        [Some(d("8400")),Some(d("700")),Some(d("0")),Some(d("-49")),Some(d("-21")),Some(d("10000")),Some(d("19030"))]);
    assert_eq!(calculate(vec![],costs.clone(),d("19030"),None).issue.as_deref(),Some("attribution_total_mismatch"));
    let mut duplicate=cash.clone();duplicate.push(cash[0].clone());
    assert!(calculate(duplicate,costs.clone(),d("19030"),None).total.is_none());
    let mut foreign=costs.clone();foreign[1].instrument="foreign".into();
    assert!(calculate(cash.clone(),foreign,d("19030"),None).price.is_none());
    assert!(calculate(cash.clone(),costs.clone(),d("19030"),Some("unsupported_scope")).total.is_none());
    let mut changed=cash;changed[0].at_ms=native.from_ms;
    assert!(calculate(changed,costs,d("19030"),None).dividend.is_none());
}
#[test]
fn split_sale_reconciles_native_realized_and_change_in_unrealized() {
    let item=pnl::calculate(&id(15000),DAY+25,DAY+250,sample());
    // Opening marked value 10000/cost10010: -10; closing160*55/cost8008:792.
    // Net sale2397/cost2002:395. Change in unrealized802; security P&L1197.
    assert_eq!(item.realized_change.unwrap().to_string(),"395");
    assert_eq!(item.unrealized_change.unwrap().to_string(),"802");
    assert_eq!(item.security_pnl.unwrap().to_string(),"1197");
    assert!(item.issue.is_none());
}

#[test]
fn pil_actual_core_failures_preserve_version_sources_and_clear_only_unproven_amounts() {
    use nanfeng_core::{security_attribution as a, account_fx_split as fx};
    let (native, currency, split, cash, trades, known, expected, original) =
        if let Ok(path) = std::env::var("M3_PIL_INPUT_DTO") {
            let raw = std::fs::read(path).unwrap();
            let value: serde_json::Value = serde_json::from_slice(&raw).unwrap();
            let report = &value["contribution"];
            let additive: a::Report = serde_json::from_value(report["security_attribution"].clone()).unwrap();
            assert!(additive.issue.is_none());
            assert_eq!(additive.payment_in_lieu.unwrap().to_string(), "10.25");
            assert_eq!(additive.payment_in_lieu_items.len(), 2);
            (
                serde_json::from_value::<pnl::Report>(report["security_pnl"].clone()).unwrap(),
                additive.currency.clone(),
                serde_json::from_value::<fx::Report>(report["account_fx_split"].clone()).unwrap(),
                additive.cash.clone(), additive.trades.clone(),
                value["frozen"]["report"]["draft"]["query"]["summary"]["known_ms"].as_i64().unwrap(),
                serde_json::from_value(report["total_money_contribution"].clone()).unwrap(),
                Some((value, raw)),
            )
        } else {
            // Independent synthetic fallback; normal workspace tests need no private runtime file.
            let d = |s: &str| s.parse().unwrap();
            let item = pnl::calculate(&id(15000), DAY + 25, DAY + 250, sample());
            let native = pnl::Report { version: "frozen-native-security-pnl-v1".into(),
                frozen_id: id(28000), from_ms: DAY + 25, to_ms: DAY + 250,
                items: vec![item.clone()], issue: None };
            let source = fx::Input { account: item.account.clone(), native_currency: "USD".into(),
                report_currency: "CNY".into(), opening: fx::Value { native: d("10000"), converted: d("60000"), rate: d("6") },
                closing: fx::Value { native: d("11300.25"), converted: d("79101.75"), rate: d("7") },
                external_flows: vec![], fx_observation_ids: vec!["fx-open".into(), "fx-close".into()],
                fx_context_ids: vec!["synthetic-fx-proof".into()], expected_contribution: d("19101.75") };
            let mut split = fx::calculate(&native.frozen_id, vec![source], d("19101.75"));
            split.from_ms = Some(native.from_ms); split.to_ms = Some(native.to_ms);
            let mut cash = [("dividend", "100", a::CashKind::Dividend), ("fee", "-5", a::CashKind::Fee), ("tax", "-2", a::CashKind::Tax)]
                .into_iter().map(|(name, amount, kind)| a::Cash { id: name.into(), account: item.account.clone(),
                    currency: "USD".into(), at_ms: DAY + 160, amount: d(amount), kind,
                    source: "independent-synthetic-frozen-declaration".into(), security: None }).collect::<Vec<_>>();
            for (name, amount) in [("pil-positive", "12.5"), ("pil-negative", "-2.25")] {
                cash.push(a::Cash { id: name.into(), account: item.account.clone(), currency: "USD".into(),
                    at_ms: DAY + 160, amount: d(amount), kind: a::CashKind::PaymentInLieu,
                    source: "independent-synthetic-pil-row".into(), security: Some(a::SecurityIncomeSource {
                        catalog: item.catalog.clone(), instrument: item.instrument.clone(), listing: id(19102), listing_revision: 1,
                        symbol: "SYN-PIL-FAILURE".into(), raw_id: id(19103), raw_sha256: "a".repeat(64), stable_id: name.into() }) });
            }
            (native, "CNY".to_owned(), split, cash, inputs().trades, DAY + 500, d("19101.75"), None)
        };
    let run = |total, issue| a::calculate(&native, &currency, &split, cash.clone(), trades.clone(), known, total, issue);
    let success = run(expected, None);
    assert!(success.issue.is_none(), "{:?}", success.issue);
    if let Some((value, _)) = &original {
        assert_eq!(serde_json::to_value(&success).unwrap(), value["contribution"]["security_attribution"]);
    }
    let one = "1".parse().unwrap();
    let failure_specs = [
        ("source_issue", expected, Some("attribution_payment_in_lieu_source_invalid"), "attribution_payment_in_lieu_source_invalid"),
        ("total_mismatch", expected.checked_add_exact(one).unwrap(), None, "attribution_total_mismatch"),
    ];
    let mut exported = vec![];
    for (name, total, upstream_issue, issue) in failure_specs {
        let failed = run(total, upstream_issue);
        assert_eq!(failed.version, "frozen-security-cash-additive-v2-pil");
        assert_eq!(failed.issue.as_deref(), Some(issue));
        assert_eq!([failed.price, failed.dividend, failed.interest, failed.fee, failed.tax, failed.fx, failed.total, failed.payment_in_lieu], [None; 8]);
        assert!(failed.costs.is_empty() && failed.payment_in_lieu_items.is_empty());
        assert_eq!(failed.cash, cash); assert_eq!(failed.trades, trades);
        assert_eq!(failed.frozen_id, native.frozen_id);
        assert_eq!((failed.from_ms, failed.to_ms), (native.from_ms, native.to_ms));
        let serialized = serde_json::to_value(&failed).unwrap();
        assert!(serialized.get("payment_in_lieu").is_none() && serialized.get("payment_in_lieu_items").is_none());
        if let Some((value, _)) = &original {
            let mut contribution = value["contribution"].clone();
            contribution["security_attribution"] = serialized;
            exported.push(serde_json::json!({"case": name, "expected_issue": issue, "contribution": contribution}));
        }
    }
    assert_eq!(run(expected, None), success, "Failure cannot change a later valid public calculation");
    if let Ok(output) = std::env::var("M3_PIL_FAILURE_DTO") {
        let (value, original_bytes) = original.as_ref().expect("Native input required for consumer export");
        assert_eq!(original_bytes, &std::fs::read(std::env::var("M3_PIL_INPUT_DTO").unwrap()).unwrap());
        let exported = serde_json::json!({"frozen": value["frozen"], "successful_contribution": value["contribution"],
            "cases": exported, "actual_native_input": true, "failure_producer": "nanfeng_core::security_attribution::calculate",
            "native_runtime_failure_claimed": false, "original_native_input_unchanged": true});
        let file = std::fs::OpenOptions::new().write(true).create_new(true).open(output).unwrap();
        serde_json::to_writer_pretty(file, &exported).unwrap();
    }
}
#[test]
fn source_gap_and_foreign_binding_never_become_zero_pnl() {
    let mut missing=sample(); missing.closing.as_mut().unwrap().price=None;
    let item=pnl::calculate(&id(15000),DAY+25,DAY+250,missing);
    assert_eq!(item.issue.as_deref(),Some("security_quote_missing")); assert!(item.security_pnl.is_none());
    let item=pnl::calculate(&id(29999),DAY+25,DAY+250,sample());
    assert_eq!(item.issue.as_deref(),Some("security_position_binding_invalid")); assert!(item.realized_change.is_none());
}
#[test]
fn liquidated_security_needs_no_closing_quote() {
    let mut item=sample();
    let mut trades=inputs().trades;
    trades[1].quantity="100".parse().unwrap(); trades[1].execution_price="120".parse().unwrap();
    let position=project_at(&trades,DAY+250,DAY+500).unwrap();
    item.closing=Some(Endpoint {position,price:None,market_ids:vec![],market_fingerprint:None,post_action_quote_id:None});
    let result=pnl::calculate(&id(15000),DAY+25,DAY+250,item);
    assert_eq!(result.realized_change.unwrap().to_string(),"1987");
    assert_eq!(result.unrealized_change.unwrap().to_string(),"10");
    assert_eq!(result.security_pnl.unwrap().to_string(),"1997");
}

#[test]
fn frozen_closing_rate_translates_net_pnl_without_adding_trade_costs_again() {
    use nanfeng_core::account_fx_split::{self as fx,Input,Value};
    let item=pnl::calculate(&id(15000),DAY+25,DAY+250,sample());
    let native=pnl::Report{version:"frozen-native-security-pnl-v1".into(),frozen_id:id(28000),
        from_ms:DAY+25,to_ms:DAY+250,items:vec![item.clone()],issue:None};
    let d=|s:&str|s.parse().unwrap();
    let source=Input{account:item.account.clone(),native_currency:"USD".into(),report_currency:"CNY".into(),
        opening:Value{native:d("10000"),converted:d("60000"),rate:d("6")},
        closing:Value{native:d("11197"),converted:d("78379"),rate:d("7")},
        external_flows:vec![],fx_observation_ids:vec!["opening-fx".into(),"closing-fx".into()],fx_context_ids:vec!["fx-proof".into()],expected_contribution:d("18379")};
    let mut split=fx::calculate(&native.frozen_id,vec![source],d("18379"));
    split.from_ms=Some(native.from_ms);split.to_ms=Some(native.to_ms);
    let report=pnl::reporting(&native,"CNY",&split);
    assert!(report.issue.is_none());
    assert_eq!(report.items[0].realized_change,d("2765"));
    assert_eq!(report.items[0].unrealized_change,d("5614"));
    assert_eq!(report.items[0].security_pnl,d("8379"));
    assert_eq!(split.fx_change,Some(d("10000")));
    assert_eq!(report.items[0].source.fx_observation_ids,vec!["opening-fx","closing-fx"]);
    let mut changed=split.clone();changed.frozen_id=id(28001);
    assert!(pnl::reporting(&native,"CNY",&changed).items.is_empty());
    let mut changed=split.clone();changed.items[0].source.native_currency="EUR".into();
    assert_eq!(pnl::reporting(&native,"CNY",&changed).issue.as_deref(),Some("security_reporting_currency_mismatch"));
    let mut changed=split.clone();changed.items[0].source.closing.rate=d("8");
    assert!(pnl::reporting(&native,"CNY",&changed).items.is_empty());
    let mut missing=native.clone();missing.items[0].unrealized_change=None;
    assert!(pnl::reporting(&missing,"CNY",&split).items.is_empty());
    let mut changed=split.clone();changed.from_ms=Some(native.from_ms-1);
    assert!(pnl::reporting(&native,"CNY",&changed).items.is_empty());
    let mut changed=native.clone();changed.items[0].opening.as_mut().unwrap().position.as_of_ms+=1;
    assert!(pnl::reporting(&changed,"CNY",&split).items.is_empty());
}
