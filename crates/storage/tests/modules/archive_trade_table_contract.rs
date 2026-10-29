use super::{profile, session, IdentityCache, TestKeys};
use nanfeng_core::{archive_trade_table as table, import_batches::{RowChoice, RowDecision, RowStatus}, research::*};
use nanfeng_storage::{financial_files::{FileDecision, FileReview, FileSummary, Mapping, NormalizedFile, NormalizedValues}, ledger_workflow::{Input, Ledger}, managed::ManagedVault};
use nanfeng_core::securities::InstrumentKind;
use std::{path::PathBuf, sync::Arc};

const NOW: i64 = 1_791_072_000_000;
const ROW: &str = "R1 AAPL XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 中文交易 25";
struct LedgerHandle(Option<Ledger<TestKeys>>);
impl std::ops::Deref for LedgerHandle {type Target=Ledger<TestKeys>;fn deref(&self)->&Self::Target{self.0.as_ref().unwrap()}}
impl std::ops::DerefMut for LedgerHandle {fn deref_mut(&mut self)->&mut Self::Target{self.0.as_mut().unwrap()}}
struct Fixture {
    _root: tempfile::TempDir, keys: Arc<TestKeys>, parent: PathBuf,
    cache: IdentityCache<TestKeys>, person: nanfeng_storage::identity_workspace::Profile,
    ledger: LedgerHandle, account: String, listing: String, scope: ResearchScope,
}
impl Fixture {
    fn new() -> Self {
        Self::with_owner("11111111111111111111111111111111")
    }
    fn with_owner(owner: &str) -> Self {
        let root = tempfile::tempdir().unwrap(); let keys = Arc::new(TestKeys::default());
        let parent = root.path().join("finance"); std::fs::create_dir(&parent).unwrap();
        let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
        let person = profile(owner);
        let grant = cache.save_verified(&person, "isolated table fixture", &session(&person)).unwrap();
        let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        let p = ledger.preview(Input::Account {label:"本人合成USD".into(), opening:"1000".parse().unwrap(), opening_ms:1, evidence:"合成期初".into()}, 10).unwrap();
        let account = ledger.confirm(&p.token, 11).unwrap().result.account.id;
        let s = ledger.define_security("AAPL", "XNAS", "USD", "合成AAPL", "合成身份依据", InstrumentKind::Stock, "America/New_York", 1, 12).unwrap();
        let scope = ResearchScope {owner:person.user_id.clone(), catalog:s.catalog, entity:s.instrument};
        Self {_root:root, keys, parent, cache, person, ledger:LedgerHandle(Some(ledger)), account, listing:s.listing, scope}
    }
    fn original(&mut self, n:u32, text:&str) -> OriginalReport {
        let document=text.as_bytes().to_vec();
        let o=OriginalReport {id:format!("{n:032x}"), scope:self.scope.clone(), canonical_source:SourceReference::Archive(format!("本人合成表-{n}")), published_ms:20, collected_ms:30, document_sha256:bytes_hash(&document), document, archive_extraction:None};
        self.ledger.research_save(&ResearchFact::Original(o.clone()), true, 40).unwrap();o
    }
    fn mapping(&self, f:&FileSummary) -> Vec<Mapping> {vec![Mapping {group:f.groups[0].id.clone(), account:self.account.clone(), listing:self.listing.clone()}]}
    fn count(&mut self) -> usize {self.ledger.read(&self.account, NOW).unwrap().trades.len()}
    fn reopen(&mut self) {
        drop(self.ledger.0.take());
        let grant=self.cache.save_verified(&self.person,"reopen",&session(&self.person)).unwrap();
        let replacement=Ledger::open_identity(&self.parent,self.keys.clone(),&grant).unwrap();
        self.ledger.0=Some(replacement);
    }
    fn edit<T>(&mut self, operation:impl FnOnce(&mut nanfeng_storage::vault::EncryptedDatabase)->T)->T {
        drop(self.ledger.0.take());let mut vault=ManagedVault::open(&self.parent.join(self.person.key()),self.keys.clone()).unwrap();
        let result=operation(vault.database());drop(vault);self.reopen();result
    }
}
fn template(source:&str, version:&str, lines:Vec<u32>) -> table::Template {table::Template {source_id:source.into(), institution:"本人列模板，非机构适配".into(), version:version.into(), columns:table::FIELDS.map(str::to_owned).to_vec(), lines,spans:vec![],row_ranges:vec![],missing_fields:vec![],manual_evidence:vec![],omitted_text:vec![]}}
fn confirmation(o:&OriginalReport, t:table::Template) -> table::Confirmation {
    let p=table::preview(o,&t,&[]).unwrap();
    table::Confirmation {original_id:o.id.clone(), original_sha256:o.document_sha256.clone(), scope:o.scope.clone(), template:t, corrections:vec![], expected_preview:p.fingerprint, checked:p.rows.iter().flat_map(|r|r.cells.iter().map(move |c|format!("{}:{}",r.line,c.field))).collect()}
}
fn normalized(o:&OriginalReport,c:&table::Confirmation) -> NormalizedFile {
    let p=table::confirmed(o,c).unwrap();let mut d=nanfeng_core::broker_csv::parse(table::csv(&p).unwrap().as_bytes()).unwrap();
    d.version=table::VERSION.into();for (r,s) in d.rows.iter_mut().zip(&p.rows){r.line=s.line as usize}
    let trade_times=d.rows.iter().map(|r|(table::utc_ms(&r.trade_utc).unwrap(),table::utc_ms(&r.settlement_utc).unwrap())).collect();
    let values=d.rows.iter().map(|r|NormalizedValues {quantity:r.quantity.clone(),fee:r.fee.clone(),tax:r.tax.clone()}).collect();
    NormalizedFile {document:d,trade_times,balance_times:vec![],values,policy:serde_json::json!({"archive_trade_table":c})}
}
fn archive(f:&mut Fixture,o:&OriginalReport,c:&table::Confirmation) -> FileSummary {f.ledger.archive_reviewed_table("本人表.txt".into(),o.document.clone(),normalized(o,c),NOW).unwrap()}
fn decisions(r:&FileReview, choice:RowChoice) -> Vec<FileDecision> {r.groups.iter().map(|g|FileDecision {batch_id:g.batch_id.clone(), decisions:g.preview.rows.iter().map(|r|RowDecision {candidate_id:r.row.id.clone(),choice,reason:"本人逐行对照原件确认".into()}).collect()}).collect()}

#[test]
fn archive_mapping_rules_reopen_versions_retry_and_independent_restore() {
    let mut f=Fixture::new(); let o=f.original(9101,ROW);
    let t=template("本人机构A","v1",vec![1]); let p=table::preview(&o,&t,&[]).unwrap();
    assert!(f.ledger.save_archive_mapping_template(&o.id,&t,&[],&"f".repeat(64),NOW).is_err());
    let rule=f.ledger.save_archive_mapping_template(&o.id,&t,&[],&p.fingerprint,NOW).unwrap();
    assert_eq!(rule.owner,f.person.user_id);assert_eq!(rule.saved_by,f.person.user_id);
    assert_eq!(rule.seed_original_id,o.id);assert_eq!(rule.seed_original_sha256,o.document_sha256);
    assert_eq!(f.ledger.save_archive_mapping_template(&o.id,&t,&[],&p.fingerprint,NOW+10).unwrap(),rule);
    let mut conflict=t.clone();conflict.columns.swap(1,2);
    // Both fields remain text, so this is a valid alternate mapping, not a parse failure.
    let cp=table::preview(&o,&conflict,&[]).unwrap();assert!(cp.rows.iter().all(|r|r.issues.is_empty()));
    assert!(f.ledger.save_archive_mapping_template(&o.id,&conflict,&[],&cp.fingerprint,NOW+1).unwrap_err().contains("不可覆盖"));
    conflict.version="v2".into();let cp=table::preview(&o,&conflict,&[]).unwrap();
    let v2=f.ledger.save_archive_mapping_template(&o.id,&conflict,&[],&cp.fingerprint,NOW+1).unwrap();
    f.reopen();assert_eq!(f.ledger.archive_mapping_templates().unwrap(),vec![rule.clone(),v2.clone()]);
    let other=f.original(9102,&format!("合成新原件\n{}",ROW.replace("R1","R9").replace("中文交易","新交易")));
    let reused=table::Template{source_id:rule.source_id.clone(),institution:rule.institution.clone(),version:rule.version.clone(),columns:rule.columns.clone(),lines:vec![2],spans:vec![],row_ranges:vec![],missing_fields:vec![],manual_evidence:vec![],omitted_text:vec![]};
    let new_preview=table::preview(&other,&reused,&[]).unwrap();assert_ne!(new_preview.fingerprint,p.fingerprint);
    assert_eq!(new_preview.rows[0].cells[0].raw,"R9");assert_eq!(new_preview.original_id,other.id);
    assert_eq!(f.count(),0);let c=confirmation(&other,reused.clone());let file=archive(&mut f,&other,&c);
    assert_eq!(file.archive_mapping_template,Some(rule.clone()));assert_eq!(f.count(),0);
    let backups=f._root.path().join("mapping-backups");std::fs::create_dir(&backups).unwrap();
    let backup=f.ledger.backup_finance(&backups).unwrap();let material=f.ledger.reveal_recovery(&backup.id).unwrap();let bytes=std::fs::read(&backup.package_path).unwrap();
    assert!(!bytes.windows("本人机构A".len()).any(|w|w=="本人机构A".as_bytes()));
    let grant=f.cache.save_verified(&f.person,"mapping independent restore",&session(&f.person)).unwrap();
    let parent=f._root.path().join("mapping-independent");drop(f.ledger.0.take());
    let empty_keys=Arc::new(TestKeys::default());let (pending,review)=nanfeng_storage::financial_recovery::prepare(&parent,&grant,&bytes,&material,NOW+2).unwrap();
    let (mut restored,workspace)=pending.confirm(&review.token,&grant,empty_keys.clone(),NOW+3).unwrap();
    assert_eq!(restored.archive_mapping_templates().unwrap(),vec![rule.clone(),v2.clone()]);
    assert_eq!(restored.archive_table_original(&o.id).unwrap(),o);assert_eq!(restored.archive_table_original(&other.id).unwrap(),other);
    assert_eq!(restored.archive_table_receipt(&c).unwrap().unwrap().archive_mapping_template,Some(rule.clone()));
    assert_eq!(table::preview(&restored.archive_table_original(&other.id).unwrap(),&reused,&[]).unwrap(),new_preview);
    assert!(restored.save_archive_mapping_template(&o.id,&t,&[],&p.fingerprint,NOW+4).unwrap_err().contains("只读"));
    drop(restored);let mut reopened=nanfeng_storage::financial_recovery::open(&parent,&workspace.id,&grant,empty_keys,NOW+5).unwrap();
    assert_eq!(reopened.archive_mapping_templates().unwrap(),vec![rule,v2]);
    assert_eq!(table::preview(&reopened.archive_table_original(&other.id).unwrap(),&reused,&[]).unwrap(),new_preview);
}

#[test]
fn archive_mapping_rules_foreign_owner_and_corruption_fail_closed() {
    let mut f=Fixture::new();let o=f.original(9103,ROW);let t=template("机构A","v1",vec![1]);let p=table::preview(&o,&t,&[]).unwrap();
    let rule=f.ledger.save_archive_mapping_template(&o.id,&t,&[],&p.fingerprint,NOW).unwrap();
    let mut stranger=Fixture::with_owner("22222222222222222222222222222222");assert_ne!(stranger.person.user_id,f.person.user_id);assert!(stranger.ledger.archive_mapping_templates().unwrap().is_empty());
    assert!(stranger.ledger.research_save(&ResearchFact::Original(o.clone()),true,NOW).is_err());
    assert!(stranger.ledger.save_archive_mapping_template(&o.id,&t,&[],&p.fingerprint,NOW).is_err());
    f.edit(|db|{assert!(db.write(|cn|cn.execute("UPDATE archive_mapping_templates SET owner='foreign'",[]).map(|_|())).is_err());assert!(db.write(|cn|cn.execute("DELETE FROM archive_mapping_templates",[]).map(|_|())).is_err());});
    assert_eq!(f.ledger.archive_mapping_templates().unwrap(),vec![rule]);
    drop(f.ledger.0.take());let mut vault=ManagedVault::open(&f.parent.join(f.person.key()),f.keys.clone()).unwrap();
    vault.database().write(|cn|{cn.execute_batch("DROP TRIGGER archive_mapping_immutable_update; UPDATE archive_mapping_templates SET sha256='tampered';")?;Ok(())}).unwrap();drop(vault);
    let grant=f.cache.save_verified(&f.person,"corruption",&session(&f.person)).unwrap();
    let mut reopened=Ledger::open_identity(&f.parent,f.keys.clone(),&grant).unwrap();
    assert!(reopened.archive_mapping_templates().is_err());
    let backups=f._root.path().join("corrupt-backups");std::fs::create_dir(&backups).unwrap();
    assert!(reopened.backup_finance(&backups).is_err());
}

#[test]
fn archive_mapping_rule_registration_cannot_retroactively_reject_exact_legacy_source_retry() {
    let mut f=Fixture::new();let o=f.original(9104,ROW);let t=template("本人旧来源","v1",vec![1]);let c=confirmation(&o,t.clone());
    let legacy=archive(&mut f,&o,&c);assert!(legacy.archive_mapping_template.is_none());
    let mut later=t.clone();later.columns.swap(1,2);let p=table::preview(&o,&later,&[]).unwrap();assert!(p.rows[0].issues.is_empty());
    let rule=f.ledger.save_archive_mapping_template(&o.id,&later,&[],&p.fingerprint,NOW+1).unwrap();assert_ne!(rule.columns,t.columns);
    let exact=f.ledger.archive_reviewed_table("retry.txt".into(),o.document.clone(),normalized(&o,&c),NOW+2).unwrap();
    assert_eq!(serde_json::to_value(&exact).unwrap(),serde_json::to_value(&legacy).unwrap());
    for branch in 0..2 {
        let mut bad=normalized(&o,&c);
        if branch==0 {bad.values[0].quantity="3".parse().unwrap();} else {bad.trade_times[0].0+=1;}
        assert!(f.ledger.archive_reviewed_table("tampered-retry.txt".into(),o.document.clone(),bad,NOW+2).is_err(),"legacy retry must still reject normalized branch {branch}");
    }
    assert_eq!(serde_json::to_value(f.ledger.archive_table_receipt(&c).unwrap().unwrap()).unwrap(),serde_json::to_value(&legacy).unwrap());
    f.reopen();assert_eq!(serde_json::to_value(f.ledger.archive_reviewed_table("retry-again.txt".into(),o.document.clone(),normalized(&o,&c),NOW+3).unwrap()).unwrap(),serde_json::to_value(&legacy).unwrap());
    let fresh=f.original(9105,&ROW.replace("R1","R7"));let new_confirmation=confirmation(&fresh,t);
    assert!(f.ledger.archive_reviewed_table("new-conflict.txt".into(),fresh.document.clone(),normalized(&fresh,&new_confirmation),NOW+4).unwrap_err().contains("不可覆盖"));
    assert!(f.ledger.archive_table_receipt(&new_confirmation).unwrap().is_none());assert_eq!(f.count(),0);
}

#[test]
fn archive_table_consumers_and_independent_backup_restore_retain_validated_provenance() {
    archive_table_consumers_case(false);
}
#[test]
fn archive_table_multiline_consumers_reopen_backup_and_same_source_reference_dedupe() {
    archive_table_consumers_case(true);
}
fn archive_table_consumers_case(multiline:bool) {
    use nanfeng_storage::{financial_summary as s, portfolio_returns::scoped as r, research::decisions as d};
    let mut f=Fixture::new();
    let sell="R2 AAPL XNAS USD sell 2 15 0.1 0 2026-10-02T00:00:00Z 2026-10-03T00:00:00Z 中文卖出 30";
    let single_text=format!("本人原件\n{}\n{sell}",if multiline {ROW.replace("中文交易","中文😀交易")}else{ROW.into()});
    let body=if multiline {single_text.replace(" 中文😀交易 ","\n中文\n😀交易 ").replace(" 中文卖出 ","\n中文\n卖出 ")}else{single_text.clone()};
    let o=f.original(850,&body);
    let mut c=if multiline {
        let mut t=template("来源消费者A","multiline-v1",vec![2,5]);t.row_ranges=vec![table::RowRange{line:2,end_line:4},table::RowRange{line:5,end_line:7}];
        let mut at="本人原件\n".len();let mut corrections=vec![];
        for (line,description,record) in [(2,"中文\n😀交易",ROW),(5,"中文\n卖出",sell)] {
            let chunks=record.split_whitespace().take(11).chain([description,if line==2 {"25"}else{"30"}]).collect::<Vec<_>>();
            for (field,raw) in table::FIELDS.iter().zip(chunks) {let start=body[at..].find(raw).unwrap()+at;t.spans.push(table::FieldSpan{line,field:(*field).into(),byte_start:start as u64,byte_end:(start+raw.len()) as u64});at=start+raw.len();}
            corrections.push(table::Correction{line,field:"description".into(),value:description.replace('\n',""),reason:"对照合成原件确认描述排版换行，原文不改".into()});
        }
        let p=table::preview(&o,&t,&corrections).unwrap();assert!(p.rows.iter().all(|r|r.issues.is_empty()));assert_eq!(p.rows[0].cells[11].raw,"中文\n😀交易");
        table::Confirmation{original_id:o.id.clone(),original_sha256:o.document_sha256.clone(),scope:o.scope.clone(),template:t,corrections,expected_preview:p.fingerprint,checked:[2,5].into_iter().flat_map(|line|table::FIELDS.map(|field|format!("{line}:{field}"))).collect()}
    }else{confirmation(&o,template("来源消费者A","v1",vec![2,3]))};
    let file=archive(&mut f,&o,&c);
    if multiline {f.reopen();assert_eq!(f.ledger.archive_table_original(&o.id).unwrap(),o);assert_eq!(serde_json::to_value(f.ledger.archive_table_receipt(&c).unwrap().unwrap()).unwrap(),serde_json::to_value(&file).unwrap());let previous=c.clone();c.template.row_ranges[0].end_line=3;assert!(f.ledger.archive_table_receipt(&c).is_err());c=previous;}
    let mappings=f.mapping(&file);let review=f.ledger.prepare_file(&file.id,mappings,NOW).unwrap();let receipt=f.ledger.confirm_file_review(&review.id,decisions(&review,RowChoice::Import),NOW).unwrap();
    if multiline {let other=f.original(851,&single_text);let other_c=confirmation(&other,template("来源消费者A","single-v2",vec![2,3]));let other_file=archive(&mut f,&other,&other_c);let mappings=f.mapping(&other_file);let repeated=f.ledger.prepare_file(&other_file.id,mappings,NOW).unwrap();assert!(repeated.groups.iter().flat_map(|g|&g.preview.rows).all(|r|r.status==RowStatus::Duplicate));assert_eq!(f.count(),2);}
    let scope_preview=f.ledger.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft {label:"本人已清仓证券账户".into(),cash_accounts:vec![f.account.clone()],groups:vec![],reason:"明确现金及证券范围".into()},NOW+1).unwrap();
    let scope=f.ledger.finish_fund_portfolio_scope(&scope_preview,true,NOW+2).unwrap().unwrap();
    let query=r::Query {summary:s::Query {currency:"USD".into(),at_ms:NOW,known_ms:NOW+2,market_offset:0,market_max_age:86400000,fx_max_age:86400000,valuation_policy:s::ValuationPolicy::FundAssetsV3,fund_scope:Some(s::FundScopeQuery {id:scope.id,nav_max_age_ms:86400000})},from_ms:table::utc_ms("2026-09-30T00:00:00Z").unwrap()};
    let sources=f.ledger.portfolio_return_sources(&query).unwrap();assert_eq!(sources.opening.total,Some("1000".parse().unwrap()));assert_eq!(sources.closing.total,Some("1004.8".parse().unwrap()));assert!(sources.flows.is_empty());
    let p=f.ledger.prepare_portfolio_return(r::Draft {query:query.clone(),choices:vec![],points:vec![],reviewed:true,approximate_requested:false,reason:"独立金标：卖出净额29.9减买入成本25.1为4.8".into()},NOW+3).unwrap();let frozen=f.ledger.finish_portfolio_return(&p,true,NOW+4).unwrap().unwrap();assert_eq!(frozen.report.result.money_pnl,Some("4.8".parse().unwrap()));
    let contribution=f.ledger.portfolio_return_contribution(&frozen.id).unwrap();let attribution=contribution.security_attribution.as_ref().unwrap();assert!(attribution.issue.is_none(),"{:?}",attribution.issue);assert_eq!(attribution.total,Some("4.8".parse().unwrap()));assert_eq!(attribution.price,Some("5".parse().unwrap()));assert_eq!(attribution.fee,Some("-0.2".parse().unwrap()));assert_eq!(attribution.costs.len(),2);
    let costs=f.ledger.portfolio_return_trade_fee_tax_cost(&frozen.id).unwrap();assert_eq!(costs.total,Some("-0.2".parse().unwrap()));assert_eq!(costs.items.len(),2);
    let draft=d::Draft {snapshot_policy:d::SnapshotPolicy {market_offset:0,market_max_age:86400000,fx_max_age:86400000},parent:None,account:f.account.clone(),catalog:f.scope.catalog.clone(),instrument:f.scope.entity.clone(),decision_ms:None,research_ids:vec![],valuation_ids:vec![],opportunity_id:None,body:nanfeng_core::research::decisions::Body {currency:"USD".into(),listing:f.listing.clone(),listing_revision:1,title:"清仓后独立回顾".into(),stage:DecisionStage::Decision,action:nanfeng_core::research::decisions::Action::Watch,planned_price:None,planned_quantity:None,planned_amount:None,target_weight:None,missing_values:"回顾实际成交，不生成计划金额".into(),reason:"本人清仓回顾".into(),assumptions:"原始成交来源".into(),risks:"回顾有时点限制".into(),invalidation:"原件证据变化".into(),alternatives:"继续观察".into(),opportunity_cost:"保留现金".into(),validation_ms:NOW+86400000,validation_metric:"复核原件".into(),confidence:60,revision_reason:"首次记录".into(),staged_purchase:None}};
    let decision=f.ledger.prepare_typed_decision(draft.clone(),NOW+5).unwrap();assert_eq!(decision.sources.trades.len(),2);assert!(decision.sources.trades.iter().all(|t|t.source==table::declared_source(&c.template)));let published=f.ledger.finish_typed_decision(&decision,true,NOW+6).unwrap().unwrap();
    let before=serde_json::to_value(f.ledger.read(&f.account,NOW+7).unwrap()).unwrap();
    let backups=f._root.path().join("backups");std::fs::create_dir(&backups).unwrap();let backup=f.ledger.backup_finance(&backups).unwrap();let material=f.ledger.reveal_recovery(&backup.id).unwrap();let raw=std::fs::read(&backup.package_path).unwrap();assert!(!raw.windows("中文交易".len()).any(|w|w=="中文交易".as_bytes()));
    let grant=f.cache.save_verified(&f.person,"independent restore",&session(&f.person)).unwrap();let restored_root=f._root.path().join("independent-recovery");let wrong=profile("22222222222222222222222222222222");let wrong_grant=f.cache.save_verified(&wrong,"wrong owner",&session(&wrong)).unwrap();assert!(nanfeng_storage::financial_recovery::prepare(&restored_root,&wrong_grant,&raw,&material,NOW+8).is_err());assert!(nanfeng_storage::financial_recovery::prepare(&restored_root,&grant,&raw,"wrong material",NOW+8).is_err());
    drop(f.ledger.0.take());let independent_keys=Arc::new(TestKeys::default());let (pending,preview)=nanfeng_storage::financial_recovery::prepare(&restored_root,&grant,&raw,&material,NOW+8).unwrap();assert_eq!(preview.source_files,if multiline{2}else{1});let (mut restored,workspace)=pending.confirm(&preview.token,&grant,independent_keys.clone(),NOW+9).unwrap();
    assert_eq!(serde_json::to_value(restored.read(&f.account,NOW+7).unwrap()).unwrap(),before);assert_eq!(restored.archive_table_original(&o.id).unwrap(),o);assert_eq!(serde_json::to_value(restored.archive_table_receipt(&c).unwrap().unwrap()).unwrap(),serde_json::to_value(file).unwrap());assert_eq!(serde_json::to_value(restored.file_receipt(&receipt.file_id).unwrap().unwrap()).unwrap(),serde_json::to_value(receipt).unwrap());assert_eq!(serde_json::to_value(restored.portfolio_return_sources(&query).unwrap()).unwrap(),serde_json::to_value(sources).unwrap());assert_eq!(serde_json::to_value(restored.portfolio_return_contribution(&frozen.id).unwrap()).unwrap(),serde_json::to_value(contribution).unwrap());assert_eq!(serde_json::to_value(restored.portfolio_return_trade_fee_tax_cost(&frozen.id).unwrap()).unwrap(),serde_json::to_value(costs).unwrap());assert_eq!(restored.typed_decision_history().unwrap()[0].id,published.id);assert_eq!(restored.recovery_research_summary().unwrap().research_originals,if multiline{2}else{1});assert!(restored.archive_reviewed_table("blocked".into(),o.document.clone(),normalized(&o,&c),NOW+10).unwrap_err().contains("只读"));
    drop(restored);let mut reopened=nanfeng_storage::financial_recovery::open(&restored_root,&workspace.id,&grant,independent_keys.clone(),NOW+11).unwrap();assert_eq!(serde_json::to_value(reopened.read(&f.account,NOW+7).unwrap()).unwrap(),before);assert_eq!(reopened.archive_table_original(&o.id).unwrap().document,o.document);
    // Corruption is injected only into the disposable original fixture. Production triggers reject it.
    drop(reopened);f.edit(|db| {assert!(db.write(|tx|tx.execute("UPDATE financial_trade_sources SET source_line=999",[]).map(|_|())).is_err());db.write(|tx|{tx.execute_batch("DROP TRIGGER financial_sources_immutable_update; UPDATE financial_trade_sources SET source_line=999;")?;Ok(())}).unwrap()});
    assert!(f.ledger.read(&f.account,NOW+12).is_err());assert!(f.ledger.reporting_summary(&query.summary).is_err());assert!(f.ledger.portfolio_return_sources(&query).is_err());assert!(f.ledger.prepare_typed_decision(draft,NOW+12).is_err());
    assert!(f.ledger.portfolio_return_contribution(&frozen.id).unwrap_err().contains("来源行/映射版本不一致"),"corrupt source cannot certify additive return");
    assert!(f.ledger.portfolio_return_trade_fee_tax_cost(&frozen.id).unwrap_err().contains("来源行/映射版本不一致"));
    assert!(f.ledger.backup_finance(&backups).err().unwrap().contains("来源行/映射版本不一致"),"backup rejects corrupted sources before export");
    let mut recovered_vault=ManagedVault::open(&restored_root.join(&workspace.id),independent_keys.clone()).unwrap();recovered_vault.database().write(|tx|{tx.execute_batch("DROP TRIGGER financial_sources_immutable_update; UPDATE financial_trade_sources SET source_line=999;")?;Ok(())}).unwrap();drop(recovered_vault);
    assert!(nanfeng_storage::financial_recovery::open(&restored_root,&workspace.id,&grant,independent_keys,NOW+13).err().unwrap().contains("来源行/映射版本不一致"),"restore audit cannot authorize a broken file-source row");
}

#[test]
fn archive_table_encrypted_reopen_receipt_and_trade_provenance() {
    let mut f=Fixture::new();let o=f.original(801,&format!("本人原件\n{ROW}\n"));let c=confirmation(&o,template("本人来源A","v1",vec![2]));
    assert!(f.ledger.archive_table_receipt(&c).unwrap().is_none());let file=archive(&mut f,&o,&c);
    assert_eq!(f.count(),0);assert!(f.ledger.file_receipt(&file.id).unwrap().is_none());
    let json=serde_json::to_value(&file).unwrap();
    assert_eq!(json["archive_table_confirmation"]["confirmed_by"],f.person.user_id);
    assert!(json["archive_table_confirmation"]["confirmed_ms"].as_i64().unwrap()>0);
    assert_eq!(archive(&mut f,&o,&c).id,file.id);
    let read=f.ledger.archive_table_receipt(&c).unwrap().unwrap();assert_eq!(read.id,file.id);
    f.reopen();assert_eq!(f.ledger.archive_table_original(&o.id).unwrap(),o);
    let reopened=f.ledger.file_summary(&file.id).unwrap();assert_eq!(serde_json::to_value(reopened).unwrap(),json);
    let map=f.mapping(&file);let review=f.ledger.prepare_file(&file.id,map,NOW).unwrap();assert_eq!(f.count(),0);
    let ds=decisions(&review,RowChoice::Import);let receipt=f.ledger.confirm_file_review(&review.id,ds.clone(),NOW).unwrap();assert_eq!(f.count(),1);
    assert_eq!(serde_json::to_value(f.ledger.confirm_file_review(&review.id,ds,NOW+1).unwrap()).unwrap(),serde_json::to_value(&receipt).unwrap());
    f.reopen();assert_eq!(f.count(),1);let got=f.ledger.file_receipt(&file.id).unwrap().unwrap();assert_eq!(serde_json::to_value(got).unwrap(),serde_json::to_value(receipt).unwrap());
    let saved=f.ledger.read(&f.account,NOW).unwrap();let trade=&saved.trades[0];
    assert_eq!(trade.source,table::declared_source(&c.template));assert_eq!(saved.trade_source_locations[&trade.id].file_id,file.id);assert_eq!(saved.trade_source_locations[&trade.id].source_line,2);
    assert_eq!(saved.view.cash,"974.9".parse().unwrap());
    f.ledger.reporting_summary(&nanfeng_storage::financial_summary::Query {currency:"USD".into(),at_ms:NOW,known_ms:NOW,market_offset:0,market_max_age:86400000,fx_max_age:86400000,valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::LegacyV1,fund_scope:None}).expect("new file-source family must retain validated provenance in financial summary");
}

#[test]
fn archive_table_same_source_across_original_and_version_duplicates_other_source_requires_review() {
    let mut f=Fixture::new();let o=f.original(802,&format!("原件A\n{ROW}"));let c=confirmation(&o,template("本人来源A","v1",vec![2]));let file=archive(&mut f,&o,&c);let map=f.mapping(&file);let r=f.ledger.prepare_file(&file.id,map,NOW).unwrap();f.ledger.confirm_file_review(&r.id,decisions(&r,RowChoice::Import),NOW).unwrap();
    let o2=f.original(803,&format!("另一份原件\n备注\n{ROW}"));let c2=confirmation(&o2,template("本人来源A","v2",vec![3]));let file2=archive(&mut f,&o2,&c2);let map=f.mapping(&file2);let r2=f.ledger.prepare_file(&file2.id,map,NOW).unwrap();
    assert_eq!(r2.groups[0].preview.rows[0].status,RowStatus::Duplicate);assert!(f.ledger.confirm_file_review(&r2.id,decisions(&r2,RowChoice::Import),NOW).is_err());assert_eq!(f.count(),1);
    let c3=confirmation(&o2,template("本人来源B","v2",vec![3]));let file3=archive(&mut f,&o2,&c3);let map=f.mapping(&file3);let r3=f.ledger.prepare_file(&file3.id,map,NOW).unwrap();
    assert_eq!(r3.groups[0].preview.rows[0].status,RowStatus::NearDuplicate);assert!(f.ledger.confirm_file_review(&r3.id,decisions(&r3,RowChoice::Import),NOW).is_err());assert_eq!(f.count(),1);
    f.ledger.confirm_file_review(&r3.id,decisions(&r3,RowChoice::ImportDistinct),NOW).unwrap();assert_eq!(f.count(),2);f.reopen();assert_eq!(f.count(),2);
}

#[test]
fn archive_table_rejects_incomplete_authority_owner_and_tampered_normalization() {
    let mut f=Fixture::new();let o=f.original(804,&format!("原件\n{ROW}"));let c=confirmation(&o,template("本人来源A","v1",vec![2]));let good=normalized(&o,&c);
    for branch in 0..7 {let mut n=good.clone();let mut raw=o.document.clone();match branch {0=>{n.policy["archive_trade_table"]["checked"].as_array_mut().unwrap().pop();},1=>n.policy["archive_trade_table"]["scope"]["owner"]=serde_json::json!("foreign"),2=>n.policy["archive_trade_table"]["expected_preview"]=serde_json::json!("stale"),3=>n.values[0].fee="0".into(),4=>n.trade_times[0].0+=1,5=>raw=table::csv(&table::confirmed(&o,&c).unwrap()).unwrap().into_bytes(),_=>n.policy=serde_json::json!({})};assert!(f.ledger.archive_reviewed_table("bad.txt".into(),raw,n,NOW).is_err(),"branch {branch}");}
    assert!(f.ledger.recent_files().unwrap().is_empty());assert_eq!(f.count(),0);
    let file=archive(&mut f,&o,&c);let other=profile("22222222222222222222222222222222");let grant=f.cache.save_verified(&other,"other",&session(&other)).unwrap();let mut foreign=Ledger::open_identity(&f.parent,f.keys.clone(),&grant).unwrap();assert!(foreign.file_summary(&file.id).is_err());assert!(foreign.archive_table_receipt(&c).is_err());assert!(foreign.archive_table_original(&o.id).is_err());
    f.edit(|db| {
        let bytes:Vec<u8>=db.read(|db|db.query_row("SELECT normalized FROM financial_source_files WHERE id=?1",[&file.id],|r|r.get(0))).unwrap();
        let mut n:NormalizedFile=serde_json::from_slice(&bytes).unwrap();n.values[0].quantity="3".into();let b=serde_json::to_vec(&n).unwrap();
        assert!(db.write(|tx|tx.execute("UPDATE financial_source_files SET normalized=?1,normalized_sha256=?2 WHERE id=?3",rusqlite::params![&b,bytes_hash(&b),file.id])).is_err(),"immutable source must reject normal mutation");
        // Simulate out-of-band corruption only in this disposable vault, after proving the trigger.
        db.write(|tx| {tx.execute_batch("DROP TRIGGER financial_files_immutable_update")?;tx.execute("UPDATE financial_source_files SET normalized=?1,normalized_sha256=?2 WHERE id=?3",rusqlite::params![&b,bytes_hash(&b),file.id])?;Ok(())}).unwrap();
    });
    assert!(f.ledger.file_summary(&file.id).is_err());assert_eq!(f.count(),0);
}

#[test]
fn archive_table_transaction_failure_rolls_back_events_sources_and_receipt() {
    let mut f=Fixture::new();let o=f.original(805,&format!("原件\n{ROW}\n{}",ROW.replace("R1","R2")));let c=confirmation(&o,template("本人来源A","v1",vec![2,3]));let file=archive(&mut f,&o,&c);let map=f.mapping(&file);f.ledger.prepare_file(&file.id,map,NOW).unwrap();assert_eq!(f.count(),0);
    f.edit(|db|db.write(|tx|tx.execute_batch("CREATE TRIGGER fail_second_table_source BEFORE INSERT ON financial_trade_sources WHEN NEW.source_line=3 BEGIN SELECT RAISE(ABORT,'injected table commit failure'); END;")).unwrap());
    let map=f.mapping(&file);let r=f.ledger.prepare_file(&file.id,map,NOW).unwrap();
    let accepted=|r:&FileReview|r.groups.iter().map(|g|FileDecision {batch_id:g.batch_id.clone(),decisions:g.preview.rows.iter().map(|r|RowDecision {candidate_id:r.row.id.clone(),choice:if r.status==RowStatus::NearDuplicate {RowChoice::ImportDistinct}else{RowChoice::Import},reason:"本人对照两份Reference确认独立真实成交".into()}).collect()}).collect();
    assert!(f.ledger.confirm_file_review(&r.id,accepted(&r),NOW).unwrap_err().contains("injected table commit failure"));assert_eq!(f.count(),0);assert!(f.ledger.file_receipt(&file.id).unwrap().is_none());
    f.edit(|db|{for sql in ["SELECT count(*) FROM financial_trade_sources","SELECT count(*) FROM trade_executions","SELECT count(*) FROM financial_file_commits","SELECT count(*) FROM import_batch_facts WHERE kind='commit'"] {let count:i64=db.read(|db|db.query_row(sql,[],|r|r.get(0))).unwrap();assert_eq!(count,0,"rollback {sql}");}db.write(|tx|tx.execute_batch("DROP TRIGGER fail_second_table_source")).unwrap();});
    let map=f.mapping(&file);let r=f.ledger.prepare_file(&file.id,map,NOW).unwrap();
    f.ledger.confirm_file_review(&r.id,accepted(&r),NOW).unwrap();assert_eq!(f.count(),2);f.reopen();assert_eq!(f.count(),2);
}

// Fully encoded PNG, but frozen words are independent synthetic metadata, not an OCR accuracy claim.
fn encoded_png() -> Vec<u8> {
    fn chunk(out:&mut Vec<u8>, name:&[u8;4], data:&[u8]) {
        out.extend((data.len() as u32).to_be_bytes());let start=out.len();out.extend(name);out.extend(data);
        let mut crc=!0u32;for b in &out[start..] {crc^=*b as u32;for _ in 0..8 {crc=(crc>>1)^if crc&1!=0 {0xedb88320}else{0};}}out.extend((!crc).to_be_bytes());
    }
    let pixels=vec![0u8;257*64];let size=pixels.len() as u16;
    let mut z=vec![0x78,0x01,0x01];z.extend(size.to_le_bytes());z.extend((!size).to_le_bytes());z.extend(&pixels);
    let (mut a,mut b)=(1u32,0u32);for p in &pixels {a=(a+*p as u32)%65521;b=(b+a)%65521;}z.extend(((b<<16)|a).to_be_bytes());
    let mut png=b"\x89PNG\r\n\x1a\n".to_vec();let mut header=256u32.to_be_bytes().to_vec();header.extend(64u32.to_be_bytes());header.extend([8,0,0,0,0]);chunk(&mut png,b"IHDR",&header);chunk(&mut png,b"IDAT",&z);chunk(&mut png,b"IEND",&[]);png
}
fn frozen_image(_png:&[u8], reviewed:bool) -> ArchiveExtraction {
    let bounds:Vec<_>=(0..13).map(|i|[10+i*15,20,20+i*15,30]).collect();
    ArchiveExtraction {format:"png".into(),parser_version:PNG_TRANSFORM_VERSION.into(),text:ROW.into(),text_sha256:bytes_hash(ROW.as_bytes()),paragraphs:vec![ArchiveParagraph {number:1,byte_start:0,byte_end:ROW.len() as u32}],pages:vec![],pdf_scan:None,image_ocr:Some(ArchiveImageOcr {candidate_id:"a".repeat(32),width:256,height:64,language:"zh-Hans-CN".into(),reviewed,words:ROW.split_whitespace().zip(&bounds).map(|(text,b)|ArchiveOcrWord {line:1,text:text.into(),bounds:*b}).collect(),processing:Some(ArchiveImageProcessing {rotation_quarters:0,scale_divisor:1,crop_bounds:None,rectification:None,processed_width:256,processed_height:64,processed_bounds:bounds}),orientation:None})}
}
#[test]
fn archive_table_png_pdf_frozen_utf8_true_page_three_bounds_and_exact_raw_reopen() {
    let mut f=Fixture::new();let png=encoded_png();let mut image=frozen_image(&png,true);assert!(valid_image_ocr(&png,&image,true));
    for is_pdf in [false,true] {
        // PDF envelope validates archive replay; renderer/actual OCR are separate Native contracts.
        let raw=if is_pdf {b"%PDF-1.7\nsynthetic two-page frozen archive envelope".to_vec()}else{png.clone()};
        let extraction=if is_pdf {
            let text=format!("封面\n{ROW}");let crop=[0,0,128000,32000];
            let blank=ArchivePdfScanPage {number:1,crop_box_millipoints:crop,rotation_quarters:0,kind:"text_layer".into(),text:"封面".into(),render_png:vec![],render_sha256:String::new(),render_width:0,render_height:0,processed_width:0,processed_height:0,crop_processing:None,rectification_processing:None,extraction:None,pdf_bounds:vec![]};
            image.image_ocr.as_mut().unwrap().reviewed=false;
            let scan=ArchivePdfScanPage {number:2,crop_box_millipoints:crop,rotation_quarters:0,kind:"ocr_text".into(),text:ROW.into(),render_png:png.clone(),render_sha256:bytes_hash(&png),render_width:256,render_height:64,processed_width:256,processed_height:64,crop_processing:None,rectification_processing:None,extraction:Some(Box::new(image.clone())),pdf_bounds:(0..13).map(|i|[5000+i*7500,17000,10000+i*7500,22000]).collect()};
            ArchiveExtraction {format:"pdf".into(),parser_version:PDF_SCAN_VERSION.into(),text_sha256:bytes_hash(text.as_bytes()),text,paragraphs:vec![],pages:vec![ArchiveParagraph {number:1,byte_start:0,byte_end:6},ArchiveParagraph {number:2,byte_start:7,byte_end:7+ROW.len() as u32}],image_ocr:None,pdf_scan:Some(ArchivePdfScan {candidate_id:"a".repeat(32),original_sha256:bytes_hash(&raw),plan_version:"pdfjs-6.3.289-scan-plan-v1".into(),worker_version:"windows-pdf-scan-worker-v1".into(),language:"zh-Hans-CN".into(),processing:ImageProcessingOptions {rotation_quarters:0,scale_divisor:1},reviewed:true,pages:vec![blank,scan]})}
        } else {image.clone()};
        let o=OriginalReport {id:format!("{:032x}",810+u32::from(is_pdf)),scope:f.scope.clone(),canonical_source:SourceReference::Archive("本人合成冻结档案".into()),published_ms:20,collected_ms:30,document_sha256:bytes_hash(&raw),document:raw.clone(),archive_extraction:Some(extraction)};
        assert!(valid_import_original(&o));f.ledger.research_save(&ResearchFact::Original(o.clone()),true,40).unwrap();let line=if is_pdf {2}else{1};let c=confirmation(&o,template("本人来源A","v1",vec![line]));let file=archive(&mut f,&o,&c);
        let p=file.archive_table.as_ref().unwrap();let cell=p.rows[0].cells.iter().find(|c|c.field=="description").unwrap();assert_eq!(cell.raw,"中文交易");let start=ROW.find("中文交易").unwrap() as u64+if is_pdf {7}else{0};assert_eq!((cell.byte_start,cell.byte_end),(Some(start),Some(start+12)));assert_eq!(cell.page,if is_pdf {Some(2)}else{None});assert_eq!(cell.regions.len(),1);assert_eq!(cell.regions[0].original_bounds,[175,20,185,30]);assert_eq!(cell.regions[0].processed_bounds,Some([175,20,185,30]));assert_eq!(cell.regions[0].pdf_bounds,if is_pdf {Some([87500,17000,92500,22000])}else{None});
        let id=file.id.clone();f.edit(|db| {let stored:Vec<u8>=db.read(|db|db.query_row("SELECT raw FROM financial_source_files WHERE id=?1",[&id],|r|r.get(0))).unwrap();assert_eq!(stored,raw);});assert_eq!(f.ledger.archive_table_original(&o.id).unwrap(),o);assert_eq!(f.ledger.file_summary(&id).unwrap().archive_table,Some(p.clone()));assert_eq!(f.count(),0);
    }
}

#[test]
fn archive_table_same_reference_with_changed_security_mapping_is_source_conflict() {
    let mut f=Fixture::new();let o=f.original(806,&format!("原件\n{ROW}"));let c=confirmation(&o,template("本人来源A","v1",vec![2]));let file=archive(&mut f,&o,&c);let map=f.mapping(&file);let r=f.ledger.prepare_file(&file.id,map,NOW).unwrap();f.ledger.confirm_file_review(&r.id,decisions(&r,RowChoice::Import),NOW).unwrap();
    let s=f.ledger.define_security("MSFT","XNAS","USD","合成MSFT","另一证券身份",InstrumentKind::Stock,"America/New_York",1,13).unwrap();
    let changed=f.original(807,&format!("原件声明改为另一证券\n{}",ROW.replace("AAPL","MSFT")));let c=confirmation(&changed,template("本人来源A","v2",vec![2]));let file=archive(&mut f,&changed,&c);
    let r=f.ledger.prepare_file(&file.id,vec![Mapping {group:file.groups[0].id.clone(),account:f.account.clone(),listing:s.listing}],NOW).unwrap();
    assert_eq!(r.groups[0].preview.rows[0].status,RowStatus::Conflict,"same declared source/account/Reference must not acquire a new identity through mapping");
    assert!(f.ledger.confirm_file_review(&r.id,decisions(&r,RowChoice::Import),NOW).is_err());assert!(f.ledger.confirm_file_review(&r.id,decisions(&r,RowChoice::ImportDistinct),NOW).is_err());assert_eq!(f.count(),1);
}
