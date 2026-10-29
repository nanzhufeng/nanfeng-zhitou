use super::*;
use nanfeng_core::{trade_executions::TradeSide, securities::InstrumentKind};
use nanfeng_storage::{financial_summary as s, ledger_workflow::{Input, Ledger}, portfolio_returns::scoped as r};
#[path = "../../../core/tests/support/action_application_fixture.rs"]
mod action_fixture;

#[test]
fn identity_security_liquidation_freezes_proven_zero_and_realized_then_reopens() {
    run_security_freeze(true, false, false, false);
}

#[test]
fn identity_security_new_position_freezes_proven_zero_and_quote_then_reopens() {
    run_security_freeze(false, false, false, false);
}

#[test]
fn identity_security_split_freezes_action_and_quote_basis_then_reopens() {
    run_security_freeze(false, true, false, false);
}

#[test]
fn identity_security_dividend_exact_cash_receipt_freezes_and_survives_reversal() {
    run_security_freeze(false, false, true, false);
}

#[test]
fn identity_security_reporting_currency_uses_frozen_fx_and_reopens() {
    run_security_freeze(false,false,false,true);
}

fn run_security_freeze(liquidate: bool, split: bool, dividend: bool, cross: bool) {
    run_security_freeze_extended(liquidate,split,dividend,cross,false);
}
#[test]
fn identity_complete_cash_classification_and_trade_costs_add_up_in_reporting_currency() {
    run_security_freeze_extended(false,false,false,true,true);
}
fn run_security_freeze_extended(liquidate: bool, split: bool, dividend: bool, cross: bool, cash_mix:bool) {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let d = |v: &str| v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let opening = ledger.preview_mapped(Input::Account {
        label: "security prefix liquidation".into(), opening: d("20000"), opening_ms: 10,
        evidence: "independent synthetic opening".into(),
    }, 100, Some("USD".into()), None).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account.id;
    let security = ledger.define_security("SYNTH", "XNAS", "USD", "Synthetic", "fixture",
        InstrumentKind::Stock, "UTC", 1, 102).unwrap();
    let scope_preview = ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft {
        label: "owned security account".into(), cash_accounts: vec![account.clone()], groups: vec![],
        reason: "explicit owned account boundary".into(),
    }, 103).unwrap();
    let scope = ledger.finish_fund_portfolio_scope(&scope_preview, true, 104).unwrap().unwrap();
    for (side, price, fee, tax, at) in [(TradeSide::Buy,"100","10","0",110), (TradeSide::Sell,"120","2","1",150)] {
        if !liquidate && !split && side == TradeSide::Sell { continue; }
        let quantity = if split && side == TradeSide::Sell { "40" } else { "100" };
        let price = if split && side == TradeSide::Sell { "60" } else { price };
        let preview = ledger.preview_mapped(Input::Trade {
            account: account.clone(), side, quantity: d(quantity), price: d(price), fee: d(fee), tax: d(tax),
            trade_ms: at, settlement_ms: at, evidence: "synthetic liquidation source".into(),
        }, at+1, None, Some(security.listing.clone())).unwrap();
        ledger.confirm(&preview.token, at+2).unwrap();
    }
    let mut applied_id=None;
    if split || dividend {
        let mut observation = action_fixture::observation(1, nanfeng_core::corporate_actions::CorporateActionKind::Split, 130);
        observation.catalog = security.catalog.clone(); observation.instrument = security.instrument.clone();
        observation.listing = security.listing.clone();
        if dividend {
            observation.kind = nanfeng_core::corporate_actions::CorporateActionKind::CashDividend;
            observation.terms.ratio_numerator = None; observation.terms.ratio_denominator = None;
            observation.terms.cash_per_unit = Some(d("1"));
        }
        let event_key=if dividend {"cash-dividend-one"} else {"split-one"};
        let raw=serde_json::to_vec(&serde_json::json!({"events":[{
            "event_key":event_key,"kind":observation.kind,"state":observation.state,
            "terms":observation.terms,"effective_ms":130,"order":1,
            "date_basis":if dividend {"ex_entitlement"} else {"corporate_effective"},
            "payment_ms":if dividend {Some(140)} else {None},
            "cash_currency":if dividend {Some("USD")} else {None}
        }]})).unwrap();
        let archive_preview=ledger.prepare_corporate_source(nanfeng_core::corporate_action_sources::Input {
            listing:security.listing.clone(),source:"synthetic complete corporate source".into(),
            source_namespace:"security-freeze-vertical".into(),version:"1".into(),from_ms:104,to_ms:200,
            coverage:nanfeng_core::corporate_action_sources::Coverage::Complete,
            raw,reason:"explicit owned source archive".into()
        },210).unwrap();
        let archive=ledger.finish_corporate_source(&archive_preview,true,211).unwrap().unwrap();
        let application=ledger.prepare_corporate_application(nanfeng_storage::corporate_application_workflow::Draft {
            spin_off:None,
            source_id:archive.body.context.id,event_key:event_key.into(),account:account.clone(),flat_at_ms:104,
            history_through_ms:200,history_evidence:"synthetic complete source through explicit cutoff".into(),
            withholding_tax:if dividend {Some(d("0"))} else {None},reason:"explicit same-identity application".into()
        },220).unwrap();
        assert!(ledger.finish_corporate_application(&application.token,false,221).unwrap().is_none());
        let saved=ledger.finish_corporate_application(&application.token,true,222).unwrap().unwrap();
        applied_id=Some(saved.record.id.clone());
        assert_eq!(ledger.finish_corporate_application(&application.token,true,223).unwrap().unwrap(),saved);
        assert_eq!(ledger.read_corporate_application(&application.token).unwrap().unwrap(),saved);
    }
    if !liquidate {
        use nanfeng_core::market_intake::{SourceContract, DataKind, Permission, Coverage};
        let source = SourceContract {
            name: "synthetic endpoint quote".into(), version: "1".into(), kind: DataKind::Quote,
            permission: Permission::LocalUseDeclared, allows_cache: true, allows_display: true,
            coverage: Coverage::Partial, from_ms: 1, to_ms: 10000, delay_ms: Some(0),
        };
        let price = if split { "60" } else { "120" };
        ledger.archive_market_file(&security.listing, 0, "1970-01-01".into(), source.clone(),
            format!("{{\"kind\":\"quote\",\"effective_ms\":180,\"price\":\"{price}\",\"status\":\"derived_estimate\",\"interval\":\"tick\"}}").into_bytes(), 190).unwrap();
        let mut session_source = source; session_source.kind = DataKind::Session; session_source.coverage = Coverage::Complete;
        ledger.archive_market_file(&security.listing, 0, "1970-01-01".into(), session_source,
            br#"{"kind":"session","effective_ms":180,"status":"trading"}"#.to_vec(), 191).unwrap();
    }
    if cross {
        for (at,rate,recorded) in [(105,"6",230),(200,"7",231)] {
            let raw=serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"CNY","rate":rate,"effective_ms":at,
                "source":"synthetic frozen FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();
            ledger.archive_fx_file(&raw,"explicit permitted synthetic FX".into(),true,recorded).unwrap();
        }
    }
    let query = r::Query { summary: s::Query {
        currency: if cross {"CNY"} else {"USD"}.into(), at_ms: 200, known_ms: 250, market_offset: 0,
        market_max_age: 1000, fx_max_age: 1000, valuation_policy: s::ValuationPolicy::FundAssetsV3,
        fund_scope: Some(s::FundScopeQuery { id: scope.id, nav_max_age_ms: 1000 }),
    }, from_ms: 105 };
    if split || dividend {
        let incomplete = ledger.portfolio_return_sources(&query).unwrap();
        assert!(incomplete.closing.total.is_none());
        assert!(incomplete.closing.rows[0].issues.iter().any(|i| i.contains("post_action_quote_basis_missing")));
        let market = incomplete.closing.rows[0].markets[0].clone();
        drop(ledger);
        let mut vault = nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
        nanfeng_storage::market_intake::confirm_snapshot(vault.database(), &nanfeng_core::market_intake::ConfirmMarket {
            id: action_fixture::id(29001), query: market.query.clone(), expected_fingerprint: market.input_fingerprint.clone(),
            confirmed_by: p.user_id.clone(), confirmed_ms: 250,
            quote_action_basis: nanfeng_core::market_intake::QuoteActionBasis::PostCorporateActions,
            reason: "human reviewed unadjusted post split price".into(),
        }, &nanfeng_core::market_intake::MarketActor::Human { user_id: p.user_id.clone() }).unwrap();
        drop(vault);
        ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    }
    if cash_mix {
        for (index,(amount,at)) in [("100",160),("10",161),("-5",162),("-2",163)].into_iter().enumerate() {
            let preview=ledger.preview(Input::Cash{account:account.clone(),amount:d(amount),effective_ms:at,order:1,
                evidence:format!("synthetic independent classified cash {at}")},240+index as i64*2).unwrap();
            ledger.confirm(&preview.token,241+index as i64*2).unwrap();
        }
    }
    let sources = ledger.portfolio_return_sources(&query).unwrap();
    if dividend {
        assert!(sources.closing.total.is_none());
        assert!(sources.closing.rows[0].issues.iter().any(|i| i.contains("corporate_entitlement_value_incomplete")));
        let action = sources.closing.rows[0].security_positions.as_ref().unwrap()[0].action_report.as_ref().unwrap();
        assert_eq!(action.dividends[0].net, d("100"));
        assert!(!action.dividends[0].cash_booked);
        // A generic positive cash fact is not evidence of this exact entitlement.
        let cash = ledger.preview(Input::Cash { account: account.clone(), amount: d("100"), effective_ms: 140,
            order: 1, evidence: "synthetic cash without entitlement binding".into() }, 253).unwrap();
        let cash_confirmation = ledger.confirm(&cash.token, 254).unwrap();
        let cash_root = cash_confirmation.result.cash_events.last().unwrap().root.clone();
        let mut updated = query; updated.summary.known_ms = 255;
        let cash_sources = ledger.portfolio_return_sources(&updated).unwrap();
        assert!(cash_sources.closing.total.is_none());
        let choices = cash_sources.flows.iter().map(|flow| r::Choice { id: flow.id.clone(),
            kind: r::Kind::Within { category: r::IncomeExpense::Dividend, source_ref: "synthetic statement".into(), not_transfer_confirmed: true },
            reason: "cash purpose reviewed, no exact corporate entitlement binding".into(),
        }).collect();
        let preview = ledger.prepare_portfolio_return(r::Draft { query: updated.clone(), choices, points: vec![], reviewed: true,
            approximate_requested: true, reason: "cannot certify omitted entitlement".into() }, 260).unwrap();
        assert!(preview.report.result.money_pnl.is_none());
        let frozen = ledger.finish_portfolio_return(&preview, true, 261).unwrap().unwrap();
        let bytes = serde_json::to_vec(&frozen).unwrap();
        let source = &frozen.report.sources.closing.rows[0].security_positions.as_ref().unwrap()[0];
        let entitlement = &source.action_report.as_ref().unwrap().dividends[0];
        let view = ledger.dividend_receipt_view(&account, 200, 270).unwrap();
        assert_eq!(view.choices.len(), 1);
        assert_eq!(view.choices[0].entitlement.net, d("100"));
        assert!(view.choices[0].request.scope.history.is_some());
        assert_eq!(view.choices[0].cash[0].root, cash_root);
        let receipt_preview = ledger.prepare_dividend_receipt(nanfeng_storage::dividend_cash_receipts::Draft {
            account: account.clone(), business_ms: 200, application_id: entitlement.application_id.clone(), cash_root: cash_root.clone(),
            evidence: "explicit exact DividendIncome cash root receipt".into(),
        }, 270).unwrap();
        let receipt = receipt_preview.receipt.clone();
        assert!(ledger.read_dividend_receipt(&receipt_preview.token).unwrap().is_none());
        assert!(!ledger.confirm_dividend_cash_receipt(&receipt, false, 270).unwrap());
        assert!(ledger.finish_dividend_receipt(&receipt_preview.token, false, 271).unwrap().is_none());
        assert!(ledger.finish_dividend_receipt(&"0".repeat(64), true, 271).is_err());
        let saved = ledger.finish_dividend_receipt(&receipt_preview.token, true, 271).unwrap().unwrap();
        let mut committed_receipt = receipt.clone(); committed_receipt.recorded_ms = 271;
        assert_eq!(saved.receipt, committed_receipt);
        assert_eq!(ledger.finish_dividend_receipt(&receipt_preview.token, true, 272).unwrap().unwrap(), saved);
        assert_eq!(ledger.read_dividend_receipt(&receipt_preview.token).unwrap().unwrap(), saved);
        assert!(ledger.confirm_dividend_cash_receipt(&committed_receipt, true, 271).unwrap());
        let mut conflict = receipt.clone(); conflict.evidence = "different receipt".into();
        assert!(ledger.confirm_dividend_cash_receipt(&conflict, true, 270).is_err());
        let mut foreign = receipt.clone(); foreign.request.scope.context.owner = "22222222222222222222222222222222".into();
        assert!(ledger.confirm_dividend_cash_receipt(&foreign, true, 270).is_err());
        updated.summary.known_ms = 280;
        let complete_sources = ledger.portfolio_return_sources(&updated).unwrap();
        assert_eq!(complete_sources.closing.total, Some(d("22090")));
        assert!(complete_sources.closing.rows[0].security_positions.as_ref().unwrap()[0].action_report.as_ref().unwrap().dividends[0].cash_booked);
        let mut draft = preview.report.draft.clone(); draft.query = updated.clone();
        let complete = ledger.prepare_portfolio_return(draft, 290).unwrap();
        assert_eq!(complete.report.result.money_pnl, Some(d("2090")));
        let complete_frozen = ledger.finish_portfolio_return(&complete, true, 291).unwrap().unwrap();
        let complete_bytes = serde_json::to_vec(&complete_frozen).unwrap();
        let complete_contribution = serde_json::to_vec(&ledger.portfolio_return_contribution(&complete_frozen.id).unwrap()).unwrap();
        let additive=ledger.portfolio_return_contribution(&complete_frozen.id).unwrap().security_attribution.unwrap();
        assert!(additive.issue.is_none(),"{:?}",additive.issue);
        assert_eq!([additive.price,additive.dividend,additive.fee,additive.tax,additive.fx,additive.total],
            [Some(d("2000")),Some(d("100")),Some(d("-10")),Some(d("0")),Some(d("0")),Some(d("2090"))]);
        let reporting=ledger.portfolio_return_contribution(&complete_frozen.id).unwrap().security_reporting.unwrap();
        assert!(reporting.issue.is_none());
        assert_eq!(reporting.items[0].security_pnl,d("1990"),"net dividend cash remains separate from securities");
        assert_eq!(ledger.portfolio_return_contribution(&complete_frozen.id).unwrap().security_pnl.unwrap().items[0].security_pnl, Some(d("1990")), "dividend cash is not added to security subledger P&L");
        let reverse = ledger.preview(Input::ReverseCash { account: account.clone(), target: cash_root,
            evidence: "later source reversal".into() }, 300).unwrap();
        ledger.confirm(&reverse.token, 301).unwrap();
        updated.summary.known_ms = 310;
        assert!(ledger.portfolio_return_sources(&updated).unwrap().closing.total.is_none());
        assert_eq!(serde_json::to_vec(&ledger.portfolio_return_contribution(&complete_frozen.id).unwrap()).unwrap(), complete_contribution);
        drop(ledger);
        let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
        assert_eq!(reopened.read_dividend_receipt(&receipt_preview.token).unwrap().unwrap(), saved);
        assert_eq!(reopened.finish_dividend_receipt(&receipt_preview.token, true, 320).unwrap().unwrap(), saved);
        let history = reopened.portfolio_return_history().unwrap();
        assert_eq!(serde_json::to_vec(&history[0]).unwrap(), complete_bytes);
        assert_eq!(serde_json::to_vec(&history[1]).unwrap(), bytes);
        assert_eq!(serde_json::to_vec(&reopened.portfolio_return_contribution(&complete_frozen.id).unwrap()).unwrap(), complete_contribution);
        return;
    }
    assert_eq!(sources.opening.total, Some(d(if cross {"120000"} else {"20000"})), "{:#?}", sources.opening.rows);
    let expected = if liquidate || split { "1987" } else { "1990" };
    assert_eq!(sources.closing.total, Some(d(if cash_mix {"154651"} else if cross {"153930"} else if liquidate || split { "21987" } else { "21990" })));
    let choices=if cash_mix {sources.flows.iter().map(|f|r::Choice{id:f.id.clone(),kind:r::Kind::Within {
        category:match f.at_ms {160=>r::IncomeExpense::Dividend,161=>r::IncomeExpense::Interest,162=>r::IncomeExpense::Fee,163=>r::IncomeExpense::Tax,_=>panic!("unexpected cash")},
        source_ref:format!("independent cash statement {}",f.at_ms),not_transfer_confirmed:true},reason:"complete per-flow owner classification".into()}).collect()} else {vec![]};
    let preview = ledger.prepare_portfolio_return(r::Draft {
        query, choices, points: vec![], reviewed: true, approximate_requested: true,
        reason: "independent 11997 sale less 10010 cost = 1987".into(),
    }, 260).unwrap();
    let frozen = ledger.finish_portfolio_return(&preview, true, 261).unwrap().unwrap();
    assert_eq!(frozen.report.result.money_pnl, Some(d(if cash_mix {"34651"}else if cross {"33930"} else {expected})));
    let contribution = ledger.portfolio_return_contribution(&frozen.id).unwrap();
    let additive=contribution.security_attribution.as_ref().unwrap();
    assert!(additive.issue.is_none(),"{:?}",additive.issue);
    assert_eq!(additive.total,frozen.report.result.money_pnl);
    assert_eq!(additive.costs.len(),if liquidate || split {2}else{1});
    assert_eq!(additive.price,Some(d(if cross {"14000"}else{"2000"})));
    assert_eq!(additive.fee,Some(d(if cash_mix {"-105"}else if cross {"-70"}else if liquidate || split {"-12"}else{"-10"})));
    assert_eq!(additive.tax,Some(d(if cash_mix {"-14"}else if liquidate || split {"-1"}else{"0"})));
    if cash_mix {
        assert_eq!(additive.dividend,Some(d("700")));assert_eq!(additive.interest,Some(d("70")));
        assert_eq!(additive.cash.len(),4);assert_eq!(additive.trades.len(),1);
    }
    let reporting=contribution.security_reporting.as_ref().unwrap();
    assert!(reporting.issue.is_none(),"{:?}",reporting.issue);
    assert_eq!(reporting.report_currency,if cross {"CNY"} else {"USD"});
    assert_eq!(reporting.items[0].security_pnl,d(if cross {"13930"} else {expected}));
    assert_eq!(reporting.items[0].source.closing.rate,d(if cross {"7"} else {"1"}));
    if cross {
        assert_eq!(contribution.account_fx_split.as_ref().unwrap().fx_change,Some(d("20000")));
        assert!(!reporting.items[0].source.fx_observation_ids.is_empty());
        assert!(!reporting.items[0].source.fx_context_ids.is_empty());
    }
    assert_eq!(contribution.account_fx_split.as_ref().unwrap().from_ms,Some(105));
    assert_eq!(contribution.account_fx_split.as_ref().unwrap().to_ms,Some(200));
    let securities = contribution.security_pnl.as_ref().unwrap();
    assert_eq!(securities.items.len(), 1, "{securities:#?}");
    let item = &securities.items[0];
    assert_eq!(item.realized_change, Some(d(if liquidate { "1987" } else if split { "395" } else { "0" })), "{item:#?}");
    assert_eq!(item.unrealized_change, Some(d(if liquidate { "0" } else if split { "1592" } else { "1990" })));
    assert_eq!(item.security_pnl, Some(d(expected)));
    assert_eq!(item.opening.as_ref().unwrap().position.book_cost, d("0"));
    assert_eq!(item.closing.as_ref().unwrap().position.book_cost, d(if liquidate { "0" } else if split { "8008" } else { "10010" }));
    let frozen_bytes = serde_json::to_vec(&frozen).unwrap();
    let contribution_bytes = serde_json::to_vec(&contribution).unwrap();
    // A subsequently recorded, backdated trade changes current truth only.
    let late = ledger.preview_mapped(Input::Trade {
        account: account.clone(), side: TradeSide::Buy, quantity: d("1"), price: d("10"), fee: d("0"), tax: d("0"),
        trade_ms: 170, settlement_ms: 170, evidence: "late synthetic source outside frozen prefix".into(),
    }, 270, None, Some(security.listing.clone())).unwrap();
    ledger.confirm(&late.token, 271).unwrap();
    assert_eq!(serde_json::to_vec(&ledger.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(), contribution_bytes);
    if split {
        let mut request = frozen.report.sources.closing.rows[0].security_positions.as_ref().unwrap()[0].request.clone();
        request.known_ms = 280;
        drop(ledger);
        let mut vault = nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
        nanfeng_storage::action_application::revoke(vault.database(), &nanfeng_storage::action_application::RevokeAction {
            id: action_fixture::id(29701), request, target: applied_id.unwrap(), recorded_ms: 281,
            reason: "human reversal after original return freeze".into(),
        }, &nanfeng_core::portfolio_projection::ProjectionActor::Human { user_id: p.user_id.clone() }).unwrap();
        drop(vault);
        ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        assert_eq!(serde_json::to_vec(&ledger.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(), contribution_bytes);
    }
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(serde_json::to_vec(&ledger.portfolio_return_history().unwrap()[0]).unwrap(), frozen_bytes);
    assert_eq!(serde_json::to_vec(&ledger.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(), contribution_bytes);
}
