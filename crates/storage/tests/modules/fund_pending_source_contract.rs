use super::*;
#[path="fund_settlement_source_contract.rs"]
mod actual_settlement_source_tests;
use nanfeng_core::{fund_platforms::FundPlatform, fund_orders::FundOrderKind, research::{SourceReference, bytes_hash}, cash_reconciliation::Reconciliation};
use nanfeng_storage::{ledger_workflow::{Ledger, Input}, fund_account_originals::Original, fund_pending_source::Draft, identity_fund_orders::{Draft as OrderDraft, Preview as OrderPreview}};

struct Fixture {
    _root: tempfile::TempDir, keys: Arc<TestKeys>, parent: std::path::PathBuf,
    grant: nanfeng_storage::identity_workspace::LocalGrant,
    ledger: Ledger<TestKeys>, draft: Draft, statement_id: String, cash: String, owner_key:String,
}
#[test]
fn pending_adjudication_public_choice_is_immutable_and_new_same_amount_source_makes_it_stale() {
    use nanfeng_storage::fund_pending_source::adjudication::Draft as Choice;
    let mut f=fixture(); request(&mut f,"100",195);
    let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();
    let source=f.ledger.confirm_fund_pending_source(&p,true,200).unwrap();
    let choice=Choice{profile_id:f.draft.profile_id.clone(),account:f.draft.account.clone(),source_receipt_id:source.id.clone(),reason:"本人核对精确原件，采用申请量声明；不调整订单或现金".into()};
    let preview=f.ledger.prepare_fund_pending_adjudication(choice,210).unwrap();
    assert!(f.ledger.confirm_fund_pending_adjudication(&preview,false,210).is_err());
    let receipt=f.ledger.confirm_fund_pending_adjudication(&preview,true,210).unwrap();
    let bytes=serde_json::to_vec(&receipt).unwrap();
    assert_eq!(f.ledger.confirm_fund_pending_adjudication(&preview,true,210).unwrap(),receipt);
    let exact=f.ledger.fund_pending_adjudication_by_id(&f.draft.account,&receipt.id,210).unwrap();
    assert!(exact.complete); assert_eq!(exact.item.unwrap().current.status,"evidence_current");
    let mut extra=f.draft.clone();extra.locator="same amount new receipt at same millisecond".into();
    let p=f.ledger.prepare_fund_pending_source(extra,210).unwrap(); f.ledger.confirm_fund_pending_source(&p,true,210).unwrap();
    let current=f.ledger.fund_pending_adjudication_by_id(&f.draft.account,&receipt.id,210).unwrap().item.unwrap();
    assert_eq!(current.current.status,"stale"); assert_eq!(serde_json::to_vec(&current.receipt).unwrap(),bytes);
    assert_eq!(f.ledger.confirm_fund_pending_adjudication(&preview,true,210).unwrap(),receipt,"lost response retry returns original even after evidence changes");
    assert_eq!(current.current.agreement.source_count,2);
    assert_eq!(f.ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&source.id,210).unwrap().item.unwrap().receipt,source);
    assert_eq!(f.ledger.read(&f.cash,210).unwrap().view.cash.to_string(),"1000.25");
    assert_eq!(f.ledger.fund_order_view(210).unwrap().rows.len(),1);
}
#[test]
fn pending_adjudication_rejects_unknown_choice_forgery_and_unconfirmed_same_ms_changes() {
    use nanfeng_storage::fund_pending_source::adjudication::{Draft as Choice,Preview};
    let mut f=fixture();request(&mut f,"100",195);
    let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();let source=f.ledger.confirm_fund_pending_source(&p,true,200).unwrap();
    let choice=Choice{profile_id:f.draft.profile_id.clone(),account:f.draft.account.clone(),source_receipt_id:source.id.clone(),reason:"本人采用已审计原件申请量".into()};
    for missing in ["amount","cutoff"] {
        let mut d=f.draft.clone();d.locator=missing.into();if missing=="amount"{d.amount=None}else{d.cutoff_ms=None}
        let p=f.ledger.prepare_fund_pending_source(d,201).unwrap();let r=f.ledger.confirm_fund_pending_source(&p,true,201).unwrap();
        let mut c=choice.clone();c.source_receipt_id=r.id;
        assert!(f.ledger.prepare_fund_pending_adjudication(c,202).is_err(),"{missing}");
    }
    for field in ["reason","account","profile","receipt"] {
        let mut c=choice.clone();match field{"reason"=>c.reason=" ".into(),"account"=>c.account=f.cash.clone(),"profile"=>c.profile_id="0".repeat(32),_=>c.source_receipt_id="0".repeat(32)}
        assert!(f.ledger.prepare_fund_pending_adjudication(c,202).is_err(),"{field}");
    }
    let preview=f.ledger.prepare_fund_pending_adjudication(choice.clone(),210).unwrap();
    for time in [i64::MIN,i64::MAX,-1] {let mut p=preview.clone();p.reviewed_ms=time;assert!(f.ledger.confirm_fund_pending_adjudication(&p,true,210).is_err());assert!(f.ledger.confirm_fund_pending_adjudication(&preview,true,time).is_err());}
    let mut numeric=serde_json::to_value(&preview).unwrap();numeric["prefix"]["sources"]=9007199254740993_u64.into();assert!(serde_json::from_value::<Preview>(numeric).is_err());
    for field in ["owner","amount","original","sources","fingerprint"] {
        let mut p=preview.clone();match field{"owner"=>p.owner="0".repeat(32),"amount"=>p.amount="888".parse().unwrap(),"original"=>p.original_id="0".repeat(32),"sources"=>{p.sources.pop();},_=>p.source_fingerprint="0".repeat(64)}
        assert!(f.ledger.confirm_fund_pending_adjudication(&p,true,210).is_err(),"{field}");
    }
    let mut d=f.draft.clone();d.locator="new receipt same ms and same amount".into();let p=f.ledger.prepare_fund_pending_source(d,210).unwrap();f.ledger.confirm_fund_pending_source(&p,true,210).unwrap();
    assert!(f.ledger.confirm_fund_pending_adjudication(&preview,true,210).is_err());
    assert!(f.ledger.fund_pending_adjudication_by_id(&f.draft.account,&preview.id,210).unwrap().item.is_none());
    let before_order=f.ledger.prepare_fund_pending_adjudication(choice.clone(),210).unwrap();let prior=f.ledger.confirm_fund_pending_adjudication(&before_order,true,210).unwrap();
    request(&mut f,"30",210);
    assert_eq!(f.ledger.fund_pending_adjudication_by_id(&f.draft.account,&prior.id,210).unwrap().item.unwrap().current.status,"stale");
    let before_profile=f.ledger.prepare_fund_pending_adjudication(choice.clone(),211).unwrap();
    let profile=f.ledger.configure_fund_account(FundPlatform::Southern,Some(f.draft.account.clone()),"explicit source account".into(),true,"new profile with missing source amount".into(),true,211).unwrap();
    assert!(f.ledger.confirm_fund_pending_adjudication(&before_profile,true,211).is_err());
    let document=b"Synthetic new profile missing pending amount, cutoff 180".to_vec();
    let o=Original{id:"00000000000000000000000000000090".into(),scope:f.ledger.fund_account_original_scope(&profile.id).unwrap(),canonical_source:SourceReference::Archive("missing.txt".into()),published_ms:180,collected_ms:211,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    f.ledger.archive_fund_account_original(&profile.id,&o,true,211).unwrap();
    let mut d=f.draft.clone();d.profile_id=profile.id;d.original_id=o.id;d.original_sha256=o.document_sha256;d.amount=None;
    let p=f.ledger.prepare_fund_pending_source(d,211).unwrap();f.ledger.confirm_fund_pending_source(&p,true,211).unwrap();
    let old_choice=f.ledger.prepare_fund_pending_adjudication(choice,212).unwrap();
    assert_eq!(old_choice.sources.len(),4,"missing cutoff is outside the selected known scope");
    let r=f.ledger.confirm_fund_pending_adjudication(&old_choice,true,212).unwrap();
    let item=f.ledger.fund_pending_adjudication_by_id(&f.draft.account,&r.id,212).unwrap().item.unwrap();assert_eq!(item.current.status,"evidence_current");
    assert_eq!(item.current.agreement.missing_amount_count,2);
    assert!(f.ledger.fund_pending_adjudication_by_id(&f.cash,&r.id,212).is_err());
    assert_eq!(f.ledger.read(&f.cash,212).unwrap().view.cash.to_string(),"1000.25");
}
#[test]
fn pending_adjudication_34_history_receipts_restore_and_reopen_keep_choice_readonly() {
    use nanfeng_storage::fund_pending_source::adjudication::Draft as Choice;
    let mut f=fixture();request(&mut f,"100",195);
    let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();let source=f.ledger.confirm_fund_pending_source(&p,true,200).unwrap();
    let mut receipts=std::collections::BTreeMap::new();let mut latest=None;
    for n in 0..34 {
        let c=Choice{profile_id:f.draft.profile_id.clone(),account:f.draft.account.clone(),source_receipt_id:source.id.clone(),reason:format!("本人独立审阅理由 {n}")};
        let p=f.ledger.prepare_fund_pending_adjudication(c,210+n).unwrap();let r=f.ledger.confirm_fund_pending_adjudication(&p,true,210+n).unwrap();latest=Some(p);receipts.insert(r.id.clone(),serde_json::to_vec(&r).unwrap());
    }
    let first=f.ledger.fund_pending_adjudication_page(&f.draft.account,None,250).unwrap();assert_eq!(first.rows.len(),30);
    let last=f.ledger.fund_pending_adjudication_page(&f.draft.account,first.next_before.as_deref(),250).unwrap();assert_eq!(last.rows.len(),4);assert!(last.next_before.is_none());
    let mut seen=std::collections::BTreeSet::new();for item in first.rows.into_iter().chain(last.rows){assert!(seen.insert(item.receipt.id.clone()));assert_eq!(serde_json::to_vec(&item.receipt).unwrap(),receipts[&item.receipt.id]);assert_eq!(item.current.status,"evidence_current");}assert_eq!(seen.len(),34);
    assert!(f.ledger.fund_pending_adjudication_page(&f.draft.account,Some(&"0".repeat(32)),250).is_err());
    let id=receipts.keys().next().unwrap().clone();
    // Published after the last adjudication, at its exact same millisecond:
    // historical prefixes remain readable/restorable while all current views stale.
    request(&mut f,"30",243);
    assert_eq!(f.ledger.fund_pending_adjudication_by_id(&f.draft.account,&id,250).unwrap().item.unwrap().current.status,"stale");
    let backup=f.ledger.backup_finance(&f._root.path().join("adjudication-backup")).unwrap();let code=f.ledger.reveal_recovery(&backup.id).unwrap();let recovered=f._root.path().join("adjudication-recovered");
    let (pending,preview)=nanfeng_storage::financial_recovery::prepare(&recovered,&f.grant,&std::fs::read(backup.package_path).unwrap(),&code,300).unwrap();
    let (mut copy,workspace)=pending.confirm(&preview.token,&f.grant,f.keys.clone(),301).unwrap();
    let c=latest.unwrap();
    for reopen in 0..2 {
        assert_eq!(serde_json::to_vec(&copy.fund_pending_adjudication_by_id(&f.draft.account,&id,302+reopen).unwrap().item.unwrap().receipt).unwrap(),receipts[&id]);
        assert_eq!(copy.fund_pending_adjudication_by_id(&f.draft.account,&c.id,302+reopen).unwrap().item.unwrap().current.status,"stale");
        assert!(copy.prepare_fund_pending_adjudication(c.draft.clone(),302+reopen).is_err());assert!(copy.confirm_fund_pending_adjudication(&c,true,302+reopen).is_err());
        assert_eq!(copy.read(&f.cash,302+reopen).unwrap().view.cash.to_string(),"1000.25");
        drop(copy);copy=nanfeng_storage::financial_recovery::open(&recovered,&workspace.id,&f.grant,f.keys.clone(),310).unwrap();
    }
    drop(f.ledger);let mut ledger=Ledger::open_identity(&f.parent,f.keys,&f.grant).unwrap();
    assert_eq!(serde_json::to_vec(&ledger.fund_pending_adjudication_by_id(&f.draft.account,&id,311).unwrap().item.unwrap().receipt).unwrap(),receipts[&id]);
    assert_eq!(ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&source.id,311).unwrap().item.unwrap().receipt,source);
}
#[test]
fn pending_adjudication_opposing_choices_both_bind_evidence_without_unique_authority_or_hiding_conflict() {
    use nanfeng_storage::fund_pending_source::adjudication::Draft as Choice;
    let mut f=fixture();request(&mut f,"100",195);
    let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();let first=f.ledger.confirm_fund_pending_source(&p,true,200).unwrap();
    let document=b"Independent synthetic pending request CNY 101 at cutoff 180".to_vec();
    let original=Original{id:"00000000000000000000000000000088".into(),scope:f.ledger.fund_account_original_scope(&f.draft.profile_id).unwrap(),canonical_source:SourceReference::Archive("opposing-choice.txt".into()),published_ms:180,collected_ms:205,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    f.ledger.archive_fund_account_original(&f.draft.profile_id,&original,true,205).unwrap();
    let mut d=f.draft.clone();d.original_id=original.id;d.original_sha256=original.document_sha256;d.amount=Some("101".parse().unwrap());
    let p=f.ledger.prepare_fund_pending_source(d,205).unwrap();let second=f.ledger.confirm_fund_pending_source(&p,true,205).unwrap();
    let mut saved=vec![];for source in [&first,&second] {
        let c=Choice{profile_id:f.draft.profile_id.clone(),account:f.draft.account.clone(),source_receipt_id:source.id.clone(),reason:format!("本人独立选择来源 {}，不指定唯一权威",source.id)};
        let p=f.ledger.prepare_fund_pending_adjudication(c,210).unwrap();saved.push(f.ledger.confirm_fund_pending_adjudication(&p,true,210).unwrap());
    }
    let page=f.ledger.fund_pending_adjudication_page(&f.draft.account,None,211).unwrap();assert_eq!(page.rows.len(),2);
    for item in page.rows {assert_eq!(item.current.status,"evidence_current");assert_eq!(item.current.agreement.status,"conflict");assert_eq!(item.current.agreement.source_count,2);assert!(saved.contains(&item.receipt));}
    assert_eq!(saved[0].frozen.amount.to_string(),"99.5");assert_eq!(saved[1].frozen.amount.to_string(),"101");assert_eq!(saved[0].frozen.source_fingerprint,saved[1].frozen.source_fingerprint);
    assert_eq!(f.ledger.fund_order_view(211).unwrap().rows.len(),1);assert_eq!(f.ledger.read(&f.cash,211).unwrap().view.cash.to_string(),"1000.25");
}
fn fixture() -> Fixture {
    let root=tempfile::tempdir().unwrap(); let keys=Arc::new(TestKeys::default());
    let parent=root.path().join("finance"); std::fs::create_dir(&parent).unwrap();
    let mut cache=IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner=profile("11111111111111111111111111111111");
    let grant=cache.save_verified(&owner,"synthetic",&session(&owner)).unwrap();
    let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let a=ledger.preview(Input::Account{label:"sentinel".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic".into()},10).unwrap();
    let cash=ledger.confirm(&a.token,11).unwrap().result.account.id;
    let p=ledger.configure_fund_account(FundPlatform::Southern,None,"explicit source account".into(),true,"synthetic".into(),true,100).unwrap();
    let raw=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"PEND001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","book_cost":"17.5","cost_basis":"remaining_book_cost","as_of_ms":120,"nav_date_ms":120,"disclosure_date_ms":130,"status":"confirmed","source":"synthetic source"})).unwrap();
    let f=ledger.archive_fund(&p.id,"statement.json".into(),raw,true,140).unwrap();
    assert!(f.issues.is_empty(),"{:?}",f.issues);
    ledger.confirm_fund(&f.id,&f.raw_sha256,true,150).unwrap();
    let document=b"Synthetic original: pending subscription REQUEST amount CNY 99.5 at 180.".to_vec();
    let o=Original{id:"00000000000000000000000000000096".into(),scope:ledger.fund_account_original_scope(&p.id).unwrap(),canonical_source:SourceReference::Archive("pending.txt".into()),published_ms:180,collected_ms:190,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    ledger.archive_fund_account_original(&p.id,&o,true,191).unwrap();
    let draft=Draft{profile_id:p.id,account:p.account_reference.clone(),account_reference:p.account_reference,original_id:o.id,original_sha256:o.document_sha256,currency:"CNY".into(),amount:Some("99.5".parse().unwrap()),cutoff_ms:Some(180),basis:"pending_subscribe_requested_amount".into(),locator:"synthetic pending application row".into(),mapping_reason:"person mapped source account to exact request account".into()};
    Fixture{_root:root,keys,parent,grant,ledger,draft,statement_id:f.id,cash,owner_key:owner.key()}
}
#[test]
fn redemption_source_public_exact_statement_preview_confirm_and_frozen_current() {
    use nanfeng_storage::fund_pending_redemption_source::Draft as RedeemSource;
    let mut f=redemption_fixture();
    let order=f.ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:f.statement_id.clone(),kind:FundOrderKind::Redeem,currency:"CNY".into(),amount:None,shares:Some("12.5".parse().unwrap()),order_ms:160,estimate:Some("777".parse().unwrap()),estimate_ms:Some(165),reason:"synthetic independent redemption request".into()},195).unwrap();
    let OrderPreview::Candidate(candidate)=&order else{panic!("candidate")};let id=candidate.order.id.clone();
    f.ledger.finish_fund_order_preview(&order,true,195).unwrap();
    let d=RedeemSource{statement_id:f.statement_id.clone(),profile_id:f.draft.profile_id.clone(),account:f.draft.account.clone(),account_reference:f.draft.account_reference.clone(),original_id:f.draft.original_id.clone(),original_sha256:f.draft.original_sha256.clone(),currency:"CNY".into(),shares:Some("12.25".parse().unwrap()),cutoff_ms:Some(180),basis:"pending_redeem_requested_shares".into(),unit:"fund_shares".into(),locator:"synthetic original pending redemption shares row".into(),mapping_reason:"person maps original row to exact confirmed fund statement".into()};
    let before=serde_json::to_vec(&f.ledger.read(&f.cash,200).unwrap().cash_events).unwrap();
    let p=f.ledger.prepare_fund_pending_redemption_source(d,200).unwrap();
    assert_eq!(p.comparison.pending_order_ids,vec![id]);
    assert_eq!(p.comparison.comparison,Reconciliation::Difference{derived:"12.5".parse().unwrap(),stated:"12.25".parse().unwrap(),difference:"0.25".parse().unwrap()});
    assert!(f.ledger.confirm_fund_pending_redemption_source(&p,false,200).is_err());
    let r=f.ledger.confirm_fund_pending_redemption_source(&p,true,200).unwrap();
    assert_eq!(f.ledger.confirm_fund_pending_redemption_source(&p,true,200).unwrap(),r);
    let lookup=f.ledger.fund_pending_redemption_source_by_id(&p.draft.profile_id,&p.draft.account,&r.id,201).unwrap();
    assert!(lookup.complete);assert_eq!(lookup.item.unwrap().receipt,r);
    assert_eq!(f.ledger.fund_pending_redemption_source_page(&p.draft.profile_id,&p.draft.account,None,201).unwrap().rows.len(),1);
    assert_eq!(serde_json::to_vec(&f.ledger.read(&f.cash,201).unwrap().cash_events).unwrap(),before);
}
fn redemption_fixture()->Fixture {
    let mut f=fixture();
    let document=b"Synthetic pending REDEMPTION REQUEST SHARES 12.25; fund PEND001; cutoff 180; not cash or settlement.".to_vec();
    let o=Original{id:"8".repeat(32),scope:f.ledger.fund_account_original_scope(&f.draft.profile_id).unwrap(),canonical_source:SourceReference::Archive("redemption.txt".into()),published_ms:180,collected_ms:190,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    f.ledger.archive_fund_account_original(&f.draft.profile_id,&o,true,191).unwrap();
    f.draft.original_id=o.id;f.draft.original_sha256=o.document_sha256;f
}
fn redemption_draft(f:&Fixture)->nanfeng_storage::fund_pending_redemption_source::Draft {
    nanfeng_storage::fund_pending_redemption_source::Draft{statement_id:f.statement_id.clone(),profile_id:f.draft.profile_id.clone(),account:f.draft.account.clone(),account_reference:f.draft.account_reference.clone(),original_id:f.draft.original_id.clone(),original_sha256:f.draft.original_sha256.clone(),currency:"CNY".into(),shares:Some("12.25".parse().unwrap()),cutoff_ms:Some(180),basis:"pending_redeem_requested_shares".into(),unit:"fund_shares".into(),locator:"synthetic pending redemption request shares row".into(),mapping_reason:"explicit original account and exact confirmed statement mapping".into()}
}
fn redemption_request(f:&mut Fixture,shares:&str,now:i64)->String {
    let p=f.ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:f.statement_id.clone(),kind:FundOrderKind::Redeem,currency:"CNY".into(),amount:None,shares:Some(shares.parse().unwrap()),order_ms:160,estimate:Some("777".parse().unwrap()),estimate_ms:Some(165),reason:"independent synthetic redemption request".into()},now).unwrap();
    let OrderPreview::Candidate(c)=&p else{panic!("candidate")};let id=c.order.id.clone();f.ledger.finish_fund_order_preview(&p,true,now).unwrap();id
}
#[test]
fn redemption_source_public_storage_isolates_other_fund_and_subscription_requests() {
    let mut f=redemption_fixture();let target=redemption_request(&mut f,"12.5",195);request(&mut f,"100",195);
    let raw=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"OTHER001","currency":"CNY","scope":"single_fund_position","shares":"1000","nav":"2","book_cost":"1750","cost_basis":"remaining_book_cost","as_of_ms":120,"nav_date_ms":120,"disclosure_date_ms":130,"status":"confirmed","source":"independent synthetic other fund"})).unwrap();
    let other=f.ledger.archive_fund(&f.draft.profile_id,"other-fund.json".into(),raw,true,190).unwrap();f.ledger.confirm_fund(&other.id,&other.raw_sha256,true,191).unwrap();
    let p=f.ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:other.id.clone(),kind:FundOrderKind::Redeem,currency:"CNY".into(),amount:None,shares:Some("999".parse().unwrap()),order_ms:160,estimate:None,estimate_ms:None,reason:"independent other fund request".into()},195).unwrap();f.ledger.finish_fund_order_preview(&p,true,195).unwrap();
    let p=f.ledger.prepare_fund_pending_redemption_source(redemption_draft(&f),200).unwrap();assert_eq!(p.comparison.pending_order_ids,vec![target]);assert_eq!(p.comparison.comparison,Reconciliation::Difference{derived:"12.5".parse().unwrap(),stated:"12.25".parse().unwrap(),difference:"0.25".parse().unwrap()});
    let mut d=redemption_draft(&f);d.statement_id=other.id;let q=f.ledger.prepare_fund_pending_redemption_source(d,200).unwrap();assert_ne!(q.comparison.fund,p.comparison.fund);assert_eq!(q.comparison.comparison,Reconciliation::Difference{derived:"999".parse().unwrap(),stated:"12.25".parse().unwrap(),difference:"986.75".parse().unwrap()});
}
#[test]
fn redemption_source_public_rejects_unbound_identity_and_preserves_unknown_and_integer_text() {
    use nanfeng_storage::fund_pending_redemption_source::{Draft as D,Preview as P};
    let mut f=redemption_fixture();redemption_request(&mut f,"12.5",195);
    for field in ["statement","profile","account","reference","sha","original","currency","basis","unit","locator","reason","future"] {
        let mut d=redemption_draft(&f);
        match field{"statement"=>d.statement_id="0".repeat(32),"profile"=>d.profile_id="0".repeat(32),"account"=>d.account=f.cash.clone(),"reference"=>d.account_reference="0".repeat(32),"sha"=>d.original_sha256="0".repeat(64),"original"=>d.original_id="0".repeat(32),"currency"=>d.currency="USD".into(),"basis"=>d.basis="pending_subscribe_requested_amount".into(),"unit"=>d.unit="cash".into(),"locator"=>d.locator.clear(),"reason"=>d.mapping_reason.clear(),_=>d.cutoff_ms=Some(191)}
        assert!(f.ledger.prepare_fund_pending_redemption_source(d,200).is_err(),"{field}");
    }
    for missing in ["shares","cutoff"] {
        let mut d=redemption_draft(&f);if missing=="shares"{d.shares=None}else{d.cutoff_ms=None}
        let p=f.ledger.prepare_fund_pending_redemption_source(d,200).unwrap();assert!(matches!(p.comparison.comparison,Reconciliation::Unknown{..}));
    }
    let p=f.ledger.prepare_fund_pending_redemption_source(redemption_draft(&f),200).unwrap();
    let mut v=serde_json::to_value(&p).unwrap();assert_eq!(v["reviewed_ms"],"200");assert_eq!(v["comparison"]["known_ms"],"200");
    v["boundary"]["facts"]=serde_json::json!(9007199254740993u64);assert!(serde_json::from_value::<P>(v).is_err());
    let mut d=serde_json::to_value(&p.draft).unwrap();d["complete"]=true.into();assert!(serde_json::from_value::<D>(d).is_err());
    let mut changed=p.clone();changed.statement_fingerprint="0".repeat(64);assert!(f.ledger.confirm_fund_pending_redemption_source(&changed,true,200).is_err());
    f.ledger.configure_fund_account(FundPlatform::Southern,Some(f.draft.account.clone()),"explicit source account".into(),true,"same-ms config update".into(),true,200).unwrap();
    assert!(f.ledger.confirm_fund_pending_redemption_source(&p,true,200).is_err());
}
#[test]
fn redemption_source_public_same_ms_facts_stale_preview_but_freeze_and_current_remain_distinct() {
    use nanfeng_core::fund_orders::TerminationKind;
    use nanfeng_storage::identity_fund_orders::TerminationDraft;
    for change in ["request","confirmation","termination"] {
        let mut f=redemption_fixture();let order=redemption_request(&mut f,"12.5",195);
        let p=f.ledger.prepare_fund_pending_redemption_source(redemption_draft(&f),200).unwrap();
        let r=f.ledger.confirm_fund_pending_redemption_source(&p,true,200).unwrap();let frozen=serde_json::to_vec(&r).unwrap();
        let mut next=p.draft.clone();next.locator="unconfirmed second review".into();let pending=f.ledger.prepare_fund_pending_redemption_source(next,200).unwrap();
        match change {
            "request"=>{redemption_request(&mut f,"0.5",200);},
            "confirmation"=>{let raw=serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":"12.5","value":"25","nav":"2","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();let file=f.ledger.archive_fund_confirmation(&order,"late-confirmation.json".into(),raw,true,200).unwrap();let c=f.ledger.prepare_fund_confirmation(&file.id,200).unwrap();f.ledger.finish_fund_order_preview(&c,true,200).unwrap();},
            _=>{let t=f.ledger.prepare_fund_termination(TerminationDraft{order_id:order,kind:TerminationKind::LocalWithdrawal,reason:"synthetic withdrawal".into(),effective_ms:175,source_file:None},200).unwrap();f.ledger.finish_fund_order_preview(&t,true,200).unwrap();}
        }
        assert!(f.ledger.confirm_fund_pending_redemption_source(&pending,true,200).is_err(),"{change}");
        assert_eq!(f.ledger.confirm_fund_pending_redemption_source(&p,true,200).unwrap(),r);
        let item=f.ledger.fund_pending_redemption_source_by_id(&p.draft.profile_id,&p.draft.account,&r.id,201).unwrap().item.unwrap();
        assert_eq!(serde_json::to_vec(&item.receipt).unwrap(),frozen);assert_ne!(item.current.comparison,p.comparison.comparison);
        assert_eq!(f.ledger.read(&f.cash,201).unwrap().view.cash.to_string(),"1000.25");
    }
}
#[test]
fn redemption_source_public_page_exact_original_and_same_keys_recovery_reopen_are_readonly() {
    let mut f=redemption_fixture();redemption_request(&mut f,"12.5",195);
    let legacy=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();let legacy=f.ledger.confirm_fund_pending_source(&legacy,true,200).unwrap();
    let legacy_bytes=serde_json::to_vec(&legacy).unwrap();let before=serde_json::to_vec(&f.ledger.read(&f.cash,200).unwrap().cash_events).unwrap();
    let mut saved=std::collections::BTreeMap::new();
    for n in 0..34 {let mut d=redemption_draft(&f);d.locator=format!("synthetic review {n}");let p=f.ledger.prepare_fund_pending_redemption_source(d,201+n).unwrap();let r=f.ledger.confirm_fund_pending_redemption_source(&p,true,201+n).unwrap();saved.insert(r.id.clone(),serde_json::to_vec(&r).unwrap());}
    let first=f.ledger.fund_pending_redemption_source_page(&f.draft.profile_id,&f.draft.account,None,240).unwrap();assert_eq!(first.rows.len(),30);
    let last=f.ledger.fund_pending_redemption_source_page(&f.draft.profile_id,&f.draft.account,first.next_before.as_deref(),240).unwrap();assert_eq!(last.rows.len(),4);assert!(last.next_before.is_none());
    let mut seen=std::collections::BTreeSet::new();for item in first.rows.into_iter().chain(last.rows){assert!(seen.insert(item.receipt.id.clone()));assert_eq!(serde_json::to_vec(&item.receipt).unwrap(),saved[&item.receipt.id]);}assert_eq!(seen.len(),34);
    let id=saved.keys().next().unwrap().clone();
    assert!(f.ledger.fund_pending_redemption_source_by_id(&f.draft.profile_id,&f.cash,&id,240).is_err());
    assert!(f.ledger.fund_pending_redemption_source_page(&f.draft.profile_id,&f.draft.account,Some(&"0".repeat(32)),240).is_err());
    assert_eq!(f.ledger.fund_pending_redemption_source_original(&f.draft.profile_id,&f.draft.account,&id,240).unwrap().document_sha256,f.draft.original_sha256);
    let b=f.ledger.backup_finance(&f._root.path().join("redemption-backup")).unwrap();let code=f.ledger.reveal_recovery(&b.id).unwrap();let target=f._root.path().join("redemption-recovered");
    let (pending,p)=nanfeng_storage::financial_recovery::prepare(&target,&f.grant,&std::fs::read(b.package_path).unwrap(),&code,300).unwrap();let (copy,w)=pending.confirm(&p.token,&f.grant,f.keys.clone(),301).unwrap();drop(copy);
    for now in [302,310] {let mut copy=nanfeng_storage::financial_recovery::open(&target,&w.id,&f.grant,f.keys.clone(),now).unwrap();
        assert_eq!(serde_json::to_vec(&copy.fund_pending_redemption_source_by_id(&f.draft.profile_id,&f.draft.account,&id,now).unwrap().item.unwrap().receipt).unwrap(),saved[&id]);
        assert_eq!(serde_json::to_vec(&copy.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&legacy.id,now).unwrap().item.unwrap().receipt).unwrap(),legacy_bytes);
        assert_eq!(serde_json::to_vec(&copy.read(&f.cash,now).unwrap().cash_events).unwrap(),before);
        assert!(copy.prepare_fund_pending_redemption_source(redemption_draft(&f),now).is_err());
        let p=f.ledger.prepare_fund_pending_redemption_source(redemption_draft(&f),now).unwrap();assert!(copy.confirm_fund_pending_redemption_source(&p,true,now).is_err());
    }
}
#[test]
fn pending_unconfirmed_review_rejects_same_ms_request_confirmation_and_termination() {
    use nanfeng_core::fund_orders::TerminationKind;
    use nanfeng_storage::identity_fund_orders::TerminationDraft;
    for change in ["request","confirmation","termination"] {
        let mut f=fixture(); let order=request(&mut f,"100",195);
        let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();
        let cash=f.ledger.read(&f.cash,200).unwrap();
        match change {
            "request"=>{request(&mut f,"30",200);},
            "confirmation"=>{
                let raw=serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":"50","value":"100","nav":"2","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();
                let file=f.ledger.archive_fund_confirmation(&order,"same-ms.json".into(),raw,true,200).unwrap();
                let c=f.ledger.prepare_fund_confirmation(&file.id,200).unwrap();
                f.ledger.finish_fund_order_preview(&c,true,200).unwrap();
            },
            _=>{
                let t=f.ledger.prepare_fund_termination(TerminationDraft{order_id:order,kind:TerminationKind::LocalWithdrawal,reason:"independent withdrawal".into(),effective_ms:175,source_file:None},200).unwrap();
                f.ledger.finish_fund_order_preview(&t,true,200).unwrap();
            }
        }
        assert!(f.ledger.confirm_fund_pending_source(&p,true,200).is_err(),"{change}");
        assert!(f.ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,None,201).unwrap().rows.is_empty());
        assert!(f.ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&p.id,201).unwrap().item.is_none());
        let after=f.ledger.read(&f.cash,201).unwrap();
        assert_eq!(serde_json::to_vec(&(&cash.cash_events,&cash.trades)).unwrap(),serde_json::to_vec(&(&after.cash_events,&after.trades)).unwrap());
    }
}
#[test]
fn pending_source_requires_real_mapping_and_exact_original_without_ui_complete_flag() {
    let mut f=fixture(); request(&mut f,"100",195);
    for field in ["account","reference","sha","original","profile","basis","currency","locator","reason","future"] {
        let mut d=f.draft.clone();
        match field {"account"=>d.account=f.cash.clone(),"reference"=>d.account_reference="0".repeat(32),"sha"=>d.original_sha256="0".repeat(64),"original"=>d.original_id="0".repeat(32),"profile"=>d.profile_id="0".repeat(32),"basis"=>d.basis="pending_cash".into(),"currency"=>d.currency="cny".into(),"locator"=>d.locator.clear(),"reason"=>d.mapping_reason.clear(),_=>d.cutoff_ms=Some(191)}
        assert!(f.ledger.prepare_fund_pending_source(d,200).is_err(),"{field}");
    }
    for missing in ["amount","cutoff"] {
        let mut d=f.draft.clone(); if missing=="amount"{d.amount=None}else{d.cutoff_ms=None}
        let p=f.ledger.prepare_fund_pending_source(d,200).unwrap();
        assert!(matches!(&p.comparison.comparison,Reconciliation::Unknown{reason} if reason==&format!("pending_source_{missing}_missing")));
    }
    let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();
    let value=serde_json::to_value(&p).unwrap();
    assert_eq!(value["reviewed_ms"],"200"); assert_eq!(value["comparison"]["known_ms"],"200");
    assert!(value["comparison"]["knowledge_end"].is_string());
    let mut invented=serde_json::to_value(&f.draft).unwrap();invented["complete"]=true.into();
    assert!(serde_json::from_value::<Draft>(invented).is_err());
    let mut numeric=value.clone();numeric["boundary"]["facts"]=9007199254740993_u64.into();
    assert!(serde_json::from_value::<nanfeng_storage::fund_pending_source::Preview>(numeric).is_err());
    let mut changed=p.clone(); changed.comparison.input_fingerprint="0".repeat(64);
    assert!(f.ledger.confirm_fund_pending_source(&changed,true,200).is_err());
    f.ledger.configure_fund_account(FundPlatform::Southern,Some(f.draft.account.clone()),"explicit source account".into(),true,"synthetic update".into(),true,200).unwrap();
    assert!(f.ledger.confirm_fund_pending_source(&p,true,200).is_err());
}
#[test]
fn pending_page_and_same_keys_restore_keep_immutable_receipts_readonly() {
    let mut f=fixture(); request(&mut f,"100",195);
    let mut receipts=std::collections::BTreeMap::new();
    for n in 0..34 {
        let mut d=f.draft.clone();d.locator=format!("review row {n}");
        let p=f.ledger.prepare_fund_pending_source(d,200+n).unwrap();
        let r=f.ledger.confirm_fund_pending_source(&p,true,200+n).unwrap();receipts.insert(r.id.clone(),r);
    }
    let first=f.ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,None,240).unwrap();
    assert_eq!(first.rows.len(),30);let cursor=first.next_before.unwrap();
    let last=f.ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,Some(&cursor),240).unwrap();assert_eq!(last.rows.len(),4);assert!(last.next_before.is_none());
    let mut seen=std::collections::BTreeSet::new();
    for item in first.rows.into_iter().chain(last.rows) {assert!(seen.insert(item.receipt.id.clone()));assert_eq!(item.receipt,receipts[&item.receipt.id]);}
    assert_eq!(seen.len(),34);
    let id=receipts.keys().next().unwrap().clone();
    assert!(f.ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.cash,&id,240).is_err());
    assert!(f.ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,Some(&"0".repeat(32)),240).is_err());
    let backup=f.ledger.backup_finance(&f._root.path().join("backup")).unwrap();
    let code=f.ledger.reveal_recovery(&backup.id).unwrap();let recovered=f._root.path().join("recovered");
    let (pending,preview)=nanfeng_storage::financial_recovery::prepare(&recovered,&f.grant,&std::fs::read(backup.package_path).unwrap(),&code,300).unwrap();
    let (mut copy,workspace)=pending.confirm(&preview.token,&f.grant,f.keys.clone(),301).unwrap();
    assert_eq!(copy.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&id,302).unwrap().item.unwrap().receipt,receipts[&id]);
    assert!(copy.prepare_fund_pending_source(f.draft.clone(),302).is_err());
    let original=f.ledger.prepare_fund_pending_source(f.draft.clone(),302).unwrap();
    assert!(copy.confirm_fund_pending_source(&original,true,302).is_err());
    assert_eq!(copy.read(&f.cash,302).unwrap().view.cash.to_string(),"1000.25");
    drop(copy);
    let mut copy=nanfeng_storage::financial_recovery::open(&recovered,&workspace.id,&f.grant,f.keys.clone(),310).unwrap();
    assert_eq!(copy.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&id,310).unwrap().item.unwrap().receipt,receipts[&id]);
    assert!(copy.prepare_fund_pending_source(f.draft,310).is_err());
}
fn request(f:&mut Fixture, amount:&str, now:i64)->String {
    let p=f.ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:f.statement_id.clone(),kind:FundOrderKind::Subscribe,currency:"CNY".into(),amount:Some(amount.parse().unwrap()),shares:None,order_ms:160,estimate:Some("777".parse().unwrap()),estimate_ms:Some(165),reason:"independent synthetic request".into()},now).unwrap();
    let OrderPreview::Candidate(c)=&p else{panic!("candidate")}; let id=c.order.id.clone();
    f.ledger.finish_fund_order_preview(&p,true,now).unwrap(); id
}
fn assert_difference(v:&Reconciliation, derived:&str, difference:&str) {
    assert_eq!(*v,Reconciliation::Difference{derived:derived.parse().unwrap(),stated:"99.5".parse().unwrap(),difference:difference.parse().unwrap()});
}
#[test]
fn pending_public_current_agreement_detects_conflicts_without_changing_frozen_matched_receipt() {
    let mut f=fixture();request(&mut f,"100",195);
    let mut draft=f.draft.clone();draft.amount=Some("100".parse().unwrap());
    let p=f.ledger.prepare_fund_pending_source(draft.clone(),200).unwrap();
    let receipt=f.ledger.confirm_fund_pending_source(&p,true,200).unwrap();
    assert!(matches!(receipt.frozen.comparison.comparison,Reconciliation::Matched{..}));
    let frozen=serde_json::to_vec(&receipt).unwrap();
    let cash=serde_json::to_vec(&f.ledger.read(&f.cash,200).unwrap().cash_events).unwrap();
    let document=b"Independent conflicting pending request CNY 101, business cutoff 180".to_vec();
    let original=Original{id:"00000000000000000000000000000091".into(),scope:f.ledger.fund_account_original_scope(&draft.profile_id).unwrap(),canonical_source:SourceReference::Archive("conflict.txt".into()),published_ms:180,collected_ms:205,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    f.ledger.archive_fund_account_original(&draft.profile_id,&original,true,206).unwrap();
    draft.original_id=original.id;draft.original_sha256=original.document_sha256;draft.amount=Some("101".parse().unwrap());
    let p=f.ledger.prepare_fund_pending_source(draft,210).unwrap();f.ledger.confirm_fund_pending_source(&p,true,210).unwrap();
    let old=f.ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&receipt.id,209).unwrap().item.unwrap();
    assert_eq!(serde_json::to_value(&old).unwrap()["current_agreement"]["status"],"consistent");
    let item=f.ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&receipt.id,211).unwrap().item.unwrap();
    let value=serde_json::to_value(&item).unwrap();
    assert_eq!(value["current_agreement"]["status"],"conflict");
    assert_eq!(value["current_agreement"]["source_count"],2);
    assert_eq!(value["current_agreement"]["amount_count"],2);
    assert_eq!(value["current_agreement"]["known_ms"],"211");
    assert_eq!(serde_json::to_vec(&item.receipt).unwrap(),frozen);
    assert!(matches!(item.current.comparison,Reconciliation::Matched{..}));
    assert_eq!(f.ledger.fund_order_view(211).unwrap().rows.len(),1);
    assert_eq!(serde_json::to_vec(&f.ledger.read(&f.cash,211).unwrap().cash_events).unwrap(),cash);
}
#[test]
fn pending_distinct_originals_keep_opposing_amounts_independent_without_cash_or_order_resolution() {
    let mut f=fixture();let order=request(&mut f,"100",195);
    let cash=serde_json::to_vec(&f.ledger.read(&f.cash,200).unwrap().cash_events).unwrap();
    let first=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();
    let old=f.ledger.confirm_fund_pending_source(&first,true,200).unwrap();
    let document=b"Independent synthetic source: pending subscription REQUEST CNY 101 at 180.".to_vec();
    let original=Original{id:"00000000000000000000000000000097".into(),scope:f.ledger.fund_account_original_scope(&f.draft.profile_id).unwrap(),canonical_source:SourceReference::Archive("opposing.txt".into()),published_ms:180,collected_ms:205,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    f.ledger.archive_fund_account_original(&f.draft.profile_id,&original,true,206).unwrap();
    let mut second=f.draft.clone();second.original_id=original.id;second.original_sha256=original.document_sha256;second.amount=Some("101".parse().unwrap());second.locator="independent conflicting original row".into();
    let p=f.ledger.prepare_fund_pending_source(second,210).unwrap();
    assert_eq!(p.comparison.comparison,Reconciliation::Difference{derived:"100".parse().unwrap(),stated:"101".parse().unwrap(),difference:"-1".parse().unwrap()});
    assert_eq!(p.comparison.pending_order_ids,vec![order]);
    let r=f.ledger.confirm_fund_pending_source(&p,true,210).unwrap();assert_ne!(r.id,old.id);
    assert_eq!(f.ledger.confirm_fund_pending_source(&p,true,210).unwrap(),r);
    let page=f.ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,None,211).unwrap();
    assert_eq!(page.rows.len(),2);assert_eq!(page.rows[0].receipt,r);assert_eq!(page.rows[1].receipt,old);
    assert_difference(&page.rows[1].current.comparison,"100","0.5");
    assert_eq!(f.ledger.fund_order_view(211).unwrap().rows.len(),1);
    assert_eq!(serde_json::to_vec(&f.ledger.read(&f.cash,211).unwrap().cash_events).unwrap(),cash);
}
fn confirm_source(f:&mut Fixture,draft:Draft,now:i64)->nanfeng_storage::fund_pending_source::Receipt {
    let p=f.ledger.prepare_fund_pending_source(draft,now).unwrap();f.ledger.confirm_fund_pending_source(&p,true,now).unwrap()
}
#[test]
fn pending_agreement_uses_all_pages_and_numeric_equivalence_and_bounded_amount_representatives() {
    let mut f=fixture();request(&mut f,"100",195);
    let mut first_draft=f.draft.clone();first_draft.amount=Some("101".parse().unwrap());let first=confirm_source(&mut f,first_draft,200);
    for n in 0..34 {let mut d=f.draft.clone();d.amount=Some(if n%2==0{"100"}else{"100.00"}.parse().unwrap());d.locator=format!("equivalent source row {n}");confirm_source(&mut f,d,201+n);}
    let page=f.ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,None,240).unwrap();
    assert_eq!(page.rows.len(),30);assert!(page.rows.iter().all(|i|i.receipt.id!=first.id));
    for i in &page.rows {assert_eq!(i.current_agreement.status,"conflict");assert_eq!(i.current_agreement.source_count,35);assert_eq!(i.current_agreement.amount_count,2);assert_eq!(i.current_agreement.amounts.iter().map(|a|a.source_count).sum::<u32>(),35);}
    let fingerprint=page.rows[0].current_agreement.input_fingerprint.clone();
    let next=f.ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,page.next_before.as_deref(),240).unwrap();assert_eq!(next.rows.len(),5);assert!(next.rows.iter().all(|i|i.current_agreement.input_fingerprint==fingerprint));
    for n in 0..31 {let mut d=f.draft.clone();d.amount=Some((200+n).to_string().parse().unwrap());d.locator=format!("independent distinct amount {n}");confirm_source(&mut f,d,241+n);}
    let i=f.ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&first.id,280).unwrap().item.unwrap();
    assert_eq!(i.current_agreement.source_count,66);assert_eq!(i.current_agreement.amount_count,33);assert_eq!(i.current_agreement.amounts.len(),30);assert_eq!(i.current_agreement.omitted_amount_count,3);assert_eq!(i.receipt,first);
    drop(f.ledger);let mut reopened=Ledger::open_identity(&f.parent,f.keys,&f.grant).unwrap();
    let again=reopened.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&first.id,281).unwrap().item.unwrap();assert_eq!(again.current_agreement.input_fingerprint,i.current_agreement.input_fingerprint);assert_eq!(again.receipt,first);
}
#[test]
fn pending_agreement_cross_profile_same_account_but_never_crosses_currency_cutoff_or_unknown_scope() {
    let mut f=fixture();request(&mut f,"100",195);
    let mut draft=f.draft.clone();draft.amount=Some("100".parse().unwrap());let first=confirm_source(&mut f,draft.clone(),200);
    for (n,(currency,cutoff)) in [("USD",Some(180)),("CNY",Some(179)),("CNY",None)].into_iter().enumerate(){let mut d=draft.clone();d.currency=currency.into();d.cutoff_ms=cutoff;d.amount=Some("101".parse().unwrap());confirm_source(&mut f,d,201+n as i64);}
    let i=f.ledger.fund_pending_source_by_id(&draft.profile_id,&draft.account,&first.id,205).unwrap().item.unwrap();assert_eq!(i.current_agreement.status,"consistent");assert_eq!(i.current_agreement.source_count,1);
    let mut equivalent=draft.clone();equivalent.amount=Some("100.00".parse().unwrap());equivalent.locator="equivalent declaration".into();confirm_source(&mut f,equivalent,206);
    let i=f.ledger.fund_pending_source_by_id(&draft.profile_id,&draft.account,&first.id,207).unwrap().item.unwrap();assert_eq!(i.current_agreement.status,"consistent");assert_eq!(i.current_agreement.amount_count,1);assert_eq!(i.current_agreement.source_count,2);
    let mut missing=draft.clone();missing.amount=None;let unknown=confirm_source(&mut f,missing,208);
    let i=f.ledger.fund_pending_source_by_id(&draft.profile_id,&draft.account,&unknown.id,209).unwrap().item.unwrap();assert_eq!(i.current_agreement.status,"unknown");assert_eq!(i.current_agreement.missing_amount_count,1);assert_eq!(i.current_agreement.source_count,3);
    let other=f.ledger.configure_fund_account(FundPlatform::Southern,None,"another genuine FundAccount".into(),true,"independent owned account".into(),true,210).unwrap();assert_ne!(other.account_reference,draft.account);
    let document=b"Another FundAccount pending CNY 888 at cutoff 180".to_vec();
    let other_original=Original{id:"00000000000000000000000000000088".into(),scope:f.ledger.fund_account_original_scope(&other.id).unwrap(),canonical_source:SourceReference::Archive("other-account.txt".into()),published_ms:180,collected_ms:190,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    f.ledger.archive_fund_account_original(&other.id,&other_original,true,210).unwrap();
    let mut other_draft=draft.clone();other_draft.profile_id=other.id.clone();other_draft.account=other.account_reference.clone();other_draft.account_reference=other.account_reference.clone();other_draft.original_id=other_original.id;other_draft.original_sha256=other_original.document_sha256;other_draft.amount=Some("888".parse().unwrap());let other_receipt=confirm_source(&mut f,other_draft,210);
    let other_item=f.ledger.fund_pending_source_by_id(&other.id,&other.account_reference,&other_receipt.id,210).unwrap().item.unwrap();assert_eq!(other_item.current_agreement.status,"consistent");assert_eq!(other_item.current_agreement.source_count,1);
    let isolated=f.ledger.fund_pending_source_by_id(&draft.profile_id,&draft.account,&first.id,210).unwrap().item.unwrap();assert_eq!(isolated.current_agreement.status,"unknown");assert_eq!(isolated.current_agreement.source_count,3);assert_eq!(isolated.current_agreement.amount_count,1);
    let next=f.ledger.configure_fund_account(FundPlatform::Southern,Some(draft.account.clone()),"explicit source account".into(),true,"independent same account version".into(),true,211).unwrap();
    let document=b"New exact same account profile pending CNY 101 cutoff 180".to_vec();
    let original=Original{id:"00000000000000000000000000000090".into(),scope:f.ledger.fund_account_original_scope(&next.id).unwrap(),canonical_source:SourceReference::Archive("same-account-version.txt".into()),published_ms:180,collected_ms:215,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    f.ledger.archive_fund_account_original(&next.id,&original,true,216).unwrap();
    let mut d=draft.clone();d.profile_id=next.id;d.original_id=original.id;d.original_sha256=original.document_sha256;d.amount=Some("101".parse().unwrap());confirm_source(&mut f,d,220);
    let i=f.ledger.fund_pending_source_by_id(&draft.profile_id,&draft.account,&first.id,221).unwrap().item.unwrap();assert_eq!(i.current_agreement.status,"conflict");assert_eq!(i.current_agreement.source_count,4);assert_eq!(i.current_agreement.missing_amount_count,1);assert_eq!(i.current_agreement.amount_count,2);assert_eq!(i.receipt,first);
    assert!(f.ledger.fund_pending_source_by_id(&draft.profile_id,&f.cash,&first.id,221).is_err());
}
#[test]
fn pending_same_account_new_profile_never_zeros_old_requests_and_old_receipts_remain_queryable() {
    let mut f=fixture();request(&mut f,"100",195);
    let old_profile=f.draft.profile_id.clone();let account=f.draft.account.clone();
    let first=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();
    let receipt=f.ledger.confirm_fund_pending_source(&first,true,200).unwrap();
    let next=f.ledger.configure_fund_account(FundPlatform::Southern,Some(account.clone()),"explicit source account".into(),true,"independent revised configuration".into(),true,210).unwrap();
    assert_ne!(next.id,old_profile);assert_eq!(next.account_reference,account);
    let document=b"Synthetic new configuration original: pending subscription request CNY 99.5 at 180".to_vec();
    let original=Original{id:"00000000000000000000000000000098".into(),scope:f.ledger.fund_account_original_scope(&next.id).unwrap(),canonical_source:SourceReference::Archive("new-profile.txt".into()),published_ms:180,collected_ms:215,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    f.ledger.archive_fund_account_original(&next.id,&original,true,216).unwrap();
    let mut draft=f.draft.clone();draft.profile_id=next.id.clone();draft.original_id=original.id;draft.original_sha256=original.document_sha256;
    let preview=f.ledger.prepare_fund_pending_source(draft,220).unwrap();
    assert_eq!(preview.comparison.comparison,Reconciliation::Unknown{reason:"pending_evidence_incomplete".into()});
    let new_receipt=f.ledger.confirm_fund_pending_source(&preview,true,220).unwrap();
    let versions=f.ledger.fund_pending_source_profiles(&account,None,221).unwrap();
    assert_eq!(versions.rows.iter().map(|r|r.profile_id.as_str()).collect::<Vec<_>>(),vec![next.id.as_str(),old_profile.as_str()]);
    assert_eq!(versions.rows[1].configured_ms,100);assert_eq!(versions.rows[1].last_reviewed_ms,200);
    assert_eq!(versions.rows[1].review_count,1);assert!(versions.next_before.is_none());
    let original=f.ledger.fund_pending_source_original(&old_profile,&account,&receipt.id,221).unwrap();assert_eq!(original.id,receipt.frozen.draft.original_id);assert_eq!(bytes_hash(&original.document),receipt.frozen.draft.original_sha256);
    assert!(f.ledger.fund_pending_source_original(&next.id,&account,&receipt.id,221).is_err());
    assert!(f.ledger.fund_pending_source_original(&old_profile,&f.cash,&receipt.id,221).is_err());
    assert!(f.ledger.fund_pending_source_profiles(&f.cash,None,221).is_err());
    assert!(f.ledger.fund_pending_source_profiles(&account,Some(&"0".repeat(32)),221).is_err());
    assert!(f.ledger.fund_pending_source_by_id(&next.id,&account,&receipt.id,221).is_err());
    assert!(f.ledger.fund_pending_source_page(&next.id,&account,Some(&receipt.id),221).is_err());
    drop(f.ledger);
    let mut ledger=Ledger::open_identity(&f.parent,f.keys,&f.grant).unwrap();
    let old=ledger.fund_pending_source_page(&old_profile,&account,None,230).unwrap();assert_eq!(old.rows.len(),1);assert_eq!(old.rows[0].receipt,receipt);assert_difference(&old.rows[0].receipt.frozen.comparison.comparison,"100","0.5");
    assert_eq!(ledger.fund_pending_source_by_id(&old_profile,&account,&receipt.id,230).unwrap().item.unwrap().receipt,receipt);
    let new=ledger.fund_pending_source_page(&next.id,&account,None,230).unwrap();assert_eq!(new.rows.len(),1);assert_eq!(new.rows[0].receipt,new_receipt);assert_eq!(new.rows[0].current.comparison,preview.comparison.comparison);
    assert_eq!(ledger.read(&f.cash,230).unwrap().view.cash.to_string(),"1000.25");
}
#[test]
fn pending_late_early_business_confirmation_keeps_35_receipts_across_pages_and_reopen() {
    let mut f=fixture();let order=request(&mut f,"100",195);
    let mut expected=std::collections::BTreeMap::new();
    for n in 0..35 {
        let mut draft=f.draft.clone();draft.locator=format!("independent review {n} of early business cutoff");
        let preview=f.ledger.prepare_fund_pending_source(draft,200+n).unwrap();
        assert_difference(&preview.comparison.comparison,"100","0.5");
        let receipt=f.ledger.confirm_fund_pending_source(&preview,true,200+n).unwrap();expected.insert(receipt.id.clone(),receipt);
    }
    let raw=serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":"50","value":"100","nav":"2","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();
    let file=f.ledger.archive_fund_confirmation(&order,"late-after-35.json".into(),raw,true,250).unwrap();
    let late=f.ledger.prepare_fund_confirmation(&file.id,250).unwrap();f.ledger.finish_fund_order_preview(&late,true,250).unwrap();
    drop(f.ledger);
    let mut ledger=Ledger::open_identity(&f.parent,f.keys,&f.grant).unwrap();
    let first=ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,None,260).unwrap();assert_eq!(first.rows.len(),30);
    let last=ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,first.next_before.as_deref(),260).unwrap();assert_eq!(last.rows.len(),5);assert!(last.next_before.is_none());
    let mut seen=std::collections::BTreeSet::new();
    for item in first.rows.into_iter().chain(last.rows){
        assert!(seen.insert(item.receipt.id.clone()));assert_eq!(item.receipt,expected[&item.receipt.id]);
        assert_difference(&item.receipt.frozen.comparison.comparison,"100","0.5");assert_difference(&item.current.comparison,"0","-99.5");
        assert!(item.current.knowledge_end>item.receipt.frozen.comparison.knowledge_end);
    }
    assert_eq!(seen.len(),35);
    // Current comparison cannot consume a prefix containing facts published after a caller's old knowledge time.
    assert!(ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,None,210).is_err());
    assert_eq!(ledger.read(&f.cash,260).unwrap().view.cash.to_string(),"1000.25");
}
#[test]
fn pending_profiles_34_versions_page_by_immutable_configuration_order_despite_later_review() {
    let mut f=fixture();let mut ids=vec![];
    let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();f.ledger.confirm_fund_pending_source(&p,true,200).unwrap();ids.push(f.draft.profile_id.clone());
    let mut latest=f.draft.clone();
    for n in 0..33 {
        let now=210+n*3;
        let profile=f.ledger.configure_fund_account(FundPlatform::Southern,Some(f.draft.account.clone()),"explicit source account".into(),true,format!("synthetic profile version {n}"),true,now).unwrap();
        let document=format!("Synthetic version {n}, pending requested amount 99.5 at early cutoff 180").into_bytes();
        let original=Original{id:format!("{:032x}",1000+n),scope:f.ledger.fund_account_original_scope(&profile.id).unwrap(),canonical_source:SourceReference::Archive(format!("version-{n}.txt")),published_ms:180,collected_ms:now,document_sha256:bytes_hash(&document),document,archive_extraction:None};
        f.ledger.archive_fund_account_original(&profile.id,&original,true,now).unwrap();
        latest=f.draft.clone();latest.profile_id=profile.id.clone();latest.original_id=original.id;latest.original_sha256=original.document_sha256;
        let p=f.ledger.prepare_fund_pending_source(latest.clone(),now+1).unwrap();f.ledger.confirm_fund_pending_source(&p,true,now+1).unwrap();ids.push(profile.id);
    }
    let first=f.ledger.fund_pending_source_profiles(&f.draft.account,None,400).unwrap();assert_eq!(first.rows.len(),30);let cursor=first.next_before.clone().unwrap();
    latest.locator="later review of early business cutoff".into();let p=f.ledger.prepare_fund_pending_source(latest,400).unwrap();f.ledger.confirm_fund_pending_source(&p,true,400).unwrap();
    let last=f.ledger.fund_pending_source_profiles(&f.draft.account,Some(&cursor),401).unwrap();assert_eq!(last.rows.len(),4);assert!(last.next_before.is_none());
    let actual=first.rows.iter().chain(&last.rows).map(|r|r.profile_id.clone()).collect::<Vec<_>>();ids.reverse();assert_eq!(actual,ids);
    let repeated=f.ledger.fund_pending_source_profiles(&f.draft.account,Some(&cursor),401).unwrap();assert_eq!(serde_json::to_value(repeated).unwrap(),serde_json::to_value(&last).unwrap());
    let back=f.ledger.fund_pending_source_profiles(&f.draft.account,None,401).unwrap();assert_eq!(back.next_before,Some(cursor));assert_eq!(back.rows[0].review_count,2);assert_eq!(back.rows[0].last_reviewed_ms,400);
    assert_eq!(f.ledger.fund_pending_source_profiles(&f.draft.account,None,200).unwrap().rows.len(),1);
    let stale=f.ledger.prepare_fund_pending_source(f.draft.clone(),401);assert!(stale.is_err(),"old-profile late write is forbidden by current_scope");
    drop(f.ledger);let mut ledger=Ledger::open_identity(&f.parent,f.keys,&f.grant).unwrap();
    assert_eq!(serde_json::to_value(ledger.fund_pending_source_profiles(&f.draft.account,back.next_before.as_deref(),402).unwrap()).unwrap(),serde_json::to_value(last).unwrap());
}
#[test]
fn pending_unreceipted_canonical_order_is_unknown_and_cannot_rewrite_frozen_history() {
    let mut f=fixture();request(&mut f,"100",195);
    let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();
    let receipt=f.ledger.confirm_fund_pending_source(&p,true,200).unwrap();
    let mut d=f.draft.clone();d.locator="unconfirmed second review".into();
    let stale=f.ledger.prepare_fund_pending_source(d,200).unwrap();
    let mut external=f.ledger.fund_order_view(200).unwrap().rows[0].candidate.order.clone();
    external.id="00000000000000000000000000000095".into();external.source="synthetic-independent-order".into();
    external.source_dedup=external.id.clone();external.requested_amount=Some("30".parse().unwrap());
    drop(f.ledger);
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&f.parent.join(&f.owner_key),f.keys.clone()).unwrap();
    nanfeng_storage::fund_orders::save_order(vault.database(),&external).unwrap();drop(vault);
    let mut ledger=Ledger::open_identity(&f.parent,f.keys,&f.grant).unwrap();
    assert!(ledger.confirm_fund_pending_source(&stale,true,200).is_err());
    let current=ledger.prepare_fund_pending_source(f.draft.clone(),201).unwrap();
    assert_eq!(current.comparison.comparison,Reconciliation::Unknown{reason:"pending_evidence_incomplete".into()});
    let item=ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&receipt.id,201).unwrap().item.unwrap();
    assert_eq!(item.receipt,receipt);assert_difference(&item.receipt.frozen.comparison.comparison,"100","0.5");
    assert_eq!(item.current.comparison,current.comparison.comparison);
    assert_eq!(ledger.read(&f.cash,201).unwrap().view.cash.to_string(),"1000.25");
}
#[test]
fn pending_rehashed_math_or_input_fingerprint_tampering_is_rejected_on_read_and_backup() {
    for field in ["comparison","fingerprint"] {
        let mut f=fixture();request(&mut f,"100",195);
        let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();
        let receipt=f.ledger.confirm_fund_pending_source(&p,true,200).unwrap();
        let before=serde_json::to_vec(&f.ledger.read(&f.cash,201).unwrap().cash_events).unwrap();
        let mut forged=p;
        if field=="comparison"{forged.comparison.comparison=Reconciliation::Matched{derived:"99.5".parse().unwrap()};}
        else{forged.facts_fingerprint="0".repeat(64);}
        forged.id=bytes_hash(&serde_json::to_vec(&(&forged.owner,&forged.draft,forged.reviewed_ms,&forged.boundary,&forged.facts_fingerprint,&forged.profile_fingerprint,&forged.comparison)).unwrap())[..32].into();
        let mut bad=receipt.clone();bad.id=forged.id.clone();bad.frozen=forged;
        let body=serde_json::to_vec(&bad).unwrap();drop(f.ledger);
        let mut vault=nanfeng_storage::managed::ManagedVault::open(&f.parent.join(&f.owner_key),f.keys.clone()).unwrap();
        vault.database().write(|tx|{
            tx.execute_batch("DROP TRIGGER pending_reviews_no_update")?;
            tx.execute("UPDATE fund_pending_source_reviews SET id=?1,body=?2,sha256=?3 WHERE id=?4",rusqlite::params![bad.id,body,bytes_hash(&body),receipt.id])?;
            tx.execute_batch("CREATE TRIGGER pending_reviews_no_update BEFORE UPDATE ON fund_pending_source_reviews BEGIN SELECT RAISE(ABORT,'immutable pending source'); END;")?;Ok(())
        }).unwrap();drop(vault);
        for _ in 0..2 {
            let mut ledger=Ledger::open_identity(&f.parent,f.keys.clone(),&f.grant).unwrap();
            assert!(ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,None,210).is_err(),"{field}");
            assert!(ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&bad.id,210).is_err(),"{field}");
            assert!(ledger.backup_finance(&f._root.path().join(format!("bad-{field}"))).is_err(),"{field}");
            assert_eq!(serde_json::to_vec(&ledger.read(&f.cash,210).unwrap().cash_events).unwrap(),before);
        }
    }
}
#[test]
fn pending_history_freezes_real_prefix_and_late_confirmation_without_cash_posting() {
    let mut f=fixture(); let order=request(&mut f,"100",195);
    let before=f.ledger.read(&f.cash,200).unwrap();
    let p=f.ledger.prepare_fund_pending_source(f.draft.clone(),200).unwrap();
    assert_difference(&p.comparison.comparison,"100","0.5");
    assert_eq!(p.comparison.pending_order_ids,vec![order.clone()]);
    assert!(f.ledger.confirm_fund_pending_source(&p,false,200).is_err());
    assert!(f.ledger.fund_pending_source_page(&f.draft.profile_id,&f.draft.account,None,200).unwrap().rows.is_empty());
    let receipt=f.ledger.confirm_fund_pending_source(&p,true,200).unwrap();
    assert_eq!(f.ledger.confirm_fund_pending_source(&p,true,200).unwrap(),receipt);
    let raw=serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":"50","value":"100","nav":"2","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();
    let file=f.ledger.archive_fund_confirmation(&order,"late.json".into(),raw,true,200).unwrap();
    let late=f.ledger.prepare_fund_confirmation(&file.id,200).unwrap();
    f.ledger.finish_fund_order_preview(&late,true,200).unwrap();
    let item=f.ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&receipt.id,201).unwrap().item.unwrap();
    assert_eq!(item.receipt,receipt); assert_eq!(item.receipt.frozen,p);
    assert_difference(&item.current.comparison,"0","-99.5");
    assert_ne!(item.current.input_fingerprint,p.comparison.input_fingerprint);
    assert!(item.current.knowledge_end>p.comparison.knowledge_end);
    let after=f.ledger.read(&f.cash,201).unwrap();
    assert_eq!(serde_json::to_vec(&(&before.cash_events,&before.trades,&before.view.cash)).unwrap(),serde_json::to_vec(&(&after.cash_events,&after.trades,&after.view.cash)).unwrap());
    drop(f.ledger);
    let mut ledger=Ledger::open_identity(&f.parent,f.keys,&f.grant).unwrap();
    let reopened=ledger.fund_pending_source_by_id(&f.draft.profile_id,&f.draft.account,&receipt.id,201).unwrap().item.unwrap();
    assert_eq!(reopened.receipt,receipt); assert_difference(&reopened.current.comparison,"0","-99.5");
}
