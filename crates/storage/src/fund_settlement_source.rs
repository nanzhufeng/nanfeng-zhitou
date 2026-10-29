//! Import's independent original comparison to one existing FundSettlement/Journal movement.
//! No orders, settlements, holdings or cash are created here.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger, fund_pending_source as shared};
use nanfeng_core::{decimal::DecimalValue, fund_settlement_source as core, research::bytes_hash, events::{AccountContext, Journal}};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use shared::optional_time;
pub const SOURCE:&str="fund-actual-settlement-reviewed-source-v1";
#[cfg(test)]
#[path="fund_settlement_source_recovery_contract.rs"]
mod recovery_contract;
const TABLE:&str="fund_settlement_source_reviews";
const SCHEMA:&str="CREATE TABLE fund_settlement_source_reviews(id TEXT PRIMARY KEY,owner TEXT NOT NULL,profile_id TEXT NOT NULL,account TEXT NOT NULL,recorded_ms INTEGER NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL,publication BLOB NOT NULL);
CREATE TRIGGER actual_reviews_no_update BEFORE UPDATE ON fund_settlement_source_reviews BEGIN SELECT RAISE(ABORT,'immutable actual source'); END;
CREATE TRIGGER actual_reviews_no_delete BEFORE DELETE ON fund_settlement_source_reviews BEGIN SELECT RAISE(ABORT,'immutable actual source'); END;
CREATE TRIGGER actual_reviews_no_replace BEFORE INSERT ON fund_settlement_source_reviews WHEN EXISTS(SELECT 1 FROM fund_settlement_source_reviews WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable actual source'); END;";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub profile_id:String, pub account:String, pub account_reference:String,
    pub original_id:String, pub original_sha256:String, pub cash_account:String,
    pub currency:String, pub cash_event_id:String, pub basis:String,
    pub amount:Option<DecimalValue>,
    #[serde(with="optional_time")] pub cutoff_ms:Option<i64>,
    pub locator:String, pub mapping_reason:String,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boundary {
    pub orders:shared::Boundary,
    #[serde(with="nanfeng_core::integer_text")] pub settlements:i64,
    #[serde(with="nanfeng_core::integer_text")] pub cash_records:i64,
    #[serde(with="nanfeng_core::integer_text")] pub aliases:i64,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    pub id:String, pub owner:String, pub draft:Draft,
    #[serde(with="nanfeng_core::integer_text")] pub reviewed_ms:i64,
    pub boundary:Boundary, pub profile_fingerprint:String, pub facts_fingerprint:String,
    pub comparison:core::Comparison,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub id:String,pub source:String,pub frozen:Preview,
    #[serde(with="nanfeng_core::integer_text")] pub recorded_ms:i64,
}
#[derive(Clone,Debug,Serialize)]
pub struct Item {pub receipt:Receipt,pub current:core::Comparison}
#[derive(Clone,Debug,Serialize)]
pub struct Lookup {pub complete:bool,pub item:Option<Item>}
#[derive(Clone,Debug,Serialize)]
pub struct Page {pub rows:Vec<Item>,pub next_before:Option<String>}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
fn bytes(v:&impl Serialize)->Result<Vec<u8>,String>{serde_json::to_vec(v).map_err(err)}
fn hash(v:&impl Serialize)->Result<String,String>{Ok(bytes_hash(&bytes(v)?))}
fn installed(cn:&Connection,t:&str)->Result<bool,String>{cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?1)",[t],|r|r.get(0)).map_err(err)}
fn max(cn:&Connection,t:&str)->Result<i64,String>{if !installed(cn,t)?{return Ok(0)}cn.query_row(&format!("SELECT COALESCE(MAX(rowid),0) FROM {t}"),[],|r|r.get(0)).map_err(err)}
fn boundary(cn:&Connection)->Result<Boundary,String>{Ok(Boundary{orders:shared::boundary(cn)?,settlements:max(cn,"fund_settlement_receipts")?,cash_records:max(cn,"cash_events")?,aliases:max(cn,"cash_source_bindings")?})}
// Only fixed internal table names reach these SQL helpers.
fn ids(cn:&Connection,t:&str,end:i64,column:&str)->Result<std::collections::BTreeSet<String>,String>{
    if end<0 || end>max(cn,t)?{return Err("实际来源发布边界无效".into())}
    if end==0{return Ok(Default::default())}
    if !cn.query_row(&format!("SELECT EXISTS(SELECT 1 FROM {t} WHERE rowid=?1)"),[end],|r|r.get::<_,bool>(0)).map_err(err)?{return Err("实际来源发布边界不存在".into())}
    cn.prepare(&format!("SELECT {column} FROM {t} WHERE rowid<=?1")).map_err(err)?.query_map([end],|r|r.get(0)).map_err(err)?.collect::<Result<_,_>>().map_err(err)
}
fn validate_time(now:i64)->Result<(),String>{if !(0..=nanfeng_core::fund_orders::MAX_TIME_MS).contains(&now){return Err("实际来源知识时间无效".into())}Ok(())}
fn mapped(cn:&Connection,owner:&str,d:&Draft,now:i64,current:bool)->Result<(core::Source,String),String>{
    let d0=shared::Draft{profile_id:d.profile_id.clone(),account:d.account.clone(),account_reference:d.account_reference.clone(),original_id:d.original_id.clone(),original_sha256:d.original_sha256.clone(),currency:d.currency.clone(),amount:d.amount,cutoff_ms:d.cutoff_ms,basis:d.basis.clone(),locator:d.locator.clone(),mapping_reason:d.mapping_reason.clone()};
    let (s,p)=shared::source(cn,owner,&d0,now,current)?;
    // Audit the exact cash registry; it may differ from the fund account reference.
    crate::accounts::context(cn,&AccountContext{owner:owner.into(),account:d.cash_account.clone(),currency:d.currency.clone()},false).map_err(err)?;
    Ok((core::Source{owner:s.owner,account:s.account,profile_id:s.profile_id,cash_account:d.cash_account.clone(),currency:s.currency,original_id:s.original_id,original_sha256:s.original_sha256,locator:s.locator,mapping_reason:s.mapping_reason,cash_event_id:d.cash_event_id.clone(),basis:s.basis,amount:s.amount,cutoff_ms:s.cutoff_ms,collected_ms:s.collected_ms},p))
}
// A successful exact prefix audit may be reused only within this call's SQLite
// transaction. Distinct historical prefixes are never derived from the current
// full prefix: their original part-order and all canonical checks still run.
struct SettlementAudit<'a> {
    cn:&'a Connection,
    owner:&'a str,
    current:Option<(i64,std::rc::Rc<Vec<crate::fund_settlements::Receipt>>)>,
}
impl<'a> SettlementAudit<'a> {
    fn new(cn:&'a Connection,owner:&'a str)->Self{Self{cn,owner,current:None}}
    fn prefix(&mut self,end:i64)->Result<std::rc::Rc<Vec<crate::fund_settlements::Receipt>>,String>{
        // read() itself does not open a transaction. Standalone preview calls
        // in autocommit must audit afresh rather than cache across SELECTs.
        let snapshot=!self.cn.is_autocommit();
        if snapshot {if let Some((at,rows))=&self.current {if *at==end{return Ok(rows.clone())}}}
        let rows=std::rc::Rc::new(crate::fund_settlements::receipts_prefix(self.cn,self.owner,end)?);
        // Retain one complete current prefix, never all historical prefixes
        // (which would accumulate quadratic memory as the source count grows).
        if snapshot && end==max(self.cn,"fund_settlement_receipts")? {self.current=Some((end,rows.clone()));}
        Ok(rows)
    }
}
fn evidence(audit:&mut SettlementAudit<'_>,s:&core::Source,now:i64,b:&Boundary)->Result<(core::EvidenceSet,String),String>{
    let cn=audit.cn;
    if s.owner!=audit.owner{return Err("实际来源审计归属不同".into())}
    // Reuse the canonical identity/order audit, including its four real rowid prefixes.
    let order_source=nanfeng_core::fund_pending_source::Source{owner:s.owner.clone(),account:s.account.clone(),profile_id:s.profile_id.clone(),currency:s.currency.clone(),original_id:s.original_id.clone(),original_sha256:s.original_sha256.clone(),locator:s.locator.clone(),mapping_reason:s.mapping_reason.clone(),basis:s.basis.clone(),amount:s.amount,cutoff_ms:s.cutoff_ms,collected_ms:s.collected_ms};
    let (order_evidence,order_hash)=shared::evidence(cn,&order_source,now,&b.orders)?;
    // Equal milliseconds cannot establish publication order. The independent
    // capsule binds that case; these audited facts additionally enforce older floors.
    let order_ids=shared::prefix_ids(cn,"fund_orders",b.orders.orders)?;
    let confirmation_ids=shared::prefix_ids(cn,"fund_order_confirmations",b.orders.confirmations)?;
    let termination_ids=shared::prefix_ids(cn,"fund_order_terminations",b.orders.terminations)?;
    for (seq,fact) in crate::identity_fund_orders::audited_sequence(cn,&s.owner,shared::boundary(cn)?.facts)? {
        use crate::identity_fund_orders::Fact;
        let time=match &fact{Fact::Candidate{recorded_ms,..}|Fact::Confirmed{recorded_ms,..}|Fact::Terminated{recorded_ms,..}|Fact::Cancelled{recorded_ms,..}=>*recorded_ms,Fact::File{file}=>file.received_ms,Fact::TerminationFile{file}=>file.received_ms};
        let present=match &fact{Fact::Candidate{preview,..}=>order_ids.contains(&preview.order.id),Fact::Confirmed{preview,..}=>confirmation_ids.contains(&preview.confirmation.id),Fact::Terminated{termination,..}=>termination_ids.contains(&termination.id),_=>true};
        if time<now && (seq>b.orders.facts || !present){return Err("实际来源前缀遗漏审阅前订单事实或规范记录".into())}
    }
    let receipt_ids=ids(cn,"fund_settlement_receipts",b.settlements,"id")?;
    let cash_ids=ids(cn,"cash_events",b.cash_records,"id")?;
    let alias_ids=ids(cn,"cash_source_bindings",b.aliases,"CAST(rowid AS TEXT)")?;
    let receipts=audit.prefix(b.settlements)?;
    if receipts.len()!=receipt_ids.len(){return Err("结算发布前缀身份集合不完整".into())}
    let current_receipts=audit.prefix(max(cn,"fund_settlement_receipts")?)?;
    for r in current_receipts.iter() {
        if r.recorded_ms<now && !receipt_ids.contains(&r.preview.id){return Err("实际来源前缀遗漏审阅前结算".into())}
    }
    if !receipts.iter().any(|r|r.cash_record.event.id==s.cash_event_id && r.preview.context.account==s.cash_account && r.recorded_ms<=now){return Err("须选择已审计且当时已发布的精确结算现金事件".into())}
    if cn.query_row("SELECT EXISTS(SELECT 1 FROM cash_events WHERE rowid>?1 AND recorded_ms<?2)",params![b.cash_records,now],|r|r.get::<_,bool>(0)).map_err(err)?{return Err("实际来源前缀遗漏审阅前Journal记录".into())}
    let mut rows=vec![];let mut journals=vec![];
    for r in receipts.iter() {
        let p=&r.preview;
        if r.cash_record.event.id!=s.cash_event_id || p.context.account!=s.cash_account{continue}
        let seq:i64=cn.query_row("SELECT rowid FROM fund_settlement_receipts WHERE id=?1",[&p.id],|r|r.get(0)).map_err(err)?;
        if !order_evidence.orders.iter().any(|o|o.order==p.order) || !order_evidence.confirmations.iter().any(|c|c.confirmation==p.confirmation){return Err("结算所绑定订单或确认缺少当时发布证据".into())}
        if !cash_ids.contains(&r.cash_record.event.id){return Err("结算现金缺少当时发布记录".into())}
        let journal=crate::events::load(cn,&p.context).map_err(err)?;
        let published:Vec<_>=journal.records().iter().filter(|r|cash_ids.contains(&r.event.id)).cloned().collect();
        let historical=Journal::from_records(p.context.clone(),published.clone()).map_err(err)?;
        let at=published.iter().take_while(|r|r.recorded_ms<=now).last().map_or(0,|r|r.seq);
        let current=historical.heads_at(at).get(r.cash_record.root.as_str()).is_some_and(|head|head.event.id==r.cash_record.event.id && head.event.action.fact().is_some());
        let fact=r.cash_record.event.action.fact().ok_or("结算无现金事实")?;
        rows.push(core::KnownSettlement{fact_seq:seq as u64,recorded_ms:r.recorded_ms,receipt_id:p.id.clone(),order:p.order.clone(),confirmation:p.confirmation.clone(),terminated:order_evidence.terminations.iter().any(|t|t.termination.order_id==p.order.id && t.termination.recorded_ms<=now),wire:p.file.wire.clone().ok_or("结算缺原文")?,cash:p.context.clone(),cash_event_id:r.cash_record.event.id.clone(),cash_amount:fact.amount,cash_effective_ms:fact.effective_ms,cash_current:current});
        journals.push(published);
    }
    let aliases=crate::events::source_bindings(cn).map_err(err)?;
    let mut published_aliases=vec![];
    for alias in aliases {
        let rowid:i64=cn.query_row("SELECT rowid FROM cash_source_bindings WHERE owner=?1 AND account=?2 AND source=?3 AND natural_key=?4",params![alias.context.owner,alias.context.account,alias.source,alias.natural_key],|r|r.get(0)).map_err(err)?;
        if alias.recorded_ms<now && rowid>b.aliases{return Err("实际来源前缀遗漏审阅前别名".into())}
        if alias_ids.contains(&rowid.to_string()){published_aliases.push(alias)}
    }
    for r in receipts.iter() {
        if r.cash_record.event.id==s.cash_event_id && !published_aliases.iter().any(|a|a.context==r.preview.context && a.event_id==s.cash_event_id && r.preview.file.wire.as_ref().is_some_and(|w|a.source==w.source && a.natural_key==w.source_ref)){return Err("结算别名缺少当时发布绑定".into())}
    }
    let fingerprint=hash(&(b,order_hash,receipts.as_ref(),&journals,&published_aliases))?;
    Ok((core::EvidenceSet{complete:true,knowledge_end:b.settlements as u64,settlements:rows},fingerprint))
}
fn preview_id(p:&Preview)->Result<String,String>{Ok(hash(&(SOURCE,&p.owner,&p.draft,p.reviewed_ms,&p.boundary,&p.profile_fingerprint,&p.facts_fingerprint,&p.comparison))?[..32].into())}
fn prepare(cn:&Connection,owner:&str,d:Draft,now:i64,current:bool,b:Boundary)->Result<Preview,String>{
    prepare_with_audit(&mut SettlementAudit::new(cn,owner),d,now,current,b)
}
fn prepare_with_audit(audit:&mut SettlementAudit<'_>,d:Draft,now:i64,current:bool,b:Boundary)->Result<Preview,String>{
    let cn=audit.cn;let owner=audit.owner;
    validate_time(now)?;let (s,profile_fingerprint)=mapped(cn,owner,&d,now,current)?;
    let (facts,facts_fingerprint)=evidence(audit,&s,now,&b)?;
    let comparison=core::compare(&s,&facts,now)?;
    let mut p=Preview{id:String::new(),owner:owner.into(),draft:d,reviewed_ms:now,boundary:b,profile_fingerprint,facts_fingerprint,comparison};p.id=preview_id(&p)?;Ok(p)
}
// This second local copy detects receipt-only rewrites, including equal milliseconds.
// It is not a trusted signature: rewriting both copies can yield another valid history.
fn publication(p:&Preview)->Result<Vec<u8>,String>{bytes(&(SOURCE,&p.owner,p.reviewed_ms,&p.boundary,&p.profile_fingerprint,&p.facts_fingerprint))}
fn audit_record(cn:&Connection,owner:&str,r:&Receipt)->Result<(),String>{
    audit_record_with(&mut SettlementAudit::new(cn,owner),r)
}
fn audit_record_with(audit:&mut SettlementAudit<'_>,r:&Receipt)->Result<(),String>{
    let owner=audit.owner;
    validate_time(r.recorded_ms)?;let p=&r.frozen;
    if r.source!=SOURCE || r.id!=p.id || p.owner!=owner || r.recorded_ms<p.reviewed_ms || r.recorded_ms-p.reviewed_ms>300_000 || prepare_with_audit(audit,p.draft.clone(),p.reviewed_ms,false,p.boundary.clone())?!=*p{return Err("实际结算来源冻结审计失败".into())}Ok(())
}
fn records(cn:&Connection,owner:&str)->Result<Vec<Receipt>,String>{
    // All cached prefixes and every source body/capsule must observe the same
    // database state, including when read() merely invokes a closure. Existing
    // confirmation/recovery transactions are reused without nesting or writes.
    if !cn.is_autocommit(){return records_in_snapshot(cn,owner)}
    let tx=rusqlite::Transaction::new_unchecked(cn,rusqlite::TransactionBehavior::Deferred).map_err(err)?;
    let rows=records_in_snapshot(&tx,owner)?;
    tx.commit().map_err(err)?;
    Ok(rows)
}
fn records_in_snapshot(cn:&Connection,owner:&str)->Result<Vec<Receipt>,String>{
    if !installed(cn,TABLE)?{return Ok(vec![])}
    let mut audit=SettlementAudit::new(cn,owner);
    let rows:Vec<(String,String,String,String,i64,Vec<u8>,String,Vec<u8>)>=cn.prepare("SELECT id,owner,profile_id,account,recorded_ms,body,sha256,publication FROM fund_settlement_source_reviews ORDER BY rowid").map_err(err)?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?))).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
    rows.into_iter().map(|(id,o,profile,account,time,b,h,seal)|{let r:Receipt=serde_json::from_slice(&b).map_err(err)?;
        if o!=owner || id!=r.id || profile!=r.frozen.draft.profile_id || account!=r.frozen.draft.account || time!=r.recorded_ms || h!=bytes_hash(&b) || bytes(&r)?!=b || publication(&r.frozen)?!=seal{return Err("实际来源身份、原文或独立发布证据损坏".into())}audit_record_with(&mut audit,&r)?;Ok(r)
    }).collect()
}
pub(crate) fn audit_connection(cn:&Connection,owner:&str)->Result<Vec<u8>,String>{let rows=records(cn,owner)?;if rows.is_empty(){Ok(vec![])}else{bytes(&(SOURCE,rows))}}
fn validate_query(cn:&Connection,owner:&str,profile:&str,account:&str,now:i64)->Result<(),String>{validate_time(now)?;let p=crate::identity_funds::profile(cn,owner,profile)?;crate::fund_accounts::read(cn,owner,account)?;if p.account_reference!=account || p.recorded_ms>now{return Err("实际来源历史范围无效".into())}Ok(())}
fn item(cn:&Connection,r:Receipt,now:i64)->Result<Item,String>{let p=prepare(cn,&r.frozen.owner,r.frozen.draft.clone(),now,false,boundary(cn)?)?;Ok(Item{receipt:r,current:p.comparison})}
#[derive(Debug,thiserror::Error)]
enum WriteError {#[error(transparent)]Vault(#[from]crate::vault::VaultError),#[error("{0}")]Invalid(String)}
impl<K:KeyRepository> Ledger<K> {
    /// Discover only audited actual-source-bearing versions of an exact owned fund account.
    /// Stable configuration ordering keeps later reviews from moving rows across a cursor.
    pub fn fund_settlement_source_profiles(&mut self,account:&str,before:Option<&str>,now:i64)->Result<shared::ProfilePage,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_time(now)?;crate::fund_accounts::read(cn,&self.owner,account)?;
            let mut rows:Vec<shared::HistoricalProfile>=vec![];
            for r in records(cn,&self.owner)?.into_iter().rev().filter(|r|r.frozen.draft.account==account && r.recorded_ms<=now){
                let id=&r.frozen.draft.profile_id;
                if let Some(row)=rows.iter_mut().find(|row|&row.profile_id==id){row.review_count=row.review_count.checked_add(1).ok_or("实际来源历史数量溢出")?;row.last_reviewed_ms=row.last_reviewed_ms.max(r.recorded_ms);}
                else{let p=crate::identity_funds::profile(cn,&self.owner,id)?;if p.account_reference!=account || p.recorded_ms>now{return Err("实际来源历史配置归属无效".into())}rows.push(shared::HistoricalProfile{profile_id:id.clone(),account:account.into(),configured_ms:p.recorded_ms,last_reviewed_ms:r.recorded_ms,review_count:1});}
            }
            rows.sort_by(|a,b|b.configured_ms.cmp(&a.configured_ms).then_with(||b.profile_id.cmp(&a.profile_id)));
            let start=match before{None=>0,Some(id)=>rows.iter().position(|r|r.profile_id==id).ok_or("实际来源配置游标不属于精确账户")?+1};let more=rows.len()>start+30;let rows:Vec<_>=rows.into_iter().skip(start).take(30).collect();let next_before=if more{rows.last().map(|r|r.profile_id.clone())}else{None};Ok(shared::ProfilePage{rows,next_before})
        })())).map_err(err)?
    }
    pub fn prepare_fund_settlement_source(&mut self,d:Draft,now:i64)->Result<Preview,String>{self.financial_writable()?;self.vault.database().read(|cn|Ok((||prepare(cn,&self.owner,d,now,true,boundary(cn)?))())).map_err(err)?}
    pub fn confirm_fund_settlement_source(&mut self,p:&Preview,confirmed:bool,now:i64)->Result<Receipt,String>{
        self.financial_writable()?;validate_time(now)?;
        if !confirmed || p.owner!=self.owner || now<p.reviewed_ms || now-p.reviewed_ms>300_000{return Err("须重新预览并明确确认实际结算来源".into())}
        let owner=self.owner.clone();self.vault.database().write_domain(|tx|(||{
            if let Some(r)=records(tx,&owner)?.into_iter().find(|r|r.id==p.id){if r.frozen==*p{return Ok(r)}return Err("同ID实际来源内容冲突".into())}
            if prepare(tx,&owner,p.draft.clone(),p.reviewed_ms,true,boundary(tx)?)?!=*p{return Err("原件、配置或真实发布前缀已变，须重新预览".into())}
            let r=Receipt{id:p.id.clone(),source:SOURCE.into(),frozen:p.clone(),recorded_ms:now};audit_record(tx,&owner,&r)?;
            if !installed(tx,TABLE)?{tx.execute_batch(SCHEMA).map_err(err)?}
            let body=bytes(&r)?;tx.execute("INSERT INTO fund_settlement_source_reviews VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![r.id,owner,p.draft.profile_id,p.draft.account,now,body,bytes_hash(&body),publication(p)?]).map_err(err)?;Ok(r)
        })().map_err(WriteError::Invalid)).map_err(err)
    }
    pub fn fund_settlement_source_by_id(&mut self,profile:&str,account:&str,id:&str,now:i64)->Result<Lookup,String>{self.vault.database().read(|cn|Ok((||{
        validate_query(cn,&self.owner,profile,account,now)?;let r=records(cn,&self.owner)?.into_iter().find(|r|r.id==id);
        if let Some(r)=r {if r.frozen.draft.profile_id!=profile || r.frozen.draft.account!=account || r.recorded_ms>now{return Err("实际来源完整回读范围不同".into())}Ok(Lookup{complete:true,item:Some(item(cn,r,now)?)})}else{Ok(Lookup{complete:true,item:None})}
    })())).map_err(err)?}
    pub fn fund_settlement_source_page(&mut self,profile:&str,account:&str,before:Option<&str>,now:i64)->Result<Page,String>{self.vault.database().read(|cn|Ok((||{
        validate_query(cn,&self.owner,profile,account,now)?;let rows:Vec<_>=records(cn,&self.owner)?.into_iter().rev().filter(|r|r.frozen.draft.profile_id==profile && r.frozen.draft.account==account && r.recorded_ms<=now).collect();let start=match before{None=>0,Some(id)=>rows.iter().position(|r|r.id==id).ok_or("实际来源历史游标范围不同")?+1};let more=rows.len()>start+30;let rows=rows.into_iter().skip(start).take(30).map(|r|item(cn,r,now)).collect::<Result<Vec<_>,_>>()?;let next_before=if more{rows.last().map(|r|r.receipt.id.clone())}else{None};Ok(Page{rows,next_before})
    })())).map_err(err)?}
    pub fn fund_settlement_source_original(&mut self,profile:&str,account:&str,id:&str,now:i64)->Result<crate::fund_account_originals::Original,String>{self.vault.database().read(|cn|Ok((||{
        validate_query(cn,&self.owner,profile,account,now)?;let r=records(cn,&self.owner)?.into_iter().find(|r|r.id==id).ok_or("缺精确实际来源收据")?;if r.frozen.draft.profile_id!=profile || r.frozen.draft.account!=account || r.recorded_ms>now{return Err("实际来源原件范围不同".into())}crate::fund_account_originals::load(cn,&self.owner,&r.frozen.draft.original_id)
    })())).map_err(err)?}
}
