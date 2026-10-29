//! Authenticated malicious recovery packages must also pass financial semantics.
use super::*;
use std::{sync::{Arc,Mutex},collections::HashMap};
use crate::{credentials::{KeyId,CredentialError},vault::DatabaseKey,identity_workspace::{IdentityCache,Profile,ADAPTER},managed::ManagedVault,recovery::{BackupPolicy,VerifiedBackup},fund_account_originals::Original,identity_fund_orders::{Draft as OrderDraft,Preview as OrderPreview,TerminationDraft}};
use nanfeng_core::{auth::AuthenticatedSession,fund_platforms::FundPlatform,fund_orders::{FundOrderKind,TerminationKind},research::SourceReference};
#[derive(Default)]
struct Keys(Mutex<HashMap<String,[u8;32]>>);
impl KeyRepository for Keys {
    fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{let mut keys=self.0.lock().unwrap();if keys.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists)}let mut bytes=[0;32];getrandom::fill(&mut bytes).unwrap();keys.insert(id.to_string(),bytes);Ok(DatabaseKey::from_bytes(bytes))}
    fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{self.0.lock().unwrap().get(&id.to_string()).copied().map(DatabaseKey::from_bytes).ok_or(CredentialError::Missing)}
}
#[test]
fn redemption_authenticated_rehashed_comparison_and_truncated_four_prefixes_reject_restore() {
    for field in ["comparison","facts","orders","confirmations","terminations"] {
        let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
        let owner=Profile{authority:"a".repeat(32),user_id:"1".repeat(32),username:"synthetic".into(),email:"fixture@example.test".into(),device_id:"d".repeat(32),device_label:"isolated".into(),verified_ms:100,expires_ms:200};
        let session=AuthenticatedSession::new(owner.user_id.clone(),ADAPTER.into(),owner.device_id.clone(),100).unwrap();let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&owner,"synthetic",&session).unwrap();
        let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
        let a=ledger.preview(crate::ledger_workflow::Input::Account{label:"sentinel".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic".into()},10).unwrap();let cash=ledger.confirm(&a.token,11).unwrap().result.account.id;
        let profile=ledger.configure_fund_account(FundPlatform::Southern,None,"synthetic".into(),true,"isolated".into(),true,100).unwrap();
        let raw=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"REDEEM001","currency":"CNY","scope":"single_fund_position","shares":"20","nav":"2","book_cost":"35","cost_basis":"remaining_book_cost","as_of_ms":120,"nav_date_ms":120,"disclosure_date_ms":130,"status":"confirmed","source":"synthetic statement"})).unwrap();
        let file=ledger.archive_fund(&profile.id,"synthetic.json".into(),raw,true,140).unwrap();ledger.confirm_fund(&file.id,&file.raw_sha256,true,150).unwrap();
        let document=b"Synthetic original pending redemption request 12.25 shares cutoff 180".to_vec();let original=Original{id:"9".repeat(32),scope:ledger.fund_account_original_scope(&profile.id).unwrap(),canonical_source:SourceReference::Archive("redemption.txt".into()),published_ms:180,collected_ms:190,document_sha256:bytes_hash(&document),document,archive_extraction:None};ledger.archive_fund_account_original(&profile.id,&original,true,191).unwrap();
        let request=ledger.prepare_fund_order(OrderDraft{distribution_ref:None,corrects:None,statement_id:file.id.clone(),kind:FundOrderKind::Redeem,currency:"CNY".into(),amount:None,shares:Some("12.5".parse().unwrap()),order_ms:160,estimate:None,estimate_ms:None,reason:"independent request".into()},195).unwrap();let OrderPreview::Candidate(c)=&request else{panic!("candidate")};let order=c.order.id.clone();ledger.finish_fund_order_preview(&request,true,195).unwrap();
        if field=="confirmations" {let raw=serde_json::to_vec(&serde_json::json!({"order_id":order,"shares":"12.5","value":"25","nav":"2","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();let file=ledger.archive_fund_confirmation(&order,"confirmation.json".into(),raw,true,196).unwrap();let p=ledger.prepare_fund_confirmation(&file.id,197).unwrap();ledger.finish_fund_order_preview(&p,true,197).unwrap();}
        if field=="terminations" {let p=ledger.prepare_fund_termination(TerminationDraft{order_id:order,kind:TerminationKind::LocalWithdrawal,reason:"synthetic withdrawal".into(),effective_ms:175,source_file:None},197).unwrap();ledger.finish_fund_order_preview(&p,true,197).unwrap();}
        let d=Draft{statement_id:file.id,profile_id:profile.id,account:profile.account_reference.clone(),account_reference:profile.account_reference,original_id:original.id,original_sha256:original.document_sha256,currency:"CNY".into(),shares:Some("12.25".parse().unwrap()),cutoff_ms:Some(180),basis:core::BASIS.into(),unit:core::UNIT.into(),locator:"synthetic shares row".into(),mapping_reason:"exact owned statement and original mapping".into()};
        let p=ledger.prepare_fund_pending_redemption_source(d,200).unwrap();let r=ledger.confirm_fund_pending_redemption_source(&p,true,200).unwrap();let before=serde_json::to_vec(&ledger.read(&cash,201).unwrap().cash_events).unwrap();drop(ledger);
        let mut vault=ManagedVault::open(&parent.join(owner.key()),keys.clone()).unwrap();let mut forged=r.clone();
        if field=="comparison" {forged.frozen.comparison.comparison=nanfeng_core::cash_reconciliation::Reconciliation::Matched{derived:"12.25".parse().unwrap()};}
        else {
            let mut boundary=p.boundary.clone();match field{"facts"=>boundary.facts=0,"orders"=>boundary.orders=0,"confirmations"=>boundary.confirmations=0,_=>boundary.terminations=0}
            // Generate truthful hashes and core comparison for the truncated set.
            // Restoration must reject the omitted already-known facts, not just bad hashes.
            forged.frozen=vault.database().read(|cn|Ok(prepare(cn,&p.owner,p.draft.clone(),p.reviewed_ms,false,boundary))).unwrap().unwrap();
        }
        forged.frozen.id=id(&forged.frozen).unwrap();forged.id=forged.frozen.id.clone();let body=serde_json::to_vec(&forged).unwrap();
        vault.database().write(|tx|{tx.execute_batch("DROP TRIGGER redemption_reviews_no_update")?;tx.execute("UPDATE fund_pending_redemption_source_reviews SET id=?1,body=?2,sha256=?3 WHERE id=?4",params![forged.id,body,bytes_hash(&body),r.id])?;tx.execute_batch("CREATE TRIGGER redemption_reviews_no_update BEFORE UPDATE ON fund_pending_redemption_source_reviews BEGIN SELECT RAISE(ABORT,'immutable redemption source'); END;")?;Ok(())}).unwrap();
        let catalog=crate::ledger_workflow::financial_migrations();let policy=BackupPolicy{data_version:1,algorithm_version:1,catalog:&catalog};let package=root.path().join("authenticated-malicious.nfz");let (manifest,code)=vault.create_recovery_backup(&package,&policy).unwrap();drop(vault);
        let verified=VerifiedBackup::open(&package,&code,&policy).unwrap();assert_eq!(verified.manifest(),&manifest);drop(verified);
        let target=root.path().join("recovered");std::fs::create_dir(&target).unwrap();std::fs::write(target.join("sentinel.txt"),b"preserve destination").unwrap();let raw=std::fs::read(package).unwrap();
        assert!(crate::financial_recovery::prepare(&target,&grant,&raw,&code.expose(),300).is_err(),"{field}");assert!(crate::financial_recovery::list(&target).unwrap().is_empty());assert_eq!(std::fs::read(target.join("sentinel.txt")).unwrap(),b"preserve destination");assert_eq!(std::fs::read_dir(&target).unwrap().count(),1);
        let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert!(ledger.fund_pending_redemption_source_by_id(&p.draft.profile_id,&p.draft.account,&forged.id,301).is_err(),"{field}");assert!(ledger.backup_finance(&root.path().join("reject-domain-backup")).is_err(),"{field}");assert_eq!(serde_json::to_vec(&ledger.read(&cash,301).unwrap().cash_events).unwrap(),before);
    }
}
