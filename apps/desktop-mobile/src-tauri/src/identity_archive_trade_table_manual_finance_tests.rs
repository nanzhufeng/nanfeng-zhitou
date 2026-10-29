// Disposable authenticated Native fixture. No production keys, accounts or endpoints.
fn manual_financial_chain(
    runtime: &mut Runtime<Keys>, person: &Profile, root: &std::path::Path,
    original: &OriginalReport, confirmation: &nanfeng_core::archive_trade_table::Confirmation,
    file: &nanfeng_storage::financial_files::FileSummary, suffix: &str,
) {
    use nanfeng_core::{archive_trade_table as table, import_batches::{RowChoice, RowDecision, RowStatus}};
    use nanfeng_storage::{financial_files::{FileDecision, Mapping}, financial_summary as summary,
        ledger_workflow::{Input, Ledger}, portfolio_returns::scoped as returns, research::decisions as decisions};
    const NOW: i64 = 1_791_158_400_000; // 2026-10-05 UTC, after both settlements.
    let grant = runtime.cache.offline(&person.key()).unwrap();
    // The OCR archive's research selection is not a financial listing mapping.
    // Explicitly create the independent gold's AAPL/XNAS/USD listing for this fixture.
    let security = runtime.finance.as_mut().unwrap().define_security("AAPL","XNAS","USD",
        "independent synthetic AAPL","explicit gold identity; never infer from research scope",
        nanfeng_core::securities::InstrumentKind::Stock,"America/New_York",1,12).unwrap();
    let ledger = runtime.finance.as_mut().unwrap();
    let account_preview = ledger.preview(Input::Account {label:"manual isolated USD".into(),
        opening:"1000".parse().unwrap(),opening_ms:1,evidence:"independent synthetic opening".into()}, 10).unwrap();
    let account = ledger.confirm(&account_preview.token, 11).unwrap().result.account.id;
    let mapping = vec![Mapping {group:file.groups[0].id.clone(),account:account.clone(),listing:security.listing.clone()}];
    assert_eq!(ledger.read(&account,NOW).unwrap().trades.len(),0);
    assert!(ledger.file_receipt(&file.id).unwrap().is_none(), "field checks save only a source");
    let prepare = crate::ledger::Request::FilePrepare {file_id:file.id.clone(),mappings:mapping.clone()};
    send(runtime,person,prepare).unwrap();
    assert_eq!(runtime.finance.as_mut().unwrap().read(&account,NOW).unwrap().trades.len(),0,
        "mapping and preview must not commit finance");
    let wall_clock_review=runtime.finance_result.as_ref().unwrap().file_review.as_ref().unwrap();
    let wall_ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    let last_trade=table::utc_ms(&file.archive_table.as_ref().unwrap().rows[1].cells[9].value).unwrap();
    let invalid=wall_clock_review.groups.iter().flat_map(|group|&group.preview.rows).filter(|row|row.status==RowStatus::Invalid).count();
    if wall_ms<last_trade {assert!(invalid>0,"future trade must remain blocked by actual Runtime clock");}
    println!("MANUAL_FINANCIAL wall-clock={wall_ms} last-trade={last_trade} invalid={invalid}; issues={:?}; handler clock controlled after settlement",
        wall_clock_review.groups.iter().flat_map(|g|&g.preview.rows).map(|r|&r.row.issues).collect::<Vec<_>>());
    let choices = |review: &nanfeng_storage::financial_files::FileReview| -> Vec<FileDecision> {
        review.groups.iter().map(|group|FileDecision {batch_id:group.batch_id.clone(),
            decisions:group.preview.rows.iter().map(|row|RowDecision {candidate_id:row.row.id.clone(),
                choice:RowChoice::Import,reason:"isolated human financial confirmation after independent gold review".into()}).collect()}).collect()
    };
    // Fail the second source insert and verify the whole transaction is rolled back.
    runtime.finance=None;
    let vault_path=runtime.finance_root.join(person.key());
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&vault_path,runtime.keys.clone()).unwrap();
    let sql=format!("CREATE TRIGGER fail_manual_second_source BEFORE INSERT ON financial_trade_sources WHEN NEW.source_line={} BEGIN SELECT RAISE(ABORT,'manual financial rollback'); END;",confirmation.template.lines[1]);
    vault.database().write(|tx|tx.execute_batch(&sql)).unwrap();drop(vault);
    runtime.finance=Some(Box::new(Ledger::open_identity(&runtime.finance_root,runtime.keys.clone(),&grant).unwrap()));
    manual_financial_request(runtime,person,crate::ledger::Request::FilePrepare {file_id:file.id.clone(),mappings:mapping.clone()},NOW).unwrap();
    let review=runtime.finance_result.as_ref().unwrap().file_review.as_ref().unwrap().clone();
    for group in &review.groups {
        println!("MANUAL_FINANCIAL preview statuses={:?} issues={:?}",group.preview.rows.iter().map(|row|&row.status).collect::<Vec<_>>(),group.preview.issues);
    }
    let rollback_error=manual_financial_request(runtime,person,crate::ledger::Request::FileConfirm {review_id:review.id.clone(),decisions:choices(&review)},NOW).unwrap_err();
    assert!(rollback_error.contains("manual financial rollback"),"actual rollback rejection: {rollback_error}");
    assert_eq!(runtime.finance.as_mut().unwrap().read(&account,NOW).unwrap().trades.len(),0);
    assert!(runtime.finance.as_mut().unwrap().file_receipt(&file.id).unwrap().is_none());
    runtime.finance=None;
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&vault_path,runtime.keys.clone()).unwrap();
    for sql in ["SELECT count(*) FROM financial_trade_sources","SELECT count(*) FROM trade_executions",
        "SELECT count(*) FROM financial_file_commits","SELECT count(*) FROM import_batch_facts WHERE kind='commit'"] {
        let count:i64=vault.database().read(|db|db.query_row(sql,[],|row|row.get(0))).unwrap();assert_eq!(count,0, "{sql}");
    }
    vault.database().write(|tx|tx.execute_batch("DROP TRIGGER fail_manual_second_source")).unwrap();drop(vault);
    runtime.finance=Some(Box::new(Ledger::open_identity(&runtime.finance_root,runtime.keys.clone(),&grant).unwrap()));
    manual_financial_request(runtime,person,crate::ledger::Request::FilePrepare {file_id:file.id.clone(),mappings:mapping.clone()},NOW).unwrap();
    let review=runtime.finance_result.as_ref().unwrap().file_review.as_ref().unwrap().clone();
    let operation=||crate::ledger::Request::FileConfirm {review_id:review.id.clone(),decisions:choices(&review)};
    manual_financial_request(runtime,person,operation(),NOW).unwrap();let receipt=runtime.finance_result.as_ref().unwrap().file_receipt.clone().unwrap();
    manual_financial_request(runtime,person,operation(),NOW).unwrap();assert_eq!(serde_json::to_value(runtime.finance_result.as_ref().unwrap().file_receipt.as_ref().unwrap()).unwrap(),serde_json::to_value(&receipt).unwrap());
    let ledger=runtime.finance.as_mut().unwrap();let account_snapshot=ledger.read(&account,NOW).unwrap();
    assert_eq!(account_snapshot.trades.len(),2);assert_eq!(account_snapshot.view.cash,"1004.8".parse().unwrap());
    assert_eq!(ledger.archive_table_original(&original.id).unwrap(),*original);
    assert_eq!(serde_json::to_value(ledger.archive_table_receipt(confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(file).unwrap());
    let missing=&file.archive_table.as_ref().unwrap().rows[0].cells[12];
    assert_eq!(missing.raw,"");assert_eq!((missing.byte_start,missing.byte_end),(None,None));assert!(missing.regions.is_empty());
    assert_eq!(missing.manual_evidence.as_ref(),Some(&confirmation.template.manual_evidence[0]));
    // A distinct source layout/version with the same declared source and references is duplicate.
    let csv=table::csv(&table::confirmed(original,confirmation).unwrap()).unwrap();
    let parsed=nanfeng_core::broker_csv::parse(csv.as_bytes()).unwrap();
    let text=parsed.rows.iter().map(|row|format!("{} {} {} {} {} {} {} {} {} {} {} sample_note {}",
        row.reference,row.symbol,row.venue,row.currency,row.side,row.quantity,row.price,row.fee,row.tax,row.trade_utc,row.settlement_utc,
        if row.side=="buy" {"25"}else{"30"})).collect::<Vec<_>>().join("\n");
    let document=text.as_bytes().to_vec();let other=OriginalReport {id:"5".repeat(32),scope:original.scope.clone(),
        canonical_source:SourceReference::Archive("independent alternate text layout of same synthetic trades".into()),
        published_ms:1,collected_ms:2,document_sha256:bytes_hash(&document),document,archive_extraction:None};
    send(runtime,person,crate::ledger::Request::ResearchSave {fact:Box::new(ResearchFact::Original(other.clone())),authorized:true}).unwrap();
    let mut template=confirmation.template.clone();template.version="same-source-alternate-layout".into();template.lines=vec![1,2];
    template.spans.clear();template.row_ranges.clear();template.missing_fields.clear();template.manual_evidence.clear();
    send(runtime,person,crate::ledger::Request::ArchiveTradeTablePreview {original_id:other.id.clone(),template:template.clone(),corrections:vec![]}).unwrap();
    let preview=runtime.finance_result.as_ref().unwrap().archive_trade_table_preview.as_ref().unwrap();assert!(preview.rows.iter().all(|row|row.issues.is_empty()));
    let other_confirmation=table::Confirmation {original_id:other.id.clone(),original_sha256:other.document_sha256.clone(),scope:other.scope.clone(),
        template,corrections:vec![],expected_preview:preview.fingerprint.clone(),checked:[1,2].into_iter().flat_map(|line|table::FIELDS.map(|field|format!("{line}:{field}"))).collect()};
    send(runtime,person,crate::ledger::Request::ArchiveTradeTableConfirm {confirmation:other_confirmation.clone()}).unwrap();
    let other_file=runtime.finance_result.as_ref().unwrap().file.as_ref().unwrap().clone();
    manual_financial_request(runtime,person,crate::ledger::Request::FilePrepare {file_id:other_file.id.clone(),mappings:vec![Mapping {group:other_file.groups[0].id.clone(),account:account.clone(),listing:security.listing.clone()}]},NOW).unwrap();
    let duplicate=runtime.finance_result.as_ref().unwrap().file_review.as_ref().unwrap();
    assert!(duplicate.groups.iter().flat_map(|g|&g.preview.rows).all(|row|row.status==RowStatus::Duplicate));
    let rows_decision=|review:&nanfeng_storage::financial_files::FileReview,choice:RowChoice,reason:&str|->Vec<FileDecision>{
        review.groups.iter().map(|group|FileDecision {batch_id:group.batch_id.clone(),decisions:group.preview.rows.iter().map(|row|RowDecision {
            candidate_id:row.row.id.clone(),choice:if row.status==RowStatus::Duplicate {RowChoice::Skip}else{choice},reason:reason.into()}).collect()}).collect()
    };
    // A different declared source is only near-duplicate; no automatic import or empty justification.
    let mut near_confirmation=other_confirmation.clone();near_confirmation.template.source_id="separate-synthetic-source".into();
    let near_preview=table::preview(&other,&near_confirmation.template,&[]).unwrap();near_confirmation.expected_preview=near_preview.fingerprint;
    send(runtime,person,crate::ledger::Request::ArchiveTradeTableConfirm {confirmation:near_confirmation}).unwrap();
    let near_file=runtime.finance_result.as_ref().unwrap().file.as_ref().unwrap().clone();
    manual_financial_request(runtime,person,crate::ledger::Request::FilePrepare {file_id:near_file.id.clone(),mappings:vec![Mapping {
        group:near_file.groups[0].id.clone(),account:account.clone(),listing:security.listing.clone()}]},NOW).unwrap();
    let near=runtime.finance_result.as_ref().unwrap().file_review.as_ref().unwrap().clone();
    assert!(near.groups.iter().flat_map(|g|&g.preview.rows).all(|row|row.status==RowStatus::NearDuplicate));
    for (choice,reason) in [(RowChoice::Import,"reviewed"),(RowChoice::ImportDistinct,"")] {
        assert!(manual_financial_request(runtime,person,crate::ledger::Request::FileConfirm {review_id:near.id.clone(),decisions:rows_decision(&near,choice,reason)},NOW).is_err());
    }
    // Same natural key, changed exact price/amount: Conflict cannot be overridden as distinct.
    let conflict_text=text.replace("buy 2 12.5","buy 2 13").replace("sample_note 25","sample_note 26");
    let mut changed=other.clone();changed.id="4".repeat(32);changed.document=conflict_text.as_bytes().to_vec();changed.document_sha256=bytes_hash(&changed.document);
    send(runtime,person,crate::ledger::Request::ResearchSave {fact:Box::new(ResearchFact::Original(changed.clone())),authorized:true}).unwrap();
    let mut changed_confirmation=other_confirmation.clone();changed_confirmation.original_id=changed.id.clone();changed_confirmation.original_sha256=changed.document_sha256.clone();
    changed_confirmation.expected_preview=table::preview(&changed,&changed_confirmation.template,&[]).unwrap().fingerprint;
    send(runtime,person,crate::ledger::Request::ArchiveTradeTableConfirm {confirmation:changed_confirmation}).unwrap();
    let conflict_file=runtime.finance_result.as_ref().unwrap().file.as_ref().unwrap().clone();
    manual_financial_request(runtime,person,crate::ledger::Request::FilePrepare {file_id:conflict_file.id.clone(),mappings:vec![Mapping {
        group:conflict_file.groups[0].id.clone(),account:account.clone(),listing:security.listing.clone()}]},NOW).unwrap();
    let conflict=runtime.finance_result.as_ref().unwrap().file_review.as_ref().unwrap().clone();
    assert_eq!(conflict.groups[0].preview.rows[0].status,RowStatus::Conflict);
    for choice in [RowChoice::Import,RowChoice::ImportDistinct] {
        assert!(manual_financial_request(runtime,person,crate::ledger::Request::FileConfirm {review_id:conflict.id.clone(),decisions:rows_decision(&conflict,choice,"explicit review cannot override conflict")},NOW).is_err());
    }
    let ledger=runtime.finance.as_mut().unwrap();assert_eq!(ledger.read(&account,NOW).unwrap().trades.len(),2);
    let scope_preview=ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft {label:"manual settled account".into(),
        cash_accounts:vec![account.clone()],groups:vec![],reason:"explicit cash and security scope".into()},NOW+1).unwrap();
    let scope=ledger.finish_fund_portfolio_scope(&scope_preview,true,NOW+2).unwrap().unwrap();
    let query=returns::Query {summary:summary::Query {currency:"USD".into(),at_ms:NOW,known_ms:NOW+2,market_offset:0,
        market_max_age:86400000,fx_max_age:86400000,valuation_policy:summary::ValuationPolicy::FundAssetsV3,
        fund_scope:Some(summary::FundScopeQuery {id:scope.id,nav_max_age_ms:86400000})},from_ms:table::utc_ms("2026-09-30T00:00:00Z").unwrap()};
    let reporting=ledger.reporting_summary(&query.summary).unwrap();let sources=ledger.portfolio_return_sources(&query).unwrap();
    assert_eq!(sources.opening.total,Some("1000".parse().unwrap()));assert_eq!(sources.closing.total,Some("1004.8".parse().unwrap()));assert!(sources.flows.is_empty());
    let return_preview=ledger.prepare_portfolio_return(returns::Draft {query:query.clone(),choices:vec![],points:vec![],reviewed:true,
        approximate_requested:false,reason:"gold: 29.9 sale minus 25.1 cost = 4.8".into()},NOW+3).unwrap();
    let frozen=ledger.finish_portfolio_return(&return_preview,true,NOW+4).unwrap().unwrap();assert_eq!(frozen.report.result.money_pnl,Some("4.8".parse().unwrap()));
    let contribution=ledger.portfolio_return_contribution(&frozen.id).unwrap();let attribution=contribution.security_attribution.as_ref().unwrap();
    assert!(attribution.issue.is_none());assert_eq!(attribution.total,Some("4.8".parse().unwrap()));assert_eq!(attribution.price,Some("5".parse().unwrap()));
    assert_eq!(attribution.fee,Some("-0.2".parse().unwrap()));assert_eq!(attribution.costs.len(),2);
    let costs=ledger.portfolio_return_trade_fee_tax_cost(&frozen.id).unwrap();assert_eq!(costs.total,Some("-0.2".parse().unwrap()));assert_eq!(costs.items.len(),2);
    let draft=decisions::Draft {snapshot_policy:decisions::SnapshotPolicy {market_offset:0,market_max_age:86400000,fx_max_age:86400000},
        parent:None,account:account.clone(),catalog:security.catalog.clone(),instrument:security.instrument.clone(),decision_ms:None,
        research_ids:vec![],valuation_ids:vec![],opportunity_id:None,body:nanfeng_core::research::decisions::Body {currency:"USD".into(),
        listing:security.listing.clone(),listing_revision:1,title:"manual synthetic trade review".into(),stage:DecisionStage::Decision,
        action:nanfeng_core::research::decisions::Action::Watch,planned_price:None,planned_quantity:None,planned_amount:None,target_weight:None,
        missing_values:"no planned trade".into(),reason:"human review".into(),assumptions:"synthetic source".into(),risks:"time boundary".into(),
        invalidation:"source changes".into(),alternatives:"watch".into(),opportunity_cost:"hold cash".into(),validation_ms:NOW+86400000,
        validation_metric:"check original".into(),confidence:60,revision_reason:"initial".into(),staged_purchase:None}};
    let decision=ledger.prepare_typed_decision(draft.clone(),NOW+5).unwrap();assert_eq!(decision.sources.trades.len(),2);
    assert!(decision.sources.trades.iter().all(|trade|trade.source==table::declared_source(&confirmation.template)));
    let published=ledger.finish_typed_decision(&decision,true,NOW+6).unwrap().unwrap();
    let before=serde_json::to_value(ledger.read(&account,NOW+7).unwrap()).unwrap();
    let backups=root.join("manual-financial-backups");std::fs::create_dir(&backups).unwrap();
    let backup=ledger.backup_finance(&backups).unwrap();let material=ledger.reveal_recovery(&backup.id).unwrap();let package=std::fs::read(&backup.package_path).unwrap();
    runtime.finance=None;let restored_root=root.join("manual-financial-independent-keys");let independent_keys=Arc::new(Keys::default());
    assert!(independent_keys.0.lock().unwrap().is_empty());
    assert!(!Arc::ptr_eq(&independent_keys,&runtime.keys));
    let mut wrong=person.clone();wrong.user_id="e".repeat(32);wrong.device_id="d".repeat(32);
    let wrong_session=AuthenticatedSession::new(wrong.user_id.clone(),ADAPTER.into(),wrong.device_id.clone(),wrong.verified_ms).unwrap();
    let mut wrong_cache=IdentityCache::open(&root.join("wrong-owner-cache"),Arc::new(Keys::default())).unwrap();
    let wrong_grant=wrong_cache.save_verified(&wrong,"isolated wrong owner",&wrong_session).unwrap();
    assert!(nanfeng_storage::financial_recovery::prepare(&restored_root,&wrong_grant,&package,&material,NOW+8).is_err());
    assert!(nanfeng_storage::financial_recovery::prepare(&restored_root,&grant,&package,"wrong material",NOW+8).is_err());
    let (pending,restore_preview)=nanfeng_storage::financial_recovery::prepare(&restored_root,&grant,&package,&material,NOW+8).unwrap();
    let (mut restored,workspace)=pending.confirm(&restore_preview.token,&grant,independent_keys.clone(),NOW+9).unwrap();
    assert_eq!(serde_json::to_value(restored.read(&account,NOW+7).unwrap()).unwrap(),before);
    assert_eq!(restored.archive_table_original(&original.id).unwrap(),*original);
    assert_eq!(serde_json::to_value(restored.archive_table_receipt(confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(file).unwrap());
    assert_eq!(serde_json::to_value(restored.file_receipt(&file.id).unwrap().unwrap()).unwrap(),serde_json::to_value(&receipt).unwrap());
    assert_eq!(serde_json::to_value(restored.reporting_summary(&query.summary).unwrap()).unwrap(),serde_json::to_value(&reporting).unwrap());
    assert_eq!(serde_json::to_value(restored.portfolio_return_sources(&query).unwrap()).unwrap(),serde_json::to_value(&sources).unwrap());
    assert_eq!(serde_json::to_value(restored.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),serde_json::to_value(&contribution).unwrap());
    assert_eq!(serde_json::to_value(restored.portfolio_return_trade_fee_tax_cost(&frozen.id).unwrap()).unwrap(),serde_json::to_value(&costs).unwrap());
    assert_eq!(restored.typed_decision_history().unwrap()[0].id,published.id);
    assert!(restored.prepare_file(&file.id,mapping.clone(),NOW+10).unwrap_err().contains("只读"));drop(restored);
    assert!(nanfeng_storage::financial_recovery::open(&restored_root,&workspace.id,&grant,Arc::new(Keys::default()),NOW+11).is_err());
    let mut reopened=nanfeng_storage::financial_recovery::open(&restored_root,&workspace.id,&grant,independent_keys.clone(),NOW+11).unwrap();
    assert_eq!(serde_json::to_value(reopened.read(&account,NOW+7).unwrap()).unwrap(),before);
    assert_eq!(reopened.archive_table_original(&original.id).unwrap(),*original);
    assert_eq!(serde_json::to_value(reopened.archive_table_receipt(confirmation).unwrap().unwrap()).unwrap(),serde_json::to_value(file).unwrap());
    assert_eq!(serde_json::to_value(reopened.file_receipt(&file.id).unwrap().unwrap()).unwrap(),serde_json::to_value(&receipt).unwrap());
    assert_eq!(serde_json::to_value(reopened.reporting_summary(&query.summary).unwrap()).unwrap(),serde_json::to_value(&reporting).unwrap());
    assert_eq!(serde_json::to_value(reopened.portfolio_return_sources(&query).unwrap()).unwrap(),serde_json::to_value(&sources).unwrap());
    assert_eq!(serde_json::to_value(reopened.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),serde_json::to_value(&contribution).unwrap());
    assert_eq!(serde_json::to_value(reopened.portfolio_return_trade_fee_tax_cost(&frozen.id).unwrap()).unwrap(),serde_json::to_value(&costs).unwrap());
    assert_eq!(reopened.typed_decision_history().unwrap()[0].id,published.id);drop(reopened);
    if let Ok(output)=std::env::var("NANFENG_ARCHIVE_TABLE_FINANCIAL_OUTPUT_DIR") {
        let result=serde_json::json!({"original":original,"confirmation":confirmation,"file":file,"review":review,"receipt":receipt,
            "snapshot":account_snapshot,"security":security,"scope":original.scope,"reporting":reporting,"sources":sources,
            "contribution":contribution,"costs":costs,"decision":published,"wall_clock_ms":wall_ms,"last_trade_ms":last_trade,
            "controlled_handler_ms":NOW,"independent_keys":true,"wrong_owner_rejected":true,"wrong_material_rejected":true,
            "restore_reopen_exact":true,"reopened_six_consumers_exact":true,"source_independent_keys":true,"wrong_key_rejected":true,
            "same_source_duplicate":true,"other_source_requires_review":true,"amount_conflict_rejected":true});
        std::fs::write(std::path::Path::new(&output).join(format!("g11-table-manual-financial{suffix}-snapshot.json")),serde_json::to_vec(&result).unwrap()).unwrap();
    }
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&restored_root.join(&workspace.id),independent_keys.clone()).unwrap();
    assert!(vault.database().write(|tx|tx.execute("UPDATE financial_trade_sources SET source_line=999",[]).map(|_|())).is_err());
    vault.database().write(|tx|tx.execute_batch("DROP TRIGGER financial_sources_immutable_update; UPDATE financial_trade_sources SET source_line=999;")).unwrap();drop(vault);
    assert!(nanfeng_storage::financial_recovery::open(&restored_root,&workspace.id,&grant,independent_keys,NOW+12).err().unwrap().contains("来源行/映射版本不一致"));
    runtime.finance=Some(Box::new(Ledger::open_identity(&runtime.finance_root,runtime.keys.clone(),&grant).unwrap()));
    send(runtime,person,crate::ledger::Request::FileReceipt {file_id:file.id.clone()}).unwrap();
    assert_eq!(serde_json::to_value(runtime.finance_result.as_ref().unwrap().file_receipt.as_ref().unwrap()).unwrap(),serde_json::to_value(&receipt).unwrap());
    let mut vault= {runtime.finance=None;nanfeng_storage::managed::ManagedVault::open(&vault_path,runtime.keys.clone()).unwrap()};
    vault.database().write(|tx|tx.execute_batch("DROP TRIGGER financial_sources_immutable_update; UPDATE financial_trade_sources SET source_line=999;")).unwrap();drop(vault);
    let mut corrupt=Ledger::open_identity(&runtime.finance_root,runtime.keys.clone(),&grant).unwrap();
    assert!(corrupt.read(&account,NOW+12).is_err());assert!(corrupt.reporting_summary(&query.summary).is_err());
    assert!(corrupt.portfolio_return_sources(&query).is_err());assert!(corrupt.prepare_typed_decision(draft,NOW+12).is_err());
    assert!(corrupt.portfolio_return_contribution(&frozen.id).is_err());assert!(corrupt.portfolio_return_trade_fee_tax_cost(&frozen.id).is_err());
    assert!(corrupt.backup_finance(&backups).is_err());drop(corrupt);runtime.lock();
    assert!(send(runtime,person,crate::ledger::Request::FileReceipt {file_id:file.id.clone()}).is_err());
    println!("MANUAL_FINANCIAL{suffix}: authenticated source + controlled-time Native handler commit/retry, cash=1004.8 pnl=4.8 price=5 fee=-0.2; six consumers, source-reference dedupe, atomic rollback, fresh independent keys restore/reopen, corruption/lock failclosed");
}

// Uses the same application handler as Runtime::act, with a deterministic fixture clock.
// Authentication is checked through Runtime before invoking it. No production clock override.
fn manual_financial_request(runtime:&mut Runtime<Keys>,person:&Profile,operation:crate::ledger::Request,now:i64)->Result<(),String> {
    send(runtime,person,crate::ledger::Request::Accounts)?;
    let backup_root=runtime.finance_root.join("backups").join(person.key());
    let response=crate::ledger::execute_context(runtime.finance.as_mut().ok_or("NOT_SIGNED_IN")?,operation,now,
        Some(&backup_root),Some(runtime.keys.clone()))?;
    runtime.finance_result=Some(Box::new(response));Ok(())
}
