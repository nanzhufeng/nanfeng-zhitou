fn g18_matured_wire(r: &Runtime<Keys>, stage: &str) {
    if std::env::var("NF_G18_MATURED_WIRE").as_deref() == Ok("1") {
        println!("G18_MATURED_WIRE_{stage}={}", serde_json::to_string(r.finance_result.as_ref().unwrap()).unwrap());
    }
}

fn g18_matured_input(r: &mut Runtime<Keys>, p: &Profile, stage: &str, input: serde_json::Value) -> Result<(), String> {
    let operation = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;
    if std::env::var("NF_G18_MATURED_WIRE").as_deref() == Ok("1") {
        println!("G18_MATURED_INPUT_{stage}={input}");
    }
    send_finance(r, p, operation)
}

#[test]
fn native_term_matured_both_imported_sources_reopen_readonly() {
    use crate::ledger::Request as F;
    use nanfeng_core::term_deposits::SettlementKind;
    use nanfeng_storage::ledger_workflow::{TermActivityCashSourceDraft, TermImportedSettlementCorrectionDraft, TermSettlementCorrectionDraft};
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let send = |r: &mut Runtime<Keys>, operation| send_finance(r, &p, operation);
    let d = |v: &str| v.parse().unwrap();
    let day = |n: i64| 1767225600000 + (n - 1) * 86400000;
    send(&mut r, F::Preview { input: Input::Account { label: "本人合成定存账户".into(), opening: d("1000"), opening_ms: day(1)-1000, evidence: "合成期初1000；非银行账户".into() }, currency: Some("USD".into()), listing: None }).unwrap();
    let token = r.finance_result.as_ref().unwrap().preview.as_ref().unwrap().token.clone();
    send(&mut r, F::Confirm { token }).unwrap();
    let account = r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().account.clone();
    let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 2026 - 一月 6, 2026\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,2026-01-01,Old funding,-100\n存款和取款,Data,USD,2026-01-02,Correct funding,-120\n存款和取款,Data,USD,2026-01-04,Old receipt,102\n存款和取款,Data,USD,2026-01-05,Correct receipt,122\n".as_bytes().to_vec();
    send(&mut r, F::FileArchiveActivity { name: "synthetic-term-pair.csv".into(), raw: raw.clone() }).unwrap();
    let file = r.finance_result.as_ref().unwrap().file.as_ref().unwrap().clone();
    g18_matured_wire(&r, "archived");
    let import = |r: &mut Runtime<Keys>, line, at, stage: &str| {
        send(r, F::ActivityCashImportPreview { file_id: file.id.clone(), source_line: line, account: account.id.clone(), effective_ms: at, offset_minutes: 0, mapping_evidence: "本人核对合成U_SYN与USD账户".into() }).unwrap();
        g18_matured_wire(r, &format!("{stage}_preview"));
        let token = r.finance_result.as_ref().unwrap().activity_cash_import_preview.as_ref().unwrap().token.clone();
        send(r, F::ActivityCashImportConfirm { token, distinct_reason: "".into() }).unwrap();
        g18_matured_wire(r, stage);
        r.finance_result.as_ref().unwrap().activity_cash_import_receipt.as_ref().unwrap().event_id.clone()
    };
    let funding = import(&mut r, 8, day(1), "funding");
    send(&mut r, F::TermDepositRead { account: account.id.clone() }).unwrap(); g18_matured_wire(&r,"funded_read");
    let open = |confirmed| F::TermDepositOpen { account: account.id.clone(), principal: d("100"), opened_ms: day(1), maturity_ms: day(3), funding_cash_root: funding.clone(), evidence: "本人合成本金100；利率未知，现金已有独立凭证".into(), confirmed };
    assert!(send(&mut r, open(false)).is_err());
    g18_matured_input(&mut r, &p, "opened", serde_json::json!({"action":"term_deposit_open","account":account.id,"principal":"100","opened_ms":day(1),"maturity_ms":day(3),"funding_cash_root":funding,"evidence":"本人合成本金100；利率未知，现金已有独立凭证","confirmed":true})).unwrap();
    g18_matured_wire(&r, "opened");
    let deposit = r.finance_result.as_ref().unwrap().term_deposits.as_ref().unwrap()[0].clone();
    let receipt = import(&mut r, 10, day(4), "receipt");
    send(&mut r, F::TermDepositRead { account: account.id.clone() }).unwrap(); g18_matured_wire(&r,"before_settle_read");
    let settle = |confirmed| F::TermDepositSettle { account: account.id.clone(), deposit_id: deposit.terms.id.clone(), kind: SettlementKind::Matured, settled_ms: day(4), interest: d("3"), tax: d("1"), penalty: d("0"), receipt_cash_root: receipt.clone(), evidence: "实际合成到账102=本金100+利息3-税1；非合同利率推算".into(), confirmed };
    assert!(send(&mut r, settle(false)).is_err());
    g18_matured_input(&mut r, &p, "settled", serde_json::json!({"action":"term_deposit_settle","account":account.id,"deposit_id":deposit.terms.id,"kind":"matured","settled_ms":day(4),"interest":"3","tax":"1","penalty":"0","receipt_cash_root":receipt,"evidence":"实际合成到账102=本金100+利息3-税1；非合同利率推算","confirmed":true})).unwrap();
    g18_matured_wire(&r, "settled");
    let settled = r.finance_result.as_ref().unwrap().term_deposits.as_ref().unwrap()[0].clone();
    let original = serde_json::to_vec(&settled).unwrap();
    assert_eq!(r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().view.cash.to_string(), "1002");
    let summary_query = nanfeng_storage::financial_summary::Query { currency: "USD".into(), at_ms: day(6), known_ms: clock(), market_offset: 0, market_max_age: 0, fx_max_age: 0, valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2, fund_scope: None };
    send(&mut r, F::SummaryRead { query: summary_query.clone() }).unwrap();
    let before = r.finance_result.as_ref().unwrap().summary.as_ref().unwrap().clone();
    send(&mut r, F::SummaryFreeze { query: before.query, expected: before.fingerprint, expected_net_worth: None, confirmed: true }).unwrap();
    g18_matured_wire(&r, "before_correction_frozen");
    send(&mut r, F::SummaryHistory).unwrap();
    let before_history = r.finance_result.as_ref().unwrap().summary_history.as_ref().unwrap().clone();
    let source = |line, at| TermActivityCashSourceDraft { file_id: file.id.clone(), source_line: line, effective_ms: at, offset_minutes: 0, mapping_evidence: "本人核对合成U_SYN与USD账户".into() };
    let draft = TermImportedSettlementCorrectionDraft { base: TermSettlementCorrectionDraft { account: account.id.clone(), deposit_id: deposit.terms.id.clone(), expected_funding_revision: deposit.terms.id.clone(), expected_settlement_revision: settled.settlement.as_ref().unwrap().id.clone(), principal: d("120"), opened_ms: day(2), settled_ms: day(5), funding_order: 1, receipt_order: 1, evidence: "本人核对两端原件行9/11更正；净利息仍为2".into() }, funding_source: Some(source(9, day(2))), receipt_source: Some(source(11, day(5))) };
    g18_matured_input(&mut r, &p, "correction_preview", serde_json::json!({"action":"term_deposit_imported_settlement_correction_preview","draft":draft})).unwrap();
    g18_matured_wire(&r, "correction_preview");
    let preview = r.finance_result.as_ref().unwrap().term_imported_settlement_correction_preview.as_ref().unwrap().clone();
    assert_eq!(preview.original_funding_source.as_ref().unwrap().source_line, 8);
    assert_eq!(preview.original_receipt_source.as_ref().unwrap().source_line, 10);
    assert_eq!(preview.funding_source.as_ref().unwrap().source_line, 9);
    assert_eq!(preview.receipt_source.as_ref().unwrap().source_line, 11);
    send(&mut r, F::TermDepositRead { account: account.id.clone() }).unwrap();
    assert_eq!(serde_json::to_vec(&r.finance_result.as_ref().unwrap().term_deposits.as_ref().unwrap()[0]).unwrap(), original);
    assert_eq!(r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap().cash_events.len(), 2);
    g18_matured_input(&mut r, &p, "corrected", serde_json::json!({"action":"term_deposit_imported_settlement_correction_confirm","token":preview.token})).unwrap();
    g18_matured_wire(&r, "corrected");
    let corrected = r.finance_result.as_ref().unwrap().term_deposits.as_ref().unwrap()[0].clone();
    let final_terms = serde_json::to_vec(&corrected).unwrap();
    let snapshot = r.finance_result.as_ref().unwrap().snapshot.as_ref().unwrap();
    assert_eq!(snapshot.view.cash.to_string(), "1002", "1000-120+122; old legs are reversed");
    assert_eq!(snapshot.cash_events.len(), 6);
    let cash_events = serde_json::to_vec(&snapshot.cash_events).unwrap();
    let cash_view = serde_json::to_vec(&snapshot.view).unwrap();
    assert_eq!(corrected.terms.principal.to_string(), "120");
    assert_eq!(corrected.funding_cash.amount.to_string(), "-120");
    assert_eq!(corrected.receipt_cash.as_ref().unwrap().amount.to_string(), "122");
    assert_eq!(corrected.projection.net_interest.as_ref().unwrap().to_string(), "2");
    let mut source_receipts = Vec::new();
    for (line, reversed, expected) in [(8,true,funding.clone()),(10,true,receipt.clone()),(9,false,corrected.terms.funding_cash_root.clone()),(11,false,corrected.settlement.as_ref().unwrap().receipt_cash_root.clone())] {
        send(&mut r, F::ActivityCashImportReceipt { file_id: file.id.clone(), source_line: line }).unwrap();
        g18_matured_wire(&r, &format!("source_receipt_{line}"));
        let v = r.finance_result.as_ref().unwrap().activity_cash_import_receipt.as_ref().unwrap();
        assert_eq!(v.reversed, reversed); assert_eq!(v.event_id, expected); assert_eq!(v.raw_sha256, file.raw_sha256);
        source_receipts.push((line, serde_json::to_vec(v).unwrap()));
    }
    send(&mut r, F::FileSource { file_id: file.id.clone() }).unwrap(); g18_matured_wire(&r, "source");
    let original_source = serde_json::to_vec(r.finance_result.as_ref().unwrap()).unwrap();
    send(&mut r, F::TermDepositImportedSettlementCorrectionConfirm { token: preview.token.clone() }).unwrap();
    assert!(r.finance_result.as_ref().unwrap().term_imported_settlement_correction_confirmation.as_ref().unwrap().already_confirmed);
    assert!(send(&mut r, F::TermDepositImportedSettlementCorrectionPreview { draft: draft.clone() }).is_err());
    let query = nanfeng_storage::financial_summary::Query { currency: "USD".into(), at_ms: day(6), known_ms: clock(), market_offset: 0, market_max_age: 0, fx_max_age: 0, valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2, fund_scope: None };
    send(&mut r, F::SummaryRead { query: query.clone() }).unwrap(); g18_matured_wire(&r, "summary");
    let summary = r.finance_result.as_ref().unwrap().summary.as_ref().unwrap();
    assert_eq!(summary.total.as_ref().unwrap().to_string(), "1002");
    assert_eq!(summary.rows.len(), 1);
    assert_eq!(summary.rows[0].cash.as_ref().unwrap().to_string(), "1002");
    assert_eq!(corrected.projection.outstanding_principal.to_string(), "0");
    assert!(summary.rows[0].term_deposit_principal.is_none(), "closed deposits have no outstanding-principal subtotal");
    // Current SummaryRead deliberately advances known_ms. Freeze its exact public
    // preview; compare the immutable entire history instead of deleting live fields.
    let freeze_query = summary.query.clone();
    let expected = summary.fingerprint.clone();
    assert!(send(&mut r, F::SummaryFreeze { query: freeze_query.clone(), expected: expected.clone(), expected_net_worth: None, confirmed: false }).is_err());
    send(&mut r, F::SummaryFreeze { query: freeze_query, expected, expected_net_worth: None, confirmed: true }).unwrap();
    g18_matured_wire(&r, "summary_frozen");
    send(&mut r, F::SummaryHistory).unwrap(); g18_matured_wire(&r, "summary_history");
    let history_bytes = serde_json::to_vec(r.finance_result.as_ref().unwrap().summary_history.as_ref().unwrap()).unwrap();
    let history = r.finance_result.as_ref().unwrap().summary_history.as_ref().unwrap();
    for frozen in &before_history { assert!(history.iter().any(|v| serde_json::to_vec(v).unwrap() == serde_json::to_vec(frozen).unwrap())); }
    // Scope and return confirmation use the same public Runtime as the imported
    // cash legs, not a second ledger or a manufactured frozen DTO.
    send(&mut r, F::SummaryScopePrepare { draft: nanfeng_storage::fund_portfolio::Draft { label: "本人合成定存收益范围".into(), cash_accounts: vec![account.id.clone()], groups: vec![], reason: "唯一USD账户，无基金或第二账户".into() } }).unwrap();
    let scope_token = r.fund_scope_pending.as_ref().unwrap().id.clone();
    send(&mut r, F::SummaryScopeFinish { token: scope_token, publish: true, confirmed: true }).unwrap();
    let scope_id = r.finance_result.as_ref().unwrap().summary_scope.as_ref().unwrap().id.clone();
    use nanfeng_storage::portfolio_returns::scoped as ret;
    let return_query = ret::Query { from_ms: day(3), summary: nanfeng_storage::financial_summary::Query { known_ms: 0, valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3, fund_scope: Some(nanfeng_storage::financial_summary::FundScopeQuery { id: scope_id.clone(), nav_max_age_ms: 0 }), ..summary_query.clone() } };
    send(&mut r, F::PortfolioReturnSources { query: return_query.clone() }).unwrap(); g18_matured_wire(&r, "return_sources");
    let sources = r.finance_result.as_ref().unwrap().portfolio_return_sources.as_ref().unwrap().clone();
    assert_eq!(sources.opening.total.unwrap().to_string(), "1000");
    assert_eq!(sources.opening.rows[0].cash.unwrap().to_string(), "880");
    assert_eq!(sources.opening.rows[0].term_deposit_principal.unwrap().to_string(), "120");
    assert_eq!(sources.closing.total.unwrap().to_string(), "1002");
    assert_eq!(sources.flows.len(), 1);
    assert_eq!(sources.flows[0].amount.to_string(), "122");
    assert_eq!(sources.flows[0].at_ms, day(5));
    let return_draft = Box::new(ret::Draft { query: ret::Query { from_ms: return_query.from_ms, summary: sources.closing.query.clone() }, choices: sources.flows.iter().map(|f| ret::Choice { id: f.id.clone(), kind: ret::Kind::Settlement, reason: "本人核对更正后到账122；本金120与实际净利息2".into() }).collect(), points: vec![], reviewed: true, approximate_requested: false, reason: "本人完整核对合成定存期初1000与期末1002".into() });
    send(&mut r, F::PortfolioReturnPrepare { draft: return_draft.clone() }).unwrap();
    let token = r.portfolio_return_pending.as_ref().unwrap().id.clone();
    assert!(send(&mut r, F::PortfolioReturnFinish { token, publish: true, confirmed: false, period_coverage: None }).is_err());
    send(&mut r, F::PortfolioReturnPrepare { draft: return_draft.clone() }).unwrap(); g18_matured_wire(&r, "return_preview");
    let pending = r.portfolio_return_pending.as_ref().unwrap();
    assert_eq!(pending.report.result.money_pnl.unwrap().to_string(), "2");
    let coverage = nanfeng_core::mixed_fund_factors::Coverage { owner: pending.owner.clone(), scope_id, source_fingerprint: sources.fingerprint.clone(), from_ms: day(3), to_ms: day(6), known_ms: pending.report.draft.query.summary.known_ms, declared_ms: pending.prepared_ms, complete_period_declared: true, source_refs: std::collections::BTreeSet::from([sources.opening.fingerprint.clone(), sources.closing.fingerprint.clone()]).into_iter().collect(), evidence: "本人声明仅该合成USD账户完整期间；非真实银行认证".into() };
    let token = pending.id.clone();
    send(&mut r, F::PortfolioReturnFinish { token, publish: true, confirmed: true, period_coverage: Some(coverage) }).unwrap(); g18_matured_wire(&r, "return_frozen");
    let frozen = r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap().clone();
    let frozen_bytes = serde_json::to_vec(&frozen).unwrap();
    send(&mut r, F::PortfolioReturnContribution { id: frozen.id.clone() }).unwrap(); g18_matured_wire(&r, "return_contribution");
    let contribution = r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap();
    let factors = serde_json::to_value(contribution).unwrap();
    assert!(factors["general_mixed_factors"]["issue"].is_null(), "{factors}");
    for (key, expected) in [("total","2"),("interest","3"),("tax","-1"),("fee","0")] { assert_eq!(factors["general_mixed_factors"][key], expected); }
    let term_sources = factors["general_mixed_factors"]["term_sources"].as_array().unwrap();
    assert_eq!(term_sources.len(), 2);
    let closing_terms: serde_json::Value = serde_json::from_str(term_sources[1].as_str().unwrap()).unwrap();
    assert_eq!(closing_terms["deposits"][0], serde_json::to_value(&corrected).unwrap());
    let contribution_bytes = serde_json::to_vec(contribution).unwrap();
    r.lock(); assert!(send(&mut r, F::TermDepositRead { account: account.id.clone() }).is_err());
    r.act(Request::Offline { key: p.key() }).unwrap();
    let verify = |r: &mut Runtime<Keys>, stage: &str| {
        send(r, F::TermDepositRead { account: account.id.clone() }).unwrap(); g18_matured_wire(r, stage);
        let response = r.finance_result.as_ref().unwrap();
        assert_eq!(serde_json::to_vec(&response.term_deposits.as_ref().unwrap()[0]).unwrap(), final_terms);
        assert_eq!(serde_json::to_vec(&response.snapshot.as_ref().unwrap().cash_events).unwrap(), cash_events);
        assert_eq!(serde_json::to_vec(&response.snapshot.as_ref().unwrap().view).unwrap(), cash_view);
        send(r, F::SummaryRead { query: query.clone() }).unwrap(); g18_matured_wire(r, &format!("{stage}_summary"));
        assert_eq!(r.finance_result.as_ref().unwrap().summary.as_ref().unwrap().total.as_ref().unwrap().to_string(), "1002");
        send(r, F::SummaryHistory).unwrap(); g18_matured_wire(r, &format!("{stage}_summary_history"));
        assert_eq!(serde_json::to_vec(r.finance_result.as_ref().unwrap().summary_history.as_ref().unwrap()).unwrap(), history_bytes);
        send(r, F::FileSource { file_id: file.id.clone() }).unwrap();
        // Location/readonly are session metadata; the entire source payload stays exact.
        let current = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
        let old: serde_json::Value = serde_json::from_slice(&original_source).unwrap();
        assert!(current["file"].is_object());
        assert_eq!(current["file"], old["file"]);
        g18_matured_wire(r, &format!("{stage}_source"));
        for (line, expected) in &source_receipts {
            send(r, F::ActivityCashImportReceipt { file_id: file.id.clone(), source_line: *line }).unwrap();
            assert_eq!(serde_json::to_vec(r.finance_result.as_ref().unwrap().activity_cash_import_receipt.as_ref().unwrap()).unwrap(), *expected);
            g18_matured_wire(r, &format!("{stage}_receipt_{line}"));
        }
        send(r, F::PortfolioReturnById { id: frozen.id.clone() }).unwrap();
        assert_eq!(serde_json::to_vec(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap(), frozen_bytes);
        g18_matured_wire(r, &format!("{stage}_return_frozen"));
        send(r, F::PortfolioReturnContribution { id: frozen.id.clone() }).unwrap();
        assert_eq!(serde_json::to_vec(r.finance_result.as_ref().unwrap().portfolio_return_contribution.as_ref().unwrap()).unwrap(), contribution_bytes);
        g18_matured_wire(r, &format!("{stage}_return_contribution"));
    };
    verify(&mut r, "reopened");
    let (backup_raw, code) = g14_absent_backup(&mut r, &p);
    send(&mut r, F::RecoveryPrepare { raw: backup_raw, recovery_code: code.to_string() }).unwrap();
    let token = r.finance_result.as_ref().unwrap().recovery_preview.as_ref().unwrap().token.clone();
    send(&mut r, F::RecoveryConfirm { token }).unwrap();
    let workspace = r.finance_workspace.clone().unwrap();
    verify(&mut r, "readonly");
    assert!(r.finance_result.as_ref().unwrap().readonly);
    assert!(send(&mut r, F::TermDepositImportedSettlementCorrectionPreview { draft: draft.clone() }).unwrap_err().contains("只读"));
    assert!(send(&mut r, F::TermDepositImportedSettlementCorrectionConfirm { token: preview.token.clone() }).unwrap_err().contains("只读"));
    r.lock(); r.act(Request::Offline { key: p.key() }).unwrap();
    send(&mut r, F::RecoveryList).unwrap();
    send(&mut r, F::RecoveryOpen { workspace: Some(workspace) }).unwrap();
    verify(&mut r, "readonly_reopened");
    assert!(r.finance_result.as_ref().unwrap().readonly);
    let writes = vec![
        serde_json::json!({"action":"file_archive_activity","name":"gated.csv","raw":raw}),
        serde_json::json!({"action":"activity_cash_import_preview","file_id":file.id,"source_line":9,"account":account.id,"effective_ms":day(2),"offset_minutes":0,"mapping_evidence":"gate only"}),
        serde_json::json!({"action":"activity_cash_import_confirm","token":"invalid-token","distinct_reason":""}),
        serde_json::json!({"action":"activity_cash_import_cancel","token":"invalid-token"}),
        serde_json::json!({"action":"term_deposit_open","account":account.id,"principal":"100","opened_ms":day(1),"maturity_ms":day(3),"funding_cash_root":funding,"evidence":"gate only","confirmed":true}),
        serde_json::json!({"action":"term_deposit_settle","account":account.id,"deposit_id":deposit.terms.id,"kind":"matured","settled_ms":day(4),"interest":"3","tax":"1","penalty":"0","receipt_cash_root":receipt,"evidence":"gate only","confirmed":true}),
        serde_json::json!({"action":"term_deposit_imported_settlement_correction_preview","draft":draft}),
        serde_json::json!({"action":"term_deposit_imported_settlement_correction_confirm","token":preview.token}),
        serde_json::json!({"action":"term_deposit_imported_settlement_correction_cancel","token":preview.token}),
    ];
    for op in &writes { assert!(send(&mut r,serde_json::from_value(op.clone()).unwrap()).unwrap_err().contains("只读")); }
    let mut routes=writes;
    routes.extend([
        serde_json::json!({"action":"file_source","file_id":file.id}),
        serde_json::json!({"action":"activity_cash_import_receipt","file_id":file.id,"source_line":8}),
        serde_json::json!({"action":"term_deposit_read","account":account.id}),
    ]);
    for op in &routes {
        assert_eq!(r.act(Request::Finance { key:"wrong-owner".into(),access_id:r.access_id.clone(),operation:Box::new(serde_json::from_value(op.clone()).unwrap()) }).unwrap_err(),"IDENTITY_MISMATCH");
        assert_eq!(r.act(Request::Finance { key:p.key(),access_id:"stale-lease".into(),operation:Box::new(serde_json::from_value(op.clone()).unwrap()) }).unwrap_err(),"IDENTITY_MISMATCH");
    }
    r.lock();
    for op in &routes { assert!(send(&mut r,serde_json::from_value(op.clone()).unwrap()).is_err()); }
    r.act(Request::Offline { key:p.key() }).unwrap();
    r.cache.set_state(&p.key(),"revoked",false).unwrap();
    for op in &routes { assert_eq!(send(&mut r,serde_json::from_value(op.clone()).unwrap()).unwrap_err(),"该本地身份已注销或设备已撤销，需要重新在线登录"); }
}

#[test]
fn native_term_activity_archive_single_authenticated_request() {
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 2026 - 一月 6, 2026\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,2026-01-01,Old funding,-100\n".as_bytes().to_vec();
    send_finance(&mut r, &p, crate::ledger::Request::FileArchiveActivity { name: "minimal-synthetic.csv".into(), raw }).unwrap();
    assert!(r.finance_result.as_ref().unwrap().file.is_some());
}
