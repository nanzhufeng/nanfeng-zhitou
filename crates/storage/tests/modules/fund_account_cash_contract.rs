use super::*;
use nanfeng_core::{fund_platforms::FundPlatform,research::{SourceReference,bytes_hash},cash_reconciliation::Reconciliation};
use nanfeng_storage::{ledger_workflow::{Ledger,Input},fund_account_originals::Original,fund_account_cash::Draft};

struct CashFixture {
    root: tempfile::TempDir,
    keys: Arc<TestKeys>,
    grant: nanfeng_storage::identity_workspace::LocalGrant,
    parent: std::path::PathBuf,
    owner_key: String,
    ledger: Ledger<TestKeys>,
    draft: Draft,
}

fn cash_fixture() -> CashFixture {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "synthetic", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let p = ledger.configure_fund_account(FundPlatform::Southern, None, "source account".into(), true, "synthetic".into(), true, 100).unwrap();
    let opening = ledger.preview_mapped(Input::Account {
        label: "independent cash ledger".into(), opening: "1000.25".parse().unwrap(),
        opening_ms: 1, evidence: "synthetic opening".into(),
    }, 110, Some("CNY".into()), None).unwrap();
    let account = ledger.confirm(&opening.token, 111).unwrap().result.account.id;
    let document = b"Synthetic multi-cutoff statement: settled cash CNY 999.75. Not available credit or fund value.".to_vec();
    let original = Original {
        id: "00000000000000000000000000000097".into(), scope: ledger.fund_account_original_scope(&p.id).unwrap(),
        canonical_source: SourceReference::Archive("cash.txt".into()), published_ms: 150, collected_ms: 160,
        document_sha256: bytes_hash(&document), document, archive_extraction: None,
    };
    ledger.archive_fund_account_original(&p.id, &original, true, 170).unwrap();
    let draft = Draft {
        profile_id: p.id, original_id: original.id, original_sha256: original.document_sha256,
        account_reference: p.account_reference, cash_account: account, currency: "CNY".into(),
        amount: "999.75".parse().unwrap(), cutoff_ms: 150, basis: "settled_cash".into(),
        locator: "synthetic cutoff row".into(), mapping_reason: "person reviewed exact source to cash mapping".into(),
    };
    CashFixture { root, keys, grant, parent, owner_key: owner.key(), ledger, draft }
}

#[test]
fn cash_history_freezes_same_millisecond_trade_prefix_and_rejects_stale_review() {
    use nanfeng_core::{securities::InstrumentKind, trade_executions::TradeSide};
    let mut f = cash_fixture();
    let account = f.draft.cash_account.clone();
    let security = f.ledger.define_security("SYNTH", "XSYN", "CNY", "Synthetic", "fixture", InstrumentKind::Stock, "UTC", 1, 180).unwrap();
    let preview = f.ledger.prepare_fund_account_cash(f.draft.clone(), 200).unwrap();
    let receipt = f.ledger.confirm_fund_account_cash(&preview, true, 200).unwrap();
    for (now, price, fee, expected) in [(200, "10", "0.25", "990"), (201, "1", "0", "989")] {
        let stale = f.ledger.prepare_fund_account_cash(f.draft.clone(), now).unwrap();
        let before = f.ledger.confirm_fund_account_cash(&stale, true, now).unwrap();
        if now == 201 { assert!(stale.trade_known_rowid > 0, "exercise a nonempty frozen trade prefix"); }
        let mut pending_draft = f.draft.clone();
        pending_draft.locator = format!("unconfirmed row at {now}");
        let unconfirmed = f.ledger.prepare_fund_account_cash(pending_draft, now).unwrap();
        let trade = f.ledger.preview_mapped(Input::Trade {
            account: account.clone(), side: TradeSide::Buy, quantity: "1".parse().unwrap(), price: price.parse().unwrap(),
            fee: fee.parse().unwrap(), tax: "0".parse().unwrap(), trade_ms: 120, settlement_ms: 140,
            evidence: format!("synthetic later trade committed in knowledge millisecond {now}"),
        }, now, None, Some(security.listing.clone())).unwrap();
        f.ledger.confirm(&trade.token, now).unwrap();
        // A new unconfirmed preview is stale even when recorded_ms is equal.
        assert!(f.ledger.confirm_fund_account_cash(&unconfirmed, true, now).is_err());
        let lookup = f.ledger.fund_account_cash_by_id(&account, &before.id, now + 1).unwrap();
        assert!(lookup.complete);
        let item = lookup.item.unwrap();
        assert_eq!(serde_json::to_vec(&item.receipt).unwrap(), serde_json::to_vec(&before).unwrap());
        assert_eq!(item.frozen, stale);
        assert_eq!(item.current, Reconciliation::Difference {
            derived: expected.parse().unwrap(), stated: "999.75".parse().unwrap(),
            difference: if now == 200 { "-9.75" } else { "-10.75" }.parse().unwrap(),
        });
    }
    drop(f.ledger);
    let mut ledger = Ledger::open_identity(&f.parent, f.keys, &f.grant).unwrap();
    let old = ledger.fund_account_cash_by_id(&account, &receipt.id, 210).unwrap().item.unwrap();
    assert_eq!(old.frozen, preview);
    assert_eq!(serde_json::to_vec(&old.receipt).unwrap(), serde_json::to_vec(&receipt).unwrap());
    assert_eq!(ledger.read(&account, 210).unwrap().trades.len(), 2);
}

#[test]
fn cash_history_late_early_effective_rows_cross_pages_without_losing_old_receipts() {
    let mut f = cash_fixture();
    let account = f.draft.cash_account.clone();
    let mut originals = std::collections::BTreeMap::new();
    for n in 0..34 {
        let mut draft = f.draft.clone(); draft.cutoff_ms = 200 + n;
        draft.locator = format!("synthetic cutoff row {}", draft.cutoff_ms);
        let preview = f.ledger.prepare_fund_account_cash(draft, 300 + n).unwrap();
        let receipt = f.ledger.confirm_fund_account_cash(&preview, true, 300 + n).unwrap();
        originals.insert(receipt.id.clone(), (receipt, preview));
    }
    let first = f.ledger.fund_account_cash_page(&account, None, 350).unwrap();
    assert_eq!(first.rows.len(), 30);
    let cursor = first.next_before.unwrap();
    assert_eq!(f.ledger.fund_account_cash_page(&account, Some(&cursor), 350).unwrap().rows.len(), 4);
    let mut late = f.draft.clone(); late.cutoff_ms = 201; late.locator = "late recorded earlier cutoff row".into();
    let preview = f.ledger.prepare_fund_account_cash(late, 400).unwrap();
    let receipt = f.ledger.confirm_fund_account_cash(&preview, true, 400).unwrap();
    let late_id = receipt.id.clone(); originals.insert(receipt.id.clone(), (receipt, preview));
    let cash = f.ledger.preview(Input::Cash {
        account: account.clone(), amount: "2".parse().unwrap(), effective_ms: 205, order: 1,
        evidence: "person entered later-known earlier-effective independent cash fact".into(),
    }, 401).unwrap();
    f.ledger.confirm(&cash.token, 401).unwrap();
    let older = f.ledger.fund_account_cash_page(&account, Some(&cursor), 402).unwrap();
    assert_eq!(older.rows.len(), 5); assert!(older.next_before.is_none());
    assert!(older.rows.iter().any(|r| r.receipt.id == late_id));
    let newer = f.ledger.fund_account_cash_page(&account, None, 402).unwrap();
    assert_eq!(newer.next_before.as_deref(), Some(cursor.as_str()));
    let mut seen = std::collections::BTreeSet::new();
    for item in newer.rows.into_iter().chain(older.rows) {
        assert!(seen.insert(item.receipt.id.clone()), "cursor must not repeat a receipt");
        let (receipt, frozen) = &originals[&item.receipt.id];
        assert_eq!(serde_json::to_vec(&item.receipt).unwrap(), serde_json::to_vec(receipt).unwrap());
        assert_eq!(&item.frozen, frozen);
        let affected = receipt.effective_ms >= 205;
        assert_eq!(item.current, Reconciliation::Difference {
            derived: if affected { "1002.25" } else { "1000.25" }.parse().unwrap(), stated: "999.75".parse().unwrap(),
            difference: if affected { "2.5" } else { "0.5" }.parse().unwrap(),
        });
    }
    assert_eq!(seen, originals.keys().cloned().collect());
    assert_eq!(seen.len(), 35);
}

#[test]
fn cash_package_corruption_is_rejected_without_restored_workspace_or_source_changes() {
    let mut f = cash_fixture();
    let account = f.draft.cash_account.clone();
    let preview = f.ledger.prepare_fund_account_cash(f.draft.clone(), 180).unwrap();
    let receipt = f.ledger.confirm_fund_account_cash(&preview, true, 181).unwrap();
    let before = serde_json::to_vec(&f.ledger.read(&account, 200).unwrap().cash_events).unwrap();
    let backup = f.ledger.backup_finance(&f.root.path().join("backup")).unwrap();
    let material = f.ledger.reveal_recovery(&backup.id).unwrap();
    let raw = std::fs::read(&backup.package_path).unwrap();
    for damage in ["ciphertext", "truncated"] {
        let parent = f.root.path().join(damage); std::fs::create_dir(&parent).unwrap();
        let sentinel = parent.join("keep.txt"); std::fs::write(&sentinel, b"preserve existing destination").unwrap();
        let mut broken = raw.clone();
        if damage == "ciphertext" { let last = broken.len() - 1; broken[last] ^= 1; } else { broken.truncate(broken.len() / 2); }
        assert!(nanfeng_storage::financial_recovery::prepare(&parent, &f.grant, &broken, &material, 300).is_err(), "{damage}");
        assert_eq!(std::fs::read(&sentinel).unwrap(), b"preserve existing destination");
        assert_eq!(std::fs::read_dir(&parent).unwrap().count(), 1, "failed restore must clean staging, {damage}");
        assert_eq!(std::fs::read(&backup.package_path).unwrap(), raw);
    }
    let reread = f.ledger.fund_account_cash_by_id(&account, &receipt.id, 310).unwrap().item.unwrap();
    assert_eq!(serde_json::to_vec(&reread.receipt).unwrap(), serde_json::to_vec(&receipt).unwrap());
    assert_eq!(serde_json::to_vec(&f.ledger.read(&account, 310).unwrap().cash_events).unwrap(), before);
}

#[test]
fn cash_persisted_comparison_forgery_with_rehashed_id_is_rejected() { persisted_cash_forgery("comparison"); }

#[test]
fn cash_persisted_fingerprint_forgery_with_rehashed_id_is_rejected() { persisted_cash_forgery("fingerprint"); }

fn persisted_cash_forgery(field: &str) {
    let mut f = cash_fixture();
    let account = f.draft.cash_account.clone();
    let preview = f.ledger.prepare_fund_account_cash(f.draft.clone(), 180).unwrap();
    let receipt = f.ledger.confirm_fund_account_cash(&preview, true, 181).unwrap();
    let cash_before = serde_json::to_vec(&f.ledger.read(&account, 200).unwrap().cash_events).unwrap();
    drop(f.ledger);
    let mut forged = preview;
    if field == "comparison" { forged.comparison = Reconciliation::Matched { derived: "999.75".parse().unwrap() }; }
    else { forged.ledger_fingerprint = "0".repeat(64); }
    forged.id = bytes_hash(&serde_json::to_vec(&(&forged.draft, &forged.owner, forged.reviewed_ms, forged.cash_known_seq, forged.trade_known_rowid, &forged.ledger_fingerprint, &forged.algorithm, &forged.comparison)).unwrap())[..32].into();
    let mut bad = receipt.clone(); bad.id = forged.id.clone(); bad.evidence.natural_key = forged.id.clone();
    bad.evidence.raw = serde_json::to_vec(&forged).unwrap();
    let payload = serde_json::to_vec(&bad).unwrap();
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&f.parent.join(&f.owner_key), f.keys.clone()).unwrap();
    vault.database().write(|tx| {
        tx.execute_batch("DROP TRIGGER declared_cash_balances_no_update")?;
        tx.execute("UPDATE declared_cash_balances SET id=?1,payload=?2,payload_sha256=?3 WHERE id=?4", rusqlite::params![bad.id, payload, bytes_hash(&payload), receipt.id])?;
        tx.execute_batch("CREATE TRIGGER declared_cash_balances_no_update BEFORE UPDATE ON declared_cash_balances BEGIN SELECT RAISE(ABORT,'immutable declared balance'); END;")?;
        Ok(())
    }).unwrap(); drop(vault);
    for _ in 0..2 {
        let mut damaged = Ledger::open_identity(&f.parent, f.keys.clone(), &f.grant).unwrap();
        assert!(damaged.fund_account_cash_page(&account, None, 310).is_err(), "historical read must reject {field}");
        assert!(damaged.fund_account_cash_by_id(&account, &bad.id, 310).is_err(), "exact read must reject {field}");
        assert!(damaged.backup_finance(&f.root.path().join("corrupt-backup")).is_err(), "backup must reject {field}");
        assert_eq!(serde_json::to_vec(&damaged.read(&account, 310).unwrap().cash_events).unwrap(), cash_before);
    }
}

#[test]
fn account_original_cash_reaches_explicit_review_without_posting() {
    let root=tempfile::tempdir().unwrap();
    let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();
    let owner=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&owner,"fixture",&session(&owner)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let p=ledger.configure_fund_account(FundPlatform::Southern,None,"source account".into(),true,"synthetic".into(),true,100).unwrap();
    let opening=ledger.preview_mapped(Input::Account{label:"independent cash ledger".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic opening".into()},110,Some("CNY".into()),None).unwrap();
    let account=ledger.confirm(&opening.token,111).unwrap().result.account.id;
    let document=b"Synthetic account statement. Settled cash CNY 999.75 at UTC millisecond 150. Not a fund value.".to_vec();
    let original=Original{id:"00000000000000000000000000000097".into(),scope:ledger.fund_account_original_scope(&p.id).unwrap(),canonical_source:SourceReference::Archive("cash.txt".into()),published_ms:150,collected_ms:160,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    ledger.archive_fund_account_original(&p.id,&original,true,170).unwrap();
    let before=serde_json::to_vec(&ledger.read(&account,180).unwrap().cash_events).unwrap();
    let draft=Draft{profile_id:p.id,original_id:original.id,original_sha256:original.document_sha256,account_reference:p.account_reference,cash_account:account.clone(),currency:"CNY".into(),amount:"999.75".parse().unwrap(),cutoff_ms:150,basis:"settled_cash".into(),locator:"page 1 cash column".into(),mapping_reason:"person reviewed exact source account to cash account mapping".into()};
    let preview=ledger.prepare_fund_account_cash(draft.clone(),180).expect("account original settled cash must reach explicit review");
    assert_eq!(preview.comparison,Reconciliation::Difference{derived:"1000.25".parse().unwrap(),stated:"999.75".parse().unwrap(),difference:"0.5".parse().unwrap()});
    assert_eq!(serde_json::to_vec(&ledger.read(&account,180).unwrap().cash_events).unwrap(),before);
    for field in ["comparison","fingerprint"] {
        let mut forged=preview.clone();
        if field=="comparison"{forged.comparison=Reconciliation::Matched{derived:"999.75".parse().unwrap()}}else{forged.ledger_fingerprint="0".repeat(64)}
        forged.id=bytes_hash(&serde_json::to_vec(&(&forged.draft,&forged.owner,forged.reviewed_ms,forged.cash_known_seq,forged.trade_known_rowid,&forged.ledger_fingerprint,&forged.algorithm,&forged.comparison)).unwrap())[..32].into();
        assert!(ledger.confirm_fund_account_cash(&forged,true,181).is_err(),"forged {field}");
    }
    assert!(ledger.confirm_fund_account_cash(&preview,false,181).is_err());
    for field in ["currency","basis","sha","account","future","locator"] {
        let mut bad=draft.clone();
        match field {"currency"=>bad.currency="USD".into(),"basis"=>bad.basis="available_cash".into(),"sha"=>bad.original_sha256="0".repeat(64),"account"=>bad.account_reference="0".repeat(32),"future"=>bad.cutoff_ms=181,_=>bad.locator.clear()};
        assert!(ledger.prepare_fund_account_cash(bad,180).is_err(),"{field}");
    }
    let receipt=ledger.confirm_fund_account_cash(&preview,true,181).unwrap();
    let receipt_bytes=serde_json::to_vec(&receipt).unwrap();
    assert_eq!(serde_json::to_vec(&ledger.confirm_fund_account_cash(&preview,true,182).unwrap()).unwrap(),receipt_bytes);
    assert_eq!(serde_json::to_vec(&ledger.read(&account,182).unwrap().cash_events).unwrap(),before);
    let stale=ledger.prepare_fund_account_cash(draft.clone(),190).unwrap();
    // Independent reviewed correction uses the existing unique cash event owner.
    let adjustment=ledger.preview(Input::Cash{account:account.clone(),amount:"-0.5".parse().unwrap(),effective_ms:145,order:1,evidence:"person independently reviewed missing cash fact, source page 1".into()},200).unwrap();
    ledger.confirm(&adjustment.token,201).unwrap();
    assert!(ledger.confirm_fund_account_cash(&stale,true,202).is_err());
    let history=ledger.fund_account_cash_page(&account,None,202).unwrap().rows;
    assert_eq!(history.len(),1);
    assert_eq!(history[0].frozen.comparison,preview.comparison);
    assert_eq!(history[0].current,Reconciliation::Matched{derived:"999.75".parse().unwrap()});
    assert_ne!(history[0].current_ledger_fingerprint,history[0].frozen.ledger_fingerprint);
    assert_eq!(serde_json::to_vec(&history[0].receipt).unwrap(),receipt_bytes);
    let corrected=serde_json::to_vec(&ledger.read(&account,202).unwrap().cash_events).unwrap();
    drop(ledger);
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    assert_eq!(serde_json::to_vec(&ledger.fund_account_cash_page(&account,None,220).unwrap().rows[0].receipt).unwrap(),receipt_bytes);
    let backup=ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code=ledger.reveal_recovery(&backup.id).unwrap();
    let recovered=root.path().join("recovered");
    let (pending,review)=nanfeng_storage::financial_recovery::prepare(&recovered,&grant,&std::fs::read(backup.package_path).unwrap(),&code,300).unwrap();
    let (mut copy,workspace)=pending.confirm(&review.token,&grant,keys.clone(),301).unwrap();
    let restored=copy.fund_account_cash_page(&account,None,302).unwrap().rows;
    assert_eq!(serde_json::to_vec(&restored[0].receipt).unwrap(),receipt_bytes);
    assert_eq!(restored[0].current,history[0].current);
    assert_eq!(serde_json::to_vec(&copy.read(&account,302).unwrap().cash_events).unwrap(),corrected);
    assert!(copy.prepare_fund_account_cash(draft.clone(),302).is_err());
    drop(copy);
    let mut copy=nanfeng_storage::financial_recovery::open(&recovered,&workspace.id,&grant,keys.clone(),310).unwrap();
    assert_eq!(serde_json::to_vec(&copy.fund_account_cash_page(&account,None,310).unwrap().rows[0].receipt).unwrap(),receipt_bytes);
    let mut conflict=draft.clone();conflict.amount="998.75".parse().unwrap();
    let other=ledger.prepare_fund_account_cash(conflict,230).unwrap();
    ledger.confirm_fund_account_cash(&other,true,231).unwrap();
    assert!(ledger.fund_account_cash_page(&account,None,232).unwrap().rows.iter().all(|v|v.current==Reconciliation::Unknown{reason:"source_cash_conflict".into()}));
    let original_row=ledger.fund_account_cash_page(&account,None,232).unwrap().rows.into_iter().find(|v|v.receipt.id==receipt.id).unwrap();
    assert_eq!(serde_json::to_vec(&original_row.receipt).unwrap(),receipt_bytes);
    for n in 0..32 {
        let p=ledger.prepare_fund_account_cash(draft.clone(),240+n).unwrap();
        ledger.confirm_fund_account_cash(&p,true,240+n).unwrap();
    }
    let first=ledger.fund_account_cash_page(&account,None,280).unwrap();
    assert_eq!(first.rows.len(),30);
    let cursor=first.next_before.as_deref().unwrap();
    let old_second=ledger.fund_account_cash_page(&account,Some(cursor),280).unwrap();
    assert_eq!(old_second.rows.len(),4);assert!(old_second.next_before.is_none());
    assert!(ledger.fund_account_cash_page(&account,Some("00000000000000000000000000000000"),280).is_err());
    let new=ledger.prepare_fund_account_cash(draft.clone(),290).unwrap();
    ledger.confirm_fund_account_cash(&new,true,291).unwrap();
    let second=ledger.fund_account_cash_page(&account,Some(cursor),292).unwrap();
    assert_eq!(serde_json::to_vec(&second.rows.iter().map(|x|&x.receipt).collect::<Vec<_>>()).unwrap(),serde_json::to_vec(&old_second.rows.iter().map(|x|&x.receipt).collect::<Vec<_>>()).unwrap());
    let same_ms=ledger.prepare_fund_account_cash(draft,300).unwrap();
    let frozen=ledger.confirm_fund_account_cash(&same_ms,true,300).unwrap();
    let same_ms_input=ledger.preview(Input::Cash{account:account.clone(),amount:"1".parse().unwrap(),effective_ms:146,order:2,evidence:"synthetic later fact committed in same knowledge millisecond".into()},300).unwrap();
    ledger.confirm(&same_ms_input.token,300).unwrap();
    let reread=ledger.fund_account_cash_page(&account,None,301).expect("same millisecond later fact must not invalidate frozen knowledge prefix");
    let row=reread.rows.iter().find(|v|v.receipt.id==frozen.id).unwrap();
    assert_eq!(serde_json::to_vec(&row.receipt).unwrap(),serde_json::to_vec(&frozen).unwrap());
    // Simulated corruption only in this test's encrypted temporary vault:
    // rebuild every syntactic checksum so semantic replay, not SHA mismatch, rejects it.
    drop(ledger);
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&parent.join(owner.key()),keys.clone()).unwrap();
    let mut forged=preview.clone();
    forged.comparison=Reconciliation::Matched{derived:"999.75".parse().unwrap()};
    forged.ledger_fingerprint="0".repeat(64);
    forged.id=bytes_hash(&serde_json::to_vec(&(&forged.draft,&forged.owner,forged.reviewed_ms,forged.cash_known_seq,forged.trade_known_rowid,&forged.ledger_fingerprint,&forged.algorithm,&forged.comparison)).unwrap())[..32].into();
    let mut forged_receipt=receipt.clone();forged_receipt.id=forged.id.clone();forged_receipt.evidence.natural_key=forged.id.clone();forged_receipt.evidence.raw=serde_json::to_vec(&forged).unwrap();
    let payload=serde_json::to_vec(&forged_receipt).unwrap();
    vault.database().write(|tx|{
        tx.execute_batch("DROP TRIGGER declared_cash_balances_no_update")?;
        tx.execute("UPDATE declared_cash_balances SET id=?1,payload=?2,payload_sha256=?3 WHERE id=?4",rusqlite::params![forged_receipt.id,payload,bytes_hash(&payload),receipt.id])?;
        tx.execute_batch("CREATE TRIGGER declared_cash_balances_no_update BEFORE UPDATE ON declared_cash_balances BEGIN SELECT RAISE(ABORT,'immutable declared balance'); END;")?;
        Ok(())
    }).unwrap();drop(vault);
    let mut damaged=Ledger::open_identity(&parent,keys,&grant).unwrap();
    assert!(damaged.fund_account_cash_page(&account,None,310).is_err(),"recomputed preview ID and receipt SHA must not validate fabricated frozen math");
    assert!(damaged.backup_finance(&root.path().join("corrupt-backup")).is_err());
}
