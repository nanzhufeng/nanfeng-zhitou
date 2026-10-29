// Disposable keys and independent cash/FX facts; actual Native return commands.
#[test]
fn native_paired_transfer_component_json_fx_lock_reopen() {
    let mut cases = vec![];
    for (costs, eur) in [(true, false), (false, false), (true, true)] {
        let (_temp, mut r, person) = runtime();
        r.mode = "offline".into();
        let d = |s: &str| s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
        let l = r.finance.as_mut().unwrap();
        let mut accounts = vec![];
        for (label, opening) in [("native transfer source", "1000"), ("native transfer destination", "500")] {
            let p = l.preview_mapped(Input::Account { label: label.into(), opening: d(opening), opening_ms: 10,
                evidence: "independent synthetic opening receipt".into() }, 100, Some("USD".into()), None).unwrap();
            accounts.push(l.confirm(&p.token, 101).unwrap().result.account.id);
        }
        let p = l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft {
            label: "both actual transfer ends".into(), cash_accounts: accounts.clone(), groups: vec![],
            reason: "explicit complete boundary".into() }, 110).unwrap();
        let scope = l.finish_fund_portfolio_scope(&p, true, 111).unwrap().unwrap();
        for (index, amount, at, recorded) in [(0, if costs { "-105" } else { "-100" }, 300, 410),
            (1, "100", 300, 412), (1, "20", 310, 414)] {
            let p = l.preview(Input::Cash { account: accounts[index].clone(), amount: d(amount), effective_ms: at,
                order: 1, evidence: format!("independent synthetic bank receipt {index}/{at}") }, recorded).unwrap();
            l.confirm(&p.token, recorded + 1).unwrap();
        }
        let mut fx_ids = vec![];
        if eur {
            for (at, rate, now) in [(150, "0.8", 420), (300, "0.85", 421), (400, "0.9", 422)] {
                let body = serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"EUR","rate":rate,
                    "effective_ms":at,"source":"independent synthetic FX observation","status":"official",
                    "timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();
                fx_ids.push(l.archive_fx_file(&body, "explicit synthetic local use".into(), true, now).unwrap().id);
            }
        }
        let send = |r: &mut Runtime<Keys>, op: serde_json::Value| {
            eprintln!("transfer native stage: {}", op["action"]);
            r.act(serde_json::from_value(serde_json::json!({
                "action":"finance","key":person.key(),"access_id":r.access_id,"operation":op})).unwrap())
        };
        let currency = if eur { "EUR" } else { "USD" };
        let query = serde_json::json!({"from_ms":200,"summary":{"currency":currency,"at_ms":400,"known_ms":0,
            "market_offset":0,"market_max_age":1000,"fx_max_age":1000,"valuation_policy":"fund_assets_v3",
            "fund_scope":{"id":scope.id,"nav_max_age_ms":1000}}});
        send(&mut r, serde_json::json!({"action":"portfolio_return_sources","query":query})).unwrap();
        let sources = serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_sources.as_ref().unwrap()).unwrap();
        let flows = sources["flows"].as_array().unwrap();
        let debit = flows.iter().find(|f| f["account"] == accounts[0]).unwrap();
        let credit = flows.iter().find(|f| f["amount"] == "100").unwrap();
        let choices: Vec<_> = flows.iter().map(|f| serde_json::json!({"id":f["id"],
            "kind":if f["id"] == debit["id"] || f["id"] == credit["id"] { serde_json::json!({"kind":"pair",
                "other":if f["id"] == debit["id"] { &credit["id"] } else { &debit["id"] },
                "zero_fees_confirmed":!costs,"fee_tax":if costs {serde_json::json!({"currency":"USD","principal":"100",
                    "fee":"2","tax":"3","evidence":"independent debit 105, credit 100, bank fee 2 tax 3"})} else {serde_json::Value::Null}})
            } else {serde_json::json!({"kind":"within","category":"interest","source_ref":"independent actual interest receipt",
                "not_transfer_confirmed":true})},"reason":"reviewed exact two ends and interest identity"})).collect();
        let prepare = serde_json::json!({"action":"portfolio_return_prepare","draft":{"query":{"from_ms":200,
            "summary":sources["closing"]["query"]},"choices":choices,"points":[],"reviewed":true,
            "approximate_requested":false,"reason":"independent endpoint and component gold"}});
        send(&mut r, prepare.clone()).unwrap();
        let preview = serde_json::to_value(r.portfolio_return_pending.as_ref().unwrap()).unwrap();
        let pnl = if eur { "163.5" } else if costs { "15" } else { "20" };
        assert_eq!(preview["report"]["sources"]["opening"]["total"], if eur { "1200" } else { "1500" });
        assert_eq!(preview["report"]["sources"]["closing"]["total"], if eur { "1363.5" } else if costs { "1515" } else { "1520" });
        assert_eq!(preview["report"]["result"]["money_pnl"], pnl);
        assert!(send(&mut r, serde_json::json!({"action":"portfolio_return_finish","token":preview["id"],
            "publish":true,"confirmed":false})).is_err());
        send(&mut r, prepare).unwrap();
        let token = r.portfolio_return_pending.as_ref().unwrap().id.clone();
        send(&mut r, serde_json::json!({"action":"portfolio_return_finish","token":token,
            "publish":true,"confirmed":true})).unwrap();
        let frozen = serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap();
        send(&mut r, serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).unwrap();
        let contribution = serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap();
        assert_eq!(frozen["contribution_version"], "frozen-money-contribution-v3-paired-boundaries");
        assert_eq!(contribution["version"], frozen["contribution_version"]);
        assert_eq!(contribution["total_money_contribution"], pnl);
        for (i, gold) in [(0, if eur { "90.5" } else if costs { "-5" } else { "0" }), (1, if eur { "73" } else { "20" })] {
            let id = format!("account:{}", accounts[i]);
            let component = contribution["components"].as_array().unwrap().iter().find(|c| c["component_id"] == id).unwrap();
            assert_eq!(component["money_contribution"], gold);
            let request = contribution["request"]["components"].as_array().unwrap().iter().find(|c| c["component_id"] == id).unwrap();
            assert_eq!(request["external_flows"][0]["amount"], if i == 0 { if eur { "-85" } else { "-100" } } else if eur { "85" } else { "100" });
        }
        assert!(contribution["account_fx_split"]["issue"].is_null());
        assert_eq!(contribution["account_fx_split"]["fx_change"], if eur { "150" } else { "0" });
        assert_eq!(contribution["account_fx_split"]["native_change_at_closing_rate"], if eur { "13.5" } else { pnl });
        send(&mut r, serde_json::json!({"action":"portfolio_return_transfer_fee_tax_cost","id":frozen["id"]})).unwrap();
        let cost = serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_transfer_fee_tax_cost.as_ref().unwrap()).unwrap();
        if costs {
            assert_eq!(cost["status"], "proven_pairs"); assert_eq!(cost["total"], if eur { "-4.25" } else { "-5" });
            assert_eq!(cost["items"][0]["native_fee"], "-2"); assert_eq!(cost["items"][0]["native_tax"], "-3");
            if eur { assert!(!cost["items"][0]["fx_observation_ids"].as_array().unwrap().is_empty()); }
        }
        send(&mut r, serde_json::json!({"action":"portfolio_return_history"})).unwrap();
        let history = serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_history.as_ref().unwrap()).unwrap();
        r.lock();
        assert!(send(&mut r, serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).is_err());
        assert!(send(&mut r, serde_json::json!({"action":"portfolio_return_transfer_fee_tax_cost","id":frozen["id"]})).is_err());
        r.act(Request::Offline { key: person.key() }).unwrap();
        send(&mut r, serde_json::json!({"action":"portfolio_return_by_id","id":frozen["id"]})).unwrap();
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap(), frozen);
        send(&mut r, serde_json::json!({"action":"portfolio_return_contribution","id":frozen["id"]})).unwrap();
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap(), contribution);
        send(&mut r, serde_json::json!({"action":"portfolio_return_transfer_fee_tax_cost","id":frozen["id"]})).unwrap();
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_transfer_fee_tax_cost.as_ref().unwrap()).unwrap(), cost);
        send(&mut r, serde_json::json!({"action":"portfolio_return_history"})).unwrap();
        assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().portfolio_return_history.as_ref().unwrap()).unwrap(), history);
        cases.push(serde_json::json!({"costs":costs,"currency":currency,"accounts":accounts,"fx_context_ids":fx_ids,
            "sources":sources,"preview":preview,"frozen":frozen,"contribution":contribution,"cost":cost}));
    }
    println!("G10_TRANSFER_COMPONENT_NATIVE={}", serde_json::json!({"cases":cases}));
}
