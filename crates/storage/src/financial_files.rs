//! Reviewed broker files use the existing import batch owner and the current financial vault.
use crate::{
    credentials::{KeyId, KeyRepository},
    import_batches as store,
    ledger_workflow::{Ledger, SecurityInfo},
};
use nanfeng_core::{
    broker_csv::{Document, VERSION},
    import_batches::*,
    import_sessions::SyntheticTradeTemplate,
    research::bytes_hash,
    trade_executions::TradeExecution,
};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|v| v.to_string()).map_err(err)
}
pub(crate) fn is_file_trade_source(source: &str) -> bool {
    source == VERSION || source == nanfeng_core::broker_flex_normalize::VERSION || source.strip_prefix("declared-archive-table:")
        .is_some_and(|id| id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()))
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchiveTableConfirmationAudit {
    pub confirmed_by: String,
    pub confirmed_ms: i64,
    pub original_id: String,
    pub original_sha256: String,
    pub preview_fingerprint: String,
}
pub fn group(source_account: &str, symbol: &str, venue: &str, currency: &str) -> String {
    bytes_hash(&serde_json::to_vec(&(source_account, symbol, venue, currency)).unwrap())[..32]
        .into()
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NormalizedValues {
    pub quantity: String,
    pub fee: String,
    pub tax: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NormalizedFile {
    pub document: Document,
    pub trade_times: Vec<(i64, i64)>,
    pub balance_times: Vec<i64>,
    pub values: Vec<NormalizedValues>,
    pub policy: serde_json::Value,
}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct BrokerTradeBinding{raw_id:String,account:String,period:String,parser_version:String}
fn replay_broker_month_trades(db:&crate::vault::EncryptedDatabase,owner:&str,raw:&[u8],n:&NormalizedFile)->Result<Option<Document>,String>{
 if n.document.version!=nanfeng_core::broker_flex_normalize::VERSION{return Ok(None)}
 let binding:BrokerTradeBinding=serde_json::from_value(n.policy.get("broker_flex_month").ok_or("缺月报原件绑定")?.clone()).map_err(err)?;
 let policy:nanfeng_core::broker_flex_normalize::TradeTimePolicy=serde_json::from_value(n.policy.get("time_policy").ok_or("缺本人时间与费用解释")?.clone()).map_err(err)?;
 let meta=crate::broker_months::metadata(db,owner,&binding.raw_id)?.ok_or("月报原件不存在")?;
 if !meta.envelope_accepted||meta.format!="flex_xml"||meta.account!=binding.account||meta.period!=binding.period||meta.sha256!=bytes_hash(raw)||binding.parser_version!=nanfeng_core::broker_flex_normalize::VERSION{return Err("月报原件或解析版本不匹配".into())}
 let source=crate::broker_months::read_raw(db,owner,&binding.raw_id)?;if source.as_slice()!=raw{return Err("月报原件内容不匹配".into())}
 let projected=nanfeng_core::broker_flex_normalize::project_trades(raw,&binding.period,&binding.account,&policy).map_err(|e|format!("月报成交解释未通过：{e:?}"))?;
 let values:Vec<NormalizedValues>=projected.values.into_iter().map(|v|NormalizedValues{quantity:v.quantity,fee:v.fee,tax:v.tax}).collect();
 if projected.trade_times!=n.trade_times||!n.balance_times.is_empty()||serde_json::to_vec(&values).map_err(err)?!=serde_json::to_vec(&n.values).map_err(err)?{return Err("本人解释与来源数值不能重放".into())}
 Ok(Some(projected.document))
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub source_account: String,
    pub symbol: String,
    pub venue: String,
    pub currency: String,
    pub lines: Vec<usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileSummary {
    pub id: String,
    pub name: String,
    pub raw_sha256: String,
    pub parser: String,
    pub activity_source_account: Option<String>,
    pub groups: Vec<Group>,
    pub document: Document,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_table: Option<nanfeng_core::archive_trade_table::Preview>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_table_confirmation: Option<ArchiveTableConfirmationAudit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_mapping_template: Option<crate::archive_mapping_templates::Rule>,
}
#[derive(Default)]
struct BrokerAccountMappings {
    by_source: BTreeMap<(String, String), String>,
    by_account: BTreeMap<String, String>,
}
impl BrokerAccountMappings {
    fn insert(&mut self, source: &str, currency: &str, account: &str) -> Result<(), String> {
        if source.trim().is_empty() || currency.trim().is_empty() || account.trim().is_empty() {
            return Err("已确认的券商来源账户归属不完整".into());
        }
        let key = (source.to_owned(), currency.to_owned());
        if self.by_source.get(&key).is_some_and(|prior| prior != account)
            || self.by_account.get(account).is_some_and(|prior| prior != source) {
            return Err("已确认的券商来源账户与本地账户归属冲突，停止新导入或核对".into());
        }
        self.by_source.insert(key, account.to_owned());
        self.by_account.insert(account.to_owned(), source.to_owned());
        Ok(())
    }
    fn permits(&self, source: &str, currency: &str, account: &str) -> bool {
        !self.by_source.get(&(source.to_owned(), currency.to_owned())).is_some_and(|prior| prior != account)
            && !self.by_account.get(account).is_some_and(|prior| prior != source)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImportSourceLocation {
    pub file_id: String,
    pub source_line: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub group: String,
    pub account: String,
    pub listing: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GroupReview {
    pub mapping: Mapping,
    pub batch_id: String,
    pub preview: ImportPreview,
    pub source_lines: Vec<usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileReview {
    pub id: String,
    pub file: FileSummary,
    pub groups: Vec<GroupReview>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileDecision {
    pub batch_id: String,
    pub decisions: Vec<RowDecision>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileReceipt {
    pub file_id: String,
    pub review_id: String,
    pub commits: Vec<ImportCommit>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CashCheck {
    pub file_id: String,
    pub account: String,
    pub currency: String,
    pub cutoff_ms: i64,
    pub source: String,
    pub raw_sha256: String,
    pub status: nanfeng_core::import_reconciliation::ReconciliationStatus,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityCashComparison {
    pub file_id: String,
    pub source_name: String,
    pub source_line: usize,
    pub source_account: String,
    pub source_report_date: String,
    pub account: String,
    pub currency: String,
    pub cutoff_ms: i64,
    pub offset_minutes: i32,
    pub raw_sha256: String,
    pub source_total: nanfeng_core::decimal::DecimalValue,
    pub mapping_evidence: String,
    pub status: nanfeng_core::cash_reconciliation::Reconciliation,
}
pub const ACTIVITY_CASH_IMPORT_SCHEMA: &str = include_str!("activity_cash_import.sql");
pub(crate) const ACTIVITY_CASH_SOURCE: &str = "ibkr-activity-deposit-withdrawal-v1";
const ACTIVITY_CASH_REVERSAL_SOURCE: &str = "ibkr-activity-deposit-withdrawal-reversal-v1";
pub(crate) fn activity_cash_reversal_evidence(target: &str, reason: &str) -> nanfeng_core::events::Evidence {
    nanfeng_core::events::Evidence {
        source: ACTIVITY_CASH_REVERSAL_SOURCE.into(), natural_key: target.into(),
        version: "v1".into(), raw: reason.as_bytes().to_vec(),
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ActivityCashProvenance {
    file_id: String,
    raw_sha256: String,
    source_line: usize,
    source_account: String,
    account: String,
    currency: String,
    settlement_date: String,
    amount: nanfeng_core::decimal::DecimalValue,
    effective_ms: i64,
    offset_minutes: i32,
    mapping_evidence: String,
    distinct_reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityCashImportPreview {
    pub token: String,
    pub file_id: String,
    pub raw_sha256: String,
    pub source_line: usize,
    pub source_account: String,
    pub source_report_date: String,
    pub account: String,
    pub currency: String,
    pub settlement_date: String,
    pub description: String,
    pub amount: nanfeng_core::decimal::DecimalValue,
    pub effective_ms: i64,
    pub offset_minutes: i32,
    pub mapping_evidence: String,
    pub before_cash: nanfeng_core::decimal::DecimalValue,
    pub projected_cash: nanfeng_core::decimal::DecimalValue,
    pub possible_duplicate_events: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityCashImportReceipt {
    pub event_id: String,
    pub file_id: String,
    pub raw_sha256: String,
    pub source_line: usize,
    pub source_account: String,
    pub account: String,
    pub currency: String,
    pub settlement_date: String,
    pub amount: nanfeng_core::decimal::DecimalValue,
    pub effective_ms: i64,
    pub offset_minutes: i32,
    pub mapping_evidence: String,
    pub distinct_reason: String,
    pub recorded_ms: i64,
    pub reversed: bool,
    pub reversal: Option<ActivityCashReversalReceipt>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityCashReversalReceipt {
    pub event_id: String,
    pub reason: String,
    pub recorded_ms: i64,
}
#[derive(Clone, Debug)]
pub(crate) struct PendingActivityCashImport {
    pub preview: ActivityCashImportPreview,
    pub basis: String,
}
fn activity_cash_key(raw_sha256: &str, source_line: usize) -> String {
    format!("{raw_sha256}:{source_line}")
}
pub(crate) fn activity_cash_event(
    preview: &ActivityCashImportPreview, event_id: String, order: u32, distinct_reason: &str,
) -> Result<nanfeng_core::events::NewEvent, String> {
    use nanfeng_core::events::{Action, CashFact, Evidence, NewEvent};
    let provenance = ActivityCashProvenance {
        file_id:preview.file_id.clone(), raw_sha256:preview.raw_sha256.clone(),
        source_line:preview.source_line, source_account:preview.source_account.clone(),
        account:preview.account.clone(), currency:preview.currency.clone(),
        settlement_date:preview.settlement_date.clone(), amount:preview.amount,
        effective_ms:preview.effective_ms, offset_minutes:preview.offset_minutes,
        mapping_evidence:preview.mapping_evidence.clone(), distinct_reason:distinct_reason.into(),
    };
    Ok(NewEvent { id:event_id, evidence:Evidence {
        source:ACTIVITY_CASH_SOURCE.into(),
        natural_key:activity_cash_key(&preview.raw_sha256, preview.source_line),
        version:"v1".into(), raw:serde_json::to_vec(&provenance).map_err(err)?,
    }, action:Action::Record { fact:CashFact { amount:preview.amount,
        currency:preview.currency.clone(), effective_ms:preview.effective_ms,
        order, order_domain:ACTIVITY_CASH_SOURCE.into(),
    } } })
}
pub(crate) fn activity_cash_return_proof(
    evidence: &nanfeng_core::events::Evidence,
) -> Result<Option<String>, String> {
    if evidence.source != ACTIVITY_CASH_SOURCE { return Ok(None); }
    let source: ActivityCashProvenance = serde_json::from_slice(&evidence.raw).map_err(crate::parser_feedback::readback)?;
    if evidence.version != "v1" || source.file_id.is_empty() || source.source_line == 0
        || source.raw_sha256.len() != 64
        || !source.raw_sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
        || evidence.natural_key != activity_cash_key(&source.raw_sha256, source.source_line) {
        return Err("活动报表现金事件的原文定位证据不一致".into());
    }
    Ok(Some(format!("activity-cash:{}:{}:{}", source.file_id, source.raw_sha256, source.source_line)))
}
#[derive(Serialize)]
pub struct BackupInfo {
    pub id: String,
    pub package_path: String,
    pub manifest: crate::recovery::BackupManifest,
}
#[derive(Serialize)]
pub struct RecoveryMaterialHandle {
    pub id: String,
    pub package_path: String,
}
#[derive(Serialize)]
pub struct BackupPackage {
    pub id: String,
    pub package_path: String,
    pub bytes: u64,
    pub sha256: String,
}
#[derive(Serialize)]
pub struct RestoredInfo {
    pub location: String,
    pub snapshots: Vec<crate::ledger_workflow::Snapshot>,
}
impl<K: KeyRepository> Ledger<K> {
    pub fn archive_reviewed_table(&mut self, name: String, raw: Vec<u8>, mut normalized: NormalizedFile, now: i64) -> Result<FileSummary, String> {
        self.financial_writable()?;
        if !(0..=253_402_300_799_999).contains(&now) { return Err("字段确认时间无效".into()); }
        let c: nanfeng_core::archive_trade_table::Confirmation = serde_json::from_value(
            normalized.policy.get("archive_trade_table").ok_or("缺逐字段确认")?.clone()).map_err(crate::parser_feedback::readback_value)?;
        let o = self.archive_table_original(&c.original_id)?;
        nanfeng_core::archive_trade_table::confirmed(&o, &c)?;
        if raw != o.document { return Err("派生表必须保存精确原件".into()); }
        // Preserve the frozen instance rule, while still validating every normalized retry below.
        let prior = self.archive_table_receipt(&c)?;
        let rule = if let Some(saved) = &prior { saved.archive_mapping_template.clone() }
            else { crate::archive_mapping_templates::binding(self.vault.database(), &self.owner, &c.template)? };
        if let Some(rule) = rule {
            normalized.policy["archive_mapping_template"] = serde_json::to_value(rule).map_err(err)?;
        } else if normalized.policy.get("archive_mapping_template").is_some() {
            return Err("该来源实例没有已保存模板审计，不能追溯添加规则".into());
        }
        normalized.policy["archive_table_confirmation"] = serde_json::to_value(ArchiveTableConfirmationAudit {
            confirmed_by: self.owner.clone(), confirmed_ms: now, original_id: c.original_id.clone(),
            original_sha256: c.original_sha256.clone(), preview_fingerprint: c.expected_preview.clone(),
        }).map_err(err)?;
        let parsed = self.replay_archive_table(&raw, &normalized)?.ok_or("缺派生表")?.0;
        if serde_json::to_vec(&parsed).map_err(err)? != serde_json::to_vec(&normalized.document).map_err(err)? { return Err("解析来源不一致".into()); }
        if let Some(prior) = prior { return Ok(prior); }
        self.archive_file(name, raw, normalized)
    }
    pub fn archive_table_receipt(&mut self,c:&nanfeng_core::archive_trade_table::Confirmation)->Result<Option<FileSummary>,String>{
        let o=self.archive_table_original(&c.original_id)?;
        nanfeng_core::archive_trade_table::confirmed(&o,c)?;
        let ids:Vec<String>=self.vault.database().read(|db|db.prepare("SELECT id FROM financial_source_files WHERE owner=?1 AND raw_sha256=?2 ORDER BY rowid")?.query_map(params![self.owner,c.original_sha256],|r|r.get(0))?.collect()).map_err(err)?;
        for id in ids {let (_,_,n)=self.file(&id)?;if n.policy.get("archive_trade_table").is_some_and(|value|serde_json::from_value::<nanfeng_core::archive_trade_table::Confirmation>(value.clone()).ok().as_ref()==Some(c)){return self.file_summary(&id).map(Some)}}
        Ok(None)
    }
    pub fn archive_table_original(&mut self, id:&str) -> Result<nanfeng_core::research::OriginalReport,String> {
        archive_table_original(self.vault.database(),&self.owner,id)
    }
    fn replay_archive_table(&mut self,raw:&[u8],n:&NormalizedFile)->Result<Option<(Document,nanfeng_core::archive_trade_table::Preview)>,String>{
        replay_archive_table(self.vault.database(),&self.owner,raw,n)
    }
}
pub(crate) fn archive_table_original(db:&crate::vault::EncryptedDatabase,owner:&str,id:&str)->Result<nanfeng_core::research::OriginalReport,String>{
        db.read(|cn|Ok(archive_original_connection(cn,owner,id))).map_err(err)?
}
pub(crate) fn archive_original_connection(cn:&rusqlite::Connection,owner:&str,id:&str)->Result<nanfeng_core::research::OriginalReport,String>{
        let fact=crate::research::load_fact_connection(cn,id).map_err(err)?;
        let nanfeng_core::research::ResearchFact::Original(o)=fact else{return Err("来源必须是已归档原件".into())};
        if o.scope.owner!=owner || !nanfeng_core::research::valid_import_original(&o){return Err("原件不属于当前身份或冻结来源无效".into())}
        Ok(o)
    }
/// Historical read of the original confirmation facts, not a new mapping store.
/// Later confirmations must not upgrade an earlier Unknown receipt.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct BrokerCashPrefix{pub account:String,pub through_seq:i64,pub sha256:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct BrokerConfirmationPrefix{pub cash:Vec<BrokerCashPrefix>,pub files:Vec<String>}
pub(crate) fn broker_confirmation_prefix(db:&crate::vault::EncryptedDatabase,owner:&str)->Result<BrokerConfirmationPrefix,String>{
    let mut cash=vec![];
    for account in crate::ledger_workflow::read_accounts(db)?{
        let context=nanfeng_core::events::AccountContext{owner:owner.into(),account:account.id.clone(),currency:account.currency};
        let journal=db.read_domain(|cn|crate::events::load(cn,&context)).map_err(err)?;
        cash.push(BrokerCashPrefix{account:account.id,through_seq:journal.records().last().map_or(0,|e|e.seq),sha256:bytes_hash(&serde_json::to_vec(journal.records()).map_err(err)?)});
    }
    cash.sort_by(|a,b|a.account.cmp(&b.account));
    let files=db.read(|cn|cn.prepare("SELECT f.id FROM financial_source_files f JOIN financial_file_commits c ON c.file_id=f.id WHERE f.owner=?1 ORDER BY f.id")?.query_map([owner],|r|r.get(0))?.collect()).map_err(err)?;
    Ok(BrokerConfirmationPrefix{cash,files})
}
pub(crate) fn confirmed_broker_account_at(db:&crate::vault::EncryptedDatabase,owner:&str,source:&str,currency:&str,known_ms:i64,prefix:Option<&BrokerConfirmationPrefix>)->Result<Option<String>,String>{
    if let Some(p)=prefix{if p.cash.windows(2).any(|w|w[0].account>=w[1].account)||p.files.windows(2).any(|w|w[0]>=w[1])||p.cash.iter().any(|v|v.through_seq<0){return Err("BROKER_POSITION_CONFIRMATION_PREFIX_INVALID".into())}}
    let reader=FileReader{db,owner};let mut mappings=reader.confirmed_flex_mappings_at(known_ms,prefix.map(|p|p.files.as_slice()))?;
    let accounts=crate::ledger_workflow::read_accounts(db)?;
    if prefix.is_some_and(|p|p.cash.iter().any(|v|!accounts.iter().any(|a|a.id==v.account))){return Err("BROKER_POSITION_CONFIRMATION_PREFIX_INVALID".into())}
    for account in accounts {
        let bound=prefix.and_then(|p|p.cash.iter().find(|v|v.account==account.id));
        if prefix.is_some()&&bound.is_none(){continue}
        let context=nanfeng_core::events::AccountContext{owner:owner.into(),account:account.id.clone(),currency:account.currency.clone()};
        let journal=db.read_domain(|cn|crate::events::load(cn,&context)).map_err(err)?;
        let prior:Vec<_>=journal.records().iter().filter(|e|bound.is_none_or(|b|e.seq<=b.through_seq)).cloned().collect();
        if bound.is_some_and(|b|prior.last().map_or(0,|e|e.seq)!=b.through_seq||serde_json::to_vec(&prior).is_ok_and(|bytes|bytes_hash(&bytes)!=b.sha256)){return Err("BROKER_POSITION_CONFIRMATION_PREFIX_INVALID".into())}
        db.read_domain(|cn|crate::broker_economic_events::validate_reviewed_journal(cn,&context,&journal)).map_err(err)?;
        for event in prior.iter().filter(|e|e.revision==1&&e.recorded_ms<=known_ms){
            let evidence=&event.event.evidence;
            if evidence.source==ACTIVITY_CASH_SOURCE {
                activity_cash_return_proof(evidence)?;
                let p:ActivityCashProvenance=serde_json::from_slice(&evidence.raw).map_err(err)?;
                let (_,raw,n)=reader.file(&p.file_id)?;
                let row=n.document.activity_cash_flows.iter().find(|r|r.line==p.source_line).ok_or("活动报表现金回执原文行缺失")?;
                let fact=event.event.action.fact().ok_or("活动报表现金回执缺少原事实")?;
                if p.raw_sha256!=bytes_hash(&raw)||p.source_account!=nanfeng_core::holding_source::activity_source_account(&raw)?||p.account!=account.id||p.currency!=account.currency||row.currency!=p.currency||row.amount.parse::<nanfeng_core::decimal::DecimalValue>().map_err(err)?!=p.amount||fact.amount!=p.amount||fact.currency!=p.currency||fact.effective_ms!=p.effective_ms{return Err("活动报表现金回执与原文或账户不一致".into())}
                mappings.insert(&p.source_account,&p.currency,&p.account)?;
            }else if evidence.source==crate::broker_economic_events::SOURCE {
                let (p,_)=crate::broker_economic_events::decode(evidence)?;
                let parsed=crate::broker_months::load_parsed(db,owner,&p.raw_id,&p.parser_version)?.ok_or("BROKER_ECONOMIC_RECEIPT_SOURCE_MISSING")?;
                let fact=event.event.action.fact().ok_or("BROKER_ECONOMIC_RECEIPT_INTEGRITY")?;
                if parsed.raw_sha256!=p.raw_sha256||crate::broker_economic_events::source_record(&parsed,&p.kind,&p.record.stable_id)?!=p.record||p.mapping.account!=account.id||p.record.money.currency!=account.currency||fact.amount!=p.record.money.amount||fact.currency!=account.currency||fact.effective_ms!=p.effective_ms{return Err("BROKER_ECONOMIC_RECEIPT_INTEGRITY".into())}
                mappings.insert(&p.record.account,&p.record.money.currency,&p.mapping.account)?;
            }
        }
    }
    Ok(mappings.by_source.get(&(source.into(),currency.into())).cloned())
}
fn replay_archive_table(db:&crate::vault::EncryptedDatabase,owner:&str,raw:&[u8],n:&NormalizedFile)->Result<Option<(Document,nanfeng_core::archive_trade_table::Preview)>,String>{
        let Some(value)=n.policy.get("archive_trade_table") else {
            if n.document.version==nanfeng_core::archive_trade_table::VERSION{return Err("派生表缺少原件与逐字段确认".into())}
            return Ok(None)
        };
        let c:nanfeng_core::archive_trade_table::Confirmation=serde_json::from_value(value.clone()).map_err(crate::parser_feedback::readback_value)?;
        let o=archive_table_original(db,owner,&c.original_id)?;
        if raw!=o.document{return Err("派生表必须保存精确原件，不能以生成CSV替代".into())}
        let p=nanfeng_core::archive_trade_table::confirmed(&o,&c)?;
        if let Some(value) = n.policy.get("archive_mapping_template") {
            let stored: crate::archive_mapping_templates::Rule = serde_json::from_value(value.clone()).map_err(crate::parser_feedback::readback_value)?;
            if crate::archive_mapping_templates::binding(db,owner,&c.template)?.as_ref() != Some(&stored) {
                return Err("派生来源的模板版本审计不一致".into());
            }
        }
        let audit: ArchiveTableConfirmationAudit = serde_json::from_value(n.policy.get("archive_table_confirmation").ok_or("派生表缺本人确认审计")?.clone()).map_err(crate::parser_feedback::readback_value)?;
        if audit.confirmed_by != owner || !(0..=253_402_300_799_999).contains(&audit.confirmed_ms)
            || audit.original_id != c.original_id || audit.original_sha256 != c.original_sha256 || audit.preview_fingerprint != p.fingerprint {
            return Err("字段确认身份、时间或精确候选审计不一致".into());
        }
        let csv=nanfeng_core::archive_trade_table::csv(&p)?;
        let mut d=nanfeng_core::broker_csv::parse(csv.as_bytes())?;
        if !d.issues.is_empty(){return Err("字段结构未通过导入适配校验".into())}
        d.version=nanfeng_core::archive_trade_table::VERSION.into();
        for (r,s) in d.rows.iter_mut().zip(&p.rows){r.line=s.line as usize}
        if n.trade_times.len()!=d.rows.len()||n.values.len()!=d.rows.len()||!n.balance_times.is_empty(){return Err("派生表规范化行数不符".into())}
        for (i,r) in d.rows.iter().enumerate(){
            let a=nanfeng_core::archive_trade_table::utc_ms(&r.trade_utc)?;
            let b=nanfeng_core::archive_trade_table::utc_ms(&r.settlement_utc)?;
            if a<0 || b<a || n.trade_times[i]!=(a,b)||n.values[i].quantity!=r.quantity||n.values[i].fee!=r.fee||n.values[i].tax!=r.tax{return Err("派生表时间或金额规范化与核对字段不符".into())}
        }
        Ok(Some((d,p)))
    }
impl<K: KeyRepository> Ledger<K> {
    fn confirmed_broker_mappings(&mut self) -> Result<BrokerAccountMappings, String> {
        let mut mappings = FileReader { db:self.vault.database(), owner:&self.owner }
            .confirmed_flex_mappings()?;
        let ids: Vec<String> = self.vault.database().read(|cn| cn.prepare(
            "SELECT id FROM cash_events WHERE owner=?1 AND source=?2 AND revision=1",
        )?.query_map(params![self.owner, ACTIVITY_CASH_SOURCE], |r| r.get(0))?.collect()).map_err(err)?;
        for id in ids {
            let receipt = self.activity_cash_receipt_by_token(&id)?
                .ok_or("已确认的活动报表现金事件缺少回执")?;
            mappings.insert(&receipt.source_account, &receipt.currency, &receipt.account)?;
        }
        let ids:Vec<String>=self.vault.database().read(|cn|cn.prepare("SELECT id FROM cash_events WHERE owner=?1 AND source=?2 AND revision=1")?.query_map(params![self.owner,crate::broker_economic_events::SOURCE],|r|r.get(0))?.collect()).map_err(err)?;
        for id in ids{let receipt=self.broker_economic_receipt(&id)?.ok_or("BROKER_ECONOMIC_RECEIPT_INVALID")?;let p=receipt.provenance;mappings.insert(&p.record.account,&p.record.money.currency,&p.mapping.account)?;}
        Ok(mappings)
    }
    pub fn activity_cash_mapping(
        &mut self, source_account: &str, currency: &str,
    ) -> Result<Option<String>, String> {
        if source_account.trim().is_empty() || currency.trim().is_empty() {
            return Err("来源账户和原币不能为空".into());
        }
        Ok(self.confirmed_broker_mappings()?.by_source
            .get(&(source_account.to_owned(), currency.to_owned())).cloned())
    }
    pub(crate) fn ensure_activity_cash_mapping(
        &mut self, source_account: &str, currency: &str, account: &str,
    ) -> Result<(), String> {
        if !self.confirmed_broker_mappings()?.permits(source_account, currency, account) {
            return Err("该券商来源账户与本地账户已有不同的成交或现金归属，不能跨格式静默改绑或混账".into());
        }
        Ok(())
    }
    fn validate_broker_file_mappings(&mut self, source: &FileSummary, mappings: &[Mapping]) -> Result<(), String> {
        if !source.parser.starts_with("ibkr-trade-confirmation-flex-csv-") { return Ok(()); }
        let confirmed = self.confirmed_broker_mappings()?;
        for group in &source.groups {
            let mapping = mappings.iter().find(|mapping| mapping.group == group.id)
                .ok_or("证券分组映射缺失")?;
            if group.source_account.is_empty()
                || !confirmed.permits(&group.source_account, &group.currency, &mapping.account) {
                return Err("来源账户已绑定其他本地账户，或本地账户已绑定其他券商来源账户；不能跨格式混账".into());
            }
        }
        Ok(())
    }
    fn possible_activity_cash_duplicates(
        &mut self,
        account: &str,
        amount: nanfeng_core::decimal::DecimalValue,
        settlement_date: &str,
        offset_minutes: i32,
    ) -> Result<Vec<String>, String> {
        use nanfeng_core::market_sessions::market_date_at;
        let (journal, _) = self.source(account)?;
        let mut matches = Vec::new();
        for record in journal.active_at(i64::MAX).map_err(err)? {
            let Some(fact) = record.event.action.fact() else { continue };
            if fact.amount == amount
                && market_date_at(fact.effective_ms, offset_minutes as i16).map_err(err)? == settlement_date
            {
                matches.push(record.event.id.clone());
            }
        }
        Ok(matches)
    }
    pub fn preview_activity_cash_import(
        &mut self,
        file_id: &str,
        source_line: usize,
        account: &str,
        effective_ms: i64,
        offset_minutes: i32,
        mapping_evidence: String,
        now: i64,
    ) -> Result<ActivityCashImportPreview, String> {
        use nanfeng_core::{broker_csv, decimal::DecimalValue, holding_source::activity_scope,
            market_sessions::market_date_at};
        self.financial_writable()?;
        self.pending_activity_cash = None;
        if mapping_evidence.trim().is_empty() || mapping_evidence.len() > 2048
            || mapping_evidence.chars().any(char::is_control) {
            return Err("须填写来源账户与本地账户的单行映射依据".into());
        }
        if effective_ms <= 0 || effective_ms > now || !(-840..=840).contains(&offset_minutes) {
            return Err("存取款实际 UTC 时点或来源 UTC 偏移无效".into());
        }
        let (_, raw, normalized) = self.file(file_id)?;
        if normalized.document.version != broker_csv::ACTIVITY_V5 {
            return Err("仅新版活动报表的带日期存取款明细可预览现金候选".into());
        }
        let raw_sha256 = bytes_hash(&raw);
        let (source_account, source_report_date) = activity_scope(&raw)?;
        let row = normalized.document.activity_cash_flows.iter()
            .find(|row| row.line == source_line)
            .ok_or("来源行不是可识别的带日期存取款明细；汇总与异常行不能入账")?;
        let local = self.account(account)?;
        if local.currency != row.currency || effective_ms <= local.opening_ms {
            return Err("账户原币或期初边界与存取款明细不符".into());
        }
        self.ensure_activity_cash_mapping(&source_account, &row.currency, account)?;
        let settlement_date = market_date_at(effective_ms, offset_minutes as i16).map_err(err)?;
        if settlement_date != row.settlement_date
            || row.settlement_date.replace('-', "") > source_report_date {
            return Err("本人指定的来源当地时点与明细结算日期或报表期间不符".into());
        }
        if self.activity_cash_import_receipt(file_id, source_line)?.is_some() {
            return Err("该来源原文行已有现金入账回执；请读取原回执，不可重复入账".into());
        }
        let amount: DecimalValue = row.amount.parse().map_err(err)?;
        if amount == "0".parse().map_err(err)? {
            return Err("零金额不是可追加的现金事件".into());
        }
        let possible_duplicate_events = self.possible_activity_cash_duplicates(
            account, amount, &row.settlement_date, offset_minutes,
        )?;
        let before_cash = self.read_at(account, now, now)?.view.cash;
        let projected_cash = before_cash.checked_add_exact(amount).map_err(err)?;
        let preview = ActivityCashImportPreview {
            token: id()?, file_id:file_id.into(), raw_sha256, source_line, source_account,
            source_report_date, account:account.into(), currency:row.currency.clone(),
            settlement_date:row.settlement_date.clone(), description:row.description.clone(),
            amount, effective_ms, offset_minutes, mapping_evidence:mapping_evidence.trim().into(),
            before_cash, projected_cash, possible_duplicate_events,
        };
        let basis = self.basis(account)?;
        self.pending_activity_cash = Some(PendingActivityCashImport { preview:preview.clone(), basis });
        Ok(preview)
    }
    pub(crate) fn activity_cash_receipt_by_token(&mut self, token: &str) -> Result<Option<ActivityCashImportReceipt>, String> {
        use nanfeng_core::{broker_csv, events::{Action, RecordedEvent}, holding_source::activity_source_account};
        use sha2::{Digest, Sha256};
        let saved: Option<(Vec<u8>, Vec<u8>)> = self.vault.database().read(|cn| cn.query_row(
            "SELECT payload,payload_sha FROM cash_events WHERE id=?1 AND owner=?2 AND source=?3 AND revision=1",
            params![token, self.owner, ACTIVITY_CASH_SOURCE], |r| Ok((r.get(0)?, r.get(1)?)),
        ).optional()).map_err(err)?;
        let Some((body, hash)) = saved else { return Ok(None) };
        if Sha256::digest(&body).as_slice() != hash { return Err("活动报表现金回执完整性校验失败".into()); }
        let recorded: RecordedEvent = serde_json::from_slice(&body).map_err(crate::parser_feedback::readback)?;
        let provenance: ActivityCashProvenance = serde_json::from_slice(&recorded.event.evidence.raw).map_err(crate::parser_feedback::readback)?;
        let (_, raw, normalized) = self.file(&provenance.file_id)?;
        let source_account = activity_source_account(&raw)?;
        let row = normalized.document.activity_cash_flows.iter().find(|row| row.line == provenance.source_line)
            .ok_or("现金回执对应原文行不存在")?;
        let fact = recorded.event.action.fact().ok_or("现金回执已不含原始记录")?;
        let local = self.account(&provenance.account)?;
        if normalized.document.version != broker_csv::ACTIVITY_V5
            || provenance.raw_sha256 != bytes_hash(&raw)
            || provenance.source_account != source_account
            || provenance.currency != row.currency || provenance.currency != local.currency
            || provenance.settlement_date != row.settlement_date
            || provenance.amount.to_string() != row.amount.parse::<nanfeng_core::decimal::DecimalValue>().map_err(err)?.to_string()
            || provenance.amount != fact.amount || provenance.currency != fact.currency
            || provenance.effective_ms != fact.effective_ms
            || recorded.event.id != token || recorded.event.evidence.source != ACTIVITY_CASH_SOURCE
            || recorded.event.evidence.natural_key != activity_cash_key(&provenance.raw_sha256, provenance.source_line)
        {
            return Err("活动报表现金回执与原件、账户或事件不一致".into());
        }
        let journal = self.source(&provenance.account)?.0;
        if !journal.records().iter().any(|event| event == &recorded) {
            return Err("活动报表现金回执不在当前账户的可重放事件中".into());
        }
        let reversed = !journal.active_at(journal.records().last().map_or(0, |event| event.seq))
            .map_err(err)?.iter().any(|event| event.event.id == token);
        let reversal = journal.records().iter().find_map(|event| {
            if event.root != recorded.root { return None; }
            match &event.event.action {
                Action::Reverse { target, reason } if target == token => Some((event, reason)),
                _ => None,
            }
        }).map(|(event, reason)| {
            if event.event.evidence.source != ACTIVITY_CASH_REVERSAL_SOURCE
                || event.event.evidence.natural_key != token
                || event.event.evidence.version != "v1"
                || event.event.evidence.raw != reason.as_bytes() {
                return Err("活动报表现金冲销来源证据与原事件不一致".to_string());
            }
            Ok(ActivityCashReversalReceipt {
                event_id:event.event.id.clone(), reason:reason.clone(), recorded_ms:event.recorded_ms,
            })
        }).transpose()?;
        if reversed != reversal.is_some() {
            return Err("活动报表现金回执的冲销状态缺少可追溯事件".into());
        }
        Ok(Some(ActivityCashImportReceipt {
            event_id:token.into(), file_id:provenance.file_id, raw_sha256:provenance.raw_sha256,
            source_line:provenance.source_line, source_account:provenance.source_account,
            account:provenance.account, currency:provenance.currency,
            settlement_date:provenance.settlement_date, amount:provenance.amount,
            effective_ms:provenance.effective_ms, offset_minutes:provenance.offset_minutes,
            mapping_evidence:provenance.mapping_evidence, distinct_reason:provenance.distinct_reason,
            recorded_ms:recorded.recorded_ms, reversed, reversal,
        }))
    }
    pub fn activity_cash_import_receipt(
        &mut self, file_id: &str, source_line: usize,
    ) -> Result<Option<ActivityCashImportReceipt>, String> {
        let (_, raw, _) = self.file(file_id)?;
        let key = activity_cash_key(&bytes_hash(&raw), source_line);
        let token: Option<String> = self.vault.database().read(|cn| cn.query_row(
            "SELECT id FROM cash_events WHERE owner=?1 AND source=?2 AND natural_key=?3 AND revision=1",
            params![self.owner, ACTIVITY_CASH_SOURCE, key], |r| r.get(0),
        ).optional()).map_err(err)?;
        let Some(token) = token else { return Ok(None) };
        let receipt = self.activity_cash_receipt_by_token(&token)?.ok_or("现金来源事件缺少有效回执")?;
        if receipt.file_id != file_id || receipt.source_line != source_line {
            return Err("现金来源回执指向另一份归档".into());
        }
        Ok(Some(receipt))
    }
    pub fn cancel_activity_cash_import(&mut self, token: &str) -> Result<(), String> {
        if self.activity_cash_receipt_by_token(token)?.is_some() {
            return Err("该现金候选已确认；请读取原回执，不可当作取消预览".into());
        }
        if self.pending_activity_cash.as_ref().is_some_and(|p| p.preview.token != token) {
            return Err("取消标识与当前现金候选不匹配".into());
        }
        if self.pending_activity_cash.as_ref().is_some_and(|p| p.preview.token == token) {
            self.pending_activity_cash = None;
        }
        Ok(())
    }
    pub fn confirm_activity_cash_import(
        &mut self, token: &str, distinct_reason: String, now: i64,
    ) -> Result<ActivityCashImportReceipt, String> {
        use crate::events::{self, JournalError};
        use nanfeng_core::events::Command;
        self.financial_writable()?;
        if let Some(prior) = self.activity_cash_receipt_by_token(token)? { return Ok(prior); }
        let pending = self.pending_activity_cash.as_ref()
            .filter(|p| p.preview.token == token).cloned()
            .ok_or("存取款候选预览已取消或过期，请重新审阅")?;
        let p = &pending.preview;
        if distinct_reason.len() > 2048 || distinct_reason.chars().any(char::is_control)
            || (!p.possible_duplicate_events.is_empty() && distinct_reason.trim().is_empty()) {
            return Err("相似现金记录须说明为何是独立一笔；理由须为单行且不超过 2048 字节".into());
        }
        if now < p.effective_ms || self.basis(&p.account)? != pending.basis {
            return Err("账户已变化或候选时点失效，请重新预览".into());
        }
        let (_, raw, normalized) = self.file(&p.file_id)?;
        let row = normalized.document.activity_cash_flows.iter().find(|row| row.line == p.source_line)
            .ok_or("原文候选行已不存在")?;
        let local = self.account(&p.account)?;
        if normalized.document.version != nanfeng_core::broker_csv::ACTIVITY_V5
            || bytes_hash(&raw) != p.raw_sha256 || row.currency != p.currency
            || row.settlement_date != p.settlement_date
            || row.amount.parse::<nanfeng_core::decimal::DecimalValue>().map_err(err)? != p.amount
            || local.currency != p.currency || p.effective_ms <= local.opening_ms
            || self.activity_cash_import_receipt(&p.file_id, p.source_line)?.is_some()
        {
            return Err("来源、账户或原文行与预览不一致，不能确认".into());
        }
        self.ensure_activity_cash_mapping(&p.source_account, &p.currency, &p.account)?;
        let duplicates = self.possible_activity_cash_duplicates(
            &p.account, p.amount, &p.settlement_date, p.offset_minutes,
        )?;
        if duplicates != p.possible_duplicate_events {
            return Err("相似现金记录已变化，请重新预览".into());
        }
        let command_id = p.token.clone();
        let context = self.context(&local);
        self.vault.database().write_domain(|tx| -> Result<(), JournalError> {
            let largest: i64 = tx.query_row(
                "SELECT COALESCE(MAX(business_order),0) FROM cash_heads WHERE owner=?1 AND account=?2 AND effective_ms=?3",
                params![context.owner, context.account, p.effective_ms], |r| r.get(0),
            )?;
            let order = u32::try_from(largest.checked_add(1).ok_or(JournalError::CommandConflict)?)
                .map_err(|_| JournalError::CommandConflict)?;
            let event = activity_cash_event(p, command_id.clone(), order, distinct_reason.trim())
                .map_err(|_| JournalError::CommandConflict)?;
            let command = Command { context:context.clone(), id:command_id.clone(), events:vec![event] };
            events::append_tx(tx, &command, || Ok(now))?;
            Ok(())
        }).map_err(err)?;
        self.pending_activity_cash = None;
        self.activity_cash_receipt_by_token(token)?.ok_or_else(|| "现金事件已写入但回执不可读，请保留原件并核对".into())
    }
    pub fn compare_activity_settled_cash(
        &mut self,
        file_id: &str,
        source_line: usize,
        account: &str,
        cutoff_ms: i64,
        offset_minutes: i32,
        mapping_evidence: String,
        now: i64,
    ) -> Result<ActivityCashComparison, String> {
        use nanfeng_core::{broker_csv, cash_reconciliation::compare_derived, decimal::DecimalValue,
            holding_source::activity_scope, market_sessions::market_date_at};
        if mapping_evidence.trim().is_empty() || mapping_evidence.len() > 2048 {
            return Err("必须说明来源账户与本地账户、报表截止时点的核对依据".into());
        }
        if cutoff_ms <= 0 || cutoff_ms > now || !(-840..=840).contains(&offset_minutes) {
            return Err("来源现金截止时点或 UTC 偏移无效".into());
        }
        let (source_name, raw, normalized) = self.file(file_id)?;
        if !matches!(normalized.document.version.as_str(), broker_csv::ACTIVITY_V4 | broker_csv::ACTIVITY_V5) {
            return Err("仅新版 IBKR 中文活动报表的原币已结算现金可做此只读比较".into());
        }
        let (source_account, source_report_date) = activity_scope(&raw)?;
        let cutoff_date = market_date_at(cutoff_ms, offset_minutes as i16).map_err(err)?.replace('-', "");
        if cutoff_date != source_report_date {
            return Err("本人指定的来源当地截止日期与 Statement Period 结束日期不一致".into());
        }
        let local = self.account(account)?;
        if cutoff_ms <= local.opening_ms {
            return Err("来源现金截止时点须晚于本地账户期初".into());
        }
        self.ensure_activity_cash_mapping(&source_account, &local.currency, &local.id)?;
        let rows = normalized.document.activity_settled_cash.iter()
            .filter(|row| row.currency == local.currency).collect::<Vec<_>>();
        if rows.len() != 1 {
            return Err("报表缺少唯一的该账户原币已结算现金行；不能比较".into());
        }
        let row = rows[0];
        if row.line != source_line {
            return Err("所选原文行与该账户原币已结算现金不一致".into());
        }
        let source_total: DecimalValue = row.total.parse().map_err(err)?;
        let securities: DecimalValue = row.securities.parse().map_err(err)?;
        let futures: DecimalValue = row.futures.parse().map_err(err)?;
        if futures != "0".parse().map_err(err)? || securities.checked_add_exact(futures).map_err(err)? != source_total {
            return Err("来源现金含非零期货或分项与总数不符，不能与当前证券账本现金比较".into());
        }
        let derived = self.read_at(account, cutoff_ms, now)?.view.cash;
        let status = compare_derived(derived, source_total).map_err(err)?;
        Ok(ActivityCashComparison {
            file_id:file_id.into(), source_name, source_line, source_account, source_report_date,
            account:account.into(), currency:local.currency, cutoff_ms, offset_minutes,
            raw_sha256:bytes_hash(&raw), source_total, mapping_evidence, status,
        })
    }
    pub fn cash_reports(&mut self) -> Result<Vec<CashCheck>, String> {
        FileReader {
            db: self.vault.database(),
            owner: &self.owner,
        }
        .cash_reports()
    }
    pub fn recent_cash_reports_for_file(&mut self, file: &str) -> Result<Vec<CashCheck>, String> {
        FileReader {
            db: self.vault.database(),
            owner: &self.owner,
        }
        .recent_cash_reports_for_file(file)
    }
    pub fn sources_page(&mut self, offset: u32) -> Result<Vec<FileSummary>, String> {
        FileReader {
            db: self.vault.database(),
            owner: &self.owner,
        }
        .sources_page(offset)
    }
    pub fn reconcile_file(
        &mut self,
        file: &str,
        account: &str,
        stated: Option<String>,
        cutoff: Option<i64>,
        evidence: String,
        now: i64,
    ) -> Result<CashCheck, String> {
        self.financial_writable()?;
        use nanfeng_core::{
            cash_reconciliation::{Reconciliation, compare_derived},
            import_reconciliation::ReconciliationStatus as S,
        };
        let receipt = self
            .file_receipt(file)?
            .ok_or("先确认导入，再进行来源对账")?;
        if !receipt
            .commits
            .iter()
            .any(|c| c.reviewed.context.account.id == account)
        {
            return Err("账户不属于此文件映射".into());
        }
        let frozen = self.review(&receipt.review_id)?;
        let mut source_accounts = std::collections::BTreeSet::new();
        for g in &frozen.groups {
            if g.mapping.account == account {
                let source = frozen
                    .file
                    .groups
                    .iter()
                    .find(|v| v.id == g.mapping.group)
                    .ok_or("来源账户映射缺失")?;
                source_accounts.insert(source.source_account.clone());
            }
        }
        let a = self.account(account)?;
        let mapped_accounts = receipt
            .commits
            .iter()
            .map(|c| c.reviewed.context.account.id.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let accounts = self.accounts()?;
        let same_currency_accounts = accounts
            .iter()
            .filter(|candidate| {
                mapped_accounts.contains(candidate.id.as_str()) && candidate.currency == a.currency
            })
            .count();
        let (_, raw, normalized) = self.file(file)?;
        let (amount, at, source) = if let Some(value) = stated {
            if evidence.trim().is_empty() || evidence.len() > 2048 {
                return Err("补充余额须明确来源依据".into());
            }
            (
                Some(value),
                cutoff.ok_or("补充余额须明确截止时点")?,
                format!("来源账户 {:?} · 用户补充依据：{evidence}", source_accounts),
            )
        } else if same_currency_accounts == 1 && source_accounts.len() <= 1 {
            let balances = normalized
                .document
                .balances
                .iter()
                .enumerate()
                .filter(|(_, row)| row.currency == a.currency)
                .collect::<Vec<_>>();
            if let [(index, balance)] = balances.as_slice() {
                let at = *normalized
                    .balance_times
                    .get(*index)
                    .ok_or("来源余额缺少规范化截止时点")?;
                (
                    Some(balance.closing.clone()),
                    at,
                    format!(
                        "归档来源行 {} · {} · {} · 来源账户 {:?}；仅核对文件声明的现金余额，非券商真实性验证",
                        balance.line, balance.currency, balance.as_of_utc, source_accounts
                    ),
                )
            } else {
                (
                    None,
                    now,
                    "文件未提供唯一的该币种现金余额；须补充明确账户/截止/来源后才能对账".into(),
                )
            }
        } else {
            (
                None,
                now,
                "文件现金余额无法唯一归属当前账户；须补充明确账户/截止/来源后才能对账".into(),
            )
        };
        if at > now || at <= a.opening_ms {
            return Err("对账截止时点须晚于期初且不在未来".into());
        }
        let snapshot = self.read_at(account, at, now)?;
        let status = if let Some(value) = amount {
            match compare_derived(
                snapshot.view.cash,
                value.parse().map_err(|_| "余额必须为明确十进制数")?,
            )
            .map_err(err)?
            {
                Reconciliation::Matched { derived } => S::Matched { derived },
                Reconciliation::Difference {
                    derived,
                    stated,
                    difference,
                } => S::Difference {
                    derived,
                    stated,
                    difference,
                },
                Reconciliation::Unknown { reason } => S::Unknown { reason },
            }
        } else {
            S::Unknown {
                reason: "source_closing_cash_missing_or_ambiguous".into(),
            }
        };
        let result = CashCheck {
            file_id: file.into(),
            account: account.into(),
            currency: a.currency,
            cutoff_ms: at,
            source,
            raw_sha256: bytes_hash(&raw),
            status,
        };
        let b = serde_json::to_vec(&result).map_err(err)?;
        self.vault
            .database()
            .write(|tx| {
                tx.execute(
                    "INSERT INTO financial_cash_checks VALUES(?1,?2,?3,?4)",
                    params![
                        id().map_err(|_| rusqlite::Error::InvalidQuery)?,
                        file,
                        b,
                        bytes_hash(&b)
                    ],
                )?;
                Ok(())
            })
            .map_err(err)?;
        Ok(result)
    }
    pub fn backup_finance(&mut self, parent: &std::path::Path) -> Result<BackupInfo, String> {
        self.financial_writable()?;
        crate::broker_position_comparison::audit_facts(self.vault.database(), &self.owner)?;
        crate::broker_nav_comparison::audit_facts(self.vault.database(), &self.owner)?;
        crate::identity_funds::audit(self.vault.database(), &self.owner)?;
        crate::identity_watch::audit(self.vault.database(), &self.owner)?;
        std::fs::create_dir_all(parent).map_err(err)?;
        let key = id()?;
        let package = parent.join(format!("{key}.nfzbkp"));
        if self.recovery_codes.len() >= 8 {
            return Err("请先保管已有恢复材料，再关闭并重新进入财务库".into());
        }
        let schema = crate::ledger_workflow::financial_migrations();
        let policy = crate::recovery::BackupPolicy {
            data_version: 1,
            algorithm_version: 1,
            catalog: &schema,
        };
        // Read all financial projections and source links before making the consistent snapshot.
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(err)?
            .as_millis() as i64;
        for a in self.accounts()? {
            self.read(&a.id, now)?;
        }
        let (manifest, code) = self
            .vault
            .create_recovery_backup(&package, &policy)
            .map_err(err)?;
        self.recovery_codes.insert(key.clone(), code);
        Ok(BackupInfo {
            id: key,
            package_path: package.display().to_string(),
            manifest,
        })
    }
    pub fn reveal_recovery(&self, backup: &str) -> Result<String, String> {
        self.recovery_codes
            .get(backup)
            .map(|c| c.expose().to_string())
            .ok_or("恢复材料已不在当前内存；请使用先前单独保管的材料".into())
    }
    pub fn backup_materials(&self, parent: &std::path::Path) -> Result<Vec<RecoveryMaterialHandle>, String> {
        self.financial_writable()?;
        Ok(self.recovery_codes.keys().filter_map(|id| {
            let package = parent.join(format!("{id}.nfzbkp"));
            package.is_file().then(|| RecoveryMaterialHandle {
                id: id.clone(),
                package_path: package.display().to_string(),
            })
        }).collect())
    }
    /// Lists bounded ciphertext packages in the authenticated facade's owner directory.
    /// Envelope validation is not decryption, identity audit or proof of recovery material.
    pub fn backup_packages(&self, parent: &std::path::Path) -> Result<Vec<BackupPackage>, String> {
        use std::io::Read;
        if !parent.exists() { return Ok(Vec::new()); }
        let schema=crate::ledger_workflow::financial_migrations();
        let policy=crate::recovery::BackupPolicy {data_version:1,algorithm_version:1,catalog:&schema};
        let mut result=Vec::new();
        for entry in std::fs::read_dir(parent).map_err(err)? {
            let entry=entry.map_err(err)?;let name=entry.file_name().to_string_lossy().to_string();
            let Some(id)=name.strip_suffix(".nfzbkp") else {continue};
            if !nanfeng_core::identity::valid_id(id) {continue}
            if !entry.file_type().map_err(err)?.is_file(){return Err("备份目录包含非普通文件，未导出".into())}
            if result.len()>=64{return Err("当前备份目录上限64份，请先核对备份文件".into())}
            let mut file=std::fs::File::open(entry.path()).map_err(err)?;
            let bytes=file.metadata().map_err(err)?.len();
            if bytes==0||bytes>64*1024*1024{return Err("手机加密包目录仅支持64MiB以内文件".into())}
            let mut raw=Vec::new();(&mut file).take(64*1024*1024+1).read_to_end(&mut raw).map_err(err)?;
            if raw.len() as u64!=bytes{return Err("备份文件发生变化，请先核对原包".into())}
            let preview=crate::recovery::BackupPreview::read_from(&mut std::io::Cursor::new(&raw),&policy,parent).map_err(err)?;
            drop(preview);
            result.push(BackupPackage{id:id.into(),package_path:entry.path().display().to_string(),bytes,sha256:bytes_hash(&raw)});
        }
        result.sort_by(|a,b|a.id.cmp(&b.id));Ok(result)
    }
    pub fn restore_finance(
        &mut self,
        parent: &std::path::Path,
        backup: &str,
        material: &str,
        keys: std::sync::Arc<K>,
        now: i64,
    ) -> Result<RestoredInfo, String> {
        self.financial_writable()?;
        if !nanfeng_core::identity::valid_id(backup) {
            return Err("备份标识无效".into());
        }
        let code = crate::recovery::RecoveryCode::parse(material).map_err(err)?;
        let schema = crate::ledger_workflow::financial_migrations();
        let policy = crate::recovery::BackupPolicy {
            data_version: 1,
            algorithm_version: 1,
            catalog: &schema,
        };
        let verified = crate::recovery::VerifiedBackup::open_in(
            &parent.join(format!("{backup}.nfzbkp")),
            &code,
            &policy,
            parent,
        )
        .map_err(err)?;
        let expected: (String, String, String) = self
            .vault
            .database()
            .read(|cn| {
                cn.query_row(
                    "SELECT authority,principal,owner FROM financial_identity",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
            })
            .map_err(err)?;
        let target = parent.join(format!("restore-{}", id()?));
        let restored = verified
            .restore_to_new(&target, keys, |db| {
                let actual: (String, String, String) = db.read(|cn| {
                    cn.query_row(
                        "SELECT authority,principal,owner FROM financial_identity",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )
                })?;
                if actual != expected {
                    return Err(crate::vault::VaultError::InvalidVault);
                }
                crate::identity_watch::audit(db, &self.owner)
                    .map_err(|_| crate::vault::VaultError::InvalidVault)?;
                Ok(())
            })
            .map_err(err)?;
        let mut isolated =
            Ledger::initialize(restored, self.owner.clone(), "human-identity-finance-v1")?;
        let mut snapshots = vec![];
        for a in isolated.accounts()? {
            snapshots.push(isolated.read(&a.id, now)?);
        }
        Ok(RestoredInfo {
            location: target.display().to_string(),
            snapshots,
        })
    }
    pub fn archive_file(
        &mut self,
        name: String,
        raw: Vec<u8>,
        normalized: NormalizedFile,
    ) -> Result<FileSummary, String> {
        self.financial_writable()?;
        if name.contains(['/', '\\', ':']) || name.len() > 255 {
            return Err("文件名无效".into());
        }
        let parsed = if let Some(document)=replay_broker_month_trades(self.vault.database(),&self.owner,&raw,&normalized)?{document}else{self.replay_archive_table(&raw, &normalized)?.map(|(d, _)|d)
            .map(Ok).unwrap_or_else(||nanfeng_core::broker_csv::parse(&raw))?};
        if serde_json::to_vec(&parsed).map_err(err)?
            != serde_json::to_vec(&normalized.document).map_err(err)?
            || parsed.rows.len() != normalized.trade_times.len()
            || parsed.rows.len() != normalized.values.len()
            || parsed.balances.len() != normalized.balance_times.len()
        {
            return Err("解析来源不一致".into());
        }
        let file = id()?;
        let hash = bytes_hash(&raw);
        let n = serde_json::to_vec(&normalized).map_err(err)?;
        let normalized_hash = bytes_hash(&n);
        let selected = self.vault
            .database()
            .write(|tx| {
                if normalized.document.version==nanfeng_core::archive_trade_table::VERSION {
                    let prior:Option<String>=tx.query_row("SELECT id FROM financial_source_files WHERE owner=?1 AND raw_sha256=?2 AND normalized_sha256=?3 ORDER BY rowid LIMIT 1",params![self.owner,hash,normalized_hash],|r|r.get(0)).optional()?;
                    if let Some(prior)=prior{return Ok(prior)}
                }
                let prior: Option<String> = tx.query_row(
                    "SELECT f.id FROM financial_source_files f LEFT JOIN financial_file_commits c ON c.file_id=f.id WHERE f.owner=?1 AND f.raw_sha256=?2 AND f.normalized_sha256=?3 AND f.raw=?4 AND f.normalized=?5 ORDER BY (c.file_id IS NOT NULL) DESC, f.rowid ASC LIMIT 1",
                    params![self.owner, hash, normalized_hash, &raw, &n],
                    |row| row.get(0),
                ).optional()?;
                if let Some(prior) = prior { return Ok(prior); }
                tx.execute(
                    "INSERT INTO financial_source_files VALUES(?1,?2,?3,?4,?5,?6,?7)",
                    params![file, self.owner, name, raw, hash, n, normalized_hash],
                )?;
                Ok(file)
            })
            .map_err(err)?;
        self.file_summary(&selected)
    }
    pub(crate) fn file(&mut self, file: &str) -> Result<(String, Vec<u8>, NormalizedFile), String> {
        FileReader {
            db: self.vault.database(),
            owner: &self.owner,
        }
        .file(file)
    }
    pub fn file_summary(&mut self, file: &str) -> Result<FileSummary, String> {
        FileReader {
            db: self.vault.database(),
            owner: &self.owner,
        }
        .file_summary(file)
    }
    pub fn prepare_file(
        &mut self,
        file: &str,
        mappings: Vec<Mapping>,
        now: i64,
    ) -> Result<FileReview, String> {
        self.financial_writable()?;
        if self.file_receipt(file)?.is_some() {
            return Err("文件已确认，请读取原回执；不再生成新预览".into());
        }
        let summary = self.file_summary(file)?;
        if !summary.document.issues.is_empty() {
            return Err("文件存在不支持的分节或格式错误，请修正后重新选择".into());
        }
        let (_, _, n) = self.file(file)?;
        if mappings.len() != summary.groups.len() {
            return Err("每个证券与币种分组都必须映射".into());
        }
        self.validate_broker_file_mappings(&summary, &mappings)?;
        let securities = self.securities()?;
        let mut reviews = vec![];
        let mut currencies = BTreeMap::new();
        let mut target_sources = BTreeMap::new();
        for g in &summary.groups {
            let selected: Vec<_> = mappings.iter().filter(|m| m.group == g.id).collect();
            if selected.len() != 1 {
                return Err("证券分组映射缺失或重复".into());
            }
            let m = selected[0];
            let a = self.account(&m.account)?;
            if a.currency != g.currency {
                return Err("文件币种与账户原币不匹配".into());
            }
            if let Some(prior) =
                currencies.insert((g.source_account.clone(), g.currency.clone()), a.id.clone())
                && prior != a.id
            {
                return Err("同一来源账户与币种必须映射到唯一的本地账户".into());
            }
            if let Some(prior) = target_sources.insert(a.id.clone(), g.source_account.clone())
                && prior != g.source_account
            {
                return Err("不同来源账户不能合并为同一本地账户".into());
            }
            let s: &SecurityInfo = securities
                .iter()
                .find(|s| {
                    s.listing == m.listing && s.symbol == g.symbol && s.currency == g.currency
                })
                .ok_or("必须明确确认对应证券映射；不能按股票代码猜测身份")?;
            let mut csv = HEADER.to_string();
            let mut source_lines = vec![];
            for (index, r) in
                n.document.rows.iter().enumerate().filter(|(_, r)| {
                    group(&r.source_account, &r.symbol, &r.venue, &r.currency) == g.id
                })
            {
                if r.source_asset_class == "ETF"
                    && s.kind != nanfeng_core::securities::InstrumentKind::Etf
                {
                    return Err(format!("第{}行明确为ETF，不能映射为股票", r.line));
                }
                let (trade, settlement) = n.trade_times[index];
                if trade <= a.opening_ms {
                    return Err(format!(
                        "第{}行交易早于/等于账户明确期初，不能自动生成期初",
                        r.line
                    ));
                }
                let table = n.policy.get("archive_trade_table").map(|v|serde_json::from_value::<nanfeng_core::archive_trade_table::Confirmation>(v.clone()).map_err(crate::parser_feedback::readback_value)).transpose()?;
                let key = if let Some(t)=&table {
                    nanfeng_core::research::fingerprint(&(&self.owner,&a.id,&r.reference,nanfeng_core::archive_trade_table::declared_source(&t.template)))
                }else{bytes_hash(&serde_json::to_vec(&(&self.owner, &a.id, &s.listing, &r.reference)).map_err(err)?)};
                let stable = &key[..32];
                csv.push_str(&format!(
                    "\n{stable},{},{},{},{},{},{trade},{settlement},{key},{now}",
                    r.side,
                    n.values[index].quantity,
                    r.price,
                    n.values[index].fee,
                    n.values[index].tax
                ));
                source_lines.push(r.line);
            }
            let batch = id()?;
            let request = ArchiveRequest {
                id: batch.clone(),
                template: SyntheticTradeTemplate {
                    owner: self.owner.clone(),
                    account: a.id,
                    catalog: s.catalog.clone(),
                    instrument: s.instrument.clone(),
                    listing: s.listing.clone(),
                    listing_revision: 1,
                    currency: g.currency.clone(),
                    source: if let Some(value)=n.policy.get("archive_trade_table") {let c:nanfeng_core::archive_trade_table::Confirmation=serde_json::from_value(value.clone()).map_err(crate::parser_feedback::readback_value)?;nanfeng_core::archive_trade_table::declared_source(&c.template)} else if n.document.version==nanfeng_core::broker_flex_normalize::VERSION {n.document.version.clone()} else {VERSION.into()},
                    source_version: if let Some(value)=n.policy.get("archive_trade_table") {format!("{}:{}",n.document.version,nanfeng_core::research::fingerprint(value))} else {n.document.version.clone()},
                },
                file_name: format!("mapped-{batch}.csv"),
                acquired_ms: now,
                as_of_ms: now,
                created_by: self.owner.clone(),
                sensitive: true,
            };
            store::archive_bytes(self.vault.database(), &request, csv.as_bytes()).map_err(err)?;
            let preview = store::refresh_report(self.vault.database(), &batch)
                .map_err(err)?
                .preview;
            reviews.push(GroupReview {
                mapping: m.clone(),
                batch_id: batch,
                preview,
                source_lines,
            });
        }
        let review = FileReview {
            id: id()?,
            file: summary,
            groups: reviews,
        };
        let bytes = serde_json::to_vec(&review).map_err(err)?;
        self.vault
            .database()
            .write(|tx| {
                tx.execute(
                    "INSERT INTO financial_file_reviews VALUES(?1,?2,?3,?4)",
                    params![review.id, file, bytes, bytes_hash(&bytes)],
                )?;
                Ok(())
            })
            .map_err(err)?;
        self.pending_file_review = Some(review.id.clone());
        Ok(review)
    }
    fn review(&mut self, review: &str) -> Result<FileReview, String> {
        FileReader {
            db: self.vault.database(),
            owner: &self.owner,
        }
        .review(review)
    }
    pub fn cancel_file_review(&mut self, review_id: &str) -> Result<(), String> {
        self.financial_writable()?;
        if self.pending_file_review.as_deref() != Some(review_id) {
            return Err("文件预览已失效，请重新审阅".into());
        }
        self.pending_file_review = None;
        Ok(())
    }
    pub fn confirm_file_review(
        &mut self,
        review_id: &str,
        decisions: Vec<FileDecision>,
        now: i64,
    ) -> Result<FileReceipt, String> {
        self.financial_writable()?;
        let review = self.review(review_id)?;
        if let Some(old) = self.file_receipt(&review.file.id)? {
            if old.review_id != review_id {
                return Err("文件已由另一个预览确认，请读取原回执".into());
            }
            return Ok(old);
        }
        if self.pending_file_review.as_deref() != Some(review_id) {
            return Err("文件预览不属于本次工作区，请重新审阅".into());
        }
        self.validate_broker_file_mappings(&review.file, &review.groups.iter().map(|group| group.mapping.clone()).collect::<Vec<_>>())?;
        if decisions.len() != review.groups.len() {
            return Err("必须审阅全部分组".into());
        }
        let actor = ImportActor::Human {
            user_id: self.owner.clone(),
        };
        let mut commands = vec![];
        let mut imported = BTreeMap::<String, Vec<TradeExecution>>::new();
        for g in &review.groups {
            let ds: Vec<_> = decisions
                .iter()
                .filter(|d| d.batch_id == g.batch_id)
                .collect();
            if ds.len() != 1 {
                return Err("分组确认缺失或重复".into());
            }
            let cmd = ConfirmImport {
                id: id()?,
                batch_id: g.batch_id.clone(),
                expected_preview: g.preview.fingerprint.clone(),
                decisions: ds[0].decisions.clone(),
                confirmed_by: self.owner.clone(),
                confirmed_ms: now,
                reason: "用户审阅整文件证券、原币、费用税金及来源后明确确认".into(),
            };
            let batch = store::load_batch(self.vault.database(), &g.batch_id).map_err(err)?;
            let current = store::inspect(self.vault.database(), &g.batch_id)
                .map_err(err)?
                .preview;
            let c = nanfeng_core::import_batches::confirm(
                &batch,
                &current.context,
                &current.existing,
                &cmd,
                &actor,
            )
            .map_err(err)?;
            imported
                .entry(g.mapping.account.clone())
                .or_default()
                .extend(c.imported);
            commands.push(cmd);
        }
        for (account, new) in imported {
            let info = self.account(&account)?;
            let (j, mut trades) = self.source(&account)?;
            trades.extend(new);
            self.snapshot(info, j, trades, now)?;
        }
        let result=store::confirm_file(self.vault.database(),&commands,&actor,|tx|{
   let old:Option<(Vec<u8>,String)>=tx.query_row("SELECT receipt,receipt_sha256 FROM financial_file_commits WHERE file_id=?1",[&review.file.id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
   old.map(|(b,h)|{if bytes_hash(&b)!=h{return Err(store::StoreError::Invalid);}let old:FileReceipt=serde_json::from_slice(&b)?;if old.review_id!=review.id{return Err(store::StoreError::Invalid);}Ok(old.commits)}).transpose()
  },|tx,commits|{
   for c in commits{let g=review.groups.iter().find(|g|g.batch_id==c.command.batch_id).ok_or(store::StoreError::Invalid)?;for t in &c.imported{let row=g.preview.rows.iter().position(|r|r.row.value.as_ref().is_some_and(|v|v.id==t.id)).ok_or(store::StoreError::Invalid)?;tx.execute("INSERT INTO financial_trade_sources VALUES(?1,?2,?3,?4,?5)",params![t.id,review.file.id,g.batch_id,g.source_lines[row] as u32,g.preview.rows[row].row.id])?;}}
   let receipt=FileReceipt{file_id:review.file.id.clone(),review_id:review.id.clone(),commits:commits.to_vec()};let b=serde_json::to_vec(&receipt)?;tx.execute("INSERT INTO financial_file_commits VALUES(?1,?2,?3,?4)",params![review.file.id,review.id,b,bytes_hash(&b)])?;Ok(())
  }).map_err(err)?;
        Ok(FileReceipt {
            file_id: review.file.id,
            review_id: review.id,
            commits: result,
        })
    }
    pub fn file_receipt(&mut self, file: &str) -> Result<Option<FileReceipt>, String> {
        FileReader {
            db: self.vault.database(),
            owner: &self.owner,
        }
        .file_receipt(file)
    }
    pub fn recent_files(&mut self) -> Result<Vec<FileSummary>, String> {
        FileReader {
            db: self.vault.database(),
            owner: &self.owner,
        }
        .recent_files()
    }
}

pub(crate) struct FileReader<'a> {
    pub(crate) db: &'a crate::vault::EncryptedDatabase,
    pub(crate) owner: &'a str,
}
impl FileReader<'_> {
    fn confirmed_flex_mappings(&self) -> Result<BrokerAccountMappings, String> {
        self.confirmed_flex_mappings_at(i64::MAX,None)
    }
    fn confirmed_flex_mappings_at(&self, known_ms: i64, files:Option<&[String]>) -> Result<BrokerAccountMappings, String> {
        let ids: Vec<String> = self.db.read(|cn| {
            cn.prepare("SELECT f.id FROM financial_source_files f JOIN financial_file_commits c ON c.file_id=f.id WHERE f.owner=?1 ORDER BY f.rowid")?
                .query_map([self.owner], |row| row.get(0))?.collect()
        }).map_err(err)?;
        if files.is_some_and(|f|f.iter().any(|id|!ids.contains(id))){return Err("BROKER_POSITION_CONFIRMATION_PREFIX_INVALID".into())}
        let mut known = BrokerAccountMappings::default();
        for id in ids {
            if files.is_some_and(|f|!f.contains(&id)){continue}
            let receipt = self.file_receipt(&id)?.ok_or("已确认来源缺少回执")?;
            let review = self.review(&receipt.review_id)?;
            let current = self.file_summary(&id)?;
            if receipt.file_id != id || review.id != receipt.review_id || review.file.id != id
                || serde_json::to_vec(&review.file).map_err(err)? != serde_json::to_vec(&current).map_err(err)? {
                return Err("已确认来源的文件或映射记录不一致".into());
            }
            if !current.parser.starts_with("ibkr-trade-confirmation-flex-csv-") { continue; }
            for group in &review.groups {
                let committed = receipt.commits.iter().find(|commit| commit.command.batch_id == group.batch_id)
                    .ok_or("已确认来源分组缺少提交回执")?;
                if committed.command.confirmed_ms > known_ms { continue; }
                if committed.reviewed != group.preview { return Err("已确认来源的预览与提交不一致".into()); }
                if committed.imported.is_empty() { continue; }
                let origin = current.groups.iter().find(|candidate| candidate.id == group.mapping.group)
                    .ok_or("已确认来源分组映射不一致")?;
                if origin.source_account.is_empty() || committed.imported.iter().any(|trade| trade.account != group.mapping.account || trade.currency != origin.currency) {
                    return Err("已确认来源账户归属不一致".into());
                }
                known.insert(&origin.source_account, &origin.currency, &group.mapping.account)?;
            }
        }
        Ok(known)
    }
    pub(crate) fn recent_cash_reports_for_file(&self, file: &str) -> Result<Vec<CashCheck>, String> {
        let source = self.file_summary(file)?;
        let receipt = self.file_receipt(file)?.ok_or("先确认导入，再读取来源现金对账历史")?;
        let account_ids = receipt.commits.iter()
            .map(|commit| commit.reviewed.context.account.id.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let records: Vec<(Vec<u8>, String)> = self.db.read(|cn| {
            cn.prepare("SELECT report,report_sha256 FROM financial_cash_checks WHERE file_id=?1 ORDER BY rowid DESC LIMIT 10")?
                .query_map(params![file], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect()
        }).map_err(err)?;
        records.into_iter().map(|(bytes, hash)| {
            if bytes_hash(&bytes) != hash { return Err("现金核对记录损坏".into()); }
            let report: CashCheck = serde_json::from_slice(&bytes).map_err(err)?;
            if report.file_id != file || report.raw_sha256 != source.raw_sha256
                || !account_ids.contains(report.account.as_str()) {
                return Err("现金核对与来源或账户不一致".into());
            }
            Ok(report)
        }).collect()
    }
    pub(crate) fn cash_reports(&self) -> Result<Vec<CashCheck>, String> {
        let records: Vec<(String, Vec<u8>, String)> = self
            .db
            .read(|c| {
                c.prepare(
                    "SELECT file_id,report,report_sha256 FROM financial_cash_checks ORDER BY rowid",
                )?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect()
            })
            .map_err(err)?;
        records
            .into_iter()
            .map(|(file, b, h)| {
                if bytes_hash(&b) != h {
                    return Err("现金核对记录损坏".into());
                }
                let report: CashCheck = serde_json::from_slice(&b).map_err(err)?;
                let source = self.file_summary(&file)?;
                if report.file_id != file
                    || report.raw_sha256 != source.raw_sha256
                    || self.file_receipt(&file)?.is_none()
                {
                    return Err("现金核对与来源不一致".into());
                }
                Ok(report)
            })
            .collect()
    }
    pub(crate) fn sources_page(&self, offset: u32) -> Result<Vec<FileSummary>, String> {
        let ids:Vec<String>=self.db.read(|c|c.prepare("SELECT id FROM financial_source_files WHERE owner=?1 ORDER BY rowid DESC LIMIT 20 OFFSET ?2")?.query_map(params![self.owner,offset],|r|r.get(0))?.collect()).map_err(err)?;
        ids.iter().map(|id| self.file_summary(id)).collect()
    }

    pub(crate) fn file(&self, file: &str) -> Result<(String, Vec<u8>, NormalizedFile), String> {
        let (name,raw,hash,n,nh):(String,Vec<u8>,String,Vec<u8>,String)=self.db.read(|cn|cn.query_row("SELECT name,raw,raw_sha256,normalized,normalized_sha256 FROM financial_source_files WHERE id=?1 AND owner=?2",params![file,self.owner],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))).map_err(err)?;
        if bytes_hash(&raw) != hash || bytes_hash(&n) != nh {
            return Err("原始文件或映射记录损坏".into());
        }
        let normalized: NormalizedFile = serde_json::from_slice(&n).map_err(crate::parser_feedback::readback)?;
        let parsed = if let Some(document)=replay_broker_month_trades(self.db,self.owner,&raw,&normalized)?{document}else{replay_archive_table(self.db,self.owner,&raw, &normalized)?.map(|(d, _)|d)
            .map(Ok).unwrap_or_else(||nanfeng_core::broker_csv::replay(&raw, &normalized.document.version))?};
        if serde_json::to_vec(&parsed).map_err(err)?
            != serde_json::to_vec(&normalized.document).map_err(err)?
        {
            return Err("来源解析不能重放".into());
        }
        Ok((name, raw, normalized))
    }
    pub fn file_summary(&self, file: &str) -> Result<FileSummary, String> {
        let (name, raw, n) = self.file(file)?;
        let archive_table = replay_archive_table(self.db,self.owner,&raw, &n)?.map(|(_, p)|p);
        let archive_table_confirmation = if archive_table.is_some() {
            Some(serde_json::from_value(n.policy["archive_table_confirmation"].clone()).map_err(err)?)
        } else { None };
        let archive_mapping_template = n.policy.get("archive_mapping_template").map(|v|serde_json::from_value(v.clone()).map_err(err)).transpose()?;
        let mut document = n.document;
        if document.version == nanfeng_core::broker_csv::FLEX_V1
            && nanfeng_core::broker_csv::replay(&raw, nanfeng_core::broker_csv::FLEX_V2)?
                .issues.iter().any(|issue| issue.contains("撤销/更正"))
        {
            document.issues.push("此旧版归档含未支持的撤销/更正成交；原文件和历史回执保留，但不能生成新导入预览".into());
        }
        let mut groups: BTreeMap<String, Group> = BTreeMap::new();
        for r in &document.rows {
            let key = group(&r.source_account, &r.symbol, &r.venue, &r.currency);
            groups
                .entry(key.clone())
                .or_insert_with(|| Group {
                    id: key,
                    source_account: r.source_account.clone(),
                    symbol: r.symbol.clone(),
                    venue: r.venue.clone(),
                    currency: r.currency.clone(),
                    lines: vec![],
                })
                .lines
                .push(r.line);
        }
        Ok(FileSummary {
            id: file.into(),
            name,
            raw_sha256: bytes_hash(&raw),
            parser: document.version.clone(),
            activity_source_account: if matches!(document.version.as_str(),
                nanfeng_core::broker_csv::ACTIVITY_V3 | nanfeng_core::broker_csv::ACTIVITY_V4 | nanfeng_core::broker_csv::ACTIVITY_V5) {
                nanfeng_core::holding_source::activity_scope(&raw).ok().map(|(account, _)| account)
            } else { None },
            groups: groups.into_values().collect(),
            document,
            archive_table,
            archive_table_confirmation,
            archive_mapping_template,
        })
    }
    pub(crate) fn review(&self, review: &str) -> Result<FileReview, String> {
        let (b, h): (Vec<u8>, String) = self
            .db
            .read(|cn| {
                cn.query_row(
                    "SELECT review,review_sha256 FROM financial_file_reviews WHERE id=?1",
                    [review],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
            })
            .map_err(err)?;
        if bytes_hash(&b) != h {
            return Err("文件预览已损坏".into());
        }
        let r: FileReview = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
        self.file(&r.file.id)?;
        Ok(r)
    }
    pub fn file_receipt(&self, file: &str) -> Result<Option<FileReceipt>, String> {
        self.file(file)?;
        let row: Option<(Vec<u8>, String)> = self
            .db
            .read(|cn| {
                cn.query_row(
                    "SELECT receipt,receipt_sha256 FROM financial_file_commits WHERE file_id=?1",
                    [file],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
            })
            .map_err(err)?;
        row.map(|(b, h)| {
            if bytes_hash(&b) != h {
                return Err("导入回执损坏".into());
            }
            let r: FileReceipt = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
            for c in &r.commits {
                if store::load_commit(self.db, &c.command.batch_id)
                    .map_err(err)?
                    .as_ref()
                    != Some(c)
                {
                    return Err("文件回执与交易提交不一致".into());
                }
            }
            Ok(r)
        })
        .transpose()
    }
    pub fn recent_files(&self) -> Result<Vec<FileSummary>, String> {
        let ids:Vec<String>=self.db.read(|cn|cn.prepare("SELECT id FROM financial_source_files WHERE owner=?1 ORDER BY rowid DESC LIMIT 20")?.query_map([&self.owner],|r|r.get(0))?.collect()).map_err(err)?;
        ids.iter().map(|id| self.file_summary(id)).collect()
    }
    pub(crate) fn import_source(&self, t: &TradeExecution) -> Result<String, String> {
        self.validated_import_source(t).map(|(proof, _)| proof)
    }
    pub(crate) fn validated_import_source(&self, t: &TradeExecution) -> Result<(String, ImportSourceLocation), String> {
        let(file,batch,line,candidate):(String,String,u32,String)=self.db.read(|cn|cn.query_row("SELECT file_id,batch_id,source_line,canonical_id FROM financial_trade_sources WHERE trade_id=?1",[&t.id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))).map_err(err)?;
        let receipt = self
            .file_receipt(&file)?
            .ok_or("导入交易没有已确认文件回执")?;
        let commit = receipt
            .commits
            .iter()
            .find(|c| c.command.batch_id == batch && c.imported.contains(t))
            .ok_or("交易不在已确认导入批次中")?;
        let review = self.review(&receipt.review_id)?;
        let g = review
            .groups
            .iter()
            .find(|g| g.batch_id == batch)
            .ok_or("来源映射缺失")?;
        let i = g
            .preview
            .rows
            .iter()
            .position(|r| r.row.id == candidate && r.row.value.as_ref() == Some(t))
            .ok_or("来源候选与交易不一致")?;
        if g.source_lines[i] != line as usize
            || g.mapping.account != t.account
            || g.mapping.listing != t.listing
            || commit.reviewed != g.preview
        {
            return Err("来源行/映射版本不一致".into());
        }
        let (name, raw, n) = self.file(&file)?;
        let source = n
            .document
            .rows
            .iter()
            .find(|r| r.line == line as usize)
            .ok_or("原始来源行缺失")?;
        if source.currency != t.currency {
            return Err("来源币种不匹配".into());
        }
        let proof = format!(
            "{name} · 原始第{line}行 · {} · SHA256 {} · {}",
            source.reference,
            bytes_hash(&raw),
            n.document.version
        );
        Ok((proof, ImportSourceLocation { file_id: file, source_line: line }))
    }
}
