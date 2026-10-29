//! Import-only human choice. No order, settlement, or cash mutation.
use super::{err, hash, installed, max, boundary, prefix_ids, records as sources, agreement, Boundary, Agreement, Receipt as SourceReceipt, WriteError};
use crate::{credentials::KeyRepository, ledger_workflow::Ledger};
use nanfeng_core::{decimal::DecimalValue, research::bytes_hash};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
pub const SOURCE:&str="fund-pending-source-human-adjudication-v1";
const TABLE:&str="fund_pending_adjudications";
const SCHEMA:&str="CREATE TABLE fund_pending_adjudications(id TEXT PRIMARY KEY,owner TEXT NOT NULL,account TEXT NOT NULL,recorded_ms INTEGER NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER pending_adjudications_no_update BEFORE UPDATE ON fund_pending_adjudications BEGIN SELECT RAISE(ABORT,'immutable pending adjudication'); END;
CREATE TRIGGER pending_adjudications_no_delete BEFORE DELETE ON fund_pending_adjudications BEGIN SELECT RAISE(ABORT,'immutable pending adjudication'); END;
CREATE TRIGGER pending_adjudications_no_replace BEFORE INSERT ON fund_pending_adjudications WHEN EXISTS(SELECT 1 FROM fund_pending_adjudications WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable pending adjudication'); END;";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {pub profile_id:String,pub account:String,pub source_receipt_id:String,pub reason:String}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRef {pub receipt_id:String,pub receipt_sha256:String}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prefix {
    #[serde(with="nanfeng_core::integer_text")] pub sources:i64,
    #[serde(with="nanfeng_core::integer_text")] pub profiles:i64,
    pub orders:Boundary,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    pub id:String,pub owner:String,pub draft:Draft,
    pub currency:String,pub basis:String,
    #[serde(with="nanfeng_core::integer_text")] pub cutoff_ms:i64,
    pub amount:DecimalValue,pub original_id:String,pub original_sha256:String,
    #[serde(with="nanfeng_core::integer_text")] pub reviewed_ms:i64,
    pub prefix:Prefix,pub sources:Vec<SourceRef>,pub source_fingerprint:String,pub facts_fingerprint:String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub id:String,pub source:String,pub frozen:Preview,
    #[serde(with="nanfeng_core::integer_text")] pub recorded_ms:i64,
}
#[derive(Clone, Debug, Serialize)]
pub struct Current {pub status:String,pub agreement:Agreement,pub prefix:Prefix,pub facts_fingerprint:String}
#[derive(Clone, Debug, Serialize)]
pub struct Item {pub receipt:Receipt,pub current:Current}
#[derive(Clone, Debug, Serialize)]
pub struct Page {pub rows:Vec<Item>,pub next_before:Option<String>}
#[derive(Clone, Debug, Serialize)]
pub struct Lookup {pub complete:bool,pub item:Option<Item>}
fn prefix(cn:&Connection)->Result<Prefix,String>{Ok(Prefix{sources:max(cn,"fund_pending_source_reviews")?,profiles:max(cn,"fund_platform_profiles")?,orders:boundary(cn)?})}
pub(super) fn id(p:&Preview)->Result<String,String>{Ok(hash(&(SOURCE,&p.owner,&p.draft,&p.currency,&p.basis,p.cutoff_ms,p.amount,&p.original_id,&p.original_sha256,p.reviewed_ms,&p.prefix,&p.sources,&p.source_fingerprint,&p.facts_fingerprint))?[..32].into())}
fn validate_time(now:i64)->Result<(),String>{if !(0..=nanfeng_core::fund_orders::MAX_TIME_MS).contains(&now){Err("裁决知识截止无效".into())}else{Ok(())}}
fn scoped<'a>(r:&SourceReceipt,rows:&'a [SourceReceipt])->Vec<&'a SourceReceipt>{
    let d=&r.frozen.draft;
    rows.iter().filter(|x|{let v=&x.frozen.draft;v.account==d.account && v.currency==d.currency && v.basis==d.basis && v.cutoff_ms==d.cutoff_ms}).collect()
}
fn prepare(cn:&Connection,owner:&str,d:Draft,now:i64,pre:Prefix)->Result<Preview,String>{
    validate_time(now)?;
    if d.reason.trim().is_empty() || d.reason.len()>4000 {return Err("须写明本人选择精确来源的理由".into())}
    super::validate_query(cn,owner,&d.profile_id,&d.account,now)?;
    let profiles=prefix_ids(cn,"fund_platform_profiles",pre.profiles)?;
    if !profiles.contains(&d.profile_id){return Err("选择的配置不在当时发布前缀".into())}
    crate::fund_platform_profiles::audit_facts(cn).map_err(err)?;
    if cn.query_row("SELECT EXISTS(SELECT 1 FROM fund_platform_profiles WHERE rowid>?1 AND recorded_ms<?2)",params![pre.profiles,now],|r|r.get::<_,bool>(0)).map_err(err)? {return Err("裁决配置前缀遗漏审阅前已发布配置".into())}
    let order_ids=prefix_ids(cn,"fund_orders",pre.orders.orders)?;
    let confirmation_ids=prefix_ids(cn,"fund_order_confirmations",pre.orders.confirmations)?;
    let termination_ids=prefix_ids(cn,"fund_order_terminations",pre.orders.terminations)?;
    // Publication dates come from audited identity receipts, never business dates.
    for (seq,fact) in crate::identity_fund_orders::audited_sequence(cn,owner,max(cn,"identity_fund_order_facts")?)? {
        use crate::identity_fund_orders::Fact;
        let recorded=match &fact {Fact::Candidate{recorded_ms,..}|Fact::Confirmed{recorded_ms,..}|Fact::Terminated{recorded_ms,..}|Fact::Cancelled{recorded_ms,..}=>*recorded_ms,Fact::File{file}=>file.received_ms,Fact::TerminationFile{file}=>file.received_ms};
        if recorded<now {
            let canonical_present=match &fact {Fact::Candidate{preview,..}=>order_ids.contains(&preview.order.id),Fact::Confirmed{preview,..}=>confirmation_ids.contains(&preview.confirmation.id),Fact::Terminated{termination,..}=>termination_ids.contains(&termination.id),_=>true};
            if seq>pre.orders.facts || !canonical_present{return Err("裁决订单前缀遗漏审阅前已发布事实或其规范记录".into())}
        }
    }
    let source_ids=prefix_ids(cn,"fund_pending_source_reviews",pre.sources)?;
    let all=sources(cn,owner)?;
    // A real prefix may omit later publications at the same millisecond, but cannot
    // omit sources already known strictly before review. Rehashed truncated prefixes
    // must not turn an incomplete set into a semantically valid frozen adjudication.
    if all.iter().any(|r|r.recorded_ms<now && !source_ids.contains(&r.id)){return Err("裁决发布前缀遗漏审阅前已知来源".into())}
    let rows:Vec<_>=all.into_iter().filter(|r|source_ids.contains(&r.id)).collect();
    if rows.iter().any(|r|r.recorded_ms>now){return Err("来源前缀包含当时未知收据".into())}
    let r=rows.iter().find(|r|r.id==d.source_receipt_id).ok_or("须选择已审计精确来源收据")?;
    let s=&r.frozen.draft;
    if s.profile_id!=d.profile_id || s.account!=d.account {return Err("裁决来源不属于精确配置或账户".into())}
    let amount=s.amount.ok_or("未知金额不能成为本人采用的声明")?;
    let cutoff_ms=s.cutoff_ms.ok_or("未知截止不能猜测裁决范围")?;
    let agreement=agreement(r,&rows,now)?;
    let source_refs=scoped(r,&rows).into_iter().map(|r|Ok(SourceRef{receipt_id:r.id.clone(),receipt_sha256:hash(r)?})).collect::<Result<Vec<_>,String>>()?;
    let facts=super::prepare(cn,owner,s.clone(),now,false,pre.orders.clone())?;
    let mut p=Preview{id:String::new(),owner:owner.into(),draft:d,currency:s.currency.clone(),basis:s.basis.clone(),cutoff_ms,amount,original_id:s.original_id.clone(),original_sha256:s.original_sha256.clone(),reviewed_ms:now,prefix:pre,sources:source_refs,source_fingerprint:agreement.input_fingerprint,facts_fingerprint:facts.facts_fingerprint};
    p.id=id(&p)?;Ok(p)
}
fn audit(cn:&Connection,owner:&str,r:&Receipt)->Result<(),String>{
    let p=&r.frozen;
    validate_time(p.reviewed_ms)?;validate_time(r.recorded_ms)?;
    if r.source!=SOURCE || r.id!=p.id || p.owner!=owner || r.recorded_ms<p.reviewed_ms || r.recorded_ms-p.reviewed_ms>300_000 || r.recorded_ms>nanfeng_core::fund_orders::MAX_TIME_MS
        || prepare(cn,owner,p.draft.clone(),p.reviewed_ms,p.prefix.clone())?!=*p {return Err("本人裁决冻结范围、选择或知识前缀审计失败".into())} Ok(())
}
fn records(cn:&Connection,owner:&str)->Result<Vec<Receipt>,String>{
    if !installed(cn,TABLE)?{return Ok(vec![])}
    let rows:Vec<(String,String,String,i64,Vec<u8>,String)>=cn.prepare("SELECT id,owner,account,recorded_ms,body,sha256 FROM fund_pending_adjudications ORDER BY rowid").map_err(err)?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
    rows.into_iter().map(|(id,o,a,t,b,h)|{
        let r:Receipt=serde_json::from_slice(&b).map_err(err)?;
        if o!=owner || id!=r.id || a!=r.frozen.draft.account || t!=r.recorded_ms || bytes_hash(&b)!=h || serde_json::to_vec(&r).map_err(err)?!=b {return Err("裁决收据身份或原字节损坏".into())}
        audit(cn,owner,&r)?;Ok(r)
    }).collect()
}
pub(super) fn audit_connection(cn:&Connection,owner:&str)->Result<Vec<Receipt>,String>{records(cn,owner)}
fn item(cn:&Connection,r:Receipt,now:i64)->Result<Item,String>{
    let p=&r.frozen;
    let current_prefix=prefix(cn)?;
    let latest=prepare(cn,&p.owner,p.draft.clone(),now,current_prefix.clone())?;
    let rows=sources(cn,&p.owner)?;
    let selected=rows.iter().find(|s|s.id==p.draft.source_receipt_id).ok_or("裁决选定来源不存在")?;
    // Multiple human choices may remain evidence-bound; never implies one current authority.
    let status=if p.prefix==current_prefix && p.source_fingerprint==latest.source_fingerprint && p.facts_fingerprint==latest.facts_fingerprint {"evidence_current"}else{"stale"};
    let current=Current{status:status.into(),agreement:agreement(selected,&rows,now)?,prefix:current_prefix,facts_fingerprint:latest.facts_fingerprint};
    Ok(Item{receipt:r,current})
}
impl<K:KeyRepository> Ledger<K> {
    pub fn prepare_fund_pending_adjudication(&mut self,d:Draft,now:i64)->Result<Preview,String>{
        self.financial_writable()?;
        self.vault.database().read(|cn|Ok((||prepare(cn,&self.owner,d,now,prefix(cn)?))())).map_err(err)?
    }
    pub fn confirm_fund_pending_adjudication(&mut self,p:&Preview,confirmed:bool,now:i64)->Result<Receipt,String>{
        self.financial_writable()?;
        validate_time(now)?;validate_time(p.reviewed_ms)?;
        if !confirmed || p.owner!=self.owner || now<p.reviewed_ms || now-p.reviewed_ms>300_000 || now>nanfeng_core::fund_orders::MAX_TIME_MS {return Err("须重新预览并明确本人确认裁决".into())}
        let owner=self.owner.clone();
        self.vault.database().write_domain(|tx|{
            let result=(||{
                if let Some(r)=records(tx,&owner)?.into_iter().find(|r|r.id==p.id){if r.frozen==*p{return Ok(r)}return Err("同ID裁决内容冲突".into())}
                if prepare(tx,&owner,p.draft.clone(),p.reviewed_ms,prefix(tx)?)?!=*p {return Err("来源或知识发布前缀已变，请重新预览裁决".into())}
                let r=Receipt{id:p.id.clone(),source:SOURCE.into(),frozen:p.clone(),recorded_ms:now};audit(tx,&owner,&r)?;
                if !installed(tx,TABLE)?{tx.execute_batch(SCHEMA).map_err(err)?}
                let b=serde_json::to_vec(&r).map_err(err)?;
                tx.execute("INSERT INTO fund_pending_adjudications VALUES(?1,?2,?3,?4,?5,?6)",params![r.id,owner,p.draft.account,now,b,bytes_hash(&b)]).map_err(err)?;Ok(r)
            })();result.map_err(WriteError::Invalid)
        }).map_err(err)
    }
    pub fn fund_pending_adjudication_by_id(&mut self,account:&str,id:&str,now:i64)->Result<Lookup,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_time(now)?;crate::fund_accounts::read(cn,&self.owner,account)?;
            let found=records(cn,&self.owner)?.into_iter().find(|r|r.id==id);
            let Some(r)=found else{return Ok(Lookup{complete:true,item:None})};
            if r.frozen.draft.account!=account || r.recorded_ms>now{return Err("精确裁决不属于账户或知识截止".into())}
            Ok(Lookup{complete:true,item:Some(item(cn,r,now)?)})
        })())).map_err(err)?
    }
    pub fn fund_pending_adjudication_page(&mut self,account:&str,before:Option<&str>,now:i64)->Result<Page,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_time(now)?;crate::fund_accounts::read(cn,&self.owner,account)?;
            let rows:Vec<_>=records(cn,&self.owner)?.into_iter().rev().filter(|r|r.frozen.draft.account==account && r.recorded_ms<=now).collect();
            let start=match before{None=>0,Some(id)=>rows.iter().position(|r|r.id==id).ok_or("裁决历史游标不属于精确账户")?+1};
            let more=rows.len()>start+30;
            let rows=rows.into_iter().skip(start).take(30).map(|r|item(cn,r,now)).collect::<Result<Vec<_>,_>>()?;
            let next_before=if more{rows.last().map(|r|r.receipt.id.clone())}else{None};Ok(Page{rows,next_before})
        })())).map_err(err)?
    }
}
