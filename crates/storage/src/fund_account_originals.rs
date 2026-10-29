//! Immutable account documents, independent from securities and fund positions.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger, identity_funds as funds};
use nanfeng_core::{fund_platforms::{FundPlatform, FundPlatformCapability}, research::{ArchiveExtraction, OriginalReport, SourceReference, bytes_hash, valid_original_content}, identity::valid_id};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
#[derive(Debug,thiserror::Error)]
enum Error {
    #[error(transparent)] Sql(#[from] rusqlite::Error),
    #[error(transparent)] Vault(#[from] crate::vault::VaultError),
    #[error("{0}")] Invalid(String),
}
const SCHEMA: &str = "CREATE TABLE identity_fund_originals(seq INTEGER PRIMARY KEY AUTOINCREMENT,id TEXT UNIQUE NOT NULL,owner TEXT NOT NULL,platform TEXT NOT NULL,account_reference TEXT NOT NULL,profile_id TEXT NOT NULL REFERENCES identity_fund_profiles(profile_id),collected_ms INTEGER NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL CHECK(length(sha256)=64));
CREATE TRIGGER identity_fund_originals_no_update BEFORE UPDATE ON identity_fund_originals BEGIN SELECT RAISE(ABORT,'immutable account original'); END;
CREATE TRIGGER identity_fund_originals_no_delete BEFORE DELETE ON identity_fund_originals BEGIN SELECT RAISE(ABORT,'immutable account original'); END;
CREATE TRIGGER identity_fund_originals_no_replace BEFORE INSERT ON identity_fund_originals WHEN EXISTS(SELECT 1 FROM identity_fund_originals WHERE id=NEW.id OR seq=NEW.seq) BEGIN SELECT RAISE(ABORT,'immutable account original'); END;";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope { pub owner: String, pub platform: FundPlatform, pub account_reference: String, pub profile_id: String }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Original {
    pub id: String, pub scope: Scope, pub canonical_source: SourceReference,
    pub published_ms: i64, pub collected_ms: i64, pub document: Vec<u8>, pub document_sha256: String,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub archive_extraction: Option<ArchiveExtraction>,
}
#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum Document { Research(OriginalReport), Account(Original) }
impl Document {
    pub fn sha256(&self) -> &str { match self { Self::Research(o)=>&o.document_sha256,Self::Account(o)=>&o.document_sha256 } }
    pub fn published(&self) -> i64 { match self { Self::Research(o)=>o.published_ms,Self::Account(o)=>o.published_ms } }
    pub fn collected(&self) -> i64 { match self { Self::Research(o)=>o.collected_ms,Self::Account(o)=>o.collected_ms } }
    pub fn source(&self) -> &SourceReference { match self { Self::Research(o)=>&o.canonical_source,Self::Account(o)=>&o.canonical_source } }
}
pub(crate) fn installed(cn: &Connection) -> Result<bool,String> {
    cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='identity_fund_originals')",[],|r|r.get(0)).map_err(err)
}
pub(crate) fn current_scope(cn:&Connection,owner:&str,profile_id:&str)->Result<Scope,String>{
    let p=funds::profile(cn,owner,profile_id)?;
    if !p.authorizes(FundPlatformCapability::ManualConfirmation) || funds::latest_account(cn,owner,p.platform,&p.account_reference)?.as_ref()!=Some(&p){return Err("请先选择当前已授权的独立基金账户".into())}
    Ok(Scope {owner:owner.into(),platform:p.platform,account_reference:p.account_reference,profile_id:p.id})
}
fn valid(o:&Original)->bool{
    valid_id(&o.id) && valid_id(&o.scope.owner) && valid_id(&o.scope.profile_id) && valid_id(&o.scope.account_reference)
        && matches!(o.canonical_source,SourceReference::Archive(_))
        && valid_original_content(&o.canonical_source,o.published_ms,o.collected_ms,&o.document,&o.document_sha256,o.archive_extraction.as_ref())
}
pub(crate) fn load(cn:&Connection,owner:&str,id:&str)->Result<Original,String>{
    let research:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='research_facts')",[],|r|r.get(0)).map_err(err)?;
    if research && cn.query_row("SELECT EXISTS(SELECT 1 FROM research_facts WHERE id=?1)",[id],|r|r.get::<_,bool>(0)).map_err(err)?{return Err("原件ID存在跨容器歧义".into())}
    let (actual,platform,account,profile,collected,body,sha):(String,String,String,String,i64,Vec<u8>,String)=cn.query_row("SELECT owner,platform,account_reference,profile_id,collected_ms,body,sha256 FROM identity_fund_originals WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).map_err(err)?;
    let o:Original=serde_json::from_slice(&body).map_err(err)?;
    let p=funds::profile(cn,owner,&profile)?;
    if actual!=owner || o.id!=id || collected!=o.collected_ms || o.scope.owner!=owner || o.scope.profile_id!=profile || o.scope.platform!=p.platform || o.scope.account_reference!=p.account_reference || account!=o.scope.account_reference || platform!=serde_json::to_value(o.scope.platform).map_err(err)?.as_str().ok_or("平台无效")? || bytes_hash(&body)!=sha || serde_json::to_vec(&o).map_err(err)?!=body || !valid(&o){return Err("账户原件身份、内容或归属审计失败".into())}
    Ok(o)
}
pub(crate) fn audit(cn:&Connection,owner:&str)->Result<Vec<u8>,String>{
    if !installed(cn)? {return Ok(vec![])}
    let ids:Vec<String>=cn.prepare("SELECT id FROM identity_fund_originals ORDER BY seq").map_err(err)?.query_map([],|r|r.get(0)).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
    if ids.is_empty(){return Ok(vec![])}
    let originals=ids.iter().map(|id|load(cn,owner,id)).collect::<Result<Vec<_>,_>>()?;
    serde_json::to_vec(&("fund-account-originals-v1",originals)).map_err(err)
}
pub(crate) fn document(cn:&Connection,owner:&str,p:&nanfeng_core::fund_platforms::FundPlatformProfile,id:&str)->Result<Document,String>{
    if installed(cn)? && cn.query_row("SELECT EXISTS(SELECT 1 FROM identity_fund_originals WHERE id=?1)",[id],|r|r.get::<_,bool>(0)).map_err(err)? {
        let o=load(cn,owner,id)?;
        if o.scope.platform!=p.platform||o.scope.account_reference!=p.account_reference{return Err("账户原件不属于当前精确基金账户".into())}
        Ok(Document::Account(o))
    }else{Ok(Document::Research(crate::financial_files::archive_original_connection(cn,owner,id)?))}
}
impl<K:KeyRepository> Ledger<K>{
    pub fn fund_account_original_scope(&mut self,profile_id:&str)->Result<Scope,String>{
        self.vault.database().read(|cn|Ok(current_scope(cn,&self.owner,profile_id))).map_err(err)?
    }
    pub fn archive_fund_account_original(&mut self,profile_id:&str,o:&Original,authorized:bool,now:i64)->Result<Original,String>{
        self.financial_writable()?;
        self.vault.database().write_domain(|tx|{
            let result=(||{
                if !authorized || current_scope(tx,&self.owner,profile_id)?!=o.scope || !valid(o) || o.collected_ms>now {return Err("需要当前精确账户授权及完整本地原件".into())}
                let p=funds::profile(tx,&self.owner,profile_id)?;
                if now<p.recorded_ms{return Err("原件保存时间早于配置".into())}
                funds::audit_connection(tx,&self.owner)?;
                if !installed(tx)?{tx.execute_batch(SCHEMA).map_err(err)?}
                let existing:Option<String>=tx.query_row("SELECT id FROM identity_fund_originals WHERE id=?1",[&o.id],|r|r.get(0)).optional().map_err(err)?;
                if existing.is_some(){let saved=load(tx,&self.owner,&o.id)?;return if saved==*o{Ok(saved)}else{Err("同ID账户原件内容冲突，禁止覆盖".into())}}
                // IDs are shared with legacy originals so recovery never resolves an ambiguous ID.
                let research:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='research_facts')",[],|r|r.get(0)).map_err(err)?;
                if research && tx.query_row("SELECT EXISTS(SELECT 1 FROM research_facts WHERE id=?1)",[&o.id],|r|r.get::<_,bool>(0)).map_err(err)?{return Err("原件ID已被研究事实占用".into())}
                let body=serde_json::to_vec(o).map_err(err)?;
                tx.execute("INSERT INTO identity_fund_originals(id,owner,platform,account_reference,profile_id,collected_ms,body,sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![o.id,o.scope.owner,serde_json::to_value(o.scope.platform).map_err(err)?.as_str(),o.scope.account_reference,o.scope.profile_id,o.collected_ms,body,bytes_hash(&body)]).map_err(err)?;
                load(tx,&self.owner,&o.id)
            })(); result.map_err(Error::Invalid)
        }).map_err(err)
    }
    pub fn fund_original_document(&mut self,profile_id:&str,id:&str)->Result<Document,String>{
        self.vault.database().read(|cn|Ok((||{current_scope(cn,&self.owner,profile_id)?;let p=funds::profile(cn,&self.owner,profile_id)?;document(cn,&self.owner,&p,id)})())).map_err(err)?
    }
}
