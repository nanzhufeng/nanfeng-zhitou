//! Malicious-but-authenticated packages differ from truncated/corrupt bytes.
use super::*;
use std::{sync::{Arc,Mutex},collections::HashMap};
use crate::{credentials::{KeyId,CredentialError},vault::DatabaseKey,identity_workspace::{IdentityCache,Profile,ADAPTER},managed::ManagedVault,recovery::{BackupPolicy,VerifiedBackup},fund_account_originals::Original};
use nanfeng_core::{auth::AuthenticatedSession,fund_platforms::FundPlatform,research::SourceReference};
#[derive(Default)]
struct Keys(Mutex<HashMap<String,[u8;32]>>);
impl KeyRepository for Keys {
    fn create_random(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{
        let mut keys=self.0.lock().unwrap();if keys.contains_key(&id.to_string()){return Err(CredentialError::AlreadyExists)}
        let mut bytes=[0;32];getrandom::fill(&mut bytes).unwrap();keys.insert(id.to_string(),bytes);Ok(DatabaseKey::from_bytes(bytes))
    }
    fn load(&self,id:&KeyId)->Result<DatabaseKey,CredentialError>{self.0.lock().unwrap().get(&id.to_string()).copied().map(DatabaseKey::from_bytes).ok_or(CredentialError::Missing)}
}
#[test]
fn pending_authenticated_malicious_package_passes_crypto_but_fails_semantic_restore_without_publication(){
    for field in ["comparison","facts_fingerprint","choice_amount","choice_sources","choice_fingerprint","choice_prefix","choice_profiles","choice_facts","choice_orders","choice_confirmations","choice_terminations"] {
        let root=tempfile::tempdir().unwrap();let keys=Arc::new(Keys::default());
        let owner=Profile{authority:"a".repeat(32),user_id:"1".repeat(32),username:"synthetic".into(),email:"fixture@example.test".into(),device_id:"d".repeat(32),device_label:"isolated".into(),verified_ms:100,expires_ms:200};
        let session=AuthenticatedSession::new(owner.user_id.clone(),ADAPTER.into(),owner.device_id.clone(),100).unwrap();
        let mut cache=IdentityCache::open(&root.path().join("cache"),keys.clone()).unwrap();let grant=cache.save_verified(&owner,"synthetic",&session).unwrap();
        let parent=root.path().join("finance");std::fs::create_dir(&parent).unwrap();
        let mut ledger=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
        let a=ledger.preview(crate::ledger_workflow::Input::Account{label:"sentinel".into(),opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic".into()},10).unwrap();let cash=ledger.confirm(&a.token,11).unwrap().result.account.id;
        let profile=ledger.configure_fund_account(FundPlatform::Southern,None,"synthetic".into(),true,"isolated malicious package contract".into(),true,100).unwrap();
        let document=b"Synthetic source: pending requested CNY 99.5 at 180".to_vec();
        let original=Original{id:"9".repeat(32),scope:ledger.fund_account_original_scope(&profile.id).unwrap(),canonical_source:SourceReference::Archive("synthetic.txt".into()),published_ms:180,collected_ms:190,document_sha256:bytes_hash(&document),document,archive_extraction:None};
        ledger.archive_fund_account_original(&profile.id,&original,true,191).unwrap();
        let draft=Draft{profile_id:profile.id,account:profile.account_reference.clone(),account_reference:profile.account_reference,original_id:original.id,original_sha256:original.document_sha256,currency:"CNY".into(),amount:Some("99.5".parse().unwrap()),cutoff_ms:Some(180),basis:"pending_subscribe_requested_amount".into(),locator:"synthetic row".into(),mapping_reason:"explicit isolated account".into()};
        if ["choice_facts","choice_orders","choice_confirmations","choice_terminations"].contains(&field) {
            let raw=serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription","fund_code":"PEND001","currency":"CNY","scope":"single_fund_position","shares":"10","nav":"2","book_cost":"17.5","cost_basis":"remaining_book_cost","as_of_ms":120,"nav_date_ms":120,"disclosure_date_ms":130,"status":"confirmed","source":"synthetic statement"})).unwrap();
            let file=ledger.archive_fund(&draft.profile_id,"synthetic.json".into(),raw,true,192).unwrap();ledger.confirm_fund(&file.id,&file.raw_sha256,true,193).unwrap();
            let p=ledger.prepare_fund_order(orders::Draft{distribution_ref:None,corrects:None,statement_id:file.id,kind:nanfeng_core::fund_orders::FundOrderKind::Subscribe,currency:"CNY".into(),amount:Some("100".parse().unwrap()),shares:None,order_ms:160,estimate:None,estimate_ms:None,reason:"independent real publication fixture".into()},195).unwrap();
            let orders::Preview::Candidate(candidate)=&p else{panic!("candidate")};let order_id=candidate.order.id.clone();ledger.finish_fund_order_preview(&p,true,195).unwrap();
            if field=="choice_confirmations" {
                let raw=serde_json::to_vec(&serde_json::json!({"order_id":order_id,"shares":"50","value":"100","nav":"2","confirmation_ms":175,"nav_ms":175,"disclosure_ms":176,"status":"confirmed"})).unwrap();
                let file=ledger.archive_fund_confirmation(&order_id,"confirmation.json".into(),raw,true,196).unwrap();let p=ledger.prepare_fund_confirmation(&file.id,197).unwrap();ledger.finish_fund_order_preview(&p,true,197).unwrap();
            }else if field=="choice_terminations" {
                let p=ledger.prepare_fund_termination(orders::TerminationDraft{order_id,kind:nanfeng_core::fund_orders::TerminationKind::LocalWithdrawal,reason:"independent real publication".into(),effective_ms:175,source_file:None},197).unwrap();ledger.finish_fund_order_preview(&p,true,197).unwrap();
            }
        }
        let preview=ledger.prepare_fund_pending_source(draft,200).unwrap();let receipt=ledger.confirm_fund_pending_source(&preview,true,200).unwrap();
        if field=="choice_prefix" {let mut d=preview.draft.clone();d.locator="second source already known before choice".into();let p=ledger.prepare_fund_pending_source(d,200).unwrap();ledger.confirm_fund_pending_source(&p,true,200).unwrap();}
        if field=="choice_profiles" {ledger.configure_fund_account(FundPlatform::Southern,Some(preview.draft.account.clone()),"synthetic".into(),true,"second profile already known before choice".into(),true,200).unwrap();}
        let decision=if field.starts_with("choice_"){
            let c=adjudication::Draft{profile_id:preview.draft.profile_id.clone(),account:preview.draft.account.clone(),source_receipt_id:receipt.id.clone(),reason:"本人核对来源申请量，不影响账本".into()};
            let p=ledger.prepare_fund_pending_adjudication(c,201).unwrap();Some(ledger.confirm_fund_pending_adjudication(&p,true,201).unwrap())
        }else{None};
        let before=serde_json::to_vec(&ledger.read(&cash,201).unwrap().cash_events).unwrap();drop(ledger);
        let mut vault=ManagedVault::open(&parent.join(owner.key()),keys.clone()).unwrap();
        let forged_choice=if let Some(mut forged)=decision {
            let old=forged.id.clone();
            match field{
                "choice_amount"=>forged.frozen.amount="888".parse().unwrap(),
                "choice_sources"=>forged.frozen.sources.clear(),
                "choice_prefix"=>{
                    forged.frozen.prefix.sources=1;
                    forged.frozen.sources=vec![adjudication::SourceRef{receipt_id:receipt.id.clone(),receipt_sha256:hash(&receipt).unwrap()}];
                    forged.frozen.source_fingerprint=agreement(&receipt,&[receipt.clone()],201).unwrap().input_fingerprint;
                },
                "choice_profiles"=>forged.frozen.prefix.profiles=1,
                "choice_facts"|"choice_orders"|"choice_confirmations"|"choice_terminations"=>{
                    let b=&mut forged.frozen.prefix.orders;
                    match field{"choice_facts"=>b.facts=0,"choice_orders"=>b.orders=0,"choice_confirmations"=>b.confirmations=0,_=>b.terminations=0}
                    forged.frozen.facts_fingerprint=vault.database().read(|cn|Ok(super::prepare(cn,&preview.owner,preview.draft.clone(),201,false,b.clone()))).unwrap().unwrap().facts_fingerprint;
                },
                _=>forged.frozen.source_fingerprint="0".repeat(64)
            }
            forged.frozen.id=adjudication::id(&forged.frozen).unwrap();forged.id=forged.frozen.id.clone();let body=serde_json::to_vec(&forged).unwrap();
            vault.database().write(|tx|{tx.execute_batch("DROP TRIGGER pending_adjudications_no_update")?;tx.execute("UPDATE fund_pending_adjudications SET id=?1,body=?2,sha256=?3 WHERE id=?4",params![forged.id,body,bytes_hash(&body),old])?;tx.execute_batch("CREATE TRIGGER pending_adjudications_no_update BEFORE UPDATE ON fund_pending_adjudications BEGIN SELECT RAISE(ABORT,'immutable pending adjudication'); END;")?;Ok(())}).unwrap();Some(forged.id)
        }else{
            let mut forged=receipt.clone();
            if field=="comparison"{forged.frozen.comparison.comparison=Reconciliation::Matched{derived:"99.5".parse().unwrap()}}else{forged.frozen.facts_fingerprint="0".repeat(64)}
            forged.frozen.id=preview_id(&forged.frozen).unwrap();forged.id=forged.frozen.id.clone();let body=serde_json::to_vec(&forged).unwrap();
            vault.database().write(|tx|{tx.execute_batch("DROP TRIGGER pending_reviews_no_update")?;tx.execute("UPDATE fund_pending_source_reviews SET id=?1,body=?2,sha256=?3 WHERE id=?4",params![forged.id,body,bytes_hash(&body),receipt.id])?;tx.execute_batch("CREATE TRIGGER pending_reviews_no_update BEFORE UPDATE ON fund_pending_source_reviews BEGIN SELECT RAISE(ABORT,'immutable pending source'); END;")?;Ok(())}).unwrap();None
        };
        // Low-level package creation intentionally bypasses the financial domain audit,
        // representing an attacker with valid recovery material. No production bypass is added.
        let catalog=crate::ledger_workflow::financial_migrations();let policy=BackupPolicy{data_version:1,algorithm_version:1,catalog:&catalog};
        let package=root.path().join("authenticated-malicious.nfz");let (manifest,code)=vault.create_recovery_backup(&package,&policy).unwrap();drop(vault);
        let verified=VerifiedBackup::open(&package,&code,&policy).unwrap();assert_eq!(verified.manifest(),&manifest);drop(verified);
        let target=root.path().join("recovered");std::fs::create_dir(&target).unwrap();let sentinel=target.join("sentinel.txt");std::fs::write(&sentinel,b"preserve existing destination").unwrap();
        let raw=std::fs::read(package).unwrap();
        for _ in 0..2 {
            assert!(crate::financial_recovery::prepare(&target,&grant,&raw,&code.expose(),300).is_err(),"{field}");
            assert!(crate::financial_recovery::list(&target).unwrap().is_empty());assert_eq!(std::fs::read(&sentinel).unwrap(),b"preserve existing destination");
            let names=std::fs::read_dir(&target).unwrap().map(|e|e.unwrap().file_name()).collect::<Vec<_>>();assert_eq!(names,vec![std::ffi::OsString::from("sentinel.txt")]);
        }
        let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();assert_eq!(serde_json::to_vec(&ledger.read(&cash,301).unwrap().cash_events).unwrap(),before);
        if let Some(id)=forged_choice {
            assert!(ledger.fund_pending_adjudication_by_id(&preview.draft.account,&id,301).is_err(),"{field}");
            assert!(ledger.fund_pending_adjudication_page(&preview.draft.account,None,301).is_err(),"{field}");
            assert!(ledger.backup_finance(&root.path().join("reject-domain-backup")).is_err(),"{field}");
        }
    }
}
