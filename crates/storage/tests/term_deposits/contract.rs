use super::*;
use nanfeng_core::{
    events::{AccountContext, Evidence},
    term_deposits::{DepositStatus, Settlement, SettlementKind, Terms},
};
use nanfeng_storage::ledger_workflow::{Input, Ledger, TermFundingCorrectionDraft, TermImportedFundingCorrectionDraft, TermSettlementCorrectionDraft, TermImportedSettlementCorrectionDraft, TermActivityCashSourceDraft};

#[test]
fn settled_imported_receipt_and_both_imported_sources_keep_exact_receipts() {
    use nanfeng_storage::financial_files::NormalizedFile;
    for imported_funding in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(TestKeys::default());
        let parent = root.path().join("finance");
        std::fs::create_dir(&parent).unwrap();
        let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
        let profile = profile("11111111111111111111111111111111");
        let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
        let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        let opening = ledger.preview(Input::Account {label:"settled source pairs".into(), opening:"1000".parse().unwrap(), opening_ms:1, evidence:"synthetic opening".into()},100).unwrap();
        let account = ledger.confirm(&opening.token,101).unwrap().result.account;
        let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 1970 - 一月 1, 1970\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,1970-01-01,Old funding,-100\n存款和取款,Data,USD,1970-01-01,New funding,-120\n存款和取款,Data,USD,1970-01-01,Old receipt,102\n存款和取款,Data,USD,1970-01-01,New receipt,122\n存款和取款,Data,USD,1970-01-01,Wrong receipt,121\n存款和取款,Data,USD,1970-01-01,Same amount different receipt,122\n".as_bytes().to_vec();
        let file = ledger.archive_file("settled-pairs.csv".into(),raw.clone(),NormalizedFile {document:nanfeng_core::broker_csv::parse(&raw).unwrap(),trade_times:vec![],balance_times:vec![],values:vec![],policy:serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v3"})}).unwrap();
        let funding_root = if imported_funding {
            let preview = ledger.preview_activity_cash_import(&file.id,8,&account.id,20,0,"synthetic mapping".into(),102).unwrap();
            ledger.confirm_activity_cash_import(&preview.token,"".into(),103).unwrap().event_id
        } else {
            let preview = ledger.preview(Input::Cash {account:account.id.clone(),amount:"-100".parse().unwrap(),effective_ms:20,order:1,evidence:"funding receipt".into()},102).unwrap();
            ledger.confirm(&preview.token,103).unwrap(); preview.token
        };
        let terms = Terms {id:id(951),context:AccountContext {owner:profile.user_id.clone(),account:account.id.clone(),currency:account.currency.clone()},principal:"100".parse().unwrap(),opened_ms:20,maturity_ms:50,funding_cash_root:funding_root.clone(),evidence:evidence(951)};
        ledger.open_term_deposit(&account.id,&terms).unwrap();
        let receipt_preview = ledger.preview_activity_cash_import(&file.id,10,&account.id,60,0,"synthetic mapping".into(),104).unwrap();
        let receipt_root = ledger.confirm_activity_cash_import(&receipt_preview.token,"".into(),105).unwrap().event_id;
        let settlement = Settlement {id:id(952),deposit_id:terms.id.clone(),kind:SettlementKind::Matured,settled_ms:60,interest:"3".parse().unwrap(),tax:"1".parse().unwrap(),penalty:"0".parse().unwrap(),receipt_cash_root:receipt_root.clone(),evidence:evidence(952)};
        ledger.settle_term_deposit(&account.id,&settlement).unwrap();
        let query=nanfeng_storage::financial_summary::Query {currency:account.currency.clone(),at_ms:70,known_ms:106,market_offset:0,market_max_age:0,fx_max_age:0,valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,fund_scope:None};
        let old=ledger.reporting_summary(&query).unwrap();
        let frozen=ledger.freeze_summary(&query,&old.fingerprint,107).unwrap();
        let source = |line,effective_ms| TermActivityCashSourceDraft {file_id:file.id.clone(),source_line:line,effective_ms,offset_minutes:0,mapping_evidence:"synthetic mapping".into()};
        let draft=TermImportedSettlementCorrectionDraft {base:TermSettlementCorrectionDraft {account:account.id.clone(),deposit_id:terms.id.clone(),expected_funding_revision:terms.id.clone(),expected_settlement_revision:settlement.id.clone(),principal:"120".parse().unwrap(),opened_ms:22,settled_ms:61,funding_order:1,receipt_order:1,evidence:"corrected source pair".into()},funding_source:imported_funding.then(||source(9,22)),receipt_source:Some(source(11,61))};
        let other_opening=ledger.preview(Input::Account {label:"other synthetic USD account".into(),opening:"100".parse().unwrap(),opening_ms:1,evidence:"separate account".into()},108).unwrap();
        let other=ledger.confirm(&other_opening.token,109).unwrap().result.account;
        assert!(ledger.preview_activity_cash_import(&file.id,11,&other.id,61,0,"wrong account mapping".into(),110).is_err(),"broker source account cannot move to another local account");
        assert!(ledger.preview_term_imported_settlement_correction(TermImportedSettlementCorrectionDraft {base:TermSettlementCorrectionDraft {account:other.id,..draft.base.clone()},..draft.clone()},110).is_err(),"deposit does not belong to the other account");
        assert!(ledger.preview_term_imported_settlement_correction(TermImportedSettlementCorrectionDraft {receipt_source:Some(source(12,61)),..draft.clone()},108).is_err(),"wrong receipt amount");
        assert!(ledger.preview_term_imported_settlement_correction(TermImportedSettlementCorrectionDraft {receipt_source:Some(TermActivityCashSourceDraft {offset_minutes:-60,..source(11,61)}),..draft.clone()},108).is_err(),"wrong local settlement date");
        assert!(ledger.preview_term_imported_settlement_correction(TermImportedSettlementCorrectionDraft {receipt_source:Some(source(10,61)),..draft.clone()},108).is_err(),"old imported line cannot replace itself");
        if imported_funding {
            assert!(ledger.preview_term_imported_settlement_correction(TermImportedSettlementCorrectionDraft {receipt_source:Some(source(9,61)),..draft.clone()},108).is_err(),"both ends cannot select the same row");
        }
        let preview=ledger.preview_term_imported_settlement_correction(draft.clone(),110).unwrap();
        assert_eq!(preview.original_receipt_source.as_ref().unwrap().event_id,receipt_root);
        assert_eq!(preview.receipt_source.as_ref().unwrap().source_line,11);
        assert_eq!(ledger.read(&account.id,110).unwrap().cash_events.len(),2,"preview must not write");
        let confirmed=ledger.confirm_term_imported_settlement_correction(&preview.token,111).unwrap();
        assert_eq!(ledger.read(&account.id,111).unwrap().cash_events.len(),6);
        assert!(ledger.activity_cash_import_receipt(&file.id,10).unwrap().unwrap().reversed);
        assert_eq!(ledger.activity_cash_import_receipt(&file.id,11).unwrap().unwrap().event_id,confirmed.view.settlement.as_ref().unwrap().receipt_cash_root);
        if imported_funding {
            assert!(ledger.activity_cash_import_receipt(&file.id,8).unwrap().unwrap().reversed);
            assert_eq!(ledger.activity_cash_import_receipt(&file.id,9).unwrap().unwrap().event_id,confirmed.view.terms.funding_cash_root);
        }
        assert!(ledger.confirm_term_imported_settlement_correction(&preview.token,112).unwrap().already_confirmed);
        assert!(ledger.preview_term_imported_settlement_correction(draft,112).is_err(),"stale versions must fail");
        assert_eq!(ledger.summary_history().unwrap()[0].report.fingerprint,frozen.report.fingerprint);
        let mut latest_token=preview.token.clone();
        if !imported_funding {
            let source_only=TermImportedSettlementCorrectionDraft {base:TermSettlementCorrectionDraft {account:account.id.clone(),deposit_id:terms.id.clone(),expected_funding_revision:terms.id.clone(),expected_settlement_revision:preview.token.clone(),principal:"120".parse().unwrap(),opened_ms:22,settled_ms:61,funding_order:1,receipt_order:1,evidence:"correct receipt provenance without changing amount".into()},funding_source:None,receipt_source:Some(source(13,61))};
            let second=ledger.preview_term_imported_settlement_correction(source_only,114).unwrap();
            assert_eq!(second.receipt_source.as_ref().unwrap().possible_duplicate_events,[confirmed.view.settlement.as_ref().unwrap().receipt_cash_root.clone()]);
            let second_result=ledger.confirm_term_imported_settlement_correction(&second.token,115).unwrap();
            latest_token=second.token;
            assert!(ledger.activity_cash_import_receipt(&file.id,11).unwrap().unwrap().reversed);
            assert_eq!(ledger.activity_cash_import_receipt(&file.id,13).unwrap().unwrap().event_id,second_result.view.settlement.as_ref().unwrap().receipt_cash_root);
        }
        drop(ledger);
        let mut reopened=Ledger::open_identity(&parent,keys,&grant).unwrap();
        assert!(reopened.confirm_term_imported_settlement_correction(&latest_token,116).unwrap().already_confirmed);
        assert_eq!(reopened.activity_cash_import_receipt(&file.id,11).unwrap().unwrap().event_id,confirmed.view.settlement.as_ref().unwrap().receipt_cash_root);
    }
}

#[test]
fn settled_imported_funding_and_manual_receipt_correct_atomically() {
    use nanfeng_storage::financial_files::NormalizedFile;
    let root=tempfile::tempdir().unwrap();
    let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance"); std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let profile=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&profile,"fixture",&session(&profile)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let opening=ledger.preview(Input::Account{label:"settled imported funding".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"synthetic opening".into()},100).unwrap();
    let account=ledger.confirm(&opening.token,101).unwrap().result.account;
    let raw="Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 1970 - 一月 1, 1970\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,1970-01-01,Old funding,-100\n存款和取款,Data,USD,1970-01-01,Correct funding,-120\n".as_bytes().to_vec();
    let file=ledger.archive_file("settled-imported.csv".into(),raw.clone(),NormalizedFile{
        document:nanfeng_core::broker_csv::parse(&raw).unwrap(),trade_times:vec![],balance_times:vec![],values:vec![],
        policy:serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v3"}),
    }).unwrap();
    let first=ledger.preview_activity_cash_import(&file.id,8,&account.id,20,0,"synthetic account mapping".into(),102).unwrap();
    let imported=ledger.confirm_activity_cash_import(&first.token,"".into(),103).unwrap();
    let terms=Terms{id:id(941),context:AccountContext{owner:profile.user_id.clone(),account:account.id.clone(),currency:account.currency.clone()},
        principal:"100".parse().unwrap(),opened_ms:20,maturity_ms:50,funding_cash_root:imported.event_id.clone(),evidence:evidence(941)};
    ledger.open_term_deposit(&account.id,&terms).unwrap();
    let receipt=ledger.preview(Input::Cash{account:account.id.clone(),amount:"102".parse().unwrap(),effective_ms:60,order:1,evidence:"synthetic original receipt".into()},104).unwrap();
    ledger.confirm(&receipt.token,105).unwrap();
    let settlement=Settlement{id:id(942),deposit_id:terms.id.clone(),kind:SettlementKind::Matured,settled_ms:60,
        interest:"3".parse().unwrap(),tax:"1".parse().unwrap(),penalty:"0".parse().unwrap(),receipt_cash_root:receipt.token,evidence:evidence(942)};
    ledger.settle_term_deposit(&account.id,&settlement).unwrap();
    let query=nanfeng_storage::financial_summary::Query{currency:account.currency.clone(),at_ms:70,known_ms:106,market_offset:0,market_max_age:0,fx_max_age:0,
        valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,fund_scope:None};
    let old=ledger.reporting_summary(&query).unwrap();
    let frozen=ledger.freeze_summary(&query,&old.fingerprint,107).unwrap();
    let draft=TermImportedSettlementCorrectionDraft{base:TermSettlementCorrectionDraft{
        account:account.id.clone(),deposit_id:terms.id.clone(),expected_funding_revision:terms.id.clone(),expected_settlement_revision:settlement.id.clone(),
        principal:"120".parse().unwrap(),opened_ms:22,settled_ms:61,funding_order:1,receipt_order:1,evidence:"corrected original source and receipt".into()},
        funding_source:Some(TermActivityCashSourceDraft{file_id:file.id.clone(),source_line:9,effective_ms:22,offset_minutes:0,mapping_evidence:"synthetic account mapping".into()}),
        receipt_source:None};
    let preview=ledger.preview_term_imported_settlement_correction(draft,110).unwrap();
    assert_eq!(preview.after.terms.principal.to_string(),"120");
    assert_eq!(ledger.read(&account.id,110).unwrap().cash_events.len(),2);
    assert_eq!(preview.funding_source.as_ref().unwrap().source_line,9);
    assert_eq!(preview.original_funding_source.as_ref().unwrap().source_line,8);
    drop(ledger);
    {
        let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(profile.key()),keys.clone()).unwrap();
        vault.database().write(|tx|tx.execute_batch("CREATE TRIGGER synthetic_imported_settled_failure BEFORE INSERT ON term_deposit_settled_cash_corrections BEGIN SELECT RAISE(ABORT,'synthetic imported settled failure'); END;")).unwrap();
    }
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let failed=ledger.preview_term_imported_settlement_correction(TermImportedSettlementCorrectionDraft{base:TermSettlementCorrectionDraft{
        account:account.id.clone(),deposit_id:terms.id.clone(),expected_funding_revision:terms.id.clone(),expected_settlement_revision:settlement.id.clone(),
        principal:"120".parse().unwrap(),opened_ms:22,settled_ms:61,funding_order:1,receipt_order:1,evidence:"corrected original source and receipt".into()},
        funding_source:Some(TermActivityCashSourceDraft{file_id:file.id.clone(),source_line:9,effective_ms:22,offset_minutes:0,mapping_evidence:"synthetic account mapping".into()}),receipt_source:None},110).unwrap();
    assert!(ledger.confirm_term_imported_settlement_correction(&failed.token,111).is_err());
    assert_eq!(ledger.read(&account.id,111).unwrap().cash_events.len(),2);
    assert!(!ledger.activity_cash_import_receipt(&file.id,8).unwrap().unwrap().reversed);
    assert!(ledger.activity_cash_import_receipt(&file.id,9).unwrap().is_none());
    drop(ledger);
    {
        let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(profile.key()),keys.clone()).unwrap();
        vault.database().write(|tx|tx.execute_batch("DROP TRIGGER synthetic_imported_settled_failure;")).unwrap();
    }
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    assert!(ledger.confirm_term_imported_settlement_correction(&failed.token,112).is_err());
    let retry=ledger.preview_term_imported_settlement_correction(TermImportedSettlementCorrectionDraft{base:TermSettlementCorrectionDraft{
        account:account.id.clone(),deposit_id:terms.id.clone(),expected_funding_revision:terms.id.clone(),expected_settlement_revision:settlement.id.clone(),
        principal:"120".parse().unwrap(),opened_ms:22,settled_ms:61,funding_order:1,receipt_order:1,evidence:"corrected original source and receipt".into()},
        funding_source:Some(TermActivityCashSourceDraft{file_id:file.id.clone(),source_line:9,effective_ms:22,offset_minutes:0,mapping_evidence:"synthetic account mapping".into()}),receipt_source:None},113).unwrap();
    let confirmed=ledger.confirm_term_imported_settlement_correction(&retry.token,114).unwrap();
    assert_eq!(confirmed.snapshot.view.cash.to_string(),"1002");
    assert_eq!(ledger.read(&account.id,114).unwrap().cash_events.len(),6);
    assert!(ledger.activity_cash_import_receipt(&file.id,8).unwrap().unwrap().reversed);
    assert_eq!(ledger.activity_cash_import_receipt(&file.id,9).unwrap().unwrap().event_id,confirmed.view.terms.funding_cash_root);
    assert!(ledger.confirm_term_imported_settlement_correction(&retry.token,115).unwrap().already_confirmed);
    assert_eq!(ledger.summary_history().unwrap()[0].report.fingerprint,frozen.report.fingerprint);
    assert_ne!(ledger.reporting_summary(&nanfeng_storage::financial_summary::Query{known_ms:115,..query}).unwrap().fingerprint,old.fingerprint);
    drop(ledger);
    let mut reopened=Ledger::open_identity(&parent,keys,&grant).unwrap();
    assert!(reopened.confirm_term_imported_settlement_correction(&retry.token,116).unwrap().already_confirmed);
    assert_eq!(reopened.activity_cash_import_receipt(&file.id,9).unwrap().unwrap().event_id,confirmed.view.terms.funding_cash_root);
}

#[test]
fn imported_funding_correction_replaces_an_archived_row_atomically() {
    use nanfeng_storage::financial_files::NormalizedFile;
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account {label:"Imported funding".into(), opening:"1000".parse().unwrap(), opening_ms:1, evidence:"synthetic opening".into()}, 100).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;
    let raw = "Statement,Header,Field,Value\nStatement,Data,Period,\"一月 1, 1970 - 一月 1, 1970\"\n账户信息,Header,域名称,域值\n账户信息,Data,账户,U_SYN\n交易,Header,DataDiscriminator,资产分类,货币,代码\n交易,Data,Order,股票,USD,ABC\n存款和取款,Header,货币,结算日期,描述,金额\n存款和取款,Data,USD,1970-01-01,Synthetic old funding,-100\n存款和取款,Data,USD,1970-01-01,Synthetic corrected funding,-120\n".as_bytes().to_vec();
    let file = ledger.archive_file("imported-funding.csv".into(), raw.clone(), NormalizedFile {
        document:nanfeng_core::broker_csv::parse(&raw).unwrap(), trade_times:vec![], balance_times:vec![], values:vec![],
        policy:serde_json::json!({"mode":"ibkr-activity-readonly-inventory-v3"}),
    }).unwrap();
    let first = ledger.preview_activity_cash_import(&file.id, 8, &account.id, 20, 0, "synthetic account mapping".into(), 102).unwrap();
    let original = ledger.confirm_activity_cash_import(&first.token, "".into(), 103).unwrap();
    let terms = Terms {id:id(901), context:AccountContext {owner:profile.user_id.clone(),account:account.id.clone(),currency:account.currency.clone()},
        principal:"100".parse().unwrap(),opened_ms:20,maturity_ms:50,funding_cash_root:original.event_id.clone(),evidence:evidence(901)};
    ledger.open_term_deposit(&account.id, &terms).unwrap();
    let query = nanfeng_storage::financial_summary::Query {currency:account.currency.clone(),at_ms:40,known_ms:104,market_offset:0,market_max_age:0,fx_max_age:0,
        valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,fund_scope:None};
    let old = ledger.reporting_summary(&query).unwrap();
    let frozen = ledger.freeze_summary(&query,&old.fingerprint,105).unwrap();
    let draft = TermImportedFundingCorrectionDraft {account:account.id.clone(),deposit_id:terms.id.clone(),expected_revision:terms.id.clone(),
        file_id:file.id.clone(),source_line:9,effective_ms:22,offset_minutes:0,mapping_evidence:"synthetic account mapping".into(),
        evidence:"corrected archived statement row".into()};
    let preview = ledger.preview_term_imported_funding_correction(draft.clone(), 110).unwrap();
    assert_eq!(preview.after.terms.principal.to_string(),"120");
    assert_eq!(ledger.read(&account.id,110).unwrap().cash_events.len(),1,"preview is read only");
    assert!(ledger.preview_term_imported_funding_correction(TermImportedFundingCorrectionDraft {source_line:8,..draft.clone()},110).is_err(),"already posted row cannot replace itself");
    drop(ledger);
    {
        let mut vault = nanfeng_storage::managed::ManagedVault::open(&parent.join(profile.key()), keys.clone()).unwrap();
        vault.database().write(|tx| tx.execute_batch(
            "CREATE TRIGGER synthetic_imported_revision_failure BEFORE INSERT ON term_deposit_funding_revisions BEGIN SELECT RAISE(ABORT,'synthetic imported revision failure'); END;"
        )).unwrap();
    }
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let failed = ledger.preview_term_imported_funding_correction(draft.clone(),110).unwrap();
    assert!(ledger.confirm_term_imported_funding_correction(&failed.token,111).is_err(),"revision insertion failure must roll back both source-owned cash events");
    assert_eq!(ledger.read(&account.id,112).unwrap().cash_events.len(),1);
    assert_eq!(ledger.read(&account.id,112).unwrap().view.cash.to_string(),"900");
    assert!(!ledger.activity_cash_import_receipt(&file.id,8).unwrap().unwrap().reversed);
    assert!(ledger.activity_cash_import_receipt(&file.id,9).unwrap().is_none());
    drop(ledger);
    {
        let mut vault = nanfeng_storage::managed::ManagedVault::open(&parent.join(profile.key()), keys.clone()).unwrap();
        vault.database().write(|tx| tx.execute_batch("DROP TRIGGER synthetic_imported_revision_failure;")).unwrap();
    }
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert!(ledger.confirm_term_imported_funding_correction(&failed.token,112).is_err(),"rolled-back token has no durable receipt");
    let preview = ledger.preview_term_imported_funding_correction(draft,113).unwrap();
    let confirmed = ledger.confirm_term_imported_funding_correction(&preview.token,114).unwrap();
    assert_eq!(confirmed.view.terms.principal.to_string(),"120");
    assert_eq!(confirmed.snapshot.view.cash.to_string(),"880");
    assert_eq!(ledger.confirm_term_imported_funding_correction(&preview.token,115).unwrap().view.terms.principal.to_string(),"120");
    assert_eq!(ledger.read(&account.id,115).unwrap().cash_events.len(),3);
    let old_receipt = ledger.activity_cash_import_receipt(&file.id,8).unwrap().unwrap();
    let new_receipt = ledger.activity_cash_import_receipt(&file.id,9).unwrap().unwrap();
    assert!(old_receipt.reversed);
    assert!(!new_receipt.reversed);
    assert_eq!(new_receipt.event_id,confirmed.view.terms.funding_cash_root);
    assert_eq!(ledger.summary_history().unwrap()[0].report.fingerprint,frozen.report.fingerprint);
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.term_deposits(&account.id,40).unwrap()[0].terms.principal.to_string(),"120");
    assert_eq!(reopened.activity_cash_import_receipt(&file.id,9).unwrap().unwrap().event_id,new_receipt.event_id);
}

fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn evidence(n: u32) -> Evidence {
    Evidence {
        source: "synthetic statement".into(),
        natural_key: format!("term-{n}"),
        version: "1".into(),
        raw: format!("synthetic-{n}").into_bytes(),
    }
}

#[test]
fn funding_correction_is_one_confirmed_fact_and_old_freeze_replays() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account {
        label: "Synthetic deposit account".into(), opening: "1000".parse().unwrap(),
        opening_ms: 1, evidence: "synthetic opening".into(),
    }, 100).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;
    let funding = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "-100".parse().unwrap(),
        effective_ms: 20, order: 1, evidence: "synthetic funding".into(),
    }, 102).unwrap();
    ledger.confirm(&funding.token, 103).unwrap();
    let terms = Terms {
        id: id(10), context: AccountContext { owner: profile.user_id.clone(),
            account: account.id.clone(), currency: account.currency.clone() },
        principal: "100".parse().unwrap(), opened_ms: 20, maturity_ms: 50,
        funding_cash_root: funding.token.clone(), evidence: evidence(1),
    };
    ledger.open_term_deposit(&account.id, &terms).unwrap();
    let query = nanfeng_storage::financial_summary::Query {
        currency: account.currency.clone(), at_ms: 40, known_ms: 103,
        market_offset: 0, market_max_age: 0, fx_max_age: 0,
        valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,
        fund_scope: None,
    };
    let original = ledger.reporting_summary(&query).unwrap();
    let frozen = ledger.freeze_summary(&query, &original.fingerprint, 104).unwrap();
    assert!(serde_json::to_value(&frozen).unwrap()["report"]["cursor"].get("term_funding_revisions").is_none(),
        "zero default keeps older frozen cursor JSON byte-compatible");
    let preview = ledger.preview_term_funding_correction(TermFundingCorrectionDraft {
        account: account.id.clone(), deposit_id: terms.id.clone(),
        expected_revision: terms.id.clone(), principal: "120".parse().unwrap(),
        opened_ms: 22, order: 1, evidence: "synthetic corrected deposit statement".into(),
    }, 110).unwrap();
    assert_eq!(preview.before.terms.principal.to_string(), "100");
    assert_eq!(preview.after.terms.principal.to_string(), "120");
    assert_eq!(ledger.term_deposits(&account.id, 40).unwrap()[0].terms.principal.to_string(), "100",
        "preview never writes financial facts");
    let confirmed = ledger.confirm_term_funding_correction(&preview.token, 111).unwrap();
    assert!(!confirmed.already_confirmed);
    assert_eq!(confirmed.view.terms.principal.to_string(), "120");
    assert_eq!(confirmed.view.terms.opened_ms, 22);
    assert_ne!(confirmed.view.terms.funding_cash_root, funding.token);
    assert_eq!(ledger.confirm_term_funding_correction(&preview.token, 112).unwrap().view.terms.principal.to_string(), "120",
        "retry must resolve the same receipt without another cash record");
    assert_eq!(ledger.read(&account.id, 112).unwrap().cash_events.len(), 3,
        "one old record, one reversal and one replacement; retry adds nothing");
    assert!(ledger.preview_term_funding_correction(TermFundingCorrectionDraft {
        account: account.id.clone(), deposit_id: terms.id.clone(), expected_revision: terms.id.clone(),
        principal: "130".parse().unwrap(), opened_ms: 23, order: 1,
        evidence: "stale correction".into(),
    }, 112).is_err(), "an old term version cannot fork a new funding chain");
    assert_eq!(ledger.read(&account.id, 112).unwrap().view.cash.to_string(), "880");
    let revised = ledger.reporting_summary(&nanfeng_storage::financial_summary::Query {
        known_ms: 112, ..query.clone()
    }).unwrap();
    assert_eq!(revised.cursor.term_funding_revisions, 1);
    assert_eq!(revised.rows[0].term_deposit_principal.unwrap().to_string(), "120");
    assert_ne!(revised.fingerprint, original.fingerprint);
    let stale = ledger.preview_term_funding_correction(TermFundingCorrectionDraft {
        account: account.id.clone(), deposit_id: terms.id.clone(), expected_revision: preview.token.clone(),
        principal: "130".parse().unwrap(), opened_ms: 23, order: 1,
        evidence: "synthetic second correction".into(),
    }, 113).unwrap();
    let unrelated = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "5".parse().unwrap(),
        effective_ms: 24, order: 1, evidence: "synthetic unrelated cash".into(),
    }, 114).unwrap();
    ledger.confirm(&unrelated.token, 115).unwrap();
    assert!(ledger.confirm_term_funding_correction(&stale.token, 116).is_err(),
        "cash changes after preview require a fresh whole correction review");
    assert_eq!(ledger.term_deposits(&account.id, 40).unwrap()[0].terms.principal.to_string(), "120");
    ledger.cancel_term_funding_correction(&stale.token).unwrap();
    assert_eq!(ledger.summary_history().unwrap()[0].id, frozen.id);
    assert_eq!(ledger.summary_history().unwrap()[0].report.fingerprint, original.fingerprint);
    let receipt = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "122".parse().unwrap(),
        effective_ms: 60, order: 1, evidence: "synthetic maturity receipt".into(),
    }, 117).unwrap();
    ledger.confirm(&receipt.token, 118).unwrap();
    ledger.record_term_deposit_settlement(&account.id, terms.id.clone(), SettlementKind::Matured,
        60, "3".parse().unwrap(), "1".parse().unwrap(), "0".parse().unwrap(),
        receipt.token, "synthetic settlement".into()).unwrap();
    assert!(ledger.preview_term_funding_correction(TermFundingCorrectionDraft {
        account: account.id.clone(), deposit_id: terms.id.clone(), expected_revision: preview.token.clone(),
        principal: "130".parse().unwrap(), opened_ms: 23, order: 1,
        evidence: "post-settlement correction".into(),
    }, 119).is_err(), "a settled deposit requires a separate two-ended correction design");
    let backups = root.path().join("backups");
    let backup = ledger.backup_finance(&backups).unwrap();
    assert_eq!(backup.manifest.schema_version, 63, "recovery catalog includes the current immutable fund settlement migrations");
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = ledger.restore_finance(&backups, &backup.id, &code, keys.clone(), 120).unwrap();
    assert_eq!(recovered.snapshots.len(), 1);
    assert_eq!(recovered.snapshots[0].view.cash.to_string(),
        ledger.read(&account.id, 120).unwrap().view.cash.to_string());
    drop(ledger);
    let grant = cache.save_verified(&profile, "reopen", &session(&profile)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.term_deposits(&account.id, 40).unwrap()[0].terms.principal.to_string(), "120");
    assert_eq!(reopened.confirm_term_funding_correction(&preview.token, 120).unwrap().view.terms.principal.to_string(), "120");
    assert_eq!(reopened.summary_history().unwrap()[0].report.fingerprint, original.fingerprint);
}

#[test]
fn funding_correction_rolls_back_cash_when_revision_insert_fails() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account {
        label: "rollback deposit".into(), opening: "1000".parse().unwrap(),
        opening_ms: 1, evidence: "synthetic opening".into(),
    }, 100).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;
    let funding = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "-100".parse().unwrap(),
        effective_ms: 20, order: 1, evidence: "synthetic funding".into(),
    }, 102).unwrap();
    ledger.confirm(&funding.token, 103).unwrap();
    let terms = Terms {
        id: id(12), context: AccountContext { owner: profile.user_id.clone(),
            account: account.id.clone(), currency: account.currency.clone() },
        principal: "100".parse().unwrap(), opened_ms: 20, maturity_ms: 50,
        funding_cash_root: funding.token.clone(), evidence: evidence(12),
    };
    ledger.open_term_deposit(&account.id, &terms).unwrap();
    drop(ledger);
    {
        let mut vault = nanfeng_storage::managed::ManagedVault::open(&parent.join(profile.key()), keys.clone()).unwrap();
        vault.database().write(|tx| tx.execute_batch(
            "CREATE TRIGGER synthetic_revision_failure BEFORE INSERT ON term_deposit_funding_revisions BEGIN SELECT RAISE(ABORT,'synthetic revision failure'); END;"
        )).unwrap();
    }
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let preview = ledger.preview_term_funding_correction(TermFundingCorrectionDraft {
        account: account.id.clone(), deposit_id: terms.id.clone(), expected_revision: terms.id.clone(),
        principal: "120".parse().unwrap(), opened_ms: 22, order: 1,
        evidence: "synthetic corrected statement".into(),
    }, 110).unwrap();
    assert!(ledger.confirm_term_funding_correction(&preview.token, 111).is_err());
    assert_eq!(ledger.read(&account.id, 112).unwrap().cash_events.len(), 1,
        "cash command and both events must roll back with the failed revision");
    assert_eq!(ledger.read(&account.id, 112).unwrap().view.cash.to_string(), "900");
    assert_eq!(ledger.term_deposits(&account.id, 40).unwrap()[0].terms.principal.to_string(), "100");
    drop(ledger);
    {
        let mut vault = nanfeng_storage::managed::ManagedVault::open(&parent.join(profile.key()), keys.clone()).unwrap();
        vault.database().write(|tx| tx.execute_batch("DROP TRIGGER synthetic_revision_failure;")).unwrap();
    }
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert!(ledger.confirm_term_funding_correction(&preview.token, 113).is_err(),
        "a failed, rolled-back token must not become a persisted receipt");
    let retry = ledger.preview_term_funding_correction(TermFundingCorrectionDraft {
        account: account.id.clone(), deposit_id: terms.id.clone(), expected_revision: terms.id.clone(),
        principal: "120".parse().unwrap(), opened_ms: 22, order: 1,
        evidence: "synthetic corrected statement".into(),
    }, 114).unwrap();
    ledger.confirm_term_funding_correction(&retry.token, 115).unwrap();
    assert_eq!(ledger.read(&account.id, 116).unwrap().cash_events.len(), 3);
}

#[test]
fn funding_correction_rejects_imported_cash_root() {
    use nanfeng_core::events::{Action, CashFact, Command, NewEvent};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account {
        label: "imported deposit".into(), opening: "1000".parse().unwrap(),
        opening_ms: 1, evidence: "synthetic opening".into(),
    }, 100).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;
    drop(ledger);
    let imported_id = id(13);
    let context = AccountContext { owner: profile.user_id.clone(), account: account.id.clone(),
        currency: account.currency.clone() };
    {
        let mut vault = nanfeng_storage::managed::ManagedVault::open(&parent.join(profile.key()), keys.clone()).unwrap();
        nanfeng_storage::events::append(vault.database(), &Command {
            context: context.clone(), id: id(14), events: vec![NewEvent {
                id: imported_id.clone(), evidence: Evidence { source: "synthetic-bank-import".into(),
                    natural_key: "statement-row-1".into(), version: "1".into(), raw: b"synthetic imported row".to_vec() },
                action: Action::Record { fact: CashFact { amount: "-100".parse().unwrap(),
                    currency: account.currency.clone(), effective_ms: 20, order: 1,
                    order_domain: "synthetic-bank-import".into() } },
            }],
        }, || Ok(102)).unwrap();
    }
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let terms = Terms { id: id(15), context, principal: "100".parse().unwrap(),
        opened_ms: 20, maturity_ms: 50, funding_cash_root: imported_id.clone(), evidence: evidence(15) };
    ledger.open_term_deposit(&account.id, &terms).unwrap();
    assert!(ledger.preview_term_funding_correction(TermFundingCorrectionDraft {
        account: account.id.clone(), deposit_id: terms.id.clone(), expected_revision: terms.id.clone(),
        principal: "120".parse().unwrap(), opened_ms: 22, order: 1,
        evidence: "synthetic corrected statement".into(),
    }, 110).is_err(), "an imported cash root must not be replaced through the manual correction flow");
    assert_eq!(ledger.read(&account.id, 111).unwrap().cash_events.len(), 1);
    assert_eq!(ledger.term_deposits(&account.id, 40).unwrap()[0].terms.principal.to_string(), "100");
    let receipt = ledger.preview(Input::Cash { account: account.id.clone(), amount: "102".parse().unwrap(),
        effective_ms: 60, order: 1, evidence: "synthetic manual receipt".into() }, 112).unwrap();
    ledger.confirm(&receipt.token, 113).unwrap();
    ledger.settle_term_deposit(&account.id, &Settlement { id: id(151), deposit_id: terms.id.clone(),
        kind: SettlementKind::Matured, settled_ms: 60, interest: "3".parse().unwrap(),
        tax: "1".parse().unwrap(), penalty: "0".parse().unwrap(),
        receipt_cash_root: receipt.token, evidence: evidence(151) }).unwrap();
    assert!(ledger.preview_term_settlement_correction(TermSettlementCorrectionDraft {
        account: account.id.clone(), deposit_id: terms.id.clone(),
        expected_funding_revision: terms.id.clone(), expected_settlement_revision: id(151),
        principal: "120".parse().unwrap(), opened_ms: 22, settled_ms: 61,
        funding_order: 1, receipt_order: 1, evidence: "synthetic correction".into(),
    }, 114).is_err(), "one imported cash root rejects the entire two-ended manual correction");
    assert_eq!(ledger.read(&account.id, 115).unwrap().cash_events.len(), 2);
}

#[test]
fn settled_manual_deposit_corrects_both_cash_roots_atomically_and_replays_old_freeze() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account {
        label: "settled correction account".into(), opening: "1000".parse().unwrap(),
        opening_ms: 1, evidence: "synthetic opening".into(),
    }, 100).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;
    let funding = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "-100".parse().unwrap(),
        effective_ms: 20, order: 1, evidence: "synthetic original funding".into(),
    }, 102).unwrap();
    ledger.confirm(&funding.token, 103).unwrap();
    let terms = Terms {
        id: id(16), context: AccountContext { owner: profile.user_id.clone(),
            account: account.id.clone(), currency: account.currency.clone() },
        principal: "100".parse().unwrap(), opened_ms: 20, maturity_ms: 50,
        funding_cash_root: funding.token.clone(), evidence: evidence(16),
    };
    ledger.open_term_deposit(&account.id, &terms).unwrap();
    let receipt = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "102".parse().unwrap(),
        effective_ms: 60, order: 1, evidence: "synthetic original receipt".into(),
    }, 104).unwrap();
    ledger.confirm(&receipt.token, 105).unwrap();
    let settlement = Settlement {
        id: id(17), deposit_id: terms.id.clone(), kind: SettlementKind::Matured,
        settled_ms: 60, interest: "3".parse().unwrap(), tax: "1".parse().unwrap(),
        penalty: "0".parse().unwrap(), receipt_cash_root: receipt.token.clone(), evidence: evidence(17),
    };
    ledger.settle_term_deposit(&account.id, &settlement).unwrap();
    let query = nanfeng_storage::financial_summary::Query {
        currency: account.currency.clone(), at_ms: 70, known_ms: 105,
        market_offset: 0, market_max_age: 0, fx_max_age: 0,
        valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,
        fund_scope: None,
    };
    let old = ledger.reporting_summary(&query).unwrap();
    let frozen = ledger.freeze_summary(&query, &old.fingerprint, 106).unwrap();
    assert!(serde_json::to_value(&frozen).unwrap()["report"]["cursor"]
        .get("term_settled_cash_corrections").is_none(), "old cursor JSON stays byte-compatible");
    let draft = TermSettlementCorrectionDraft {
        account: account.id.clone(), deposit_id: terms.id.clone(),
        expected_funding_revision: terms.id.clone(), expected_settlement_revision: settlement.id.clone(),
        principal: "120".parse().unwrap(), opened_ms: 22, settled_ms: 61,
        funding_order: 1, receipt_order: 1,
        evidence: "synthetic corrected bank contract and receipt".into(),
    };
    let preview = ledger.preview_term_settlement_correction(draft.clone(), 110).unwrap();
    assert_eq!(preview.before.terms.principal.to_string(), "100");
    assert_eq!(preview.after.terms.principal.to_string(), "120");
    assert_eq!(preview.after.receipt_cash.as_ref().unwrap().amount.to_string(), "122");
    assert_eq!(ledger.read(&account.id, 110).unwrap().cash_events.len(), 2,
        "preview cannot persist any of the four cash events");
    assert!(ledger.preview_term_settlement_correction(TermSettlementCorrectionDraft {
        settled_ms: 49, ..draft.clone()
    }, 110).is_err(), "matured settlement cannot move before contract maturity");
    assert!(ledger.preview_term_settlement_correction(TermSettlementCorrectionDraft {
        opened_ms: 62, ..draft.clone()
    }, 110).is_err(), "opening cannot move after settlement");
    let preview = ledger.preview_term_settlement_correction(draft.clone(), 110).unwrap();
    let confirmed = ledger.confirm_term_settlement_correction(&preview.token, 111).unwrap();
    assert!(!confirmed.already_confirmed);
    assert_eq!(confirmed.view.terms.principal.to_string(), "120");
    assert_eq!(confirmed.view.settlement.as_ref().unwrap().settled_ms, 61);
    assert_eq!(confirmed.snapshot.view.cash.to_string(), "1002");
    assert_eq!(ledger.read(&account.id, 112).unwrap().cash_events.len(), 6);
    assert!(ledger.confirm_term_settlement_correction(&preview.token, 112).unwrap().already_confirmed);
    assert!(ledger.preview_term_settlement_correction(draft, 113).is_err(),
        "old correction version cannot fork the settled cash chain");
    let current = ledger.reporting_summary(&nanfeng_storage::financial_summary::Query {
        known_ms: 112, ..query.clone()
    }).unwrap();
    assert_eq!(current.cursor.term_settled_cash_corrections, 1);
    assert_ne!(current.fingerprint, old.fingerprint);
    assert_eq!(ledger.summary_history().unwrap()[0].report.fingerprint, frozen.report.fingerprint);
    let backups = root.path().join("backups");
    let backup = ledger.backup_finance(&backups).unwrap();
    assert_eq!(backup.manifest.schema_version, 63);
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = ledger.restore_finance(&backups, &backup.id, &code, keys.clone(), 112).unwrap();
    assert_eq!(recovered.snapshots[0].view.cash.to_string(), "1002");
    drop(ledger);
    let grant = cache.save_verified(&profile, "reopen", &session(&profile)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert!(reopened.confirm_term_settlement_correction(&preview.token, 113).unwrap().already_confirmed);
    assert_eq!(reopened.term_deposits(&account.id, 70).unwrap()[0].receipt_cash.as_ref().unwrap().amount.to_string(), "122");
    assert_eq!(reopened.summary_history().unwrap()[0].report.fingerprint, frozen.report.fingerprint);
}

#[test]
fn settled_correction_revision_failure_rolls_back_all_four_cash_events() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account { label: "rollback settled deposit".into(),
        opening: "1000".parse().unwrap(), opening_ms: 1, evidence: "synthetic opening".into() }, 100).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;
    let funding = ledger.preview(Input::Cash { account: account.id.clone(), amount: "-100".parse().unwrap(),
        effective_ms: 20, order: 1, evidence: "synthetic funding".into() }, 102).unwrap();
    ledger.confirm(&funding.token, 103).unwrap();
    let terms = Terms { id: id(18), context: AccountContext { owner: profile.user_id.clone(),
        account: account.id.clone(), currency: account.currency.clone() }, principal: "100".parse().unwrap(),
        opened_ms: 20, maturity_ms: 50, funding_cash_root: funding.token, evidence: evidence(18) };
    ledger.open_term_deposit(&account.id, &terms).unwrap();
    let receipt = ledger.preview(Input::Cash { account: account.id.clone(), amount: "102".parse().unwrap(),
        effective_ms: 60, order: 1, evidence: "synthetic receipt".into() }, 104).unwrap();
    ledger.confirm(&receipt.token, 105).unwrap();
    ledger.settle_term_deposit(&account.id, &Settlement { id: id(19), deposit_id: terms.id.clone(),
        kind: SettlementKind::Matured, settled_ms: 60, interest: "3".parse().unwrap(),
        tax: "1".parse().unwrap(), penalty: "0".parse().unwrap(),
        receipt_cash_root: receipt.token, evidence: evidence(19) }).unwrap();
    drop(ledger);
    {
        let mut vault = nanfeng_storage::managed::ManagedVault::open(&parent.join(profile.key()), keys.clone()).unwrap();
        vault.database().write(|tx| tx.execute_batch(
            "CREATE TRIGGER synthetic_settled_failure BEFORE INSERT ON term_deposit_settled_cash_corrections BEGIN SELECT RAISE(ABORT,'synthetic settled failure'); END;"
        )).unwrap();
    }
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let draft = TermSettlementCorrectionDraft { account: account.id.clone(), deposit_id: terms.id.clone(),
        expected_funding_revision: terms.id.clone(), expected_settlement_revision: id(19),
        principal: "120".parse().unwrap(), opened_ms: 22, settled_ms: 61,
        funding_order: 1, receipt_order: 1, evidence: "synthetic original bank proof".into() };
    let preview = ledger.preview_term_settlement_correction(draft.clone(), 110).unwrap();
    assert!(ledger.confirm_term_settlement_correction(&preview.token, 111).is_err());
    assert_eq!(ledger.read(&account.id, 112).unwrap().cash_events.len(), 2);
    assert_eq!(ledger.read(&account.id, 112).unwrap().view.cash.to_string(), "1002");
    assert!(ledger.term_deposits(&account.id, 70).unwrap()[0].settled_cash_corrections.is_empty());
    drop(ledger);
    {
        let mut vault = nanfeng_storage::managed::ManagedVault::open(&parent.join(profile.key()), keys.clone()).unwrap();
        vault.database().write(|tx| tx.execute_batch("DROP TRIGGER synthetic_settled_failure;")).unwrap();
    }
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert!(ledger.confirm_term_settlement_correction(&preview.token, 113).is_err(),
        "rolled-back token cannot become a durable receipt");
    let retry = ledger.preview_term_settlement_correction(draft, 114).unwrap();
    ledger.confirm_term_settlement_correction(&retry.token, 115).unwrap();
    assert_eq!(ledger.read(&account.id, 116).unwrap().cash_events.len(), 6);
}

#[test]
fn confirmed_maturity_revision_keeps_original_and_rejects_stale_or_settled_writes() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account {
        label: "Synthetic deposit account".into(), opening: "1000".parse().unwrap(),
        opening_ms: 1, evidence: "synthetic opening".into(),
    }, 100).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;
    let funding = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "-100".parse().unwrap(),
        effective_ms: 20, order: 1, evidence: "synthetic funding".into(),
    }, 102).unwrap();
    ledger.confirm(&funding.token, 103).unwrap();
    let terms = Terms {
        id: id(10), context: AccountContext { owner: profile.user_id.clone(),
            account: account.id.clone(), currency: account.currency.clone() },
        principal: "100".parse().unwrap(), opened_ms: 20, maturity_ms: 30,
        funding_cash_root: funding.token, evidence: evidence(1),
    };
    ledger.open_term_deposit(&account.id, &terms).unwrap();
    assert_eq!(ledger.term_deposits(&account.id, 31).unwrap()[0].projection.status,
        DepositStatus::MaturedAwaitingReceipt);
    let summary_query = nanfeng_storage::financial_summary::Query {
        currency: account.currency.clone(), at_ms: 31, known_ms: 103,
        market_offset: 0, market_max_age: 0, fx_max_age: 0,
        valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,
        fund_scope: None,
    };
    let original_summary = ledger.reporting_summary(&summary_query).unwrap();
    assert_eq!(original_summary.cursor.term_maturity_revisions, 0);
    let frozen = ledger.freeze_summary(&summary_query, &original_summary.fingerprint, 104).unwrap();
    let first = ledger.revise_term_deposit_maturity(&account.id, terms.id.clone(),
        terms.id.clone(), 50, "synthetic corrected contract".into(), 110).unwrap();
    assert_eq!(first.terms.maturity_ms, 50);
    assert_eq!(ledger.term_deposits(&account.id, 31).unwrap()[0].projection.status,
        DepositStatus::Active, "revised maturity changes the requested business cutoff");
    assert_eq!(first.maturity_revisions.len(), 1);
    assert_eq!(first.maturity_revisions[0].previous_maturity_ms, 30);
    assert_eq!(first.maturity_revisions[0].maturity_ms, 50);
    assert!(ledger.revise_term_deposit_maturity(&account.id, terms.id.clone(),
        terms.id.clone(), 60, "stale revision".into(), 111).is_err());
    let second = ledger.revise_term_deposit_maturity(&account.id, terms.id.clone(),
        first.maturity_revisions[0].id.clone(), 60, "second correction".into(), 112).unwrap();
    assert_eq!(second.maturity_revisions.len(), 2);
    assert_eq!(second.terms.maturity_ms, 60);
    let corrected_summary = ledger.reporting_summary(&nanfeng_storage::financial_summary::Query {
        known_ms: 112, ..summary_query.clone()
    }).unwrap();
    assert_eq!(corrected_summary.cursor.term_maturity_revisions, 2);
    assert_ne!(corrected_summary.fingerprint, original_summary.fingerprint,
        "a new correction must invalidate the old source fingerprint");
    let receipt = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "102".parse().unwrap(),
        effective_ms: 61, order: 1, evidence: "synthetic maturity receipt".into(),
    }, 113).unwrap();
    ledger.confirm(&receipt.token, 114).unwrap();
    let settlement = Settlement {
        id: id(11), deposit_id: terms.id.clone(), kind: SettlementKind::Matured,
        settled_ms: 61, interest: "3".parse().unwrap(), tax: "1".parse().unwrap(),
        penalty: "0".parse().unwrap(), receipt_cash_root: receipt.token, evidence: evidence(2),
    };
    assert_eq!(ledger.settle_term_deposit(&account.id, &settlement).unwrap().projection.status,
        DepositStatus::ClosedMatured);
    assert!(ledger.revise_term_deposit_maturity(&account.id, terms.id.clone(),
        second.maturity_revisions[1].id.clone(), 70, "post-settlement change".into(), 115).is_err(),
        "settled deposits must retain the exact date used for settlement");
    drop(ledger);
    let grant = cache.save_verified(&profile, "reopen", &session(&profile)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let row = reopened.term_deposits(&account.id, 31).unwrap().remove(0);
    assert_eq!(row.terms.maturity_ms, 60);
    assert_eq!(row.maturity_revisions.len(), 2);
    assert_eq!(row.projection.status, DepositStatus::Active);
    assert_eq!(reopened.term_deposits(&account.id, 65).unwrap()[0].projection.status,
        DepositStatus::ClosedMatured);
    let historical = reopened.summary_history().unwrap();
    assert_eq!(historical[0].id, frozen.id);
    assert_eq!(historical[0].report.cursor.term_maturity_revisions, 0);
    assert_eq!(historical[0].report.fingerprint, original_summary.fingerprint);
}

#[test]
fn term_deposit_requires_confirmed_cash_and_survives_reopen() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache
        .save_verified(&profile, "fixture", &session(&profile))
        .unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger
        .preview(
            Input::Account {
                label: "Synthetic deposit account".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 1,
                evidence: "synthetic opening".into(),
            },
            100,
        )
        .unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;
    let funding = ledger
        .preview(
            Input::Cash {
                account: account.id.clone(),
                amount: "-100".parse().unwrap(),
                effective_ms: 20,
                order: 1,
                evidence: "synthetic funding".into(),
            },
            102,
        )
        .unwrap();
    ledger.confirm(&funding.token, 103).unwrap();
    let context = AccountContext {
        owner: profile.user_id.clone(),
        account: account.id.clone(),
        currency: account.currency.clone(),
    };
    let terms = Terms {
        id: id(10),
        context,
        principal: "100".parse().unwrap(),
        opened_ms: 20,
        maturity_ms: 30,
        funding_cash_root: funding.token.clone(),
        evidence: evidence(1),
    };
    assert_eq!(
        ledger
            .open_term_deposit(&account.id, &terms)
            .unwrap()
            .projection
            .status,
        DepositStatus::Active
    );
    assert!(
        ledger.open_term_deposit(&account.id, &terms).is_err(),
        "one cash root cannot fund twice"
    );
    assert_eq!(
        ledger.term_deposits(&account.id, 31).unwrap()[0]
            .projection
            .status,
        DepositStatus::MaturedAwaitingReceipt
    );
    let awaiting = ledger.term_deposits(&account.id, 31).unwrap();
    assert_eq!(awaiting[0].funding_cash.amount.to_string(), "-100");
    assert_eq!(awaiting[0].funding_cash.id, funding.token);
    assert!(awaiting[0].receipt_cash.is_none());
    let summary = ledger
        .reporting_summary(&nanfeng_storage::financial_summary::Query {
            currency: account.currency.clone(),
            at_ms: 31,
            known_ms: 103,
            market_offset: 0,
            market_max_age: 0,
            fx_max_age: 0,
            valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,
            fund_scope: None,
        })
        .unwrap();
    assert_eq!(summary.total.map(|value| value.to_string()).as_deref(), Some("1000"),
        "moving cash into an active deposit must not shrink same-currency assets");
    assert_eq!(summary.rows[0].term_deposit_principal.map(|value| value.to_string()).as_deref(), Some("100"));
    let foreign = ledger.reporting_summary(&nanfeng_storage::financial_summary::Query {
        currency: "EUR".into(),
        ..summary.query.clone()
    }).unwrap();
    assert!(foreign.total.is_none(), "missing FX cannot produce a complete foreign-currency total");
    assert!(foreign.rows[0].converted_term_deposit_principal.as_ref().unwrap().amount.is_none());
    let frozen = ledger.freeze_summary(&summary.query, &summary.fingerprint, 103).unwrap();

    let receipt = ledger
        .preview(
            Input::Cash {
                account: account.id.clone(),
                amount: "102".parse().unwrap(),
                effective_ms: 31,
                order: 1,
                evidence: "synthetic maturity receipt".into(),
            },
            104,
        )
        .unwrap();
    ledger.confirm(&receipt.token, 105).unwrap();
    let mut settlement = Settlement {
        id: id(11),
        deposit_id: terms.id.clone(),
        kind: SettlementKind::Matured,
        settled_ms: 31,
        interest: "3".parse().unwrap(),
        tax: "1".parse().unwrap(),
        penalty: "0".parse().unwrap(),
        receipt_cash_root: receipt.token.clone(),
        evidence: evidence(2),
    };
    settlement.interest = "4".parse().unwrap();
    assert!(
        ledger
            .settle_term_deposit(&account.id, &settlement)
            .is_err(),
        "cash mismatch must not persist"
    );
    settlement.interest = "3".parse().unwrap();
    assert_eq!(
        ledger
            .settle_term_deposit(&account.id, &settlement)
            .unwrap()
            .projection
            .status,
        DepositStatus::ClosedMatured
    );
    drop(ledger);

    let grant = cache
        .save_verified(&profile, "fixture-reopen", &session(&profile))
        .unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let rows = reopened.term_deposits(&account.id, 40).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].projection.status, DepositStatus::ClosedMatured);
    assert_eq!(rows[0].projection.net_interest.unwrap().to_string(), "2");
    assert_eq!(rows[0].receipt_cash.as_ref().unwrap().amount.to_string(), "102");
    assert_eq!(rows[0].receipt_cash.as_ref().unwrap().id, receipt.token);
    let settled_summary = reopened
        .reporting_summary(&nanfeng_storage::financial_summary::Query {
            currency: account.currency.clone(),
            at_ms: 40,
            known_ms: 200,
            market_offset: 0,
            market_max_age: 0,
            fx_max_age: 0,
            valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeDateV2,
            fund_scope: None,
        })
        .unwrap();
    assert_eq!(settled_summary.total.map(|value| value.to_string()).as_deref(), Some("1002"),
        "settled principal must leave deposits and its receipt plus net interest must remain in cash; rows: {:?}", settled_summary.rows);
    assert!(settled_summary.rows[0].term_deposit_principal.is_none());
    let history = reopened.summary_history().unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, frozen.id);
    assert_eq!(history[0].report.total.map(|value| value.to_string()).as_deref(), Some("1000"),
        "later settlement must not rewrite an older frozen principal valuation");
    let revised = reopened.revise_term_deposit_allocation(
        &account.id, terms.id.clone(), settlement.id.clone(),
        "4".parse().unwrap(), "2".parse().unwrap(), "0".parse().unwrap(),
        "synthetic corrected interest/tax statement".into(), 210,
    ).unwrap();
    assert_eq!(revised.settlement.as_ref().unwrap().interest.to_string(), "4");
    assert_eq!(revised.settlement.as_ref().unwrap().tax.to_string(), "2");
    assert_eq!(revised.projection.net_interest.unwrap().to_string(), "2");
    assert_eq!(revised.receipt_cash.as_ref().unwrap().amount.to_string(), "102");
    assert_eq!(revised.settlement_revisions.len(), 1);
    assert_eq!(revised.settlement_revisions[0].previous_interest.to_string(), "3");
    assert_eq!(revised.settlement_revisions[0].previous_tax.to_string(), "1");
    let revised_summary = reopened.reporting_summary(&nanfeng_storage::financial_summary::Query {
        known_ms: 211, ..settled_summary.query.clone()
    }).unwrap();
    assert_eq!(revised_summary.total.unwrap().to_string(), "1002");
    assert_eq!(revised_summary.cursor.term_settlement_revisions, 1);
    assert_ne!(revised_summary.fingerprint, settled_summary.fingerprint);
    assert!(reopened.revise_term_deposit_allocation(
        &account.id, terms.id.clone(), settlement.id.clone(),
        "5".parse().unwrap(), "3".parse().unwrap(), "0".parse().unwrap(),
        "stale correction".into(), 211,
    ).is_err());
    assert!(reopened.revise_term_deposit_allocation(
        &account.id, terms.id.clone(), revised.settlement_revisions[0].id.clone(),
        "4".parse().unwrap(), "1".parse().unwrap(), "0".parse().unwrap(),
        "cash-mismatched correction".into(), 212,
    ).is_err());
    drop(reopened);
    let grant = cache.save_verified(&profile, "fixture-second-reopen", &session(&profile)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let persisted = reopened.term_deposits(&account.id, 40).unwrap();
    assert_eq!(persisted[0].settlement_revisions.len(), 1);
    assert_eq!(persisted[0].settlement.as_ref().unwrap().interest.to_string(), "4");
    assert_eq!(persisted[0].projection.net_interest.unwrap().to_string(), "2");
    assert_eq!(reopened.summary_history().unwrap()[0].report.fingerprint, frozen.report.fingerprint,
        "correction must not rewrite a frozen report");
}

#[test]
fn scoped_returns_recognize_confirmed_deposit_cash_as_internal() {
    use nanfeng_storage::{financial_summary as s, fund_portfolio, portfolio_returns::scoped as r};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&profile, "fixture", &session(&profile)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account {
        label: "deposit return account".into(), opening: "1000".parse().unwrap(),
        opening_ms: 1, evidence: "synthetic opening".into(),
    }, 100).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;
    let draft = ledger.prepare_fund_portfolio_scope(fund_portfolio::Draft {
        label: "deposit cash scope".into(), cash_accounts: vec![account.id.clone()],
        groups: vec![], reason: "same owned cash and deposit".into(),
    }, 102).unwrap();
    let scope = ledger.finish_fund_portfolio_scope(&draft, true, 103).unwrap().unwrap();
    let funding = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "-100".parse().unwrap(),
        effective_ms: 20, order: 1, evidence: "synthetic funding".into(),
    }, 104).unwrap();
    ledger.confirm(&funding.token, 105).unwrap();
    let terms = Terms {
        id: id(110), context: AccountContext {
            owner: profile.user_id.clone(), account: account.id.clone(), currency: account.currency.clone(),
        }, principal: "100".parse().unwrap(), opened_ms: 20, maturity_ms: 30,
        funding_cash_root: funding.token.clone(), evidence: evidence(110),
    };
    ledger.open_term_deposit(&account.id, &terms).unwrap();
    let query = |at_ms| r::Query { from_ms: 10, summary: s::Query {
        currency: account.currency.clone(), at_ms, known_ms: 200, market_offset: 0,
        market_max_age: 0, fx_max_age: 0, valuation_policy: s::ValuationPolicy::FundAssetsV3,
        fund_scope: Some(s::FundScopeQuery { id: scope.id.clone(), nav_max_age_ms: 0 }),
    }};
    let active = ledger.portfolio_return_sources(&query(25)).unwrap();
    assert_eq!(active.flows.len(), 1);
    assert_eq!(active.flows[0].fixed_external, Some(false));
    assert_eq!(active.flows[0].proof.as_deref(), Some("term-deposit:0000000000000000000000000000006e:funding"));
    assert_eq!(active.closing.total.map(|v| v.to_string()).as_deref(), Some("1000"), "{:?}", active.closing);
    let receipt = ledger.preview(Input::Cash {
        account: account.id.clone(), amount: "102".parse().unwrap(),
        effective_ms: 31, order: 1, evidence: "synthetic maturity receipt".into(),
    }, 106).unwrap();
    ledger.confirm(&receipt.token, 107).unwrap();
    ledger.settle_term_deposit(&account.id, &Settlement {
        id: id(111), deposit_id: terms.id.clone(), kind: SettlementKind::Matured,
        settled_ms: 31, interest: "3".parse().unwrap(), tax: "1".parse().unwrap(),
        penalty: "0".parse().unwrap(), receipt_cash_root: receipt.token.clone(),
        evidence: evidence(111),
    }).unwrap();
    let settled = ledger.portfolio_return_sources(&query(40)).unwrap();
    assert_eq!(settled.flows.len(), 2);
    assert!(settled.flows.iter().all(|flow| flow.fixed_external == Some(false)));
    assert_eq!(settled.closing.total.unwrap().to_string(), "1002");
    let preview = ledger.prepare_portfolio_return(r::Draft {
        query: query(40), choices: settled.flows.iter().map(|flow| r::Choice {
            id: flow.id.clone(), kind: r::Kind::Settlement,
            reason: "confirmed deposit cash root and owned scope".into(),
        }).collect(), points: vec![], reviewed: true, approximate_requested: false,
        reason: "opening, principal transfer and settled interest reviewed".into(),
    }, 201).unwrap();
    assert_eq!(preview.report.result.external_total.unwrap().to_string(), "0");
    assert_eq!(preview.report.result.money_pnl.unwrap().to_string(), "2");
    let frozen = ledger.finish_portfolio_return(&preview, true, 202).unwrap().unwrap();
    let interest = ledger.portfolio_return_settled_term_interest(&frozen.id).unwrap();
    assert_eq!(interest.status, nanfeng_core::contribution_attribution::TermInterestStatus::ProvenSettlements);
    assert_eq!(interest.total.unwrap().to_string(), "2", "3 interest - 1 tax - 0 penalty");
    assert_eq!(interest.items.len(), 1);
    assert_eq!(interest.items[0].deposit_id, terms.id);
    drop(ledger);
    let grant = cache.save_verified(&profile, "reopen", &session(&profile)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let again = reopened.portfolio_return_sources(&query(40)).unwrap();
    assert_eq!(again.fingerprint, settled.fingerprint);
    let history = reopened.portfolio_return_history().unwrap();
    assert_eq!(history[0].id, frozen.id);
    assert_eq!(history[0].report.result.money_pnl.unwrap().to_string(), "2");
    assert_eq!(reopened.portfolio_return_settled_term_interest(&frozen.id).unwrap(), interest);
    let corrected_allocation = reopened.revise_term_deposit_allocation(
        &account.id, terms.id.clone(), id(111), "4".parse().unwrap(),
        "2".parse().unwrap(), "0".parse().unwrap(), "corrected tax statement".into(), 205,
    ).unwrap();
    assert_eq!(corrected_allocation.settlement_revisions.len(), 1);
    let mut corrected_query = query(40);
    corrected_query.summary.known_ms = 206;
    let corrected_sources = reopened.portfolio_return_sources(&corrected_query).unwrap();
    assert_eq!(corrected_sources.closing.total.unwrap().to_string(), "1002");
    assert_ne!(corrected_sources.fingerprint, settled.fingerprint,
        "a new allocation version must invalidate an earlier return-source fingerprint");
    assert!(corrected_sources.flows.iter().all(|flow| flow.fixed_external == Some(false)));
    assert_eq!(reopened.portfolio_return_history().unwrap()[0].report.result.money_pnl.unwrap().to_string(), "2");
    assert_eq!(reopened.portfolio_return_settled_term_interest(&frozen.id).unwrap(), interest,
        "later allocation revision must not rewrite the frozen interest subset");
    assert_eq!(interest.items[0].native_interest.to_string(), "3");
    assert_eq!(interest.items[0].native_tax.to_string(), "1");
    let correction = reopened.preview(Input::ReverseCash {
        account: account.id.clone(), target: funding.token.clone(),
        evidence: "synthetic funding cash correction; deposit link needs review".into(),
    }, 210).unwrap();
    reopened.confirm(&correction.token, 211).unwrap();
    let before_correction = reopened.portfolio_return_sources(&query(40)).unwrap();
    assert_eq!(before_correction.closing.total.map(|value| value.to_string()).as_deref(), Some("1002"),
        "a later reversal must not rewrite the earlier known deposit value");
    let mut after_query = query(40);
    after_query.summary.known_ms = 300;
    let after_correction = reopened.portfolio_return_sources(&after_query).unwrap();
    assert!(after_correction.closing.total.is_none(),
        "a deposit with a reversed funding root cannot retain a complete value");
    assert!(after_correction.issues.iter().any(|issue| issue == "term_deposit_cash_or_history_invalid"),
        "the user needs the exact reason the return source is incomplete");
    let incomplete = reopened.prepare_portfolio_return(r::Draft {
        query: after_query,
        choices: after_correction.flows.iter().map(|flow| r::Choice {
            id: flow.id.clone(), kind: r::Kind::Unknown,
            reason: "reversed deposit funding leaves this boundary unverified".into(),
        }).collect(),
        points: vec![], reviewed: true, approximate_requested: false,
        reason: "retain the invalid deposit source gap without manufacturing a return".into(),
    }, 301).unwrap();
    assert!(incomplete.report.result.money_pnl.is_none());
    let incomplete = reopened.finish_portfolio_return(&incomplete, true, 302).unwrap().unwrap();
    assert!(incomplete.report.result.money_pnl.is_none());
    assert_eq!(reopened.portfolio_return_settled_term_interest(&incomplete.id).unwrap().status,
        nanfeng_core::contribution_attribution::TermInterestStatus::Unknown,
        "reversed funding root must not yield a proven settled interest subset");
    assert_eq!(reopened.portfolio_return_settled_term_interest(&frozen.id).unwrap(), interest,
        "later reversal cannot rewrite an earlier known frozen source");
    assert!(reopened.portfolio_return_history().unwrap().iter().any(|value| value.id == frozen.id &&
        value.report.result.money_pnl.map(|amount| amount.to_string()).as_deref() == Some("2")),
        "the immutable pre-correction return must remain readable with its original amount");
}
