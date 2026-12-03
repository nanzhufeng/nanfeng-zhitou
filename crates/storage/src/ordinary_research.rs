//! Ordinary local research is a separate store. No identity grant, asset records or credentials.
//! Canonical facts, validation, fingerprints and publication rules are shared with research.
use crate::{credentials::KeyId, identity_research::{Selection, View, Preview}, research};
use nanfeng_core::{research::*, securities::*};
use rusqlite::{Connection, TransactionBehavior};
use serde::{Serialize, Deserialize};
use std::{path::Path, time::Duration};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Security {
    pub id: String, pub symbol: String, pub name: String, pub venue: String,
    pub currency: String, pub kind: String,
}
impl Security {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let currency=match self.venue.as_str(){"US"=>"USD","HK"=>"HKD","CN"=>"CNY",_=>return Err("普通研究市场无效".into())};
        if self.currency!=currency || !matches!(self.kind.as_str(),"stock"|"etf")
            || self.symbol.is_empty() || self.symbol.len()>24
            || !self.symbol.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b".^_-".contains(&b))
            || self.name.trim().is_empty() || self.name.chars().count()>80
            || self.id!=format!("{}:{}:{}:{}",self.venue,self.symbol,self.currency,self.kind) {
            return Err("普通研究证券声明无法核实".into());
        }
        Ok(())
    }
}
pub struct Store { pub(crate) cn: Connection, pub(crate) book: IdentitySnapshot, pub(crate) readonly:bool, pub scope: ResearchScope, pub security: Security }
fn err(error:impl std::fmt::Display)->String {error.to_string()}
fn key(prefix:&str,value:&str)->String {bytes_hash(format!("{prefix}:{value}").as_bytes())[..32].into()}
const METADATA_SCHEMA:&str="CREATE TABLE security_catalogs(id TEXT PRIMARY KEY);CREATE TABLE ordinary_research_metadata(singleton INTEGER PRIMARY KEY CHECK(singleton=1),owner TEXT NOT NULL,catalog TEXT NOT NULL,entity TEXT NOT NULL,security_json BLOB NOT NULL);";
impl Store {
    pub(crate) fn schema_reference()->Result<Connection,String>{
        let cn=Connection::open_in_memory().map_err(err)?;
        for sql in [METADATA_SCHEMA,research::FACT_SCHEMA,research::questions::SCHEMA,research::questions::REVISION_SCHEMA,crate::valuation::FACT_SCHEMA,crate::research::decisions::SCHEMA,research::reviews::SCHEMA,crate::watch_jobs::FACT_SCHEMA,crate::watch_jobs::HANDLING_SCHEMA,crate::ordinary_estimates::SCHEMA,crate::ordinary_attribution::SCHEMA,crate::ordinary_cash_quality::SCHEMA,crate::ordinary_company_financials::SCHEMA,crate::ai_workflow::FACT_SCHEMA]{cn.execute_batch(sql).map_err(err)?;}Ok(cn)
    }
    pub(crate) fn check_schema(cn:&Connection,complete:bool)->Result<(),String>{
        fn objects(cn:&Connection)->Result<Vec<(String,String,String,Option<String>)>,String>{cn.prepare("SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name").map_err(err)?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)}
        let expected=objects(&Self::schema_reference()?)?;let actual=objects(cn)?;
        if actual.iter().any(|v|!expected.contains(v))||complete&&actual!=expected||["ordinary_research_metadata","security_catalogs","research_facts"].iter().any(|name|!actual.iter().any(|v|v.0=="table"&&v.1==*name)){return Err("普通资料结构不是原公开领域表，未查询外部内容".into())}Ok(())
    }
    pub(crate) fn owner_key(namespace:&str)->Result<String,String>{
        if namespace.is_empty()||namespace.len()>256||namespace.chars().any(char::is_control){return Err("普通研究本地范围无效".into())}
        Ok(key("ordinary-research-owner-v1",namespace))
    }
    pub(crate) fn file_name(namespace:&str,security:&Security)->Result<String,String>{
        security.validate()?;let owner=Self::owner_key(namespace)?;let catalog=key("ordinary-research-catalog-v1",namespace);let entity=key(&catalog,&security.id);
        Ok(format!("{owner}-{entity}.sqlite3"))
    }
    /// Enumerates only regular current-source files and never migrates or creates a database.
    pub fn securities_readonly(root:&Path,namespace:&str)->Result<Vec<Security>,String>{
        let prefix=format!("{}-",Self::owner_key(namespace)?);if !root.try_exists().map_err(err)?{return Ok(vec![])}
        let mut result=Vec::new();for e in std::fs::read_dir(root).map_err(err)?{
            let e=e.map_err(err)?;let name=e.file_name().to_string_lossy().into_owned();if !name.starts_with(&prefix)||!name.ends_with(".sqlite3"){continue}
            if result.len()>=500||!e.file_type().map_err(err)?.is_file(){return Err("普通研究来源超限或不是普通文件".into())}
            if e.metadata().map_err(err)?.len()>16*1024*1024{return Err("普通研究来源超过16MiB只读快照上限".into())}
            let cn=Connection::open_with_flags(e.path(),rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
            Self::check_schema(&cn,false)?;
            let raw:Vec<u8>=cn.query_row("SELECT security_json FROM ordinary_research_metadata WHERE singleton=1 AND length(security_json)<=16384",[],|r|r.get(0)).map_err(err)?;
            let security:Security=serde_json::from_slice(&raw).map_err(err)?;
            if name!=Self::file_name(namespace,&security)?{return Err("普通研究目录范围不一致".into())}
            Self::open_readonly(root,namespace,&security)?;result.push(security);
        }result.sort_by(|a,b|a.id.cmp(&b.id));Ok(result)
    }
    pub fn securities(root:&Path,namespace:&str)->Result<Vec<Security>,String> {
        if namespace.is_empty()||namespace.len()>256||namespace.chars().any(char::is_control){return Err("普通研究本地范围无效".into())}
        if !root.try_exists().map_err(|_|"无法核对普通研究目录")?{return Ok(vec![])}
        let prefix=format!("{}-",key("ordinary-research-owner-v1",namespace));
        let mut securities=Vec::new();
        for entry in std::fs::read_dir(root).map_err(|_|"无法读取普通研究目录")? {
            let entry=entry.map_err(|_|"普通研究目录读取中断")?;
            let name=entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with(&prefix)||!name.ends_with(".sqlite3"){continue}
            if securities.len()>=500{return Err("普通研究证券超过本次读取上限，原资料保留".into())}
            let cn=Connection::open_with_flags(entry.path(),rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
            let raw:Vec<u8>=cn.query_row("SELECT security_json FROM ordinary_research_metadata WHERE singleton=1",[],|r|r.get(0)).map_err(err)?;
            let security:Security=serde_json::from_slice(&raw).map_err(|_|"普通研究证券资料无法核实")?;
            let stored=Self::open(root,namespace,&security)?;
            if name!=format!("{}-{}.sqlite3",stored.scope.owner,stored.scope.entity){return Err("普通研究目录范围不一致".into())}
            securities.push(stored.security);
        }
        securities.sort_by(|a,b|a.id.cmp(&b.id));Ok(securities)
    }
    /// Explicit preparation for a selected public company. Existing files are never
    /// opened for writing here; normal overview remains strictly read-only.
    pub fn initialize_missing(root:&Path,namespace:&str,security:&Security)->Result<(),String>{
        security.validate()?;
        if namespace.is_empty()||namespace.len()>256||namespace.chars().any(char::is_control){return Err("普通研究本地范围无效".into())}
        let owner=key("ordinary-research-owner-v1",namespace);
        let catalog=key("ordinary-research-catalog-v1",namespace);
        let entity=key(&catalog,&security.id);
        let path=root.join(format!("{owner}-{entity}.sqlite3"));
        match std::fs::symlink_metadata(&path){
            Ok(_)=>{let stored=Self::open_readonly(root,namespace,security)?;if stored.security!=*security{return Err("普通研究证券完整声明不一致".into())}Ok(())},
            Err(error) if error.kind()==std::io::ErrorKind::NotFound=>{let _=Self::open(root,namespace,security)?;Ok(())},
            Err(_)=>Err("普通研究文件状态无法核实，原资料保留".into()),
        }
    }
    pub fn open(root:&Path, namespace:&str, security:&Security)->Result<Self,String> {
        Self::open_mode(root,namespace,security,false)
    }
    pub fn open_readonly(root:&Path,namespace:&str,security:&Security)->Result<Self,String>{
        Self::open_mode(root,namespace,security,true)
    }
    fn open_mode(root:&Path, namespace:&str, security:&Security,readonly:bool)->Result<Self,String> {
        security.validate()?;
        if namespace.is_empty()||namespace.len()>256||namespace.chars().any(char::is_control){return Err("普通研究本地范围无效".into())}
        if !readonly{std::fs::create_dir_all(root).map_err(|_|"无法创建普通研究目录")?;}
        let owner=key("ordinary-research-owner-v1",namespace);
        let catalog=key("ordinary-research-catalog-v1",namespace);
        let entity=key(&catalog,&security.id);
        let path=root.join(format!("{owner}-{entity}.sqlite3"));
        let mut cn=if readonly{Connection::open_with_flags(&path,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)}else{Connection::open(&path)}.map_err(err)?;
        cn.busy_timeout(Duration::from_secs(5)).map_err(err)?;
        cn.pragma_update(None,"foreign_keys",true).map_err(err)?;
        if readonly{Self::check_schema(&cn,false)?;}
        let tx=cn.transaction_with_behavior(if readonly{TransactionBehavior::Deferred}else{TransactionBehavior::Immediate}).map_err(err)?;
        let version:i64=tx.pragma_query_value(None,"user_version",|r|r.get(0)).map_err(err)?;
        if version==0 && !readonly {
            tx.execute_batch(METADATA_SCHEMA).map_err(err)?;
            tx.execute("INSERT INTO security_catalogs(id) VALUES(?1)",[&catalog]).map_err(err)?;
            tx.execute_batch(research::FACT_SCHEMA).map_err(err)?;
            tx.execute("INSERT INTO ordinary_research_metadata VALUES(1,?1,?2,?3,?4)",rusqlite::params![owner,catalog,entity,serde_json::to_vec(security).map_err(err)?]).map_err(err)?;
            tx.pragma_update(None,"user_version",1).map_err(err)?;
        } else if !matches!(version,1|2|3|4|5|6) {return Err("普通研究存储版本不支持，原文件保留".into())}
        let (actual_owner,actual_catalog,actual_entity,raw):(String,String,String,Vec<u8>)=tx.query_row("SELECT owner,catalog,entity,security_json FROM ordinary_research_metadata WHERE singleton=1 AND length(owner)=32 AND length(catalog)=32 AND length(entity)=32 AND length(security_json)<=16384",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(err)?;
        let stored:Security=serde_json::from_slice(&raw).map_err(|_|"普通研究证券资料无法核实")?;
        stored.validate()?;
        if (actual_owner,actual_catalog,actual_entity)!=(owner.clone(),catalog.clone(),entity.clone())||stored.id!=security.id {return Err("普通研究存储范围不一致".into())}
        let questions_exist:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='research_questions')",[],|r|r.get(0)).map_err(err)?;
        if !questions_exist&&!readonly {tx.execute_batch(research::questions::SCHEMA).map_err(err)?;}
        let foreign:i64=if questions_exist||!readonly{tx.query_row("SELECT count(*) FROM research_questions WHERE owner!=?1 OR catalog!=?2 OR entity!=?3",rusqlite::params![owner,catalog,entity],|r|r.get(0)).map_err(err)?}else{0};
        if foreign!=0{return Err("普通研究问题范围不一致，原资料保留".into())}
        tx.commit().map_err(err)?;
        let mut book=IdentityBook::new(LocalCatalog{id:catalog.clone(),label:"本人声明的普通研究证券目录".into()}).map_err(err)?;
        let evidence=key(&catalog,&format!("source:{}",stored.id));
        book.add_evidence(IdentityEvidence{catalog:catalog.clone(),id:evidence.clone(),source:"本人普通自选证券声明".into(),record_key:stored.id.clone(),source_version:"ordinary-research-v1".into(),raw:serde_json::to_vec(&stored).map_err(err)?,recorded_ms:0}).map_err(err)?;
        book.add_instrument(Instrument{catalog:catalog.clone(),id:entity.clone(),kind:if stored.kind=="stock"{InstrumentKind::Stock}else{InstrumentKind::Etf},name:stored.name.clone(),evidence,recorded_ms:0}).map_err(err)?;
        Ok(Self{cn,book:book.snapshot(),scope:ResearchScope{owner,catalog,entity},security:stored,readonly})
    }
    pub(crate) fn facts(&self)->Result<Vec<ResearchFact>,String> { Ok(research::history_with_book(&self.cn,&self.scope,&self.book).map_err(err)?.into_iter().map(|(_,fact)|fact).collect()) }
    // Only crate-owned, transaction-scoped overview reads may supply this snapshot.
    pub(crate) fn read_facts<'a>(&self,snapshot:Option<&'a Result<Vec<ResearchFact>,String>>)->Result<std::borrow::Cow<'a,[ResearchFact]>,String> {
        match snapshot {
            Some(value)=>value.as_ref().map(|facts|std::borrow::Cow::Borrowed(facts.as_slice())).map_err(Clone::clone),
            None=>self.facts().map(std::borrow::Cow::Owned),
        }
    }
    pub fn research_question_revision_save(&mut self,draft:&research::questions::Revision,authorized:bool,now:i64)->Result<research::questions::Revision,String> {
        if self.readonly || !authorized || draft.scope!=self.scope {return Err("需要明确确认研究问题修订与保存范围".into())}
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let revision=research::questions::save_revision_with_book(&tx,draft,now,&self.book).map_err(err)?;
        tx.commit().map_err(err)?;Ok(revision)
    }
    pub fn research_question_save(&mut self,draft:&research::questions::Draft,authorized:bool,now:i64)->Result<research::questions::Question,String> {
        if !authorized || draft.scope!=self.scope {return Err("需要明确确认普通研究问题与保存范围".into())}
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let question=research::questions::save_with_book(&tx,draft,now,&self.book).map_err(err)?;
        tx.commit().map_err(err)?;Ok(question)
    }
    pub fn view(&self,selection:&Selection,now:i64)->Result<View,String> {
        self.view_with_facts(selection,now,None)
    }
    pub(crate) fn view_with_facts(&self,selection:&Selection,now:i64,snapshot:Option<&Result<Vec<ResearchFact>,String>>)->Result<View,String> {
        if selection.catalog!=self.scope.catalog||selection.entity!=self.scope.entity{return Err("普通研究读取范围变化".into())}
        let facts=self.read_facts(snapshot)?.into_owned();
        let report=report(&facts,&self.book,&ResearchRequest{scope:self.scope.clone(),thesis_id:selection.thesis_id.clone(),branch:selection.branch.clone(),as_of_ms:now}).map_err(err)?;
        let questions=research::questions::list_with_book(&self.cn,&self.scope,&self.book).map_err(err)?;
        Ok(View{scope:self.scope.clone(),evidence_fingerprints:facts.iter().filter_map(|f|if let ResearchFact::Evidence(e)=f{Some((e.id.clone(),fingerprint(e)))}else{None}).collect(),publication_fingerprints:facts.iter().filter_map(|f|if let ResearchFact::Publication(p)=f{Some((p.id.clone(),fingerprint(p)))}else{None}).collect(),facts,questions,report})
    }
    pub fn save(&mut self,fact:&ResearchFact,authorized:bool,now:i64)->Result<(),String> {
        if !authorized||fact.scope()!=&self.scope||fact.recorded_ms()>now{return Err("需要明确确认普通研究保存范围与资料".into())}
        match fact {
            ResearchFact::Original(original) if original.archive_extraction.as_ref().is_none_or(|x|x.image_ocr.is_none()&&x.pdf_scan.is_none()&&!matches!(x.format.as_str(),"png"|"jpeg"))=>{},
            ResearchFact::Evidence(_)=>{},
            ResearchFact::Candidate(c)=>require_human(&c.author,&self.scope).map_err(err)?,
            _=>return Err("此普通研究动作尚未接通；私人原件和金融引用仍须独立授权".into()),
        }
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let facts:Vec<_>=research::history_with_book(&tx,&self.scope,&self.book).map_err(err)?.into_iter().map(|(_,f)|f).collect();
        if let Some(old)=facts.iter().find(|f|f.id()==fact.id()) {return if old==fact{Ok(())}else{Err("研究事实标识冲突，原内容保留".into())}}
        validate_append(&facts,fact,&self.book).map_err(err)?;
        research::insert(&tx,fact).map_err(err)?;
        tx.commit().map_err(err)
    }
    pub fn prepare(&self,candidate_id:&str,reason:&str,now:i64)->Result<Preview,String> {
        let facts=self.facts()?;
        let candidate=facts.iter().find_map(|f|match f{ResearchFact::Candidate(c) if c.id==candidate_id=>Some(c),_=>None}).ok_or("普通研究候选不存在")?;
        let command=PublishThesis{id:KeyId::generate().map_err(err)?.to_string(),candidate_id:candidate.id.clone(),expected_candidate_fingerprint:fingerprint(candidate),expected_review_fingerprint:review_fingerprint(&facts,candidate_id),confirmed_ms:now,reason:reason.into()};
        let publication=prepare_publication(&facts,&command,&ResearchActor::Human{user_id:self.scope.owner.clone()},&self.book).map_err(err)?;
        Ok(Preview{token:KeyId::generate().map_err(err)?.to_string(),owner:self.scope.owner.clone(),prepared_ms:now,command,publication})
    }
    pub fn publish(&mut self,preview:&Preview,confirmed:bool,now:i64)->Result<ThesisPublication,String> {
        if !confirmed||preview.owner!=self.scope.owner||now<preview.prepared_ms||now-preview.prepared_ms>300000{return Err("普通研究预览未确认、已过期或范围变化".into())}
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let facts:Vec<_>=research::history_with_book(&tx,&self.scope,&self.book).map_err(err)?.into_iter().map(|(_,f)|f).collect();
        let publication=prepare_publication(&facts,&preview.command,&ResearchActor::Human{user_id:self.scope.owner.clone()},&self.book).map_err(err)?;
        if publication!=preview.publication{return Err("研究预览内容已变化，请重新核对".into())}
        research::insert(&tx,&ResearchFact::Publication(publication.clone())).map_err(err)?;
        tx.commit().map_err(err)?;Ok(publication)
    }
}
