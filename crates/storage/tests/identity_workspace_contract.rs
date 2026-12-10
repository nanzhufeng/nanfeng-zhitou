#[path = "modules/fund_overlap_product_contract.rs"]
mod fund_overlap_product_tests;
#[path = "modules/fund_input_precision_contract.rs"]
mod fund_input_precision_tests;
#[path = "modules/fund_source_cost_contract.rs"]
mod fund_source_cost_tests;
#[path = "modules/fund_account_cash_contract.rs"]
mod fund_account_cash_tests;
#[path = "modules/fund_pending_source_contract.rs"]
mod fund_pending_source_tests;
#[path = "modules/fund_history_contract.rs"]
mod fund_history_tests;
#[path = "modules/archive_trade_table_contract.rs"]
mod archive_trade_table_tests;
#[path = "modules/security_return_prefix_contract.rs"]
mod security_return_prefix_tests;
#[path = "modules/mixed_fund_factor_contract.rs"]
mod mixed_fund_factor_tests;
#[path = "modules/general_mixed_factor_contract.rs"]
mod general_mixed_factor_tests;
#[path = "modules/fund_capital_factor_contract.rs"]
mod fund_capital_factor_tests;
#[path = "modules/fund_reinvestment_factor_contract.rs"]
mod fund_reinvestment_factor_tests;
#[path = "modules/fund_pending_entitlement_contract.rs"]
mod fund_pending_entitlement_tests;
#[path = "modules/single_sign_return_contract.rs"]
mod single_sign_return_tests;
#[path = "modules/transfer_component_boundary_contract.rs"]
mod transfer_component_boundary_tests;
#[path = "modules/unheld_opportunity_contract.rs"]
mod unheld_opportunity_tests;
#[path = "meeting_calendar/contract.rs"]
mod meeting_calendar_tests;
#[path = "sell_followup/contract.rs"]
mod sell_followup_tests;
#[path = "sell_total_return/contract.rs"]
mod sell_total_return_tests;
#[path = "term_deposits/contract.rs"]
mod term_deposit_tests;
#[path = "net_worth/contract.rs"]
mod net_worth_tests;
#[path = "market_insights/contract.rs"]
mod market_insight_tests;
#[path = "modules/ai_service_settings_contract.rs"]
mod ai_service_settings_tests;
#[path = "modules/securities_watchlist_contract.rs"]
mod securities_watchlist_tests;
#[path = "modules/broker_months_contract.rs"]
mod broker_months_tests;
use nanfeng_core::auth::AuthenticatedSession;
#[path = "modules/private_task_drafts_contract.rs"]
mod private_task_drafts_tests;
#[path = "review_contract/fixture.rs"]
mod investment_review_tests;
#[path = "typed_decision/contract.rs"]
mod typed_decision_tests;
use nanfeng_storage::{
    credentials::{CredentialError, KeyId, KeyRepository},
    identity_workspace::{ADAPTER, IdentityCache, PrivateWorkspace, Profile},
    vault::DatabaseKey,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
#[path = "../test-support/identity_fixture.rs"]
mod shared_identity_fixture;
use shared_identity_fixture::{TestKeys,profile,session};
#[test]
fn market_tool_notes_are_identity_bound_persistent_and_revision_checked() {
    use nanfeng_storage::{engineering_ledger::Ledger, market_tools::{ToolNoteDraft, ToolStatus}};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let alice = profile("11111111111111111111111111111111");
    let bob = profile("22222222222222222222222222222222");
    let a = cache.save_verified(&alice, "fixture", &session(&alice)).unwrap();
    let b = cache.save_verified(&bob, "fixture", &session(&bob)).unwrap();
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &a).unwrap();
    assert!(ledger.market_tool_notes().unwrap().is_empty());
    let draft = ToolNoteDraft {
        tool_id: "multi-asset".into(), expected_revision: 0,
        version: Some("2026-09".into()), status: ToolStatus::UserReportedAvailable,
        association: "组合".into(), permission: "需要登录".into(),
        note: "本人仅确认链接可访问，数据未核验".into(),
    };
    let saved = ledger.save_market_tool_note(draft.clone(), 1000).unwrap();
    assert_eq!(saved.revision, 1);
    assert_eq!(saved.owner, alice.user_id);
    assert!(ledger.save_market_tool_note(draft, 1001).is_err(), "lost receipt must re-read instead of duplicating");
    assert!(ledger.save_market_tool_note(ToolNoteDraft { tool_id: "unknown-tool".into(), expected_revision: 0,
        version: None, status: ToolStatus::Unknown, association: String::new(), permission: String::new(), note: String::new() }, 1002).is_err());
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &a).unwrap();
    assert_eq!(reopened.market_tool_notes().unwrap(), vec![saved]);
    let mut other = Ledger::open_identity(&parent, keys, &b).unwrap();
    assert!(other.market_tool_notes().unwrap().is_empty());
}
#[test]
fn workspace_preferences_migrate_v2_without_replacing_sample_or_identity() {
    use nanfeng_storage::{managed::ManagedVault, vault::Migration, identity_access};
    use nanfeng_core::auth::OwnerIdentity;
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let private = root.path().join("private");
    std::fs::create_dir(&private).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut old = ManagedVault::create(&private.join(p.key()), keys.clone()).unwrap();
    old.database().migrate(&[
        Migration { version: 1, name: "identity owner binding", sql: identity_access::SCHEMA },
        Migration { version: 2, name: "private identity sample", sql: "CREATE TABLE private_sample(id INTEGER PRIMARY KEY CHECK(id=1),value TEXT NOT NULL); INSERT INTO private_sample VALUES(1,'');" },
    ]).unwrap();
    let owner = OwnerIdentity::register(p.user_id.clone(), p.user_id.clone(), ADAPTER.into(), p.verified_ms).unwrap();
    identity_access::register_owner_identity(old.database(), &owner).unwrap();
    old.database().write(|tx| tx.execute("UPDATE private_sample SET value='existing v2 sample' WHERE id=1", [])).unwrap();
    drop(old);
    let mut migrated = PrivateWorkspace::open(&private, keys, grant).unwrap();
    assert_eq!(migrated.profile().key(), p.key());
    assert_eq!(migrated.read_sample().unwrap(), "existing v2 sample");
    assert_eq!(migrated.read_preferences().unwrap().revision, 0);
    assert!(migrated.read_preferences().unwrap().feature_review.is_empty());
}

#[test]
fn workspace_feature_review_is_persistent_isolated_and_revision_checked() {
    use nanfeng_storage::workspace_preferences::FeatureReviewChoice;
    use std::collections::BTreeMap;
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let private = root.path().join("private");
    std::fs::create_dir(&private).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let a = profile("11111111111111111111111111111111");
    let b = profile("22222222222222222222222222222222");
    let grant = cache.save_verified(&a, "test-token", &session(&a)).unwrap();
    let mut workspace = PrivateWorkspace::open(&private, keys.clone(), grant).unwrap();
    workspace.save_sample("sample stays independent").unwrap();
    let initial = workspace.read_preferences().unwrap();
    assert_eq!(initial.revision, 0);
    assert!(initial.feature_review.is_empty());
    assert!(!initial.hide_financial_data);
    assert_eq!(initial.report_currency, None);
    assert!(!initial.ai_execution_enabled, "new identities begin with AI actions disabled");
    let choices = BTreeMap::from([
        ("accounts_import".to_owned(), FeatureReviewChoice::Keep),
        ("identity_runtime".to_owned(), FeatureReviewChoice::Keep),
        ("about".to_owned(), FeatureReviewChoice::AdjustEntry),
    ]);
    let saved = workspace.save_preferences(0, &choices, true, Some("CNY"), true).unwrap();
    assert_eq!(saved.revision, 1);
    assert_eq!(saved.feature_review, choices);
    assert!(saved.hide_financial_data);
    assert_eq!(saved.report_currency.as_deref(), Some("CNY"));
    assert!(saved.ai_execution_enabled);
    assert!(workspace.save_preferences(0, &BTreeMap::new(), false, Some("USD"), false).is_err());
    assert!(workspace.save_preferences(1, &BTreeMap::from([("unrecognized_feature".into(), FeatureReviewChoice::Keep)]), false, None, false).is_err());
    assert!(workspace.save_preferences(1, &choices, true, Some("usd"), false).is_err());
    assert_eq!(workspace.read_preferences().unwrap(), saved);
    assert_eq!(workspace.read_sample().unwrap(), "sample stays independent");
    drop(workspace);
    let mut reopened = PrivateWorkspace::open(&private, keys.clone(), cache.offline(&a.key()).unwrap()).unwrap();
    assert_eq!(reopened.read_preferences().unwrap(), saved);
    let grant_b = cache.save_verified(&b, "test-token-b", &session(&b)).unwrap();
    let mut other = PrivateWorkspace::open(&private, keys.clone(), grant_b).unwrap();
    assert!(other.read_preferences().unwrap().feature_review.is_empty());
    assert!(!other.read_preferences().unwrap().hide_financial_data);
    assert_eq!(other.read_preferences().unwrap().report_currency, None);
    assert!(!other.read_preferences().unwrap().ai_execution_enabled);
    let cleared = reopened.save_preferences(1, &BTreeMap::new(), false, None, false).unwrap();
    assert_eq!(cleared.revision, 2);
    assert!(cleared.feature_review.is_empty());
    assert!(!cleared.hide_financial_data);
    assert_eq!(cleared.report_currency, None);
    assert!(!cleared.ai_execution_enabled);
}

#[test]
fn offered_feature_review_choices_roundtrip_in_original_private_workspace() {
    use nanfeng_storage::workspace_preferences::FeatureReviewChoice;
    use std::collections::BTreeMap;
    // The actual user-facing catalog is the independent input to the public save API.
    let catalog = include_str!("../../../apps/desktop-mobile/src/featureReviewCatalog.ts");
    let ids: Vec<&str> = catalog.lines().filter_map(|line| {
        let value = line.split_once("{id:")?.1.trim_start();
        let quote = value.chars().next()?;
        if quote != '\'' && quote != '"' { return None; }
        value[1..].split(quote).next()
    }).collect();
    assert!(ids.contains(&"android_local_diagnostics"));
    assert!(ids.contains(&"mobile_ordinary_decision"));
    let choices: BTreeMap<String, FeatureReviewChoice> = ids.iter().enumerate().map(|(index, id)| {
        ((*id).into(), match index % 3 {
            0 => FeatureReviewChoice::Keep,
            1 => FeatureReviewChoice::AdjustEntry,
            _ => FeatureReviewChoice::Defer,
        })
    }).collect();
    assert_eq!(choices.len(), ids.len(), "catalog IDs must be unique");
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let private = root.path().join("private");
    std::fs::create_dir(&private).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let a = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&a, "test-token", &session(&a)).unwrap();
    let mut workspace = PrivateWorkspace::open(&private, keys.clone(), grant).unwrap();
    workspace.save_sample("existing encrypted sample").unwrap();
    let saved = workspace.save_preferences(0, &choices, true, Some("HKD"), true)
        .expect("every offered review choice must be saveable through the original owner");
    assert_eq!(saved.revision, 1);
    assert_eq!(saved.feature_review, choices);
    let mut unknown = choices.clone();
    unknown.insert("unrecognized_future_feature".into(), FeatureReviewChoice::Keep);
    assert!(workspace.save_preferences(1, &unknown, false, None, false).is_err());
    assert!(workspace.save_preferences(0, &choices, false, None, false).is_err());
    assert_eq!(workspace.read_preferences().unwrap(), saved);
    drop(workspace);
    let mut reopened = PrivateWorkspace::open(&private, keys, cache.offline(&a.key()).unwrap()).unwrap();
    assert_eq!(reopened.read_preferences().unwrap(), saved);
    assert_eq!(reopened.read_sample().unwrap(), "existing encrypted sample");
}

#[test]
fn verified_binding_switch_logout_and_missing_key_fail_closed() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let cache_root = root.path().join("cache");
    let private = root.path().join("private");
    std::fs::create_dir(&private).unwrap();
    let a = profile("11111111111111111111111111111111");
    let b = profile("22222222222222222222222222222222");
    let mut cache = IdentityCache::open(&cache_root, keys.clone()).unwrap();
    assert!(cache.offline(&a.key()).is_err());
    assert!(cache.save_verified(&a, "test-token", &session(&b)).is_err());
    let grant = cache.save_verified(&a, "test-token", &session(&a)).unwrap();
    let mut wa = PrivateWorkspace::open(&private, keys.clone(), grant).unwrap();
    wa.save_sample("Alice only").unwrap();
    drop(wa);
    let grant = cache
        .save_verified(&b, "test-token-b", &session(&b))
        .unwrap();
    assert!(cache.offline(&a.key()).is_err());
    assert!(cache.credential(&a.key()).unwrap().token.is_empty());
    let mut wb = PrivateWorkspace::open(&private, keys.clone(), grant).unwrap();
    assert_eq!(wb.read_sample().unwrap(), "");
    wb.save_sample("Bob only").unwrap();
    drop(wb);
    drop(cache);
    let mut cache = IdentityCache::open(&cache_root, keys.clone()).unwrap();
    let mut wb =
        PrivateWorkspace::open(&private, keys.clone(), cache.offline(&b.key()).unwrap()).unwrap();
    assert_eq!(wb.read_sample().unwrap(), "Bob only");
    drop(wb);
    cache.set_state(&b.key(), "revoked", false).unwrap();
    assert!(cache.offline(&b.key()).is_err());
    let grant = cache
        .save_verified(&a, "new-test-token", &session(&a))
        .unwrap();
    let mut wa = PrivateWorkspace::open(&private, keys.clone(), grant).unwrap();
    assert_eq!(wa.read_sample().unwrap(), "Alice only");
    drop(wa);
    cache.set_state(&a.key(), "signed_out", false).unwrap();
    assert!(cache.offline(&a.key()).is_err());
    drop(cache);
    assert!(IdentityCache::open(&cache_root, Arc::new(TestKeys::default())).is_err());
    let mut original = IdentityCache::open(&cache_root, keys).unwrap();
    assert_eq!(original.profiles().unwrap().len(), 2);
}

#[test]
fn identity_finance_is_separate_and_replays_shared_financial_facts() {
    use nanfeng_core::trade_executions::TradeSide;
    use nanfeng_storage::ledger_workflow::{Input, Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let a = profile("11111111111111111111111111111111");
    let b = profile("22222222222222222222222222222222");
    let grant = cache.save_verified(&a, "test-a", &session(&a)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger
        .preview(
            Input::Account {
                label: "Alice finance".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 10,
                evidence: "explicit opening".into(),
            },
            100,
        )
        .unwrap();
    assert!(ledger.accounts().unwrap().is_empty());
    let account = ledger
        .confirm(&opening.token, 101)
        .unwrap()
        .result
        .account
        .id;
    let cash = ledger
        .preview(
            Input::Cash {
                account: account.clone(),
                amount: "100".parse().unwrap(),
                effective_ms: 20,
                order: 1,
                evidence: "cash fact".into(),
            },
            102,
        )
        .unwrap();
    ledger.confirm(&cash.token, 103).unwrap();
    let buy = ledger
        .preview(
            Input::Trade {
                account: account.clone(),
                side: TradeSide::Buy,
                quantity: "2".parse().unwrap(),
                price: "10".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "0".parse().unwrap(),
                trade_ms: 30,
                settlement_ms: 30,
                evidence: "synthetic buy".into(),
            },
            104,
        )
        .unwrap();
    ledger.confirm(&buy.token, 105).unwrap();
    let sell = ledger
        .preview(
            Input::Trade {
                account: account.clone(),
                side: TradeSide::Sell,
                quantity: "1".parse().unwrap(),
                price: "15".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "0".parse().unwrap(),
                trade_ms: 40,
                settlement_ms: 40,
                evidence: "synthetic sell".into(),
            },
            106,
        )
        .unwrap();
    ledger.confirm(&sell.token, 107).unwrap();
    drop(ledger);
    let grant_b = cache.save_verified(&b, "test-b", &session(&b)).unwrap();
    let mut bob = Ledger::open_identity(&parent, keys.clone(), &grant_b).unwrap();
    assert!(bob.accounts().unwrap().is_empty());
    assert!(bob.read(&account, 108).is_err());
    assert!(bob.confirm(&sell.token, 108).is_err());
    drop(bob);
    let grant = cache.save_verified(&a, "test-a-new", &session(&a)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let receipt = ledger.recent_receipt(109).unwrap().unwrap();
    assert!(receipt.committed);
    assert_eq!(receipt.token, sell.token);
    let view = receipt.result.unwrap();
    assert_eq!(view.view.cash.to_string(), "1093");
    assert_eq!(view.view.positions[0].book_cost.to_string(), "10.5");
    assert_eq!(view.trades.len(), 2);
    assert_eq!(view.cash_events.len(), 1);
    assert!(ledger.confirm(&sell.token, 110).unwrap().already_confirmed);
    assert_eq!(ledger.read(&account, 111).unwrap().trades.len(), 2);
    drop(ledger);
    // A legacy catalog at an identity-shaped path is rejected, never adopted/migrated.
    let legacy_parent = root.path().join("legacy");
    std::fs::create_dir(&legacy_parent).unwrap();
    let mut old = Ledger::open(&legacy_parent.join(a.key()), keys.clone(), true).unwrap();
    assert!(old.accounts().unwrap().is_empty());
    drop(old);
    assert!(Ledger::open_identity(&legacy_parent, keys.clone(), &grant).is_err());
    let mut old = Ledger::open(&legacy_parent.join(a.key()), keys, true).unwrap();
    assert!(old.accounts().unwrap().is_empty());
}

#[test]
fn interrupted_identity_finance_creation_resumes_only_its_marked_stage() {
    use nanfeng_storage::{
        ledger_workflow::{Ledger, migrations},
        managed::ManagedVault,
        vault::Migration,
    };
    for binding_written in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(TestKeys::default());
        let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
        let p = profile("11111111111111111111111111111111");
        let grant = cache.save_verified(&p, "test", &session(&p)).unwrap();
        let parent = root.path().join("finance");
        std::fs::create_dir(&parent).unwrap();
        let stage_id = "33333333333333333333333333333333";
        let stage = parent.join(format!(".creating-{stage_id}"));
        std::fs::write(parent.join(format!(".pending-{}.json",p.key())),serde_json::to_vec(&serde_json::json!({"version":1,"authority":p.authority,"principal":p.user_id,"stage":stage_id})).unwrap()).unwrap();
        let mut unfinished = ManagedVault::create(&stage, keys.clone()).unwrap();
        if binding_written {
            let mut schema: Vec<_> = migrations().into_iter().collect();
            schema.push(Migration {
                version: 6,
                name: "financial identity binding v1",
                sql: include_str!("../src/financial_identity.sql"),
            });
            unfinished.database().migrate(&schema).unwrap();
            unfinished
                .database()
                .write(|tx| {
                    tx.execute(
                        "INSERT INTO financial_identity VALUES(1,?1,?2,?2)",
                        rusqlite::params![p.authority, p.user_id],
                    )?;
                    tx.execute(
                        "INSERT INTO engineering_workspace VALUES(1,?1)",
                        [&p.user_id],
                    )?;
                    Ok(())
                })
                .unwrap();
        }
        drop(unfinished);
        let key_count = keys.0.lock().unwrap().len();
        let mut recovered = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        assert!(recovered.accounts().unwrap().is_empty());
        assert_eq!(key_count, keys.0.lock().unwrap().len());
        assert!(parent.join(p.key()).exists());
        assert!(!stage.exists());
        drop(recovered);
        std::fs::rename(
            parent.join(p.key()),
            parent.join("preserved-published-vault"),
        )
        .unwrap();
        assert!(Ledger::open_identity(&parent, keys.clone(), &grant).is_err());
        assert!(!parent.join(p.key()).exists());
        assert_eq!(key_count, keys.0.lock().unwrap().len());
    }
    // Interrupted draft records have never been published and cannot block retry.
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "test", &session(&p)).unwrap();
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let draft = parent.join(".creation-record-interrupted");
    std::fs::write(&draft, b"{\"version\":").unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert!(ledger.accounts().unwrap().is_empty());
    assert_eq!(std::fs::read(&draft).unwrap(), b"{\"version\":");
}

#[test]
fn archived_holding_source_can_be_resumed_after_identity_reopen() {
    use nanfeng_storage::ledger_workflow::Ledger;
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let raw = b"ClientAccountID,CurrencyPrimary,AssetClass,Symbol,Conid,ReportDate,Quantity,CostBasisMoney,LevelOfDetail\nU_SYN,USD,STK,AAPL,123,19700101,2,201,SUMMARY\n".to_vec();
    let first = ledger.archive_holdings("first.csv".into(), raw.clone(), 100, 0, 110).unwrap();
    let second = ledger.archive_holdings("second.csv".into(), raw, 100, 0, 120).unwrap();
    drop(ledger);
    let grant = cache.save_verified(&person, "reopened fixture", &session(&person)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let inventory = reopened.holding_sources_page(0).unwrap();
    assert_eq!(inventory.len(), 2);
    assert_eq!(inventory[0].id, second.id);
    assert_eq!(inventory[1].id, first.id);
    assert_eq!(inventory[1].name, "first.csv");
    assert_eq!(inventory[1].raw_sha256, first.raw_sha256);
    assert_eq!(reopened.holding_source(&inventory[1].id).unwrap().document.rows.len(), 1);
}

#[test]
fn activity_positions_compare_against_a_mapped_ledger_without_creating_holdings() {
    use nanfeng_core::securities::InstrumentKind;
    use nanfeng_storage::{holding_checks as hc, ledger_workflow::{Input, Ledger}};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opened = ledger.preview_mapped(Input::Account { label: "USD".into(), opening: "1000".parse().unwrap(),
        opening_ms: 10, evidence: "synthetic opening".into() }, 100, Some("USD".into()), None).unwrap();
    let account = ledger.confirm(&opened.token, 101).unwrap().result.account.id;
    let listing = ledger.define_security("ABC", "XNAS", "USD", "ABC", "synthetic mapping",
        InstrumentKind::Stock, "America/New_York", 10, 102).unwrap().listing;
    let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 1970 - 一月 1, 1970\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n未平仓持仓,Header,DataDiscriminator,资产分类,货币,代码,数量\n未平仓持仓,Data,Summary,股票,USD,ABC,2\n";
    let source = ledger.archive_holdings("activity-positions.csv".into(), raw.as_bytes().to_vec(), 118, 0, 120).unwrap();
    assert_eq!(source.document.version, nanfeng_core::holding_source::ACTIVITY_VERSION);
    let report = ledger.compare_holdings(hc::Compare { file_id: source.id.clone(),
        scopes: vec![hc::Scope { source_account: "U_SYN".into(), account: account.clone(), complete: true }],
        mappings: vec![hc::Mapping { line: 8, listing: Some(listing) }], basis: hc::QuantityBasis::TradeDate,
        cost_compatible: false, evidence: "synthetic statement scope and explicit listing".into() }, 121).unwrap();
    assert_eq!(report.status, "unknown", "missing source conid cannot certify whole-account matching");
    assert_eq!(report.rows[0].quantity.status, "difference");
    assert_eq!(report.rows[0].quantity.derived.unwrap().to_string(), "0");
    assert_eq!(report.rows[0].quantity.stated.unwrap().to_string(), "2");
    assert!(ledger.read(&account, 122).unwrap().view.positions.is_empty());
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.holding_source(&source.id).unwrap().document.rows.len(), 1);
    assert_eq!(reopened.holding_reports().unwrap()[0].id, report.id);
    assert!(reopened.read(&account, 122).unwrap().view.positions.is_empty());
}

#[test]
fn archived_activity_file_hands_off_exact_bytes_to_holding_source_once() {
    use nanfeng_core::broker_csv;
    use nanfeng_storage::{financial_files::NormalizedFile, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let alice = profile("11111111111111111111111111111111");
    let bob = profile("22222222222222222222222222222222");
    let a = cache.save_verified(&alice, "fixture", &session(&alice)).unwrap();
    let b = cache.save_verified(&bob, "fixture", &session(&bob)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &a).unwrap();
    let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 1970 - 一月 1, 1970\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n未平仓持仓,Header,DataDiscriminator,资产分类,货币,代码,数量\n未平仓持仓,Data,Summary,股票,USD,ABC,2\n".as_bytes().to_vec();
    let document = broker_csv::parse(&raw).unwrap();
    let file = ledger.archive_file("activity.csv".into(), raw, NormalizedFile {
        document, trade_times: vec![], balance_times: vec![], values: vec![],
        policy: serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v3"}),
    }).unwrap();
    let source = ledger.archive_holdings_from_financial_file(&file.id, 118, 0, 120).unwrap();
    assert_eq!(source.raw_sha256, file.raw_sha256);
    assert_eq!(source.document.rows.len(), 1);
    assert_eq!(ledger.archive_holdings_from_financial_file(&file.id, 118, 0, 121).unwrap().id, source.id,
        "an uncertain UI receipt must not duplicate the same derived source");
    assert!(ledger.archive_holdings_from_financial_file(&file.id, 86_400_100, 0, 86_400_200).is_err(),
        "source Period end must match the explicit local cutoff date");
    drop(ledger);
    let mut other = Ledger::open_identity(&parent, keys.clone(), &b).unwrap();
    assert!(other.archive_holdings_from_financial_file(&file.id, 118, 0, 122).is_err());
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &a).unwrap();
    assert_eq!(reopened.holding_source(&source.id).unwrap().raw_sha256, file.raw_sha256);
}

#[test]
fn archived_activity_settled_cash_compares_exact_source_line_without_writing_ledger() {
    use nanfeng_core::{broker_csv, cash_reconciliation::Reconciliation};
    use nanfeng_storage::{financial_files::NormalizedFile, ledger_workflow::{Input, Ledger}};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let alice = profile("11111111111111111111111111111111");
    let bob = profile("22222222222222222222222222222222");
    let a = cache.save_verified(&alice, "fixture", &session(&alice)).unwrap();
    let b = cache.save_verified(&bob, "fixture", &session(&bob)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &a).unwrap();
    let opening = ledger.preview(Input::Account { label:"Synthetic USD".into(), opening:"100".parse().unwrap(), opening_ms:1, evidence:"synthetic opening".into() }, 10).unwrap();
    let account = ledger.confirm(&opening.token, 11).unwrap().result.account.id;
    let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 1970 - 一月 1, 1970\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n现金报告,Header,货币总结,货币,总数,证券,期货,\n现金报告,Data,期末已结算现金,USD,100,100,0,\n现金报告,Data,期末已结算现金,基础货币总结,100,100,0,\n".as_bytes().to_vec();
    let file = ledger.archive_file("activity.csv".into(), raw.clone(), NormalizedFile {
        document:broker_csv::parse(&raw).unwrap(), trade_times:vec![], balance_times:vec![], values:vec![],
        policy:serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v4"}),
    }).unwrap();
    let before = ledger.read_at(&account, 118, 120).unwrap().view.cash;
    let matched = ledger.compare_activity_settled_cash(&file.id, 8, &account, 118, 0, "I checked the exact source account and end-of-day cutoff".into(), 120).unwrap();
    assert_eq!((matched.file_id.as_str(), matched.source_line, matched.source_account.as_str(), matched.currency.as_str()), (file.id.as_str(), 8, "U_SYN", "USD"));
    assert_eq!(matched.raw_sha256, file.raw_sha256);
    assert!(matches!(matched.status, Reconciliation::Matched { .. }));
    assert_eq!(ledger.read_at(&account, 118, 120).unwrap().view.cash, before);
    assert!(ledger.cash_reports().unwrap().is_empty(), "this read-only comparison is not a confirmed-file cash report or ledger write");
    assert!(ledger.compare_activity_settled_cash(&file.id, 9, &account, 118, 0, "mapping checked".into(), 120).is_err(), "base-currency summary cannot be selected as a per-currency source row");
    assert!(ledger.compare_activity_settled_cash(&file.id, 8, &account, 86_400_118, 0, "mapping checked".into(), 86_400_120).is_err(), "local cutoff date must match report Period end");
    let cash = ledger.preview(Input::Cash {account:account.clone(), amount:"10".parse().unwrap(), effective_ms:110, order:1, evidence:"synthetic cash change".into()}, 121).unwrap();
    ledger.confirm(&cash.token, 122).unwrap();
    let difference = ledger.compare_activity_settled_cash(&file.id, 8, &account, 118, 0, "mapping checked".into(), 123).unwrap();
    assert!(matches!(difference.status, Reconciliation::Difference { .. }));
    drop(ledger);
    let mut foreign = Ledger::open_identity(&parent, keys.clone(), &b).unwrap();
    assert!(foreign.compare_activity_settled_cash(&file.id, 8, &account, 118, 0, "mapping checked".into(), 124).is_err());
    let mut reopened = Ledger::open_identity(&parent, keys, &a).unwrap();
    assert!(matches!(reopened.compare_activity_settled_cash(&file.id, 8, &account, 118, 0, "mapping checked".into(), 125).unwrap().status, Reconciliation::Difference { .. }));
}

#[test]
fn confirmed_activity_cash_anchors_same_source_holding_and_cash_comparisons() {
    use nanfeng_core::{broker_csv, securities::InstrumentKind};
    use nanfeng_storage::{financial_files::{Mapping, NormalizedFile, NormalizedValues}, holding_checks as hc, ledger_workflow::{Input, Ledger}};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let first = ledger.preview(Input::Account { label:"USD source account".into(), opening:"100".parse().unwrap(), opening_ms:1, evidence:"synthetic opening".into() }, 10).unwrap();
    let account = ledger.confirm(&first.token, 11).unwrap().result.account.id;
    let second = ledger.preview(Input::Account { label:"Other USD account".into(), opening:"0".parse().unwrap(), opening_ms:1, evidence:"synthetic other opening".into() }, 12).unwrap();
    let other = ledger.confirm(&second.token, 13).unwrap().result.account.id;
    let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 1970 - 一月 1, 1970\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,1970-01-01,Synthetic deposit,10\n存款和取款,Data,总计,,,10\n现金报告,Header,货币总结,货币,总数,证券,期货,\n现金报告,Data,期末已结算现金,USD,110,110,0,\n现金报告,Data,期末已结算现金,基础货币总结,110,110,0,\n未平仓持仓,Header,DataDiscriminator,资产分类,货币,代码,数量\n未平仓持仓,Data,Summary,股票,USD,ABC,2\n".as_bytes().to_vec();
    let file = ledger.archive_file("activity.csv".into(), raw.clone(), NormalizedFile {
        document:broker_csv::parse(&raw).unwrap(), trade_times:vec![], balance_times:vec![], values:vec![],
        policy:serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v5"}),
    }).unwrap();
    assert_eq!(ledger.file_summary(&file.id).unwrap().activity_source_account.as_deref(), Some("U_SYN"));
    assert_eq!(ledger.activity_cash_mapping("U_SYN", "USD").unwrap(), None);
    let prepared = ledger.preview_activity_cash_import(&file.id, 8, &account, 100, 0, "U_SYN belongs to first account".into(), 120).unwrap();
    ledger.confirm_activity_cash_import(&prepared.token, "".into(), 121).unwrap();
    assert_eq!(ledger.activity_cash_mapping("U_SYN", "USD").unwrap(), Some(account.clone()),
        "the UI must be able to read the existing confirmed owner before asking for comparison");
    let holding = ledger.archive_holdings_from_financial_file(&file.id, 118, 0, 122).unwrap();
    let compare = |local: String| hc::Compare { file_id:holding.id.clone(),
        scopes:vec![hc::Scope { source_account:"U_SYN".into(), account:local, complete:true }],
        mappings:vec![], basis:hc::QuantityBasis::TradeDate, cost_compatible:false,
        evidence:"same archived source account".into() };
    assert!(ledger.compare_holdings(compare(other.clone()), 123).is_err(),
        "confirmed cash owner cannot be compared as another same-currency holding account");
    assert!(ledger.compare_activity_settled_cash(&file.id, 11, &other, 118, 0, "wrong local owner".into(), 123).is_err(),
        "confirmed cash owner cannot be compared as another same-currency cash account");
    ledger.compare_holdings(compare(account.clone()), 124).expect("matching confirmed source owner must remain comparable");
    ledger.compare_activity_settled_cash(&file.id, 11, &account, 118, 0, "same local owner".into(), 124)
        .expect("matching confirmed cash owner must remain comparable");
    let security = ledger.define_security("ABC", "XNAS", "USD", "ABC", "synthetic listing",
        InstrumentKind::Stock, "America/New_York", 1, 125).unwrap();
    let flex_raw = b"Description,TradeID,ClientAccountID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,LevelofDetail\nSynthetic,T-FLEX-CROSS,U_SYN,USD,STK,ABC,NASDAQ,BUY,1,10,-1,USD,0,20260901;120000,20260902,Executions\n".to_vec();
    let flex = ledger.archive_file("same-source-flex.csv".into(), flex_raw.clone(), NormalizedFile {
        document:broker_csv::parse(&flex_raw).unwrap(), trade_times:vec![(110,115)], balance_times:vec![],
        values:vec![NormalizedValues { quantity:"1".into(), fee:"1".into(), tax:"0".into() }],
        policy:serde_json::json!({"fixture":"cross-format identity"}),
    }).unwrap();
    let map = |local: String| vec![Mapping { group:flex.groups[0].id.clone(), account:local,
        listing:security.listing.clone() }];
    assert!(ledger.prepare_file(&flex.id, map(other), 126).is_err(),
        "a confirmed activity cash owner must block a Flex execution from silently binding the same IBKR source to another local account");
    ledger.prepare_file(&flex.id, map(account), 127).expect("matching cross-format owner must remain usable");
}

#[test]
fn archived_activity_deposit_confirmation_is_atomic_idempotent_and_recoverable() {
    use nanfeng_core::broker_csv;
    use nanfeng_storage::{financial_files::NormalizedFile, ledger_workflow::{Input, Ledger}};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let alice = profile("11111111111111111111111111111111");
    let bob = profile("22222222222222222222222222222222");
    let a = cache.save_verified(&alice, "fixture", &session(&alice)).unwrap();
    let b = cache.save_verified(&bob, "fixture", &session(&bob)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &a).unwrap();
    let opening = ledger.preview(Input::Account { label:"Synthetic USD".into(), opening:"100".parse().unwrap(), opening_ms:1, evidence:"synthetic opening".into() }, 10).unwrap();
    let account = ledger.confirm(&opening.token, 11).unwrap().result.account.id;
    let opening2 = ledger.preview(Input::Account { label:"Other USD".into(), opening:"0".parse().unwrap(), opening_ms:1, evidence:"synthetic other".into() }, 12).unwrap();
    let other = ledger.confirm(&opening2.token, 13).unwrap().result.account.id;
    let scope_preview = ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft {
        label:"Synthetic broker cash scope".into(), cash_accounts:vec![account.clone(),other.clone()],
        groups:vec![], reason:"explicit synthetic cash scope".into(),
    }, 14).unwrap();
    let scope = ledger.finish_fund_portfolio_scope(&scope_preview, true, 15).unwrap().unwrap();
    let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 1970 - 一月 1, 1970\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,1970-01-01,Synthetic deposit,10\n存款和取款,Data,总计,,,10\n".as_bytes().to_vec();
    let file = ledger.archive_file("activity.csv".into(), raw.clone(), NormalizedFile {
        document:broker_csv::parse(&raw).unwrap(), trade_times:vec![], balance_times:vec![], values:vec![],
        policy:serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v3"}),
    }).unwrap();
    assert_eq!(file.document.activity_cash_flows.len(), 1);
    let impossible_raw = String::from_utf8(raw.clone()).unwrap()
        .replace("一月 1, 1970 - 一月 1, 1970", "二月 1, 1970 - 二月 29, 1970").into_bytes();
    let impossible = ledger.archive_file("activity-impossible-period.csv".into(), impossible_raw.clone(), NormalizedFile {
        document:broker_csv::parse(&impossible_raw).unwrap(), trade_times:vec![], balance_times:vec![], values:vec![],
        policy:serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v3"}),
    }).unwrap();
    assert!(ledger.preview_activity_cash_import(&impossible.id, 8, &account, 118, 0, "synthetic mapping".into(), 120)
        .unwrap_err().contains("结束日期"), "an impossible Statement Period cannot authorize a cash write");
    assert!(ledger.preview_activity_cash_import(&file.id, 9, &account, 118, 0, "synthetic mapping".into(), 120).is_err(), "summary cannot enter the write path");
    assert!(ledger.preview_activity_cash_import(&file.id, 8, &account, 86_400_118, 0, "synthetic mapping".into(), 86_400_120).is_err(), "local date must match the exact settlement date");
    let prepared = ledger.preview_activity_cash_import(&file.id, 8, &account, 118, 0, "synthetic mapping".into(), 120).unwrap();
    assert!(ledger.cancel_activity_cash_import("wrong-token").is_err(), "a different token cannot cancel the pending source candidate");
    assert_eq!((prepared.file_id.as_str(), prepared.source_line, prepared.account.as_str(), prepared.amount.to_string()), (file.id.as_str(), 8, account.as_str(), "10".into()));
    assert_eq!(ledger.read_at(&account, 119, 120).unwrap().view.cash.to_string(), "100", "preview cannot post cash");
    let confirmed = ledger.confirm_activity_cash_import(&prepared.token, "".into(), 121).unwrap();
    assert!(ledger.cancel_activity_cash_import(&prepared.token).is_err(), "a committed cash event cannot be acknowledged as a cancelled preview");
    assert_eq!(confirmed.file_id, file.id);
    assert_eq!(ledger.read_at(&account, 119, 122).unwrap().view.cash.to_string(), "110");
    assert_eq!(ledger.confirm_activity_cash_import(&prepared.token, "".into(), 123).unwrap().event_id, confirmed.event_id, "lost response retry cannot double-post");
    let returns = ledger.portfolio_return_sources(&nanfeng_storage::portfolio_returns::scoped::Query {
        summary:nanfeng_storage::financial_summary::Query {
            currency:"USD".into(),at_ms:119,known_ms:124,market_offset:0,
            market_max_age:1000,fx_max_age:1000,
            valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,
            fund_scope:Some(nanfeng_storage::financial_summary::FundScopeQuery {id:scope.id.clone(),nav_max_age_ms:1000}),
        },from_ms:100,
    }).unwrap();
    assert_eq!(returns.flows.len(),1);
    assert_eq!(returns.flows[0].id,confirmed.event_id);
    assert_eq!(returns.flows[0].fixed_external,None,"broker cash source does not decide the portfolio boundary");
    assert_eq!(returns.flows[0].proof.as_deref(),Some(format!("activity-cash:{}:{}:8",file.id,file.raw_sha256).as_str()),"return review must point back to the exact archived source row");
    assert!(ledger.preview_activity_cash_import(&file.id, 8, &other, 118, 0, "wrong account".into(), 124).is_err(), "same archived row cannot post into another account");
    let mut overlapping_raw = raw.clone();
    overlapping_raw.extend_from_slice(b"Statement,Data,Comment,Synthetic second export\n");
    let overlap = ledger.archive_file("overlap.csv".into(), overlapping_raw.clone(), NormalizedFile {
        document:broker_csv::parse(&overlapping_raw).unwrap(), trade_times:vec![], balance_times:vec![], values:vec![],
        policy:serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v3"}),
    }).unwrap();
    assert!(ledger.preview_activity_cash_import(&overlap.id, 8, &other, 118, 0, "wrong local mapping".into(), 125).is_err(), "a broker account already mapped to one local cash account cannot silently switch accounts across exports");
    let near = ledger.preview_activity_cash_import(&overlap.id, 8, &account, 118, 0, "same broker account confirmed".into(), 125).unwrap();
    assert_eq!(near.possible_duplicate_events, vec![confirmed.event_id.clone()]);
    assert!(ledger.confirm_activity_cash_import(&near.token, "".into(), 126).is_err(), "similar cross-file cash requires a distinctness explanation");
    assert_eq!(ledger.read_at(&account, 119, 126).unwrap().view.cash.to_string(), "110");
    let distinct = ledger.confirm_activity_cash_import(&near.token, "synthetic independent cash transfer".into(), 127).unwrap();
    assert_eq!(distinct.distinct_reason, "synthetic independent cash transfer");
    assert_eq!(ledger.read_at(&account, 119, 128).unwrap().view.cash.to_string(), "120");
    drop(ledger);
    let mut foreign = Ledger::open_identity(&parent, keys.clone(), &b).unwrap();
    assert!(foreign.activity_cash_import_receipt(&file.id, 8).is_err());
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &a).unwrap();
    assert_eq!(reopened.activity_cash_import_receipt(&file.id, 8).unwrap().unwrap().event_id, confirmed.event_id);
    assert_eq!(reopened.activity_cash_import_receipt(&overlap.id, 8).unwrap().unwrap().event_id, distinct.event_id);
    assert_eq!(reopened.read_at(&account, 119, 129).unwrap().view.cash.to_string(), "120");
    assert!(reopened.preview(Input::ReverseCash {
        account:account.clone(), target:confirmed.event_id.clone(), evidence:"wrong broker mapping".into(),
    }, 130).is_err(), "manual cash correction must not take ownership of a broker import");
    assert!(reopened.preview(Input::ReverseActivityCash {
        account:other.clone(), file_id:file.id.clone(), source_line:8,
        target:confirmed.event_id.clone(), evidence:"wrong account".into(),
    }, 130).is_err());
    assert!(reopened.preview(Input::ReverseActivityCash {
        account:account.clone(), file_id:file.id.clone(), source_line:9,
        target:confirmed.event_id.clone(), evidence:"summary is not the source line".into(),
    }, 130).is_err());
    assert!(reopened.preview(Input::ReverseActivityCash {
        account:account.clone(), file_id:file.id.clone(), source_line:8,
        target:distinct.event_id.clone(), evidence:"wrong source event".into(),
    }, 130).is_err());
    let reversal = reopened.preview(Input::ReverseActivityCash {
        account:account.clone(), file_id:file.id.clone(), source_line:8,
        target:confirmed.event_id.clone(), evidence:"source account assignment was wrong".into(),
    }, 130).unwrap();
    assert_eq!(reopened.read_at(&account, 119, 130).unwrap().view.cash.to_string(), "120", "preview must not alter cash");
    assert_eq!(reversal.result.view.cash.to_string(), "110");
    let corrected = reopened.confirm(&reversal.token, 131).unwrap();
    assert_eq!(corrected.result.view.cash.to_string(), "110");
    let return_query = |known_ms| nanfeng_storage::portfolio_returns::scoped::Query {
        summary:nanfeng_storage::financial_summary::Query {
            currency:"USD".into(),at_ms:119,known_ms,market_offset:0,
            market_max_age:1000,fx_max_age:1000,
            valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,
            fund_scope:Some(nanfeng_storage::financial_summary::FundScopeQuery {id:scope.id.clone(),nav_max_age_ms:1000}),
        },from_ms:100,
    };
    let before_correction = reopened.portfolio_return_sources(&return_query(129)).unwrap();
    assert!(before_correction.flows.iter().any(|flow| flow.id == confirmed.event_id), "the earlier knowledge cutoff retains the original imported flow");
    let after_correction = reopened.portfolio_return_sources(&return_query(133)).unwrap();
    assert_eq!(after_correction.flows.len(), 1, "current return sources exclude the corrected imported flow but retain independent cash");
    assert_eq!(after_correction.flows[0].id, distinct.event_id);
    assert!(reopened.confirm(&reversal.token, 132).unwrap().already_confirmed, "lost reversal response must not double-apply");
    let corrected_receipt = reopened.activity_cash_import_receipt(&file.id, 8).unwrap().unwrap();
    assert!(corrected_receipt.reversed);
    let correction = corrected_receipt.reversal.as_ref().expect("source-owned correction has an auditable event");
    assert_eq!(correction.event_id, reversal.token);
    assert_eq!(correction.reason, "source account assignment was wrong");
    assert_eq!(correction.recorded_ms, 131);
    assert!(!reopened.activity_cash_import_receipt(&overlap.id, 8).unwrap().unwrap().reversed);
    assert!(reopened.preview_activity_cash_import(&file.id, 8, &account, 118, 0, "attempt to repost reversed source".into(), 132).is_err(), "correction must not silently reopen the same archived source line");
    assert!(reopened.preview(Input::ReverseActivityCash {
        account:account.clone(), file_id:file.id.clone(), source_line:8,
        target:confirmed.event_id.clone(), evidence:"second reversal".into(),
    }, 132).is_err(), "one imported cash root can be reversed only once");
    drop(reopened);
    let mut reopened = Ledger::open_identity(&parent, keys, &a).unwrap();
    assert_eq!(reopened.read_at(&account, 119, 133).unwrap().view.cash.to_string(), "110");
    let restored = reopened.activity_cash_import_receipt(&file.id, 8).unwrap().unwrap();
    assert_eq!(restored.reversal.unwrap().event_id, reversal.token, "reopen must reconstruct the correction from the journal");
}

#[test]
fn chinese_activity_statement_archives_only_source_inventory_and_survives_reopen() {
    use nanfeng_core::broker_csv;
    use nanfeng_storage::{financial_files::NormalizedFile, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let raw = "\u{feff}交易,Header,层级,代码,数量\n交易,Order,Order,AAPL,2\n未平仓持仓,Header,层级,代码,数量\n未平仓持仓,Data,Summary,AAPL,2\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,2026-01-02,合成入金,100\n存款和取款,Data,总计,,,100\n".as_bytes().to_vec();
    let document = broker_csv::parse(&raw).unwrap();
    assert_eq!(document.version, broker_csv::ACTIVITY_V5);
    let normalized = NormalizedFile { document, trade_times: vec![], balance_times: vec![], values: vec![],
        policy: serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v3"}) };
    let file = ledger.archive_file("activity.csv".into(), raw, normalized).unwrap();
    assert!(file.groups.is_empty());
    assert_eq!(file.document.activity_sections.len(), 3);
    assert_eq!(file.document.activity_cash_flows.len(), 1);
    assert_eq!(file.document.activity_cash_flow_summary_rows, 1);
    assert!(ledger.prepare_file(&file.id, vec![], 50).unwrap_err().contains("不支持"));
    drop(ledger);
    let grant = cache.save_verified(&person, "reopened fixture", &session(&person)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let saved = reopened.file_summary(&file.id).unwrap();
    assert_eq!(saved.raw_sha256, file.raw_sha256);
    assert_eq!(saved.document.activity_sections.len(), 3);
    assert_eq!(saved.document.activity_cash_flows.len(), 1);
    assert_eq!(saved.document.activity_cash_flows[0].line, 6);
    assert_eq!(saved.document.activity_cash_flow_summary_rows, 1);
    assert!(reopened.file_receipt(&file.id).unwrap().is_none());
}

#[test]
fn flex_file_preview_keeps_parser_and_reuses_exact_archive_after_reopen() {
    use nanfeng_core::{broker_csv, import_batches::{RowChoice, RowDecision}, securities::InstrumentKind};
    use nanfeng_storage::{financial_files::{FileDecision, Mapping, NormalizedFile, NormalizedValues}, ledger_workflow::{Input, Ledger}};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let account_preview = ledger.preview(Input::Account { label: "Flex USD".into(), opening: "1000".parse().unwrap(),
        opening_ms: 1, evidence: "confirmed synthetic opening".into() }, 10).unwrap();
    let account = ledger.confirm(&account_preview.token, 11).unwrap().result.account;
    let security = ledger.define_security("AAPL", "XNAS", "USD", "AAPL", "synthetic listing",
        InstrumentKind::Stock, "America/New_York", 1, 12).unwrap();
    let raw = b"Description,TradeID,ClientAccountID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,LevelofDetail\nSynthetic,T-FLEX-1,U_SYN,USD,STK,AAPL,NASDAQ,BUY,2,100,-1,USD,0,20260901;120000,20260902,Executions\n".to_vec();
    let document = broker_csv::parse(&raw).unwrap();
    assert!(document.issues.is_empty());
    assert_eq!(document.version, broker_csv::FLEX_V3);
    let normalized = NormalizedFile { values: vec![NormalizedValues { quantity: "2".into(), fee: "1".into(), tax: "0".into() }],
        document, trade_times: vec![(20, 30)], balance_times: vec![], policy: serde_json::json!({"fixture":"explicit synthetic time"}) };
    let file = ledger.archive_file("synthetic-flex.csv".into(), raw.clone(), normalized.clone()).unwrap();
    let review = ledger.prepare_file(&file.id, vec![Mapping { group: file.groups[0].id.clone(),
        account: account.id.clone(), listing: security.listing }], 40).unwrap();
    let trade = review.groups[0].preview.rows[0].row.value.as_ref().unwrap();
    assert_eq!(trade.source, broker_csv::VERSION, "stable deduplication source must not change");
    assert_eq!(trade.source_version, file.parser);
    assert!(ledger.read(&account.id, 40).unwrap().trades.is_empty(), "preview is not a write");
    let decisions = vec![FileDecision { batch_id: review.groups[0].batch_id.clone(), decisions: vec![RowDecision {
        candidate_id: review.groups[0].preview.rows[0].row.id.clone(), choice: RowChoice::Import,
        reason: "reviewed synthetic Flex execution".into(),
    }] }];
    ledger.confirm_file_review(&review.id, decisions, 41).unwrap();
    let saved = ledger.read(&account.id, 50).unwrap();
    assert_eq!(saved.trades.len(), 1);
    assert_eq!(saved.trades[0].source_version, file.parser);
    assert_eq!(saved.trade_source_locations[&saved.trades[0].id].file_id, file.id);
    drop(ledger);
    let grant = cache.save_verified(&person, "reopened fixture", &session(&person)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let recovered = reopened.read(&account.id, 50).unwrap();
    assert_eq!(recovered.trades.len(), 1);
    assert_eq!(recovered.trades[0].source_version, file.parser);
    let same = reopened.archive_file("renamed-flex.csv".into(), raw.clone(), normalized.clone()).unwrap();
    assert_eq!(same.id, file.id, "the same source bytes and interpretation must reuse the confirmed archive");
    assert_eq!(reopened.file_receipt(&same.id).unwrap().unwrap().file_id, file.id);
    let other_raw = String::from_utf8(raw.clone()).unwrap()
        .replace("U_SYN", "U_OTHER")
        .replace("T-FLEX-1", "T-FLEX-2")
        .into_bytes();
    let mut other_normalized = normalized.clone();
    other_normalized.document = broker_csv::parse(&other_raw).unwrap();
    let other = reopened.archive_file("another-broker-account.csv".into(), other_raw, other_normalized).unwrap();
    let conflict = reopened.prepare_file(&other.id, vec![Mapping {
        group: other.groups[0].id.clone(), account: account.id.clone(),
        listing: recovered.trades[0].listing.clone(),
    }], 51).unwrap_err();
    assert!(conflict.contains("来源账户"), "a second IBKR account must not silently merge into the confirmed local account: {conflict}");
    let same_origin_raw = String::from_utf8(raw.clone()).unwrap().replace("T-FLEX-1", "T-FLEX-3").into_bytes();
    let mut same_origin_normalized = normalized.clone();
    same_origin_normalized.document = broker_csv::parse(&same_origin_raw).unwrap();
    let same_origin = reopened.archive_file("same-broker-account.csv".into(), same_origin_raw, same_origin_normalized).unwrap();
    reopened.prepare_file(&same_origin.id, vec![Mapping { group: same_origin.groups[0].id.clone(),
        account: account.id.clone(), listing: recovered.trades[0].listing.clone() }], 52).unwrap();
    let second_preview = reopened.preview(Input::Account { label: "Other Flex USD".into(), opening: "1000".parse().unwrap(),
        opening_ms: 1, evidence: "second explicit synthetic opening".into() }, 53).unwrap();
    let second_account = reopened.confirm(&second_preview.token, 54).unwrap().result.account;
    let activity_raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 1970 - 一月 1, 1970\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,1970-01-01,Synthetic deposit,10\n存款和取款,Data,总计,,,10\n现金报告,Header,货币总结,货币,总数,证券,期货,\n现金报告,Data,期末已结算现金,USD,1010,1010,0,\n未平仓持仓,Header,DataDiscriminator,资产分类,货币,代码,数量\n未平仓持仓,Data,Summary,股票,USD,ABC,2\n".as_bytes().to_vec();
    let activity = reopened.archive_file("same-source-activity.csv".into(), activity_raw.clone(), NormalizedFile {
        document:broker_csv::parse(&activity_raw).unwrap(), trade_times:vec![], balance_times:vec![], values:vec![],
        policy:serde_json::json!({"fixture":"cross-format identity"}),
    }).unwrap();
    assert_eq!(reopened.activity_cash_mapping("U_SYN", "USD").unwrap(), Some(account.id.clone()),
        "confirmed Flex execution must be visible to the activity cash owner lookup");
    assert!(reopened.preview_activity_cash_import(&activity.id, 8, &second_account.id, 100, 0,
        "wrong cross-format owner".into(), 130).is_err(),
        "a Flex-confirmed broker account cannot import activity cash into another same-currency local account");
    reopened.preview_activity_cash_import(&activity.id, 8, &account.id, 100, 0,
        "same cross-format owner".into(), 130).expect("matching Flex account remains usable for activity cash");
    let other_activity_raw = String::from_utf8(activity_raw).unwrap().replace("U_SYN", "U_OTHER").into_bytes();
    let other_activity = reopened.archive_file("other-source-activity.csv".into(), other_activity_raw.clone(), NormalizedFile {
        document:broker_csv::parse(&other_activity_raw).unwrap(), trade_times:vec![], balance_times:vec![], values:vec![],
        policy:serde_json::json!({"fixture":"other cross-format identity"}),
    }).unwrap();
    assert!(reopened.preview_activity_cash_import(&other_activity.id, 8, &account.id, 100, 0,
        "wrong reverse owner".into(), 131).is_err(),
        "a local account with confirmed Flex source cannot absorb cash from another IBKR source");
    reopened.preview_activity_cash_import(&other_activity.id, 8, &second_account.id, 100, 0,
        "distinct local account".into(), 131).expect("a separate source remains usable in its own local account");
    let other_target = reopened.prepare_file(&same_origin.id, vec![Mapping { group: same_origin.groups[0].id.clone(),
        account: second_account.id.clone(), listing: recovered.trades[0].listing.clone() }], 55).unwrap_err();
    assert!(other_target.contains("来源账户"), "one IBKR account must not split across local accounts: {other_target}");
    reopened.prepare_file(&other.id, vec![Mapping { group: other.groups[0].id.clone(),
        account: second_account.id, listing: recovered.trades[0].listing.clone() }], 56).unwrap();
    let mut revised = normalized;
    revised.policy = serde_json::json!({"fixture":"different confirmed time policy"});
    let distinct = reopened.archive_file("reinterpreted-flex.csv".into(), raw, revised).unwrap();
    assert_ne!(distinct.id, file.id, "a different time/fee interpretation must retain a separate archive");
}

#[test]
fn flex_correction_source_is_archived_but_cannot_be_confirmed_as_a_trade() {
    use nanfeng_core::broker_csv;
    use nanfeng_storage::{financial_files::NormalizedFile, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let raw = b"ClientAccountID,TradeID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,Description,LevelofDetail,OrigTradeID\nU_SYN,T2,USD,STK,AAPL,NASDAQ,BUY,1,100,-1,USD,0,20260901;120000,20260902,corrected,Executions,T1\n".to_vec();
    let document = broker_csv::parse(&raw).unwrap();
    assert_eq!(document.version, broker_csv::FLEX_V3);
    assert!(document.rows.is_empty());
    let normalized = NormalizedFile { document, trade_times: vec![], balance_times: vec![], values: vec![], policy: serde_json::json!({"fixture":"explicit synthetic time"}) };
    let archived = ledger.archive_file("correction.csv".into(), raw.clone(), normalized).unwrap();
    assert!(archived.document.issues.iter().any(|issue| issue.contains("撤销/更正")));
    assert!(ledger.prepare_file(&archived.id, vec![], 40).is_err());
    drop(ledger);
    let grant = cache.save_verified(&person, "reopened fixture", &session(&person)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let restored = reopened.file_summary(&archived.id).unwrap();
    assert_eq!(restored.raw_sha256, archived.raw_sha256);
    assert!(restored.document.issues.iter().any(|issue| issue.contains("撤销/更正")));
}

#[test]
fn flex_without_execution_detail_stays_in_the_encrypted_source_but_cannot_write_a_trade() {
    use nanfeng_core::broker_csv;
    use nanfeng_storage::{financial_files::NormalizedFile, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let raw = b"ClientAccountID,TradeID,CurrencyPrimary,AssetClass,Symbol,ListingExchange,Buy/Sell,Quantity,Price,Commission,CommissionCurrency,Tax,Date/Time,SettleDate,Description\nU_SYN,T1,USD,STK,AAPL,NASDAQ,BUY,1,100,-1,USD,0,20260901;120000,20260902,unlabelled\n".to_vec();
    let document = broker_csv::parse(&raw).unwrap();
    assert_eq!(document.version, broker_csv::FLEX_V3);
    assert!(document.rows.is_empty());
    let archived = ledger.archive_file("unlabelled-flex.csv".into(), raw.clone(), NormalizedFile {
        document, trade_times: vec![], balance_times: vec![], values: vec![],
        policy: serde_json::json!({"fixture":"explicit synthetic time"}),
    }).unwrap();
    assert!(archived.document.issues.iter().any(|issue| issue.contains("LevelofDetail")));
    assert!(ledger.prepare_file(&archived.id, vec![], 40).is_err());
    drop(ledger);
    let grant = cache.save_verified(&person, "reopened fixture", &session(&person)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let restored = reopened.file_summary(&archived.id).unwrap();
    assert_eq!(restored.raw_sha256, archived.raw_sha256);
    assert!(restored.document.issues.iter().any(|issue| issue.contains("LevelofDetail")));
}

#[test]
fn files_preview_cancel_atomic_confirmation_and_encrypted_restore() {
    use nanfeng_core::{
        broker_csv,
        import_batches::{RowChoice, RowDecision},
        securities::InstrumentKind,
    };
    use nanfeng_storage::{
        financial_files::{FileDecision, Mapping, NormalizedFile, NormalizedValues},
        ledger_workflow::{Input, Ledger},
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let a = profile("11111111111111111111111111111111");
    let grant = cache
        .save_verified(&a, "synthetic-token", &session(&a))
        .unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let mut accounts = std::collections::BTreeMap::new();
    let mut listings = std::collections::BTreeMap::new();
    for (symbol, venue, currency, opening) in [
        ("AAPL", "NASDAQ", "USD", "1000"),
        ("0700", "HKEX", "HKD", "10000"),
    ] {
        let preview = ledger
            .preview_mapped(
                Input::Account {
                    label: currency.into(),
                    opening: opening.parse().unwrap(),
                    opening_ms: 10,
                    evidence: "explicit synthetic opening".into(),
                },
                100,
                Some(currency.into()),
                None,
            )
            .unwrap();
        accounts.insert(
            currency.to_string(),
            ledger
                .confirm(&preview.token, 101)
                .unwrap()
                .result
                .account
                .id,
        );
        let security = ledger
            .define_security(
                symbol,
                if venue == "NASDAQ" { "XNAS" } else { "XHKG" },
                currency,
                symbol,
                "synthetic file mapping",
                InstrumentKind::Stock,
                "Asia/Shanghai",
                10,
                102,
            )
            .unwrap();
        listings.insert(symbol.to_string(), security.listing);
    }
    let raw=b"Trades,Header,Reference,Symbol,Exchange,Currency,Side,Quantity,Price,Fee,Tax,TradeUTC,SettlementUTC,Description\nTrades,Data,T1,AAPL,NASDAQ,USD,buy,2,100,1,0,synthetic,synthetic,Apple\nTrades,Data,T2,0700,HKEX,HKD,buy,10,300,5,0,synthetic,synthetic,Tencent\nCashReport,Header,Currency,AsOfUTC,ClosingCash\nCashReport,Data,USD,synthetic,799\n".to_vec();
    let document = broker_csv::parse(&raw).unwrap();
    assert!(document.issues.is_empty());
    let normalized = NormalizedFile {
        values: document
            .rows
            .iter()
            .map(|r| NormalizedValues {
                quantity: r.quantity.clone(),
                fee: r.fee.clone(),
                tax: r.tax.clone(),
            })
            .collect(),
        document,
        trade_times: vec![(20, 30), (20, 30)],
        balance_times: vec![118],
        policy: serde_json::json!({"fixture":"synthetic timestamps"}),
    };
    let file = ledger
        .archive_file("synthetic.csv".into(), raw, normalized)
        .unwrap();
    let mappings: Vec<_> = file
        .groups
        .iter()
        .map(|g| Mapping {
            group: g.id.clone(),
            account: accounts[&g.currency].clone(),
            listing: listings[&g.symbol].clone(),
        })
        .collect();
    let review = ledger
        .prepare_file(&file.id, mappings.clone(), 110)
        .unwrap();
    for account in accounts.values() {
        assert!(ledger.read(account, 111).unwrap().trades.is_empty());
    }
    ledger.cancel_file_review(&review.id).unwrap();
    assert!(ledger.confirm_file_review(&review.id, vec![], 112).is_err());
    let review = ledger.prepare_file(&file.id, mappings.clone(), 113).unwrap();
    let decisions: Vec<_> = review
        .groups
        .iter()
        .map(|g| FileDecision {
            batch_id: g.batch_id.clone(),
            decisions: g
                .preview
                .rows
                .iter()
                .map(|r| RowDecision {
                    candidate_id: r.row.id.clone(),
                    choice: RowChoice::Import,
                    reason: "reviewed synthetic source".into(),
                })
                .collect(),
        })
        .collect();
    assert!(
        ledger
            .confirm_file_review(&review.id, decisions[..1].to_vec(), 114)
            .is_err()
    );
    for account in accounts.values() {
        assert!(ledger.read(account, 115).unwrap().trades.is_empty());
    }
    let receipt = ledger
        .confirm_file_review(&review.id, decisions.clone(), 116)
        .unwrap();
    assert_eq!(receipt.commits.len(), 2);
    ledger
        .confirm_file_review(&review.id, decisions, 117)
        .unwrap();
    let repeated_preview = ledger.prepare_file(&file.id, mappings, 118).unwrap_err();
    assert!(repeated_preview.contains("文件已确认"), "{repeated_preview}");
    assert_eq!(ledger.file_receipt(&file.id).unwrap().unwrap().review_id, review.id);
    for account in accounts.values() {
        let s = ledger.read(account, 118).unwrap();
        assert_eq!(s.trades.len(), 1);
        assert_eq!(s.trade_sources.len(), 1);
        let location = &s.trade_source_locations[&s.trades[0].id];
        assert_eq!(location.file_id, file.id);
        assert!(location.source_line > 0);
        assert!(file.document.rows.iter().any(|row| row.line == location.source_line as usize));
        assert!(
            s.reversible_trade_ids.is_empty(),
            "imported trades must not be offered for manual reversal"
        );
    }
    let cash = ledger
        .reconcile_file(&file.id, &accounts["USD"], None, None, String::new(), 118)
        .unwrap();
    assert_eq!(cash.cutoff_ms, 118);
    assert_eq!(cash.raw_sha256, file.raw_sha256);
    assert!(cash.source.contains("来源行 5"));
    assert_eq!(
        serde_json::to_value(&cash.status).unwrap(),
        serde_json::json!({"status":"matched","derived":"799"})
    );
    let missing_currency = ledger
        .reconcile_file(&file.id, &accounts["HKD"], None, None, String::new(), 118)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&missing_currency.status).unwrap(),
        serde_json::json!({"status":"unknown","reason":"source_closing_cash_missing_or_ambiguous"}),
        "a USD CashReport must not be reused for the HKD account"
    );
    let recent_checks = ledger.recent_cash_reports_for_file(&file.id).unwrap();
    assert_eq!(recent_checks.len(), 2);
    assert_eq!(recent_checks[0].account, accounts["HKD"]);
    assert_eq!(recent_checks[1].account, accounts["USD"]);
    assert!(ledger.recent_cash_reports_for_file("another-file").is_err());
    use nanfeng_storage::{financial_recovery as recovery, holding_checks as hc};
    let holding_raw=b"ClientAccountID,CurrencyPrimary,AssetClass,Symbol,Conid,ReportDate,Quantity,CostBasisMoney,LevelOfDetail\nU_SYN,USD,STK,AAPL,123,19700101,2,201,SUMMARY\nU_SYN,HKD,STK,0700,456,19700101,10,3005,SUMMARY\n".to_vec();
    assert!(
        ledger
            .archive_holdings(
                "bad date.csv".into(),
                holding_raw.clone(),
                86_400_000,
                0,
                86_400_001
            )
            .is_err()
    );
    let hs = ledger
        .archive_holdings("holdings.csv".into(), holding_raw.clone(), 118, 0, 119)
        .unwrap();
    let cmd = hc::Compare {
        file_id: hs.id.clone(),
        scopes: accounts
            .iter()
            .map(|(_, id)| hc::Scope {
                source_account: "U_SYN".into(),
                account: id.clone(),
                complete: true,
            })
            .collect(),
        mappings: hs
            .document
            .rows
            .iter()
            .map(|r| hc::Mapping {
                line: r.line,
                listing: Some(listings[&r.symbol].clone()),
            })
            .collect(),
        basis: hc::QuantityBasis::TradeDate,
        cost_compatible: true,
        evidence: "synthetic complete scope and comparable moving average including fees".into(),
    };
    let report = ledger.compare_holdings(cmd.clone(), 120).unwrap();
    assert_eq!(report.status, "matched");
    assert!(
        report
            .rows
            .iter()
            .all(|r| r.quantity.status == "matched" && r.cost.status == "matched")
    );
    let mut incomplete = cmd.clone();
    incomplete.scopes[0].complete = false;
    assert_eq!(
        ledger.compare_holdings(incomplete, 121).unwrap().status,
        "unknown"
    );
    let mut unmapped = cmd.clone();
    unmapped.mappings[0].listing = None;
    let r = ledger.compare_holdings(unmapped, 122).unwrap();
    assert_eq!(r.status, "unknown");
    assert!(
        r.rows
            .iter()
            .filter(|r| r.presence == "local_only")
            .all(|r| r.quantity.status == "unknown")
    );
    let missing_raw = holding_raw
        .split(|b| *b == b'\n')
        .take(2)
        .map(|r| String::from_utf8(r.to_vec()).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let missing = ledger
        .archive_holdings("partial.csv".into(), missing_raw.into_bytes(), 118, 0, 123)
        .unwrap();
    let mut partial = cmd.clone();
    partial.file_id = missing.id;
    partial.mappings = vec![hc::Mapping {
        line: 2,
        listing: Some(listings["AAPL"].clone()),
    }];
    partial.cost_compatible = false;
    assert_eq!(
        ledger
            .compare_holdings(partial.clone(), 124)
            .unwrap()
            .status,
        "difference"
    );
    for scope in &mut partial.scopes {
        scope.complete = false;
    }
    let r = ledger.compare_holdings(partial, 125).unwrap();
    assert!(
        r.rows
            .iter()
            .filter(|r| r.presence == "local_only")
            .all(|r| r.quantity.status == "unknown")
    );
    for account in accounts.values() {
        assert_eq!(ledger.read(account, 126).unwrap().trades.len(), 1);
    }
    let backups = root.path().join("backups");
    std::fs::create_dir(&backups).unwrap();
    assert!(ledger.backup_materials(&backups).unwrap().is_empty());
    let backup = ledger.backup_finance(&backups).unwrap();
    assert_eq!(std::fs::read_dir(&backups).unwrap().count(), 1);
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let handles = ledger.backup_materials(&backups).unwrap();
    assert_eq!(handles.len(), 1);
    assert_eq!(handles[0].id, backup.id);
    assert_eq!(handles[0].package_path, backup.package_path);
    assert!(!serde_json::to_string(&handles).unwrap().contains(&code), "directory must never include recovery material");
    let restored = ledger
        .restore_finance(&backups, &backup.id, &code, keys.clone(), 130)
        .unwrap();
    assert_eq!(restored.snapshots.len(), 2);
    assert!(restored.snapshots.iter().all(|s| s.trades.len() == 1));
    for s in restored.snapshots {
        assert_eq!(
            serde_json::to_value(&s.view).unwrap(),
            serde_json::to_value(ledger.read(&s.account.id, 130).unwrap().view).unwrap()
        );
    }

    let raw = std::fs::read(&backup.package_path).unwrap();
    let recovered = root.path().join("recovered");
    let foreign = profile("22222222222222222222222222222222");
    let wrong_grant = cache
        .save_verified(&foreign, "foreign-test", &session(&foreign))
        .unwrap();
    assert!(recovery::prepare(&recovered, &wrong_grant, &raw, &code, 140).is_err());
    assert!(recovery::prepare(&recovered, &grant, &raw, "invalid", 140).is_err());
    let mut corrupt = raw.clone();
    *corrupt.last_mut().unwrap() ^= 1;
    assert!(recovery::prepare(&recovered, &grant, &corrupt, &code, 140).is_err());
    let (pending, preview) = recovery::prepare(&recovered, &grant, &raw, &code, 140).unwrap();
    assert_eq!(preview.holding_checks, 5);
    assert!(!std::path::Path::new(&preview.target).exists());
    std::fs::create_dir(&preview.target).unwrap();
    assert!(
        pending
            .confirm(&preview.token, &grant, Arc::new(TestKeys::default()), 140)
            .is_err()
    );
    // Original vault and its key repository are unavailable; only independent backup material remains.
    drop(ledger);
    std::fs::rename(&parent, root.path().join("original-preserved-unavailable")).unwrap();
    assert!(!parent.exists());
    let recovery_keys = Arc::new(TestKeys::default());
    let (pending, preview) = recovery::prepare(&recovered, &grant, &raw, &code, 141).unwrap();
    let (mut restored, workspace) = pending
        .confirm(&preview.token, &grant, recovery_keys.clone(), 142)
        .unwrap();
    assert_eq!(restored.holding_reports().unwrap().len(), 5);
    assert!(restored.backup_materials(&backups).is_err(), "read-only recovery cannot expose writable-vault material handles");
    // Recovery must enforce read-only at the financial owner, beyond Native's allowlist.
    let sources_before = serde_json::to_value(restored.sources_page(0).unwrap()).unwrap();
    let holdings_before = serde_json::to_value(restored.holding_reports().unwrap()).unwrap();
    let reject = |r: Result<(), String>| assert!(r.unwrap_err().contains("恢复工作区只读"));
    reject(
        restored
            .preview_mapped(
                Input::Account {
                    label: "blocked".into(),
                    opening: "1".parse().unwrap(),
                    opening_ms: 10,
                    evidence: "synthetic".into(),
                },
                143,
                Some("USD".into()),
                None,
            )
            .map(|_| ()),
    );
    reject(
        restored
            .define_security(
                "BLOCK",
                "XNAS",
                "USD",
                "blocked",
                "synthetic",
                InstrumentKind::Stock,
                "America/New_York",
                10,
                143,
            )
            .map(|_| ()),
    );
    reject(restored.confirm("unused", 143).map(|_| ()));
    reject(restored.cancel("unused"));
    reject(
        restored
            .archive_file(
                "blocked.csv".into(),
                vec![],
                NormalizedFile {
                    document: file.document.clone(),
                    trade_times: vec![],
                    balance_times: vec![],
                    values: vec![],
                    policy: serde_json::json!({}),
                },
            )
            .map(|_| ()),
    );
    reject(restored.prepare_file(&file.id, vec![], 143).map(|_| ()));
    reject(
        restored
            .confirm_file_review(&review.id, vec![], 143)
            .map(|_| ()),
    );
    reject(restored.cancel_file_review(&review.id));
    reject(
        restored
            .archive_holdings("blocked.csv".into(), holding_raw.clone(), 118, 0, 143)
            .map(|_| ()),
    );
    reject(restored.compare_holdings(cmd.clone(), 143).map(|_| ()));
    let forbidden_backup = root.path().join("must-not-create-backup");
    reject(restored.backup_finance(&forbidden_backup).map(|_| ()));
    assert!(!forbidden_backup.exists());
    reject(
        restored
            .restore_finance(&backups, &backup.id, &code, recovery_keys.clone(), 143)
            .map(|_| ()),
    );
    assert_eq!(
        serde_json::to_value(restored.sources_page(0).unwrap()).unwrap(),
        sources_before
    );
    assert_eq!(
        serde_json::to_value(restored.holding_reports().unwrap()).unwrap(),
        holdings_before
    );
    let checks_before = restored.cash_reports().unwrap().len();
    assert_eq!(checks_before, 2);
    assert_eq!(
        serde_json::to_value(&restored.cash_reports().unwrap()[0]).unwrap(),
        serde_json::to_value(&cash).unwrap(),
        "restored report must preserve the exact source-backed comparison"
    );
    assert!(
        restored
            .reconcile_file(
                &file.id,
                &accounts["USD"],
                Some("799".into()),
                Some(118),
                "synthetic recovery must not append".into(),
                143
            )
            .is_err(),
        "recovered Ledger accepted a financial write"
    );
    assert_eq!(restored.cash_reports().unwrap().len(), checks_before);

    for account in accounts.values() {
        assert_eq!(restored.read(account, 143).unwrap().trades.len(), 1);
    }
    drop(restored);
    assert!(
        recovery::list(&recovered)
            .unwrap()
            .iter()
            .any(|w| w.id == workspace.id)
    );
    let mut reopened =
        recovery::open(&recovered, &workspace.id, &grant, recovery_keys, 144).unwrap();
    assert_eq!(reopened.holding_reports().unwrap().len(), 5);
    assert!(
        reopened
            .prepare_file(&file.id, vec![], 144)
            .unwrap_err()
            .contains("恢复工作区只读")
    );

    for account in accounts.values() {
        assert_eq!(reopened.read(account, 144).unwrap().trades.len(), 1);
    }
}

#[test]
fn active_switch_cancel_restart_and_diverged_rollback_preserve_both_branches() {
    use nanfeng_storage::{
        active_finance::{ActiveControl, MainRef},
        financial_recovery,
        ledger_workflow::{Input, Ledger},
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let p = profile("11111111111111111111111111111111");
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut main = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let add = |ledger: &mut Ledger<TestKeys>, label: &str, now| {
        let preview = ledger
            .preview(
                Input::Account {
                    label: label.into(),
                    opening: "100".parse().unwrap(),
                    opening_ms: now - 1,
                    evidence: "synthetic".into(),
                },
                now,
            )
            .unwrap();
        ledger.confirm(&preview.token, now + 1).unwrap();
    };
    add(&mut main, "original", 100);
    let backup = main.backup_finance(&root.path().join("backups")).unwrap();
    let code = main.reveal_recovery(&backup.id).unwrap();
    let recovered = parent.join("recovered").join(p.key());
    let (pending, view) = financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        200,
    )
    .unwrap();
    let (candidate, workspace) = pending
        .confirm(&view.token, &grant, keys.clone(), 201)
        .unwrap();
    drop(candidate);
    drop(main);
    let mut control = ActiveControl::open(&parent, keys.clone(), &grant).unwrap();
    let foreign = profile("22222222222222222222222222222222");
    let foreign_grant = cache
        .save_verified(&foreign, "foreign synthetic", &session(&foreign))
        .unwrap();
    assert!(
        control
            .preview(
                &foreign_grant,
                Some(workspace.id.clone()),
                None,
                "wrong identity".into(),
                205
            )
            .is_err()
    );
    let expired = control
        .preview(
            &grant,
            Some(workspace.id.clone()),
            None,
            "expired".into(),
            205,
        )
        .unwrap();
    assert!(control.confirm(&grant, &expired.token, 300206).is_err());
    assert_eq!(control.status().unwrap().revision, 0);
    let cancelled = control
        .preview(
            &grant,
            Some(workspace.id.clone()),
            None,
            "cancel fixture".into(),
            210,
        )
        .unwrap();
    control.invalidate();
    assert!(control.confirm(&grant, &cancelled.token, 211).is_err());
    assert_eq!(control.status().unwrap().revision, 0);
    assert!(!std::path::Path::new(&cancelled.target).exists());
    for stage in [
        "validated-current",
        "copied-candidate",
        "validated-target",
        "before-publish",
    ] {
        let interrupted = control
            .preview(
                &grant,
                Some(workspace.id.clone()),
                None,
                "interruption fixture".into(),
                212,
            )
            .unwrap();
        assert!(
            control
                .confirm_at(&grant, &interrupted.token, 213, |point| {
                    if point == stage {
                        Err("synthetic interruption".into())
                    } else {
                        Ok(())
                    }
                })
                .is_err()
        );
        drop(control);
        control = ActiveControl::open(&parent, keys.clone(), &grant).unwrap();
        assert_eq!(control.active(), MainRef::Legacy);
        assert_eq!(control.status().unwrap().revision, 0);
    }
    let view = control
        .preview(
            &grant,
            Some(workspace.id.clone()),
            None,
            "switch fixture".into(),
            220,
        )
        .unwrap();
    assert!(
        control
            .confirm_at(&grant, &view.token, 221, |point| {
                if point == "after-publish" {
                    Err("synthetic response loss".into())
                } else {
                    Ok(())
                }
            })
            .is_err()
    );
    let event = control.confirm(&grant, &view.token, 222).unwrap();
    assert!(matches!(event.to, MainRef::Generation { .. }));
    drop(control);
    let mut control = ActiveControl::open(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(control.active(), event.to);
    let clean = control
        .preview(
            &grant,
            None,
            Some(event.id.clone()),
            "check unchanged".into(),
            230,
        )
        .unwrap();
    assert!(!clean.branch_changed);
    control.invalidate();
    let mut main = control.open_main(&grant, false, 240).unwrap();
    add(&mut main, "new branch only", 240);
    drop(main);
    let rollback = control
        .preview(
            &grant,
            None,
            Some(event.id.clone()),
            "retain new branch, return old".into(),
            250,
        )
        .unwrap();
    assert!(rollback.branch_changed);
    assert_eq!(rollback.before.accounts.len(), 2);
    assert_eq!(rollback.after.accounts.len(), 1);
    let mut changed = control.open_main(&grant, false, 251).unwrap();
    add(&mut changed, "changed after preview", 251);
    drop(changed);
    assert!(control.confirm(&grant, &rollback.token, 253).is_err());
    let rollback = control
        .preview(
            &grant,
            None,
            Some(event.id.clone()),
            "re-reviewed changed branch".into(),
            254,
        )
        .unwrap();
    assert!(rollback.branch_changed);
    control.confirm(&grant, &rollback.token, 255).unwrap();
    drop(control);
    let mut control = ActiveControl::open(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(control.active(), MainRef::Legacy);
    assert_eq!(
        control
            .open_main(&grant, false, 260)
            .unwrap()
            .accounts()
            .unwrap()
            .len(),
        1
    );
    let MainRef::Generation { id } = event.to else {
        panic!("generation expected")
    };
    let mut preserved = financial_recovery::open(
        &parent.join("main-generations").join(p.key()),
        &id,
        &grant,
        keys.clone(),
        260,
    )
    .unwrap();
    assert_eq!(preserved.accounts().unwrap().len(), 3);
    let mut candidate =
        financial_recovery::open(&recovered, &workspace.id, &grant, keys.clone(), 260).unwrap();
    assert_eq!(candidate.accounts().unwrap().len(), 1);
    drop(candidate);
    drop(preserved);
    drop(control);
    assert!(ActiveControl::open(&parent, Arc::new(TestKeys::default()), &grant).is_err());
    let control_root = parent.join("active-control").join(p.key());
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&control_root, keys.clone()).unwrap();
    vault
        .database()
        .write(|tx| {
            tx.execute("DROP TRIGGER active_events_update", [])?;
            tx.execute(
                "UPDATE active_events SET record_sha256='corrupt' WHERE seq=1",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    drop(vault);
    assert!(ActiveControl::open(&parent, keys.clone(), &grant).is_err());
    std::fs::rename(&control_root, root.path().join("preserved-corrupt-control")).unwrap();
    assert!(ActiveControl::open(&parent, keys, &grant).is_err());
    assert!(!control_root.exists());
}

#[test]
fn terminal_market_evidence_estimates_without_posting_and_survives_recovery() {
    use nanfeng_core::{
        market_intake::{Coverage, DataKind, Permission, Quality, SourceContract},
        securities::InstrumentKind,
        trade_executions::TradeSide,
    };
    use nanfeng_storage::{
        financial_recovery,
        ledger_workflow::{Input, Ledger},
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let p = profile("11111111111111111111111111111111");
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let pv = ledger
        .preview_mapped(
            Input::Account {
                label: "USD terminal".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 10,
                evidence: "synthetic".into(),
            },
            100,
            Some("USD".into()),
            None,
        )
        .unwrap();
    let account = ledger.confirm(&pv.token, 101).unwrap().result.account.id;
    let security = ledger
        .define_security(
            "SYNTH",
            "XNAS",
            "USD",
            "Synthetic",
            "fixture",
            InstrumentKind::Stock,
            "UTC",
            1,
            102,
        )
        .unwrap();
    let pv = ledger
        .preview_mapped(
            Input::Trade {
                account: account.clone(),
                side: TradeSide::Buy,
                quantity: "2".parse().unwrap(),
                price: "100".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "0".parse().unwrap(),
                trade_ms: 110,
                settlement_ms: 110,
                evidence: "synthetic".into(),
            },
            120,
            None,
            Some(security.listing.clone()),
        )
        .unwrap();
    ledger.confirm(&pv.token, 121).unwrap();
    let before = serde_json::to_value(ledger.read(&account, 200).unwrap()).unwrap();
    let sq = nanfeng_storage::financial_summary::Query {
        currency: "USD".into(),
        at_ms: 200,
        known_ms: 200,
        market_offset: 0,
        market_max_age: 1000,
        fx_max_age: 1000,
        valuation_policy: Default::default(),
        fund_scope: None,
    };
    let missing = ledger.reporting_summary(&sq).unwrap();
    assert_eq!(missing.rows[0].cash.unwrap().to_string(), "799");
    assert!(missing.rows[0].holdings.is_none());
    assert!(missing.total.is_none());
    assert_eq!(missing.status, "partial_unknown");

    assert!(
        ledger.terminal(&account, 0, 1000, 200).unwrap().positions[0]
            .estimated_value
            .is_none()
    );
    let source = SourceContract {
        name: "local synthetic protocol".into(),
        version: "1".into(),
        kind: DataKind::Quote,
        permission: Permission::LocalUseDeclared,
        allows_cache: true,
        allows_display: true,
        coverage: Coverage::Partial,
        from_ms: 1,
        to_ms: 10000,
        delay_ms: Some(0),
    };
    let raw=br#"{"kind":"quote","effective_ms":150,"price":"120","status":"derived_estimate","interval":"tick"}"#.to_vec();
    let record = ledger
        .archive_market_file(
            &security.listing,
            0,
            "1970-01-01".into(),
            source.clone(),
            raw,
            160,
        )
        .unwrap();
    assert!(record.issues.is_empty());
    let no_calendar = ledger.terminal(&account, 0, 1000, 200).unwrap();
    assert_eq!(
        no_calendar.positions[0].market.as_ref().unwrap().quality,
        Quality::Unknown
    );
    let mut session_source = source.clone();
    session_source.kind = DataKind::Session;
    session_source.coverage = Coverage::Complete;
    ledger
        .archive_market_file(
            &security.listing,
            0,
            "1970-01-01".into(),
            session_source,
            br#"{"kind":"session","effective_ms":150,"status":"trading"}"#.to_vec(),
            170,
        )
        .unwrap();
    let terminal = ledger.terminal(&account, 0, 1000, 200).unwrap();
    assert_eq!(
        ledger
            .reporting_summary(&sq)
            .unwrap()
            .total
            .unwrap()
            .to_string(),
        "1039"
    );
    let mut unrelated_report_offset = sq.clone();
    unrelated_report_offset.market_offset = 480;
    assert_eq!(ledger.reporting_summary(&unrelated_report_offset).unwrap().total.unwrap().to_string(), "1039",
        "a report-level offset must not override the security listing's own market timezone");
    assert_eq!(ledger.terminal(&account, 480, 1000, 200).unwrap().positions[0].estimated_value.unwrap().to_string(), "240",
        "a terminal-level offset must not invalidate a differently zoned listing");
    let mut stale = sq.clone();
    stale.market_max_age = 10;
    assert!(ledger.reporting_summary(&stale).unwrap().total.is_none());

    assert_eq!(
        terminal.positions[0].market.as_ref().unwrap().quality,
        Quality::Estimate
    );
    assert_eq!(
        terminal.positions[0].estimated_value.unwrap().to_string(),
        "240"
    );
    assert_eq!(
        terminal.positions[0].market.as_ref().unwrap().coverage,
        Coverage::Partial
    );
    assert!(terminal.official_account_value.is_none());
    assert_eq!(
        before,
        serde_json::to_value(ledger.read(&account, 200).unwrap()).unwrap()
    );
    assert!(
        ledger.terminal(&account, 0, 10, 200).unwrap().positions[0]
            .estimated_value
            .is_none()
    );
    let backup = ledger.backup_finance(&root.path().join("backups")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        200,
    )
    .unwrap();
    let (mut copy, _workspace) = pending
        .confirm(&pv.token, &grant, keys.clone(), 201)
        .unwrap();
    assert!(
        copy.terminal(&account, 0, 1000, 200).unwrap().positions[0]
            .market
            .as_ref()
            .unwrap()
            .records
            .iter()
            .any(|r| r.raw_sha256 == record.raw_sha256)
    );
    drop(copy);
    drop(ledger);
    // Recovery was verified above; new market reviews belong to the original writable main.
    let mut copy = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let failed = copy
        .archive_market_file(
            &security.listing,
            0,
            "1970-01-01".into(),
            source,
            b"invalid file".to_vec(),
            220,
        )
        .unwrap();
    assert!(!failed.issues.is_empty());
    let terminal = copy.terminal(&account, 0, 1000, 230).unwrap();
    assert!(terminal.positions[0].estimated_value.is_none());
    assert!(terminal.positions[0].market.as_ref().unwrap().blocked);
    let mut blocked_query = sq.clone();
    blocked_query.known_ms = 230;
    let blocked = copy.reporting_summary(&blocked_query).unwrap();
    assert!(blocked.total.is_none());
    assert!(blocked.rows[0].holdings.is_none());
    assert_eq!(blocked.rows[0].cash.unwrap().to_string(), "799");

    assert_eq!(terminal.ledger.trades.len(), 1);
    assert_eq!(terminal.ledger.view.cash.to_string(), "799");
    use nanfeng_core::market_intake::MarketActor;
    use nanfeng_storage::market_review::Choice;
    assert!(
        copy.review_market_input(
            &failed.request.id,
            "wrong hash",
            Choice::Exclude,
            "bad".into(),
            240
        )
        .is_err()
    );
    let exclusion = copy
        .review_market_input(
            &failed.request.id,
            &failed.raw_sha256,
            Choice::Exclude,
            "synthetic invalid JSON; retain original".into(),
            240,
        )
        .unwrap();
    assert!(
        copy.confirm_market_review(&exclusion.decision, &MarketActor::Automated)
            .is_err()
    );
    assert!(
        copy.confirm_market_review(
            &exclusion.decision,
            &MarketActor::Human {
                user_id: "22222222222222222222222222222222".into()
            }
        )
        .is_err()
    );
    let actor = MarketActor::Human {
        user_id: p.user_id.clone(),
    };
    copy.confirm_market_review(&exclusion.decision, &actor)
        .unwrap();
    copy.confirm_market_review(&exclusion.decision, &actor)
        .unwrap();
    assert!(
        copy.terminal(&account, 0, 1000, 230).unwrap().positions[0]
            .market
            .as_ref()
            .unwrap()
            .blocked
    );
    let restored_view = copy.terminal(&account, 0, 1000, 250).unwrap();
    assert_eq!(
        restored_view.positions[0]
            .estimated_value
            .unwrap()
            .to_string(),
        "240"
    );
    let evidence = restored_view.positions[0]
        .evidence
        .iter()
        .find(|r| r.input.request.id == failed.request.id)
        .unwrap();
    assert!(evidence.excluded);
    assert_eq!(evidence.input.raw, failed.raw);
    assert_eq!(evidence.decisions.len(), 1);
    let keep = copy
        .review_market_input(
            &failed.request.id,
            &failed.raw_sha256,
            Choice::Keep,
            "undo exclusion for review".into(),
            251,
        )
        .unwrap();
    let stale = copy
        .review_market_input(
            &failed.request.id,
            &failed.raw_sha256,
            Choice::Exclude,
            "stale competing review".into(),
            252,
        )
        .unwrap();
    copy.confirm_market_review(&keep.decision, &actor).unwrap();
    assert!(copy.confirm_market_review(&stale.decision, &actor).is_err());
    assert!(
        copy.terminal(&account, 0, 1000, 260).unwrap().positions[0]
            .market
            .as_ref()
            .unwrap()
            .blocked
    );
    let exclude_again = copy
        .review_market_input(
            &failed.request.id,
            &failed.raw_sha256,
            Choice::Exclude,
            "re-reviewed exact bad evidence".into(),
            270,
        )
        .unwrap();
    copy.confirm_market_review(&exclude_again.decision, &actor)
        .unwrap();
    let backup = copy
        .backup_finance(&root.path().join("review-backup"))
        .unwrap();
    let code = copy.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = financial_recovery::prepare(
        &root.path().join("review-restored"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        280,
    )
    .unwrap();
    let restored_keys = Arc::new(TestKeys::default());
    let (mut restored, restored_workspace) = pending
        .confirm(&pv.token, &grant, restored_keys.clone(), 281)
        .unwrap();
    let final_view = restored.terminal(&account, 0, 1000, 290).unwrap();
    assert_eq!(
        final_view.positions[0].estimated_value.unwrap().to_string(),
        "240"
    );
    assert_eq!(
        final_view.positions[0]
            .evidence
            .iter()
            .find(|r| r.input.request.id == failed.request.id)
            .unwrap()
            .decisions
            .len(),
        3
    );
    assert_eq!(final_view.ledger.trades.len(), 1);
    assert_eq!(final_view.ledger.view.cash.to_string(), "799");
    drop(restored);
    let count_all = |db: &nanfeng_storage::vault::EncryptedDatabase| {
        db.read(|cn|{let tables:Vec<String>=cn.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?.query_map([],|r|r.get(0))?.collect::<Result<_,_>>()?;tables.into_iter().map(|t|cn.query_row(&format!("SELECT count(*) FROM {t}"),[],|r|r.get::<_,i64>(0)).map(|n|(t,n))).collect::<Result<Vec<_>,_>>()}).unwrap()
    };
    let mut vault = nanfeng_storage::managed::ManagedVault::open(
        std::path::Path::new(&restored_workspace.location),
        restored_keys.clone(),
    )
    .unwrap();
    let mut alias = nanfeng_storage::securities::read_book(vault.database(), &security.catalog)
        .unwrap()
        .snapshot()
        .listing_versions
        .into_iter()
        .find(|l| l.id == security.listing)
        .unwrap();
    alias.id = "abcdefabcdefabcdefabcdefabcdefab".into();
    alias.venue = "XLON".into();
    alias.periods[0].symbol = "ALIAS".into();
    alias.recorded_ms = 285;
    nanfeng_storage::securities::save_listing(vault.database(), alias).unwrap();
    let rows_before = count_all(vault.database());
    drop(vault);
    let mut restored = financial_recovery::open(
        &root.path().join("review-restored"),
        &restored_workspace.id,
        &grant,
        restored_keys.clone(),
        290,
    )
    .unwrap();
    let mut ambiguous_query = sq;
    ambiguous_query.known_ms = 290;
    let ambiguous = restored.reporting_summary(&ambiguous_query).unwrap();
    assert!(ambiguous.total.is_none());
    assert!(ambiguous.rows[0].holdings.is_none());
    assert_eq!(ambiguous.rows[0].cash.unwrap().to_string(), "799");
    assert!(
        ambiguous.rows[0]
            .issues
            .iter()
            .any(|i| i.contains("listing_mapping_unknown"))
    );
    drop(restored);
    let mut vault = nanfeng_storage::managed::ManagedVault::open(
        std::path::Path::new(&restored_workspace.location),
        restored_keys,
    )
    .unwrap();
    assert_eq!(rows_before, count_all(vault.database()));
}

#[test]
fn fx_archive_receipt_is_owner_bound_exact_readonly_and_rejects_ambiguous_records() {
    use nanfeng_storage::ledger_workflow::Ledger;
    let root=tempfile::tempdir().unwrap();
    let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let p=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&p,"fixture",&session(&p)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let raw=br#"{"base":"USD","quote":"EUR","rate":"0.9","effective_ms":150,"source":"synthetic receipt file","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"}"#;
    assert!(ledger.fx_archive_receipt(raw,"test".into(),200,201).unwrap().absent);
    let saved=ledger.archive_fx_file(raw,"test".into(),true,210).unwrap();
    let receipt=ledger.fx_archive_receipt(raw,"test".into(),200,220).unwrap();
    assert!(!receipt.absent);assert_eq!(receipt.context_id,Some(saved.id));assert_eq!(receipt.observation_id,Some(saved.observation_id));
    assert!(ledger.fx_archive_receipt(raw,"different".into(),200,220).unwrap().absent);
    assert!(ledger.fx_archive_receipt(raw,"test".into(),211,220).unwrap().absent);
    assert!(ledger.fx_archive_receipt(raw,"test".into(),230,220).is_err());
    assert_eq!(ledger.fx_archive_receipt(raw,"test".into(),200,220).unwrap().context_id,receipt.context_id);
    let other=profile("22222222222222222222222222222222");
    let other_grant=cache.save_verified(&other,"fixture",&session(&other)).unwrap();
    let mut other_ledger=Ledger::open_identity(&parent,keys,&other_grant).unwrap();
    assert!(other_ledger.fx_archive_receipt(raw,"test".into(),200,220).unwrap().absent);
    ledger.archive_fx_file(raw,"test".into(),true,215).unwrap();
    assert!(ledger.fx_archive_receipt(raw,"test".into(),200,220).is_err());
}

#[test]
fn identity_currency_summary_is_direct_complete_readonly_and_frozen() {
    use nanfeng_storage::{
        financial_summary::Query,
        ledger_workflow::{Input, Ledger},
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    for (currency, opening) in [("USD", "100"), ("HKD", "200")] {
        let v = ledger
            .preview_mapped(
                Input::Account {
                    label: currency.into(),
                    opening: opening.parse().unwrap(),
                    opening_ms: 10,
                    evidence: "synthetic opening".into(),
                },
                100,
                Some(currency.into()),
                None,
            )
            .unwrap();
        ledger.confirm(&v.token, 101).unwrap();
    }
    let mut q = Query {
        currency: "EUR".into(),
        at_ms: 200,
        known_ms: 250,
        market_offset: 0,
        market_max_age: 1000,
        fx_max_age: 1000,
        valuation_policy: Default::default(),
        fund_scope: None,
    };
    let before: Vec<_> = ledger
        .accounts()
        .unwrap()
        .iter()
        .map(|a| serde_json::to_value(ledger.read(&a.id, 250).unwrap()).unwrap())
        .collect();
    let missing = ledger.reporting_summary(&q).unwrap();
    assert!(missing.total.is_none());
    assert!(ledger.summary_fx_sources(&missing).unwrap().is_empty());
    let wire = |base: &str, quote: &str, rate: &str| {
        serde_json::to_vec(&serde_json::json!({"base":base,"quote":quote,"rate":rate,"effective_ms":150,"source":"synthetic declared file","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap()
    };
    assert!(
        ledger
            .archive_fx_file(&wire("USD", "EUR", "0.9"), "test".into(), false, 220)
            .is_err()
    );
    let mut inverse: serde_json::Value = serde_json::from_slice(&wire("EUR", "USD", "2")).unwrap();
    inverse["effective_ms"] = 140.into();
    ledger
        .archive_fx_file(
            &serde_json::to_vec(&inverse).unwrap(),
            "inverse must not qualify".into(),
            true,
            220,
        )
        .unwrap();
    assert!(ledger.reporting_summary(&q).unwrap().total.is_none());
    ledger
        .archive_fx_file(
            &wire("USD", "EUR", "0.9"),
            "explicit local fixture".into(),
            true,
            220,
        )
        .unwrap();
    assert!(ledger.reporting_summary(&q).unwrap().total.is_none());
    ledger
        .archive_fx_file(
            &wire("HKD", "EUR", "0.1"),
            "explicit local fixture".into(),
            true,
            220,
        )
        .unwrap();
    let full = ledger.reporting_summary(&q).unwrap();
    assert!(full.total.is_some(), "{full:#?}");
    assert_eq!(full.total.unwrap().to_string(), "110");
    assert_eq!(full.status, "complete_estimate");
    assert!(full.official_value.is_none());
    assert!(!full.external_verified);
    let sources = ledger.summary_fx_sources(&full).unwrap();
    assert_eq!(sources.len(), 2);
    assert!(sources.iter().all(|source| source.local_use_declared && source.reason == "explicit local fixture"));
    assert!(sources.iter().all(|source| source.raw_sha256.len() == 64));
    assert!(sources.iter().all(|source| source.status == "official_local_declaration"));
    assert!(!serde_json::to_string(&sources).unwrap().contains("\\\"base\\\""));
    let frozen = ledger.freeze_summary(&q, &full.fingerprint, 260).unwrap();
    assert_eq!(ledger.summary_history().unwrap().len(), 1);
    let mut stale = q.clone();
    stale.fx_max_age = 10;
    assert!(ledger.reporting_summary(&stale).unwrap().total.is_none());
    ledger
        .archive_fx_file(
            &wire("USD", "EUR", "0.8"),
            "conflicting later evidence".into(),
            true,
            270,
        )
        .unwrap();
    assert!(ledger.freeze_summary(&q, &full.fingerprint, 280).is_err());
    q.known_ms = 280;
    assert!(ledger.reporting_summary(&q).unwrap().total.is_none());
    assert_eq!(
        serde_json::to_value(&ledger.summary_history().unwrap()[0]).unwrap(),
        serde_json::to_value(&frozen).unwrap()
    );
    let after: Vec<_> = ledger
        .accounts()
        .unwrap()
        .iter()
        .map(|a| serde_json::to_value(ledger.read(&a.id, 250).unwrap()).unwrap())
        .collect();
    assert_eq!(before, after);
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        280,
    )
    .unwrap();
    let (copy, workspace) = pending
        .confirm(&pv.token, &grant, keys.clone(), 280)
        .unwrap();
    drop(copy);
    let mut restored =
        nanfeng_storage::financial_recovery::open(&recovered, &workspace.id, &grant, keys, 280)
            .unwrap();
    assert_eq!(
        serde_json::to_value(restored.summary_history().unwrap()).unwrap(),
        serde_json::json!([frozen])
    );
    assert!(restored.reporting_summary(&q).unwrap().total.is_none());
}

#[test]
fn manual_fund_transcription_is_distinct_from_imported_file_and_reopens() {
    use nanfeng_core::{fund_platforms::{FundPlatform, FundPlatformCapability}, fund_reconciliation::FundSnapshotStatus};
    use nanfeng_storage::{fund_statement_snapshots, ledger_workflow::Ledger, managed::ManagedVault};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let profile = ledger.configure_fund_account(FundPlatform::Southern, None, "isolated fund account".into(), true, "isolated manual review".into(), true, 100).unwrap();
    let missing_method = br#"{"version":2,"fund_code":"SYN001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"hand copied from statement"}"#.to_vec();
    let invalid = ledger.archive_fund(&profile.id, "manual.json".into(), missing_method, true, 170).unwrap();
    assert!(!invalid.issues.is_empty());
    let raw = br#"{"version":2,"source_method":"manual_transcription","fund_code":"SYN001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"hand copied from statement"}"#.to_vec();
    let legacy = ledger.configure_fund(FundPlatform::Southern, true, "old unverified slot".into(), true, 101).unwrap();
    assert!(ledger.archive_fund(&legacy.id, "manual-legacy.json".into(), raw.clone(), true, 170).is_err());
    let file = ledger.archive_fund(&profile.id, "manual.json".into(), raw.clone(), true, 170).unwrap();
    assert!(file.issues.is_empty(), "{:?}", file.issues);
    assert_eq!(file.raw, raw);
    let receipt = ledger.confirm_fund(&file.id, &file.raw_sha256, true, 180).unwrap();
    drop(ledger);
    let mut vault = ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    let statement = fund_statement_snapshots::load(vault.database(), &receipt.snapshot_id).unwrap();
    assert_eq!(statement.capability, FundPlatformCapability::ManualConfirmation);
    assert_eq!(statement.status, FundSnapshotStatus::Confirmed);
    drop(vault);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let found = reopened.fund_view().unwrap().files.into_iter().find(|row| row.file.id == file.id).unwrap();
    assert_eq!(found.file.parsed.unwrap().source_method.as_deref(), Some("manual_transcription"));
    assert!(found.receipt.is_some());
}

#[test]
fn manual_fund_original_binding_preserves_exact_account_and_frozen_source() {
    use nanfeng_core::{fund_platforms::FundPlatform, research::*};
    use nanfeng_storage::ledger_workflow::Ledger;
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let security = ledger.securities().unwrap().remove(0);
    let mut original = identity_research_fixture::original();
    original.scope = ResearchScope { owner: owner.user_id.clone(), catalog: security.catalog, entity: security.instrument };
    original.canonical_source = SourceReference::Archive("synthetic local statement.txt".into());
    original.document = b"SYN001 shares 10 NAV 2; synthetic evidence only".to_vec();
    original.document_sha256 = bytes_hash(&original.document);
    ledger.research_save(&ResearchFact::Original(original.clone()), true, 40).unwrap();
    let a = ledger.configure_fund_account(FundPlatform::Southern, None, "account A".into(), true, "local review".into(), true, 100).unwrap();
    let b = ledger.configure_fund_account(FundPlatform::Southern, None, "account B".into(), true, "local review".into(), true, 101).unwrap();
    let wire = serde_json::json!({"version":3,"source_method":"manual_transcription","fund_code":"SYN001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"本人抄录：synthetic", "original_reference":{"original_id":original.id,"original_sha256":original.document_sha256,"account_reference":a.account_reference,"locator":"line 1; personally reviewed","reviewed":true}});
    let raw = serde_json::to_vec(&wire).unwrap();
    let file = ledger.archive_fund(&a.id, "linked-manual.json".into(), raw.clone(), true, 170).unwrap();
    assert!(file.issues.is_empty(), "{:?}", file.issues);
    let choices = ledger.fund_originals(&a.id, 0).unwrap().rows;
    assert_eq!(choices.len(), 1);
    assert_eq!(choices[0].id, original.id);
    assert_eq!(choices[0].sha256, original.document_sha256);
    assert_eq!(ledger.fund_original_candidate(&a.id, &original.id).unwrap(), original);
    assert_eq!(ledger.fund_original(&file.id).unwrap(), original);
    assert!(ledger.archive_fund(&b.id, "wrong-account.json".into(), raw.clone(), true, 170).is_err());
    for (field, value) in [("original_sha256", serde_json::json!("0".repeat(64))), ("original_id", serde_json::json!("missing")), ("reviewed", serde_json::json!(false))] {
        let mut bad = wire.clone(); bad["original_reference"][field] = value;
        assert!(ledger.archive_fund(&a.id, "bad.json".into(), serde_json::to_vec(&bad).unwrap(), true, 171).is_err(), "{field}");
    }
    assert_eq!(ledger.archive_fund(&a.id, "linked-manual.json".into(), raw, true, 171).unwrap().id, file.id);
    let mut second = original.clone();
    second.id = identity_research_fixture::id(90);
    second.document = b"another independent synthetic statement".to_vec();
    second.document_sha256 = bytes_hash(&second.document);
    ledger.research_save(&ResearchFact::Original(second.clone()), true, 40).unwrap();
    let mut other_wire = wire.clone();
    other_wire["original_reference"]["original_id"] = serde_json::json!(second.id);
    other_wire["original_reference"]["original_sha256"] = serde_json::json!(second.document_sha256);
    let other = ledger.archive_fund(&a.id, "other-original.json".into(), serde_json::to_vec(&other_wire).unwrap(), true, 171).unwrap();
    assert_ne!(other.id, file.id);
    assert_ne!(other.raw_sha256, file.raw_sha256);
    assert_eq!(ledger.fund_original(&other.id).unwrap(), second);
    assert!(ledger.fund_view().unwrap().files.iter().all(|r|r.receipt.is_none()));
    let foreign_owner = profile("22222222222222222222222222222222");
    let foreign_grant = cache.save_verified(&foreign_owner, "fixture", &session(&foreign_owner)).unwrap();
    let mut foreign_ledger = Ledger::open_identity(&parent, keys.clone(), &foreign_grant).unwrap();
    let foreign_account = foreign_ledger.configure_fund_account(FundPlatform::Southern, None, "foreign".into(), true, "local review".into(), true, 100).unwrap();
    let mut foreign_wire = wire.clone();
    foreign_wire["original_reference"]["account_reference"] = serde_json::json!(foreign_account.account_reference);
    assert!(foreign_ledger.archive_fund(&foreign_account.id, "foreign.json".into(), serde_json::to_vec(&foreign_wire).unwrap(), true, 170).is_err());
    assert!(foreign_ledger.fund_original(&file.id).is_err());
    assert!(foreign_ledger.fund_original_candidate(&foreign_account.id, &original.id).is_err());
    drop(foreign_ledger);
    let receipt = ledger.confirm_fund(&file.id, &file.raw_sha256, true, 180).unwrap();
    let frozen = serde_json::to_value(ledger.fund_view().unwrap()).unwrap();
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(&recovered, &grant, &std::fs::read(backup.package_path).unwrap(), &code, 230).unwrap();
    let recovered_keys = Arc::new(TestKeys::default());
    let (copy, workspace) = pending.confirm(&pv.token, &grant, recovered_keys.clone(), 231).unwrap();
    drop(copy);
    let mut copy = nanfeng_storage::financial_recovery::open(&recovered, &workspace.id, &grant, recovered_keys, 232).unwrap();
    assert_eq!(serde_json::to_value(copy.fund_view().unwrap()).unwrap(), frozen);
    assert_eq!(copy.fund_original(&file.id).unwrap(), original);
    assert_eq!(copy.fund_original(&other.id).unwrap(), second);
    assert!(copy.archive_fund(&a.id, "readonly.json".into(), serde_json::to_vec(&wire).unwrap(), true, 240).is_err());
    let mut new_wire = wire.clone(); new_wire["source"] = serde_json::json!("new readonly source");
    assert!(copy.archive_fund(&a.id, "readonly-new.json".into(), serde_json::to_vec(&new_wire).unwrap(), true, 240).is_err());
    assert!(copy.confirm_fund(&file.id, &file.raw_sha256, true, 240).is_err());
    assert!(copy.configure_fund(FundPlatform::Southern, true, "readonly".into(), true, 240).is_err());
    assert!(copy.configure_fund_account(FundPlatform::Southern, None, "readonly".into(), true, "readonly".into(), true, 240).is_err());
    assert_eq!(serde_json::to_value(copy.fund_view().unwrap()).unwrap(), frozen);
    drop(copy);
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let found = reopened.fund_view().unwrap().files.into_iter().find(|r| r.file.id == file.id).unwrap();
    assert_eq!(found.file.raw, serde_json::to_vec(&wire).unwrap());
    assert_eq!(found.receipt.unwrap().snapshot_id, receipt.snapshot_id);
    assert_eq!(reopened.fund_original(&file.id).unwrap(), original);
    for n in 0..105 {
        let mut o = original.clone();
        o.id = identity_research_fixture::id(1000+n);
        o.document = format!("independent synthetic original {n}").into_bytes();
        o.document_sha256 = bytes_hash(&o.document);
        o.canonical_source = if n>=55 { SourceReference::Url(format!("https://example.test/source/{n}")) } else { SourceReference::Archive(format!("synthetic-{n}.txt")) };
        reopened.research_save(&ResearchFact::Original(o), true, 40).unwrap();
    }
    let first = reopened.fund_originals(&a.id, 0).unwrap();
    assert!(first.rows.is_empty(), "URL records are not local originals");
    assert_eq!(first.next_offset, Some(50));
    let second_page = reopened.fund_originals(&a.id, 50).unwrap();
    assert_eq!(second_page.rows.len(), 50);
    assert_eq!(second_page.next_offset, Some(100));
    let last = reopened.fund_originals(&a.id, 100).unwrap();
    assert!(last.rows.iter().any(|r|r.id==original.id));
    assert!(last.next_offset.is_none());
    assert_eq!(reopened.fund_original_candidate(&a.id, &original.id).unwrap(), original);
    assert!(reopened.fund_originals("missing-profile", 9999).is_err());
}

#[test]
fn fund_original_upload_scope_recovery_and_readonly_preserve_exact_document() {
    use nanfeng_core::{fund_platforms::FundPlatform, research::*};
    use nanfeng_storage::ledger_workflow::Ledger;
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance"); std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let a = ledger.configure_fund_account(FundPlatform::Southern, None, "upload A".into(), true, "local review".into(), true, 100).unwrap();
    let b = ledger.configure_fund_account(FundPlatform::Southern, None, "upload B".into(), true, "local review".into(), true, 101).unwrap();
    let raw = br#"{"version":2,"source_method":"manual_transcription","fund_code":"UPLOAD","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic local source"}"#.to_vec();
    let f = ledger.archive_fund(&a.id, "source.json".into(), raw, true, 170).unwrap();
    assert!(ledger.fund_original_scope(&a.id, &f.id).is_err());
    ledger.confirm_fund(&f.id, &f.raw_sha256, true, 180).unwrap();
    let scope = ledger.fund_original_scope(&a.id, &f.id).unwrap();
    assert!(ledger.fund_original_scope(&b.id, &f.id).is_err());
    let document = b"independent synthetic fund upload".to_vec();
    let original = OriginalReport { id: "00000000000000000000000000000098".into(), scope, canonical_source: SourceReference::Archive("upload.txt".into()), published_ms: 10, collected_ms: 20, document_sha256: bytes_hash(&document), document, archive_extraction: None };
    assert!(ledger.archive_fund_original(&a.id, &f.id, &original, false, 190).is_err());
    assert!(ledger.archive_fund_original(&b.id, &f.id, &original, true, 190).is_err());
    let mut wrong = original.clone(); wrong.document_sha256 = "0".repeat(64);
    assert!(ledger.archive_fund_original(&a.id, &f.id, &wrong, true, 190).is_err());
    let before = serde_json::to_value(ledger.fund_view().unwrap()).unwrap();
    assert_eq!(ledger.archive_fund_original(&a.id, &f.id, &original, true, 190).unwrap(), original);
    assert_eq!(ledger.archive_fund_original(&a.id, &f.id, &original, true, 191).unwrap(), original);
    assert_eq!(serde_json::to_value(ledger.fund_view().unwrap()).unwrap(), before);
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(&recovered, &grant, &std::fs::read(backup.package_path).unwrap(), &code, 230).unwrap();
    let new_keys = Arc::new(TestKeys::default());
    let (copy, workspace) = pending.confirm(&pv.token, &grant, new_keys.clone(), 231).unwrap(); drop(copy);
    let mut copy = nanfeng_storage::financial_recovery::open(&recovered, &workspace.id, &grant, new_keys, 232).unwrap();
    assert_eq!(copy.fund_original_candidate(&a.id, &original.id).unwrap(), original);
    assert_eq!(copy.fund_original_scope(&a.id, &f.id).unwrap(), original.scope);
    assert!(copy.archive_fund_original(&a.id, &f.id, &original, true, 240).is_err());
    let mut next = original.clone(); next.id = "00000000000000000000000000000097".into();
    assert!(copy.archive_fund_original(&a.id, &f.id, &next, true, 240).is_err());
    assert_eq!(serde_json::to_value(copy.fund_view().unwrap()).unwrap(), before);
    drop(copy); drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.fund_original_candidate(&a.id, &original.id).unwrap(), original);
}

#[test]
fn first_account_original_without_security_reopens_links_and_recovers_readonly() {
    use nanfeng_core::{fund_platforms::FundPlatform, research::*};
    use nanfeng_storage::{ledger_workflow::Ledger,fund_account_originals::{Original,Document}};
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let owner=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&owner,"fixture",&session(&owner)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let a=ledger.configure_fund_account(FundPlatform::Southern,None,"fresh A".into(),true,"local review".into(),true,100).unwrap();
    let b=ledger.configure_fund_account(FundPlatform::Southern,None,"fresh B".into(),true,"local review".into(),true,101).unwrap();
    let scope=ledger.fund_account_original_scope(&a.id).unwrap();
    let view=serde_json::to_value(ledger.fund_view().unwrap()).unwrap();
    assert!(ledger.fund_view().unwrap().files.is_empty());
    let securities=serde_json::to_value(ledger.securities().unwrap()).unwrap();
    assert!(ledger.securities().unwrap().iter().all(|s| !s.editable),"new account has no user fund identity");
    assert!(ledger.securities().unwrap().iter().all(|s| s.kind!=nanfeng_core::securities::InstrumentKind::FundUnit));
    let orders=serde_json::to_value(ledger.fund_order_view(160).unwrap()).unwrap();
    let document=b"synthetic first account source\nshares 10, NAV 2".to_vec();
    let o=Original{id:"00000000000000000000000000000096".into(),scope,canonical_source:SourceReference::Archive("first-account.txt".into()),published_ms:10,collected_ms:150,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    assert!(ledger.archive_fund_account_original(&a.id,&o,false,160).is_err());
    assert!(ledger.archive_fund_account_original(&b.id,&o,true,160).is_err());
    let mut wrong=o.clone();wrong.document_sha256="0".repeat(64);
    assert!(ledger.archive_fund_account_original(&a.id,&wrong,true,160).is_err());
    wrong=o.clone();wrong.scope.owner="2".repeat(32);
    assert!(ledger.archive_fund_account_original(&a.id,&wrong,true,160).is_err());
    assert_eq!(ledger.archive_fund_account_original(&a.id,&o,true,160).unwrap(),o);
    assert_eq!(ledger.archive_fund_account_original(&a.id,&o,true,161).unwrap(),o);
    wrong=o.clone();wrong.document.push(b'!');wrong.document_sha256=bytes_hash(&wrong.document);
    assert!(ledger.archive_fund_account_original(&a.id,&wrong,true,162).is_err());
    assert!(ledger.fund_original_document(&b.id,&o.id).is_err());
    assert_eq!(ledger.fund_originals(&a.id,0).unwrap().rows[0].id,o.id);
    assert!(ledger.fund_originals(&b.id,0).unwrap().rows.is_empty());
    assert_eq!(serde_json::to_value(ledger.fund_view().unwrap()).unwrap(),view);
    assert_eq!(serde_json::to_value(ledger.securities().unwrap()).unwrap(),securities);
    assert_eq!(serde_json::to_value(ledger.fund_order_view(160).unwrap()).unwrap(),orders);
    let backup=ledger.backup_finance(&root.path().join("backup")).unwrap();let code=ledger.reveal_recovery(&backup.id).unwrap();
    drop(ledger);
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    assert!(matches!(ledger.fund_original_document(&a.id,&o.id).unwrap(),Document::Account(saved) if saved==o));
    assert_eq!(serde_json::to_value(ledger.fund_view().unwrap()).unwrap(),view);
    let recovered=root.path().join("recovered");
    let(pending,pv)=nanfeng_storage::financial_recovery::prepare(&recovered,&grant,&std::fs::read(backup.package_path).unwrap(),&code,180).unwrap();
    let empty_keys=Arc::new(TestKeys::default());let(copy,workspace)=pending.confirm(&pv.token,&grant,empty_keys.clone(),181).unwrap();drop(copy);
    let mut copy=nanfeng_storage::financial_recovery::open(&recovered,&workspace.id,&grant,empty_keys,182).unwrap();
    assert!(matches!(copy.fund_original_document(&a.id,&o.id).unwrap(),Document::Account(saved) if saved==o));
    assert_eq!(copy.fund_originals(&a.id,0).unwrap().rows[0].id,o.id);
    assert!(copy.archive_fund_account_original(&a.id,&o,true,190).is_err());
    let mut new=o.clone();new.id="00000000000000000000000000000095".into();
    assert!(copy.archive_fund_account_original(&a.id,&new,true,190).is_err());
    assert_eq!(serde_json::to_value(copy.fund_view().unwrap()).unwrap(),view);drop(copy);
    let raw=serde_json::to_vec(&serde_json::json!({"version":3,"source_method":"manual_transcription","original_reference":{"original_id":o.id,"original_sha256":o.document_sha256,"account_reference":a.account_reference,"locator":"本人合成文本第2行","reviewed":true},"fund_code":"FIRST","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":200,"nav_date_ms":190,"disclosure_date_ms":200,"status":"confirmed","source":"synthetic independently transcribed"})).unwrap();
    assert!(ledger.archive_fund(&b.id,"wrong.json".into(),raw.clone(),true,210).is_err());
    let f=ledger.archive_fund(&a.id,"transcription.json".into(),raw,true,210).unwrap();
    assert!(f.issues.is_empty(),"{:?}",f.issues);
    assert_eq!(serde_json::to_value(ledger.securities().unwrap()).unwrap(),securities,"archiving a transcription is not confirmation");
    assert!(matches!(ledger.fund_linked_original(&f.id).unwrap(),Document::Account(saved) if saved==o));
    ledger.confirm_fund(&f.id,&f.raw_sha256,true,220).unwrap();
    let confirmed_scope=ledger.fund_original_scope(&a.id,&f.id).unwrap();
    // Fund identities live in their own catalog, outside the stock catalog picker.
    ledger.research_view(&nanfeng_storage::identity_research::Selection{catalog:confirmed_scope.catalog,entity:confirmed_scope.entity,thesis_id:"0".repeat(32),branch:"main".into()},230).unwrap();
    assert_eq!(ledger.fund_view().unwrap().files.len(),1);
    assert!(matches!(ledger.fund_linked_original(&f.id).unwrap(),Document::Account(saved) if saved==o));
}

#[test]
fn account_original_ids_are_disjoint_from_research_and_mixed_pages_are_exact() {
    use nanfeng_core::{fund_platforms::FundPlatform,research::*};
    use nanfeng_storage::{ledger_workflow::Ledger,fund_account_originals::Original};
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(TestKeys::default());let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let owner=profile("11111111111111111111111111111111");let grant=cache.save_verified(&owner,"fixture",&session(&owner)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();
    let a=ledger.configure_fund_account(FundPlatform::Southern,None,"id scope A".into(),true,"local review".into(),true,100).unwrap();
    let scope=ledger.fund_account_original_scope(&a.id).unwrap();let security=ledger.securities().unwrap().remove(0);
    let research_scope=ResearchScope{owner:owner.user_id.clone(),catalog:security.catalog,entity:security.instrument};
    let raw=b"synthetic account collision source".to_vec();
    let o=Original{id:"00000000000000000000000000000092".into(),scope,canonical_source:SourceReference::Archive("account.txt".into()),published_ms:10,collected_ms:150,document:raw.clone(),document_sha256:bytes_hash(&raw),archive_extraction:None};
    ledger.archive_fund_account_original(&a.id,&o,true,160).unwrap();
    let mut research=OriginalReport{id:o.id.clone(),scope:research_scope,canonical_source:o.canonical_source.clone(),published_ms:10,collected_ms:150,document:raw,document_sha256:o.document_sha256.clone(),archive_extraction:None};
    assert!(ledger.research_save(&ResearchFact::Original(research.clone()),true,170).is_err(),"same bytes may not take the account ID");
    research.document=b"different research bytes".to_vec();research.document_sha256=bytes_hash(&research.document);
    assert!(ledger.research_save(&ResearchFact::Original(research.clone()),true,170).is_err());
    research.id="00000000000000000000000000000091".into();
    ledger.research_save(&ResearchFact::Original(research.clone()),true,170).unwrap();
    let mut account=o.clone();account.id=research.id.clone();
    assert!(ledger.archive_fund_account_original(&a.id,&account,true,180).is_err());
    account.document=research.document.clone();account.document_sha256=research.document_sha256.clone();
    assert!(ledger.archive_fund_account_original(&a.id,&account,true,180).is_err());
    for i in 1..=51 {let mut next=o.clone();next.id=format!("{:032x}",1000+i);next.collected_ms=150+i;ledger.archive_fund_account_original(&a.id,&next,true,300).unwrap();}
    let p=ledger.fund_originals(&a.id,0).unwrap();assert_eq!(p.rows.len(),50);assert_eq!(p.next_offset,Some(50));
    let last=ledger.fund_originals(&a.id,50).unwrap();assert_eq!(last.rows.len(),3);assert_eq!(last.next_offset,None);
    let ids=p.rows.iter().chain(&last.rows).map(|r|r.id.clone()).collect::<std::collections::BTreeSet<_>>();assert_eq!(ids.len(),53);assert!(ids.contains(&research.id)&&ids.contains(&o.id));
}

#[test]
fn reviewed_fund_opening_position_values_only_its_explicit_scope_without_cash_flow() {
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
    use nanfeng_storage::{financial_summary::{FundScopeQuery, Query, ValuationPolicy}, identity_fund_orders::{Draft, Preview}, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let profile = ledger.configure_fund_account(FundPlatform::Southern, None, "opening account".into(), true, "explicit local fund account".into(), true, 100).unwrap();
    let raw = br#"{"version":2,"source_method":"manual_transcription","fund_code":"OPEN001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"hand copied opening statement"}"#.to_vec();
    let file = ledger.archive_fund(&profile.id, "opening-statement.json".into(), raw, true, 170).unwrap();
    ledger.confirm_fund(&file.id, &file.raw_sha256, true, 180).unwrap();
    let group = ledger.fund_portfolio_inventory().unwrap().groups[0].group.clone();
    let scope_preview = ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft {
        label: "Opening fund only".into(), cash_accounts: vec![], groups: vec![group.id],
        reason: "exact account and share class reviewed".into(),
    }, 181).unwrap();
    let scope = ledger.finish_fund_portfolio_scope(&scope_preview, true, 182).unwrap().unwrap();
    let query = Query { currency: "CNY".into(), at_ms: 200, known_ms: 200, market_offset: 480,
        market_max_age: 86400000, fx_max_age: 86400000, valuation_policy: ValuationPolicy::FundAssetsV3,
        fund_scope: Some(FundScopeQuery { id: scope.id, nav_max_age_ms: 86400000 }), };
    assert!(ledger.reporting_summary(&query).unwrap().total.is_none());
    let draft = Draft { statement_id: file.id.clone(), kind: FundOrderKind::OpeningPosition,
        currency: "CNY".into(), amount: Some("18".parse().unwrap()), shares: Some("10".parse().unwrap()),
        order_ms: 150, estimate: None, estimate_ms: None,
        reason: "book cost independently copied from the same statement".into(), distribution_ref: None, corrects: None };
    let candidate = ledger.prepare_fund_order(draft.clone(), 183).unwrap();
    let order_id = match &candidate { Preview::Candidate(value) => value.order.id.clone(), _ => panic!("opening candidate") };
    ledger.finish_fund_order_preview(&candidate, true, 184).unwrap();
    assert!(ledger.reporting_summary(&query).unwrap().total.is_none(), "a pending opening is not a holding");
    let wrong_cost = serde_json::to_vec(&serde_json::json!({
        "order_id": order_id, "shares": "10", "value": "19", "nav": "2",
        "confirmation_ms": 150, "nav_ms": 140, "disclosure_ms": 160, "status": "confirmed"
    })).unwrap();
    let rejected = ledger.archive_fund_confirmation(&order_id, "wrong-opening.json".into(), wrong_cost, true, 185).unwrap();
    assert!(!rejected.issues.is_empty());
    assert!(ledger.prepare_fund_confirmation(&rejected.id, 186).is_err());
    let evidence = serde_json::to_vec(&serde_json::json!({
        "order_id": order_id, "shares": "10", "value": "18", "nav": "2",
        "confirmation_ms": 150, "nav_ms": 140, "disclosure_ms": 160, "status": "confirmed"
    })).unwrap();
    let archived = ledger.archive_fund_confirmation(&order_id, "reviewed-opening.json".into(), evidence, true, 185).unwrap();
    assert!(archived.issues.is_empty(), "{:?}", archived.issues);
    let confirmation = ledger.prepare_fund_confirmation(&archived.id, 186).unwrap();
    ledger.finish_fund_order_preview(&confirmation, true, 187).unwrap();
    let report = ledger.reporting_summary(&query).unwrap();
    assert_eq!(report.total.unwrap().to_string(), "20");
    let row = &report.fund_portfolio.unwrap().rows[0];
    assert_eq!(row.confirmed_shares.unwrap().to_string(), "10");
    assert_eq!(row.value.unwrap().to_string(), "20");
    assert!(!row.issues.iter().any(|issue| issue.code == "missing_settlement_at_cutoff"));
    let mut crossing = nanfeng_storage::portfolio_returns::scoped::Query {
        summary: query.clone(),
        from_ms: 149,
    };
    let before_opening = ledger.portfolio_return_sources(&crossing).unwrap();
    assert!(before_opening.opening.total.is_none(), "a position entering the scope cannot be invented as a zero opening balance");
    assert!(before_opening.issues.iter().any(|issue| issue == "opening_scope_value_incomplete"));
    assert!(before_opening.flows.is_empty(), "an opening position is not a cash transaction");
    let return_draft = |query: nanfeng_storage::portfolio_returns::scoped::Query| {
        nanfeng_storage::portfolio_returns::scoped::Draft {
            query,
            choices: vec![],
            points: vec![],
            reviewed: true,
            approximate_requested: false,
            reason: "reviewed exact opening-position boundary".into(),
        }
    };
    let crossing_result = ledger.prepare_portfolio_return(return_draft(crossing.clone()), 201).unwrap();
    assert!(crossing_result.report.result.money_pnl.is_none(), "missing opening value cannot become fund profit");
    crossing.from_ms = 150;
    let from_opening = ledger.portfolio_return_sources(&crossing).unwrap();
    assert_eq!(from_opening.opening.total.unwrap().to_string(), "20");
    assert_eq!(from_opening.closing.total.unwrap().to_string(), "20");
    assert!(from_opening.flows.is_empty());
    let from_opening_result = ledger.prepare_portfolio_return(return_draft(crossing), 202).unwrap();
    assert_eq!(from_opening_result.report.result.money_pnl.unwrap().to_string(), "0");
    let mut historical = query.clone(); historical.at_ms = 186; historical.known_ms = 186;
    assert!(ledger.reporting_summary(&historical).unwrap().total.is_none(), "publication cannot rewrite an earlier knowledge cutoff");
    assert!(ledger.prepare_fund_order(draft, 188).is_err(), "a second opening for one exact holding must be rejected");
    let later_raw = br#"{"version":2,"source_method":"manual_transcription","fund_code":"OPEN001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2.2","as_of_ms":350,"nav_date_ms":340,"disclosure_date_ms":360,"status":"confirmed","source":"hand copied later statement"}"#.to_vec();
    let later_file = ledger.archive_fund(&profile.id, "later-statement.json".into(), later_raw, true, 370).unwrap();
    ledger.confirm_fund(&later_file.id, &later_file.raw_sha256, true, 380).unwrap();
    let mut later_query = query.clone();
    later_query.at_ms = 400;
    later_query.known_ms = 400;
    let later_sources = ledger.portfolio_return_sources(&nanfeng_storage::portfolio_returns::scoped::Query {
        summary: later_query.clone(), from_ms: 200,
    }).unwrap();
    assert_eq!(later_sources.opening.total.unwrap().to_string(), "20");
    assert_eq!(later_sources.closing.total.unwrap().to_string(), "22");
    assert!(later_sources.flows.is_empty());
    let later_result = ledger.prepare_portfolio_return(return_draft(nanfeng_storage::portfolio_returns::scoped::Query {
        summary: later_query, from_ms: 200,
    }), 401).unwrap();
    assert_eq!(later_result.report.result.money_pnl.unwrap().to_string(), "2");
    let correction_draft = Draft { statement_id: file.id.clone(), kind: FundOrderKind::OpeningPosition,
        currency: "CNY".into(), amount: Some("16".parse().unwrap()), shares: Some("10".parse().unwrap()),
        order_ms: 150, estimate: None, estimate_ms: None,
        reason: "reviewed correction to the original book cost".into(), distribution_ref: None,
        corrects: Some(order_id.clone()) };
    let correction = ledger.prepare_fund_order(correction_draft, 500).unwrap();
    let correction_id = match &correction { Preview::Candidate(value) => value.order.id.clone(), _ => panic!("correction candidate") };
    ledger.finish_fund_order_preview(&correction, true, 501).unwrap();
    let corrected_raw = serde_json::to_vec(&serde_json::json!({
        "order_id": correction_id, "shares": "10", "value": "16", "nav": "2",
        "confirmation_ms": 150, "nav_ms": 140, "disclosure_ms": 160, "status": "confirmed"
    })).unwrap();
    let corrected_file = ledger.archive_fund_confirmation(&correction_id, "corrected-opening.json".into(), corrected_raw, true, 502).unwrap();
    assert!(corrected_file.issues.is_empty(), "{:?}", corrected_file.issues);
    let corrected_preview = ledger.prepare_fund_confirmation(&corrected_file.id, 503).unwrap();
    ledger.finish_fund_order_preview(&corrected_preview, true, 504).unwrap();
    let history = ledger.fund_order_view(600).unwrap();
    let book_cost = |position: &nanfeng_core::fund_position_projection::FundPositionProjectionResult| match position {
        nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready { projection } => projection.book_cost.to_string(),
        other => panic!("expected confirmed position: {other:?}"),
    };
    let original_history = history.rows.iter().find(|row| row.candidate.id == order_id).unwrap();
    assert_eq!(book_cost(&original_history.confirmation.as_ref().unwrap().projection), "18");
    let revised_history = history.rows.iter().find(|row| row.candidate.id == correction_id).unwrap();
    assert_eq!(book_cost(&revised_history.projection), "16");
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.reporting_summary(&query).unwrap().total.unwrap().to_string(), "20");
}

#[test]
fn identity_fund_files_confirm_freeze_and_recover_without_orders_or_cash_writes() {
    use nanfeng_core::fund_platforms::FundPlatform;
    use nanfeng_core::fund_reconciliation::FundReconciliation;
    use nanfeng_storage::{financial_recovery, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let v = ledger.fund_view().unwrap();
    assert_eq!(v.platforms.len(), 5);
    assert!(
        v.platforms
            .iter()
            .all(|p| !p.configured && !p.enabled && !p.connected && !p.verified)
    );
    drop(ledger);
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    for table in [
        "fund_platform_profiles",
        "identity_fund_profiles",
        "fund_orders",
        "identity_fund_files",
    ] {
        assert_eq!(
            vault
                .database()
                .read(
                    |cn| cn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                        .get::<_, i64>(0))
                )
                .unwrap(),
            0
        );
    }
    drop(vault);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let profile = ledger
        .configure_fund(
            FundPlatform::Southern,
            true,
            "synthetic local use".into(),
            true,
            100,
        )
        .unwrap();
    let raw=br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec();
    assert!(
        ledger
            .archive_fund(&profile.id, "fixture.json".into(), raw.clone(), false, 170)
            .is_err()
    );
    let f = ledger
        .archive_fund(&profile.id, "fixture.json".into(), raw.clone(), true, 170)
        .unwrap();
    assert!(f.issues.is_empty());
    assert_eq!(
        ledger
            .archive_fund(&profile.id, "same.json".into(), raw.clone(), true, 171)
            .unwrap()
            .id,
        f.id
    );
    assert!(ledger.fund_view().unwrap().files[0].current.is_none());
    assert!(
        ledger
            .confirm_fund(&f.id, &f.raw_sha256, false, 180)
            .is_err()
    );
    assert!(ledger.confirm_fund(&f.id, "wrong", true, 180).is_err());
    drop(ledger);
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    vault.database().write(|tx|tx.execute_batch("CREATE TRIGGER reject_receipt BEFORE INSERT ON identity_fund_receipts BEGIN SELECT RAISE(ABORT,'injected receipt failure'); END;")).unwrap();
    drop(vault);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert!(
        ledger
            .confirm_fund(&f.id, &f.raw_sha256, true, 180)
            .is_err()
    );
    drop(ledger);
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    for table in ["fund_statement_snapshots", "identity_fund_receipts"] {
        assert_eq!(
            vault
                .database()
                .read(
                    |cn| cn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                        .get::<_, i64>(0))
                )
                .unwrap(),
            0
        );
    }
    vault
        .database()
        .write(|tx| tx.execute_batch("DROP TRIGGER reject_receipt"))
        .unwrap();
    drop(vault);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let r = ledger
        .confirm_fund(&f.id, &f.raw_sha256, true, 180)
        .unwrap();
    assert_eq!(
        r.report.projection.version(),
        nanfeng_core::fund_position_projection::FUND_POSITION_VERSION
    );
    assert!(
        serde_json::to_string(&r)
            .unwrap()
            .contains("fund-moving-average-v2")
    );
    assert!(matches!(
        r.report.result,
        FundReconciliation::Unknown { .. }
    ));
    assert_eq!(
        serde_json::to_value(
            ledger
                .confirm_fund(&f.id, &f.raw_sha256, true, 181)
                .unwrap()
        )
        .unwrap(),
        serde_json::to_value(&r).unwrap()
    );
    // Seed an independent, already-confirmed domain fixture only in this isolated test.
    // The user workflow above never generates orders from a statement.
    drop(ledger);
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    let snap = &r.report.snapshot;
    let order = nanfeng_core::fund_orders::FundOrder {
        id: "22222222222222222222222222222222".into(),
        owner: p.user_id.clone(),
        account: snap.account.clone(),
        catalog: snap.catalog.clone(),
        fund: snap.fund.clone(),
        currency: "CNY".into(),
        profile_id: Some(profile.id.clone()),
        profile_capability: Some(nanfeng_core::fund_platforms::FundPlatformCapability::ImportFile),
        kind: nanfeng_core::fund_orders::FundOrderKind::Subscribe,
        requested_amount: Some("20".parse().unwrap()),
        requested_shares: None,
        estimated_value: None,
        estimate_as_of_ms: None,
        order_date_ms: 100,
        disclosure_date_ms: Some(145),
        source: "independent fixture".into(),
        source_dedup: "fixture1".into(),
        source_fingerprint: "a".repeat(64),
        reverses: None,
    };
    nanfeng_storage::fund_orders::save_order(vault.database(), &order).unwrap();
    nanfeng_storage::fund_orders::confirm(
        vault.database(),
        &nanfeng_core::fund_orders::FundOrderConfirmation {
            id: "33333333333333333333333333333333".into(),
            order_id: order.id,
            confirmed_shares: Some("10".parse().unwrap()),
            confirmed_value: Some("20".parse().unwrap()),
            confirmed_nav: Some("2".parse().unwrap()),
            confirmation_date_ms: 140,
            nav_date_ms: Some(140),
            disclosure_date_ms: 145,
            evidence_fingerprint: "b".repeat(64),
            official: false,
            reviewer: Some(p.user_id.clone()),
        },
    )
    .unwrap();
    drop(vault);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let updated = ledger.fund_view().unwrap();
    assert_eq!(
        serde_json::to_value(&updated).unwrap()["files"][0]["valuation"]["confirmed_value"],
        "20",
        "confirmed fund units need a source-dated valuation"
    );
    assert_eq!(
        updated.files[0].current.as_ref().unwrap().result,
        FundReconciliation::Matched
    );
    assert_eq!(
        serde_json::to_value(&updated.files[0].receipt).unwrap(),
        serde_json::json!(r)
    );
    let mut dated: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    dated["as_of_ms"] = 152.into();
    dated["nav_date_ms"] = 141.into();
    dated["nav"] = "2.5".into();
    let dated_file = ledger
        .archive_fund(
            &profile.id,
            "dated-value.json".into(),
            serde_json::to_vec(&dated).unwrap(),
            true,
            182,
        )
        .unwrap();
    ledger
        .confirm_fund(&dated_file.id, &dated_file.raw_sha256, true, 183)
        .unwrap();
    let dated_receipt_before = serde_json::to_value(
        ledger
            .fund_view()
            .unwrap()
            .files
            .into_iter()
            .find(|i| i.file.id == dated_file.id)
            .unwrap()
            .receipt,
    )
    .unwrap();
    let valuation = ledger
        .fund_view()
        .unwrap()
        .files
        .into_iter()
        .find(|i| i.file.id == dated_file.id)
        .unwrap()
        .valuation
        .unwrap();
    assert_eq!(valuation.value.confirmed_value.unwrap().to_string(), "25");
    assert!(valuation.value.estimated_value.is_none());
    let mut different: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    different["as_of_ms"] = 151.into();
    different["shares"] = "11".into();
    let d = ledger
        .archive_fund(
            &profile.id,
            "difference.json".into(),
            serde_json::to_vec(&different).unwrap(),
            true,
            185,
        )
        .unwrap();
    assert!(matches!(
        ledger
            .confirm_fund(&d.id, &d.raw_sha256, true, 186)
            .unwrap()
            .report
            .result,
        FundReconciliation::Difference { shares: true, .. }
    ));
    let difference_value = ledger
        .fund_view()
        .unwrap()
        .files
        .into_iter()
        .find(|i| i.file.id == d.id)
        .unwrap()
        .valuation
        .unwrap();
    assert_eq!(
        difference_value.value.reason.as_deref(),
        Some("shares_difference")
    );
    assert!(difference_value.value.confirmed_value.is_none());
    let bad = ledger
        .archive_fund(
            &profile.id,
            "bad.json".into(),
            b"not json".to_vec(),
            true,
            190,
        )
        .unwrap();
    assert!(!bad.issues.is_empty());
    assert!(
        ledger
            .confirm_fund(&bad.id, &bad.raw_sha256, true, 195)
            .is_err()
    );
    let mut estimated: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    estimated["status"] = "estimated".into();
    let e = ledger
        .archive_fund(
            &profile.id,
            "estimated.json".into(),
            serde_json::to_vec(&estimated).unwrap(),
            true,
            200,
        )
        .unwrap();
    let er = ledger
        .confirm_fund(&e.id, &e.raw_sha256, true, 201)
        .unwrap();
    assert_eq!(
        er.report.result,
        FundReconciliation::Unknown {
            reason: "estimated_snapshot".into()
        }
    );
    let estimate_value = ledger
        .fund_view()
        .unwrap()
        .files
        .into_iter()
        .find(|i| i.file.id == e.id)
        .unwrap()
        .valuation
        .unwrap();
    assert!(estimate_value.value.confirmed_value.is_none());
    assert_eq!(
        estimate_value.value.estimated_value.unwrap().to_string(),
        "20"
    );
    let mut conflicting: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    conflicting["shares"] = "11".into();
    let c = ledger
        .archive_fund(
            &profile.id,
            "conflict.json".into(),
            serde_json::to_vec(&conflicting).unwrap(),
            true,
            210,
        )
        .unwrap();
    ledger
        .confirm_fund(&c.id, &c.raw_sha256, true, 211)
        .unwrap();
    dated["as_of_ms"] = 153.into();
    dated["nav"] = "2.6".into();
    let nav_conflict = ledger
        .archive_fund(
            &profile.id,
            "conflicting-nav-date.json".into(),
            serde_json::to_vec(&dated).unwrap(),
            true,
            211,
        )
        .unwrap();
    ledger
        .confirm_fund(&nav_conflict.id, &nav_conflict.raw_sha256, true, 211)
        .unwrap();
    let value = ledger
        .fund_view()
        .unwrap()
        .files
        .into_iter()
        .find(|i| i.file.id == dated_file.id)
        .unwrap()
        .valuation
        .unwrap();
    assert_eq!(
        value.value.reason.as_deref(),
        Some("conflicting_official_nav")
    );
    assert!(value.value.confirmed_value.is_none());
    assert_eq!(
        serde_json::to_value(
            ledger
                .fund_view()
                .unwrap()
                .files
                .into_iter()
                .find(|i| i.file.id == dated_file.id)
                .unwrap()
                .receipt
        )
        .unwrap(),
        dated_receipt_before,
        "late NAV conflict never rewrites the old receipt"
    );
    dated["nav_date_ms"] = 999.into();
    let incomplete = ledger
        .archive_fund(
            &profile.id,
            "invalid-qdii-date.json".into(),
            serde_json::to_vec(&dated).unwrap(),
            true,
            211,
        )
        .unwrap();
    assert!(!incomplete.issues.is_empty());
    assert!(
        ledger
            .confirm_fund(&incomplete.id, &incomplete.raw_sha256, true, 211)
            .is_err()
    );
    let candidate = ledger
        .prepare_fund_order(
            nanfeng_storage::identity_fund_orders::Draft {
                distribution_ref: None,
                corrects: None,
                statement_id: dated_file.id.clone(),
                kind: nanfeng_core::fund_orders::FundOrderKind::Subscribe,
                currency: "CNY".into(),
                amount: Some("5".parse().unwrap()),
                shares: None,
                order_ms: 145,
                estimate: None,
                estimate_ms: None,
                reason: "unconfirmed valuation gate".into(),
            },
            212,
        )
        .unwrap();
    ledger
        .finish_fund_order_preview(&candidate, true, 213)
        .unwrap();
    let pending_value = ledger
        .fund_view()
        .unwrap()
        .files
        .into_iter()
        .find(|i| i.file.id == dated_file.id)
        .unwrap()
        .valuation
        .unwrap();
    assert_eq!(
        pending_value.value.reason.as_deref(),
        Some("unconfirmed_orders_at_cutoff")
    );
    assert!(pending_value.value.confirmed_value.is_none());
    let view = ledger.fund_view().unwrap();
    let historical = view.files.iter().find(|i| i.file.id == f.id).unwrap();
    assert_eq!(
        serde_json::to_value(&historical.receipt).unwrap(),
        serde_json::json!(r)
    );
    assert_eq!(
        historical.current.as_ref().unwrap().result,
        FundReconciliation::Unknown {
            reason: "conflicting_statements".into()
        }
    );
    let pending=ledger.archive_fund(&profile.id,"pending.json".into(),br#"{"version":1,"fund_code":"OTHER","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec(),true,220).unwrap();
    ledger
        .configure_fund(
            FundPlatform::Southern,
            false,
            "disable local fixture".into(),
            true,
            230,
        )
        .unwrap();
    assert!(
        ledger
            .confirm_fund(&pending.id, &pending.raw_sha256, true, 240)
            .is_err()
    );
    assert!(ledger.accounts().unwrap().is_empty());
    let before = serde_json::to_value(ledger.fund_view().unwrap()).unwrap();
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        250,
    )
    .unwrap();
    let (copy, workspace) = pending
        .confirm(&pv.token, &grant, keys.clone(), 251)
        .unwrap();
    drop(copy);
    let mut copy =
        financial_recovery::open(&recovered, &workspace.id, &grant, keys.clone(), 260).unwrap();
    assert_eq!(
        before,
        serde_json::to_value(copy.fund_view().unwrap()).unwrap()
    );
    drop(copy);
    drop(ledger);
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    let db = vault.database();
    for (table, expected) in [
        ("fund_orders", 2),
        ("fund_order_confirmations", 1),
        ("cash_events", 0),
    ] {
        assert_eq!(
            db.read(
                |cn| cn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                    .get::<_, i64>(0))
            )
            .unwrap(),
            expected
        );
    }
    assert_eq!(
        db.read(|cn| cn.query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name='fund_reconciliation_cache'",
            [],
            |r| r.get::<_, i64>(0)
        ))
        .unwrap(),
        0
    );
}

#[test]
fn local_fund_candidates_require_independent_confirmation_and_preserve_cash_and_history() {
    use nanfeng_core::{
        fund_orders::FundOrderKind, fund_platforms::FundPlatform,
        fund_position_projection::FundPositionProjectionResult,
        fund_reconciliation::FundReconciliation,
    };
    use nanfeng_storage::{
        financial_recovery,
        identity_fund_orders::{Draft, Preview},
        ledger_workflow::Ledger,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let profile = ledger
        .configure_fund(
            FundPlatform::Southern,
            true,
            "local synthetic".into(),
            true,
            100,
        )
        .unwrap();
    let raw=br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec();
    let file = ledger
        .archive_fund(&profile.id, "statement.json".into(), raw, true, 170)
        .unwrap();
    let draft = Draft {
        distribution_ref: None,
        corrects: None,
        statement_id: file.id.clone(),
        kind: FundOrderKind::Subscribe,
        currency: "CNY".into(),
        amount: Some("20".parse().unwrap()),
        shares: None,
        order_ms: 100,
        estimate: Some("21".parse().unwrap()),
        estimate_ms: Some(140),
        reason: "explicit independent local request".into(),
    };
    assert!(ledger.prepare_fund_order(draft.clone(), 175).is_err());
    let old = ledger
        .confirm_fund(&file.id, &file.raw_sha256, true, 180)
        .unwrap();
    let cancelled = ledger.prepare_fund_order(draft.clone(), 181).unwrap();
    ledger
        .finish_fund_order_preview(&cancelled, false, 182)
        .unwrap();
    assert!(ledger.fund_order_view(185).unwrap().rows.is_empty());
    let expired = ledger.prepare_fund_order(draft.clone(), 183).unwrap();
    assert!(
        ledger
            .finish_fund_order_preview(&expired, true, 400000)
            .is_err()
    );
    let mut wrong = draft.clone();
    wrong.currency = "USD".into();
    assert!(ledger.prepare_fund_order(wrong, 184).is_err());
    let pv = ledger.prepare_fund_order(draft.clone(), 185).unwrap();
    let bob = self::profile("44444444444444444444444444444444");
    let bob_grant = cache
        .save_verified(&bob, "synthetic bob", &session(&bob))
        .unwrap();
    let mut bob_ledger = Ledger::open_identity(&parent, keys.clone(), &bob_grant).unwrap();
    assert!(bob_ledger.prepare_fund_order(draft.clone(), 185).is_err());
    assert!(
        bob_ledger
            .finish_fund_order_preview(&pv, true, 186)
            .is_err()
    );
    drop(bob_ledger);
    let order_id = pv.id().to_string();
    drop(ledger);
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    vault.database().write(|tx|tx.execute_batch("CREATE TRIGGER reject_order_receipt BEFORE INSERT ON identity_fund_order_facts BEGIN SELECT RAISE(ABORT,'injected receipt failure'); END;")).unwrap();
    drop(vault);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert!(ledger.finish_fund_order_preview(&pv, true, 186).is_err());
    drop(ledger);
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    assert_eq!(
        vault
            .database()
            .read(
                |cn| cn.query_row("SELECT count(*) FROM fund_orders", [], |r| r
                    .get::<_, i64>(0))
            )
            .unwrap(),
        0
    );
    vault
        .database()
        .write(|tx| tx.execute_batch("DROP TRIGGER reject_order_receipt"))
        .unwrap();
    drop(vault);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    ledger.finish_fund_order_preview(&pv, true, 186).unwrap();
    let pending = ledger.fund_order_view(190).unwrap();
    assert!(ledger.fund_order_view(99).unwrap().holdings.is_empty(), "requests after the business cutoff must not appear as current holdings");
    let pending_holdings = serde_json::to_value(&pending).unwrap()["holdings"].clone();
    assert_eq!(pending_holdings.as_array().map(Vec::len), Some(1));
    assert_eq!(pending_holdings[0]["pending_orders"], 1);
    assert_eq!(pending_holdings[0]["projection"]["state"], "unknown");
    assert_eq!(
        serde_json::to_value(&pending).unwrap()["rows"][0]["lifecycle"]["state"],
        "pending",
        "saved requests need an explicit lifecycle, distinct from preview cancellation"
    );
    assert!(matches!(
        pending.rows[0].projection,
        FundPositionProjectionResult::Unknown { .. }
    ));
    assert!(pending.rows[0].confirmation.is_none());
    let wire = |order: &str, shares: &str, value: &str, date: i64, nav: i64, status: &str| {
        serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":shares,"value":value,"nav":"2","confirmation_ms":date,"nav_ms":nav,"disclosure_ms":date+1,"status":status})).unwrap()
    };
    let bad = ledger
        .archive_fund_confirmation(
            &order_id,
            "wrong.json".into(),
            wire(
                "22222222222222222222222222222222",
                "10",
                "20",
                145,
                140,
                "confirmed",
            ),
            true,
            191,
        )
        .unwrap();
    assert!(!bad.issues.is_empty());
    assert!(ledger.prepare_fund_confirmation(&bad.id, 192).is_err());
    let estimated = ledger
        .archive_fund_confirmation(
            &order_id,
            "estimate.json".into(),
            wire(&order_id, "10", "20", 145, 140, "estimated"),
            true,
            193,
        )
        .unwrap();
    assert!(
        ledger
            .prepare_fund_confirmation(&estimated.id, 194)
            .is_err()
    );
    let confirmed = ledger
        .archive_fund_confirmation(
            &order_id,
            "actual.json".into(),
            wire(&order_id, "10", "20", 145, 140, "confirmed"),
            true,
            195,
        )
        .unwrap();
    assert_eq!(
        ledger
            .archive_fund_confirmation(
                &order_id,
                "duplicate.json".into(),
                confirmed.raw.clone(),
                true,
                196
            )
            .unwrap()
            .id,
        confirmed.id
    );
    let cancelled = ledger
        .prepare_fund_confirmation(&confirmed.id, 197)
        .unwrap();
    ledger
        .finish_fund_order_preview(&cancelled, false, 198)
        .unwrap();
    assert!(
        ledger.fund_order_view(199).unwrap().rows[0]
            .confirmation
            .is_none()
    );
    let actual = ledger
        .prepare_fund_confirmation(&confirmed.id, 200)
        .unwrap();
    assert!(
        ledger
            .prepare_fund_confirmation(&confirmed.id, 194)
            .is_err()
    );
    let mut tampered = actual.clone();
    if let Preview::Confirmation(c) = &mut tampered {
        c.file.raw_sha256 = "0".repeat(64)
    }
    assert!(
        ledger
            .finish_fund_order_preview(&tampered, true, 201)
            .is_err()
    );
    assert!(
        ledger
            .finish_fund_order_preview(&actual, true, 400001)
            .is_err()
    );
    ledger
        .finish_fund_order_preview(&actual, true, 201)
        .unwrap();
    assert!(
        ledger
            .finish_fund_order_preview(&actual, true, 202)
            .is_err()
    );
    let view = ledger.fund_order_view(203).unwrap();
    let FundPositionProjectionResult::Ready { projection } = &view.rows[0].projection else {
        panic!("{:?}", view.rows[0].projection)
    };
    assert_eq!(projection.confirmed_shares.to_string(), "10");
    assert_eq!(
        view.rows[0].reconciliation.result,
        FundReconciliation::Matched
    );
    assert_eq!(
        serde_json::to_value(&ledger.fund_view().unwrap().files[0].receipt).unwrap(),
        serde_json::json!(old)
    );
    let mut redeem = draft.clone();
    redeem.kind = FundOrderKind::Redeem;
    redeem.amount = None;
    redeem.shares = Some("1".parse().unwrap());
    redeem.order_ms = 141;
    let pv = ledger.prepare_fund_order(redeem, 204).unwrap();
    let redeem_id = pv.id().to_string();
    ledger.finish_fund_order_preview(&pv, true, 205).unwrap();
    let f = ledger
        .archive_fund_confirmation(
            &redeem_id,
            "redeem.json".into(),
            wire(&redeem_id, "1", "2", 146, 142, "confirmed"),
            true,
            206,
        )
        .unwrap();
    let pv = ledger.prepare_fund_confirmation(&f.id, 207).unwrap();
    ledger.finish_fund_order_preview(&pv, true, 208).unwrap();
    let view = ledger.fund_order_view(209).unwrap();
    let holdings = serde_json::to_value(&view).unwrap()["holdings"].clone();
    assert_eq!(holdings.as_array().map(Vec::len), Some(1), "two requests for the same precise holding must read as one holding");
    assert_eq!(holdings[0]["projection"]["projection"]["confirmed_shares"], "9");
    assert_eq!(holdings[0]["currency"], "CNY");
    assert_eq!(holdings[0]["fund_code"], "SYNFUND");
    assert_eq!(holdings[0]["account_label"], "历史逻辑槽：账户归属待核实");
    assert!(holdings[0]["fund_name"].is_null());
    assert_eq!(holdings[0]["pending_orders"], 0);
    assert_eq!(holdings[0]["orders"].as_array().map(Vec::len), Some(2));
    if let Ok(path) = std::env::var("NANFENG_FUND_HOLDINGS_STORAGE_SNAPSHOT") {
        std::fs::write(path, serde_json::to_vec(&serde_json::json!({"pending":pending,"confirmed":view})).unwrap()).unwrap();
    }
    let FundPositionProjectionResult::Ready { projection } = &view.rows[0].projection else {
        panic!("not ready")
    };
    assert_eq!(projection.confirmed_shares.to_string(), "9");
    assert!(matches!(
        view.rows[0].reconciliation.result,
        FundReconciliation::Difference { shares: true, .. }
    ));
    let stale = ledger.prepare_fund_order(draft.clone(), 210).unwrap();
    ledger
        .configure_fund(
            FundPlatform::Southern,
            false,
            "disable local test".into(),
            true,
            211,
        )
        .unwrap();
    assert!(ledger.finish_fund_order_preview(&stale, true, 212).is_err());
    assert!(ledger.prepare_fund_order(draft, 213).is_err());
    let active = ledger
        .configure_fund(
            FundPlatform::Southern,
            true,
            "reenable synthetic".into(),
            true,
            214,
        )
        .unwrap();
    let conflict=ledger.archive_fund(&active.id,"conflicting.json".into(),br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"11","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic conflicting statement"}"#.to_vec(),true,215).unwrap();
    ledger
        .confirm_fund(&conflict.id, &conflict.raw_sha256, true, 216)
        .unwrap();
    let mut conflict_draft = match &stale {
        Preview::Candidate(c) => c.draft.clone(),
        _ => unreachable!(),
    };
    conflict_draft.statement_id = conflict.id;
    assert!(ledger.prepare_fund_order(conflict_draft, 217).is_err());
    let before = serde_json::to_value(ledger.fund_order_view(220).unwrap()).unwrap();
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        230,
    )
    .unwrap();
    let (copy, workspace) = pending
        .confirm(&pv.token, &grant, keys.clone(), 231)
        .unwrap();
    drop(copy);
    let mut copy =
        financial_recovery::open(&recovered, &workspace.id, &grant, keys.clone(), 232).unwrap();
    assert_eq!(
        before,
        serde_json::to_value(copy.fund_order_view(220).unwrap()).unwrap()
    );
    drop(copy);
    drop(ledger);
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys).unwrap();
    for table in ["cash_events", "trade_executions"] {
        assert_eq!(
            vault
                .database()
                .read(
                    |cn| cn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                        .get::<_, i64>(0))
                )
                .unwrap(),
            0
        );
    }
    let _ = std::mem::size_of::<Preview>();
}

#[path = "../../core/tests/support/research_fixture.rs"]
mod identity_research_fixture;
#[path = "research_questions/contract.rs"]
mod research_questions_tests;
#[test]
fn human_url_original_and_manual_evidence_are_saved_without_auto_publication() {
    use identity_research_fixture as f;
    use nanfeng_core::research::*;
    use nanfeng_storage::{identity_research::Selection, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let security = ledger.securities().unwrap().remove(0);
    let scope = ResearchScope { owner: owner.user_id.clone(), catalog: security.catalog, entity: security.instrument };
    let source = SourceReference::Url("https://example.test/original-filing".into());
    let mut original = f::original();
    original.scope = scope.clone();
    original.canonical_source = source.clone();
    original.document = "Synthetic filing line.\n".repeat(1_200).into_bytes();
    original.document_sha256 = bytes_hash(&original.document);
    assert!(original.document.len() > 16_384);
    assert!(ledger.research_save(&ResearchFact::Original(original.clone()), false, 40).is_err());
    ledger.research_save(&ResearchFact::Original(original.clone()), true, 40).unwrap();
    let mut evidence = f::evidence(20);
    evidence.scope = scope.clone();
    evidence.source = source;
    evidence.published_ms = original.published_ms;
    evidence.document = original.document.clone();
    evidence.document_sha256 = original.document_sha256.clone();
    ledger.research_save(&ResearchFact::Evidence(evidence.clone()), true, 40).unwrap();
    let selection = Selection { catalog: scope.catalog.clone(), entity: scope.entity.clone(), thesis_id: f::id(31), branch: "main".into() };
    let view = ledger.research_view(&selection, 41).unwrap();
    assert_eq!(view.facts, vec![ResearchFact::Original(original.clone()), ResearchFact::Evidence(evidence.clone())]);
    assert!(view.report.publications.is_empty());
    drop(ledger);
    let grant = cache.save_verified(&owner, "reopen", &session(&owner)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.research_view(&selection, 41).unwrap().facts, view.facts);
}
#[test]
fn identity_research_human_preview_history_backup_and_foreign_inputs() {
    use identity_research_fixture as f;
    use nanfeng_core::research::*;
    use nanfeng_storage::{
        financial_recovery,
        identity_research::{ComparisonSelection, Selection},
        ledger_workflow::Ledger,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let security = ledger.securities().unwrap().remove(0);
    let scope = ResearchScope {
        owner: p.user_id.clone(),
        catalog: security.catalog,
        entity: security.instrument,
    };
    let selection = Selection {
        catalog: scope.catalog.clone(),
        entity: scope.entity.clone(),
        thesis_id: f::id(31),
        branch: "base".into(),
    };
    let heads = parent.join(p.key()).join("heads");
    let count_heads = || std::fs::read_dir(&heads).unwrap().count();
    let head_count = count_heads();
    assert!(
        ledger
            .research_view(&selection, 19)
            .unwrap()
            .facts
            .is_empty()
    );
    assert!(
        ledger
            .research_view(&selection, 19)
            .unwrap()
            .report
            .publications
            .is_empty()
    );
    assert_eq!(count_heads(), head_count);
    let mut o = f::original();
    o.scope = scope.clone();
    assert!(
        ledger
            .research_save(&ResearchFact::Original(o.clone()), false, 100)
            .is_err()
    );
    let mut foreign = o.clone();
    foreign.scope.owner = f::id(909);
    assert!(
        ledger
            .research_save(&ResearchFact::Original(foreign), true, 100)
            .is_err()
    );
    let mut tampered = o.clone();
    tampered.document.push(0);
    assert!(
        ledger
            .research_save(&ResearchFact::Original(tampered), true, 100)
            .is_err()
    );
    ledger
        .research_save(&ResearchFact::Original(o.clone()), true, 100)
        .unwrap();
    ledger
        .research_save(&ResearchFact::Original(o.clone()), true, 100)
        .unwrap();
    let mut e = f::evidence(20);
    e.scope = scope.clone();
    e.source = SourceReference::Archive("synthetic-excerpt".into());
    ledger
        .research_save(&ResearchFact::Evidence(e.clone()), true, 100)
        .unwrap();
    let mut c = f::candidate(&e);
    c.scope = scope.clone();
    c.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    let mut ai = c.clone();
    ai.author = f::ai();
    assert!(
        ledger
            .research_save(&ResearchFact::Candidate(ai), true, 100)
            .is_err()
    );
    ledger
        .research_save(&ResearchFact::Candidate(c.clone()), true, 100)
        .unwrap();
    assert!(
        ledger
            .research_decision(&c.id, DecisionStage::Plan, "reason", "context", true, 100)
            .is_err()
    );
    let stale = ledger.research_prepare(&c.id, "review", 100).unwrap();
    assert!(ledger.research_publish(&stale, false, 101).is_err());
    assert!(ledger.research_publish(&stale, true, 300101).is_err());
    assert!(ledger.research_publish(&stale, true, 99).is_err());
    let mut late = e.clone();
    late.id = f::id(21);
    late.collected_ms = 101;
    late.supersedes = Some(e.id.clone());
    late.title = "新证据".into();
    ledger
        .research_save(&ResearchFact::Evidence(late.clone()), true, 102)
        .unwrap();
    assert!(ledger.research_publish(&stale, true, 103).is_err());
    let preview = ledger.research_prepare(&c.id, "review again", 104).unwrap();
    let publication = ledger.research_publish(&preview, true, 105).unwrap();
    let receipt = ledger.research_view(&selection, 105).unwrap();
    assert_eq!(receipt.evidence_fingerprints[&e.id], fingerprint(&e));
    assert_eq!(receipt.publication_fingerprints[&publication.id], fingerprint(&publication));
    let reordered = serde_json::to_value(&e).unwrap();
    assert_ne!(fingerprint(&reordered), receipt.evidence_fingerprints[&e.id], "Value key ordering must not be used for typed evidence anchors");
    assert_eq!(
        ledger.research_publish(&preview, true, 106).unwrap(),
        publication
    );
    assert!(ledger.research_prepare(&c.id, "duplicate", 107).is_err());
    let d = ledger
        .research_decision(
            &publication.id,
            DecisionStage::Decision,
            "reason",
            "declared synthetic context",
            true,
            108,
        )
        .unwrap();
    let mut bull = c.clone();
    bull.id = f::id(32);
    bull.branch = "bull".into();
    bull.title = "合成乐观研究候选".into();
    bull.body = "乐观路径仍须以原冻结证据核对。".into();
    bull.assumptions = vec!["增长兑现".into()];
    bull.created_ms = 109;
    ledger
        .research_save(&ResearchFact::Candidate(bull.clone()), true, 109)
        .unwrap();
    let bull_preview = ledger.research_prepare(&bull.id, "冻结乐观分支", 110).unwrap();
    let bull_publication = ledger.research_publish(&bull_preview, true, 111).unwrap();
    let comparison_selection = ComparisonSelection {
        left: selection.clone(),
        right: Selection {
            branch: "bull".into(),
            ..selection.clone()
        },
    };
    let expected_comparison = ledger
        .research_compare(&comparison_selection, 111)
        .unwrap();
    assert_eq!(expected_comparison.left.id, publication.id);
    assert_eq!(expected_comparison.right.id, bull_publication.id);
    assert_eq!(
        expected_comparison.differences.right_only_assumptions,
        vec!["增长兑现"]
    );
    assert!(
        ledger
            .research_decision(
                &publication.id,
                DecisionStage::ExecutionFact,
                "reason",
                "context",
                true,
                109
            )
            .is_err()
    );
    let before = ledger.research_view(&selection, 110).unwrap();
    assert_eq!(before.report.decisions, vec![d]);
    assert_eq!(before.report.latest_publication, Some(publication.clone()));
    let mut newer = late;
    newer.id = f::id(22);
    newer.supersedes = Some(f::id(21));
    newer.collected_ms = 111;
    newer.title = "另一次反证".into();
    ledger
        .research_save(&ResearchFact::Evidence(newer.clone()), true, 112)
        .unwrap();
    let after = ledger.research_view(&selection, 113).unwrap();
    assert_eq!(after.report.latest_publication, Some(publication));
    assert!(after.report.pending_evidence_ids.contains(&newer.id));
    let backup = ledger.backup_finance(&root.path().join("backups")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let mut post_backup = newer.clone();
    post_backup.id = f::id(23);
    post_backup.supersedes = Some(newer.id.clone());
    post_backup.collected_ms = 114;
    ledger.research_save(&ResearchFact::Evidence(post_backup), true, 114).unwrap();
    assert_eq!(ledger.research_view(&selection, 114).unwrap().facts.len(), after.facts.len() + 1);
    let recovered = root.path().join("recovered");
    let (pending, pv) = financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        114,
    )
    .unwrap();
    let mut counts = [0u64; 5];
    for fact in &after.facts {
        counts[match fact {
            ResearchFact::Original(_) => 0,
            ResearchFact::Evidence(_) => 1,
            ResearchFact::Candidate(_) => 2,
            ResearchFact::Publication(_) => 3,
            ResearchFact::Decision(_) => 4,
        }] += 1;
    }
    assert_eq!(
        [pv.research.research_originals, pv.research.research_evidence,
         pv.research.research_candidates, pv.research.research_publications,
         pv.research.research_decisions], counts,
        "preflight research counts must come from the chosen verified backup",
    );
    assert_eq!(pv.research.research_report_caches, 0, "pure view reads create no persisted report cache");
    assert!(ledger.recovery_research_summary().is_err(), "active library must not masquerade as restored research");
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), 115)
        .unwrap();
    assert_eq!(copy.recovery_research_summary().unwrap(), pv.research);
    assert_eq!(
        copy.research_view(&selection, 113).unwrap().facts,
        after.facts
    );
    assert_eq!(
        copy.research_compare(&comparison_selection, 111).unwrap(),
        expected_comparison
    );
    assert!(
        copy.research_save(&ResearchFact::Original(o.clone()), true, 116)
            .unwrap_err()
            .contains("只读")
    );
    assert!(
        copy.research_prepare(&c.id, "deny", 116)
            .unwrap_err()
            .contains("只读")
    );
    assert!(
        copy.research_publish(&preview, true, 116)
            .unwrap_err()
            .contains("只读")
    );
    assert!(
        copy.research_decision(
            &preview.publication.id,
            DecisionStage::Plan,
            "deny",
            "deny",
            true,
            116
        )
        .unwrap_err()
        .contains("只读")
    );
    // A real second identity cannot reuse the first identity's frozen approval.
    let p2 = profile("22222222222222222222222222222222");
    let g2 = cache.save_verified(&p2, "fixture2", &session(&p2)).unwrap();
    let mut other = Ledger::open_identity(&parent, keys, &g2).unwrap();
    assert!(other.research_publish(&preview, true, 116).is_err());
    assert!(
        other
            .research_save(&ResearchFact::Original(o), true, 116)
            .is_err()
    );
}

#[test]
fn pdf_archive_requires_current_owner_and_explicit_permission_and_reopens_complete_envelope() {
    use identity_research_fixture as f;
    use nanfeng_core::research::*;
    use nanfeng_storage::{identity_research::Selection, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "pdf-fixture", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let security = ledger.securities().unwrap().remove(0);
    let scope = ResearchScope { owner: owner.user_id.clone(), catalog: security.catalog, entity: security.instrument };
    let selection = Selection { catalog: scope.catalog.clone(), entity: scope.entity.clone(), thesis_id: f::id(31), branch: "main".into() };
    let mut original = f::original();original.scope = scope.clone();
    original.canonical_source = SourceReference::Archive("synthetic PDF integrity envelope; parser tested separately".into());
    original.document = b"%PDF-1.4\nsynthetic storage envelope, not a parser fixture".to_vec();
    original.document_sha256 = bytes_hash(&original.document);
    original.archive_extraction = Some(ArchiveExtraction {
        format: "pdf".into(), parser_version: "pdf-basic-pages-v1".into(), text: "Alpha\nBeta".into(), text_sha256: bytes_hash(b"Alpha\nBeta"), paragraphs: vec![],
        pages: vec![ArchiveParagraph { number: 1, byte_start: 0, byte_end: 5 }, ArchiveParagraph { number: 2, byte_start: 6, byte_end: 10 }], image_ocr:None, pdf_scan:None,
    });
    let heads = parent.join(owner.key()).join("heads");let before = std::fs::read_dir(&heads).unwrap().count();
    let mut foreign = original.clone();foreign.scope.owner = f::id(909);
    assert!(ledger.research_save(&ResearchFact::Original(foreign), true, 40).unwrap_err().contains("当前身份"));
    assert!(ledger.research_save(&ResearchFact::Original(original.clone()), false, 40).is_err());
    assert!(ledger.research_view(&selection, 41).unwrap().facts.is_empty());
    assert_eq!(std::fs::read_dir(&heads).unwrap().count(), before, "denied saves create no encrypted head");
    ledger.research_save(&ResearchFact::Original(original.clone()), true, 40).unwrap();
    let expected = vec![ResearchFact::Original(original)];assert_eq!(ledger.research_view(&selection, 41).unwrap().facts, expected);
    drop(ledger);let grant = cache.save_verified(&owner, "pdf-reopen", &session(&owner)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.research_view(&selection, 41).unwrap().facts, expected);
}

#[path = "../../core/tests/support/valuation_fixture.rs"]
mod identity_valuation_fixture;
#[test]
fn identity_valuation_publication_observation_tokens_and_recovery() {
    use identity_research_fixture as rf;
    use identity_valuation_fixture as vf;
    use nanfeng_core::{
        market_intake::{Coverage, DataKind, Permission, SourceContract},
        research::*,
        trade_executions::TradeSide,
        valuation::{
            Applicability, CalculationStatus, OpportunityPortfolioSource, OpportunityStatus,
            ValuationFact, VersionAnchor,
        },
    };
    use nanfeng_storage::{
        financial_recovery,
        identity_valuation::{ConcentrationMapping, Selection},
        ledger_workflow::Ledger,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let sec = l.securities().unwrap().remove(0);
    let scope = ResearchScope {
        owner: p.user_id.clone(),
        catalog: sec.catalog,
        entity: sec.instrument,
    };
    let selection = Selection {
        catalog: scope.catalog.clone(),
        entity: scope.entity.clone(),
    };
    assert!(l.valuation_view(&selection, 19).unwrap().facts.is_empty());
    let mut original = rf::original();
    original.scope = scope.clone();
    l.research_save(&ResearchFact::Original(original), true, 20)
        .unwrap();
    let mut e = rf::evidence(20);
    e.scope = scope.clone();
    e.source = SourceReference::Archive("synthetic".into());
    l.research_save(&ResearchFact::Evidence(e.clone()), true, 30)
        .unwrap();
    let mut thesis = rf::candidate(&e);
    thesis.scope = scope.clone();
    thesis.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    l.research_save(&ResearchFact::Candidate(thesis.clone()), true, 40)
        .unwrap();
    let preview = l.research_prepare(&thesis.id, "human", 50).unwrap();
    let thesis = l.research_publish(&preview, true, 51).unwrap();
    let receipt = l.valuation_view(&selection, 51).unwrap();
    assert_eq!(receipt.thesis_fingerprints[&thesis.id], fingerprint(&thesis));
    assert_eq!(receipt.evidence_fingerprints[&e.id], fingerprint(&e));
    let mut c = vf::candidate();
    c.scope = scope.clone();
    c.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    c.thesis = VersionAnchor {
        id: thesis.id.clone(),
        fingerprint: fingerprint(&thesis),
    };
    c.financial_evidence = vec![rf::anchor(&e)];
    let mut wrong_anchor = c.clone();
    wrong_anchor.thesis.fingerprint = fingerprint(&serde_json::to_value(&thesis).unwrap());
    assert_ne!(wrong_anchor.thesis.fingerprint, receipt.thesis_fingerprints[&thesis.id]);
    assert!(l.valuation_candidate(&wrong_anchor, true, 60).is_err());
    assert!(l.valuation_candidate(&c, false, 60).is_err());
    let mut ai = c.clone();
    ai.author = rf::ai();
    assert!(l.valuation_candidate(&ai, true, 60).is_err());
    let mut foreign = c.clone();
    foreign.scope.owner = rf::id(909);
    assert!(l.valuation_candidate(&foreign, true, 60).is_err());
    for (n, app, missing) in [
        (8100, Applicability::Unknown, false),
        (8101, Applicability::FinancialBusiness, false),
        (8102, Applicability::NormalizedPositiveNonFinancial, true),
    ] {
        let mut u = c.clone();
        u.id = rf::id(n);
        u.valuation_id = rf::id(n + 100);
        u.applicability = app;
        if missing {
            u.basic_shares = None
        }
        assert!(matches!(
            l.valuation_candidate(&u, true, 60).unwrap().status,
            CalculationStatus::Unknown(_)
        ));
        assert!(l.valuation_prepare(&u.id, "deny", 61).is_err());
    }
    let calc = l.valuation_candidate(&c, true, 60).unwrap();
    assert!(matches!(calc.status, CalculationStatus::Computed(_)));
    assert_eq!(l.valuation_candidate(&c, true, 60).unwrap(), calc);
    let stale = l.valuation_prepare(&c.id, "human", 70).unwrap();
    assert!(l.valuation_publish(&stale, false, 71).is_err());
    assert!(l.valuation_publish(&stale, true, 300071).is_err());
    let mut changed = c.clone();
    changed.id = rf::id(8200);
    changed.valuation_id = rf::id(8201);
    changed.created_ms = 65;
    l.valuation_candidate(&changed, true, 71).unwrap();
    assert!(l.valuation_publish(&stale, true, 71).is_err());
    let stale = l.valuation_prepare(&c.id, "human", 72).unwrap();
    let mut late = e.clone();
    late.id = rf::id(21);
    late.collected_ms = 66;
    late.supersedes = Some(e.id.clone());
    l.research_save(&ResearchFact::Evidence(late), true, 72)
        .unwrap();
    assert!(l.valuation_publish(&stale, true, 73).is_err());
    let preview = l.valuation_prepare(&c.id, "human", 74).unwrap();
    let published = l.valuation_publish(&preview, true, 75).unwrap();
    assert_eq!(l.valuation_publish(&preview, true, 76).unwrap(), published);
    assert!(l.valuation_prepare(&c.id, "duplicate", 77).is_err());
    let mut o = vf::observation();
    o.scope = scope.clone();
    o.recorded_by = p.user_id.clone();
    o.valuation = VersionAnchor {
        id: published.id.clone(),
        fingerprint: fingerprint(&published),
    };
    o.price_evidence = Some(rf::anchor(&e));
    let account = l
        .preview(
            nanfeng_storage::ledger_workflow::Input::Account {
                label: "source-bound opportunity".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 1,
                evidence: "synthetic source-bound opportunity".into(),
            },
            76,
        )
        .unwrap();
    let account = l.confirm(&account.token, 77).unwrap().result.account.id;
    let trade = l
        .preview_mapped(
            nanfeng_storage::ledger_workflow::Input::Trade {
                account: account.clone(),
                side: TradeSide::Buy,
                quantity: "2".parse().unwrap(),
                price: "10".parse().unwrap(),
                fee: "0".parse().unwrap(),
                tax: "0".parse().unwrap(),
                trade_ms: 2,
                settlement_ms: 2,
                evidence: "synthetic source-bound opportunity".into(),
            },
            78,
            None,
            Some(sec.listing.clone()),
        )
        .unwrap();
    l.confirm(&trade.token, 79).unwrap();
    let quote = SourceContract {
        name: "synthetic source-bound opportunity".into(),
        version: "1".into(),
        kind: DataKind::Quote,
        permission: Permission::LocalUseDeclared,
        allows_cache: true,
        allows_display: true,
        coverage: Coverage::Partial,
        from_ms: 1,
        to_ms: 1000,
        delay_ms: Some(0),
    };
    let quote_record = l.archive_market_file(
        &sec.listing,
        480,
        "1970-01-01".into(),
        quote.clone(),
        br#"{"kind":"quote","effective_ms":2,"price":"10","status":"derived_estimate","interval":"tick"}"#.to_vec(),
        80,
    )
    .unwrap();
    assert!(quote_record.issues.is_empty(), "{:?}", quote_record.issues);
    let mut market_session = quote;
    market_session.kind = DataKind::Session;
    market_session.coverage = Coverage::Complete;
    let session_record = l
        .archive_market_file(
            &sec.listing,
            480,
            "1970-01-01".into(),
            market_session,
            br#"{"kind":"session","effective_ms":2,"status":"trading"}"#.to_vec(),
            81,
        )
        .unwrap();
    assert!(
        session_record.issues.is_empty(),
        "{:?}",
        session_record.issues
    );
    let summary_query = nanfeng_storage::financial_summary::Query {
        currency: "USD".into(),
        at_ms: 80,
        known_ms: 82,
        market_offset: 480,
        market_max_age: 1000,
        fx_max_age: 1000,
        valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,
        fund_scope: None,
    };
    let summary = l.reporting_summary(&summary_query).unwrap();
    let frozen_summary = l
        .freeze_summary(&summary_query, &summary.fingerprint, 83)
        .unwrap();
    let mut source_observation = o.clone();
    source_observation.id = rf::id(8197);
    source_observation.recorded_ms = 84;
    source_observation.observed_ms = 80;
    source_observation.valid_until_ms = 100;
    source_observation.investable_cash = None;
    source_observation.portfolio_value = None;
    source_observation.position_value = None;
    source_observation.concentration_value = None;
    let mut backdated_source = source_observation.clone();
    backdated_source.recorded_ms = 82;
    assert!(
        l.valuation_observation_from_summary_prepare(&backdated_source, &frozen_summary.id, 84)
            .is_err(),
        "an observation cannot predate the creation of its frozen portfolio source"
    );
    backdated_source.recorded_ms = 83;
    assert!(
        l.valuation_observation_from_summary_prepare(&backdated_source, &frozen_summary.id, 83)
            .is_ok(),
        "a source formed at exactly the observation record time is available"
    );
    let source_preview = l
        .valuation_observation_from_summary_prepare(&source_observation, &frozen_summary.id, 84)
        .unwrap();
    assert_eq!(
        source_preview
            .observation
            .portfolio_source
            .as_ref()
            .unwrap()
            .summary_id,
        frozen_summary.id
    );
    assert_eq!(
        source_preview
            .observation
            .portfolio_source
            .as_ref()
            .unwrap()
            .position_value
            .to_string(),
        "20"
    );
    let concentrated_preview = l
        .valuation_observation_from_summary_concentration_prepare(
            &source_observation,
            &frozen_summary.id,
            vec![ConcentrationMapping {
                catalog: scope.catalog.clone(),
                entity: scope.entity.clone(),
                category: "synthetic-category-a".into(),
            }],
            84,
        )
        .unwrap();
    let mut altered_source_preview = source_preview.clone();
    let mut backdated_preview = source_preview.clone();
    backdated_preview.observation.recorded_ms = 82;
    backdated_preview.report.observation = backdated_preview.observation.clone();
    assert!(
        l.valuation_observation_confirm(&backdated_preview, true, 84)
            .unwrap_err()
            .contains("尚未形成")
    );
    altered_source_preview
        .observation
        .portfolio_source
        .as_mut()
        .unwrap()
        .investable_cash = vf::d("981");
    altered_source_preview.report.observation = altered_source_preview.observation.clone();
    assert!(
        l.valuation_observation_confirm(&altered_source_preview, true, 84)
            .is_err(),
        "confirmation must reject a modified source amount before writing an observation"
    );
    let mut substituted_source_preview = source_preview.clone();
    substituted_source_preview.observation.portfolio_source = None;
    substituted_source_preview.observation.investable_cash = Some(vf::d("981"));
    substituted_source_preview.observation.portfolio_value = Some(vf::d("1000"));
    substituted_source_preview.observation.position_value = Some(vf::d("20"));
    substituted_source_preview.observation.concentration_value = Some(vf::d("20"));
    assert!(
        l.valuation_observation_confirm(&substituted_source_preview, true, 84)
            .is_err(),
        "confirmation must not substitute manual amounts for a source-bound reviewed observation"
    );
    for case in 0..5 {
        let mut tampered = concentrated_preview.clone();
        let source = tampered.observation.portfolio_source.as_mut().unwrap();
        match case {
            0 => source.summary_id = rf::id(8188),
            1 => source.summary_fingerprint = "f".repeat(64),
            2 => source.position_value = vf::d("19"),
            3 => source.concentration_source.as_mut().unwrap().category_value = vf::d("19"),
            _ => {
                source.concentration_source.as_mut().unwrap().mappings[0].position_value =
                    vf::d("19")
            }
        }
        tampered.report.observation = tampered.observation.clone();
        assert!(
            l.valuation_observation_confirm(&tampered, true, 84)
                .is_err(),
            "forged source case {case}"
        );
    }
    assert!(
        l.valuation_view(&selection, 84).unwrap().reports.is_empty(),
        "all rejected previews leave history unchanged"
    );
    let concentration = concentrated_preview
        .observation
        .portfolio_source
        .as_ref()
        .unwrap()
        .concentration_source
        .as_ref()
        .unwrap();
    assert_eq!(concentration.category, "synthetic-category-a");
    assert_eq!(concentration.category_value.to_string(), "20");
    assert!(
        l.valuation_observation_from_summary_concentration_prepare(
            &source_observation,
            &frozen_summary.id,
            vec![],
            84,
        )
        .is_err()
    );
    assert!(
        l.valuation_observation_from_summary_concentration_prepare(
            &source_observation,
            &frozen_summary.id,
            vec![ConcentrationMapping {
                catalog: rf::id(8196),
                entity: rf::id(8195),
                category: "synthetic-category-a".into(),
            }],
            84,
        )
        .is_err()
    );
    let mut forged_source = o.clone();
    forged_source.id = rf::id(8199);
    forged_source.investable_cash = None;
    forged_source.portfolio_value = None;
    forged_source.position_value = None;
    forged_source.concentration_value = None;
    forged_source.portfolio_source = Some(OpportunityPortfolioSource {
        version: "opportunity-portfolio-source-v1".into(),
        summary_id: rf::id(8198),
        summary_fingerprint: "a".repeat(64),
        as_of_ms: forged_source.observed_ms,
        report_currency: "USD".into(),
        investable_cash: vf::d("300"),
        portfolio_value: vf::d("1000"),
        position_value: vf::d("50"),
        position_projection_fingerprint: "b".repeat(64),
        market_input_fingerprint: "c".repeat(64),
        concentration_source: None,
    });
    assert!(l.valuation_observation_prepare(&forged_source, 80).is_err());
    let op = l.valuation_observation_prepare(&o, 80).unwrap();
    assert_eq!(op.report.status, OpportunityStatus::ReadyForReview);
    assert!(l.valuation_observation_confirm(&op, false, 81).is_err());
    assert!(l.valuation_observation_confirm(&op, true, 300081).is_err());
    assert_eq!(l.valuation_view(&selection, 80).unwrap().reports.len(), 0);
    changed.id = rf::id(8202);
    changed.valuation_id = rf::id(8203);
    changed.created_ms = 79;
    l.valuation_candidate(&changed, true, 81).unwrap();
    assert!(l.valuation_observation_confirm(&op, true, 82).is_err());
    let op = l.valuation_observation_prepare(&o, 83).unwrap();
    l.valuation_observation_confirm(&op, true, 84).unwrap();
    l.valuation_observation_confirm(&op, true, 85).unwrap();
    assert!(l.valuation_observation_prepare(&o, 86).is_err());
    assert_eq!(
        l.valuation_view(&selection, 86).unwrap().reports[0].status,
        OpportunityStatus::ReadyForReview
    );
    let priced = l.valuation_view(&selection, 86).unwrap();
    assert_eq!(priced.price_comparisons[0].observation_id, o.id);
    assert!(matches!(
        priced.price_comparisons[0].status,
        nanfeng_core::valuation::PriceComparisonStatus::Computed(_)
    ));
    let mut missing = o.clone();
    missing.id = rf::id(8300);
    missing.price = None;
    missing.recorded_ms = 87;
    missing.observed_ms = 87;
    let mp = l.valuation_observation_prepare(&missing, 87).unwrap();
    assert_eq!(mp.report.status, OpportunityStatus::Unknown);
    l.valuation_observation_confirm(&mp, true, 88).unwrap();
    let mut risk = o.clone();
    risk.id = rf::id(8301);
    risk.investable_cash = Some(vf::d("0"));
    risk.recorded_ms = 89;
    risk.observed_ms = 89;
    let rp = l.valuation_observation_prepare(&risk, 89).unwrap();
    assert_eq!(rp.report.status, OpportunityStatus::Risk);
    l.valuation_observation_confirm(&rp, true, 90).unwrap();
    let mut source_confirmation_observation = source_observation.clone();
    source_confirmation_observation.recorded_ms = 91;
    let source_confirmation = l
        .valuation_observation_from_summary_concentration_prepare(
            &source_confirmation_observation,
            &frozen_summary.id,
            vec![ConcentrationMapping {
                catalog: scope.catalog.clone(),
                entity: scope.entity.clone(),
                category: "synthetic-category-a".into(),
            }],
            91,
        )
        .unwrap();
    // A later-recorded trade, even with an old trade date, cannot enter the frozen source prefix.
    let late_trade = l
        .preview_mapped(
            nanfeng_storage::ledger_workflow::Input::Trade {
                account: account.clone(),
                side: TradeSide::Buy,
                quantity: vf::d("1"),
                price: vf::d("12"),
                fee: vf::d("0"),
                tax: vf::d("0"),
                trade_ms: 2,
                settlement_ms: 2,
                evidence: "synthetic late arrival after opportunity preview".into(),
            },
            91,
            None,
            Some(sec.listing.clone()),
        )
        .unwrap();
    l.confirm(&late_trade.token, 91).unwrap();
    l.valuation_observation_confirm(&source_confirmation, true, 91)
        .unwrap();
    let before = l.valuation_view(&selection, 91).unwrap();
    assert_eq!(before.reports[0].status, OpportunityStatus::Review);
    assert!(before.facts.iter().any(|fact| {
        matches!(
            fact,
            ValuationFact::Observation(observation)
                if observation.id == source_confirmation_observation.id
                    && observation
                        .portfolio_source
                        .as_ref()
                        .is_some_and(|source| {
                            source.summary_id == frozen_summary.id
                                && source
                                    .concentration_source
                                    .as_ref()
                                    .is_some_and(|concentration| {
                                        concentration.category_value.to_string() == "20"
                                    })
                        })
        )
    }));
    assert_eq!(
        before
            .facts
            .iter()
            .filter(|f| matches!(f, ValuationFact::Publication(_)))
            .count(),
        1
    );
    let backup = l.backup_finance(&root.path().join("backups")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        92,
    )
    .unwrap();
    let (mut copy, recovered_workspace) = pending
        .confirm(&pv.token, &grant, keys.clone(), 93)
        .unwrap();
    assert_eq!(
        copy.valuation_view(&selection, 91).unwrap().facts,
        before.facts
    );
    assert_eq!(
        copy.valuation_view(&selection, 91)
            .unwrap()
            .price_comparisons,
        before.price_comparisons
    );
    assert!(
        copy.valuation_candidate(&c, true, 94)
            .unwrap_err()
            .contains("只读")
    );
    assert!(
        copy.valuation_prepare(&c.id, "deny", 94)
            .unwrap_err()
            .contains("只读")
    );
    assert!(
        copy.valuation_publish(&preview, true, 94)
            .unwrap_err()
            .contains("只读")
    );
    assert!(
        copy.valuation_observation_prepare(&o, 94)
            .unwrap_err()
            .contains("只读")
    );
    assert!(
        copy.valuation_observation_confirm(&op, true, 94)
            .unwrap_err()
            .contains("只读")
    );
    let p2 = profile("22222222222222222222222222222222");
    let g2 = cache
        .save_verified(&p2, "synthetic2", &session(&p2))
        .unwrap();
    let mut other = Ledger::open_identity(&parent, keys.clone(), &g2).unwrap();
    assert!(other.valuation_publish(&preview, true, 95).is_err());
    assert!(other.valuation_observation_confirm(&op, true, 95).is_err());
    assert!(other.valuation_candidate(&c, true, 95).is_err());
    drop(copy);
    drop(l);
    // Simulate an old writer's validly encoded but false source amount, only in this temp vault.
    // Keep the immutable triggers, metadata and content hash valid: this is not a hash-corruption test.
    let mut historical = source_confirmation.observation.clone();
    historical.id = rf::id(8399);
    historical.recorded_ms = 95;
    historical
        .portfolio_source
        .as_mut()
        .unwrap()
        .investable_cash = vf::d("981");
    let fact = ValuationFact::Observation(historical);
    let encoded = serde_json::to_vec(&fact).unwrap();
    let mut raw =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    raw.database().write(|tx|tx.execute(
        "INSERT INTO valuation_facts(id,kind,owner,catalog,entity,recorded_ms,dedup_key,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        rusqlite::params![fact.id(),fact.kind(),fact.scope().owner,fact.scope().catalog,fact.scope().entity,fact.recorded_ms(),fact.dedup_key(),encoded,bytes_hash(&encoded)],
    )).unwrap();
    drop(raw);
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert!(
        reopened.valuation_view(&selection, 96).is_err(),
        "historical source mismatch must fail read despite a valid content hash"
    );
    assert!(
        reopened
            .backup_finance(&root.path().join("invalid-backup"))
            .is_err(),
        "unverified historical source must not enter a financial backup"
    );
    // The same source proof is required when opening an already restored read-only workspace.
    let mut raw_recovered = nanfeng_storage::managed::ManagedVault::open(
        std::path::Path::new(&recovered_workspace.location),
        keys.clone(),
    )
    .unwrap();
    raw_recovered.database().write(|tx|tx.execute(
        "INSERT INTO valuation_facts(id,kind,owner,catalog,entity,recorded_ms,dedup_key,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        rusqlite::params![fact.id(),fact.kind(),fact.scope().owner,fact.scope().catalog,fact.scope().entity,fact.recorded_ms(),fact.dedup_key(),encoded,bytes_hash(&encoded)],
    )).unwrap();
    drop(raw_recovered);
    assert!(
        financial_recovery::open(&recovered, &recovered_workspace.id, &grant, keys, 96).is_err(),
        "a restored workspace with a false source amount must not become readable"
    );
}

#[test]
fn identity_ai_frozen_routes_unknown_cost_retry_review_and_recovery() {
    use identity_research_fixture as rf;
    use identity_valuation_fixture as vf;
    use nanfeng_core::{
        ai_routing::{DisplayModel, Mode, Risk},
        ai_workflow::*,
        research::*,
        valuation::VersionAnchor,
    };
    use nanfeng_storage::{
        financial_recovery,
        identity_ai::{Command as C, UnknownResultCause},
        ledger_workflow::Ledger,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let sec = l.securities().unwrap().remove(0);
    let scope = ResearchScope {
        owner: p.user_id.clone(),
        catalog: sec.catalog,
        entity: sec.instrument,
    };
    let mut original = rf::original();
    original.scope = scope.clone();
    l.research_save(&ResearchFact::Original(original.clone()), true, 20)
        .unwrap();
    let mut e = rf::evidence(20);
    e.scope = scope.clone();
    e.source = SourceReference::Archive("synthetic".into());
    l.research_save(&ResearchFact::Evidence(e.clone()), true, 30)
        .unwrap();
    let mut thesis = rf::candidate(&e);
    thesis.scope = scope.clone();
    thesis.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    l.research_save(&ResearchFact::Candidate(thesis.clone()), true, 40)
        .unwrap();
    let pp = l.research_prepare(&thesis.id, "human", 50).unwrap();
    let thesis = l.research_publish(&pp, true, 51).unwrap();
    let mut val = vf::candidate();
    val.scope = scope.clone();
    val.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    val.thesis = VersionAnchor {
        id: thesis.id.clone(),
        fingerprint: fingerprint(&thesis),
    };
    val.financial_evidence = vec![rf::anchor(&e)];
    l.valuation_candidate(&val, true, 60).unwrap();
    let vp = l.valuation_prepare(&val.id, "human", 70).unwrap();
    let valuation = l.valuation_publish(&vp, true, 71).unwrap();
    let create = |mode, risks, budget: &str, allow_private| C::Create {
        valuation_id: valuation.id.clone(),
        mode,
        risks,
        include_preparation: false,
        purpose: "local synthetic".into(),
        budget: vf::d(budget),
        reservation: vf::d("1"),
        allow_private,
        external: None,
    };
    assert!(l.ai_view().unwrap().tasks.is_empty());
    assert!(
        l.ai_prepare(create(Mode::AutoQuick, vec![], "3", false), 90)
            .is_err()
    );
    let preview = l
        .ai_prepare(create(Mode::AutoStandard, vec![], "3", true), 90)
        .unwrap();
    assert_eq!(
        preview
            .report
            .task
            .plan
            .stages
            .iter()
            .map(|s| s.display_model)
            .collect::<Vec<_>>(),
        vec![DisplayModel::DeepSeekV4Pro0813, DisplayModel::Gpt62Sol]
    );
    assert!(
        preview
            .report
            .task
            .bindings
            .iter()
            .all(|b| b.provider.model_id.is_none() && b.provider.endpoint.is_none())
    );
    assert!(!preview.report.formal_write_allowed && !preview.report.real_api_called);
    assert!(l.ai_view().unwrap().tasks.is_empty());
    assert!(l.ai_confirm(&preview, false, 91).is_err());
    assert!(l.ai_confirm(&preview, true, 300091).is_err());
    // Force a failure after the task insert: the whole reviewed batch must roll back.
    let mut broken = (*preview).clone();
    broken.additions.push(WorkflowFact::Cancelled(Cancellation {
        id: rf::id(9990),
        task_id: preview.task_id.clone(),
        cancelled_ms: 90,
        cancelled_by: rf::id(909),
        reason: "invalid actor".into(),
    }));
    assert!(l.ai_confirm(&broken, true, 91).is_err());
    assert!(l.ai_view().unwrap().facts.is_empty());
    l.ai_confirm(&preview, true, 91).unwrap();
    l.ai_confirm(&preview, true, 91).unwrap();
    let task = preview.task_id.clone();
    let apply = |l: &mut Ledger<TestKeys>, c: C| {
        let p = l.ai_prepare(c, 90).unwrap();
        l.ai_confirm(&p, true, 91).unwrap();
        p
    };
    let start = l
        .ai_prepare(
            C::Begin {
                task_id: task.clone(),
            },
            90,
        )
        .unwrap();
    let competing = l
        .ai_prepare(
            C::Begin {
                task_id: task.clone(),
            },
            90,
        )
        .unwrap();
    l.ai_confirm(&start, true, 91).unwrap();
    assert!(l.ai_confirm(&competing, true, 91).is_err());
    let attempt = |l: &mut Ledger<TestKeys>, id: &str| {
        l.ai_view()
            .unwrap()
            .tasks
            .into_iter()
            .find(|t| t.task.id == id)
            .unwrap()
            .stages
            .into_iter()
            .flat_map(|s| s.attempts)
            .last()
            .unwrap()
    };
    let candidate_raw = |t: &FrozenTask, review: bool| {
        serde_json::to_string(&CandidateResult {
            schema_version: t.plan.schema_version.clone(),
            citations: t.inputs.iter().map(|i| i.anchor.clone()).collect(),
            numeric_claims: vec![],
            content: if review {
                CandidateContent::Review {
                    agreements: vec!["synthetic".into()],
                    disputes: vec![],
                    omitted_risks: vec![],
                    number_corrections: vec![],
                    confidence_explanation: "synthetic".into(),
                }
            } else {
                CandidateContent::Analysis {
                    thesis: "synthetic candidate".into(),
                    counter_arguments: vec!["cost".into()],
                    invalidation_conditions: vec!["loss".into()],
                }
            },
        })
        .unwrap()
    };
    let raw = candidate_raw(&preview.report.task, false);
    let state = |l: &mut Ledger<TestKeys>, id: &str| {
        l.ai_view()
            .unwrap()
            .tasks
            .into_iter()
            .find(|t| t.task.id == id)
            .unwrap()
    };
    let interrupted = attempt(&mut l, &task);
    drop(l);
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let after_restart = l
        .ai_view()
        .unwrap()
        .tasks
        .into_iter()
        .find(|t| t.task.id == task)
        .unwrap();
    assert_eq!(after_restart.state, TaskState::ResultUnknown);
    assert_eq!(
        after_restart.unknown_cost_attempts,
        vec![interrupted.id.clone()]
    );
    assert_eq!(after_restart.stages[0].attempts.len(), 1);
    assert!(
        l.ai_prepare(
            C::Retry {
                task_id: task.clone(),
                attempt_id: interrupted.id.clone(),
                accepts_possible_duplicate_charge: true,
                reason: "cannot retry an unfinished attempt".into(),
            },
            92,
        )
        .is_err()
    );
    apply(
        &mut l,
        C::ReconcileUnknown {
            task_id: task.clone(),
            attempt_id: interrupted.id.clone(),
            cause: UnknownResultCause::ProcessInterrupted,
            reason: "local process stopped after request persistence; provider result is not known"
                .into(),
        },
    );
    let reconciled = state(&mut l, &task);
    assert_eq!(reconciled.state, TaskState::ResultUnknown);
    assert_eq!(reconciled.known_cost, vf::d("0"));
    assert!(l.ai_view().unwrap().facts.iter().any(|f| matches!(f,
        WorkflowFact::Finished(v)
            if v.command.attempt_id==interrupted.id
                && v.effective_outcome==AttemptOutcome::ResultUnknown
                && v.command.detail.contains("进程中断")
    )));
    apply(
        &mut l,
        C::ResolveCost {
            task_id: task.clone(),
            attempt_id: interrupted.id.clone(),
            cost: CostStatus::Estimated(vf::d("0.1")),
            reason: "local synthetic reconciliation estimate".into(),
        },
    );
    let accounted = state(&mut l, &task);
    assert_eq!(accounted.known_cost, vf::d("0.1"));
    assert_eq!(accounted.remaining_budget, Some(vf::d("2.9")));
    apply(
        &mut l,
        C::Retry {
            task_id: task.clone(),
            attempt_id: interrupted.id.clone(),
            accepts_possible_duplicate_charge: true,
            reason: "explicitly accept possible duplicate charge after interruption".into(),
        },
    );
    apply(
        &mut l,
        C::Begin {
            task_id: task.clone(),
        },
    );
    let a = attempt(&mut l, &task);
    assert_eq!(a.ordinal, 2);
    apply(
        &mut l,
        C::Finish {
            task_id: task.clone(),
            attempt_id: a.id.clone(),
            outcome: AttemptOutcome::Succeeded,
            raw: raw.clone(),
            cost: CostStatus::Unknown,
        },
    );
    assert_eq!(state(&mut l, &task).state, TaskState::CostUnknown);
    assert!(
        l.ai_prepare(
            C::Begin {
                task_id: task.clone()
            },
            90
        )
        .is_err()
    );
    apply(
        &mut l,
        C::ResolveCost {
            task_id: task.clone(),
            attempt_id: a.id,
            cost: CostStatus::Estimated(vf::d("0.1")),
            reason: "synthetic estimate".into(),
        },
    );
    apply(
        &mut l,
        C::Begin {
            task_id: task.clone(),
        },
    );
    let a = attempt(&mut l, &task);
    assert_eq!(a.stage_index, 1);
    apply(
        &mut l,
        C::Finish {
            task_id: task.clone(),
            attempt_id: a.id.clone(),
            outcome: AttemptOutcome::Unavailable,
            raw: String::new(),
            cost: CostStatus::Reported(vf::d("0.2")),
        },
    );
    assert_eq!(state(&mut l, &task).state, TaskState::PreliminaryOnly);
    assert!(
        l.ai_prepare(
            C::Begin {
                task_id: task.clone()
            },
            90
        )
        .is_err()
    );
    assert!(
        l.ai_prepare(
            C::Retry {
                task_id: task.clone(),
                attempt_id: a.id.clone(),
                accepts_possible_duplicate_charge: false,
                reason: "deny".into()
            },
            90
        )
        .is_err()
    );
    apply(
        &mut l,
        C::Retry {
            task_id: task.clone(),
            attempt_id: a.id,
            accepts_possible_duplicate_charge: true,
            reason: "explicit same stage".into(),
        },
    );
    apply(
        &mut l,
        C::Begin {
            task_id: task.clone(),
        },
    );
    let a = attempt(&mut l, &task);
    assert_eq!(a.stage_index, 1);
    apply(
        &mut l,
        C::Finish {
            task_id: task.clone(),
            attempt_id: a.id.clone(),
            outcome: AttemptOutcome::ResultUnknown,
            raw: String::new(),
            cost: CostStatus::Unknown,
        },
    );
    assert_eq!(state(&mut l, &task).state, TaskState::ResultUnknown);
    assert!(
        l.ai_prepare(
            C::Begin {
                task_id: task.clone()
            },
            90
        )
        .is_err()
    );
    apply(
        &mut l,
        C::ResolveCost {
            task_id: task.clone(),
            attempt_id: a.id.clone(),
            cost: CostStatus::Estimated(vf::d("0.3")),
            reason: "synthetic uncertainty".into(),
        },
    );
    assert!(
        l.ai_prepare(
            C::Begin {
                task_id: task.clone()
            },
            90
        )
        .is_err()
    );
    apply(
        &mut l,
        C::Retry {
            task_id: task.clone(),
            attempt_id: a.id,
            accepts_possible_duplicate_charge: true,
            reason: "explicit unknown-result retry".into(),
        },
    );
    apply(
        &mut l,
        C::Begin {
            task_id: task.clone(),
        },
    );
    let a = attempt(&mut l, &task);
    apply(
        &mut l,
        C::Finish {
            task_id: task.clone(),
            attempt_id: a.id,
            outcome: AttemptOutcome::Succeeded,
            raw,
            cost: CostStatus::Reported(vf::d("0.1")),
        },
    );
    assert_eq!(state(&mut l, &task).state, TaskState::AwaitingHumanReview);
    apply(
        &mut l,
        C::Review {
            task_id: task.clone(),
            decision: ReviewDecision::AcceptCandidate,
            reason: "candidate only".into(),
        },
    );
    let done = state(&mut l, &task);
    assert_eq!(done.state, TaskState::ReviewedCandidate);
    assert!(!done.formal_write_allowed && !done.real_api_called);
    let deep = apply(
        &mut l,
        create(Mode::AutoQuick, vec![Risk::ValuationOrBuyPrice], "3", true),
    );
    assert_eq!(deep.report.task.plan.effective_mode, Mode::AutoDeep);
    assert_eq!(
        deep.report
            .task
            .plan
            .stages
            .iter()
            .map(|s| s.display_model)
            .collect::<Vec<_>>(),
        vec![DisplayModel::Gpt62Sol, DisplayModel::ClaudeOpus55]
    );
    let tid = deep.task_id.clone();
    apply(
        &mut l,
        C::Begin {
            task_id: tid.clone(),
        },
    );
    let a = attempt(&mut l, &tid);
    apply(
        &mut l,
        C::Finish {
            task_id: tid.clone(),
            attempt_id: a.id,
            outcome: AttemptOutcome::Succeeded,
            raw: candidate_raw(&deep.report.task, false),
            cost: CostStatus::Reported(vf::d("0.1")),
        },
    );
    apply(
        &mut l,
        C::Begin {
            task_id: tid.clone(),
        },
    );
    let a = attempt(&mut l, &tid);
    apply(
        &mut l,
        C::Finish {
            task_id: tid.clone(),
            attempt_id: a.id,
            outcome: AttemptOutcome::Unavailable,
            raw: String::new(),
            cost: CostStatus::Reported(vf::d("0.1")),
        },
    );
    assert_eq!(
        state(&mut l, &tid).state,
        TaskState::PendingIndependentReview
    );
    assert!(
        state(&mut l, &tid)
            .task
            .plan
            .stages
            .iter()
            .all(|s| !s.display_model.same_catalog_family(DisplayModel::ClaudeFable52))
    );
    apply(
        &mut l,
        C::Cancel {
            task_id: tid,
            reason: "keep prior Sol candidate".into(),
        },
    );
    let extreme = l
        .ai_prepare(create(Mode::ManualExtreme, vec![], "3", true), 90)
        .unwrap();
    assert_eq!(
        extreme
            .report
            .task
            .plan
            .stages
            .iter()
            .map(|s| s.display_model)
            .collect::<Vec<_>>(),
        vec![DisplayModel::ClaudeOpus55, DisplayModel::ClaudeFable52]
    );
    let low = apply(&mut l, create(Mode::AutoQuick, vec![], "0.5", true));
    assert_eq!(low.report.state, TaskState::PausedBudget);
    assert!(
        l.ai_prepare(
            C::Begin {
                task_id: low.task_id.clone()
            },
            90
        )
        .is_err()
    );
    let stale = l
        .ai_prepare(create(Mode::AutoStandard, vec![], "3", true), 90)
        .unwrap();
    original.id = rf::id(9991);
    original.collected_ms = 95;
    original.document = b"new synthetic source".to_vec();
    original.document_sha256 = bytes_hash(&original.document);
    l.research_save(&ResearchFact::Original(original), true, 95)
        .unwrap();
    assert!(l.ai_confirm(&stale, true, 96).is_err());
    let before = l.ai_view().unwrap();
    let backup = l.backup_finance(&root.path().join("backups")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        100,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), 101)
        .unwrap();
    assert_eq!(copy.ai_view().unwrap().facts, before.facts);
    assert!(
        copy.ai_prepare(
            C::Begin {
                task_id: task.clone()
            },
            102
        )
        .unwrap_err()
        .contains("只读")
    );
    assert!(
        copy.ai_confirm(&preview, true, 102)
            .unwrap_err()
            .contains("只读")
    );
    let p2 = profile("22222222222222222222222222222222");
    let g2 = cache
        .save_verified(&p2, "synthetic2", &session(&p2))
        .unwrap();
    let mut other = Ledger::open_identity(&parent, keys, &g2).unwrap();
    assert!(other.ai_confirm(&preview, true, 103).is_err());
    assert!(other.ai_prepare(C::Begin { task_id: task }, 103).is_err());
}

#[test]
fn identity_watch_preview_quiet_change_unknown_recovery() {
    use identity_research_fixture as rf;
    use identity_valuation_fixture as vf;
    use nanfeng_core::{
        ai_workflow::CostStatus, market_sessions::MarketSessionStatus, research::*,
        valuation::VersionAnchor, watch_jobs::*,
    };
    use nanfeng_storage::{
        financial_recovery,
        identity_watch::{Command as C, WatchUnknownResultCause},
        ledger_workflow::Ledger,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let sec = l.securities().unwrap().remove(0);
    let scope = ResearchScope {
        owner: p.user_id.clone(),
        catalog: sec.catalog,
        entity: sec.instrument,
    };
    let mut original = rf::original();
    original.scope = scope.clone();
    l.research_save(&ResearchFact::Original(original.clone()), true, 20)
        .unwrap();
    let mut e = rf::evidence(20);
    e.scope = scope.clone();
    e.source = SourceReference::Archive("synthetic".into());
    l.research_save(&ResearchFact::Evidence(e.clone()), true, 30)
        .unwrap();
    let mut thesis = rf::candidate(&e);
    thesis.scope = scope.clone();
    thesis.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    l.research_save(&ResearchFact::Candidate(thesis.clone()), true, 40)
        .unwrap();
    let pp = l.research_prepare(&thesis.id, "human", 50).unwrap();
    let thesis = l.research_publish(&pp, true, 51).unwrap();
    let mut val = vf::candidate();
    val.scope = scope.clone();
    val.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    val.thesis = VersionAnchor {
        id: thesis.id.clone(),
        fingerprint: fingerprint(&thesis),
    };
    val.financial_evidence = vec![rf::anchor(&e)];
    l.valuation_candidate(&val, true, 60).unwrap();
    let vp = l.valuation_prepare(&val.id, "human", 70).unwrap();
    let valuation = l.valuation_publish(&vp, true, 71).unwrap();

    let create = |key: &str, allow, budget: &str| C::Create {
        valuation_id: valuation.id.clone(),
        opportunity_observation: None,
        task_key: key.into(),
        interval_ms: 1,
        utc_offset_minutes: 480,
        budget: vf::d(budget),
        reservation: vf::d("0.1"),
        allow_evaluation: allow,
    };
    let p1 = l.watch_prepare(create("main", true, "3"), 80).unwrap();
    assert_eq!(p1.report.job.calendar.utc_offset_minutes, 480);
    assert!(l.watch_view().unwrap().facts.is_empty());
    assert!(l.watch_confirm(&p1, false, 80).is_err());
    assert!(l.watch_confirm(&p1, true, 400001).is_err());
    let mut invalid = p1.clone();
    invalid.additions.push(WatchFact::Cancel(WatchCancellation {
        id: rf::id(9966),
        job_id: p1.job_id.clone(),
        cancelled_by: "22222222222222222222222222222222".into(),
        cancelled_ms: 80,
        reason: "atomic rollback".into(),
    }));
    assert!(l.watch_confirm(&invalid, true, 80).is_err());
    assert!(l.watch_view().unwrap().facts.is_empty());
    let jid = p1.job_id.clone();
    l.watch_confirm(&p1, true, 80).unwrap();
    l.watch_confirm(&p1, true, 80).unwrap();
    let mut now = 81;
    let mut act = |l: &mut Ledger<TestKeys>, c: C| {
        let p = l.watch_prepare(c, now).unwrap();
        l.watch_confirm(&p, true, now).unwrap();
        now += 1;
        p.report
    };
    act(
        &mut l,
        C::Calendar {
            job_id: jid.clone(),
            status: MarketSessionStatus::Trading,
        },
    );
    let recovered_job = act(&mut l, create("restart-reconciliation", true, "3"));
    let recovered_id = recovered_job.job.id.clone();
    act(
        &mut l,
        C::Calendar {
            job_id: recovered_id.clone(),
            status: MarketSessionStatus::Trading,
        },
    );
    let recovered_run = act(
        &mut l,
        C::Open {
            job_id: recovered_id.clone(),
        },
    );
    let recovered_run_id = recovered_run.runs.last().unwrap().run.id.clone();
    let recovered_attempt = act(
        &mut l,
        C::Begin {
            job_id: recovered_id.clone(),
            run_id: recovered_run_id.clone(),
        },
    )
    .runs
    .last()
    .unwrap()
    .attempts
    .last()
    .unwrap()
    .clone();
    drop(l);
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let watch_report = |l: &mut Ledger<TestKeys>, id: &str| {
        l.watch_view()
            .unwrap()
            .reports
            .into_iter()
            .find(|r| r.job.id == id)
            .unwrap()
    };
    let after_restart = watch_report(&mut l, &recovered_id);
    assert_eq!(after_restart.state, JobState::ResultUnknown);
    assert_eq!(after_restart.next_due_ms, None);
    assert_eq!(
        after_restart.runs[0].attempts,
        vec![recovered_attempt.clone()]
    );
    assert!(
        l.watch_prepare(
            C::Retry {
                job_id: recovered_id.clone(),
                attempt_id: recovered_attempt.id.clone(),
                accepts_duplicate_risk: true,
                reason: "cannot retry an unfinished observation".into(),
            },
            100,
        )
        .is_err()
    );
    act(
        &mut l,
        C::ReconcileUnknown {
            job_id: recovered_id.clone(),
            attempt_id: recovered_attempt.id.clone(),
            cause: WatchUnknownResultCause::ProcessInterrupted,
            reason: "local app stopped after the observation attempt was persisted".into(),
        },
    );
    let reconciled = watch_report(&mut l, &recovered_id);
    assert_eq!(reconciled.state, JobState::ResultUnknown);
    assert_eq!(reconciled.known_cost, vf::d("0"));
    assert!(l.watch_view().unwrap().facts.iter().any(|f| matches!(f,
        WatchFact::Completion(c)
            if c.command.attempt_id==recovered_attempt.id
                && c.outcome==RunOutcome::ResultUnknown
                && c.command.detail.contains("进程中断")
    )));
    act(
        &mut l,
        C::ResolveCost {
            job_id: recovered_id.clone(),
            attempt_id: recovered_attempt.id.clone(),
            cost: CostStatus::Estimated(vf::d("0.1")),
            reason: "local synthetic cost reconciliation".into(),
        },
    );
    let accounted = watch_report(&mut l, &recovered_id);
    assert_eq!(accounted.known_cost, vf::d("0.1"));
    assert_eq!(accounted.remaining_budget, Some(vf::d("2.9")));
    act(
        &mut l,
        C::Retry {
            job_id: recovered_id.clone(),
            attempt_id: recovered_attempt.id.clone(),
            accepts_duplicate_risk: true,
            reason: "explicitly accept duplicate execution risk after interruption".into(),
        },
    );
    let retry_attempt = act(
        &mut l,
        C::Begin {
            job_id: recovered_id.clone(),
            run_id: recovered_run_id,
        },
    )
    .runs
    .last()
    .unwrap()
    .attempts
    .last()
    .unwrap()
    .clone();
    assert_eq!(retry_attempt.ordinal, 2);
    act(
        &mut l,
        C::Finish {
            job_id: recovered_id.clone(),
            attempt_id: retry_attempt.id,
            runtime: RuntimeState::Ready,
            cost: CostStatus::Estimated(vf::d("0.1")),
            retry_after_ms: None,
            reason: "local recovered observation completed".into(),
        },
    );
    assert_eq!(watch_report(&mut l, &recovered_id).state, JobState::Ready);
    let cycle = |l: &mut Ledger<TestKeys>,
                 act: &mut dyn FnMut(&mut Ledger<TestKeys>, C) -> Box<WatchReport>,
                 runtime: RuntimeState,
                 cost: CostStatus| {
        let r = act(
            l,
            C::Open {
                job_id: jid.clone(),
            },
        );
        let run_id = r.runs.last().unwrap().run.id.clone();
        let r = act(
            l,
            C::Begin {
                job_id: jid.clone(),
                run_id,
            },
        );
        let a = r.runs.last().unwrap().attempts.last().unwrap();
        act(
            l,
            C::Finish {
                job_id: jid.clone(),
                attempt_id: a.id.clone(),
                runtime,
                cost,
                retry_after_ms: None,
                reason: "local synthetic".into(),
            },
        )
    };
    let r = cycle(
        &mut l,
        &mut act,
        RuntimeState::Ready,
        CostStatus::Estimated(vf::d("0.1")),
    );
    assert_eq!(r.runs[0].outcome, Some(RunOutcome::Initialized));
    assert!(r.notifications.is_empty());
    let r = cycle(
        &mut l,
        &mut act,
        RuntimeState::Ready,
        CostStatus::Estimated(vf::d("0.1")),
    );
    assert_eq!(r.runs[1].outcome, Some(RunOutcome::Unchanged));
    assert!(r.notifications.is_empty());
    let mut changed = rf::evidence(21);
    changed.scope = scope.clone();
    changed.source = e.source.clone();
    changed.collected_ms = 88;
    l.research_save(&ResearchFact::Evidence(changed), true, 88)
        .unwrap();
    let r = cycle(
        &mut l,
        &mut act,
        RuntimeState::Ready,
        CostStatus::Estimated(vf::d("0.1")),
    );
    assert_eq!(r.runs[2].outcome, Some(RunOutcome::Changed));
    assert_eq!(r.notifications.len(), 1);
    let notice = r.notifications[0].clone();
    let acknowledged = l.watch_prepare(C::HandleNotification {
        job_id: jid.clone(), notification_id: notice.id.clone(),
        handling_kind: NotificationHandlingKind::Acknowledge,
        snoozed_until_ms: None, reason: String::new(),
    }, notice.created_ms + 1).unwrap();
    assert!(acknowledged.handling.is_some());
    assert!(l.watch_view().unwrap().handling.is_empty());
    l.watch_confirm(&acknowledged, true, notice.created_ms + 1).unwrap();
    l.watch_confirm(&acknowledged, true, notice.created_ms + 1).unwrap();
    assert_eq!(l.watch_view().unwrap().handling.len(), 1);
    assert!(l.watch_prepare(C::HandleNotification {
        job_id: jid.clone(), notification_id: notice.id.clone(),
        handling_kind: NotificationHandlingKind::Acknowledge,
        snoozed_until_ms: None, reason: String::new(),
    }, notice.created_ms + 2).is_err());
    let closed = l.watch_prepare(C::HandleNotification {
        job_id: jid.clone(), notification_id: notice.id.clone(),
        handling_kind: NotificationHandlingKind::Close,
        snoozed_until_ms: None, reason: "已人工核对来源".into(),
    }, notice.created_ms + 2).unwrap();
    l.watch_confirm(&closed, true, notice.created_ms + 2).unwrap();
    assert_eq!(l.watch_view().unwrap().handling.len(), 2);
    assert!(l.watch_prepare(C::HandleNotification {
        job_id: jid.clone(), notification_id: notice.id.clone(),
        handling_kind: NotificationHandlingKind::Snooze,
        snoozed_until_ms: Some(notice.created_ms + 100), reason: String::new(),
    }, notice.created_ms + 3).is_err());
    assert_eq!(l.watch_view().unwrap().reports.iter().find(|item| item.job.id == jid)
        .unwrap().notifications[0], notice);
    let count = r.notifications.len();
    let r = cycle(
        &mut l,
        &mut act,
        RuntimeState::Ready,
        CostStatus::Estimated(vf::d("0.1")),
    );
    assert_eq!(r.notifications.len(), count);
    assert_eq!(r.runs[3].outcome, Some(RunOutcome::Unchanged));
    assert!(!r.network_allowed && !r.financial_write_allowed && !r.ai_dispatch_allowed);
    let r = cycle(
        &mut l,
        &mut act,
        RuntimeState::ResultUnknown,
        CostStatus::Unknown,
    );
    let run = r.runs.last().unwrap();
    let rid = run.run.id.clone();
    let aid = run.attempts.last().unwrap().id.clone();
    assert!(r.remaining_budget.is_none());
    assert!(
        l.watch_prepare(
            C::Begin {
                job_id: jid.clone(),
                run_id: rid.clone()
            },
            110
        )
        .is_err()
    );
    assert!(
        l.watch_prepare(
            C::Retry {
                job_id: jid.clone(),
                attempt_id: aid.clone(),
                accepts_duplicate_risk: false,
                reason: "deny".into()
            },
            110
        )
        .is_err()
    );
    act(
        &mut l,
        C::ResolveCost {
            job_id: jid.clone(),
            attempt_id: aid.clone(),
            cost: CostStatus::Estimated(vf::d("0.1")),
            reason: "known synthetic".into(),
        },
    );
    assert!(
        l.watch_prepare(
            C::Begin {
                job_id: jid.clone(),
                run_id: rid.clone()
            },
            110
        )
        .is_err()
    );
    act(
        &mut l,
        C::Retry {
            job_id: jid.clone(),
            attempt_id: aid,
            accepts_duplicate_risk: true,
            reason: "explicit".into(),
        },
    );
    act(
        &mut l,
        C::Begin {
            job_id: jid.clone(),
            run_id: rid,
        },
    );
    let paused = act(&mut l, create("private-denied", false, "3"));
    assert_eq!(paused.state, JobState::PausedPrivacy);
    let paused = act(&mut l, create("budget-denied", true, "0.01"));
    assert_eq!(paused.state, JobState::PausedBudget);
    let pending = l
        .watch_prepare(
            C::Cancel {
                job_id: jid.clone(),
                reason: "stale".into(),
            },
            120,
        )
        .unwrap();
    act(
        &mut l,
        C::Calendar {
            job_id: jid.clone(),
            status: MarketSessionStatus::Closed,
        },
    );
    assert!(l.watch_confirm(&pending, true, 120).is_err());
    let pending = l
        .watch_prepare(
            C::Cancel {
                job_id: jid.clone(),
                reason: "cancel".into(),
            },
            120,
        )
        .unwrap();
    l.watch_confirm(&pending, true, 120).unwrap();
    assert_eq!(
        l.watch_view()
            .unwrap()
            .reports
            .iter()
            .find(|r| r.job.id == jid)
            .unwrap()
            .state,
        JobState::Cancelled
    );
    let before = l.watch_view().unwrap();
    let backup = l
        .backup_finance(&root.path().join("watch-backups"))
        .unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let (pending_recovery, review) = financial_recovery::prepare(
        &root.path().join("watch-recovered"),
        &grant,
        &std::fs::read(&backup.package_path).unwrap(),
        &code,
        130,
    )
    .unwrap();
    let (mut recovered, _) = pending_recovery
        .confirm(&review.token, &grant, keys.clone(), 130)
        .unwrap();
    assert_eq!(recovered.watch_view().unwrap().facts, before.facts);
    assert_eq!(recovered.watch_view().unwrap().handling, before.handling);
    assert!(
        recovered
            .watch_prepare(create("deny", true, "3"), 130)
            .is_err()
    );
    assert!(recovered.watch_confirm(&pending, true, 130).is_err());
    let foreign_profile = profile("22222222222222222222222222222222");
    let foreign_grant = cache
        .save_verified(&foreign_profile, "synthetic", &session(&foreign_profile))
        .unwrap();
    let mut foreign = Ledger::open_identity(&parent, keys, &foreign_grant).unwrap();
    assert!(foreign.watch_confirm(&pending, true, 130).is_err());
    assert!(foreign.watch_prepare(C::Open { job_id: jid }, 130).is_err());
}

#[test]
fn two_physical_sync_vaults_conflict_tombstone_replay_restore() {
    use identity_research_fixture as rf;
    use identity_valuation_fixture as vf;
    use nanfeng_core::{research::*, valuation::VersionAnchor};
    use nanfeng_storage::{financial_recovery, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let sec = l.securities().unwrap().remove(0);
    let scope = ResearchScope {
        owner: p.user_id.clone(),
        catalog: sec.catalog,
        entity: sec.instrument,
    };
    let mut original = rf::original();
    original.scope = scope.clone();
    l.research_save(&ResearchFact::Original(original.clone()), true, 20)
        .unwrap();
    let mut e = rf::evidence(20);
    e.scope = scope.clone();
    e.source = SourceReference::Archive("synthetic".into());
    l.research_save(&ResearchFact::Evidence(e.clone()), true, 30)
        .unwrap();
    let mut thesis = rf::candidate(&e);
    thesis.scope = scope.clone();
    thesis.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    l.research_save(&ResearchFact::Candidate(thesis.clone()), true, 40)
        .unwrap();
    let pp = l.research_prepare(&thesis.id, "human", 50).unwrap();
    let thesis = l.research_publish(&pp, true, 51).unwrap();
    let mut val = vf::candidate();
    val.scope = scope.clone();
    val.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    val.thesis = VersionAnchor {
        id: thesis.id.clone(),
        fingerprint: fingerprint(&thesis),
    };
    val.financial_evidence = vec![rf::anchor(&e)];
    l.valuation_candidate(&val, true, 60).unwrap();
    let vp = l.valuation_prepare(&val.id, "human", 70).unwrap();
    let valuation = l.valuation_publish(&vp, true, 71).unwrap();

    use nanfeng_storage::sync_notes::{relay_push, relay_read};
    let peer_parent = root.path().join("peer");
    std::fs::create_dir(&peer_parent).unwrap();
    let mut peer = Ledger::open_identity(&peer_parent, keys.clone(), &grant).unwrap();
    let init = l.sync_pair_prepare(&valuation.id).unwrap();
    l.sync_initialize(&init).unwrap();
    peer.sync_initialize(&init.peer()).unwrap();
    let relay = root.path().join("untrusted-relay.json");
    let edit = |l: &mut Ledger<TestKeys>, object: Option<String>, text: Option<&str>, resolve| {
        let v = l.sync_view().unwrap();
        let o = l
            .sync_edit_prepare(object, text.map(str::to_owned), resolve, 80)
            .unwrap();
        l.sync_edit_confirm(&o, &v.fingerprint).unwrap();
        o
    };
    let deliver = |l: &mut Ledger<TestKeys>| {
        let all = relay_read(&relay).unwrap();
        let v = l.sync_view().unwrap();
        l.sync_receive_confirm(&all, all.len() as u64, &v.fingerprint)
            .unwrap();
    };
    let first = edit(
        &mut l,
        None,
        Some("private synthetic review initial"),
        false,
    );
    relay_push(&relay, &l.sync_outbox().unwrap()).unwrap();
    deliver(&mut peer);
    let object = first.object.clone();
    edit(
        &mut l,
        Some(object.clone()),
        Some("offline A judgment"),
        false,
    );
    edit(
        &mut peer,
        Some(object.clone()),
        Some("offline B counter argument"),
        false,
    );
    assert_ne!(
        l.sync_view().unwrap().notes,
        peer.sync_view().unwrap().notes
    );
    relay_push(&relay, &l.sync_outbox().unwrap()).unwrap();
    relay_push(&relay, &peer.sync_outbox().unwrap()).unwrap();
    deliver(&mut l);
    deliver(&mut peer);
    let v = l.sync_view().unwrap();
    assert!(v.notes[0].conflict);
    assert_eq!(v.notes[0].heads.len(), 2);
    assert_eq!(v.notes, peer.sync_view().unwrap().notes);
    assert!(
        l.sync_edit_prepare(
            Some(object.clone()),
            Some("silent overwrite".into()),
            false,
            80
        )
        .is_err()
    );
    edit(
        &mut l,
        Some(object.clone()),
        Some("human reviewed both versions"),
        true,
    );
    relay_push(&relay, &l.sync_outbox().unwrap()).unwrap();
    deliver(&mut peer);
    assert!(!peer.sync_view().unwrap().notes[0].conflict);
    edit(&mut peer, Some(object.clone()), None, false);
    relay_push(&relay, &peer.sync_outbox().unwrap()).unwrap();
    deliver(&mut l);
    assert!(l.sync_view().unwrap().notes[0].deleted);
    let stable = l.sync_view().unwrap();
    deliver(&mut l);
    assert_eq!(l.sync_view().unwrap().notes, stable.notes);
    l.sync_reset_cursor(&stable.fingerprint).unwrap();
    deliver(&mut l);
    assert_eq!(l.sync_view().unwrap().notes, stable.notes);
    assert!(l.sync_view().unwrap().notes[0].deleted);
    let mut all = relay_read(&relay).unwrap();
    let v = l.sync_view().unwrap();
    all[0].envelope.tag[0] ^= 1;
    assert!(
        l.sync_receive_confirm(&all, all.len() as u64, &v.fingerprint)
            .is_err()
    );
    assert_eq!(l.sync_view().unwrap().fingerprint, v.fingerprint);
    l.sync_reset_cursor(&v.fingerprint).unwrap();
    let v = l.sync_view().unwrap();
    let mut all = relay_read(&relay).unwrap();
    all.reverse();
    assert!(
        l.sync_receive_confirm(&all, all.len() as u64, &v.fingerprint)
            .is_err()
    );
    assert_eq!(l.sync_view().unwrap().cursor, 0);
    deliver(&mut l);
    let v = l.sync_view().unwrap();
    assert!(l.sync_receive_preview(&[], 0).is_err());
    assert_eq!(l.sync_view().unwrap().fingerprint, v.fingerprint);
    let bad_relay = root.path().join("relay-is-directory");
    std::fs::create_dir(&bad_relay).unwrap();
    assert!(relay_push(&bad_relay, &l.sync_outbox().unwrap()).is_err());
    let local = edit(
        &mut l,
        None,
        Some("local edit survives relay failure"),
        false,
    );
    assert!(l.sync_view().unwrap().operations.contains(&local));
    let raw = std::fs::read(&relay).unwrap();
    assert!(!String::from_utf8_lossy(&raw).contains("private synthetic"));
    assert!(!String::from_utf8_lossy(&raw).contains("human reviewed"));
    let foreign_p = profile("22222222222222222222222222222222");
    let foreign_g = cache
        .save_verified(&foreign_p, "synthetic", &session(&foreign_p))
        .unwrap();
    let mut foreign = Ledger::open_identity(&parent, keys.clone(), &foreign_g).unwrap();
    assert!(foreign.sync_initialize(&init).is_err());
    let ba = l.backup_finance(&root.path().join("backup-a")).unwrap();
    let bb = peer.backup_finance(&root.path().join("backup-b")).unwrap();
    assert_ne!(ba.package_path, bb.package_path);
    let code = l.reveal_recovery(&ba.id).unwrap();
    let (pending, pv) = financial_recovery::prepare(
        &root.path().join("sync-restored"),
        &grant,
        &std::fs::read(&ba.package_path).unwrap(),
        &code,
        100,
    )
    .unwrap();
    let (mut recovered, _) = pending.confirm(&pv.token, &grant, keys, 101).unwrap();
    assert_eq!(
        recovered.sync_view().unwrap().notes,
        l.sync_view().unwrap().notes
    );
    assert!(recovered.sync_initialize(&init).is_err());
    assert!(
        recovered
            .sync_edit_prepare(None, Some("deny".into()), false, 101)
            .is_err()
    );
    let fp = recovered.sync_view().unwrap().fingerprint;
    assert!(recovered.sync_reset_cursor(&fp).is_err());
}

#[test]
fn identity_cash_reversal_preserves_history_replay_and_recovery() {
    use nanfeng_storage::{
        financial_recovery,
        ledger_workflow::{Input, Ledger},
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let a = ledger
        .preview(
            Input::Account {
                label: "cash correction".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 10,
                evidence: "synthetic".into(),
            },
            100,
        )
        .unwrap();
    let account = ledger.confirm(&a.token, 101).unwrap().result.account.id;
    let cash = ledger
        .preview(
            Input::Cash {
                account: account.clone(),
                amount: "25".parse().unwrap(),
                effective_ms: 20,
                order: 1,
                evidence: "synthetic mistaken cash".into(),
            },
            110,
        )
        .unwrap();
    let original = ledger.confirm(&cash.token, 111).unwrap().result;
    assert_eq!(original.view.cash.to_string(), "1025");
    assert_eq!(original.reversible_cash_ids, vec![cash.token.clone()]);
    let reverse = |account: &str, target: &str| {
        serde_json::from_value::<Input>(serde_json::json!({"kind":"reverse_cash","account":account,"target":target,"evidence":"synthetic correction; original retained"})).unwrap()
    };
    let preview = ledger.preview(reverse(&account, &cash.token), 120).unwrap();
    assert_eq!(preview.result.view.cash.to_string(), "1000");
    ledger.cancel(&preview.token).unwrap();
    assert_eq!(
        ledger.read(&account, 122).unwrap().cash_events,
        original.cash_events
    );
    assert!(ledger.confirm(&preview.token, 122).is_err());
    assert!(
        ledger
            .preview(reverse(&account, "not-a-target"), 123)
            .is_err()
    );
    let other = ledger
        .preview(
            Input::Account {
                label: "other".into(),
                opening: "0".parse().unwrap(),
                opening_ms: 10,
                evidence: "synthetic".into(),
            },
            124,
        )
        .unwrap();
    let other = ledger.confirm(&other.token, 125).unwrap().result.account.id;
    assert!(ledger.preview(reverse(&other, &cash.token), 126).is_err());
    let stale = ledger.preview(reverse(&account, &cash.token), 130).unwrap();
    let extra = ledger
        .preview(
            Input::Cash {
                account: account.clone(),
                amount: "5".parse().unwrap(),
                effective_ms: 30,
                order: 1,
                evidence: "synthetic second cash".into(),
            },
            140,
        )
        .unwrap();
    ledger.confirm(&extra.token, 141).unwrap();
    assert!(ledger.confirm(&stale.token, 150).is_err());
    let preview = ledger.preview(reverse(&account, &cash.token), 160).unwrap();
    let result = ledger.confirm(&preview.token, 161).unwrap().result;
    assert_eq!(result.view.cash.to_string(), "1005");
    assert!(
        ledger
            .confirm(&preview.token, 162)
            .unwrap()
            .already_confirmed
    );
    assert!(ledger.preview(reverse(&account, &cash.token), 163).is_err());
    assert_eq!(
        ledger
            .read_at(&account, 100, 150)
            .unwrap()
            .view
            .cash
            .to_string(),
        "1030"
    );
    let preview = ledger
        .preview(reverse(&account, &extra.token), 170)
        .unwrap();
    ledger.confirm(&preview.token, 171).unwrap();
    let final_state = ledger.read(&account, 180).unwrap();
    assert_eq!(final_state.view.cash.to_string(), "1000");
    assert_eq!(final_state.cash_events.len(), 4);
    assert!(final_state.reversible_cash_ids.is_empty());
    assert_eq!(final_state.cash_events[0], original.cash_events[0]);
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(
        ledger.read(&account, 190).unwrap().cash_events,
        final_state.cash_events
    );
    let backup = ledger.backup_finance(&root.path().join("backups")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        200,
    )
    .unwrap();
    let (mut restored, _) = pending.confirm(&pv.token, &grant, keys, 201).unwrap();
    assert_eq!(
        restored.read(&account, 202).unwrap().cash_events,
        final_state.cash_events
    );
    assert!(
        restored
            .preview(reverse(&account, &cash.token), 203)
            .unwrap_err()
            .contains("只读")
    );
}

#[test]
fn engineering_cash_reversal_reuses_the_same_public_owner() {
    use nanfeng_storage::ledger_workflow::{Input, Ledger};
    let root = tempfile::tempdir().unwrap();
    let mut ledger = Ledger::open(
        &root.path().join("engine"),
        Arc::new(TestKeys::default()),
        true,
    )
    .unwrap();
    let p = ledger
        .preview(
            Input::Account {
                label: "engine synthetic".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 10,
                evidence: "synthetic".into(),
            },
            100,
        )
        .unwrap();
    let a = ledger.confirm(&p.token, 101).unwrap().result.account.id;
    let p = ledger
        .preview(
            Input::Cash {
                account: a.clone(),
                amount: "25".parse().unwrap(),
                effective_ms: 20,
                order: 1,
                evidence: "synthetic".into(),
            },
            110,
        )
        .unwrap();
    ledger.confirm(&p.token, 111).unwrap();
    let target = p.token;
    let p = ledger
        .preview(
            Input::ReverseCash {
                account: a.clone(),
                target: target.clone(),
                evidence: "synthetic correction".into(),
            },
            120,
        )
        .unwrap();
    assert_eq!(p.result.view.cash.to_string(), "1000");
    assert!(p.result.reversible_cash_ids.is_empty());
    ledger.confirm(&p.token, 121).unwrap();
    assert_eq!(ledger.read(&a, 122).unwrap().cash_events.len(), 2);
}

#[test]
fn identity_trade_reversal_replays_cost_and_rejects_dependent_oversell() {
    use nanfeng_core::trade_executions::TradeSide;
    use nanfeng_storage::{
        financial_recovery,
        ledger_workflow::{Input, Ledger},
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let p = ledger
        .preview(
            Input::Account {
                label: "trade correction".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 10,
                evidence: "synthetic".into(),
            },
            100,
        )
        .unwrap();
    let account = ledger.confirm(&p.token, 101).unwrap().result.account.id;
    let buy = ledger
        .preview(
            Input::Trade {
                account: account.clone(),
                side: TradeSide::Buy,
                quantity: "2".parse().unwrap(),
                price: "10".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "1".parse().unwrap(),
                trade_ms: 20,
                settlement_ms: 30,
                evidence: "synthetic original buy".into(),
            },
            110,
        )
        .unwrap();
    ledger.confirm(&buy.token, 111).unwrap();
    let sell = ledger
        .preview(
            Input::Trade {
                account: account.clone(),
                side: TradeSide::Sell,
                quantity: "1".parse().unwrap(),
                price: "15".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "1".parse().unwrap(),
                trade_ms: 40,
                settlement_ms: 50,
                evidence: "synthetic original sell".into(),
            },
            130,
        )
        .unwrap();
    let original = ledger.confirm(&sell.token, 131).unwrap().result;
    let check = |s: &nanfeng_storage::ledger_workflow::Snapshot,
                 cash: &str,
                 qty: &str,
                 cost: &str,
                 realized: &str| {
        assert_eq!(s.view.cash.to_string(), cash);
        let p = &s.view.positions[0];
        assert_eq!(p.settled_quantity.to_string(), qty);
        assert_eq!(p.book_cost.to_string(), cost);
        assert_eq!(p.realized_pnl.to_string(), realized);
        assert!(s.cash_events.is_empty());
    };
    check(&original, "991", "1", "11", "2");
    assert_eq!(original.reversible_trade_ids.len(), 2);
    let other = ledger
        .preview(
            Input::Account {
                label: "other account".into(),
                opening: "0".parse().unwrap(),
                opening_ms: 10,
                evidence: "synthetic".into(),
            },
            135,
        )
        .unwrap();
    let other = ledger.confirm(&other.token, 136).unwrap().result.account.id;
    assert!(
        ledger
            .preview(
                Input::ReverseTrade {
                    account: other,
                    target: buy.token.clone(),
                    evidence: "synthetic wrong account".into()
                },
                137
            )
            .is_err()
    );

    let reverse = |target: &str| {
        serde_json::from_value::<Input>(serde_json::json!({"kind":"reverse_trade","account":account,"target":target,"evidence":"synthetic wrong execution; retain original"})).unwrap()
    };
    assert!(
        ledger
            .preview(reverse(&buy.token), 140)
            .unwrap_err()
            .contains("卖出数量超过可用持仓")
    );
    assert_eq!(ledger.read(&account, 141).unwrap().trades, original.trades);
    let pv = ledger.preview(reverse(&sell.token), 150).unwrap();
    check(&pv.result, "978", "2", "22", "0");
    ledger.cancel(&pv.token).unwrap();
    assert_eq!(ledger.read(&account, 151).unwrap().trades, original.trades);
    assert!(ledger.confirm(&pv.token, 152).is_err());
    let pv = ledger.preview(reverse(&sell.token), 160).unwrap();
    let reversed_sell = ledger.confirm(&pv.token, 161).unwrap().result;
    check(&reversed_sell, "978", "2", "22", "0");
    assert!(ledger.confirm(&pv.token, 162).unwrap().already_confirmed);
    assert!(ledger.preview(reverse(&sell.token), 163).is_err());
    let historical = ledger.read_at(&account, 80, 150).unwrap();
    check(&historical, "991", "1", "11", "2");
    assert_eq!(historical.trades, original.trades);
    let pv = ledger.preview(reverse(&buy.token), 170).unwrap();
    let final_state = ledger.confirm(&pv.token, 171).unwrap().result;
    check(&final_state, "1000", "0", "0", "0");
    assert_eq!(final_state.trades.len(), 4);
    for original_trade in &original.trades {
        assert_eq!(
            final_state
                .trades
                .iter()
                .find(|t| t.id == original_trade.id)
                .unwrap(),
            original_trade
        );
    }
    assert_eq!(final_state.trade_sources.len(), 4);
    assert_eq!(
        final_state.trade_sources[&buy.token],
        "synthetic original buy"
    );
    assert_eq!(
        final_state.trade_sources[&sell.token],
        "synthetic original sell"
    );
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(
        ledger.read(&account, 180).unwrap().trades,
        final_state.trades
    );
    let backup = ledger.backup_finance(&root.path().join("backups")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        200,
    )
    .unwrap();
    let (mut recovered, _) = pending.confirm(&pv.token, &grant, keys, 201).unwrap();
    assert_eq!(
        recovered.read(&account, 202).unwrap().trade_sources,
        final_state.trade_sources
    );
    assert!(
        recovered
            .preview(reverse(&buy.token), 203)
            .unwrap_err()
            .contains("只读")
    );
}

#[test]
fn identity_unsettled_trade_reversal_cannot_post_cash_at_later_settlement() {
    use nanfeng_core::trade_executions::TradeSide;
    use nanfeng_storage::ledger_workflow::{Input, Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let pv = ledger
        .preview(
            Input::Account {
                label: "unsettled correction".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 10,
                evidence: "synthetic".into(),
            },
            100,
        )
        .unwrap();
    let a = ledger.confirm(&pv.token, 101).unwrap().result.account.id;
    let buy = ledger
        .preview(
            Input::Trade {
                account: a.clone(),
                side: TradeSide::Buy,
                quantity: "2".parse().unwrap(),
                price: "10".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "1".parse().unwrap(),
                trade_ms: 20,
                settlement_ms: 500,
                evidence: "synthetic future settlement".into(),
            },
            110,
        )
        .unwrap();
    ledger.confirm(&buy.token, 111).unwrap();
    let before = ledger.read_at(&a, 120, 125).unwrap();
    assert_eq!(before.view.cash.to_string(), "1000");
    assert_eq!(before.view.positions[0].unsettled_quantity.to_string(), "2");
    assert_eq!(before.view.positions[0].book_cost.to_string(), "22");
    let pv = ledger
        .preview(
            Input::ReverseTrade {
                account: a.clone(),
                target: buy.token.clone(),
                evidence: "synthetic before settlement".into(),
            },
            130,
        )
        .unwrap();
    let out = ledger.confirm(&pv.token, 131).unwrap().result;
    assert_eq!(out.view.cash.to_string(), "1000");
    assert_eq!(out.view.positions[0].unsettled_quantity.to_string(), "0");
    assert_eq!(out.view.positions[0].book_cost.to_string(), "0");
    assert!(out.cash_events.is_empty());
    assert!(out.reversible_trade_ids.is_empty());
    let future = ledger.read_at(&a, 600, 600).unwrap();
    assert_eq!(future.view.cash.to_string(), "1000");
    assert_eq!(future.view.positions[0].settled_quantity.to_string(), "0");
    let past = ledger.read_at(&a, 120, 125).unwrap();
    assert_eq!(past.trades, before.trades);
    assert_eq!(past.trade_sources, before.trade_sources);
    assert_eq!(past.view.positions[0].unsettled_quantity.to_string(), "2");
    assert!(ledger.read_at(&a, 600, 125).is_err());
}

#[test]
fn settlement_overview_is_continuous_and_versioned() {
    use nanfeng_core::{
        market_intake::{Coverage, DataKind, Permission, SourceContract},
        securities::InstrumentKind,
        trade_executions::TradeSide,
    };
    use nanfeng_storage::{
        financial_recovery,
        financial_summary::Query,
        identity_valuation::Selection,
        ledger_workflow::{Input, Ledger},
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let pv = ledger
        .preview(
            Input::Account {
                label: "settlement overview".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 10,
                evidence: "synthetic".into(),
            },
            100,
        )
        .unwrap();
    let a = ledger.confirm(&pv.token, 101).unwrap().result.account.id;
    let sec = ledger
        .define_security(
            "SUMQA",
            "XNAS",
            "USD",
            "synthetic overview",
            "synthetic",
            InstrumentKind::Stock,
            "UTC",
            1,
            102,
        )
        .unwrap();
    let pv = ledger
        .preview_mapped(
            Input::Trade {
                account: a.clone(),
                side: TradeSide::Buy,
                quantity: "2".parse().unwrap(),
                price: "10".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "1".parse().unwrap(),
                trade_ms: 20,
                settlement_ms: 140,
                evidence: "synthetic pending buy".into(),
            },
            110,
            None,
            Some(sec.listing.clone()),
        )
        .unwrap();
    let buy = pv.token;
    ledger.confirm(&buy, 111).unwrap();
    let source = SourceContract {
        name: "synthetic overview".into(),
        version: "1".into(),
        kind: DataKind::Quote,
        permission: Permission::LocalUseDeclared,
        allows_cache: true,
        allows_display: true,
        coverage: Coverage::Partial,
        from_ms: 1,
        to_ms: 10000,
        delay_ms: Some(0),
    };
    ledger.archive_market_file(&sec.listing,0,"1970-01-01".into(),source.clone(),br#"{"kind":"quote","effective_ms":50,"price":"10","status":"derived_estimate","interval":"tick"}"#.to_vec(),140).unwrap();
    let mut session = source;
    session.kind = DataKind::Session;
    session.coverage = Coverage::Complete;
    ledger
        .archive_market_file(
            &sec.listing,
            0,
            "1970-01-01".into(),
            session,
            br#"{"kind":"session","effective_ms":50,"status":"trading"}"#.to_vec(),
            141,
        )
        .unwrap();
    let mut q = Query {
        currency: "USD".into(),
        at_ms: 100,
        known_ms: 150,
        market_offset: 0,
        market_max_age: 1000,
        fx_max_age: 1000,
        valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,
        fund_scope: None,
    };
    let mut legacy_q = q.clone();
    legacy_q.valuation_policy = Default::default();
    let legacy = ledger.reporting_summary(&legacy_q).unwrap();
    assert_eq!(legacy.total.unwrap().to_string(), "1020");
    let legacy_frozen = ledger
        .freeze_summary(&legacy_q, &legacy.fingerprint, 155)
        .unwrap();
    let legacy_bytes = serde_json::to_vec(&legacy_frozen).unwrap();
    assert!(
        !String::from_utf8(legacy_bytes.clone())
            .unwrap()
            .contains("valuation_policy")
    );
    let buy_only = ledger.reporting_summary(&q).unwrap();
    assert_eq!(buy_only.rows[0].cash.unwrap().to_string(), "1000");
    assert_eq!(
        buy_only.total.unwrap().to_string(),
        "998",
        "unsettled buy must not double-count cash and holdings"
    );
    let pv = ledger
        .preview_mapped(
            Input::Trade {
                account: a.clone(),
                side: TradeSide::Sell,
                quantity: "1".parse().unwrap(),
                price: "15".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "1".parse().unwrap(),
                trade_ms: 40,
                settlement_ms: 180,
                evidence: "synthetic pending sell".into(),
            },
            160,
            None,
            Some(sec.listing.clone()),
        )
        .unwrap();
    let sell = pv.token;
    ledger.confirm(&sell, 161).unwrap();
    q.known_ms = 250;
    for (at, cash, pending) in [(100, "1000", "-9"), (150, "978", "13"), (200, "991", "0")] {
        q.at_ms = at;
        let r = ledger.reporting_summary(&q).unwrap();
        assert_eq!(r.rows[0].cash.unwrap().to_string(), cash);
        assert_eq!(r.total.unwrap().to_string(), "1001");
        let part = r.rows[0].settlement.as_ref().unwrap();
        assert_eq!(part.pending_cash.to_string(), pending);
        assert_eq!(part.valuation_cash.to_string(), "991");
    }
    let r = ledger.reporting_summary(&q).unwrap();
    let frozen = ledger.freeze_summary(&q, &r.fingerprint, 260).unwrap();
    let source = ledger
        .valuation_portfolio_source(
            &frozen.id,
            &Selection {
                catalog: sec.catalog.clone(),
                entity: sec.instrument.clone(),
            },
        )
        .unwrap();
    assert_eq!(source.summary_id, frozen.id);
    assert_eq!(source.summary_fingerprint, frozen.report.fingerprint);
    assert_eq!(source.as_of_ms, 200);
    assert_eq!(source.report_currency, "USD");
    assert_eq!(source.investable_cash.to_string(), "991");
    assert_eq!(source.portfolio_value.to_string(), "1001");
    assert_eq!(source.position_value.to_string(), "10");
    let mut missing_fx = q.clone();
    missing_fx.currency = "EUR".into();
    assert!(
        ledger
            .reporting_summary(&missing_fx)
            .unwrap()
            .total
            .is_none()
    );
    let mut stale = q.clone();
    stale.market_max_age = 1;
    assert!(ledger.reporting_summary(&stale).unwrap().total.is_none());
    for (target, now) in [(sell, 270), (buy, 280)] {
        let pv = ledger
            .preview(
                Input::ReverseTrade {
                    account: a.clone(),
                    target,
                    evidence: "synthetic cancellation".into(),
                },
                now,
            )
            .unwrap();
        ledger.confirm(&pv.token, now + 1).unwrap();
    }
    stale.known_ms = 300;
    let zero = ledger.reporting_summary(&stale).unwrap();
    assert_eq!(zero.rows[0].holdings.unwrap().to_string(), "0");
    assert_eq!(zero.total.unwrap().to_string(), "1000");
    assert!(ledger.read(&a, 300).unwrap().cash_events.is_empty());
    let history = ledger.summary_history().unwrap();
    assert_eq!(
        serde_json::to_vec(history.iter().find(|v| v.id == legacy_frozen.id).unwrap()).unwrap(),
        legacy_bytes
    );
    assert_eq!(history[0].id, frozen.id);
    let backup = ledger.backup_finance(&root.path().join("backups")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        310,
    )
    .unwrap();
    let (mut recovered, _) = pending.confirm(&pv.token, &grant, keys, 311).unwrap();
    assert_eq!(
        serde_json::to_value(recovered.summary_history().unwrap()).unwrap(),
        serde_json::to_value(history).unwrap()
    );
    assert!(
        recovered
            .freeze_summary(&stale, &zero.fingerprint, 312)
            .is_err()
    );
}

#[test]
fn fund_reinvestment_uses_internal_value_and_stable_source() {
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
    use nanfeng_storage::{identity_fund_orders::Draft, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let platform = ledger
        .configure_fund(
            FundPlatform::Southern,
            true,
            "synthetic reinvestment".into(),
            true,
            100,
        )
        .unwrap();
    let raw=br#"{"version":1,"fund_code":"REINVEST","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec();
    let file = ledger
        .archive_fund(&platform.id, "source.json".into(), raw, true, 170)
        .unwrap();
    ledger
        .confirm_fund(&file.id, &file.raw_sha256, true, 180)
        .unwrap();
    let draft = Draft {
        distribution_ref: Some("SYN-DIV-1".into()),
        corrects: None,
        statement_id: file.id.clone(),
        kind: FundOrderKind::ReinvestDividend,
        currency: "CNY".into(),
        amount: Some("4".parse().unwrap()),
        shares: None,
        order_ms: 190,
        estimate: None,
        estimate_ms: None,
        reason: "synthetic reinvestment notice".into(),
    };
    let mut base = draft.clone();
    base.kind = FundOrderKind::Subscribe;
    base.distribution_ref = None;
    base.amount = Some("20".parse().unwrap());
    base.order_ms = 100;
    let base_preview = ledger.prepare_fund_order(base, 181).unwrap();
    ledger
        .finish_fund_order_preview(&base_preview, true, 182)
        .unwrap();
    let raw=serde_json::to_vec(&serde_json::json!({"order_id":base_preview.id(),"shares":"10","value":"20","nav":"2","confirmation_ms":140,"nav_ms":140,"disclosure_ms":145,"status":"confirmed"})).unwrap();
    let confirmation = ledger
        .archive_fund_confirmation(base_preview.id(), "buy-confirm.json".into(), raw, true, 185)
        .unwrap();
    let cp = ledger
        .prepare_fund_confirmation(&confirmation.id, 186)
        .unwrap();
    ledger.finish_fund_order_preview(&cp, true, 187).unwrap();
    let prior = serde_json::to_value(ledger.fund_order_view(188).unwrap()).unwrap();
    let cancelled = ledger.prepare_fund_order(draft.clone(), 200).unwrap();
    ledger
        .finish_fund_order_preview(&cancelled, false, 201)
        .unwrap();
    let pv = ledger.prepare_fund_order(draft.clone(), 202).unwrap();
    ledger.finish_fund_order_preview(&pv, true, 203).unwrap();
    let pending = ledger.fund_order_view(204).unwrap();
    let projection = serde_json::to_value(&pending.rows[0].projection).unwrap();
    assert_eq!(projection["projection"]["confirmed_shares"], "10");
    let wire = serde_json::json!({"order_id":pv.id(),"distribution_ref":"SYN-DIV-1","shares":"2","value":"4","nav":"2","confirmation_ms":210,"nav_ms":210,"disclosure_ms":211,"status":"confirmed"});
    let mut wrong = wire.clone();
    wrong["distribution_ref"] = "WRONG".into();
    let bad = ledger
        .archive_fund_confirmation(
            pv.id(),
            "wrong-ref.json".into(),
            serde_json::to_vec(&wrong).unwrap(),
            true,
            220,
        )
        .unwrap();
    assert!(!bad.issues.is_empty());
    assert!(ledger.prepare_fund_confirmation(&bad.id, 221).is_err());
    let file2 = ledger
        .archive_fund_confirmation(
            pv.id(),
            "reinvestment.json".into(),
            serde_json::to_vec(&wire).unwrap(),
            true,
            222,
        )
        .unwrap();
    assert!(file2.issues.is_empty());
    assert_eq!(
        ledger
            .archive_fund_confirmation(pv.id(), "retry.json".into(), file2.raw.clone(), true, 223)
            .unwrap()
            .id,
        file2.id
    );
    let preview = ledger.prepare_fund_confirmation(&file2.id, 224).unwrap();
    ledger
        .finish_fund_order_preview(&preview, false, 225)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&ledger.fund_order_view(225).unwrap().rows[0].projection).unwrap()["projection"]
            ["confirmed_shares"],
        "10"
    );
    let preview = ledger.prepare_fund_confirmation(&file2.id, 226).unwrap();
    ledger
        .finish_fund_order_preview(&preview, true, 227)
        .unwrap();
    assert!(
        ledger
            .finish_fund_order_preview(&preview, true, 228)
            .is_err()
    );
    let duplicate = ledger.prepare_fund_order(draft.clone(), 229).unwrap();
    assert!(
        ledger
            .finish_fund_order_preview(&duplicate, true, 230)
            .is_err()
    );
    let view = ledger.fund_order_view(240).unwrap();
    assert_eq!(view.rows.len(), 2);
    let result = serde_json::to_value(&view.rows[0].projection).unwrap();
    assert_eq!(result["projection"]["confirmed_shares"], "12");
    assert_eq!(result["projection"]["book_cost"], "24");
    assert_eq!(result["projection"]["cash_dividend_entitlement"], "0");
    assert_eq!(
        serde_json::to_value(&view.rows[0].confirmation).unwrap(),
        prior["rows"][0]["confirmation"]
    );
    let orders: Vec<_> = view
        .rows
        .iter()
        .map(|r| r.candidate.order.clone())
        .collect();
    let confirmations: Vec<_> = view
        .rows
        .iter()
        .filter_map(|r| r.confirmation.as_ref().map(|c| c.confirmation.clone()))
        .collect();
    let effects = nanfeng_core::fund_cash_effects::derive(&orders, &confirmations, 240);
    let effects = serde_json::to_value(effects).unwrap();
    assert_eq!(effects["effects"][0]["kind"], "external_outflow");
    assert_eq!(effects["effects"][0]["amount"], "20");
    assert_eq!(effects["effects"][1]["kind"], "internal_reinvestment");
    assert_eq!(effects["effects"][1]["amount"], "4");
    let before = serde_json::to_value(&view).unwrap();
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(
        serde_json::to_value(ledger.fund_order_view(240).unwrap()).unwrap(),
        before
    );
    let backup = ledger.backup_finance(&root.path().join("backups")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        251,
    )
    .unwrap();
    let (mut recovered, _) = pending.confirm(&pv.token, &grant, keys, 252).unwrap();
    assert_eq!(
        serde_json::to_value(recovered.fund_order_view(240).unwrap()).unwrap(),
        before
    );
    assert!(recovered.prepare_fund_order(draft, 253).is_err());
    assert!(
        recovered
            .archive_fund_confirmation(
                &file2.order_id,
                "blocked.json".into(),
                file2.raw.clone(),
                true,
                253
            )
            .is_err()
    );
    assert!(recovered.prepare_fund_confirmation(&file2.id, 253).is_err());
    assert!(
        recovered
            .finish_fund_order_preview(&preview, true, 253)
            .is_err()
    );
}

#[test]
fn identity_cash_dividend_requires_independent_confirmation_without_creating_cash() {
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
    use nanfeng_storage::{identity_fund_orders::Draft, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let platform = ledger
        .configure_fund(
            FundPlatform::Southern,
            true,
            "synthetic cash dividend".into(),
            true,
            100,
        )
        .unwrap();
    let statement = ledger
        .archive_fund(
            &platform.id,
            "source.json".into(),
            br#"{"version":1,"fund_code":"DIVIDEND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec(),
            true,
            170,
        )
        .unwrap();
    ledger
        .confirm_fund(&statement.id, &statement.raw_sha256, true, 180)
        .unwrap();
    let base = ledger
        .prepare_fund_order(
            Draft {
                statement_id: statement.id.clone(),
                kind: FundOrderKind::Subscribe,
                currency: "CNY".into(),
                amount: Some("20".parse().unwrap()),
                shares: None,
                order_ms: 181,
                estimate: None,
                estimate_ms: None,
                reason: "synthetic base subscription".into(),
                distribution_ref: None,
                corrects: None,
            },
            181,
        )
        .unwrap();
    ledger.finish_fund_order_preview(&base, true, 182).unwrap();
    let base_file = ledger
        .archive_fund_confirmation(
            base.id(),
            "base-confirmation.json".into(),
            serde_json::to_vec(&serde_json::json!({
                "order_id": base.id(),
                "shares": "10",
                "value": "20",
                "nav": "2",
                "confirmation_ms": 183,
                "nav_ms": 183,
                "disclosure_ms": 184,
                "status": "confirmed"
            }))
            .unwrap(),
            true,
            185,
        )
        .unwrap();
    let base_confirmation = ledger
        .prepare_fund_confirmation(&base_file.id, 186)
        .unwrap();
    ledger
        .finish_fund_order_preview(&base_confirmation, true, 187)
        .unwrap();
    let candidate = ledger
        .prepare_fund_order(
            Draft {
                statement_id: statement.id.clone(),
                kind: FundOrderKind::CashDividend,
                currency: "CNY".into(),
                amount: Some("4".parse().unwrap()),
                shares: None,
                order_ms: 190,
                estimate: None,
                estimate_ms: None,
                reason: "synthetic cash dividend notice".into(),
                distribution_ref: None,
                corrects: None,
            },
            200,
        )
        .expect("cash dividend should be a local candidate");
    ledger
        .finish_fund_order_preview(&candidate, true, 201)
        .unwrap();
    let file = ledger
        .archive_fund_confirmation(
            candidate.id(),
            "cash-dividend.json".into(),
            serde_json::to_vec(&serde_json::json!({
                "order_id": candidate.id(),
                "shares": null,
                "value": "4",
                "nav": null,
                "confirmation_ms": 210,
                "nav_ms": null,
                "disclosure_ms": 211,
                "status": "confirmed"
            }))
            .unwrap(),
            true,
            220,
        )
        .unwrap();
    assert!(file.issues.is_empty(), "{:?}", file.issues);
    let confirmation = ledger.prepare_fund_confirmation(&file.id, 221).unwrap();
    ledger
        .finish_fund_order_preview(&confirmation, true, 222)
        .unwrap();
    let before = serde_json::to_value(ledger.fund_order_view(230).unwrap()).unwrap();
    let row = before["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["candidate"]["id"] == candidate.id())
        .unwrap();
    assert_eq!(
        row["projection"]["projection"]["confirmed_shares"], "10",
        "{row}"
    );
    assert_eq!(row["projection"]["projection"]["book_cost"], "20");
    assert_eq!(
        row["projection"]["projection"]["cash_dividend_entitlement"],
        "4"
    );
    let view = ledger.fund_order_view(230).unwrap();
    let orders: Vec<_> = view
        .rows
        .iter()
        .map(|row| row.candidate.order.clone())
        .collect();
    let confirmations: Vec<_> = view
        .rows
        .iter()
        .filter_map(|row| {
            row.confirmation
                .as_ref()
                .map(|value| value.confirmation.clone())
        })
        .collect();
    let effects = serde_json::to_value(nanfeng_core::fund_cash_effects::derive(
        &orders,
        &confirmations,
        230,
    ))
    .unwrap();
    assert!(
        effects["effects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|effect| { effect["kind"] == "external_inflow" && effect["amount"] == "4" })
    );
    let backup = ledger.backup_finance(&root.path().join("backups")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(
        serde_json::to_value(reopened.fund_order_view(230).unwrap()).unwrap(),
        before
    );
    let (pending, preview) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        240,
    )
    .unwrap();
    let (mut recovered, _) = pending.confirm(&preview.token, &grant, keys, 241).unwrap();
    assert_eq!(
        serde_json::to_value(recovered.fund_order_view(230).unwrap()).unwrap(),
        before
    );
    assert!(
        recovered
            .prepare_fund_order(
                Draft {
                    statement_id: statement.id,
                    kind: FundOrderKind::CashDividend,
                    currency: "CNY".into(),
                    amount: Some("4".parse().unwrap()),
                    shares: None,
                    order_ms: 242,
                    estimate: None,
                    estimate_ms: None,
                    reason: "readonly dividend".into(),
                    distribution_ref: None,
                    corrects: None,
                },
                242,
            )
            .is_err()
    );
}

#[test]
fn identity_fund_termination_preview_cancel_idempotence_and_late_confirmation() {
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
    use nanfeng_storage::{identity_fund_orders::Draft, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let profile = ledger
        .configure_fund(
            FundPlatform::Southern,
            true,
            "local synthetic".into(),
            true,
            100,
        )
        .unwrap();
    let raw=br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec();
    let file = ledger
        .archive_fund(&profile.id, "statement.json".into(), raw, true, 170)
        .unwrap();
    let draft = Draft {
        distribution_ref: None,
        corrects: None,
        statement_id: file.id.clone(),
        kind: FundOrderKind::Subscribe,
        currency: "CNY".into(),
        amount: Some("20".parse().unwrap()),
        shares: None,
        order_ms: 100,
        estimate: Some("21".parse().unwrap()),
        estimate_ms: Some(140),
        reason: "explicit independent local request".into(),
    };
    assert!(ledger.prepare_fund_order(draft.clone(), 175).is_err());
    let _old = ledger
        .confirm_fund(&file.id, &file.raw_sha256, true, 180)
        .unwrap();

    use nanfeng_core::fund_orders::{OrderLifecycle, TerminationKind};
    use nanfeng_storage::identity_fund_orders::TerminationDraft;
    let pv = ledger.prepare_fund_order(draft.clone(), 181).unwrap();
    ledger.finish_fund_order_preview(&pv, true, 182).unwrap();
    let order_id = pv.id().to_string();
    let td = TerminationDraft {
        order_id: order_id.clone(),
        kind: TerminationKind::LocalWithdrawal,
        reason: "local cancellation only".into(),
        effective_ms: 185,
        source_file: None,
    };
    let cancelled = ledger.prepare_fund_termination(td.clone(), 186).unwrap();
    ledger
        .finish_fund_order_preview(&cancelled, false, 187)
        .unwrap();
    assert!(matches!(
        ledger.fund_order_view(190).unwrap().rows[0].lifecycle,
        OrderLifecycle::Pending
    ));
    let late=ledger.archive_fund_confirmation(&order_id,"actual.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":order_id,"shares":"10","value":"20","nav":"2","confirmation_ms":145,"nav_ms":140,"disclosure_ms":146,"status":"confirmed"})).unwrap(),true,188).unwrap();
    let stale_confirmation = ledger.prepare_fund_confirmation(&late.id, 189).unwrap();
    let terminal = ledger.prepare_fund_termination(td.clone(), 190).unwrap();
    ledger
        .finish_fund_order_preview(&terminal, true, 191)
        .unwrap();
    ledger
        .finish_fund_order_preview(&terminal, true, 192)
        .unwrap();
    assert!(
        ledger
            .finish_fund_order_preview(&stale_confirmation, true, 193)
            .is_err()
    );
    assert!(ledger.prepare_fund_confirmation(&late.id, 194).is_err());
    assert!(ledger.prepare_fund_termination(td, 194).is_err());
    assert!(matches!(
        ledger.fund_order_view(184).unwrap().rows[0].lifecycle,
        OrderLifecycle::Pending
    ));
    let view = ledger.fund_order_view(195).unwrap();
    assert!(matches!(
        view.rows[0].lifecycle,
        OrderLifecycle::Terminated(_)
    ));
    assert!(view.rows[0].confirmation.is_none());
    assert_eq!(
        view.facts
            .iter()
            .filter(|f| matches!(
                f,
                nanfeng_storage::identity_fund_orders::Fact::Terminated { .. }
            ))
            .count(),
        1
    );
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert!(matches!(
        ledger.fund_order_view(196).unwrap().rows[0].lifecycle,
        OrderLifecycle::Terminated(_)
    ));
}

#[test]
fn identity_fund_external_termination_race_archive_and_recovery() {
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
    use nanfeng_storage::{identity_fund_orders::Draft, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let profile = ledger
        .configure_fund(
            FundPlatform::Southern,
            true,
            "local synthetic".into(),
            true,
            100,
        )
        .unwrap();
    let raw=br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec();
    let file = ledger
        .archive_fund(&profile.id, "statement.json".into(), raw, true, 170)
        .unwrap();
    let draft = Draft {
        distribution_ref: None,
        corrects: None,
        statement_id: file.id.clone(),
        kind: FundOrderKind::Subscribe,
        currency: "CNY".into(),
        amount: Some("20".parse().unwrap()),
        shares: None,
        order_ms: 100,
        estimate: Some("21".parse().unwrap()),
        estimate_ms: Some(140),
        reason: "explicit independent local request".into(),
    };
    assert!(ledger.prepare_fund_order(draft.clone(), 175).is_err());
    let _old = ledger
        .confirm_fund(&file.id, &file.raw_sha256, true, 180)
        .unwrap();

    use nanfeng_core::fund_orders::{OrderLifecycle, TerminationKind};
    use nanfeng_storage::identity_fund_orders::{Preview, TerminationDraft};
    let mut last = None;
    for (n, kind) in [
        TerminationKind::SourceCancelled,
        TerminationKind::SourceFailed,
        TerminationKind::SourceCancelled,
    ]
    .into_iter()
    .enumerate()
    {
        let mut d = draft.clone();
        d.reason = format!("independent request {n}");
        d.order_ms = 101 + n as i64;
        let p = ledger.prepare_fund_order(d, 181).unwrap();
        let o = match &p {
            Preview::Candidate(c) => c.order.clone(),
            _ => panic!(),
        };
        ledger.finish_fund_order_preview(&p, true, 182).unwrap();
        let raw = |source: &str| {
            serde_json::to_vec(&serde_json::json!({"order_id":o.id,"order_source_fingerprint":source,"kind":kind,"reason":"independent cancellation/failure notice","source":"synthetic batch","source_ref":"batch-1","effective_ms":185})).unwrap()
        };
        let bad = ledger
            .archive_fund_termination(&o.id, "wrong.json".into(), raw(&"a".repeat(64)), true, 186)
            .unwrap();
        assert!(!bad.issues.is_empty());
        let mut td = TerminationDraft {
            order_id: o.id.clone(),
            kind,
            reason: "from source".into(),
            effective_ms: 185,
            source_file: Some(bad.id),
        };
        assert!(ledger.prepare_fund_termination(td.clone(), 187).is_err());
        let file = ledger
            .archive_fund_termination(
                &o.id,
                "notice.json".into(),
                raw(&o.source_fingerprint),
                true,
                188,
            )
            .unwrap();
        assert!(file.issues.is_empty());
        td.source_file = Some(file.id);
        assert!(matches!(
            ledger
                .fund_order_view(189)
                .unwrap()
                .rows
                .iter()
                .find(|r| r.candidate.id == o.id)
                .unwrap()
                .lifecycle,
            OrderLifecycle::Pending
        ));
        let tp = ledger.prepare_fund_termination(td, 190).unwrap();
        if n == 0 {
            let f=ledger.archive_fund_confirmation(&o.id,"confirmation.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":o.id,"shares":"10","value":"20","nav":"2","confirmation_ms":145,"nav_ms":140,"disclosure_ms":146,"status":"confirmed"})).unwrap(),true,191).unwrap();
            let cp = ledger.prepare_fund_confirmation(&f.id, 192).unwrap();
            ledger.finish_fund_order_preview(&cp, true, 193).unwrap();
            assert!(ledger.finish_fund_order_preview(&tp, true, 194).is_err());
        } else {
            ledger.finish_fund_order_preview(&tp, true, 191).unwrap();
            last = Some(tp);
        }
    }
    let before = serde_json::to_value(ledger.fund_order_view(200).unwrap()).unwrap();
    let backups = root.path().join("backups");
    std::fs::create_dir(&backups).unwrap();
    let backup = ledger.backup_finance(&backups).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(&backup.package_path).unwrap(),
        &code,
        201,
    )
    .unwrap();
    let (mut ledger, _workspace) = pending
        .confirm(&pv.token, &grant, keys.clone(), 202)
        .unwrap();
    let tp = last.unwrap();
    assert!(ledger.finish_fund_order_preview(&tp, true, 202).is_err());
    let td = TerminationDraft {
        order_id: tp.id().into(),
        kind: TerminationKind::LocalWithdrawal,
        reason: "readonly".into(),
        effective_ms: 200,
        source_file: None,
    };
    assert!(ledger.prepare_fund_termination(td, 202).is_err());
    assert!(
        ledger
            .archive_fund_termination(tp.id(), "readonly.json".into(), b"{}".to_vec(), true, 202)
            .is_err()
    );
    assert_eq!(
        serde_json::to_value(ledger.fund_order_view(200).unwrap()).unwrap(),
        before
    );
}

#[test]
fn identity_fund_settlement_create_link_actual_dates_and_historical_recovery() {
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
    use nanfeng_storage::{identity_fund_orders::Draft, ledger_workflow::Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let profile = ledger
        .configure_fund(
            FundPlatform::Southern,
            true,
            "local synthetic".into(),
            true,
            100,
        )
        .unwrap();
    let raw=br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec();
    let file = ledger
        .archive_fund(&profile.id, "statement.json".into(), raw, true, 170)
        .unwrap();
    let draft = Draft {
        distribution_ref: None,
        corrects: None,
        statement_id: file.id.clone(),
        kind: FundOrderKind::Subscribe,
        currency: "CNY".into(),
        amount: Some("20".parse().unwrap()),
        shares: None,
        order_ms: 100,
        estimate: Some("21".parse().unwrap()),
        estimate_ms: Some(140),
        reason: "explicit independent local request".into(),
    };
    assert!(ledger.prepare_fund_order(draft.clone(), 175).is_err());
    let _old = ledger
        .confirm_fund(&file.id, &file.raw_sha256, true, 180)
        .unwrap();

    use nanfeng_storage::{
        fund_settlements::{Choice, Draft as CashDraft},
        ledger_workflow::Input,
    };
    let profile_key = p.key();
    let ap = ledger
        .preview_mapped(
            Input::Account {
                label: "independent fund cash".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 50,
                evidence: "synthetic opening".into(),
            },
            181,
            Some("CNY".into()),
            None,
        )
        .unwrap();
    let account = ledger.confirm(&ap.token, 182).unwrap().result.account.id;
    let mut frozen = None;
    for n in 0..2 {
        let mut d = draft.clone();
        d.order_ms = 100 + n;
        d.reason = format!("settlement request {n}");
        let p = ledger.prepare_fund_order(d, 183 + n * 100).unwrap();
        let order = match &p {
            nanfeng_storage::identity_fund_orders::Preview::Candidate(p) => p.order.clone(),
            _ => panic!(),
        };
        ledger
            .finish_fund_order_preview(&p, true, 184 + n * 100)
            .unwrap();
        let f=ledger.archive_fund_confirmation(&order.id,"confirm.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":"10","value":"20","nav":"2","confirmation_ms":145,"nav_ms":140,"disclosure_ms":146,"status":"confirmed"})).unwrap(),true,185+n*100).unwrap();
        let cp = ledger
            .prepare_fund_confirmation(&f.id, 186 + n * 100)
            .unwrap();
        ledger
            .finish_fund_order_preview(&cp, true, 187 + n * 100)
            .unwrap();
        let event = if n == 1 {
            let p = ledger
                .preview(
                    Input::Cash {
                        account: account.clone(),
                        amount: "-22".parse().unwrap(),
                        effective_ms: 141,
                        order: 1,
                        evidence: "manual bank debit already recorded".into(),
                    },
                    188 + n * 100,
                )
                .unwrap();
            let id = p.token.clone();
            ledger.confirm(&p.token, 189 + n * 100).unwrap();
            Some(id)
        } else {
            None
        };
        let wire = serde_json::json!({"order_id":order.id,"confirmation_id":f.id,"order_source_fingerprint":order.source_fingerprint,"confirmation_evidence_fingerprint":f.raw_sha256,"currency":"CNY","source":"synthetic-bank","source_ref":format!("debit-{n}"),"status":"settled","settlement_ms":140+n,"actual_amount":"22","fee_amount":"2"});
        let sf = ledger
            .archive_fund_settlement(
                &order.id,
                "debit.json".into(),
                serde_json::to_vec(&wire).unwrap(),
                true,
                190 + n * 100,
            )
            .unwrap();
        let before = ledger.read(&account, 191 + n * 100).unwrap();
        let cd = CashDraft {
            file_id: sf.id.clone(),
            cash_account: account.clone(),
            choice: event.clone().map_or(
                Choice::Create {
                    business_order: 1,
                    order_domain: "synthetic bank ordering".into(),
                },
                |cash_event_id| Choice::Link { cash_event_id },
            ),
            reason: "independent actual debit includes explicit fee".into(),
        };
        let p = ledger
            .prepare_fund_settlement(cd.clone(), 192 + n * 100)
            .unwrap();
        assert_eq!(p.amounts.cash_amount.to_string(), "-22");
        assert_eq!(p.amounts.unexplained_difference.unwrap().to_string(), "0");
        assert_eq!(
            p.amounts.portfolio_flow,
            nanfeng_core::cash_analysis::FlowKind::Uncertain
        );
        ledger
            .finish_fund_settlement(&p, false, 193 + n * 100)
            .unwrap();
        assert_eq!(
            ledger.read(&account, 193 + n * 100).unwrap().view.cash,
            before.view.cash
        );
        assert_eq!(
            ledger.fund_settlement_view().unwrap().receipts.len(),
            n as usize
        );
        if n == 0 {
            drop(ledger);
            let mut vault = nanfeng_storage::managed::ManagedVault::open(
                &parent.join(&profile_key),
                keys.clone(),
            )
            .unwrap();
            vault.database().write(|tx|tx.execute_batch("CREATE TRIGGER reject_settlement_receipt BEFORE INSERT ON fund_settlement_receipts BEGIN SELECT RAISE(ABORT,'injected final receipt failure');END;")).unwrap();
            drop(vault);
            ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
            assert!(ledger.finish_fund_settlement(&p, true, 194).is_err());
            assert_eq!(
                ledger.read(&account, 194).unwrap().view.cash.to_string(),
                "1000"
            );
            assert!(ledger.fund_settlement_view().unwrap().receipts.is_empty());
            drop(ledger);
            let mut vault = nanfeng_storage::managed::ManagedVault::open(
                &parent.join(&profile_key),
                keys.clone(),
            )
            .unwrap();
            for table in ["cash_commands", "cash_events", "cash_source_bindings"] {
                assert_eq!(
                    vault
                        .database()
                        .read(|cn| cn.query_row(
                            &format!("SELECT count(*) FROM {table}"),
                            [],
                            |r| r.get::<_, i64>(0)
                        ))
                        .unwrap(),
                    0
                )
            }
            vault
                .database()
                .write(|tx| tx.execute_batch("DROP TRIGGER reject_settlement_receipt"))
                .unwrap();
            drop(vault);
            ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        }
        ledger
            .finish_fund_settlement(&p, true, 194 + n * 100)
            .unwrap();
        ledger
            .finish_fund_settlement(&p, true, 195 + n * 100)
            .unwrap();
        assert!(ledger.prepare_fund_settlement(cd, 196 + n * 100).is_err());
        let view = ledger.fund_settlement_view().unwrap();
        assert_eq!(view.receipts.len(), n as usize + 1);
        assert_eq!(view.receipts[n as usize].cash_status, "linked_current");
        if let Some(ref old) = frozen {
            assert_eq!(&view.receipts[0].receipt, old)
        } else {
            frozen = Some(view.receipts[0].receipt.clone())
        }
        let final_snapshot = ledger.read(&account, 197 + n * 100).unwrap();
        assert_eq!(final_snapshot.cash_events.len(), n as usize + 1);
        assert_eq!(
            final_snapshot.view.cash.to_string(),
            if n == 0 { "978" } else { "956" }
        );
        assert_eq!(
            ledger
                .read_at(&account, 139, 197 + n * 100)
                .unwrap()
                .view
                .cash
                .to_string(),
            "1000"
        );
        if let Some(target) = event {
            let rp = ledger
                .preview(
                    Input::ReverseCash {
                        account: account.clone(),
                        target,
                        evidence: "synthetic correction after binding".into(),
                    },
                    198 + n * 100,
                )
                .unwrap();
            ledger.confirm(&rp.token, 199 + n * 100).unwrap();
            assert_eq!(
                ledger.fund_settlement_view().unwrap().receipts[1].cash_status,
                "cash_revised_or_reversed_review_required"
            );
            assert_eq!(
                ledger
                    .read(&account, 200 + n * 100)
                    .unwrap()
                    .view
                    .cash
                    .to_string(),
                "978"
            );
        }
    }
    let frozen = serde_json::to_value(ledger.fund_settlement_view().unwrap()).unwrap();
    use nanfeng_storage::business_alerts::Choice as AlertChoice;
    let settlement_view = ledger.fund_settlement_view().unwrap();
    let good_id = &settlement_view.receipts[0].receipt.preview.id;
    let broken_id = &settlement_view.receipts[1].receipt.preview.id;
    assert!(ledger.fund_settlement_alert_view().unwrap().is_empty());
    assert!(ledger.handle_fund_settlement_alert(good_id, AlertChoice::Acknowledge, None, "", 301).is_err());
    assert!(ledger.handle_fund_settlement_alert("unknown-receipt", AlertChoice::Acknowledge, None, "", 301).is_err());
    let acknowledged = ledger.handle_fund_settlement_alert(broken_id, AlertChoice::Acknowledge, None, "", 301).unwrap();
    assert_eq!(acknowledged.receipt_id, *broken_id);
    assert_eq!(ledger.fund_settlement_alert_view().unwrap(), vec![acknowledged]);
    assert!(ledger.handle_fund_settlement_alert(broken_id, AlertChoice::Snooze, Some(300), "", 302).is_err());
    ledger.handle_fund_settlement_alert(broken_id, AlertChoice::Snooze, Some(400), "等待银行复核", 302).unwrap();
    assert!(ledger.handle_fund_settlement_alert(broken_id, AlertChoice::Close, None, "", 303).is_err());
    ledger.handle_fund_settlement_alert(broken_id, AlertChoice::Close, None, "已另行记录差异", 303).unwrap();
    let alert_history = ledger.fund_settlement_alert_view().unwrap();
    assert_eq!(alert_history.len(), 3);
    assert_eq!(serde_json::to_value(ledger.fund_settlement_view().unwrap()).unwrap(), frozen);
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        501,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), 502)
        .unwrap();
    assert_eq!(
        serde_json::to_value(copy.fund_settlement_view().unwrap()).unwrap(),
        frozen
    );
    assert_eq!(copy.fund_settlement_alert_view().unwrap(), alert_history);
    let receipt = copy.fund_settlement_view().unwrap().receipts[0]
        .receipt
        .clone();
    assert!(
        copy.finish_fund_settlement(&receipt.preview, true, 503)
            .is_err()
    );
    assert!(
        copy.prepare_fund_settlement(receipt.preview.draft.clone(), 503)
            .is_err()
    );
    assert!(
        copy.archive_fund_settlement(
            &receipt.preview.order.id,
            "deny.json".into(),
            b"{}".to_vec(),
            true,
            503
        )
        .is_err()
    );
    drop(copy);
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(
        serde_json::to_value(ledger.fund_settlement_view().unwrap()).unwrap(),
        frozen
    );
    assert_eq!(ledger.fund_settlement_alert_view().unwrap(), alert_history);
}

#[test]
fn explicit_fund_accounts_same_platform_same_fund_are_independent() {
    use nanfeng_core::fund_platforms::FundPlatform as P;
    use nanfeng_storage::ledger_workflow::Ledger;
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let a = ledger
        .configure_fund_account(
            P::Southern,
            None,
            "A".into(),
            true,
            "explicit fixture A".into(),
            true,
            100,
        )
        .unwrap();
    let b = ledger
        .configure_fund_account(
            P::Southern,
            None,
            "B".into(),
            true,
            "explicit fixture B".into(),
            true,
            101,
        )
        .unwrap();
    assert_ne!(
        a.account_reference, b.account_reference,
        "same-platform accounts must not share one logical holding scope"
    );
    let raw=br#"{"version":1,"fund_code":"SAME","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec();
    let af = ledger
        .archive_fund(&a.id, "a.json".into(), raw.clone(), true, 170)
        .unwrap();
    let bf = ledger
        .archive_fund(&b.id, "b.json".into(), raw, true, 171)
        .unwrap();
    let ar = ledger
        .confirm_fund(&af.id, &af.raw_sha256, true, 180)
        .unwrap();
    let br = ledger
        .confirm_fund(&bf.id, &bf.raw_sha256, true, 181)
        .unwrap();
    assert_eq!(ar.report.snapshot.account, a.account_reference);
    assert_eq!(br.report.snapshot.account, b.account_reference);
    assert_eq!(ar.report.snapshot.fund, br.report.snapshot.fund);
    assert_ne!(af.id, bf.id);

    use nanfeng_core::fund_orders::FundOrderKind;
    use nanfeng_storage::{
        fund_settlements::{Choice, Draft as CashDraft},
        identity_fund_orders::{Draft, Preview},
        ledger_workflow::Input,
    };
    let before = serde_json::to_value(ledger.fund_view().unwrap()).unwrap();
    assert!(
        ledger
            .configure_fund_account(
                P::Southern,
                None,
                "rollback".into(),
                true,
                "".into(),
                true,
                182
            )
            .is_err()
    );
    assert_eq!(
        before,
        serde_json::to_value(ledger.fund_view().unwrap()).unwrap()
    );
    assert!(
        ledger
            .configure_fund_account(
                P::Ccb,
                Some(a.account_reference.clone()),
                "A".into(),
                true,
                "wrong platform".into(),
                true,
                182
            )
            .is_err()
    );
    let mut first = None;
    for (n, (profile, file)) in [(&a, &af), (&b, &bf)].into_iter().enumerate() {
        let now = 190 + n as i64 * 100;
        let d = Draft {
            statement_id: file.id.clone(),
            kind: FundOrderKind::Subscribe,
            currency: "CNY".into(),
            amount: Some("20".parse().unwrap()),
            shares: None,
            order_ms: 100,
            estimate: None,
            estimate_ms: None,
            reason: format!("separate account {n}"),
            distribution_ref: None,
            corrects: None,
        };
        let preview = ledger.prepare_fund_order(d, now).unwrap();
        let order = match &preview {
            Preview::Candidate(p) => p.order.clone(),
            _ => panic!(),
        };
        assert_eq!(order.account, profile.account_reference);
        ledger
            .finish_fund_order_preview(&preview, true, now + 1)
            .unwrap();
        if let Some(ref other) = first {
            let bad=ledger.archive_fund_confirmation(&order.id,"wrong-account-order.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":other,"shares":"10","value":"20","nav":"2","confirmation_ms":140,"nav_ms":140,"disclosure_ms":145,"status":"confirmed"})).unwrap(),true,now+2).unwrap();
            assert!(!bad.issues.is_empty());
            assert!(ledger.prepare_fund_confirmation(&bad.id, now + 3).is_err());
        }
        first = Some(order.id.clone());
        let cf=ledger.archive_fund_confirmation(&order.id,"confirmed.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":"10","value":"20","nav":"2","confirmation_ms":140,"nav_ms":140,"disclosure_ms":145,"status":"confirmed"})).unwrap(),true,now+4).unwrap();
        let cp = ledger.prepare_fund_confirmation(&cf.id, now + 5).unwrap();
        ledger
            .finish_fund_order_preview(&cp, true, now + 6)
            .unwrap();
        let ap = ledger
            .preview_mapped(
                Input::Account {
                    label: format!("cash-{n}"),
                    opening: "100".parse().unwrap(),
                    opening_ms: 50,
                    evidence: "synthetic".into(),
                },
                now + 7,
                Some("CNY".into()),
                None,
            )
            .unwrap();
        let cash = ledger
            .confirm(&ap.token, now + 8)
            .unwrap()
            .result
            .account
            .id;
        let settlement_choice = if n == 0 {
            let manual = ledger
                .preview(
                    Input::Cash {
                        account: cash.clone(),
                        amount: "-20".parse().unwrap(),
                        effective_ms: 140,
                        order: 1,
                        evidence: "synthetic independent bank debit".into(),
                    },
                    now + 9,
                )
                .unwrap();
            ledger.confirm(&manual.token, now + 9).unwrap();
            Choice::Link {
                cash_event_id: manual.token,
            }
        } else {
            Choice::Create {
                business_order: 1,
                order_domain: "bank".into(),
            }
        };
        let wire = serde_json::json!({"order_id":order.id,"confirmation_id":cf.id,"order_source_fingerprint":order.source_fingerprint,"confirmation_evidence_fingerprint":cf.raw_sha256,"currency":"CNY","source":format!("bank-{n}"),"source_ref":"same-bank-local-reference","status":"settled","settlement_ms":140,"actual_amount":"20","fee_amount":"0"});
        let sf = ledger
            .archive_fund_settlement(
                &order.id,
                "settled.json".into(),
                serde_json::to_vec(&wire).unwrap(),
                true,
                now + 9,
            )
            .unwrap();
        let sp = ledger
            .prepare_fund_settlement(
                CashDraft {
                    file_id: sf.id,
                    cash_account: cash.clone(),
                    choice: settlement_choice,
                    reason: "precise account settlement".into(),
                },
                now + 10,
            )
            .unwrap();
        assert_eq!(sp.order.account, profile.account_reference);
        ledger.finish_fund_settlement(&sp, true, now + 11).unwrap();
        assert_eq!(
            ledger.read(&cash, now + 12).unwrap().view.cash.to_string(),
            "80"
        );
    }
    let precise_holdings = ledger.fund_order_view(330).unwrap();
    assert_eq!(precise_holdings.holdings.len(), 2, "same platform and fund must retain two independent account holdings");
    let accounts: std::collections::BTreeSet<_> = precise_holdings.holdings.iter().map(|h|h.account.as_str()).collect();
    assert_eq!(accounts, [&a.account_reference[..], &b.account_reference[..]].into_iter().collect());
    for h in &precise_holdings.holdings {
        assert_eq!(h.pending_orders, 0);
        assert_eq!(h.account_label, if h.account == a.account_reference {"A"} else {"B"});
        let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready {projection} = &h.projection else {panic!("precise holding not ready")};
        assert_eq!(projection.confirmed_shares.to_string(), "10");
    }
    let values = ledger.fund_view().unwrap();
    for f in [&af, &bf] {
        let item = values.files.iter().find(|i| i.file.id == f.id).unwrap();
        assert_eq!(
            item.valuation
                .as_ref()
                .unwrap()
                .value
                .confirmed_value
                .unwrap()
                .to_string(),
            "20"
        );
    }
    let inventory = ledger.fund_portfolio_inventory().unwrap();
    let mapping = ledger
        .prepare_fund_portfolio_scope(
            nanfeng_storage::fund_portfolio::Draft {
                label: "A and B".into(),
                cash_accounts: inventory.cash.iter().map(|c| c.id.clone()).collect(),
                groups: inventory
                    .groups
                    .iter()
                    .map(|g| g.group.id.clone())
                    .collect(),
                reason: "explicit distinct accounts and same share class reviewed".into(),
            },
            340,
        )
        .unwrap();
    assert!(
        ledger
            .finish_fund_portfolio_scope(&mapping, false, 341)
            .unwrap()
            .is_none()
    );
    assert!(ledger.fund_portfolio_inventory().unwrap().scopes.is_empty());
    let mut duplicate = mapping.draft.clone();
    duplicate.groups.push(duplicate.groups[0].clone());
    assert!(ledger.prepare_fund_portfolio_scope(duplicate, 341).is_err());
    let scope = ledger
        .finish_fund_portfolio_scope(&mapping, true, 341)
        .unwrap()
        .unwrap();
    let portfolio_query = nanfeng_storage::financial_summary::Query {
        currency: "CNY".into(),
        at_ms: 350,
        known_ms: 350,
        market_offset: 480,
        market_max_age: 86400000,
        fx_max_age: 86400000,
        valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,
        fund_scope: Some(nanfeng_storage::financial_summary::FundScopeQuery {
            id: scope.id.clone(),
            nav_max_age_ms: 86400000,
        }),
    };
    assert_eq!(
        ledger
            .reporting_summary(&portfolio_query)
            .unwrap()
            .total
            .unwrap()
            .to_string(),
        "200",
        "two explicit funds20 plus cash80 each must enter the selected portfolio"
    );

    let mut missing_settlement = portfolio_query.clone();
    missing_settlement.at_ms = 200;
    missing_settlement.known_ms = 296;
    let incomplete = ledger.reporting_summary(&missing_settlement).unwrap();
    assert!(incomplete.total.is_none());
    assert!(incomplete.fund_portfolio.unwrap().rows.iter().any(|r| {
        r.issues
            .iter()
            .any(|i| i.code == "missing_settlement_at_cutoff" && i.known_amount.is_some())
    }));
    let mut missing_fx = portfolio_query.clone();
    missing_fx.currency = "USD".into();
    assert!(
        ledger
            .reporting_summary(&missing_fx)
            .unwrap()
            .total
            .is_none()
    );
    let report = ledger.reporting_summary(&portfolio_query).unwrap();
    let frozen = ledger
        .freeze_summary(&portfolio_query, &report.fingerprint, 351)
        .unwrap();
    let inventory = ledger.fund_portfolio_inventory().unwrap();
    let cash_a = inventory
        .cash
        .iter()
        .find(|c| c.label == "cash-0")
        .unwrap()
        .id
        .clone();
    let group_a = inventory
        .groups
        .iter()
        .find(|g| g.group.account == a.account_reference)
        .unwrap()
        .group
        .id
        .clone();
    let mapping_a = ledger
        .prepare_fund_portfolio_scope(
            nanfeng_storage::fund_portfolio::Draft {
                label: "A only".into(),
                cash_accounts: vec![cash_a.clone()],
                groups: vec![group_a],
                reason: "only explicit A".into(),
            },
            352,
        )
        .unwrap();
    let scope_a = ledger
        .finish_fund_portfolio_scope(&mapping_a, true, 353)
        .unwrap()
        .unwrap();
    let mut query_a = portfolio_query.clone();
    query_a.fund_scope.as_mut().unwrap().id = scope_a.id.clone();
    assert_eq!(
        ledger
            .reporting_summary(&query_a)
            .unwrap()
            .total
            .unwrap()
            .to_string(),
        "100"
    );
    use nanfeng_storage::portfolio_returns::scoped as returns;
    let returns_query = returns::Query {
        summary: query_a.clone(),
        from_ms: 100,
    };
    let inside = ledger.portfolio_return_sources(&returns_query).unwrap();
    assert_eq!(inside.flows.len(), 1);
    assert_eq!(inside.flows[0].fixed_external, Some(false));
    let flipped = returns::Draft {
        query: returns_query.clone(),
        choices: vec![returns::Choice {
            id: inside.flows[0].id.clone(),
            kind: returns::Kind::External,
            reason: "attempt reversal".into(),
        }],
        points: vec![],
        reviewed: true,
        approximate_requested: true,
        reason: "test fixed classification".into(),
    };
    let bad = ledger.prepare_portfolio_return(flipped, 354).unwrap();
    assert!(
        bad.report
            .result
            .issues
            .iter()
            .any(|s| s.contains("settlement_scope_boundary_mismatch"))
    );
    let only_fund = ledger
        .prepare_fund_portfolio_scope(
            nanfeng_storage::fund_portfolio::Draft {
                label: "only fund A".into(),
                cash_accounts: vec![],
                groups: vec![mapping_a.draft.groups[0].clone()],
                reason: "only fund side".into(),
            },
            354,
        )
        .unwrap();
    let only_fund = ledger
        .finish_fund_portfolio_scope(&only_fund, true, 355)
        .unwrap()
        .unwrap();
    let mut fund_return_query = returns_query.clone();
    fund_return_query.summary.fund_scope.as_mut().unwrap().id = only_fund.id;
    let fund_flows = ledger.portfolio_return_sources(&fund_return_query).unwrap();
    assert_eq!(fund_flows.flows.len(), 1);
    assert_eq!(fund_flows.flows[0].amount.to_string(), "20");
    assert_eq!(fund_flows.flows[0].fixed_external, Some(true));
    let only_cash = ledger
        .prepare_fund_portfolio_scope(
            nanfeng_storage::fund_portfolio::Draft {
                label: "only cash A".into(),
                cash_accounts: vec![cash_a.clone()],
                groups: vec![],
                reason: "only cash side".into(),
            },
            356,
        )
        .unwrap();
    let only_cash = ledger
        .finish_fund_portfolio_scope(&only_cash, true, 357)
        .unwrap()
        .unwrap();
    let mut cash_return_query = returns_query.clone();
    cash_return_query.summary.fund_scope.as_mut().unwrap().id = only_cash.id;
    let cash_flows = ledger.portfolio_return_sources(&cash_return_query).unwrap();
    assert_eq!(cash_flows.flows[0].amount.to_string(), "-20");
    assert_eq!(cash_flows.flows[0].fixed_external, Some(true));
    let mut legacy_query = portfolio_query.clone();
    legacy_query.fund_scope = None;
    legacy_query.valuation_policy =
        nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2;
    let legacy = ledger.reporting_summary(&legacy_query).unwrap();
    assert_eq!(legacy.total.unwrap().to_string(), "160");
    let legacy_frozen = ledger
        .freeze_summary(&legacy_query, &legacy.fingerprint, 354)
        .unwrap();
    // Reconfigure A only; B remains an eligible current anchor and old receipts stay frozen.
    ledger
        .configure_fund_account(
            P::Southern,
            Some(a.account_reference.clone()),
            "A".into(),
            false,
            "disable A only".into(),
            true,
            400,
        )
        .unwrap();
    assert!(
        ledger
            .archive_fund(&a.id, "a-stale.json".into(), af.raw.clone(), true, 401)
            .is_err()
    );
    assert!(
        ledger
            .archive_fund(
                &b.id,
                "b-still-current.json".into(),
                bf.raw.clone(),
                true,
                401
            )
            .is_ok()
    );
    assert_eq!(
        serde_json::to_value(&ar).unwrap(),
        serde_json::to_value(
            ledger
                .fund_view()
                .unwrap()
                .files
                .iter()
                .find(|i| i.file.id == af.id)
                .unwrap()
                .receipt
                .as_ref()
                .unwrap()
        )
        .unwrap()
    );
    let before = serde_json::to_value(ledger.fund_view().unwrap()).unwrap();
    let backup = ledger.backup_finance(&root.path().join("backups")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(
        before,
        serde_json::to_value(ledger.fund_view().unwrap()).unwrap()
    );
    let recovered = root.path().join("recovered");
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(&backup.package_path).unwrap(),
        &code,
        410,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), 411)
        .unwrap();
    assert_eq!(
        before,
        serde_json::to_value(copy.fund_view().unwrap()).unwrap()
    );
    assert!(
        copy.configure_fund_account(
            P::Southern,
            None,
            "readonly".into(),
            true,
            "readonly".into(),
            true,
            412
        )
        .is_err()
    );
    assert!(
        copy.configure_fund_account(
            P::Southern,
            Some(b.account_reference.clone()),
            "B".into(),
            false,
            "readonly".into(),
            true,
            412
        )
        .is_err()
    );
    let other = profile("22222222222222222222222222222222");
    let other_grant = cache
        .save_verified(&other, "other", &session(&other))
        .unwrap();
    let mut other_ledger = Ledger::open_identity(&parent, keys.clone(), &other_grant).unwrap();
    assert!(
        other_ledger
            .configure_fund_account(
                P::Southern,
                Some(b.account_reference.clone()),
                "B".into(),
                true,
                "foreign".into(),
                true,
                413
            )
            .is_err()
    );
    assert!(
        other_ledger
            .archive_fund(&b.id, "foreign.json".into(), bf.raw.clone(), true, 414)
            .is_err()
    );
    // Full canonical inventory, not the display's latest30, supplies both holdings.
    for n in 0..32 {
        let mut wire: serde_json::Value = serde_json::from_slice(&bf.raw).unwrap();
        wire["source"] = format!("same holding corroborating source {n}").into();
        let file = ledger
            .archive_fund(
                &b.id,
                format!("copy-{n}.json"),
                serde_json::to_vec(&wire).unwrap(),
                true,
                500 + n * 2,
            )
            .unwrap();
        ledger
            .confirm_fund(&file.id, &file.raw_sha256, true, 501 + n * 2)
            .unwrap();
    }
    assert_eq!(ledger.fund_view().unwrap().files.len(), 30);
    assert!(
        !ledger
            .fund_view()
            .unwrap()
            .files
            .iter()
            .any(|f| f.file.id == af.id)
    );
    let inventory = ledger.fund_portfolio_inventory().unwrap();
    assert_eq!(inventory.groups.len(), 2);
    assert_eq!(
        inventory
            .groups
            .iter()
            .find(|g| g.group.account == b.account_reference)
            .unwrap()
            .sources
            .len(),
        33
    );
    let mut current_query = portfolio_query.clone();
    current_query.known_ms = 600;
    assert_eq!(
        ledger
            .reporting_summary(&current_query)
            .unwrap()
            .total
            .unwrap()
            .to_string(),
        "200"
    );
    let stable = ledger.reporting_summary(&current_query).unwrap();
    let frozen_duplicates = ledger
        .freeze_summary(&current_query, &stable.fingerprint, 601)
        .unwrap();
    // Future business order and late-published backdated order have different effects.
    let mut late = None;
    for (order_ms, now) in [(600, 610), (200, 620)] {
        let p = ledger
            .prepare_fund_order(
                Draft {
                    statement_id: bf.id.clone(),
                    kind: FundOrderKind::Subscribe,
                    currency: "CNY".into(),
                    amount: Some("20".parse().unwrap()),
                    shares: None,
                    order_ms,
                    estimate: None,
                    estimate_ms: None,
                    reason: "cutoff contract".into(),
                    distribution_ref: None,
                    corrects: None,
                },
                now,
            )
            .unwrap();
        ledger.finish_fund_order_preview(&p, true, now + 1).unwrap();
        late = Some(p);
    }
    let mut historic = current_query.clone();
    historic.known_ms = 619;
    assert_eq!(
        ledger
            .reporting_summary(&historic)
            .unwrap()
            .total
            .unwrap()
            .to_string(),
        "200"
    );
    historic.known_ms = 650;
    let pending_report = ledger.reporting_summary(&historic).unwrap();
    assert!(pending_report.total.is_none());
    assert!(pending_report.fund_portfolio.unwrap().rows.iter().any(|r| {
        r.issues
            .iter()
            .any(|i| i.code == "unconfirmed_order_at_cutoff")
    }));
    let late = late.unwrap();
    let tp = ledger
        .prepare_fund_termination(
            nanfeng_storage::identity_fund_orders::TerminationDraft {
                order_id: late.id().into(),
                kind: nanfeng_core::fund_orders::TerminationKind::LocalWithdrawal,
                reason: "close local backdated candidate".into(),
                effective_ms: 200,
                source_file: None,
            },
            660,
        )
        .unwrap();
    ledger.finish_fund_order_preview(&tp, true, 661).unwrap();
    historic.known_ms = 670;
    assert_eq!(
        ledger
            .reporting_summary(&historic)
            .unwrap()
            .total
            .unwrap()
            .to_string(),
        "200"
    );
    // Same-date conflicting NAV cannot be fixed by selecting the more favorable source.
    let mut wire: serde_json::Value = serde_json::from_slice(&bf.raw).unwrap();
    wire["source"] = "independent conflicting NAV".into();
    wire["nav"] = "3".into();
    let bad = ledger
        .archive_fund(
            &b.id,
            "conflict.json".into(),
            serde_json::to_vec(&wire).unwrap(),
            true,
            680,
        )
        .unwrap();
    ledger
        .confirm_fund(&bad.id, &bad.raw_sha256, true, 681)
        .unwrap();
    historic.known_ms = 700;
    let conflict = ledger.reporting_summary(&historic).unwrap();
    assert!(conflict.total.is_none());
    assert!(conflict.fund_portfolio.unwrap().rows.iter().any(|r| {
        r.issues
            .iter()
            .any(|i| i.code == "conflicting_official_nav")
    }));
    assert_eq!(
        ledger
            .reporting_summary(&current_query)
            .unwrap()
            .total
            .unwrap()
            .to_string(),
        "200"
    );
    // Reversed cash is evaluated at the same prefix/knowledge cutoff; A is independent of B's NAV.
    query_a.known_ms = 700;
    assert_eq!(
        ledger
            .reporting_summary(&query_a)
            .unwrap()
            .total
            .unwrap()
            .to_string(),
        "100"
    );
    let cash_event = ledger
        .fund_settlement_view()
        .unwrap()
        .receipts
        .into_iter()
        .find(|r| r.receipt.preview.order.account == a.account_reference)
        .unwrap()
        .receipt
        .cash_record
        .event
        .id;
    let reverse = ledger
        .preview(
            Input::ReverseCash {
                account: cash_a,
                target: cash_event,
                evidence: "synthetic later reversal".into(),
            },
            800,
        )
        .unwrap();
    ledger.confirm(&reverse.token, 801).unwrap();
    fund_return_query.summary.known_ms = 900;
    let disputed = ledger.portfolio_return_sources(&fund_return_query).unwrap();
    assert!(
        disputed
            .issues
            .iter()
            .any(|s| s.starts_with("fund_only_settlement_cash_link_disputed"))
    );
    assert_eq!(
        ledger
            .reporting_summary(&query_a)
            .unwrap()
            .total
            .unwrap()
            .to_string(),
        "100"
    );
    query_a.known_ms = 900;
    let conflict = ledger.reporting_summary(&query_a).unwrap();
    assert!(conflict.total.is_none());
    assert!(
        conflict.fund_portfolio.unwrap().rows[0]
            .issues
            .iter()
            .any(|i| i.code == "settlement_cash_revised_or_unknown_at_cutoff")
    );
    let history = ledger.summary_history().unwrap();
    for expected in [frozen, legacy_frozen, frozen_duplicates] {
        assert_eq!(
            serde_json::to_vec(history.iter().find(|r| r.id == expected.id).unwrap()).unwrap(),
            serde_json::to_vec(&expected).unwrap()
        );
    }
    assert!(
        copy.prepare_fund_portfolio_scope(mapping_a.draft.clone(), 900)
            .is_err()
    );
    assert!(
        copy.finish_fund_portfolio_scope(&mapping_a, true, 900)
            .is_err()
    );
}

#[test]
fn identity_scoped_returns_user_boundary_freeze_and_recovery() {
    use nanfeng_storage::{
        financial_summary as s, fund_portfolio,
        ledger_workflow::{Input, Ledger},
        portfolio_returns::scoped as r,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let d = |v: &str| v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let day = 86400000i64;
    let ap = l
        .preview_mapped(
            Input::Account {
                label: "return scope".into(),
                opening: d("100"),
                opening_ms: 50,
                evidence: "explicit synthetic opening".into(),
            },
            101,
            Some("CNY".into()),
            None,
        )
        .unwrap();
    let account = l.confirm(&ap.token, 102).unwrap().result.account.id;
    let sp = l
        .prepare_fund_portfolio_scope(
            fund_portfolio::Draft {
                label: "cash return scope".into(),
                cash_accounts: vec![account.clone()],
                groups: vec![],
                reason: "explicit owned cash scope".into(),
            },
            103,
        )
        .unwrap();
    let scope = l
        .finish_fund_portfolio_scope(&sp, true, 104)
        .unwrap()
        .unwrap();
    for (n, amount, at) in [
        (0, "10", 365 * day),
        (1, "100", 365 * day + 1),
        (2, "21", 730 * day),
    ] {
        let p = l
            .preview(
                Input::Cash {
                    account: account.clone(),
                    amount: d(amount),
                    effective_ms: at,
                    order: 1,
                    evidence: format!("synthetic flow {n}"),
                },
                at + 10,
            )
            .unwrap();
        l.confirm(&p.token, at + 11).unwrap();
    }
    let q = r::Query {
        summary: s::Query {
            currency: "CNY".into(),
            at_ms: 730 * day + 100,
            known_ms: 730 * day + 200,
            market_offset: 480,
            market_max_age: 86400000,
            fx_max_age: 86400000,
            valuation_policy: s::ValuationPolicy::FundAssetsV3,
            fund_scope: Some(s::FundScopeQuery {
                id: scope.id,
                nav_max_age_ms: 86400000,
            }),
        },
        from_ms: 100,
    };
    let sources = l.portfolio_return_sources(&q).unwrap();
    assert_eq!(sources.opening.total, Some(d("100")));
    assert_eq!(sources.closing.total, Some(d("231")));
    assert_eq!(sources.flows.len(), 3);
    let mut draft = r::Draft {
        query: q,
        choices: sources
            .flows
            .iter()
            .enumerate()
            .map(|(n, f)| r::Choice {
                id: f.id.clone(),
                kind: if n == 1 {
                    r::Kind::External
                } else {
                    r::Kind::Within {
                        category: if n == 0 { r::IncomeExpense::Dividend } else { r::IncomeExpense::Interest },
                        source_ref: "synthetic owner-reviewed cash statement".into(),
                        not_transfer_confirmed: true,
                    }
                },
                reason: "source reviewed in this scope".into(),
            })
            .collect(),
        points: vec![],
        reviewed: true,
        approximate_requested: true,
        reason: "review complete valuations and fees".into(),
    };
    assert!(serde_json::from_value::<r::Kind>(serde_json::json!({"kind":"internal"})).is_err());
    let mut unclassified = draft.clone();
    unclassified.choices[0].kind = r::Kind::Unknown;
    assert!(
        l.prepare_portfolio_return(unclassified.clone(), 730 * day + 300)
            .unwrap()
            .report
            .result
            .money_pnl
            .is_none()
    );
    let now = 730 * day + 300;
    let incomplete = l.prepare_portfolio_return(unclassified, now).unwrap();
    let incomplete_frozen = l
        .finish_portfolio_return(&incomplete, true, now + 1)
        .unwrap()
        .unwrap();
    let incomplete_contribution = l.portfolio_return_contribution(&incomplete_frozen.id).unwrap();
    assert_eq!(
        incomplete_contribution.status,
        nanfeng_core::contribution_attribution::ContributionStatus::NotAvailable
    );
    assert!(incomplete_contribution.total_money_contribution.is_none());
    assert!(incomplete_contribution.details.iter().all(|detail| detail.amount.is_none()));
    let missing = l.prepare_portfolio_return(draft.clone(), now).unwrap();
    assert_eq!(missing.report.result.money_pnl, Some(d("31")));
    assert!(matches!(
        missing.report.result.twr,
        nanfeng_core::strict_returns::StrictTwrStatus::NotAvailable { .. }
    ));
    draft
        .points
        .push(nanfeng_core::portfolio_returns::scoped::Point {
            flow_id: sources.flows[1].id.clone(),
            before: d("110"),
            after: d("210"),
            evidence: "independent pre/post scope valuation".into(),
        });
    let p = l.prepare_portfolio_return(draft.clone(), now).unwrap();
    assert_eq!(p.report.result.money_pnl, Some(d("31")));
    assert!(matches!(
        p.report.result.twr,
        nanfeng_core::strict_returns::StrictTwrStatus::Certified { .. }
    ));
    assert!(
        l.finish_portfolio_return(&p, false, now + 1)
            .unwrap()
            .is_none()
    );
    let f = l
        .finish_portfolio_return(&p, true, now + 2)
        .unwrap()
        .unwrap();
    let contribution = l.portfolio_return_contribution(&f.id).unwrap();
    let dividend = l.portfolio_return_declared_dividend_cash(&f.id).unwrap();
    let interest_cash = l.portfolio_return_declared_interest_cash(&f.id).unwrap();
    assert_eq!(dividend.status, nanfeng_core::contribution_attribution::DeclaredDividendStatus::ProvenCashDeclarations);
    assert_eq!(dividend.total, Some(d("10")));
    assert_eq!(dividend.items.len(), 1);
    assert_eq!(dividend.items[0].cash_event_id, sources.flows[0].id);
    assert_eq!(interest_cash.version, nanfeng_core::contribution_attribution::DECLARED_INTEREST_VERSION);
    assert_eq!(interest_cash.status, nanfeng_core::contribution_attribution::DeclaredDividendStatus::ProvenCashDeclarations);
    assert_eq!(interest_cash.total, Some(d("21")));
    assert_eq!(interest_cash.items[0].cash_event_id, sources.flows[2].id);
    assert_eq!(contribution.total_money_contribution, Some(d("31")));
    let fx_split = contribution.account_fx_split.as_ref().unwrap();
    assert_eq!(fx_split.issue, None);
    assert_eq!(fx_split.native_change_at_closing_rate, Some(d("31")));
    assert_eq!(fx_split.fx_change, Some(d("0")));
    assert_eq!(
        contribution
            .details
            .iter()
            .find(|detail| matches!(
                detail.kind,
                nanfeng_core::contribution_attribution::ContributionDetailKind::ExternalCashFlow
            ))
            .and_then(|detail| detail.amount),
        Some(d("100"))
    );
    assert!(contribution.details.iter().filter(|detail| !matches!(
        detail.kind,
        nanfeng_core::contribution_attribution::ContributionDetailKind::ExternalCashFlow
    )).all(|detail| detail.amount.is_none()
        && detail.issue.as_deref() == Some("frozen_return_dimension_not_preserved")));
    let frozen = serde_json::to_value(&f).unwrap();
    let change = l
        .preview(
            Input::Cash {
                account: account.clone(),
                amount: d("1"),
                effective_ms: 730 * day,
                evidence: "late known internal receipt".into(),
                order: 2,
            },
            now + 3,
        )
        .unwrap();
    l.confirm(&change.token, now + 4).unwrap();
    assert!(l.finish_portfolio_return(&p, true, now + 5).is_err());
    assert_eq!(
        serde_json::to_value(&l.portfolio_return_history().unwrap()[0]).unwrap(),
        frozen
    );
    assert_eq!(l.portfolio_return_history_page(0).unwrap()[0].id, f.id);
    assert_eq!(
        l.portfolio_return_history_page(1).unwrap()[0].id,
        l.portfolio_return_history().unwrap()[1].id
    );
    assert_eq!(l.portfolio_return_contribution(&f.id).unwrap(), contribution);
    assert_eq!(l.portfolio_return_declared_dividend_cash(&f.id).unwrap(), dividend);
    assert_eq!(l.portfolio_return_declared_interest_cash(&f.id).unwrap(), interest_cash);
    drop(l);
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(
        serde_json::to_value(&l.portfolio_return_history().unwrap()[0]).unwrap(),
        frozen
    );
    let backups = root.path().join("backups");
    std::fs::create_dir(&backups).unwrap();
    let backup = l.backup_finance(&backups).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(&backup.package_path).unwrap(),
        &code,
        now + 6,
    )
    .unwrap();
    let (mut recovered, _) = pending.confirm(&pv.token, &grant, keys, now + 7).unwrap();
    assert_eq!(
        serde_json::to_value(&recovered.portfolio_return_history().unwrap()[0]).unwrap(),
        frozen
    );
    assert_eq!(recovered.portfolio_return_contribution(&f.id).unwrap(), contribution);
    assert_eq!(recovered.portfolio_return_declared_dividend_cash(&f.id).unwrap(), dividend);
    assert_eq!(recovered.portfolio_return_declared_interest_cash(&f.id).unwrap(), interest_cash);
    assert!(recovered.prepare_portfolio_return(draft, now + 8).is_err());
    assert!(
        recovered
            .finish_portfolio_return(&p, true, now + 8)
            .is_err()
    );
}

#[test]
fn identity_frozen_declared_fee_tax_cash_replays_original_expenses_without_rewriting_return() {
    use nanfeng_storage::{
        financial_summary as s, fund_portfolio,
        ledger_workflow::{Input, Ledger}, portfolio_returns::scoped as r,
    };
    use nanfeng_core::contribution_attribution::{DeclaredExpenseKind, DeclaredExpenseStatus};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let d = |value: &str| value.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let day = 86_400_000i64;
    let opening = ledger.preview_mapped(Input::Account {
        label: "expense scope".into(), opening: d("100"), opening_ms: 50,
        evidence: "synthetic opening".into(),
    }, 101, Some("CNY".into()), None).unwrap();
    let account = ledger.confirm(&opening.token, 102).unwrap().result.account.id;
    let prepared_scope = ledger.prepare_fund_portfolio_scope(fund_portfolio::Draft {
        label: "expense cash scope".into(), cash_accounts: vec![account.clone()],
        groups: vec![], reason: "original cash boundary".into(),
    }, 103).unwrap();
    let scope = ledger.finish_fund_portfolio_scope(&prepared_scope, true, 104).unwrap().unwrap();
    for (amount, at, source) in [
        ("-2", 365 * day, "owner-reviewed-fee-original"),
        ("-1", 365 * day + 1, "owner-reviewed-tax-original"),
    ] {
        let preview = ledger.preview(Input::Cash {
            account: account.clone(), amount: d(amount), effective_ms: at,
            order: 1, evidence: source.into(),
        }, at + 10).unwrap();
        ledger.confirm(&preview.token, at + 11).unwrap();
    }
    let query = r::Query {
        summary: s::Query {
            currency: "CNY".into(), at_ms: 730 * day + 100,
            known_ms: 730 * day + 200, market_offset: 480,
            market_max_age: day, fx_max_age: day,
            valuation_policy: s::ValuationPolicy::FundAssetsV3,
            fund_scope: Some(s::FundScopeQuery { id: scope.id, nav_max_age_ms: day }),
        },
        from_ms: 100,
    };
    let sources = ledger.portfolio_return_sources(&query).unwrap();
    assert_eq!(sources.flows.len(), 2);
    let draft = r::Draft {
        query,
        choices: sources.flows.iter().enumerate().map(|(index, flow)| r::Choice {
            id: flow.id.clone(),
            kind: r::Kind::Within {
                category: if index == 0 { r::IncomeExpense::Fee } else { r::IncomeExpense::Tax },
                source_ref: format!("original-expense-row-{}", index + 1),
                not_transfer_confirmed: true,
            },
            reason: "confirmed original expense, not a transfer".into(),
        }).collect(),
        points: vec![], reviewed: true, approximate_requested: false,
        reason: "original expense cash and period checked".into(),
    };
    let preview = ledger.prepare_portfolio_return(draft, 730 * day + 300).unwrap();
    assert_eq!(preview.report.result.money_pnl, Some(d("-3")));
    let frozen = ledger.finish_portfolio_return(&preview, true, 730 * day + 301).unwrap().unwrap();
    let frozen_bytes = serde_json::to_vec(&frozen).unwrap();
    let expense = ledger.portfolio_return_declared_fee_tax_cash(&frozen.id).unwrap();
    assert_eq!(expense.status, DeclaredExpenseStatus::ProvenCashDeclarations);
    assert_eq!(expense.total, Some(d("-3")));
    assert_eq!(expense.items.len(), 2);
    assert_eq!(expense.items[0].category, DeclaredExpenseKind::Fee);
    assert_eq!(expense.items[1].category, DeclaredExpenseKind::Tax);
    assert_eq!(expense.items[0].cash_event_id, sources.flows[0].id);
    assert_eq!(expense.items[1].cash_event_id, sources.flows[1].id);
    assert_eq!(serde_json::to_vec(&ledger.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
    let later = ledger.preview(Input::Cash {
        account, amount: d("5"), effective_ms: 730 * day,
        order: 2, evidence: "later original".into(),
    }, 730 * day + 302).unwrap();
    ledger.confirm(&later.token, 730 * day + 303).unwrap();
    assert_eq!(ledger.portfolio_return_declared_fee_tax_cash(&frozen.id).unwrap(), expense);
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.portfolio_return_declared_fee_tax_cash(&frozen.id).unwrap(), expense);
    assert_eq!(serde_json::to_vec(&reopened.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
}

#[test]
fn identity_scoped_returns_pair_and_one_sided_boundary() {
    use nanfeng_storage::{
        financial_summary as s, fund_portfolio,
        ledger_workflow::{Input, Ledger},
        portfolio_returns::scoped as r,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let d = |v: &str| v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let mut accounts = vec![];
    for n in 0..2 {
        let p = l
            .preview_mapped(
                Input::Account {
                    label: format!("pair-{n}"),
                    opening: d("200"),
                    opening_ms: 50,
                    evidence: "explicit opening".into(),
                },
                100 + n * 2,
                Some("CNY".into()),
                None,
            )
            .unwrap();
        let a = l.confirm(&p.token, 101 + n * 2).unwrap().result.account.id;
        let p = l
            .preview(
                Input::Cash {
                    account: a.clone(),
                    amount: d(if n == 0 { "-105" } else { "100" }),
                    effective_ms: 200,
                    order: 1,
                    evidence: "explicit transfer bank legs with fee and tax".into(),
                },
                210 + n * 2,
            )
            .unwrap();
        l.confirm(&p.token, 211 + n * 2).unwrap();
        accounts.push(a);
    }
    let mut queries = vec![];
    for selection in [accounts.clone(), vec![accounts[0].clone()]] {
        let p = l
            .prepare_fund_portfolio_scope(
                fund_portfolio::Draft {
                    label: "transfer boundary".into(),
                    cash_accounts: selection,
                    groups: vec![],
                    reason: "selected account boundary".into(),
                },
                300,
            )
            .unwrap();
        let scope = l
            .finish_fund_portfolio_scope(&p, true, 301)
            .unwrap()
            .unwrap();
        queries.push(r::Query {
            from_ms: 100,
            summary: s::Query {
                currency: "CNY".into(),
                at_ms: 250,
                known_ms: 350,
                market_offset: 0,
                market_max_age: 1000,
                fx_max_age: 1000,
                valuation_policy: s::ValuationPolicy::FundAssetsV3,
                fund_scope: Some(s::FundScopeQuery {
                    id: scope.id,
                    nav_max_age_ms: 1000,
                }),
            },
        });
    }
    let sources = l.portfolio_return_sources(&queries[0]).unwrap();
    assert_eq!(sources.flows.len(), 2);
    let fee_tax = r::FeeTaxInput {
        currency: "CNY".into(),
        principal: d("100"),
        fee: d("2"),
        tax: d("3"),
        evidence: "explicit bank fee and tax decomposition".into(),
    };
    let mut draft = r::Draft {
        query: queries[0].clone(),
        choices: sources
            .flows
            .iter()
            .enumerate()
            .map(|(n, f)| r::Choice {
                id: f.id.clone(),
                kind: r::Kind::Pair {
                    other: sources.flows[1 - n].id.clone(),
                    zero_fees_confirmed: false,
                    fee_tax: Some(fee_tax.clone()),
                },
                reason: "same transfer statement two legs and explicit fee tax".into(),
            })
            .collect(),
        points: vec![],
        reviewed: true,
        approximate_requested: true,
        reason: "pair complete with explicit fee tax".into(),
    };
    let report = l
        .prepare_portfolio_return(draft.clone(), 400)
        .unwrap()
        .report;
    assert_eq!(report.result.version, "identity-scope-return-v2-fee-tax");
    assert_eq!(report.result.external_total, Some(d("0")));
    assert_eq!(report.result.money_pnl, Some(d("-5")));
    assert_eq!(report.fee_tax_proofs.len(), 1);
    assert_eq!(report.fee_tax_proofs[0].fee_tax_legs.debit_fee_tax, d("-5"));
    assert_eq!(
        report.fee_tax_proofs[0].fee_tax_reporting_fx.amount,
        Some(d("-5"))
    );
    let frozen_preview = l.prepare_portfolio_return(draft.clone(), 401).unwrap();
    let frozen = l
        .finish_portfolio_return(&frozen_preview, true, 402)
        .unwrap()
        .unwrap();
    let cost = l.portfolio_return_transfer_fee_tax_cost(&frozen.id).unwrap();
    assert_eq!(cost.status, nanfeng_core::contribution_attribution::TransferCostStatus::ProvenPairs);
    assert_eq!(cost.total, Some(d("-5")), "2 fee + 3 tax, paid once by the debit account");
    assert_eq!(cost.items.len(), 1);
    assert_eq!(cost.items[0].debit_id, frozen.report.fee_tax_proofs[0].debit_id);
    assert_eq!(cost.items[0].credit_id, frozen.report.fee_tax_proofs[0].credit_id);
    assert!(l.portfolio_return_transfer_fee_tax_cost("00000000000000000000000000000000").is_err());
    let rejected_preview = l.prepare_portfolio_return(draft.clone(), 406).unwrap();
    let frozen_json = serde_json::to_value(&frozen).unwrap();
    let backup_dir = root.path().join("fee-tax-backups");
    std::fs::create_dir(&backup_dir).unwrap();
    let backup = l.backup_finance(&backup_dir).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let recovery_root = root.path().join("fee-tax-recovered");
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &recovery_root,
        &grant,
        &std::fs::read(&backup.package_path).unwrap(),
        &code,
        403,
    )
    .unwrap();
    let (mut recovered, workspace) = pending
        .confirm(&pv.token, &grant, keys.clone(), 404)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&recovered.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),
        frozen_json
    );
    assert_eq!(
        serde_json::to_value(&recovered.portfolio_return_history().unwrap()[0]).unwrap(),
        frozen_json
    );
    assert_eq!(recovered.portfolio_return_transfer_fee_tax_cost(&frozen.id).unwrap(), cost);
    assert!(
        recovered
            .prepare_portfolio_return(draft.clone(), 405)
            .is_err()
    );
    assert!(
        recovered
            .finish_portfolio_return(&rejected_preview, true, 407)
            .is_err()
    );
    drop(recovered);
    let mut recovered =
        nanfeng_storage::financial_recovery::open(&recovery_root, &workspace.id, &grant, keys, 408)
            .unwrap();
    assert_eq!(
        serde_json::to_value(&recovered.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(),
        frozen_json
    );
    assert_eq!(
        serde_json::to_value(&recovered.portfolio_return_history().unwrap()[0]).unwrap(),
        frozen_json
    );
    draft.choices[1].kind = r::Kind::External;
    let partial = l.prepare_portfolio_return(draft, 400).unwrap().report;
    assert!(partial.result.money_pnl.is_none());
    assert!(
        partial
            .result
            .issues
            .iter()
            .any(|s| s.starts_with("transfer_pair_incomplete"))
    );
    let sources = l.portfolio_return_sources(&queries[1]).unwrap();
    assert_eq!(sources.flows.len(), 1);
    let draft = r::Draft {
        query: queries[1].clone(),
        choices: vec![r::Choice {
            id: sources.flows[0].id.clone(),
            kind: r::Kind::External,
            reason: "counter account outside this scope".into(),
        }],
        points: vec![],
        reviewed: true,
        approximate_requested: true,
        reason: "single account external withdrawal".into(),
    };
    let one_preview = l.prepare_portfolio_return(draft, 410).unwrap();
    let one = one_preview.report.clone();
    assert_eq!(one.result.external_total, Some(d("-105")));
    assert_eq!(one.result.money_pnl, Some(d("0")));
    let one_frozen = l.finish_portfolio_return(&one_preview, true, 411).unwrap().unwrap();
    let unknown = l.portfolio_return_transfer_fee_tax_cost(&one_frozen.id).unwrap();
    assert_eq!(unknown.status, nanfeng_core::contribution_attribution::TransferCostStatus::Unknown);
    assert_eq!(unknown.total, None);
    assert!(unknown.items.is_empty());
}

#[test]
fn identity_scoped_cross_currency_fee_tax_freezes_direct_fx_cost() {
    use nanfeng_storage::{
        financial_summary as s, fund_portfolio,
        ledger_workflow::{Input, Ledger},
        portfolio_returns::scoped as r,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("22222222222222222222222222222222");
    let grant = cache
        .save_verified(&profile, "fixture", &session(&profile))
        .unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let d = |value: &str| {
        value
            .parse::<nanfeng_core::decimal::DecimalValue>()
            .unwrap()
    };
    let usd_preview = ledger
        .preview_mapped(
            Input::Account {
                label: "USD debit".into(),
                opening: d("200"),
                opening_ms: 50,
                evidence: "synthetic opening".into(),
            },
            100,
            Some("USD".into()),
            None,
        )
        .unwrap();
    let usd = ledger
        .confirm(&usd_preview.token, 101)
        .unwrap()
        .result
        .account
        .id;
    let eur_preview = ledger
        .preview_mapped(
            Input::Account {
                label: "EUR credit".into(),
                opening: d("200"),
                opening_ms: 50,
                evidence: "synthetic opening".into(),
            },
            102,
            Some("EUR".into()),
            None,
        )
        .unwrap();
    let eur = ledger
        .confirm(&eur_preview.token, 103)
        .unwrap()
        .result
        .account
        .id;
    for (account, amount, recorded_ms) in [(&usd, "-105", 201), (&eur, "90", 203)] {
        let preview = ledger
            .preview(
                Input::Cash {
                    account: account.clone(),
                    amount: d(amount),
                    effective_ms: 200,
                    order: 20,
                    evidence: "same-point synthetic cross-currency transfer".into(),
                },
                recorded_ms,
            )
            .unwrap();
        ledger.confirm(&preview.token, recorded_ms + 1).unwrap();
    }
    let fx_raw = |effective_ms| {
        serde_json::to_vec(&serde_json::json!({
            "base":"USD","quote":"EUR","rate":"0.9","effective_ms":effective_ms,
            "source":"synthetic direct FX","status":"official","timezone":"UTC",
            "offset":0,"market_date":"1970-01-01","session":"trading"
        }))
        .unwrap()
    };
    let opening_raw = fx_raw(100);
    ledger
        .archive_fx_file(
            &opening_raw,
            "explicit synthetic opening FX".into(),
            true,
            299,
        )
        .unwrap();
    let raw = fx_raw(200);
    ledger
        .archive_fx_file(&raw, "explicit synthetic direct FX".into(), true, 300)
        .unwrap();
    let scope_preview = ledger
        .prepare_fund_portfolio_scope(
            fund_portfolio::Draft {
                label: "cross-currency fee tax".into(),
                cash_accounts: vec![usd, eur],
                groups: vec![],
                reason: "synthetic isolated scope".into(),
            },
            350,
        )
        .unwrap();
    let scope = ledger
        .finish_fund_portfolio_scope(&scope_preview, true, 351)
        .unwrap()
        .unwrap();
    let query = r::Query {
        from_ms: 100,
        summary: s::Query {
            currency: "EUR".into(),
            at_ms: 250,
            known_ms: 400,
            market_offset: 0,
            market_max_age: 1_000,
            fx_max_age: 1_000,
            valuation_policy: s::ValuationPolicy::FundAssetsV3,
            fund_scope: Some(s::FundScopeQuery {
                id: scope.id,
                nav_max_age_ms: 1_000,
            }),
        },
    };
    let sources = ledger.portfolio_return_sources(&query).unwrap();
    let input = r::FeeTaxInput {
        currency: "USD".into(),
        principal: d("100"),
        fee: d("2"),
        tax: d("3"),
        evidence: "USD debit fee and tax with direct USD/EUR FX".into(),
    };
    let draft = r::Draft {
        query,
        choices: sources
            .flows
            .iter()
            .enumerate()
            .map(|(index, flow)| r::Choice {
                id: flow.id.clone(),
                kind: r::Kind::Pair {
                    other: sources.flows[1 - index].id.clone(),
                    zero_fees_confirmed: false,
                    fee_tax: Some(input.clone()),
                },
                reason: "same-point cross-currency bank statement".into(),
            })
            .collect(),
        points: vec![],
        reviewed: true,
        approximate_requested: false,
        reason: "freeze direct FX cost without externalizing principal".into(),
    };
    let preview = ledger.prepare_portfolio_return(draft, 450).unwrap();
    let report = preview.report.clone();
    assert_eq!(report.result.version, "identity-scope-return-v2-fee-tax");
    assert_eq!(
        report.result.external_total,
        Some(d("0")),
        "report issues: {:?}",
        report.result.issues
    );
    assert_eq!(report.result.money_pnl, Some(d("-4.5")));
    assert_eq!(report.fee_tax_proofs.len(), 1);
    assert_eq!(
        report.fee_tax_proofs[0].fee_tax_reporting_fx.amount,
        Some(d("-4.5"))
    );
    assert_eq!(
        report.fee_tax_proofs[0].fee_tax_reporting_fx.request.base,
        "USD"
    );
    assert_eq!(
        report.fee_tax_proofs[0].fee_tax_reporting_fx.request.quote,
        "EUR"
    );
    let frozen = ledger.finish_portfolio_return(&preview, true, 451).unwrap().unwrap();
    let contribution = ledger.portfolio_return_contribution(&frozen.id).unwrap();
    let split = contribution.account_fx_split.as_ref().unwrap();
    assert_eq!(split.issue, None);
    assert_eq!(split.native_change_at_closing_rate, Some(d("-4.5")));
    assert_eq!(split.fx_change, Some(d("0")));
    let cost = ledger.portfolio_return_transfer_fee_tax_cost(&frozen.id).unwrap();
    assert_eq!(cost.total, Some(d("-4.5")));
    assert_eq!(cost.items[0].native_fee, d("-2"));
    assert_eq!(cost.items[0].native_tax, d("-3"));
    assert_eq!(cost.items[0].amount, d("-4.5"));
}

#[path = "meeting_calendar/lifecycle.rs"]
mod meeting_calendar_lifecycle;

#[test]
fn identity_frozen_account_fx_split_uses_endpoint_and_flow_proofs_after_reopen() {
    use nanfeng_storage::{financial_summary as s, fund_portfolio, ledger_workflow::{Input,Ledger}, portfolio_returns::scoped as r};
    let root=tempfile::tempdir().unwrap(); let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let profile=profile("33333333333333333333333333333333");let grant=cache.save_verified(&profile,"fixture",&session(&profile)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let d=|s:&str|s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let p=ledger.preview_mapped(Input::Account{label:"fx split".into(),opening:d("100"),opening_ms:50,evidence:"synthetic".into()},100,Some("USD".into()),None).unwrap();
    let account=ledger.confirm(&p.token,101).unwrap().result.account.id;
    for (at,amount) in [(200,"20"),(250,"10")] {
        let p=ledger.preview(Input::Cash{account:account.clone(),amount:d(amount),effective_ms:at,order:20,evidence:"synthetic local receipt".into()},at+1).unwrap();ledger.confirm(&p.token,at+2).unwrap();
    }
    for (at,rate) in [(100,"7"),(200,"7.5"),(250,"8")] {
        let bytes=serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"CNY","rate":rate,"effective_ms":at,"source":"synthetic FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();
        ledger.archive_fx_file(&bytes,"synthetic frozen FX".into(),true,400+at).unwrap();
    }
    let p=ledger.prepare_fund_portfolio_scope(fund_portfolio::Draft{label:"fx scope".into(),cash_accounts:vec![account],groups:vec![],reason:"synthetic scope".into()},700).unwrap();
    let scope=ledger.finish_fund_portfolio_scope(&p,true,701).unwrap().unwrap();
    let query=r::Query{from_ms:100,summary:s::Query{currency:"CNY".into(),at_ms:300,known_ms:800,market_offset:0,market_max_age:1000,fx_max_age:1000,valuation_policy:s::ValuationPolicy::FundAssetsV3,fund_scope:Some(s::FundScopeQuery{id:scope.id,nav_max_age_ms:1000})}};
    let sources=ledger.portfolio_return_sources(&query).unwrap();
    let choices=sources.flows.iter().map(|f|r::Choice{id:f.id.clone(),kind:if f.amount==d("20"){r::Kind::External}else{r::Kind::Within{category:r::IncomeExpense::Interest,source_ref:"synthetic interest".into(),not_transfer_confirmed:true}},reason:"owner-reviewed synthetic classification".into()}).collect();
    let p=ledger.prepare_portfolio_return(r::Draft{query,choices,points:vec![],reviewed:true,approximate_requested:false,reason:"endpoint accounting split".into()},850).unwrap();
    assert_eq!(p.report.result.money_pnl,Some(d("190")));
    let f=ledger.finish_portfolio_return(&p,true,851).unwrap().unwrap();
    let contribution=ledger.portfolio_return_contribution(&f.id).unwrap();
    let split=contribution.account_fx_split.as_ref().unwrap();assert_eq!(split.issue,None);
    assert_eq!(split.native_change_at_closing_rate,Some(d("80")));assert_eq!(split.fx_change,Some(d("110")));
    assert!(!split.items[0].source.fx_observation_ids.is_empty());assert!(!split.items[0].source.fx_context_ids.is_empty());
    let later=serde_json::to_vec(&serde_json::json!({"base":"USD","quote":"CNY","rate":"9","effective_ms":300,"source":"synthetic later FX","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"})).unwrap();
    ledger.archive_fx_file(&later,"late quote must not alter frozen split".into(),true,900).unwrap();
    assert_eq!(ledger.portfolio_return_contribution(&f.id).unwrap(),contribution);
    drop(ledger);let mut reopened=Ledger::open_identity(&parent,keys,&grant).unwrap();
    assert_eq!(reopened.portfolio_return_contribution(&f.id).unwrap(),contribution);
}

#[path = "sell_followup/lifecycle_migration.rs"]
mod sell_followup_lifecycle_migration;

#[path = "market_quote/contract.rs"]
mod market_quote_contract;

#[path = "corporate_return_sources/contract.rs"]
mod corporate_return_sources_tests;

#[path = "security_revision/contract.rs"]
mod security_revision_tests;

#[path = "trade_cost/contract.rs"]
mod trade_cost_tests;

#[test]
fn identity_fund_split_settlement_two_cash_legs_reopen_and_reject_conflicts() {
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
    use nanfeng_storage::{fund_settlements::{Choice, Draft as CashDraft}, identity_fund_orders::Draft, ledger_workflow::{Input, Ledger}};
    let root=tempfile::tempdir().unwrap();
    let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let identity=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&identity,"fixture",&session(&identity)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let profile=ledger.configure_fund_account(FundPlatform::Southern,None,"split owner".into(),true,"explicit synthetic owner".into(),true,100).unwrap();
    let raw=br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec();
    let file=ledger.archive_fund(&profile.id,"statement.json".into(),raw,true,170).unwrap();
    ledger.confirm_fund(&file.id,&file.raw_sha256,true,180).unwrap();
    let account_preview=ledger.preview_mapped(Input::Account{label:"split cash".into(),opening:"1000".parse().unwrap(),opening_ms:50,evidence:"synthetic opening".into()},181,Some("CNY".into()),None).unwrap();
    let account=ledger.confirm(&account_preview.token,182).unwrap().result.account.id;
    let request=Draft{distribution_ref:None,corrects:None,statement_id:file.id,kind:FundOrderKind::Subscribe,currency:"CNY".into(),amount:Some("20".parse().unwrap()),shares:None,order_ms:100,estimate:Some("21".parse().unwrap()),estimate_ms:Some(140),reason:"explicit independent local request".into()};
    let order_preview=ledger.prepare_fund_order(request,183).unwrap();
    let order=match &order_preview {nanfeng_storage::identity_fund_orders::Preview::Candidate(p)=>p.order.clone(),_=>panic!()};
    ledger.finish_fund_order_preview(&order_preview,true,184).unwrap();
    let confirmation_file=ledger.archive_fund_confirmation(&order.id,"confirm.json".into(),serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":"10","value":"20","nav":"2","confirmation_ms":145,"nav_ms":140,"disclosure_ms":146,"status":"confirmed"})).unwrap(),true,185).unwrap();
    let confirmation=ledger.prepare_fund_confirmation(&confirmation_file.id,186).unwrap();
    ledger.finish_fund_order_preview(&confirmation,true,187).unwrap();
    let mut first_receipt=None;
    let mut selected_scope=None;
    for part in 1..=2 {
        let base=if part==1 {190} else {220};
        let wire=serde_json::json!({"order_id":order.id,"confirmation_id":confirmation_file.id,"order_source_fingerprint":order.source_fingerprint,"confirmation_evidence_fingerprint":confirmation_file.raw_sha256,"currency":"CNY","source":"synthetic-bank","source_ref":format!("split-{part}"),"status":"settled","settlement_ms":140+part,"actual_amount":"11","fee_amount":"1","split":{"part_index":part,"part_count":2,"total_actual_amount":"22","total_fee_amount":"2"}});
        let source=ledger.archive_fund_settlement(&order.id,format!("part-{part}.json"),serde_json::to_vec(&wire).unwrap(),true,base+part).unwrap();
        let draft=CashDraft{file_id:source.id,cash_account:account.clone(),choice:Choice::Create{business_order:part as u32,order_domain:"synthetic bank order".into()},reason:"reviewed independent cash leg".into()};
        let preview=ledger.prepare_fund_settlement(draft,base+5+part).unwrap();
        assert_eq!(preview.amounts.cash_amount.to_string(),"-11");
        assert_eq!(preview.amounts.unexplained_difference.unwrap().to_string(),"0");
        ledger.finish_fund_settlement(&preview,true,base+10+part).unwrap();
        if part==1 {
            first_receipt=Some(ledger.fund_settlement_view().unwrap().receipts[0].receipt.clone());
            drop(ledger);
            ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
            assert_eq!(ledger.fund_settlement_view().unwrap().receipts.len(),1);
            let mut duplicate=wire.clone();
            duplicate["source_ref"]="duplicate-index".into();
            let source=ledger.archive_fund_settlement(&order.id,"duplicate.json".into(),serde_json::to_vec(&duplicate).unwrap(),true,202).unwrap();
            assert!(ledger.prepare_fund_settlement(CashDraft{file_id:source.id,cash_account:account.clone(),choice:Choice::Create{business_order:3,order_domain:"synthetic bank order".into()},reason:"duplicate part".into()},203).is_err());
            let mut overpaid=wire.clone();
            overpaid["source_ref"]="overpaid-leg".into();
            overpaid["split"]["part_index"]=2.into();
            overpaid["actual_amount"]="12".into();
            let source=ledger.archive_fund_settlement(&order.id,"overpaid.json".into(),serde_json::to_vec(&overpaid).unwrap(),true,202).unwrap();
            assert!(ledger.prepare_fund_settlement(CashDraft{file_id:source.id,cash_account:account.clone(),choice:Choice::Create{business_order:4,order_domain:"synthetic bank order".into()},reason:"overpaid total".into()},203).is_err());
            let inventory=ledger.fund_portfolio_inventory().unwrap();
            let mapping=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"split scope".into(),cash_accounts:vec![account.clone()],groups:inventory.groups.iter().map(|g|g.group.id.clone()).collect(),reason:"reviewed fund and cash range".into()},204).unwrap();
            let scope=ledger.finish_fund_portfolio_scope(&mapping,true,205).unwrap().unwrap();
            let query=nanfeng_storage::financial_summary::Query{currency:"CNY".into(),at_ms:210,known_ms:210,market_offset:480,market_max_age:86400000,fx_max_age:86400000,valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,fund_scope:Some(nanfeng_storage::financial_summary::FundScopeQuery{id:scope.id.clone(),nav_max_age_ms:86400000})};
            let pending=ledger.reporting_summary(&query).unwrap();
            assert!(pending.fund_portfolio.unwrap().rows.iter().any(|row|row.issues.iter().any(|issue|issue.code=="split_settlement_incomplete_at_cutoff")));
            selected_scope=Some(scope.id);
        }
    }
    let view=ledger.fund_settlement_view().unwrap();
    assert_eq!(view.receipts.len(),2);
    assert_eq!(view.receipts[0].receipt,first_receipt.unwrap());
    assert!(view.receipts.iter().all(|r|r.cash_status=="linked_current"));
    assert_eq!(ledger.read(&account,240).unwrap().view.cash.to_string(),"978");
    let query=nanfeng_storage::financial_summary::Query{currency:"CNY".into(),at_ms:240,known_ms:240,market_offset:480,market_max_age:86400000,fx_max_age:86400000,valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,fund_scope:Some(nanfeng_storage::financial_summary::FundScopeQuery{id:selected_scope.unwrap(),nav_max_age_ms:86400000})};
    let complete=ledger.reporting_summary(&query).unwrap();
    assert!(!complete.fund_portfolio.unwrap().rows.iter().any(|row|row.issues.iter().any(|issue|issue.code=="split_settlement_incomplete_at_cutoff")));
}

#[test]
fn fund_settlement_schema_migration_preserves_old_rowid_and_source_uniqueness() {
    let cn=rusqlite::Connection::open_in_memory().unwrap();
    cn.execute_batch("CREATE TABLE fund_orders(id TEXT PRIMARY KEY);CREATE TABLE fund_order_confirmations(id TEXT PRIMARY KEY);CREATE TABLE cash_events(id TEXT PRIMARY KEY);").unwrap();
    cn.execute_batch("INSERT INTO fund_orders VALUES('order');INSERT INTO fund_order_confirmations VALUES('confirmation');INSERT INTO cash_events VALUES('cash-old');INSERT INTO cash_events VALUES('cash-new');INSERT INTO cash_events VALUES('cash-another');").unwrap();
    cn.execute_batch(include_str!("../src/fund_settlements.sql")).unwrap();
    cn.execute("INSERT INTO fund_settlement_receipts(rowid,id,owner,order_id,confirmation_id,source,source_ref,cash_event_id,body,sha256) VALUES(17,'old','owner','order','confirmation','bank','old-ref','cash-old',x'01','hash')",[]).unwrap();
    cn.execute_batch(include_str!("../src/fund_settlements_split.sql")).unwrap();
    let (rowid,body):(i64,Vec<u8>)=cn.query_row("SELECT rowid,body FROM fund_settlement_receipts WHERE id='old'",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!(rowid,17);
    assert_eq!(body,vec![1]);
    cn.execute("INSERT INTO fund_settlement_receipts(id,owner,order_id,confirmation_id,source,source_ref,cash_event_id,body,sha256) VALUES('new','owner','order','confirmation','bank','new-ref','cash-new',x'02','hash')",[]).unwrap();
    assert!(cn.execute("INSERT INTO fund_settlement_receipts(id,owner,order_id,confirmation_id,source,source_ref,cash_event_id,body,sha256) VALUES('bad','owner','order','confirmation','bank','new-ref','cash-another',x'03','hash')",[]).is_err());
}

#[test]
fn fund_merged_debit_migration_keeps_old_rowids_and_allows_one_cash_two_allocations() {
    let cn=rusqlite::Connection::open_in_memory().unwrap();
    cn.execute_batch("CREATE TABLE fund_orders(id TEXT PRIMARY KEY);CREATE TABLE fund_order_confirmations(id TEXT PRIMARY KEY);CREATE TABLE cash_events(id TEXT PRIMARY KEY);INSERT INTO fund_orders VALUES('a');INSERT INTO fund_orders VALUES('b');INSERT INTO fund_order_confirmations VALUES('ca');INSERT INTO fund_order_confirmations VALUES('cb');INSERT INTO cash_events VALUES('cash');").unwrap();
    cn.execute_batch(include_str!("../src/fund_settlements.sql")).unwrap();
    cn.execute_batch(include_str!("../src/fund_settlements_split.sql")).unwrap();
    cn.execute("INSERT INTO fund_settlement_receipts(rowid,id,owner,order_id,confirmation_id,source,source_ref,cash_event_id,body,sha256) VALUES(17,'old','owner','a','ca','allocation','one','cash',x'01','hash')",[]).unwrap();
    cn.execute_batch(include_str!("../src/fund_settlements_merged.sql")).unwrap();
    let (rowid,body):(i64,Vec<u8>)=cn.query_row("SELECT rowid,body FROM fund_settlement_receipts WHERE id='old'",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!((rowid,body),(17,vec![1]));
    cn.execute("INSERT INTO fund_settlement_receipts(id,owner,order_id,confirmation_id,source,source_ref,cash_event_id,body,sha256) VALUES('new','owner','b','cb','allocation','two','cash',x'02','hash')",[]).unwrap();
    assert!(cn.execute("INSERT INTO fund_settlement_receipts(id,owner,order_id,confirmation_id,source,source_ref,cash_event_id,body,sha256) VALUES('bad','owner','b','cb','allocation','two','cash',x'03','hash')",[]).is_err());
}

#[test]
fn identity_fund_merged_debit_two_orders_one_cash_reopens_and_freezes_allocation_prefix() {
    check_merged_debit_across_funds(false);
}

#[test]
fn identity_fund_merged_debit_across_two_funds_counts_one_cash_flow() {
    check_merged_debit_across_funds(true);
}

fn check_merged_debit_across_funds(different_funds: bool) {
    use nanfeng_core::{fund_orders::FundOrderKind, fund_platforms::FundPlatform};
    use nanfeng_storage::{fund_settlements::{Choice, Draft as CashDraft}, identity_fund_orders::Draft, ledger_workflow::{Input, Ledger}};
    let root=tempfile::tempdir().unwrap();
    let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let identity=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&identity,"fixture",&session(&identity)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let profile=ledger.configure_fund_account(FundPlatform::Southern,None,"merge owner".into(),true,"explicit synthetic owner".into(),true,100).unwrap();
    let statement=br#"{"version":1,"fund_code":"SYNFUND","currency":"CNY","scope":"single_fund_position","shares":"20","nav":"1","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic statement"}"#.to_vec();
    let file=ledger.archive_fund(&profile.id,"statement.json".into(),statement,true,170).unwrap();
    ledger.confirm_fund(&file.id,&file.raw_sha256,true,180).unwrap();
    let second_file=if different_funds {
        let statement=br#"{"version":1,"fund_code":"SYNOTHER","currency":"CNY","scope":"single_fund_position","shares":"20","nav":"1","as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"second synthetic statement"}"#.to_vec();
        let other=ledger.archive_fund(&profile.id,"other-statement.json".into(),statement,true,171).unwrap();
        ledger.confirm_fund(&other.id,&other.raw_sha256,true,181).unwrap();
        Some(other)
    } else {None};
    let account_preview=ledger.preview_mapped(Input::Account{label:"merged cash".into(),opening:"1000".parse().unwrap(),opening_ms:50,evidence:"synthetic opening".into()},181,Some("CNY".into()),None).unwrap();
    let account=ledger.confirm(&account_preview.token,182).unwrap().result.account.id;
    let mut first_cash=String::new();
    let mut scope=String::new();
    let mut fund_only_scope=String::new();
    let mut one_fund_scope=None;
    let mut mixed_partial_scope=None;
    let mut pending_frozen_id=String::new();
    for part in 1..=2 {
        let statement_id=if part==2 {second_file.as_ref().unwrap_or(&file).id.clone()} else {file.id.clone()};
        let order_preview=ledger.prepare_fund_order(Draft{distribution_ref:None,corrects:None,statement_id,kind:FundOrderKind::Subscribe,currency:"CNY".into(),amount:Some("10".parse().unwrap()),shares:None,order_ms:100+part,estimate:Some("10".parse().unwrap()),estimate_ms:Some(140),reason:format!("independent order {part}")},183+part).unwrap();
        let order=match &order_preview {nanfeng_storage::identity_fund_orders::Preview::Candidate(p)=>p.order.clone(),_=>panic!()};
        ledger.finish_fund_order_preview(&order_preview,true,185+part).unwrap();
        let confirmation_file=ledger.archive_fund_confirmation(&order.id,format!("confirm-{part}.json"),serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":"10","value":"10","nav":"1","confirmation_ms":145,"nav_ms":140,"disclosure_ms":146,"status":"confirmed"})).unwrap(),true,188+part).unwrap();
        let confirmation=ledger.prepare_fund_confirmation(&confirmation_file.id,190+part).unwrap();
        ledger.finish_fund_order_preview(&confirmation,true,192+part).unwrap();
        let wire=serde_json::json!({"order_id":order.id,"confirmation_id":confirmation_file.id,"order_source_fingerprint":order.source_fingerprint,"confirmation_evidence_fingerprint":confirmation_file.raw_sha256,"currency":"CNY","source":"synthetic-allocation","source_ref":format!("order-{part}"),"status":"settled","settlement_ms":150,"actual_amount":"11","fee_amount":"1","merge":{"allocation_index":part,"allocation_count":2,"cash_source":"synthetic-bank","cash_source_ref":"debit-1","total_actual_amount":"22","total_fee_amount":"2"}});
        if part==2 {
            for (name, mut wrong) in [
                ("wrong-root", {let mut x=wire.clone();x["merge"]["cash_source_ref"]="another-debit".into();x}),
                ("duplicate-index", {let mut x=wire.clone();x["merge"]["allocation_index"]=1.into();x}),
                ("overallocated", {let mut x=wire.clone();x["actual_amount"]="12".into();x}),
            ] {
                wrong["source_ref"]=name.into();
                let bad=ledger.archive_fund_settlement(&order.id,format!("{name}.json"),serde_json::to_vec(&wrong).unwrap(),true,194+part).unwrap();
                assert!(ledger.prepare_fund_settlement(CashDraft{file_id:bad.id,cash_account:account.clone(),choice:Choice::Link{cash_event_id:first_cash.clone()},reason:"must reject incorrect allocation".into()},197+part).is_err(),"{name}");
            }
        }
        let source=ledger.archive_fund_settlement(&order.id,format!("allocation-{part}.json"),serde_json::to_vec(&wire).unwrap(),true,194+part).unwrap();
        let choice=if part==1 {Choice::Create{business_order:1,order_domain:"synthetic bank order".into()}} else {Choice::Link{cash_event_id:first_cash.clone()}};
        let draft=CashDraft{file_id:source.id,cash_account:account.clone(),choice,reason:"reviewed exact allocation and one bank debit".into()};
        let preview=ledger.prepare_fund_settlement(draft,197+part).unwrap();
        assert_eq!(preview.amounts.actual_amount.to_string(),"11");
        assert_eq!(preview.amounts.cash_amount.to_string(),"-22");
        ledger.finish_fund_settlement(&preview,true,200+part).unwrap();
        if part==1 {
            first_cash=preview.id.clone();
            assert_eq!(ledger.read(&account,204).unwrap().view.cash.to_string(),"978");
            let inventory=ledger.fund_portfolio_inventory().unwrap();
            if different_funds {assert_eq!(inventory.groups.len(),2,"both fund identities must enter the scope");}
            let mapping=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"merged scope".into(),cash_accounts:vec![account.clone()],groups:inventory.groups.iter().map(|g|g.group.id.clone()).collect(),reason:"reviewed fund and cash range".into()},205).unwrap();
            scope=ledger.finish_fund_portfolio_scope(&mapping,true,206).unwrap().unwrap().id;
            let query=nanfeng_storage::financial_summary::Query{currency:"CNY".into(),at_ms:210,known_ms:210,market_offset:480,market_max_age:86400000,fx_max_age:86400000,valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,fund_scope:Some(nanfeng_storage::financial_summary::FundScopeQuery{id:scope.clone(),nav_max_age_ms:86400000})};
            let pending=ledger.reporting_summary(&query).unwrap();
            assert!(pending.fund_portfolio.as_ref().unwrap().rows.iter().any(|row|row.issues.iter().any(|issue|issue.code=="merged_settlement_incomplete_at_cutoff")));
            pending_frozen_id=ledger.freeze_summary(&query,&pending.fingerprint,211).unwrap().id;
            let fund_mapping=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"merged fund only".into(),cash_accounts:vec![],groups:inventory.groups.iter().map(|g|g.group.id.clone()).collect(),reason:"exclude bank cash from return boundary".into()},212).unwrap();
            fund_only_scope=ledger.finish_fund_portfolio_scope(&fund_mapping,true,213).unwrap().unwrap().id;
            if different_funds {
                let one=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"only first fund".into(),cash_accounts:vec![],groups:vec![inventory.groups[0].group.id.clone()],reason:"reviewed partial fund range".into()},214).unwrap();
                one_fund_scope=Some(ledger.finish_fund_portfolio_scope(&one,true,215).unwrap().unwrap().id);
                let mixed=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft{label:"cash and first fund".into(),cash_accounts:vec![account.clone()],groups:vec![inventory.groups[0].group.id.clone()],reason:"reviewed partial mixed range".into()},216).unwrap();
                mixed_partial_scope=Some(ledger.finish_fund_portfolio_scope(&mixed,true,217).unwrap().unwrap().id);
            }
            let mut fund_query=query.clone();
            fund_query.fund_scope.as_mut().unwrap().id=fund_only_scope.clone();
            let pending_flows=ledger.portfolio_return_sources(&nanfeng_storage::portfolio_returns::scoped::Query{summary:fund_query,from_ms:130}).unwrap();
            assert!(pending_flows.flows.iter().all(|flow|!flow.id.starts_with("fund-")));
            assert!(pending_flows.issues.iter().any(|issue|issue.starts_with("fund_merged_allocation_incomplete:")));
            drop(ledger);
            ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
            assert_eq!(ledger.fund_settlement_view().unwrap().receipts.len(),1);
        }
    }
    let view=ledger.fund_settlement_view().unwrap();
    assert_eq!(view.receipts.len(),2);
    assert!(view.receipts.iter().all(|r|r.receipt.cash_record.event.id==first_cash && r.cash_status=="linked_current"));
    assert_eq!(ledger.read(&account,230).unwrap().view.cash.to_string(),"978");
    let query=nanfeng_storage::financial_summary::Query{currency:"CNY".into(),at_ms:230,known_ms:230,market_offset:480,market_max_age:86400000,fx_max_age:86400000,valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,fund_scope:Some(nanfeng_storage::financial_summary::FundScopeQuery{id:scope,nav_max_age_ms:86400000})};
    let complete=ledger.reporting_summary(&query).unwrap();
    assert!(!complete.fund_portfolio.unwrap().rows.iter().any(|row|row.issues.iter().any(|issue|issue.code=="merged_settlement_incomplete_at_cutoff")));
    let mut fund_query=query.clone();
    fund_query.fund_scope.as_mut().unwrap().id=fund_only_scope;
    let fund_flows=ledger.portfolio_return_sources(&nanfeng_storage::portfolio_returns::scoped::Query{summary:fund_query,from_ms:130}).unwrap();
    let allocated=fund_flows.flows.iter().filter(|flow|flow.id.starts_with("fund-")).collect::<Vec<_>>();
    assert_eq!(allocated.len(),1,"one real debit gives one fund-only return flow");
    assert_eq!(allocated[0].amount.to_string(),"22");
    if let Some(partial_id)=one_fund_scope {
        let mut partial_query=query.clone();
        partial_query.fund_scope.as_mut().unwrap().id=partial_id;
        let partial=ledger.portfolio_return_sources(&nanfeng_storage::portfolio_returns::scoped::Query{summary:partial_query,from_ms:130}).unwrap();
        assert!(partial.flows.iter().all(|flow|!flow.id.starts_with("fund-")),"partial range must not claim the whole debit");
        assert!(partial.issues.iter().any(|issue|issue.starts_with("fund_merged_scope_partial:")));
    }
    if let Some(partial_id)=mixed_partial_scope {
        let mut mixed_query=query.clone();
        mixed_query.fund_scope.as_mut().unwrap().id=partial_id;
        let mixed=ledger.portfolio_return_sources(&nanfeng_storage::portfolio_returns::scoped::Query{summary:mixed_query,from_ms:130}).unwrap();
        assert!(mixed.issues.iter().any(|issue|issue.starts_with("fund_merged_scope_partial:")));
        assert!(mixed.flows.iter().any(|flow|flow.id==first_cash && flow.fixed_external.is_none()),"mixed partial range must leave the real debit unresolved");
    }
    assert!(ledger.summary_history().unwrap().iter().any(|f|f.id==pending_frozen_id && f.report.fund_portfolio.as_ref().unwrap().rows.iter().any(|row|row.issues.iter().any(|issue|issue.code=="merged_settlement_incomplete_at_cutoff"))));
    drop(ledger);
    let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();
    assert_eq!(ledger.fund_settlement_view().unwrap().receipts.len(),2);
    assert_eq!(ledger.read(&account,240).unwrap().view.cash.to_string(),"978");
}
