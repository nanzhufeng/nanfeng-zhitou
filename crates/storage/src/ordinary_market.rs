//! Public, locally authored observations. Never opens an identity vault.
//! Domain validation, immutable receipts and review replay share the private store implementation.
use crate::market_insights;
use nanfeng_core::market_insights::{Draft, Insight, Review, ReviewDraft};
use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::{path::{Path, PathBuf}, time::Duration};
use nanfeng_core::research::{ResearchFact, ResearchScope, SourceReference, bytes_hash, fingerprint};

const META: &str = "CREATE TABLE ordinary_market_metadata(singleton INTEGER PRIMARY KEY CHECK(singleton=1),version INTEGER NOT NULL,owner TEXT NOT NULL);";
const LIMIT: u64 = 16 * 1024 * 1024;
#[derive(Debug, serde::Serialize)]
pub struct Snapshot { pub owner: String, pub insights: Vec<Insight>, pub reviews: Vec<Review>, pub original_links: Vec<OriginalLink> }
pub struct Store;
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalLink {
    pub owner: String,
    pub draft: nanfeng_core::market_insights::OriginalLinkDraft,
    pub linked_ms: i64,
    pub security: crate::ordinary_research::Security,
    pub original_scope: nanfeng_core::research::ResearchScope,
    pub original_fingerprint: String,
}
#[derive(Clone, Debug, serde::Serialize)]
pub struct OriginalReceipt { pub id: String, pub scope: ResearchScope, pub fingerprint: String, pub source_url: String, pub collected_ms: i64 }
const LINK_SCHEMA: &str = include_str!("ordinary_market_original_links.sql");
fn error(e: impl std::fmt::Display) -> String { e.to_string() }
fn schemas() -> [&'static str; 3] { [META, market_insights::SCHEMA, market_insights::REVIEW_SCHEMA] }
fn objects(cn: &Connection) -> Result<Vec<(String,String,String,Option<String>)>,String> {
    cn.prepare("SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name").map_err(error)?
        .query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(error)?
        .collect::<Result<Vec<_>,_>>().map_err(error)
}
fn check_path(path: &Path) -> Result<(),String> {
    // Android's OS-owned /data/user/0 ancestor is itself an alias. Check the
    // dedicated store root and file, not platform-managed ancestors above it.
    for component in [Some(path), path.parent()].into_iter().flatten() {
        match std::fs::symlink_metadata(component) {
            Ok(meta) => {
                #[cfg(windows)]
                let linked = { use std::os::windows::fs::MetadataExt; meta.file_attributes() & 0x400 != 0 };
                #[cfg(not(windows))]
                let linked = meta.file_type().is_symlink();
                if linked { return Err("普通观察路径不能使用链接或重解析点".into()); }
            }
            Err(e) if e.kind()==std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(error(e)),
        }
    }
    Ok(())
}
impl Store {
    pub(crate) fn snapshot(root: &Path, research_root: &Path, namespace: &str, target_root: &Path) -> Result<bool,String> {
        let expected=serde_json::to_vec(&Self::read_linked(root,research_root,namespace)?).map_err(error)?;
        let (path,owner)=Self::location(root,namespace)?;
        if !path.try_exists().map_err(error)? { return Ok(false); }
        let (target,_)=Self::location(target_root,namespace)?;
        if target.try_exists().map_err(error)? { return Err("普通观察快照目标已存在，未覆盖".into()); }
        let cn=Self::open(&path,&owner,false)?;
        let integrity:String=cn.query_row("PRAGMA integrity_check",[],|r|r.get(0)).map_err(error)?;
        if integrity!="ok"||cn.prepare("PRAGMA foreign_key_check").map_err(error)?.query([]).map_err(error)?.next().map_err(error)?.is_some(){return Err("普通观察完整性或外键来源无法核对".into());}
        cn.execute("VACUUM main INTO ?1",[target.to_string_lossy().as_ref()]).map_err(error)?;drop(cn);
        let actual=serde_json::to_vec(&Self::read_linked(target_root,target_root,namespace)?).map_err(error)?;
        if expected!=actual { return Err("观察或关联原文在备份期间变化，请重新核对".into()); } Ok(true)
    }
    pub fn originals(research_root: &Path, namespace: &str, security: &crate::ordinary_research::Security) -> Result<Vec<OriginalReceipt>,String> {
        let path=research_root.join(crate::ordinary_research::Store::file_name(namespace,security)?);
        check_path(&path)?;
        let store=crate::ordinary_research::Store::open_readonly(research_root,namespace,security)?;
        if store.security!=*security { return Err("普通原文证券完整声明不一致".into()); }
        Ok(store.facts()?.into_iter().filter_map(|fact|if let ResearchFact::Original(original)=fact {
            if let SourceReference::Url(url)=&original.canonical_source { Some(OriginalReceipt{id:original.id.clone(),scope:original.scope.clone(),fingerprint:fingerprint(&original),source_url:url.clone(),collected_ms:original.collected_ms}) } else { None }
        } else { None }).collect())
    }
    fn check_original(link: &OriginalLink, insights: &[Insight], originals: &[OriginalReceipt]) -> Result<(),String> {
        let valid=insights.iter().any(|insight|insight.owner==link.owner&&insight.draft.id==link.draft.insight_id&&link.linked_ms>=insight.recorded_ms&&originals.iter().any(|original|
            original.id==link.draft.original_id&&original.scope==link.original_scope&&original.scope.owner==link.owner&&original.fingerprint==link.original_fingerprint&&original.source_url==insight.draft.source_url&&link.linked_ms>=original.collected_ms));
        if !valid { return Err("观察与原文范围、来源或指纹无法核对，未采用关联".into()); } Ok(())
    }
    fn links_on(cn: &Connection, owner: &str) -> Result<Vec<OriginalLink>,String> {
        if Self::check(cn,owner)?==1 { return Ok(vec![]); }
        let mut stmt=cn.prepare("SELECT id,insight_id,original_id,catalog,entity,body_json,body_sha256 FROM ordinary_market_original_links ORDER BY id").map_err(error)?;
        let mut rows=stmt.query([]).map_err(error)?;let mut links=Vec::new();
        while let Some(row)=rows.next().map_err(error)? {
            if links.len()>=10000 { return Err("普通原文关联超过读取上限".into()); }
            let raw:Vec<u8>=row.get(5).map_err(error)?;let digest:String=row.get(6).map_err(error)?;
            if raw.len()>32768||bytes_hash(&raw)!=digest { return Err("普通原文关联摘要损坏".into()); }
            let link:OriginalLink=serde_json::from_slice(&raw).map_err(error)?;
            nanfeng_core::market_insights::OriginalLink::from_draft(link.owner.clone(),link.draft.clone(),link.linked_ms).map_err(error)?;
            if serde_json::to_vec(&link).map_err(error)?!=raw||link.owner!=owner||link.original_scope.owner!=owner
                ||link.draft.id!=row.get::<_,String>(0).map_err(error)?||link.draft.insight_id!=row.get::<_,String>(1).map_err(error)?||link.draft.original_id!=row.get::<_,String>(2).map_err(error)?
                ||link.original_scope.catalog!=row.get::<_,String>(3).map_err(error)?||link.original_scope.entity!=row.get::<_,String>(4).map_err(error)? { return Err("普通原文关联范围损坏".into()); }
            link.security.validate()?;links.push(link);
        } Ok(links)
    }
    pub fn read_linked(root: &Path, research_root: &Path, namespace: &str) -> Result<Snapshot,String> {
        let snapshot=Self::read(root,namespace)?;
        for link in &snapshot.original_links { Self::check_original(link,&snapshot.insights,&Self::originals(research_root,namespace,&link.security)?)?; }
        Ok(snapshot)
    }
    pub fn link_original(root: &Path, research_root: &Path, namespace: &str, draft: nanfeng_core::market_insights::OriginalLinkDraft, security: crate::ordinary_research::Security, expected_fingerprint: String, confirmed: bool, now: i64) -> Result<OriginalLink,String> {
        if !confirmed { return Err("请明确确认关联已核对的原文".into()); }
        let (path,owner)=Self::location(root,namespace)?;
        let originals=Self::originals(research_root,namespace,&security)?;
        let original=originals.iter().find(|o|o.id==draft.original_id&&o.fingerprint==expected_fingerprint).ok_or("原文指纹已变化或原文不存在，请重新读取")?;
        nanfeng_core::market_insights::OriginalLink::from_draft(owner.clone(),draft.clone(),now).map_err(error)?;
        let link=OriginalLink{owner:owner.clone(),draft,linked_ms:now,security,original_scope:original.scope.clone(),original_fingerprint:expected_fingerprint};
        let mut cn=Self::open(&path,&owner,true)?;
        let tx=cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(error)?;
        let insights=market_insights::list_on(&tx,&owner).map_err(error)?;
        market_insights::list_reviews_on(&tx,&owner).map_err(error)?;
        let links=Self::links_on(&tx,&owner)?;
        for saved in &links { Self::check_original(saved,&insights,&Self::originals(research_root,namespace,&saved.security)?)?; }
        Self::check_original(&link,&insights,&originals)?;
        if let Some(saved)=links.iter().find(|l|l.draft.id==link.draft.id) {
            if saved.draft!=link.draft||saved.security!=link.security||saved.original_scope!=link.original_scope||saved.original_fingerprint!=link.original_fingerprint { return Err("原文关联ID冲突，旧关联保留".into()); }
            let saved=saved.clone();tx.commit().map_err(error)?;return Ok(saved);
        }
        if Self::check(&tx,&owner)?==1 {
            tx.execute_batch(LINK_SCHEMA).map_err(error)?;
            tx.execute("UPDATE ordinary_market_metadata SET version=2 WHERE singleton=1",[]).map_err(error)?;
        }
        let raw=serde_json::to_vec(&link).map_err(error)?;
        tx.execute("INSERT INTO ordinary_market_original_links(id,insight_id,original_id,catalog,entity,body_json,body_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7)",rusqlite::params![link.draft.id,link.draft.insight_id,link.draft.original_id,link.original_scope.catalog,link.original_scope.entity,raw,bytes_hash(&raw)]).map_err(error)?;
        tx.commit().map_err(error)?;Ok(link)
    }
    fn location(root: &Path, namespace: &str) -> Result<(PathBuf,String),String> {
        let owner = crate::ordinary_research::Store::owner_key(namespace)?;
        let path = root.join(format!("{owner}.sqlite3"));
        check_path(&path)?;
        Ok((path,owner))
    }
    fn check(cn: &Connection, owner: &str) -> Result<i64,String> {
        let reference = Connection::open_in_memory().map_err(error)?;
        for schema in schemas() { reference.execute_batch(schema).map_err(error)?; }
        let actual=objects(cn)?;
        let version=if actual==objects(&reference)? { 1 } else {
            reference.execute_batch(LINK_SCHEMA).map_err(error)?;
            if actual!=objects(&reference)? { return Err("普通观察资料结构无法核实，未修改文件".into()); } 2
        };
        let rows: Vec<(i64,i64,String)> = cn.prepare("SELECT singleton,version,owner FROM ordinary_market_metadata").map_err(error)?
            .query_map([], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(error)?
            .collect::<Result<Vec<_>,_>>().map_err(error)?;
        if rows != vec![(1,version,owner.into())] { return Err("普通观察版本或本地范围不一致".into()); }
        Ok(version)
    }
    fn open(path: &Path, owner: &str, write: bool) -> Result<Connection,String> {
        let metadata=std::fs::metadata(path).map_err(error)?;
        if !metadata.is_file() || metadata.len()>LIMIT { return Err("普通观察不是普通文件或超过16MiB上限".into()); }
        let flags=if write { OpenFlags::SQLITE_OPEN_READ_WRITE } else { OpenFlags::SQLITE_OPEN_READ_ONLY };
        let cn=Connection::open_with_flags(path,flags).map_err(error)?;
        cn.busy_timeout(Duration::from_secs(3)).map_err(error)?;
        cn.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON;").map_err(error)?;
        Self::check(&cn,owner)?;
        Ok(cn)
    }
    fn writable(root: &Path, path: &Path, owner: &str) -> Result<Connection,String> {
        if path.try_exists().map_err(error)? { return Self::open(path,owner,true); }
        std::fs::create_dir_all(root).map_err(error)?;
        // Never truncate an existing or concurrently created file.
        let created=std::fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(error)?;
        drop(created);
        let mut cn=Connection::open_with_flags(path,OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(error)?;
        cn.busy_timeout(Duration::from_secs(3)).map_err(error)?;
        cn.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON;").map_err(error)?;
        let tx=cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(error)?;
        for schema in schemas() { tx.execute_batch(schema).map_err(error)?; }
        tx.execute("INSERT INTO ordinary_market_metadata(singleton,version,owner) VALUES(1,1,?1)",[owner]).map_err(error)?;
        tx.commit().map_err(error)?;
        Ok(cn)
    }
    pub fn read(root: &Path, namespace: &str) -> Result<Snapshot,String> {
        let (path,owner)=Self::location(root,namespace)?;
        if !path.try_exists().map_err(error)? { return Ok(Snapshot{owner,insights:vec![],reviews:vec![],original_links:vec![]}); }
        let mut cn=Self::open(&path,&owner,false)?;
        let tx=cn.transaction().map_err(error)?;
        let insights=market_insights::list_on(&tx,&owner).map_err(error)?;
        let reviews=market_insights::list_reviews_on(&tx,&owner).map_err(error)?;
        let original_links=Self::links_on(&tx,&owner)?;
        tx.commit().map_err(error)?;
        Ok(Snapshot{owner,insights,reviews,original_links})
    }
    pub fn save(root: &Path, namespace: &str, draft: Draft, confirmed: bool, now: i64) -> Result<Insight,String> {
        if !confirmed { return Err("请确认保存本人观察".into()); }
        let (path,owner)=Self::location(root,namespace)?;
        let insight=Insight::from_draft(owner.clone(),draft,now).map_err(error)?;
        // Securities need an ordinary-source declaration; private catalog IDs are never accepted here.
        if insight.draft.catalog.is_some() { return Err("请先核实普通证券来源后再关联观察".into()); }
        let mut cn=Self::writable(root,&path,&owner)?;
        let tx=cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(error)?;
        Self::check(&tx,&owner)?;
        market_insights::list_on(&tx,&owner).map_err(error)?;
        Self::links_on(&tx,&owner)?;
        let saved=market_insights::create_on(&tx,&insight).map_err(error)?;
        tx.commit().map_err(error)?;
        Ok(saved)
    }
    pub fn review(root: &Path, namespace: &str, draft: ReviewDraft, confirmed: bool, now: i64) -> Result<Review,String> {
        if !confirmed { return Err("请确认保存本人状态修订".into()); }
        let (path,owner)=Self::location(root,namespace)?;
        let review=Review::from_draft(owner.clone(),draft,now).map_err(error)?;
        // Reviewing a missing observation must not create any database.
        let mut cn=Self::open(&path,&owner,true)?;
        let tx=cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(error)?;
        Self::check(&tx,&owner)?;
        market_insights::list_on(&tx,&owner).map_err(error)?;
        Self::links_on(&tx,&owner)?;
        let saved=market_insights::review_on(&tx,&review).map_err(error)?;
        tx.commit().map_err(error)?;
        Ok(saved)
    }
}
