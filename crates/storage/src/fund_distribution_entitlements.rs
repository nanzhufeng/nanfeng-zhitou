//! Reviewed independent originals; no order, cash or confirmation is created here.
use crate::{credentials::KeyRepository,ledger_workflow::Ledger,identity_funds as funds};
use nanfeng_core::{fund_distribution_entitlements as core,research::bytes_hash};
use rusqlite::{Connection,params};
use serde::{Serialize,Deserialize};
pub const SOURCE:&str="fund-independent-distribution-reviewed-v1";
const TABLE:&str="fund_distribution_entitlement_reviews";
const SCHEMA:&str="CREATE TABLE fund_distribution_entitlement_reviews(id TEXT PRIMARY KEY,owner TEXT NOT NULL,recorded_ms INTEGER NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER distribution_reviews_no_update BEFORE UPDATE ON fund_distribution_entitlement_reviews BEGIN SELECT RAISE(ABORT,'immutable distribution entitlement'); END;
CREATE TRIGGER distribution_reviews_no_delete BEFORE DELETE ON fund_distribution_entitlement_reviews BEGIN SELECT RAISE(ABORT,'immutable distribution entitlement'); END;
CREATE TRIGGER distribution_reviews_no_replace BEFORE INSERT ON fund_distribution_entitlement_reviews WHEN EXISTS(SELECT 1 FROM fund_distribution_entitlement_reviews WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable distribution entitlement'); END;";
fn err(e:impl std::fmt::Display)->String{e.to_string()}
fn hash(v:&impl Serialize)->Result<String,String>{Ok(bytes_hash(&serde_json::to_vec(v).map_err(err)?))}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wire {pub version:u32,pub account_reference:String,pub catalog:String,pub fund:String,pub rights:core::Rights,
    #[serde(default,skip_serializing_if="Option::is_none")] pub cost_events:Option<Vec<core::CostEvent>>,
    #[serde(default,skip_serializing_if="Option::is_none")] pub supersedes_original_id:Option<String>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {pub statement_id:String,pub original_id:String,pub original_sha256:String,pub reason:String}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {
    pub id:String,pub draft:Draft,pub identity:core::Identity,pub rights:core::Rights,
    #[serde(default,skip_serializing_if="Option::is_none")] pub cost_events:Option<Vec<core::CostEvent>>,
    #[serde(default,skip_serializing_if="Option::is_none")] pub supersedes_original_id:Option<String>,
    pub original:crate::fund_account_originals::Original,
    #[serde(with="nanfeng_core::integer_text")] pub prepared_ms:i64,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub source:String,pub preview:Preview,
    #[serde(with="nanfeng_core::integer_text")] pub recorded_ms:i64,
}
fn installed(cn:&Connection)->Result<bool,String>{cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name=?1)",[TABLE],|r|r.get(0)).map_err(err)}
pub(crate) fn boundary(cn:&Connection)->Result<i64,String>{if !installed(cn)?{return Ok(0)}cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM fund_distribution_entitlement_reviews",[],|r|r.get(0)).map_err(err)}
fn prepare(cn:&Connection,owner:&str,d:Draft,now:i64,current:bool)->Result<Preview,String>{
    funds::bound(cn,owner)?;
    if d.reason.trim().is_empty() || d.reason.len()>2000 || !(0..=nanfeng_core::fund_orders::MAX_TIME_MS).contains(&now){return Err("分红权益审阅理由或时间无效".into())}
    let file=funds::file(cn,owner,&d.statement_id)?;
    let receipt=funds::receipt(cn,owner,&file)?.ok_or("须明确已确认基金身份声明")?;
    let s=receipt.report.snapshot;
    let p=funds::profile(cn,owner,&s.profile_id)?;
    let original=crate::fund_account_originals::load(cn,owner,&d.original_id)?;
    if current{crate::fund_account_originals::current_scope(cn,owner,&s.profile_id)?;}
    let wire:Wire=serde_json::from_slice(&original.document).map_err(|_|"独立分红权益原件须为明确v1/v2字段；禁止推算或借用确认文件")?;
    if !matches!((wire.version,wire.supersedes_original_id.as_ref(),wire.cost_events.as_ref()),(1,None,None)|(2,Some(_),None)|(3,Some(_),Some(_)))
        || wire.supersedes_original_id.as_ref().is_some_and(|id|!nanfeng_core::identity::valid_id(id) || *id==original.id)
        || s.status!=nanfeng_core::fund_reconciliation::FundSnapshotStatus::Confirmed
        || file.received_ms>now || receipt.confirmed_ms>now || s.recorded_ms>now || s.disclosure_date_ms>now || p.recorded_ms>now
        || original.scope.profile_id!=s.profile_id || original.scope.account_reference!=s.account
        || original.document_sha256!=d.original_sha256 || original.published_ms>now || original.collected_ms>now
        || wire.account_reference!=s.account || wire.catalog!=s.catalog || wire.fund!=s.fund || wire.rights.currency!=s.currency {
        return Err("独立权益原件、精确账户基金币种或知识时点不一致".into())
    }
    wire.rights.validate(original.published_ms)?;
    if let Some(events)=&wire.cost_events{core::validate_cost_events(&[],events,&wire.rights,original.published_ms)?;}
    let identity=core::Identity{owner:owner.into(),account:s.account,catalog:s.catalog,fund:s.fund};
    // Keep the exact v1 fingerprint tuple; v2 binds its explicit parent separately.
    let id=if wire.version==1{hash(&(SOURCE,&d,&identity,&wire.rights,&original,now))?}else if wire.version==2{hash(&(SOURCE,&d,&identity,&wire.rights,&original,now,&wire.supersedes_original_id))?}else{hash(&(SOURCE,&d,&identity,&wire.rights,&original,now,&wire.supersedes_original_id,&wire.cost_events))?}[..32].to_string();
    Ok(Preview{id,draft:d,identity,rights:wire.rights,cost_events:wire.cost_events,supersedes_original_id:wire.supersedes_original_id,original,prepared_ms:now})
}
pub(crate) fn publications(cn:&Connection,owner:&str,end:i64)->Result<Vec<core::Publication>,String>{
    if end<0 || end>boundary(cn)?{return Err("独立权益冻结发布前缀无效".into())}
    if !installed(cn)?{return Ok(vec![])}
    let rows=cn.prepare("SELECT rowid,id,owner,recorded_ms,body,sha256 FROM fund_distribution_entitlement_reviews ORDER BY rowid").map_err(err)?
        .query_map([],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,Vec<u8>>(4)?,r.get::<_,String>(5)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;
    let mut out=vec![];let mut previous=0;
    for(seq,id,actual,recorded,body,sha)in rows {
        let r:Receipt=serde_json::from_slice(&body).map_err(err)?;
        if actual!=owner || id!=r.preview.id || recorded!=r.recorded_ms || r.source!=SOURCE || bytes_hash(&body)!=sha
            || recorded<r.preview.prepared_ms || recorded-r.preview.prepared_ms>300_000 || recorded<previous
            || prepare(cn,owner,r.preview.draft.clone(),r.preview.prepared_ms,false)?!=r.preview{return Err("独立权益发布原件或记录审计失败".into())}
        previous=recorded;
        out.push(core::Publication{identity:r.preview.identity,rights:r.preview.rights,cost_events:r.preview.cost_events,supersedes_original_id:r.preview.supersedes_original_id,published_ms:r.preview.original.published_ms,known_ms:recorded,seq,receipt_id:id,original_id:r.preview.original.id,original_sha256:r.preview.original.document_sha256,statement_id:r.preview.draft.statement_id});
    }
    let mut groups=std::collections::BTreeMap::new();
    for p in &out{groups.entry((&p.identity.account,&p.identity.catalog,&p.identity.fund,&p.rights.distribution_ref)).or_insert_with(Vec::new).push(p);}
    for chain in groups.values(){core::resolve(chain)?;}
    out.retain(|p|p.seq<=end);Ok(out)
}
fn validate_existing_consumption(cn:&Connection,owner:&str,p:&Preview,now:i64)->Result<(),String>{
    use crate::identity_fund_orders::Fact;
    let facts=crate::identity_fund_orders::audited_sequence(cn,owner,crate::fund_portfolio::Prefix::capture(cn)?.publications)?.into_iter().map(|(_,f)|f).collect::<Vec<_>>();
    for fact in &facts{
        let Fact::Confirmed{preview,recorded_ms,..}=fact else{continue};
        if *recorded_ms>now{continue}
        let Some(candidate)=facts.iter().find_map(|f|match f{Fact::Candidate{preview:c,..}if c.order.id==preview.confirmation.order_id=>Some(c),_=>None})else{return Err("distribution_confirmation_candidate_missing".into())};
        let o=&candidate.order;
        if o.kind!=nanfeng_core::fund_orders::FundOrderKind::ReinvestDividend || o.account!=p.identity.account || o.catalog!=p.identity.catalog || o.fund!=p.identity.fund || candidate.draft.distribution_ref.as_ref()!=Some(&p.rights.distribution_ref){continue}
        let rights=preview.file.wire.as_ref().and_then(|w|w.distribution_rights.as_ref()).ok_or("distribution_confirmation_rights_missing")?;
        if rights.amount!=p.rights.amount || rights.effective_ms!=p.rights.effective_ms || rights.currency!=p.rights.currency || rights.fee!=p.rights.fee || rights.tax!=p.rights.tax
            || p.cost_events.as_ref().is_some_and(|events|events.iter().any(|e|e.effective_ms>preview.confirmation.confirmation_date_ms))
            || rights.fee_effective_ms!=p.rights.fee_effective_ms || rights.tax_effective_ms!=p.rights.tax_effective_ms
            || p.rights.fee_effective_ms.is_some_and(|t|t>preview.confirmation.confirmation_date_ms)
            || p.rights.tax_effective_ms.is_some_and(|t|t>preview.confirmation.confirmation_date_ms)
            || preview.confirmation.confirmed_value!=Some(p.rights.net_at(preview.confirmation.confirmation_date_ms)?){return Err("distribution_cost_after_consumption_conflict".into())}
    }Ok(())
}
pub(crate) fn audit_connection(cn:&Connection,owner:&str)->Result<Vec<u8>,String>{
    let rows=publications(cn,owner,boundary(cn)?)?;
    if rows.is_empty(){Ok(vec![])}else{serde_json::to_vec(&(SOURCE,rows)).map_err(err)}
}
impl<K:KeyRepository> Ledger<K> {
    pub fn prepare_fund_distribution_entitlement(&mut self,d:Draft,now:i64)->Result<Preview,String>{
        self.financial_writable()?;
        self.vault.database().read(|cn|Ok(prepare(cn,&self.owner,d,now,true))).map_err(err)?
    }
    pub fn confirm_fund_distribution_entitlement(&mut self,p:&Preview,accepted:bool,now:i64)->Result<Receipt,String>{
        self.financial_writable()?;
        #[derive(Debug,thiserror::Error)] enum Error{#[error(transparent)]Sql(#[from]rusqlite::Error),#[error(transparent)]Vault(#[from]crate::vault::VaultError),#[error("{0}")]Invalid(String)}
        self.vault.database().write_domain(|tx|{
            (||{
                if !accepted || now<p.prepared_ms || now-p.prepared_ms>300_000 || now>nanfeng_core::fund_orders::MAX_TIME_MS
                    || prepare(tx,&self.owner,p.draft.clone(),p.prepared_ms,true)?!=*p{return Err("权益审阅已失效或未获确认".into())}
                funds::audit_connection(tx,&self.owner)?;
                let previous=publications(tx,&self.owner,boundary(tx)?)?;
                if previous.iter().any(|r|r.known_ms>now){return Err("权益发布知识时间倒退".into())}
                let proposed=core::Publication{identity:p.identity.clone(),rights:p.rights.clone(),cost_events:p.cost_events.clone(),supersedes_original_id:p.supersedes_original_id.clone(),published_ms:p.original.published_ms,known_ms:now,seq:boundary(tx)?+1,receipt_id:p.id.clone(),original_id:p.original.id.clone(),original_sha256:p.original.document_sha256.clone(),statement_id:p.draft.statement_id.clone()};
                if !previous.iter().any(|r|r.receipt_id==p.id){
                    let mut chain=previous.iter().filter(|r|r.identity==p.identity && r.rights.distribution_ref==p.rights.distribution_ref).collect::<Vec<_>>();chain.push(&proposed);core::resolve(&chain)?;
                    validate_existing_consumption(tx,&self.owner,p,now)?;
                }
                if !installed(tx)?{tx.execute_batch(SCHEMA).map_err(err)?}
                let existing:Option<Vec<u8>>=tx.query_row("SELECT body FROM fund_distribution_entitlement_reviews WHERE id=?1",[&p.id],|r|r.get(0)).optional().map_err(err)?;
                if let Some(body)=existing{return serde_json::from_slice(&body).map_err(err)}
                let r=Receipt{source:SOURCE.into(),preview:p.clone(),recorded_ms:now};let body=serde_json::to_vec(&r).map_err(err)?;
                tx.execute("INSERT INTO fund_distribution_entitlement_reviews VALUES(?1,?2,?3,?4,?5)",params![p.id,self.owner,now,body,bytes_hash(&body)]).map_err(err)?;
                Ok(r)
            })().map_err(Error::Invalid)
        }).map_err(err)
    }
    pub fn fund_distribution_entitlement_history(&mut self)->Result<Vec<core::Publication>,String>{
        self.vault.database().read(|cn|Ok((||publications(cn,&self.owner,boundary(cn)?))())).map_err(err)?
    }
}
use rusqlite::OptionalExtension;
pub(crate) fn apply(db:&crate::vault::EncryptedDatabase,owner:&str,prefix:&crate::fund_portfolio::Prefix,at:i64,known:i64,portfolio:&mut crate::fund_portfolio::Evaluation)->Result<(),String>{
    apply_with_income(db,owner,prefix,at,known,portfolio).map(|_|())
}
/// Return only net amounts accepted by the same independent-rights reconciliation.
/// The auxiliary totals never change the historical valuation report or its errors.
pub(crate) fn apply_with_income(db:&crate::vault::EncryptedDatabase,owner:&str,prefix:&crate::fund_portfolio::Prefix,at:i64,known:i64,portfolio:&mut crate::fund_portfolio::Evaluation)->Result<std::collections::BTreeMap<String,nanfeng_core::decimal::DecimalValue>,String>{
    let end=prefix.distribution_entitlements.ok_or("新估值缺独立权益发布前缀")?;
    let (sources,facts)=db.read(|cn|Ok((|| -> Result<_,String>{
        let sources=publications(cn,owner,end)?;
        for p in &sources {
            let seq:i64=cn.query_row("SELECT rowid FROM fund_statement_snapshots WHERE id=?1",[&p.statement_id],|r|r.get(0)).map_err(err)?;
            if seq>prefix.statements{return Err("权益身份锚不在完整基金冻结前缀".into())}
        }
        let facts=crate::identity_fund_orders::audited_sequence(cn,owner,prefix.publications)?.into_iter().map(|(_,f)|f).collect::<Vec<_>>();
        Ok((sources,facts))
    })())).map_err(err)??;
    let mut incomes=std::collections::BTreeMap::new();
    for row in &mut portfolio.rows {
        let identity=core::Identity{owner:owner.into(),account:row.group.account.clone(),catalog:row.group.catalog.clone(),fund:row.group.fund.clone()};
        let result=(||{
            let currency=row.currency.as_ref().ok_or("distribution_currency_missing")?;
            let mut consumed=vec![];let mut reinvested=std::collections::BTreeSet::new();
            for fact in &facts {
                let crate::identity_fund_orders::Fact::Confirmed{preview,recorded_ms,..}=fact else{continue};
                if *recorded_ms>known || preview.confirmation.confirmation_date_ms>at{continue}
                let candidate=facts.iter().find_map(|f|match f{crate::identity_fund_orders::Fact::Candidate{preview:p,recorded_ms:r}if p.order.id==preview.confirmation.order_id && *r<=known && p.prepared_ms<=known=>Some(p),_=>None}).ok_or("distribution_confirmation_candidate_missing")?;
                let order=&candidate.order;
                if !matches!(order.kind,nanfeng_core::fund_orders::FundOrderKind::ReinvestDividend|nanfeng_core::fund_orders::FundOrderKind::CashDividend) || (order.kind==nanfeng_core::fund_orders::FundOrderKind::CashDividend&&candidate.draft.distribution_ref.is_none()) || order.account!=identity.account || order.catalog!=identity.catalog || order.fund!=identity.fund{continue}
                let (order_seq,confirmation_seq)=db.read(|cn|Ok((cn.query_row("SELECT rowid FROM fund_orders WHERE id=?1",[&order.id],|r|r.get::<_,i64>(0))?,cn.query_row("SELECT rowid FROM fund_order_confirmations WHERE id=?1",[&preview.confirmation.id],|r|r.get::<_,i64>(0))?))).map_err(err)?;
                if order_seq>prefix.orders || confirmation_seq>prefix.confirmations{return Err("distribution_confirmation_prefix_invalid".into())}
                let reference=candidate.draft.distribution_ref.as_ref().ok_or("distribution_confirmation_reference_missing")?;
                let chain=sources.iter().filter(|p|p.identity==identity && p.rights.distribution_ref==*reference && p.known_ms<=known && p.published_ms<=known).collect::<Vec<_>>();
                if chain.is_empty(){return Err("distribution_independent_source_missing".into())}
                let proof=core::resolve(&chain)?;
                let wire=preview.file.wire.as_ref().ok_or("distribution_confirmation_original_missing")?;
                let rights=wire.distribution_rights.as_ref().ok_or("distribution_confirmation_rights_missing")?;
                if order.owner!=owner || order.currency!=*currency || preview.file.owner!=owner || preview.file.received_ms>known || wire.disclosure_ms>known
                    || wire.distribution_ref.as_ref()!=Some(reference) || rights.distribution_ref!=*reference || rights.currency!=proof.rights.currency
                    || rights.amount!=proof.rights.amount || rights.effective_ms!=proof.rights.effective_ms || rights.fee!=proof.rights.fee || rights.tax!=proof.rights.tax
                    || rights.fee_effective_ms!=proof.rights.fee_effective_ms || rights.tax_effective_ms!=proof.rights.tax_effective_ms
                    || order.reverses.is_some() {return Err("distribution_confirmation_original_conflict".into())}
                if order.kind==nanfeng_core::fund_orders::FundOrderKind::ReinvestDividend{reinvested.insert(order.id.clone());}
                consumed.push(core::Consumption{identity:identity.clone(),distribution_ref:reference.clone(),currency:order.currency.clone(),net:preview.confirmation.confirmed_value.ok_or("distribution_confirmation_net_missing")?,confirmation_ms:preview.confirmation.confirmation_date_ms,known_ms:*recorded_ms,order_id:order.id.clone()});
            }
            let evaluation=core::evaluate(&identity,currency,&sources,&consumed,at,known,end)?;
            let accepted=consumed.iter().filter(|c|evaluation.consumed.contains(&c.order_id)&&reinvested.contains(&c.order_id)).map(|c|c.net).collect::<Vec<_>>();
            // Never treat a confirmation omitted by the rights evaluator as income.
            let income=if consumed.iter().all(|c|evaluation.consumed.contains(&c.order_id)){nanfeng_core::decimal::DecimalValue::checked_sum_exact(&accepted).ok()}else{None};
            Ok::<_,String>((evaluation,income))
        })();
        match result {
            Ok((evaluation,income))=>{
                if let Some(income)=income{incomes.insert(row.group.id.clone(),income);}
                if let Some(value)=row.value {
                    match value.checked_add_exact(evaluation.amount){Ok(v)=>row.value=Some(v),Err(_)=>{row.value=None;row.issues.push(crate::fund_portfolio::Issue{code:"distribution_endpoint_overflow".into(),order:None,known_amount:Some(evaluation.amount)});}}
                }
                row.pending_distribution=Some(evaluation);
            },
            Err(code)=>{row.value=None;row.issues.push(crate::fund_portfolio::Issue{code,order:None,known_amount:None});}
        }
    } Ok(incomes)
}
