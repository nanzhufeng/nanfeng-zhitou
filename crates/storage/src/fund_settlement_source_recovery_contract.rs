//! Package authentication is tested separately from financial semantics.
use super::*;
use std::{sync::{Arc,Mutex},collections::HashMap};
use crate::{credentials::{KeyId,CredentialError},vault::DatabaseKey,identity_workspace::{IdentityCache,Profile,LocalGrant,ADAPTER},managed::ManagedVault,recovery::{BackupPolicy,VerifiedBackup},fund_account_originals::Original,identity_fund_orders::{Draft as OrderDraft,Preview as OrderPreview,TerminationDraft},fund_settlements::{Draft as CashDraft,Choice},ledger_workflow::Input};
use nanfeng_core::{auth::AuthenticatedSession,fund_platforms::FundPlatform,fund_orders::{FundOrderKind,TerminationKind},research::SourceReference,cash_reconciliation::Reconciliation};
#[derive(Default)]
struct Keys(Mutex<HashMap<String,[u8;32]>>);
impl KeyRepository for Keys {
    fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{let mut keys=self.0.lock().unwrap();if keys.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists)}let mut bytes=[0;32];getrandom::fill(&mut bytes).unwrap();keys.insert(id.to_string(),bytes);Ok(DatabaseKey::from_bytes(bytes))}
    fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{self.0.lock().unwrap().get(&id.to_string()).copied().map(DatabaseKey::from_bytes).ok_or(CredentialError::Missing)}
}
struct Fixture {root:tempfile::TempDir,keys:Arc<Keys>,parent:std::path::PathBuf,owner:Profile,grant:LocalGrant,ledger:Ledger<Keys>,draft:Draft,statement:String,cash:String}
fn fixture()->Fixture {
    let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
    let owner=Profile{authority:"a".repeat(32),user_id:"1".repeat(32),username:"synthetic".into(),email:"fixture@example.test".into(),device_id:"d".repeat(32),device_label:"isolated".into(),verified_ms:100,expires_ms:200};
    let session=AuthenticatedSession::new(owner.user_id.clone(),ADAPTER.into(),owner.device_id.clone(),100).unwrap();let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&owner,"synthetic",&session).unwrap();
    let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let a=ledger.preview_mapped(Input::Account{label:"synthetic CNY cash".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic independent opening".into()},10,Some("CNY".into()),None).unwrap();let cash=ledger.confirm(&a.token,11).unwrap().result.account.id;
    let profile=ledger.configure_fund_account(FundPlatform::Southern,None,"synthetic".into(),true,"isolated".into(),true,100).unwrap();
    let raw=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"ACTUAL001","currency":"CNY","scope":"single_fund_position","shares":"20","nav":"10","book_cost":"175","cost_basis":"remaining_book_cost","as_of_ms":120,"nav_date_ms":120,"disclosure_date_ms":130,"status":"confirmed","source":"synthetic statement"})).unwrap();
    let file=ledger.archive_fund(&profile.id,"statement.json".into(),raw,true,140).unwrap();ledger.confirm_fund(&file.id,&file.raw_sha256,true,150).unwrap();
    let p=ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:file.id.clone(),kind:FundOrderKind::Redeem,currency:"CNY".into(),amount:None,shares:Some("10".parse().unwrap()),order_ms:160,estimate:None,estimate_ms:None,reason:"independent request".into()},170).unwrap();let OrderPreview::Candidate(c)=&p else{panic!("candidate")};let order=c.order.clone();ledger.finish_fund_order_preview(&p,true,170).unwrap();
    let raw=serde_json::to_vec(&serde_json::json!({"order_id":order.id,"shares":"10","value":"100","nav":"10","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();let confirmation=ledger.archive_fund_confirmation(&order.id,"confirmed.json".into(),raw,true,177).unwrap();let p=ledger.prepare_fund_confirmation(&confirmation.id,178).unwrap();ledger.finish_fund_order_preview(&p,true,178).unwrap();
    let rows=ledger.fund_order_view(179).unwrap();let confirmation=rows.rows.iter().find(|r|r.candidate.order.id==order.id).unwrap().confirmation.as_ref().unwrap().confirmation.clone();
    let wire=nanfeng_core::fund_settlements::SettlementWire{order_id:order.id.clone(),confirmation_id:confirmation.id,order_source_fingerprint:order.source_fingerprint,confirmation_evidence_fingerprint:confirmation.evidence_fingerprint,currency:"CNY".into(),source:"synthetic-bank".into(),source_ref:"first40".into(),status:"settled".into(),settlement_ms:Some(180),actual_amount:Some("40".parse().unwrap()),fee_amount:None,split:Some(nanfeng_core::fund_settlements::SettlementSplit{part_index:1,part_count:2,total_actual_amount:"98".parse().unwrap(),total_fee_amount:None}),merge:None};
    let archived=ledger.archive_fund_settlement(&order.id,"cash.json".into(),bytes(&wire).unwrap(),true,181).unwrap();let p=ledger.prepare_fund_settlement(CashDraft{file_id:archived.id,cash_account:cash.clone(),choice:Choice::Create{business_order:20,order_domain:"actual-recovery".into()},reason:"synthetic audited cash".into()},182).unwrap();ledger.finish_fund_settlement(&p,true,182).unwrap();
    let document=b"Synthetic independent original actual cash CNY 40 at 180".to_vec();let original=Original{id:"9".repeat(32),scope:ledger.fund_account_original_scope(&profile.id).unwrap(),canonical_source:SourceReference::Archive("actual.txt".into()),published_ms:181,collected_ms:190,document_sha256:bytes_hash(&document),document,archive_extraction:None};ledger.archive_fund_account_original(&profile.id,&original,true,191).unwrap();
    let draft=Draft{profile_id:profile.id,account:profile.account_reference.clone(),account_reference:profile.account_reference,original_id:original.id,original_sha256:original.document_sha256,cash_account:cash.clone(),currency:"CNY".into(),cash_event_id:p.id,basis:core::BASIS.into(),amount:Some("40".parse().unwrap()),cutoff_ms:Some(180),locator:"actual cash row".into(),mapping_reason:"exact independently mapped cash".into()};
    Fixture{root,keys,parent,owner,grant,ledger,draft,statement:file.id,cash}
}
fn add_same_ms_facts(f:&mut Fixture) {
    for confirmed in [true,false] {
        let p=f.ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:f.statement.clone(),kind:FundOrderKind::Subscribe,currency:"CNY".into(),amount:Some(if confirmed{"30"}else{"50"}.parse().unwrap()),shares:None,order_ms:160,estimate:None,estimate_ms:None,reason:"same millisecond supplementary request".into()},200).unwrap();let OrderPreview::Candidate(c)=&p else{panic!("candidate")};let order=c.order.id.clone();f.ledger.finish_fund_order_preview(&p,true,200).unwrap();
        let p=if confirmed {let raw=serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":"3","value":"30","nav":"10","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();let file=f.ledger.archive_fund_confirmation(&order,"supplement.json".into(),raw,true,200).unwrap();f.ledger.prepare_fund_confirmation(&file.id,200).unwrap()}else{f.ledger.prepare_fund_termination(TerminationDraft{order_id:order,kind:TerminationKind::LocalWithdrawal,reason:"synthetic withdrawal".into(),effective_ms:175,source_file:None},200).unwrap()};f.ledger.finish_fund_order_preview(&p,true,200).unwrap();
    }
    let old=f.ledger.fund_settlement_view().unwrap().receipts[0].receipt.clone();let mut wire=old.preview.file.wire.unwrap();wire.source_ref="second58".into();wire.actual_amount=Some("58".parse().unwrap());wire.settlement_ms=Some(181);wire.split.as_mut().unwrap().part_index=2;
    let file=f.ledger.archive_fund_settlement(&wire.order_id,"second.json".into(),bytes(&wire).unwrap(),true,200).unwrap();let p=f.ledger.prepare_fund_settlement(CashDraft{file_id:file.id,cash_account:f.cash.clone(),choice:Choice::Create{business_order:20,order_domain:"second-recovery-leg".into()},reason:"independent second actual leg".into()},200).unwrap();f.ledger.finish_fund_settlement(&p,true,200).unwrap();
}
fn replace(vault:&mut ManagedVault<Keys>,r:&Receipt,forged:&Receipt,replace_capsule:bool) {
    let body=bytes(forged).unwrap();
    vault.database().write(|tx|{tx.execute_batch("DROP TRIGGER actual_reviews_no_update")?;let capsule:Vec<u8>=if replace_capsule{publication(&forged.frozen).unwrap()}else{tx.query_row("SELECT publication FROM fund_settlement_source_reviews WHERE id=?1",[&r.id],|r|r.get(0))?};tx.execute("UPDATE fund_settlement_source_reviews SET id=?1,body=?2,sha256=?3,publication=?4 WHERE id=?5",params![forged.id,body,bytes_hash(&body),capsule,r.id])?;tx.execute_batch("CREATE TRIGGER actual_reviews_no_update BEFORE UPDATE ON fund_settlement_source_reviews BEGIN SELECT RAISE(ABORT,'immutable actual source'); END;")?;Ok(())}).unwrap();
}
fn authenticated_restore(root:&std::path::Path,grant:&LocalGrant,vault:&mut ManagedVault<Keys>)->Result<(),String> {
    let catalog=crate::ledger_workflow::financial_migrations();let policy=BackupPolicy{data_version:1,algorithm_version:1,catalog:&catalog};let package=root.join("authenticated.nfz");let (manifest,code)=vault.create_recovery_backup(&package,&policy).unwrap();let verified=VerifiedBackup::open(&package,&code,&policy).unwrap();assert_eq!(verified.manifest(),&manifest);drop(verified);println!("VerifiedBackup authentication succeeded before financial semantics");
    let target=root.join("recovered");std::fs::create_dir(&target).unwrap();std::fs::write(target.join("sentinel.txt"),b"preserve destination").unwrap();let raw=std::fs::read(package).unwrap();let result=crate::financial_recovery::prepare(&target,grant,&raw,&code.expose(),300).map(|_|());
    if result.is_err(){assert!(crate::financial_recovery::list(&target).unwrap().is_empty());assert_eq!(std::fs::read_dir(&target).unwrap().count(),1);}
    assert_eq!(std::fs::read(target.join("sentinel.txt")).unwrap(),b"preserve destination");result
}
#[test]
fn actual_authenticated_rehashed_comparison_and_seven_prefixes_reject_restore() {
    for field in ["comparison","facts","orders","confirmations","terminations","settlements","cash_records","aliases"] {
        let mut f=fixture();let early=f.ledger.prepare_fund_settlement_source(f.draft.clone(),200).unwrap();add_same_ms_facts(&mut f);let p=f.ledger.prepare_fund_settlement_source(f.draft.clone(),200).unwrap();let r=f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap();let before=bytes(&f.ledger.read(&f.cash,201).unwrap().cash_events).unwrap();
        // Respect ManagedVault's exclusive process lock before synthetic forging.
        drop(f.ledger);
        let mut vault=ManagedVault::open(&f.parent.join(f.owner.key()),f.keys.clone()).unwrap();let mut forged=r.clone();
        if field=="comparison" {forged.frozen.comparison.comparison=Reconciliation::Matched{derived:"999".parse().unwrap()};}else{let mut b=p.boundary.clone();match field{"facts"=>b.orders.facts=early.boundary.orders.facts,"orders"=>b.orders.orders=early.boundary.orders.orders,"confirmations"=>b.orders.confirmations=early.boundary.orders.confirmations,"terminations"=>b.orders.terminations=early.boundary.orders.terminations,"settlements"=>b.settlements=early.boundary.settlements,"cash_records"=>b.cash_records=early.boundary.cash_records,_=>b.aliases=early.boundary.aliases};assert_ne!(b,p.boundary,"fixture must advance {field}");forged.frozen=vault.database().read(|cn|Ok(prepare(cn,&p.owner,p.draft.clone(),200,false,b))).unwrap().unwrap();}
        forged.frozen.id=preview_id(&forged.frozen).unwrap();forged.id=forged.frozen.id.clone();replace(&mut vault,&r,&forged,false);
        assert!(authenticated_restore(f.root.path(),&f.grant,&mut vault).is_err(),"authenticated {field} must fail domain semantics");drop(vault);
        let mut ledger=Ledger::open_identity(&f.parent,f.keys.clone(),&f.grant).unwrap();assert!(ledger.fund_settlement_source_by_id(&p.draft.profile_id,&p.draft.account,&forged.id,301).is_err());assert!(ledger.backup_finance(&f.root.path().join("domain-backup")).is_err());assert_eq!(bytes(&ledger.read(&f.cash,301).unwrap().cash_events).unwrap(),before);
    }
}
#[test]
fn actual_same_ms_self_consistent_authenticated_rewrite_is_not_provenance() {
    let mut f=fixture();let early=f.ledger.prepare_fund_settlement_source(f.draft.clone(),200).unwrap();add_same_ms_facts(&mut f);let p=f.ledger.prepare_fund_settlement_source(f.draft.clone(),200).unwrap();let r=f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap();assert_ne!(early.boundary,p.boundary);
    drop(f.ledger);let mut vault=ManagedVault::open(&f.parent.join(f.owner.key()),f.keys.clone()).unwrap();let mut forged=r.clone();forged.frozen=early;forged.id=forged.frozen.id.clone();replace(&mut vault,&r,&forged,true);
    // Threat-boundary observation, NOT a successful malicious-restore rejection.
    // A party able to rewrite/re-authenticate the DB can replace both local copies.
    // The rejection experiment is preserved in the public-red log and ADR.
    assert!(authenticated_restore(f.root.path(),&f.grant,&mut vault).is_ok(),"local evidence alone cannot prove the original same-ms publication");
    assert_ne!(forged,r);assert_eq!(vault.database().read(|cn|Ok(records(cn,&p.owner))).unwrap().unwrap(),vec![forged]);
}
