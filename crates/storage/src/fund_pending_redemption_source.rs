//! Reviewed exact-fund request shares; shares never post holdings or cash.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger, fund_pending_source as shared};
use nanfeng_core::{decimal::DecimalValue, fund_pending_redemption_source as core, research::bytes_hash};
use rusqlite::{Connection, params};
use serde::{Serialize, Deserialize};
pub use shared::Boundary;
use shared::optional_time;
#[cfg(test)]
#[path="fund_pending_redemption_recovery_contract.rs"]
mod recovery_contract;
pub const SOURCE:&str="fund-pending-redeem-reviewed-source-v1";
const TABLE:&str="fund_pending_redemption_source_reviews";
const SCHEMA:&str="CREATE TABLE fund_pending_redemption_source_reviews(id TEXT PRIMARY KEY,owner TEXT NOT NULL,profile_id TEXT NOT NULL,account TEXT NOT NULL,recorded_ms INTEGER NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER redemption_reviews_no_update BEFORE UPDATE ON fund_pending_redemption_source_reviews BEGIN SELECT RAISE(ABORT,'immutable redemption source'); END;
CREATE TRIGGER redemption_reviews_no_delete BEFORE DELETE ON fund_pending_redemption_source_reviews BEGIN SELECT RAISE(ABORT,'immutable redemption source'); END;
CREATE TRIGGER redemption_reviews_no_replace BEFORE INSERT ON fund_pending_redemption_source_reviews WHEN EXISTS(SELECT 1 FROM fund_pending_redemption_source_reviews WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable redemption source'); END;";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub statement_id:String, pub profile_id:String, pub account:String, pub account_reference:String,
    pub original_id:String, pub original_sha256:String, pub currency:String,
    pub shares:Option<DecimalValue>,
    #[serde(with="optional_time")] pub cutoff_ms:Option<i64>,
    pub basis:String, pub unit:String, pub locator:String, pub mapping_reason:String,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    pub id:String, pub owner:String, pub draft:Draft,
    #[serde(with="nanfeng_core::integer_text")] pub reviewed_ms:i64,
    pub boundary:Boundary, pub facts_fingerprint:String, pub profile_fingerprint:String,
    pub statement_fingerprint:String, pub comparison:core::Comparison,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub id:String, pub source:String, pub frozen:Preview,
    #[serde(with="nanfeng_core::integer_text")] pub recorded_ms:i64,
}
#[derive(Clone,Debug,Serialize)]
pub struct Item {pub receipt:Receipt,pub current:core::Comparison}
#[derive(Clone,Debug,Serialize)]
pub struct Page {pub rows:Vec<Item>,pub next_before:Option<String>}
#[derive(Clone,Debug,Serialize)]
pub struct Lookup {pub complete:bool,pub item:Option<Item>}
#[derive(Debug,thiserror::Error)]
enum WriteError {
    #[error(transparent)] Vault(#[from] crate::vault::VaultError),
    #[error("{0}")] Invalid(String),
}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
fn hash(v:&impl Serialize)->Result<String,String>{Ok(bytes_hash(&serde_json::to_vec(v).map_err(err)?))}
fn installed(cn:&Connection)->Result<bool,String>{cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name=?1)",[TABLE],|r|r.get(0)).map_err(err)}
fn id(p:&Preview)->Result<String,String>{Ok(hash(&(SOURCE,&p.owner,&p.draft,p.reviewed_ms,&p.boundary,&p.facts_fingerprint,&p.profile_fingerprint,&p.statement_fingerprint,&p.comparison))?[..32].into())}
fn validate_time(now:i64)->Result<(),String>{if (0..=nanfeng_core::fund_orders::MAX_TIME_MS).contains(&now){Ok(())}else{Err("赎回来源知识截止无效".into())}}
// The shared builder audits canonical/identity rows, raw original and profile.
// Only the audited statement receipt supplies the exact catalog/fund.
fn prepare(cn:&Connection,owner:&str,d:Draft,now:i64,current:bool,b:Boundary)->Result<Preview,String>{
    validate_time(now)?;
    let legacy=shared::Draft{profile_id:d.profile_id.clone(),account:d.account.clone(),account_reference:d.account_reference.clone(),original_id:d.original_id.clone(),original_sha256:d.original_sha256.clone(),currency:d.currency.clone(),amount:None,cutoff_ms:d.cutoff_ms,basis:nanfeng_core::fund_pending_source::BASIS.into(),locator:d.locator.clone(),mapping_reason:d.mapping_reason.clone()};
    let (s,profile_fingerprint)=shared::source(cn,owner,&legacy,now,current)?;
    let file=crate::identity_funds::file(cn,owner,&d.statement_id)?;
    let receipt=crate::identity_funds::receipt(cn,owner,&file)?.ok_or("赎回份额须选择已确认基金声明")?;
    let statement=&receipt.report.snapshot;
    let p=crate::identity_funds::profile(cn,owner,&d.profile_id)?;
    if file.profile_id!=d.profile_id || receipt.confirmed_ms>now || statement.owner!=owner
        || statement.profile_id!=d.profile_id || statement.currency!=d.currency
        || statement.status!=nanfeng_core::fund_reconciliation::FundSnapshotStatus::Confirmed || !p.enabled
    {return Err("基金声明不属于本人精确配置、币种或已知确认范围".into())}
    let statement_fingerprint=hash(&(&file,&receipt))?;
    let (facts,facts_fingerprint)=shared::evidence(cn,&s,now,&b)?;
    let source=core::Source{owner:s.owner,account:s.account,profile_id:s.profile_id,catalog:statement.catalog.clone(),fund:statement.fund.clone(),currency:s.currency,original_id:s.original_id,original_sha256:s.original_sha256,locator:s.locator,mapping_reason:s.mapping_reason,basis:d.basis.clone(),unit:d.unit.clone(),shares:d.shares,cutoff_ms:d.cutoff_ms,collected_ms:s.collected_ms};
    let comparison=core::compare(&source,&facts,now)?;
    let mut preview=Preview{id:String::new(),owner:owner.into(),draft:d,reviewed_ms:now,boundary:b,facts_fingerprint,profile_fingerprint,statement_fingerprint,comparison};
    preview.id=id(&preview)?;Ok(preview)
}
fn audit_prefix(cn:&Connection,owner:&str,p:&Preview)->Result<(),String>{
    use crate::identity_fund_orders::Fact;
    let b=&p.boundary;
    let orders=shared::prefix_ids(cn,"fund_orders",b.orders)?;
    let confirmations=shared::prefix_ids(cn,"fund_order_confirmations",b.confirmations)?;
    let terminations=shared::prefix_ids(cn,"fund_order_terminations",b.terminations)?;
    for (seq,fact) in crate::identity_fund_orders::audited_sequence(cn,owner,shared::boundary(cn)?.facts)? {
        let time=match &fact{Fact::Candidate{recorded_ms,..}|Fact::Confirmed{recorded_ms,..}|Fact::Terminated{recorded_ms,..}|Fact::Cancelled{recorded_ms,..}=>*recorded_ms,Fact::File{file}=>file.received_ms,Fact::TerminationFile{file}=>file.received_ms};
        if time<p.reviewed_ms {
            let present=match fact{Fact::Candidate{preview,..}=>orders.contains(&preview.order.id),Fact::Confirmed{preview,..}=>confirmations.contains(&preview.confirmation.id),Fact::Terminated{termination,..}=>terminations.contains(&termination.id),_=>true};
            if seq>b.facts || !present{return Err("赎回来源前缀遗漏审阅前已发布事实或规范记录".into())}
        }
    } Ok(())
}
fn audit_record(cn:&Connection,owner:&str,r:&Receipt)->Result<(),String>{
    let p=&r.frozen;
    validate_time(r.recorded_ms)?;
    if r.source!=SOURCE || r.id!=p.id || p.owner!=owner || r.recorded_ms<p.reviewed_ms || r.recorded_ms-p.reviewed_ms>300_000
        || prepare(cn,owner,p.draft.clone(),p.reviewed_ms,false,p.boundary.clone())?!=*p
    {return Err("赎回来源不可变收据审计失败".into())}
    audit_prefix(cn,owner,p)
}
fn records(cn:&Connection,owner:&str)->Result<Vec<Receipt>,String>{
    if !installed(cn)?{return Ok(vec![])}
    let rows:Vec<(String,String,String,String,i64,Vec<u8>,String)>=cn.prepare("SELECT id,owner,profile_id,account,recorded_ms,body,sha256 FROM fund_pending_redemption_source_reviews ORDER BY rowid").map_err(err)?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
    rows.into_iter().map(|(id,o,profile,account,time,body,sha)|{
        let r:Receipt=serde_json::from_slice(&body).map_err(err)?;
        if o!=owner || id!=r.id || profile!=r.frozen.draft.profile_id || account!=r.frozen.draft.account || time!=r.recorded_ms || bytes_hash(&body)!=sha || serde_json::to_vec(&r).map_err(err)?!=body{return Err("赎回收据身份或原文损坏".into())}
        audit_record(cn,owner,&r)?;Ok(r)
    }).collect()
}
pub(crate) fn audit_connection(cn:&Connection,owner:&str)->Result<Vec<u8>,String>{
    let rows=records(cn,owner)?;
    if rows.is_empty(){Ok(vec![])}else{serde_json::to_vec(&(SOURCE,rows)).map_err(err)}
}
fn validate_query(cn:&Connection,owner:&str,profile:&str,account:&str,now:i64)->Result<(),String>{
    validate_time(now)?;
    let p=crate::identity_funds::profile(cn,owner,profile)?;
    crate::fund_accounts::read(cn,owner,account)?;
    if p.account_reference!=account || p.recorded_ms>now{return Err("赎回历史账户或配置范围无效".into())}Ok(())
}
fn item(cn:&Connection,r:Receipt,now:i64)->Result<Item,String>{
    let p=prepare(cn,&r.frozen.owner,r.frozen.draft.clone(),now,false,shared::boundary(cn)?)?;
    Ok(Item{receipt:r,current:p.comparison})
}
impl<K:KeyRepository> Ledger<K> {
    pub fn fund_pending_redemption_source_profiles(&mut self,account:&str,before:Option<&str>,now:i64)->Result<shared::ProfilePage,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_time(now)?;crate::fund_accounts::read(cn,&self.owner,account)?;
            let mut rows:Vec<shared::HistoricalProfile>=vec![];
            for r in records(cn,&self.owner)?.into_iter().rev().filter(|r|r.frozen.draft.account==account && r.recorded_ms<=now){
                let id=&r.frozen.draft.profile_id;
                if let Some(row)=rows.iter_mut().find(|row|&row.profile_id==id){row.review_count=row.review_count.checked_add(1).ok_or("赎回历史数量溢出")?;row.last_reviewed_ms=row.last_reviewed_ms.max(r.recorded_ms);}
                else{let p=crate::identity_funds::profile(cn,&self.owner,id)?;if p.account_reference!=account || p.recorded_ms>now{return Err("赎回历史配置归属无效".into())}rows.push(shared::HistoricalProfile{profile_id:id.clone(),account:account.into(),configured_ms:p.recorded_ms,last_reviewed_ms:r.recorded_ms,review_count:1});}
            }
            rows.sort_by(|a,b|b.configured_ms.cmp(&a.configured_ms).then_with(||b.profile_id.cmp(&a.profile_id)));
            let start=match before{None=>0,Some(id)=>rows.iter().position(|r|r.profile_id==id).ok_or("赎回配置游标不属于精确账户")?+1};let more=rows.len()>start+30;let rows:Vec<_>=rows.into_iter().skip(start).take(30).collect();let next_before=if more{rows.last().map(|r|r.profile_id.clone())}else{None};Ok(shared::ProfilePage{rows,next_before})
        })())).map_err(err)?
    }
    pub fn prepare_fund_pending_redemption_source(&mut self,d:Draft,now:i64)->Result<Preview,String>{
        self.financial_writable()?;
        self.vault.database().read(|cn|Ok((||prepare(cn,&self.owner,d,now,true,shared::boundary(cn)?))())).map_err(err)?
    }
    pub fn confirm_fund_pending_redemption_source(&mut self,p:&Preview,confirmed:bool,now:i64)->Result<Receipt,String>{
        self.financial_writable()?;validate_time(now)?;
        if !confirmed || p.owner!=self.owner || now<p.reviewed_ms || now-p.reviewed_ms>300_000{return Err("须重新预览并明确确认赎回份额来源".into())}
        let owner=self.owner.clone();
        self.vault.database().write_domain(|tx|{
            (||{
                if let Some(r)=records(tx,&owner)?.into_iter().find(|r|r.id==p.id){if r.frozen==*p{return Ok(r)}return Err("同ID赎回来源内容冲突".into())}
                if prepare(tx,&owner,p.draft.clone(),p.reviewed_ms,true,shared::boundary(tx)?)?!=*p{return Err("赎回来源、配置或订单事实已变，请重新预览".into())}
                let r=Receipt{id:p.id.clone(),source:SOURCE.into(),frozen:p.clone(),recorded_ms:now};audit_record(tx,&owner,&r)?;
                if !installed(tx)?{tx.execute_batch(SCHEMA).map_err(err)?}
                let body=serde_json::to_vec(&r).map_err(err)?;
                tx.execute("INSERT INTO fund_pending_redemption_source_reviews VALUES(?1,?2,?3,?4,?5,?6,?7)",params![r.id,owner,p.draft.profile_id,p.draft.account,now,body,bytes_hash(&body)]).map_err(err)?;Ok(r)
            })().map_err(WriteError::Invalid)
        }).map_err(err)
    }
    pub fn fund_pending_redemption_source_by_id(&mut self,profile:&str,account:&str,id:&str,now:i64)->Result<Lookup,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_query(cn,&self.owner,profile,account,now)?;
            let found=records(cn,&self.owner)?.into_iter().find(|r|r.id==id);
            let Some(r)=found else{return Ok(Lookup{complete:true,item:None})};
            if r.frozen.draft.profile_id!=profile || r.frozen.draft.account!=account || r.recorded_ms>now{return Err("精确赎回收据不属于账户或知识截止".into())}
            Ok(Lookup{complete:true,item:Some(item(cn,r,now)?)})
        })())).map_err(err)?
    }
    pub fn fund_pending_redemption_source_page(&mut self,profile:&str,account:&str,before:Option<&str>,now:i64)->Result<Page,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_query(cn,&self.owner,profile,account,now)?;
            let rows:Vec<_>=records(cn,&self.owner)?.into_iter().rev().filter(|r|r.frozen.draft.profile_id==profile && r.frozen.draft.account==account && r.recorded_ms<=now).collect();
            let start=match before{None=>0,Some(id)=>rows.iter().position(|r|r.id==id).ok_or("赎回历史游标不属于精确账户")?+1};
            let more=rows.len()>start+30;
            let rows=rows.into_iter().skip(start).take(30).map(|r|item(cn,r,now)).collect::<Result<Vec<_>,_>>()?;
            let next_before=if more{rows.last().map(|r|r.receipt.id.clone())}else{None};Ok(Page{rows,next_before})
        })())).map_err(err)?
    }
    pub fn fund_pending_redemption_source_original(&mut self,profile:&str,account:&str,id:&str,now:i64)->Result<crate::fund_account_originals::Original,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_query(cn,&self.owner,profile,account,now)?;
            let r=records(cn,&self.owner)?.into_iter().find(|r|r.id==id).ok_or("缺精确已审计赎回收据")?;
            if r.frozen.draft.profile_id!=profile || r.frozen.draft.account!=account || r.recorded_ms>now{return Err("赎回原件收据范围不同".into())}
            crate::fund_account_originals::load(cn,&self.owner,&r.frozen.draft.original_id)
        })())).map_err(err)?
    }
}
