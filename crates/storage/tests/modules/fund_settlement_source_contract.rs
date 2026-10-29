use super::*;
#[path="fund_actual_source_latency_contract.rs"]
mod latency_tests;
use nanfeng_storage::{fund_settlement_source::Draft as ActualDraft, fund_settlements::{Choice, Draft as CashDraft}};

// A real new configuration, position, order, confirmation, settlement, and original
// in the same owned Ledger. No direct SQL or synthetic Page/Receipt results.
fn actual_profile_page_source(f: &mut Fixture, n: usize) -> ActualDraft {
    let offset = n as i64 * 100;
    let profile = f.ledger.configure_fund_account(
        FundPlatform::Southern, Some(f.draft.account.clone()), "explicit source account".into(),
        true, format!("synthetic profile page configuration {n}"), true, 300,
    ).unwrap();
    let raw = serde_json::to_vec(&serde_json::json!({
        "version":4,"source_method":"manual_transcription","fund_code":format!("PAGE{n:03}"),
        "currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2",
        "book_cost":"17.5","cost_basis":"remaining_book_cost","as_of_ms":310,
        "nav_date_ms":310,"disclosure_date_ms":320,"status":"confirmed","source":"synthetic page position"
    })).unwrap();
    let file = f.ledger.archive_fund(&profile.id, format!("page-position-{n}.json"), raw, true, 400+offset).unwrap();
    f.ledger.confirm_fund(&file.id, &file.raw_sha256, true, 401+offset).unwrap();
    let order = f.ledger.prepare_fund_order(OrderDraft {
        distribution_ref:None,corrects:None,statement_id:file.id,kind:FundOrderKind::Redeem,
        currency:"CNY".into(),amount:None,shares:Some("10".parse().unwrap()),order_ms:410+offset,
        estimate:None,estimate_ms:None,reason:format!("synthetic profile page order {n}"),
    }, 420+offset).unwrap();
    let OrderPreview::Candidate(candidate) = &order else { panic!("candidate") };
    let order_id = candidate.order.id.clone();
    let order_fingerprint = candidate.order.source_fingerprint.clone();
    f.ledger.finish_fund_order_preview(&order, true, 420+offset).unwrap();
    let raw = serde_json::to_vec(&serde_json::json!({
        "order_id":order_id,"shares":"10","value":"100","nav":"10",
        "confirmation_ms":425+offset,"nav_ms":425+offset,"disclosure_ms":426+offset,"status":"confirmed"
    })).unwrap();
    let confirmation = f.ledger.archive_fund_confirmation(&order_id, format!("page-confirm-{n}.json"), raw, true, 430+offset).unwrap();
    let confirmed = f.ledger.prepare_fund_confirmation(&confirmation.id, 431+offset).unwrap();
    f.ledger.finish_fund_order_preview(&confirmed, true, 431+offset).unwrap();
    let raw = serde_json::to_vec(&serde_json::json!({
        "order_id":order_id,"confirmation_id":confirmation.id,"order_source_fingerprint":order_fingerprint,
        "confirmation_evidence_fingerprint":confirmation.raw_sha256,"currency":"CNY",
        "source":"synthetic-bank","source_ref":format!("profile-page-cash-{n}"),"status":"settled",
        "settlement_ms":440+offset,"actual_amount":"98","fee_amount":null
    })).unwrap();
    let file = f.ledger.archive_fund_settlement(&order_id, format!("page-cash-{n}.json"), raw, true, 441+offset).unwrap();
    let cash = f.ledger.prepare_fund_settlement(CashDraft {
        file_id:file.id,cash_account:f.cash.clone(),choice:Choice::Create {
            business_order:30+n as u32,order_domain:"actual-profile-page-contract".into()
        },reason:"synthetic independent page cash".into()
    }, 442+offset).unwrap();
    f.ledger.finish_fund_settlement(&cash, true, 442+offset).unwrap();
    let document = format!("Synthetic independent original {n}: cash CNY 97.75 at {}",440+offset).into_bytes();
    let original = Original {
        id:format!("{n:032x}"),scope:f.ledger.fund_account_original_scope(&profile.id).unwrap(),
        canonical_source:SourceReference::Archive(format!("page-original-{n}.txt")),published_ms:441+offset,
        collected_ms:450+offset,document_sha256:bytes_hash(&document),document,archive_extraction:None,
    };
    f.ledger.archive_fund_account_original(&profile.id, &original, true, 451+offset).unwrap();
    ActualDraft {
        profile_id:profile.id,account:f.draft.account.clone(),account_reference:f.draft.account.clone(),
        original_id:original.id,original_sha256:original.document_sha256,cash_account:f.cash.clone(),
        currency:"CNY".into(),cash_event_id:cash.id,basis:"actual_settled_cash_movement".into(),
        amount:Some("97.75".parse().unwrap()),cutoff_ms:Some(440+offset),
        locator:format!("synthetic independent original row {n}"),mapping_reason:"person maps exact cash and profile".into(),
    }
}

#[test]
fn actual_source_public_31_profiles_pages_tied_time_exact_account_restore_reopen() {
    let (mut f, first_draft) = actual_fixture();
    let first = f.ledger.prepare_fund_settlement_source(first_draft.clone(), 200).unwrap();
    let first = f.ledger.confirm_fund_settlement_source(&first, true, 200).unwrap();
    let mut expected = vec![(100, first_draft.clone(), first)];
    for n in 1..=30 {
        let draft = actual_profile_page_source(&mut f, n);
        let preview = f.ledger.prepare_fund_settlement_source(draft.clone(), 500+n as i64*100).unwrap();
        let receipt = f.ledger.confirm_fund_settlement_source(&preview, true, 500+n as i64*100).unwrap();
        // Two real reviews in one configuration must count as one profile row.
        if n == 1 {
            let mut again = draft.clone();again.locator.push_str(" second independent review");
            let preview = f.ledger.prepare_fund_settlement_source(again, 601).unwrap();
            f.ledger.confirm_fund_settlement_source(&preview, true, 601).unwrap();
        }
        expected.push((300, draft, receipt));
        eprintln!("audited source-bearing configurations: {}", expected.len());
    }
    expected.sort_by(|a,b|b.0.cmp(&a.0).then_with(||b.1.profile_id.cmp(&a.1.profile_id)));
    let unused = f.ledger.configure_fund_account(FundPlatform::Southern,Some(first_draft.account.clone()),
        "explicit source account".into(),true,"new empty configuration excluded from source profiles".into(),true,700).unwrap();
    let cash_before = serde_json::to_vec(&f.ledger.read(&f.cash, 4000).unwrap().cash_events).unwrap();
    assert_eq!(f.ledger.read(&f.cash,4000).unwrap().view.cash.to_string(),"4038.25");
    assert_eq!(f.ledger.fund_settlement_view().unwrap().receipts.len(),31);
    let page = f.ledger.fund_settlement_source_profiles(&first_draft.account,None,4000).unwrap();
    assert_eq!(page.rows.len(),30);
    assert_eq!(page.rows.iter().map(|r|r.profile_id.clone()).collect::<Vec<_>>(),
        expected[..30].iter().map(|r|r.1.profile_id.clone()).collect::<Vec<_>>());
    assert!(page.rows.iter().all(|r|r.account==first_draft.account && r.configured_ms==300));
    for row in &page.rows {
        let n = usize::from_str_radix(&expected.iter().find(|r|r.1.profile_id==row.profile_id).unwrap().1.original_id,16).unwrap();
        let two = n==1;
        assert_eq!(row.review_count,if two{2}else{1});
        assert_eq!(row.last_reviewed_ms,if two{601}else{500+n as i64*100});
    }
    let cursor = page.next_before.as_deref().unwrap();
    assert_eq!(cursor,page.rows.last().unwrap().profile_id);
    let tail = f.ledger.fund_settlement_source_profiles(&first_draft.account,Some(cursor),4000).unwrap();
    assert_eq!(tail.rows.len(),1);assert!(tail.next_before.is_none());
    assert_eq!(tail.rows[0].profile_id,first_draft.profile_id);
    assert_eq!(tail.rows[0].last_reviewed_ms,200);
    assert_eq!(tail.rows[0].configured_ms,100);assert_eq!(tail.rows[0].review_count,1);
    let past = f.ledger.fund_settlement_source_profiles(&first_draft.account,None,600).unwrap();
    assert_eq!(past.rows.len(),2);assert!(past.next_before.is_none());
    assert!(past.rows.iter().all(|r|r.review_count==1));
    assert!(f.ledger.fund_settlement_source_profiles(&first_draft.account,None,199).unwrap().rows.is_empty());
    assert!(f.ledger.fund_settlement_source_profiles(&first_draft.account,Some(&unused.id),800).is_err());
    assert!(f.ledger.fund_settlement_source_profiles(&f.cash,Some(cursor),800).is_err());
    let other = f.ledger.configure_fund_account(FundPlatform::Ccb,None,"other owned fund account".into(),
        true,"synthetic different exact account".into(),true,710).unwrap();
    assert!(f.ledger.fund_settlement_source_profiles(&other.account_reference,None,800).unwrap().rows.is_empty());
    assert!(f.ledger.fund_settlement_source_profiles(&other.account_reference,Some(cursor),800).is_err());
    assert_eq!(serde_json::to_vec(&f.ledger.fund_settlement_source_profiles(&first_draft.account,None,4000).unwrap()).unwrap(),serde_json::to_vec(&page).unwrap());
    assert!(f.ledger.fund_settlement_source_profiles(&first_draft.account,Some(&first_draft.profile_id),800).unwrap().rows.is_empty());
    drop(f.ledger);f.ledger=Ledger::open_identity(&f.parent,f.keys.clone(),&f.grant).unwrap();
    assert_eq!(serde_json::to_vec(&f.ledger.fund_settlement_source_profiles(&first_draft.account,None,4000).unwrap()).unwrap(),serde_json::to_vec(&page).unwrap());
    let backup = f.ledger.backup_finance(&f._root.path().join("profile-pages-backup")).unwrap();
    let recovery = f.ledger.reveal_recovery(&backup.id).unwrap();
    let target = f._root.path().join("profile-pages-readonly");
    let (pending, preview) = nanfeng_storage::financial_recovery::prepare(&target,&f.grant,
        &std::fs::read(backup.package_path).unwrap(),&recovery,5000).unwrap();
    let (mut copy, workspace) = pending.confirm(&preview.token,&f.grant,f.keys.clone(),5001).unwrap();
    for reopened in [false,true] {
        if reopened {drop(copy);copy=nanfeng_storage::financial_recovery::open(&target,&workspace.id,&f.grant,f.keys.clone(),5003).unwrap();}
        assert_eq!(serde_json::to_vec(&copy.fund_settlement_source_profiles(&first_draft.account,None,5004).unwrap()).unwrap(),serde_json::to_vec(&page).unwrap());
        assert_eq!(serde_json::to_vec(&copy.fund_settlement_source_profiles(&first_draft.account,Some(cursor),5004).unwrap()).unwrap(),serde_json::to_vec(&tail).unwrap());
        // Exact full pages cover every profile; read originals and receipts at
        // both cursor edges and the oldest historical configuration separately.
        for index in [0,29,30] {
            let (_, draft, receipt) = &expected[index];
            let exact=copy.fund_settlement_source_by_id(&draft.profile_id,&draft.account,&receipt.id,5004).unwrap();
            assert!(exact.complete);assert_eq!(exact.item.unwrap().receipt,*receipt);
            let original=copy.fund_settlement_source_original(&draft.profile_id,&draft.account,&receipt.id,5004).unwrap();
            assert_eq!(original.document_sha256,draft.original_sha256);assert_eq!(bytes_hash(&original.document),draft.original_sha256);
        }
        assert!(copy.prepare_fund_settlement_source(first_draft.clone(),5004).is_err());
        assert!(copy.confirm_fund_settlement_source(&expected[30].2.frozen,true,5004).is_err());
        assert_eq!(serde_json::to_vec(&copy.read(&f.cash,5004).unwrap().cash_events).unwrap(),cash_before);
    }
    assert_eq!(serde_json::to_vec(&f.ledger.read(&f.cash,5004).unwrap().cash_events).unwrap(),cash_before);
}

#[test]
fn actual_source_public_profiles_discovers_old_config_exact_counts_and_readonly_restore() {
    let (mut f,d)=actual_fixture();let p=f.ledger.prepare_fund_settlement_source(d.clone(),200).unwrap();let first=f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap();
    let mut second=d.clone();second.locator="second reviewed row same profile".into();let p=f.ledger.prepare_fund_settlement_source(second,201).unwrap();f.ledger.confirm_fund_settlement_source(&p,true,201).unwrap();
    let new=f.ledger.configure_fund_account(FundPlatform::Southern,Some(d.account.clone()),"explicit source account".into(),true,"new unused source config".into(),true,202).unwrap();
    let page=f.ledger.fund_settlement_source_profiles(&d.account,None,203).unwrap();assert_eq!(page.rows.len(),1);assert!(page.next_before.is_none());let row=&page.rows[0];assert_eq!(row.profile_id,d.profile_id);assert_ne!(row.profile_id,new.id);assert_eq!(row.review_count,2);assert_eq!(row.last_reviewed_ms,201);assert_eq!(row.account,d.account);
    assert_eq!(f.ledger.fund_settlement_source_profiles(&d.account,None,200).unwrap().rows[0].review_count,1);
    assert!(f.ledger.fund_settlement_source_profiles(&f.cash,None,203).is_err());assert!(f.ledger.fund_settlement_source_profiles(&d.account,Some(&new.id),203).is_err());assert!(f.ledger.fund_settlement_source_profiles(&d.account,None,i64::MAX).is_err());
    assert!(f.ledger.fund_settlement_source_profiles(&d.account,Some(&d.profile_id),203).unwrap().rows.is_empty());
    let b=f.ledger.backup_finance(&f._root.path().join("profiles-backup")).unwrap();let code=f.ledger.reveal_recovery(&b.id).unwrap();let target=f._root.path().join("profiles-recovered");let (pending,p)=nanfeng_storage::financial_recovery::prepare(&target,&f.grant,&std::fs::read(b.package_path).unwrap(),&code,300).unwrap();let (mut copy,w)=pending.confirm(&p.token,&f.grant,f.keys.clone(),301).unwrap();
    assert_eq!(serde_json::to_vec(&copy.fund_settlement_source_profiles(&d.account,None,302).unwrap()).unwrap(),serde_json::to_vec(&page).unwrap());assert_eq!(copy.fund_settlement_source_by_id(&d.profile_id,&d.account,&first.id,302).unwrap().item.unwrap().receipt,first);drop(copy);
    let mut copy=nanfeng_storage::financial_recovery::open(&target,&w.id,&f.grant,f.keys.clone(),303).unwrap();assert_eq!(copy.fund_settlement_source_profiles(&d.account,None,303).unwrap().rows[0].review_count,2);
}

#[test]
fn actual_source_public_merge_incomplete_then_same_ms_complete_across_funds_once() {
    for cross_fund in [false,true] {
        let mut f=fixture();let a=f.ledger.preview_mapped(Input::Account{label:"merge CNY".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic independent cash".into()},151,Some("CNY".into()),None).unwrap();f.cash=f.ledger.confirm(&a.token,152).unwrap().result.account.id;
        let second_statement=if cross_fund{let raw=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"OTHER001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","book_cost":"17.5","cost_basis":"remaining_book_cost","as_of_ms":120,"nav_date_ms":120,"disclosure_date_ms":130,"status":"confirmed","source":"synthetic other fund"})).unwrap();let file=f.ledger.archive_fund(&f.draft.profile_id,"other.json".into(),raw,true,153).unwrap();f.ledger.confirm_fund(&file.id,&file.raw_sha256,true,154).unwrap();file.id}else{f.statement_id.clone()};
        let document=b"Synthetic independent bank original: actual merged cash CNY 98 at 180".to_vec();let original=Original{id:"00000000000000000000000000000093".into(),scope:f.ledger.fund_account_original_scope(&f.draft.profile_id).unwrap(),canonical_source:SourceReference::Archive("merged-cash.txt".into()),published_ms:181,collected_ms:190,document_sha256:bytes_hash(&document),document,archive_extraction:None};f.ledger.archive_fund_account_original(&f.draft.profile_id,&original,true,191).unwrap();
        let mut wires=vec![];
        for part in 1..=2 {
            let p=f.ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:if part==1{f.statement_id.clone()}else{second_statement.clone()},kind:FundOrderKind::Redeem,currency:"CNY".into(),amount:None,shares:Some(if part==1{"4"}else{"6"}.parse().unwrap()),order_ms:160+part,estimate:None,estimate_ms:None,reason:format!("synthetic independent merge order {part}")},192).unwrap();let OrderPreview::Candidate(c)=&p else{panic!("candidate")};let order=c.order.clone();f.ledger.finish_fund_order_preview(&p,true,192).unwrap();
            let raw=serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":if part==1{"4"}else{"6"},"value":if part==1{"40"}else{"60"},"nav":"10","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();let file=f.ledger.archive_fund_confirmation(&order.id,format!("merge-confirm-{part}.json"),raw,true,193).unwrap();let p=f.ledger.prepare_fund_confirmation(&file.id,194).unwrap();f.ledger.finish_fund_order_preview(&p,true,194).unwrap();
            wires.push(serde_json::json!({"order_id":order.id,"confirmation_id":file.id,"order_source_fingerprint":order.source_fingerprint,"confirmation_evidence_fingerprint":file.raw_sha256,"currency":"CNY","source":"synthetic-allocation","source_ref":format!("allocation-{part}"),"status":"settled","settlement_ms":180,"actual_amount":if part==1{"40"}else{"58"},"fee_amount":null,"merge":{"allocation_index":part,"allocation_count":2,"cash_source":"synthetic-bank","cash_source_ref":"merged98","total_actual_amount":"98","total_fee_amount":null}}));
        }
        let first=f.ledger.archive_fund_settlement(wires[0]["order_id"].as_str().unwrap(),"first-allocation.json".into(),serde_json::to_vec(&wires[0]).unwrap(),true,200).unwrap();let p=f.ledger.prepare_fund_settlement(CashDraft{file_id:first.id,cash_account:f.cash.clone(),choice:Choice::Create{business_order:20,order_domain:"merge-source-contract".into()},reason:"reviewed first allocation".into()},200).unwrap();f.ledger.finish_fund_settlement(&p,true,200).unwrap();
        let d=ActualDraft{profile_id:f.draft.profile_id.clone(),account:f.draft.account.clone(),account_reference:f.draft.account.clone(),original_id:original.id,original_sha256:original.document_sha256,cash_account:f.cash.clone(),currency:"CNY".into(),cash_event_id:p.id.clone(),basis:"actual_settled_cash_movement".into(),amount:Some("98".parse().unwrap()),cutoff_ms:Some(180),locator:"independent bank total row".into(),mapping_reason:"one cash event shared by both fund allocations".into()};
        let early=f.ledger.prepare_fund_settlement_source(d.clone(),200).unwrap();assert!(matches!(early.comparison.comparison,Reconciliation::Unknown{ref reason} if reason=="actual_settlement_merge_allocations_incomplete"));let r=f.ledger.confirm_fund_settlement_source(&early,true,200).unwrap();let mut pending=d.clone();pending.locator="unconfirmed later review".into();let pending=f.ledger.prepare_fund_settlement_source(pending,200).unwrap();
        let second=f.ledger.archive_fund_settlement(wires[1]["order_id"].as_str().unwrap(),"second-allocation.json".into(),serde_json::to_vec(&wires[1]).unwrap(),true,200).unwrap();let second=f.ledger.prepare_fund_settlement(CashDraft{file_id:second.id,cash_account:f.cash.clone(),choice:Choice::Link{cash_event_id:p.id.clone()},reason:"reviewed second allocation".into()},200).unwrap();f.ledger.finish_fund_settlement(&second,true,200).unwrap();
        assert!(f.ledger.confirm_fund_settlement_source(&pending,true,200).is_err());let item=f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&r.id,201).unwrap().item.unwrap();assert_eq!(item.receipt,r);assert_eq!(item.current.comparison,Reconciliation::Matched{derived:"98".parse().unwrap()});assert_eq!(item.current.amounts.len(),2);assert!(item.current.amounts.iter().all(|a|a.unexplained_difference.is_none()));assert_eq!(f.ledger.read(&f.cash,201).unwrap().view.cash.to_string(),"1098.25");assert_eq!(f.ledger.fund_settlement_view().unwrap().receipts.len(),2);
        let full=f.ledger.prepare_fund_settlement_source(d.clone(),201).unwrap();let full=f.ledger.confirm_fund_settlement_source(&full,true,201).unwrap();let b=f.ledger.backup_finance(&f._root.path().join("merge-source-backup")).unwrap();let code=f.ledger.reveal_recovery(&b.id).unwrap();let target=f._root.path().join("merge-source-restored");let (pending,p)=nanfeng_storage::financial_recovery::prepare(&target,&f.grant,&std::fs::read(b.package_path).unwrap(),&code,300).unwrap();let (mut copy,w)=pending.confirm(&p.token,&f.grant,f.keys.clone(),301).unwrap();assert_eq!(copy.fund_settlement_source_by_id(&d.profile_id,&d.account,&r.id,302).unwrap().item.unwrap().receipt,r);assert_eq!(copy.fund_settlement_source_by_id(&d.profile_id,&d.account,&full.id,302).unwrap().item.unwrap().receipt,full);drop(copy);let mut copy=nanfeng_storage::financial_recovery::open(&target,&w.id,&f.grant,f.keys.clone(),303).unwrap();assert_eq!(copy.fund_settlement_source_by_id(&d.profile_id,&d.account,&full.id,303).unwrap().item.unwrap().current.comparison,Reconciliation::Matched{derived:"98".parse().unwrap()});
    }
}

fn actual_fixture() -> (Fixture, ActualDraft) {
    actual_fixture_split(false)
}
fn actual_fixture_split(split:bool) -> (Fixture, ActualDraft) {
    let mut f=fixture();
    let cash=f.ledger.preview_mapped(Input::Account{label:"actual settlement CNY".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic independent cash".into()},151,Some("CNY".into()),None).unwrap();
    f.cash=f.ledger.confirm(&cash.token,152).unwrap().result.account.id;
    let p=f.ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:f.statement_id.clone(),kind:FundOrderKind::Redeem,currency:"CNY".into(),amount:None,shares:Some("10".parse().unwrap()),order_ms:160,estimate:Some("999".parse().unwrap()),estimate_ms:Some(165),reason:"synthetic independent redemption".into()},170).unwrap();
    let OrderPreview::Candidate(candidate)=&p else{panic!("candidate")};let order=candidate.order.clone();
    f.ledger.finish_fund_order_preview(&p,true,170).unwrap();
    let raw=serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":"10","value":"100","nav":"10","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();
    let file=f.ledger.archive_fund_confirmation(&order.id,"confirmed.json".into(),raw,true,177).unwrap();
    let p=f.ledger.prepare_fund_confirmation(&file.id,178).unwrap();
    f.ledger.finish_fund_order_preview(&p,true,178).unwrap();
    let rows=f.ledger.fund_order_view(179).unwrap();
    let confirmation=rows.rows.iter().find(|r|r.candidate.order.id==order.id).unwrap().confirmation.as_ref().unwrap().confirmation.clone();
    let wire=nanfeng_core::fund_settlements::SettlementWire{order_id:order.id.clone(),confirmation_id:confirmation.id,order_source_fingerprint:order.source_fingerprint,confirmation_evidence_fingerprint:confirmation.evidence_fingerprint,currency:"CNY".into(),source:"synthetic-bank".into(),source_ref:"actual98".into(),status:"settled".into(),settlement_ms:Some(180),actual_amount:Some(if split{"40"}else{"98"}.parse().unwrap()),fee_amount:None,split:if split{Some(nanfeng_core::fund_settlements::SettlementSplit{part_index:1,part_count:2,total_actual_amount:"98".parse().unwrap(),total_fee_amount:None})}else{None},merge:None};
    let file=f.ledger.archive_fund_settlement(&order.id,"cash.json".into(),serde_json::to_vec(&wire).unwrap(),true,181).unwrap();
    let p=f.ledger.prepare_fund_settlement(CashDraft{file_id:file.id,cash_account:f.cash.clone(),choice:Choice::Create{business_order:20,order_domain:"actual-settlement-test".into()},reason:"synthetic audited cash".into()},182).unwrap();
    f.ledger.finish_fund_settlement(&p,true,182).unwrap();
    let cash=f.ledger.fund_settlement_view().unwrap().receipts[0].receipt.cash_record.event.id.clone();
    let document=if split{b"Synthetic independent original: actual cash CNY 40 at 180; second cash CNY 58 at 181.".to_vec()}else{b"Synthetic independent original: actual cash movement CNY 97.75 at 180.".to_vec()};
    let original=Original{id:"00000000000000000000000000000095".into(),scope:f.ledger.fund_account_original_scope(&f.draft.profile_id).unwrap(),canonical_source:SourceReference::Archive("actual-cash.txt".into()),published_ms:181,collected_ms:190,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    f.ledger.archive_fund_account_original(&f.draft.profile_id,&original,true,191).unwrap();
    let d=ActualDraft{profile_id:f.draft.profile_id.clone(),account:f.draft.account.clone(),account_reference:f.draft.account.clone(),original_id:original.id,original_sha256:original.document_sha256,cash_account:f.cash.clone(),currency:"CNY".into(),cash_event_id:cash,basis:"actual_settled_cash_movement".into(),amount:Some("97.75".parse().unwrap()),cutoff_ms:Some(180),locator:"synthetic original actual cash row".into(),mapping_reason:"person maps one actual cash movement to audited receipt".into()};
    (f,d)
}

#[test]
fn actual_source_public_split_compares_only_selected_cash_leg_after_second_publication() {
    let (mut f,mut d)=actual_fixture_split(true);d.amount=Some("40".parse().unwrap());
    let p=f.ledger.prepare_fund_settlement_source(d.clone(),200).unwrap();
    assert_eq!(p.comparison.comparison,Reconciliation::Matched{derived:"40".parse().unwrap()});
    assert_eq!(p.comparison.amounts.len(),1);assert_eq!(p.comparison.amounts[0].unexplained_difference,None);
    let r=f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap();
    let old=f.ledger.fund_settlement_view().unwrap().receipts[0].receipt.clone();
    let mut wire=old.preview.file.wire.clone().unwrap();wire.source_ref="second-split-leg".into();wire.actual_amount=Some("58".parse().unwrap());wire.settlement_ms=Some(181);wire.split.as_mut().unwrap().part_index=2;
    let file=f.ledger.archive_fund_settlement(&wire.order_id,"second-leg.json".into(),serde_json::to_vec(&wire).unwrap(),true,200).unwrap();
    let second=f.ledger.prepare_fund_settlement(CashDraft{file_id:file.id,cash_account:f.cash.clone(),choice:Choice::Create{business_order:20,order_domain:"second-split-basis".into()},reason:"synthetic separate cash leg".into()},200).unwrap();f.ledger.finish_fund_settlement(&second,true,200).unwrap();
    let item=f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&r.id,201).unwrap().item.unwrap();assert_eq!(item.receipt,r);assert_eq!(item.current.comparison,Reconciliation::Matched{derived:"40".parse().unwrap()});
    assert_eq!(f.ledger.read(&f.cash,201).unwrap().view.cash.to_string(),"1098.25");
    // Selecting the second actual event compares its 58 independently, never infers an unreceived balance.
    d.cash_event_id=second.id;d.amount=Some("58".parse().unwrap());d.cutoff_ms=Some(181);
    // This original is collected at 190 and can independently declare the later business date.
    let p=f.ledger.prepare_fund_settlement_source(d,201).unwrap();assert_eq!(p.comparison.comparison,Reconciliation::Matched{derived:"58".parse().unwrap()});
}

#[test]
fn actual_source_public_confirm_retry_reopen_preserves_cash_and_exact_receipt() {
    let (mut f,d)=actual_fixture();
    let before=serde_json::to_vec(&f.ledger.read(&f.cash,200).unwrap().cash_events).unwrap();
    let p=f.ledger.prepare_fund_settlement_source(d.clone(),200).unwrap();
    assert_eq!(p.comparison.comparison,Reconciliation::Difference{derived:"98".parse().unwrap(),stated:"97.75".parse().unwrap(),difference:"0.25".parse().unwrap()});
    assert_eq!(p.comparison.amounts[0].unexplained_difference,None);
    assert!(f.ledger.confirm_fund_settlement_source(&p,false,200).is_err());
    let r=f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap();
    assert_eq!(f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap(),r);
    let lookup=f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&r.id,201).unwrap();
    assert!(lookup.complete);assert_eq!(lookup.item.unwrap().receipt,r);
    drop(f.ledger);f.ledger=Ledger::open_identity(&f.parent,f.keys.clone(),&f.grant).unwrap();
    assert_eq!(f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&r.id,202).unwrap().item.unwrap().receipt,r);
    assert_eq!(serde_json::to_vec(&f.ledger.read(&f.cash,202).unwrap().cash_events).unwrap(),before);
    assert_eq!(f.ledger.fund_settlement_view().unwrap().receipts.len(),1);
}

#[test]
fn actual_source_public_same_ms_order_and_cash_change_stale_only_unconfirmed_preview() {
    for change in ["order","cash","profile"] {
        let (mut f,d)=actual_fixture();
        let p=f.ledger.prepare_fund_settlement_source(d.clone(),200).unwrap();
        let r=f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap();
        let mut next=d.clone();next.locator="not yet confirmed row".into();
        let pending=f.ledger.prepare_fund_settlement_source(next,200).unwrap();
        match change {
            "order"=>{request(&mut f,"50",200);},
            "cash"=>{let p=f.ledger.preview(Input::Cash{account:f.cash.clone(),amount:"1".parse().unwrap(),effective_ms:181,order:30,evidence:"later publication at same millisecond".into()},200).unwrap();f.ledger.confirm(&p.token,200).unwrap();},
            _=>{f.ledger.configure_fund_account(FundPlatform::Southern,Some(d.account.clone()),"explicit source account".into(),true,"new exact config".into(),true,200).unwrap();},
        }
        assert!(f.ledger.confirm_fund_settlement_source(&pending,true,200).is_err(),"{change}");
        assert_eq!(f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap(),r,"confirmed retries stay exact");
        assert_eq!(f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&r.id,201).unwrap().item.unwrap().receipt,r);
    }
}

#[test]
fn actual_source_public_journal_reversal_current_unknown_frozen_independent() {
    let (mut f,d)=actual_fixture();
    let p=f.ledger.prepare_fund_settlement_source(d.clone(),200).unwrap();let r=f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap();
    // The generic manual UI correctly cannot reverse a FundSettlement-owned record.
    assert!(f.ledger.preview(Input::ReverseCash{account:f.cash.clone(),target:d.cash_event_id.clone(),evidence:"synthetic wrong owner entry".into()},210).is_err());
    drop(f.ledger);
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&f.parent.join(&f.owner_key),f.keys.clone()).unwrap();
    let command=nanfeng_core::events::Command{context:nanfeng_core::events::AccountContext{owner:p.owner.clone(),account:f.cash.clone(),currency:"CNY".into()},id:"00000000000000000000000000000081".into(),events:vec![nanfeng_core::events::NewEvent{id:"00000000000000000000000000000082".into(),evidence:nanfeng_core::events::Evidence{source:"synthetic-journal-owner".into(),natural_key:"reviewed-reversal".into(),version:"1".into(),raw:b"synthetic owner correction".to_vec()},action:nanfeng_core::events::Action::Reverse{target:d.cash_event_id.clone(),reason:"synthetic exact Journal owner correction".into()}}]};
    nanfeng_storage::events::append(vault.database(),&command,||Ok(210)).unwrap();drop(vault);
    f.ledger=Ledger::open_identity(&f.parent,f.keys.clone(),&f.grant).unwrap();
    let item=f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&r.id,211).unwrap().item.unwrap();
    assert_eq!(item.receipt,r);assert!(matches!(item.current.comparison,Reconciliation::Unknown{ref reason} if reason=="actual_settlement_cash_revised_requires_review"));
    assert_eq!(f.ledger.read(&f.cash,211).unwrap().view.cash.to_string(),"1000.25");
    drop(f.ledger);f.ledger=Ledger::open_identity(&f.parent,f.keys.clone(),&f.grant).unwrap();
    assert_eq!(f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&r.id,212).unwrap().item.unwrap().receipt,r);
}

#[test]
fn actual_source_public_scope_forgery_missing_evidence_and_text_protocol() {
    let (mut f,d)=actual_fixture();
    for field in ["account","cash","profile","original","sha","event","currency","basis"] {
        let mut v=d.clone();match field{"account"=>v.account=f.cash.clone(),"cash"=>v.cash_account="0".repeat(32),"profile"=>v.profile_id="0".repeat(32),"original"=>v.original_id="0".repeat(32),"sha"=>v.original_sha256="0".repeat(64),"event"=>v.cash_event_id="0".repeat(32),"currency"=>v.currency="USD".into(),_=>v.basis="pending_subscribe_requested_amount".into()};
        assert!(f.ledger.prepare_fund_settlement_source(v,200).is_err(),"{field}");
    }
    for missing in ["amount","cutoff"] {
        let mut v=d.clone();if missing=="amount"{v.amount=None}else{v.cutoff_ms=None}
        let p=f.ledger.prepare_fund_settlement_source(v,200).unwrap();assert!(matches!(p.comparison.comparison,Reconciliation::Unknown{..}));
    }
    let p=f.ledger.prepare_fund_settlement_source(d.clone(),200).unwrap();
    let value=serde_json::to_value(&p).unwrap();assert!(value["boundary"]["settlements"].is_string());assert_eq!(value["comparison"]["amounts"][0]["settlement_ms"],"180");
    let mut v=value.clone();v["boundary"]["cash_records"]=9007199254740993_u64.into();assert!(serde_json::from_value::<nanfeng_storage::fund_settlement_source::Preview>(v).is_err());
    let mut v=serde_json::to_value(&d).unwrap();v["cash_current"]=true.into();assert!(serde_json::from_value::<ActualDraft>(v).is_err());
    let mut fake=p.clone();fake.comparison.input_fingerprint="0".repeat(64);assert!(f.ledger.confirm_fund_settlement_source(&fake,true,200).is_err());
    assert!(f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&"0".repeat(32),201).unwrap().item.is_none());
}

#[test]
fn actual_source_public_34_history_old_profile_original_and_readonly_restore() {
    let (mut f,d)=actual_fixture();let mut saved=std::collections::BTreeMap::new();
    for n in 0..34 {let mut v=d.clone();v.locator=format!("synthetic original row {n}");let p=f.ledger.prepare_fund_settlement_source(v,200+n).unwrap();let r=f.ledger.confirm_fund_settlement_source(&p,true,200+n).unwrap();saved.insert(r.id.clone(),r);}
    f.ledger.configure_fund_account(FundPlatform::Southern,Some(d.account.clone()),"explicit source account".into(),true,"new config after reviews".into(),true,240).unwrap();
    let first=f.ledger.fund_settlement_source_page(&d.profile_id,&d.account,None,241).unwrap();assert_eq!(first.rows.len(),30);
    let last=f.ledger.fund_settlement_source_page(&d.profile_id,&d.account,first.next_before.as_deref(),241).unwrap();assert_eq!(last.rows.len(),4);assert!(last.next_before.is_none());
    let mut ids=std::collections::BTreeSet::new();for item in first.rows.into_iter().chain(last.rows){assert!(ids.insert(item.receipt.id.clone()));assert_eq!(item.receipt,saved[&item.receipt.id]);}assert_eq!(ids.len(),34);
    let id=saved.keys().next().unwrap().clone();assert_eq!(f.ledger.fund_settlement_source_original(&d.profile_id,&d.account,&id,241).unwrap().document_sha256,d.original_sha256);
    assert!(f.ledger.prepare_fund_settlement_source(d.clone(),241).is_err());
    assert!(f.ledger.fund_settlement_source_by_id(&d.profile_id,&f.cash,&id,241).is_err());assert!(f.ledger.fund_settlement_source_page(&d.profile_id,&d.account,Some(&"0".repeat(32)),241).is_err());
    let b=f.ledger.backup_finance(&f._root.path().join("actual-backup")).unwrap();let code=f.ledger.reveal_recovery(&b.id).unwrap();let target=f._root.path().join("actual-recovered");
    let (pending,preview)=nanfeng_storage::financial_recovery::prepare(&target,&f.grant,&std::fs::read(b.package_path).unwrap(),&code,300).unwrap();
    let (mut copy,workspace)=pending.confirm(&preview.token,&f.grant,f.keys.clone(),301).unwrap();
    assert_eq!(copy.fund_settlement_source_by_id(&d.profile_id,&d.account,&id,302).unwrap().item.unwrap().receipt,saved[&id]);
    assert_eq!(copy.fund_settlement_source_original(&d.profile_id,&d.account,&id,302).unwrap().document_sha256,d.original_sha256);
    assert!(copy.prepare_fund_settlement_source(d.clone(),302).is_err());assert!(copy.confirm_fund_settlement_source(&saved[&id].frozen,true,302).is_err());
    assert_eq!(copy.read(&f.cash,302).unwrap().view.cash.to_string(),"1098.25");drop(copy);
    let mut copy=nanfeng_storage::financial_recovery::open(&target,&workspace.id,&f.grant,f.keys.clone(),303).unwrap();assert_eq!(copy.fund_settlement_source_by_id(&d.profile_id,&d.account,&id,303).unwrap().item.unwrap().receipt,saved[&id]);
}
