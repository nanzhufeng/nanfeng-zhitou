//! Import owns reviewed source evidence; FundOrder owns lifecycle facts; no cash writes.
#[path="fund_pending_adjudication.rs"]
pub mod adjudication;
#[cfg(test)]
#[path="fund_pending_source_recovery_contract.rs"]
mod recovery_contract;
use crate::{credentials::KeyRepository, ledger_workflow::Ledger, identity_fund_orders::{self as orders, Fact}};
use nanfeng_core::{decimal::DecimalValue, fund_pending_source as core, cash_reconciliation::Reconciliation, research::bytes_hash};
use rusqlite::{Connection, params};
use serde::{Serialize, Deserialize};
pub const SOURCE: &str = "fund-pending-subscribe-reviewed-source-v1";
const SCHEMA: &str = "CREATE TABLE fund_pending_source_reviews(id TEXT PRIMARY KEY,owner TEXT NOT NULL,profile_id TEXT NOT NULL,account TEXT NOT NULL,recorded_ms INTEGER NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER pending_reviews_no_update BEFORE UPDATE ON fund_pending_source_reviews BEGIN SELECT RAISE(ABORT,'immutable pending source'); END;
CREATE TRIGGER pending_reviews_no_delete BEFORE DELETE ON fund_pending_source_reviews BEGIN SELECT RAISE(ABORT,'immutable pending source'); END;
CREATE TRIGGER pending_reviews_no_replace BEFORE INSERT ON fund_pending_source_reviews WHEN EXISTS(SELECT 1 FROM fund_pending_source_reviews WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable pending source'); END;";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub profile_id:String, pub account:String, pub account_reference:String,
    pub original_id:String, pub original_sha256:String, pub currency:String,
    pub amount:Option<DecimalValue>,
    #[serde(with="optional_time")]
    pub cutoff_ms:Option<i64>,
    pub basis:String, pub locator:String, pub mapping_reason:String,
}
// New protocol only: every time/sequence crossing JSON is lossless text.
pub(crate) mod optional_time {
    use serde::{Serialize,Deserialize,Serializer,Deserializer};
    pub fn serialize<S:Serializer>(v:&Option<i64>,s:S)->Result<S::Ok,S::Error>{v.map(|x|x.to_string()).serialize(s)}
    pub fn deserialize<'de,D:Deserializer<'de>>(d:D)->Result<Option<i64>,D::Error>{Option::<String>::deserialize(d)?.map(|s|s.parse().map_err(serde::de::Error::custom)).transpose()}
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub basis:String, pub algorithm:String,
    #[serde(with="optional_time")]
    pub cutoff_ms:Option<i64>,
    #[serde(with="nanfeng_core::integer_text")]
    pub known_ms:i64,
    #[serde(with="nanfeng_core::integer_text")]
    pub knowledge_end:i64,
    pub pending_order_ids:Vec<String>, pub comparison:Reconciliation, pub input_fingerprint:String,
}
impl TryFrom<core::Comparison> for Comparison {
    type Error=String;
    fn try_from(v:core::Comparison)->Result<Self,String>{Ok(Self{basis:v.basis,algorithm:v.algorithm,cutoff_ms:v.cutoff_ms,known_ms:v.known_ms,knowledge_end:v.knowledge_end.try_into().map_err(|_|"知识序列超出存储范围")?,pending_order_ids:v.pending_order_ids,comparison:v.comparison,input_fingerprint:v.input_fingerprint})}
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boundary {
    #[serde(with="nanfeng_core::integer_text")] pub facts:i64,
    #[serde(with="nanfeng_core::integer_text")] pub orders:i64,
    #[serde(with="nanfeng_core::integer_text")] pub confirmations:i64,
    #[serde(with="nanfeng_core::integer_text")] pub terminations:i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    pub id:String, pub owner:String, pub draft:Draft,
    #[serde(with="nanfeng_core::integer_text")] pub reviewed_ms:i64,
    pub boundary:Boundary, pub facts_fingerprint:String, pub profile_fingerprint:String,
    pub comparison:Comparison,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub id:String, pub source:String, pub frozen:Preview,
    #[serde(with="nanfeng_core::integer_text")] pub recorded_ms:i64,
}
#[derive(Clone, Debug, Serialize)]
pub struct Item {pub receipt:Receipt,pub current:Comparison,pub current_agreement:Agreement}
#[derive(Clone, Debug, Serialize)]
pub struct AmountSource {
    pub amount:DecimalValue, pub source_count:u32, pub profile_id:String, pub receipt_id:String,
    pub original_id:String, pub original_sha256:String,
}
/// Current source declarations only; never changes frozen comparisons or chooses authority.
#[derive(Clone, Debug, Serialize)]
pub struct Agreement {
    pub status:String, pub account:String, pub currency:String, pub basis:String,
    #[serde(with="optional_time")] pub cutoff_ms:Option<i64>,
    #[serde(with="nanfeng_core::integer_text")] pub known_ms:i64,
    pub source_count:u32, pub missing_amount_count:u32, pub amount_count:u32,
    pub amounts:Vec<AmountSource>, pub omitted_amount_count:u32, pub input_fingerprint:String,
}
#[derive(Clone, Debug, Serialize)]
pub struct Page {pub rows:Vec<Item>,pub next_before:Option<String>}
#[derive(Clone, Debug, Serialize)]
pub struct Lookup {pub complete:bool,pub item:Option<Item>}
#[derive(Clone, Debug, Serialize)]
pub struct HistoricalProfile {
    pub profile_id:String, pub account:String,
    #[serde(with="nanfeng_core::integer_text")] pub configured_ms:i64,
    #[serde(with="nanfeng_core::integer_text")] pub last_reviewed_ms:i64,
    pub review_count:u32,
}
#[derive(Clone, Debug, Serialize)]
pub struct ProfilePage {pub rows:Vec<HistoricalProfile>,pub next_before:Option<String>}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
#[derive(Debug, thiserror::Error)]
enum WriteError {
    #[error(transparent)] Vault(#[from] crate::vault::VaultError),
    #[error("{0}")] Invalid(String),
}
fn hash(v:&impl Serialize)->Result<String,String>{Ok(bytes_hash(&serde_json::to_vec(v).map_err(err)?))}
fn installed(cn:&Connection,table:&str)->Result<bool,String>{cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name=?1)",[table],|r|r.get(0)).map_err(err)}
fn max(cn:&Connection,table:&str)->Result<i64,String>{if !installed(cn,table)?{return Ok(0)} cn.query_row(&format!("SELECT COALESCE(MAX(rowid),0) FROM {table}"),[],|r|r.get(0)).map_err(err)}
pub(crate) fn boundary(cn:&Connection)->Result<Boundary,String>{Ok(Boundary{facts:max(cn,"identity_fund_order_facts")?,orders:max(cn,"fund_orders")?,confirmations:max(cn,"fund_order_confirmations")?,terminations:max(cn,"fund_order_terminations")?})}
pub(crate) fn prefix_ids(cn:&Connection,table:&str,end:i64)->Result<std::collections::BTreeSet<String>,String>{
    let current=max(cn,table)?;
    if end<0 || end>current {return Err("冻结规范事实边界无效".into())}
    if end==0{return Ok(Default::default())}
    if !cn.query_row(&format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE rowid=?1)"),[end],|r|r.get::<_,bool>(0)).map_err(err)?{return Err("冻结事实边界不存在".into())}
    cn.prepare(&format!("SELECT id FROM {table} WHERE rowid<=?1")).map_err(err)?.query_map([end],|r|r.get(0)).map_err(err)?.collect::<Result<_,_>>().map_err(err)
}
pub(crate) fn source(cn:&Connection,owner:&str,d:&Draft,known:i64,current:bool)->Result<(core::Source,String),String>{
    let p=crate::identity_funds::profile(cn,owner,&d.profile_id)?;
    let account=crate::fund_accounts::read(cn,owner,&d.account)?;
    if p.account_reference!=d.account || d.account_reference!=d.account || account.platform!=p.platform {
        return Err("须明确映射本人原件账户到同一已建订单账户，不能使用现金账户或历史逻辑槽".into())
    }
    if current && crate::fund_account_originals::current_scope(cn,owner,&d.profile_id)?.account_reference!=d.account {return Err("账户配置已变".into())}
    let o=crate::fund_account_originals::load(cn,owner,&d.original_id)?;
    if o.scope.profile_id!=d.profile_id || o.scope.account_reference!=d.account_reference || o.document_sha256!=d.original_sha256 || p.recorded_ms>known {return Err("来源原件内容、精确身份或配置时间不同".into())}
    Ok((core::Source{owner:owner.into(),account:d.account.clone(),profile_id:d.profile_id.clone(),currency:d.currency.clone(),original_id:d.original_id.clone(),original_sha256:d.original_sha256.clone(),locator:d.locator.clone(),mapping_reason:d.mapping_reason.clone(),basis:d.basis.clone(),amount:d.amount,cutoff_ms:d.cutoff_ms,collected_ms:o.collected_ms},hash(&p)?))
}
pub(crate) fn evidence(cn:&Connection,s:&core::Source,known:i64,b:&Boundary)->Result<(core::EvidenceSet,String),String>{
    let fact_ids=prefix_ids(cn,"identity_fund_order_facts",b.facts)?;
    let order_ids=prefix_ids(cn,"fund_orders",b.orders)?;
    let confirm_ids=prefix_ids(cn,"fund_order_confirmations",b.confirmations)?;
    let term_ids=prefix_ids(cn,"fund_order_terminations",b.terminations)?;
    let rows=orders::audited_sequence(cn,&s.owner,b.facts)?;
    if rows.len()!=fact_ids.len(){return Err("冻结订单事实集合不完整".into())}
    let (canonical_orders,canonical_confirmations)=crate::fund_orders::list_connection(cn).map_err(err)?;
    let scoped:Vec<_>=canonical_orders.into_iter().filter(|o|order_ids.contains(&o.id) && o.owner==s.owner && o.account==s.account && o.currency==s.currency).collect();
    // Another profile version on this account is unproven scope, never silently zero.
    let scoped_ids:std::collections::BTreeSet<_>=scoped.iter().filter(|o|o.profile_id.as_deref()==Some(&s.profile_id)).map(|o|o.id.clone()).collect();
    let confirmations:Vec<_>=canonical_confirmations.into_iter().filter(|c|confirm_ids.contains(&c.id) && scoped_ids.contains(&c.order_id)).collect();
    let terminations:Vec<_>=crate::fund_orders::terminations_connection(cn,b.terminations).map_err(err)?.into_iter().filter(|t|term_ids.contains(&t.id) && scoped_ids.contains(&t.order_id)).collect();
    let mut e=core::EvidenceSet{complete:true,knowledge_end:b.facts as u64,orders:vec![],confirmations:vec![],terminations:vec![]};
    for (seq,f) in &rows {
        let recorded=match f {Fact::Candidate{recorded_ms,..}|Fact::Confirmed{recorded_ms,..}|Fact::Terminated{recorded_ms,..}|Fact::Cancelled{recorded_ms,..}=>*recorded_ms,Fact::File{file}=>file.received_ms,Fact::TerminationFile{file}=>file.received_ms};
        if recorded>known {return Err("冻结发布前缀包含当时未知事实".into())}
        match f {
            Fact::Candidate{preview,recorded_ms} if scoped_ids.contains(&preview.order.id)=>e.orders.push(core::KnownOrder{fact_seq:*seq as u64,recorded_ms:*recorded_ms,order:preview.order.clone()}),
            Fact::Confirmed{preview,recorded_ms,..} if confirmations.contains(&preview.confirmation)=>e.confirmations.push(core::KnownConfirmation{fact_seq:*seq as u64,recorded_ms:*recorded_ms,confirmation:preview.confirmation.clone()}),
            Fact::Terminated{termination,..} if terminations.contains(termination)=>e.terminations.push(core::KnownTermination{fact_seq:*seq as u64,termination:termination.clone()}),
            _=>(),
        }
    }
    e.complete=scoped.len()==e.orders.len() && confirmations.len()==e.confirmations.len() && terminations.len()==e.terminations.len();
    Ok((e,hash(&(b,rows,scoped,confirmations,terminations))?))
}
fn preview_id(p:&Preview)->Result<String,String>{Ok(hash(&(&p.owner,&p.draft,p.reviewed_ms,&p.boundary,&p.facts_fingerprint,&p.profile_fingerprint,&p.comparison))?[..32].into())}
fn prepare(cn:&Connection,owner:&str,d:Draft,known:i64,current:bool,b:Boundary)->Result<Preview,String>{
    let (s,profile_fingerprint)=source(cn,owner,&d,known,current)?;
    let (facts,facts_fingerprint)=evidence(cn,&s,known,&b)?;
    let comparison=core::compare(&s,&facts,known)?.try_into()?;
    let mut p=Preview{id:String::new(),owner:owner.into(),draft:d,reviewed_ms:known,boundary:b,facts_fingerprint,profile_fingerprint,comparison};
    p.id=preview_id(&p)?;Ok(p)
}
fn audit_record(cn:&Connection,owner:&str,r:&Receipt)->Result<(),String>{
    let p=&r.frozen;
    if r.source!=SOURCE || r.id!=p.id || p.owner!=owner || r.recorded_ms<p.reviewed_ms || r.recorded_ms-p.reviewed_ms>300_000 || r.recorded_ms>nanfeng_core::fund_orders::MAX_TIME_MS
        || prepare(cn,owner,p.draft.clone(),p.reviewed_ms,false,p.boundary.clone())?!=*p {return Err("待确认申购来源不可变快照审计失败".into())} Ok(())
}
fn records(cn:&Connection,owner:&str)->Result<Vec<Receipt>,String>{
    if !installed(cn,"fund_pending_source_reviews")?{return Ok(vec![])}
    let rows:Vec<(String,String,String,String,i64,Vec<u8>,String)>=cn.prepare("SELECT id,owner,profile_id,account,recorded_ms,body,sha256 FROM fund_pending_source_reviews ORDER BY rowid").map_err(err)?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
    rows.into_iter().map(|(id,o,profile,account,recorded,b,h)|{
        let r:Receipt=serde_json::from_slice(&b).map_err(err)?;
        if o!=owner || id!=r.id || profile!=r.frozen.draft.profile_id || account!=r.frozen.draft.account || recorded!=r.recorded_ms || h!=bytes_hash(&b) || serde_json::to_vec(&r).map_err(err)?!=b {return Err("待确认来源收据身份或原文损坏".into())}
        audit_record(cn,owner,&r)?;Ok(r)
    }).collect()
}
pub(crate) fn audit_connection(cn:&Connection,owner:&str)->Result<Vec<u8>,String>{
    let rows=records(cn,owner)?;
    let decisions=adjudication::audit_connection(cn,owner)?;
    // Preserve the old source-only audit bytes when no adjudications have been installed.
    if decisions.is_empty(){if rows.is_empty(){Ok(vec![])}else{serde_json::to_vec(&(SOURCE,rows)).map_err(err)}}
    else{serde_json::to_vec(&(SOURCE,rows,decisions)).map_err(err)}
}
fn agreement(r:&Receipt,rows:&[Receipt],now:i64)->Result<Agreement,String>{
    let d=&r.frozen.draft;
    // Missing cutoff cannot establish a shared business scope, even with other missing cutoffs.
    let scoped:Vec<_>=rows.iter().filter(|other|{
        let x=&other.frozen.draft;
        other.recorded_ms<=now && x.account==d.account && x.currency==d.currency && x.basis==d.basis
            && if d.cutoff_ms.is_some(){x.cutoff_ms==d.cutoff_ms}else{other.id==r.id}
    }).collect();
    let count=|n:usize|u32::try_from(n).map_err(|_|"来源数量超出读模型范围".to_string());
    let mut groups:std::collections::BTreeMap<String,AmountSource>=Default::default();
    let mut missing=0u32;
    for other in &scoped {
        let x=&other.frozen.draft;
        if let Some(amount)=x.amount {
            let entry=groups.entry(amount.to_string()).or_insert_with(||AmountSource{amount,source_count:0,profile_id:x.profile_id.clone(),receipt_id:other.id.clone(),original_id:x.original_id.clone(),original_sha256:x.original_sha256.clone()});
            entry.source_count=entry.source_count.checked_add(1).ok_or("金额来源数溢出")?;
            // Deterministic evidence representative; smallest ID is not an authority decision.
            if other.id<entry.receipt_id {entry.profile_id=x.profile_id.clone();entry.receipt_id=other.id.clone();entry.original_id=x.original_id.clone();entry.original_sha256=x.original_sha256.clone();}
        }else{missing=missing.checked_add(1).ok_or("缺值来源数溢出")?;}
    }
    let amount_count=count(groups.len())?;
    let status=if d.cutoff_ms.is_none(){"unknown"}else if amount_count>1{"conflict"}else if missing>0 || amount_count==0{"unknown"}else{"consistent"};
    Ok(Agreement{status:status.into(),account:d.account.clone(),currency:d.currency.clone(),basis:d.basis.clone(),cutoff_ms:d.cutoff_ms,known_ms:now,source_count:count(scoped.len())?,missing_amount_count:missing,amount_count,omitted_amount_count:amount_count.saturating_sub(30),amounts:groups.into_values().take(30).collect(),input_fingerprint:hash(&("pending-source-agreement-v1",&d.account,&d.currency,&d.basis,d.cutoff_ms,&scoped))?})
}
fn item(cn:&Connection,r:Receipt,rows:&[Receipt],now:i64)->Result<Item,String>{
    // Historical profile remains the source identity; fresh configuration requires a fresh source review.
    let p=prepare(cn,&r.frozen.owner,r.frozen.draft.clone(),now,false,boundary(cn)?)?;
    let current_agreement=agreement(&r,rows,now)?;
    Ok(Item{receipt:r,current:p.comparison,current_agreement})
}
impl<K:KeyRepository> Ledger<K> {
    pub fn fund_pending_source_original(&mut self,profile:&str,account:&str,id:&str,now:i64)->Result<crate::fund_account_originals::Original,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_query(cn,&self.owner,profile,account,now)?;
            let r=records(cn,&self.owner)?.into_iter().find(|r|r.id==id).ok_or("没有已审计的精确申购来源收据")?;
            if r.frozen.draft.profile_id!=profile || r.frozen.draft.account!=account || r.recorded_ms>now{return Err("来源原件收据不属于精确配置、账户或知识截止".into())}
            // records() rechecks raw SHA, immutable scope and frozen facts. Only this receipt's original is exposed.
            crate::fund_account_originals::load(cn,&self.owner,&r.frozen.draft.original_id)
        })())).map_err(err)?
    }
    /// Discover audited source-bearing profile versions on this exact owned account.
    /// This read model never changes the active profile or frozen source receipts.
    pub fn fund_pending_source_profiles(&mut self,account:&str,before:Option<&str>,now:i64)->Result<ProfilePage,String>{
        self.vault.database().read(|cn|Ok((||{
            crate::fund_accounts::read(cn,&self.owner,account)?;
            if !(0..=nanfeng_core::fund_orders::MAX_TIME_MS).contains(&now){return Err("历史配置知识截止无效".into())}
            let mut rows:Vec<HistoricalProfile>=vec![];
            for r in records(cn,&self.owner)?.into_iter().rev().filter(|r|r.frozen.draft.account==account && r.recorded_ms<=now){
                let id=&r.frozen.draft.profile_id;
                if let Some(row)=rows.iter_mut().find(|row|&row.profile_id==id){
                    row.review_count=row.review_count.checked_add(1).ok_or("历史配置来源数溢出")?;
                    row.last_reviewed_ms=row.last_reviewed_ms.max(r.recorded_ms);
                }else{
                    let p=crate::identity_funds::profile(cn,&self.owner,id)?;
                    if p.account_reference!=account || p.recorded_ms>now{return Err("历史配置不属于精确账户或知识范围".into())}
                    rows.push(HistoricalProfile{profile_id:id.clone(),account:account.into(),configured_ms:p.recorded_ms,last_reviewed_ms:r.recorded_ms,review_count:1});
                }
            }
            // Immutable configuration ordering: later source reviews never move a version across a cursor.
            rows.sort_by(|a,b|b.configured_ms.cmp(&a.configured_ms).then_with(||b.profile_id.cmp(&a.profile_id)));
            let start=match before{None=>0,Some(id)=>rows.iter().position(|r|r.profile_id==id).ok_or("历史配置游标不属于精确账户")?+1};
            let more=rows.len()>start+30;
            let rows:Vec<_>=rows.into_iter().skip(start).take(30).collect();
            let next_before=if more{rows.last().map(|r|r.profile_id.clone())}else{None};
            Ok(ProfilePage{rows,next_before})
        })())).map_err(err)?
    }
    pub fn prepare_fund_pending_source(&mut self,d:Draft,now:i64)->Result<Preview,String>{
        self.financial_writable()?;
        self.vault.database().read(|cn|Ok((||prepare(cn,&self.owner,d,now,true,boundary(cn)?))())).map_err(err)?
    }
    pub fn confirm_fund_pending_source(&mut self,p:&Preview,confirmed:bool,now:i64)->Result<Receipt,String>{
        self.financial_writable()?;
        if !confirmed || p.owner!=self.owner || now<p.reviewed_ms || now-p.reviewed_ms>300_000 || now>nanfeng_core::fund_orders::MAX_TIME_MS {return Err("须重新预览并明确确认待确认申购来源".into())}
        let owner=self.owner.clone();
        self.vault.database().write_domain(|tx|{
            let result=(||{
                let existing=records(tx,&owner)?;
                if let Some(r)=existing.into_iter().find(|r|r.id==p.id){if r.frozen==*p{return Ok(r)}return Err("同ID来源审阅内容冲突".into())}
                if prepare(tx,&owner,p.draft.clone(),p.reviewed_ms,true,boundary(tx)?)?!=*p{return Err("来源、配置或订单事实已变，请重新预览".into())}
                let r=Receipt{id:p.id.clone(),source:SOURCE.into(),frozen:p.clone(),recorded_ms:now};audit_record(tx,&owner,&r)?;
                if !installed(tx,"fund_pending_source_reviews")?{tx.execute_batch(SCHEMA).map_err(err)?}
                let b=serde_json::to_vec(&r).map_err(err)?;
                tx.execute("INSERT INTO fund_pending_source_reviews VALUES(?1,?2,?3,?4,?5,?6,?7)",params![r.id,owner,p.draft.profile_id,p.draft.account,now,b,bytes_hash(&b)]).map_err(err)?;Ok(r)
            })(); result.map_err(WriteError::Invalid)
        }).map_err(err)
    }
    pub fn fund_pending_source_by_id(&mut self,profile:&str,account:&str,id:&str,now:i64)->Result<Lookup,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_query(cn,&self.owner,profile,account,now)?;
            let rows=records(cn,&self.owner)?;
            let found=rows.iter().find(|r|r.id==id).cloned();
            let Some(r)=found else{return Ok(Lookup{complete:true,item:None})};
            if r.frozen.draft.profile_id!=profile || r.frozen.draft.account!=account || r.recorded_ms>now{return Err("精确来源收据不属于该账户或知识截止".into())}
            Ok(Lookup{complete:true,item:Some(item(cn,r,&rows,now)?)})
        })())).map_err(err)?
    }
    pub fn fund_pending_source_page(&mut self,profile:&str,account:&str,before:Option<&str>,now:i64)->Result<Page,String>{
        self.vault.database().read(|cn|Ok((||{
            validate_query(cn,&self.owner,profile,account,now)?;
            let all=records(cn,&self.owner)?;
            let rows:Vec<_>=all.iter().rev().filter(|r|r.frozen.draft.profile_id==profile && r.frozen.draft.account==account && r.recorded_ms<=now).cloned().collect();
            let start=match before{None=>0,Some(id)=>rows.iter().position(|r|r.id==id).ok_or("历史游标不属于当前精确账户")?+1};
            let more=rows.len()>start+30;
            let items=rows.into_iter().skip(start).take(30).map(|r|item(cn,r,&all,now)).collect::<Result<Vec<_>,_>>()?;
            let next_before=if more{items.last().map(|x|x.receipt.id.clone())}else{None};Ok(Page{rows:items,next_before})
        })())).map_err(err)?
    }
}
fn validate_query(cn:&Connection,owner:&str,profile:&str,account:&str,now:i64)->Result<(),String>{
    let p=crate::identity_funds::profile(cn,owner,profile)?;
    crate::fund_accounts::read(cn,owner,account)?;
    if p.account_reference!=account || !(0..=nanfeng_core::fund_orders::MAX_TIME_MS).contains(&now){return Err("账户映射或知识截止无效".into())}Ok(())
}
