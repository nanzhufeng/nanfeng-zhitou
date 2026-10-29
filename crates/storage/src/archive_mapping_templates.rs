//! Immutable, identity-owned column rules. Original positions and review authority stay per instance.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger, research::StoreError, vault::EncryptedDatabase};
use nanfeng_core::{archive_trade_table as table, research::{bytes_hash, fingerprint}};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub owner: String,
    pub source_id: String,
    pub institution: String,
    pub version: String,
    pub columns: Vec<String>,
    pub saved_by: String,
    pub saved_ms: i64,
    pub seed_original_id: String,
    pub seed_original_sha256: String,
    pub seed_parser_version: String,
    pub seed_preview_fingerprint: String,
}
impl Rule {
    pub fn matches(&self, t: &table::Template) -> bool {
        self.source_id == t.source_id && self.institution == t.institution
            && self.version == t.version && self.columns == t.columns
    }
    fn identity(&self) -> String {
        fingerprint(&(&self.owner, &self.source_id, &self.institution, &self.version, &self.columns))
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored { rule: Rule, seed: table::Preview }

fn rows(cn: &Connection, owner: &str) -> Result<Vec<Stored>, StoreError> {
    let actual: String = cn.query_row("SELECT owner FROM financial_identity WHERE singleton=1", [], |r| r.get(0))?;
    if actual != owner { return Err(StoreError::Invalid); }
    let exists: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='archive_mapping_templates')", [], |r| r.get(0))?;
    if !exists { return Ok(vec![]); }
    let count: i64 = cn.query_row("SELECT count(*) FROM archive_mapping_templates", [], |r| r.get(0))?;
    if count > 128 { return Err(StoreError::Invalid); }
    let mut stmt = cn.prepare("SELECT id,owner,source_id,version,body,sha256 FROM archive_mapping_templates ORDER BY source_id,version,id")?;
    let raw = stmt.query_map([], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,Vec<u8>>(4)?,r.get::<_,String>(5)?)))?.collect::<Result<Vec<_>,_>>()?;
    raw.into_iter().map(|(id,who,source,version,b,h)| {
        let s: Stored = serde_json::from_slice(&b).map_err(|e| StoreError::Readback(crate::parser_feedback::readback(e)))?;
        if who != owner || s.rule.owner != owner || s.rule.saved_by != owner || s.rule.id != id
            || s.rule.source_id != source || s.rule.version != version || s.rule.identity() != id
            || !(0..=253_402_300_799_999).contains(&s.rule.saved_ms) || bytes_hash(&b) != h
            || serde_json::to_vec(&s)? != b { return Err(StoreError::Invalid); }
        Ok(s)
    }).collect()
}
fn validated(db: &EncryptedDatabase, owner: &str) -> Result<Vec<Stored>, String> {
    let all = db.read_domain(|cn| rows(cn, owner)).map_err(|e| e.to_string())?;
    for s in &all {
        let o = crate::financial_files::archive_table_original(db, owner, &s.rule.seed_original_id)?;
        let p = table::preview(&o, &s.seed.template, &s.seed.corrections)?;
        if p != s.seed || p.rows.iter().any(|r| !r.issues.is_empty()) || !s.rule.matches(&p.template)
            || s.rule.seed_original_sha256 != p.original_sha256 || s.rule.seed_parser_version != p.parser_version
            || s.rule.seed_preview_fingerprint != p.fingerprint { return Err("模板原件、版本或种子证据不一致".into()); }
    }
    for s in &all {
        if all.iter().any(|v| v.rule.source_id == s.rule.source_id && v.rule.institution != s.rule.institution) {
            return Err("同一声明来源的模板名称不一致".into());
        }
    }
    Ok(all)
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    let all = validated(db, owner)?;
    if all.is_empty() { Ok(vec![]) } else { serde_json::to_vec(&all).map_err(|e|e.to_string()) }
}
pub(crate) fn binding(db: &EncryptedDatabase, owner: &str, t: &table::Template) -> Result<Option<Rule>, String> {
    let rule = validated(db, owner)?.into_iter().find(|s|s.rule.source_id == t.source_id && s.rule.version == t.version).map(|s|s.rule);
    if rule.as_ref().is_some_and(|r|!r.matches(t)) { return Err("已保存模板版本不可覆盖；请编辑为新版本后保存".into()); }
    Ok(rule)
}
impl<K: KeyRepository> Ledger<K> {
    pub fn archive_mapping_templates(&mut self) -> Result<Vec<Rule>, String> {
        Ok(validated(self.vault.database(), &self.owner)?.into_iter().map(|s|s.rule).collect())
    }
    pub fn save_archive_mapping_template(&mut self, original_id: &str, t: &table::Template, corrections: &[table::Correction], expected: &str, now: i64) -> Result<Rule, String> {
        if self.recovery_readonly { return Err("恢复工作区只读，禁止保存模板".into()); }
        if !(0..=253_402_300_799_999).contains(&now) { return Err("模板保存时间无效".into()); }
        let o = self.archive_table_original(original_id)?;
        let p = table::preview(&o, t, corrections)?;
        if p.fingerprint != expected || p.rows.iter().any(|r|!r.issues.is_empty()) { return Err("请先解析并校验本次原件字段，模板尚未保存".into()); }
        let all = validated(self.vault.database(), &self.owner)?;
        if let Some(old) = all.iter().find(|s|s.rule.source_id == t.source_id && s.rule.version == t.version) {
            return if old.rule.matches(t) { Ok(old.rule.clone()) } else { Err("已保存模板版本不可覆盖；请使用新版本".into()) };
        }
        if all.len() >= 128 || all.iter().any(|s|s.rule.source_id == t.source_id && s.rule.institution != t.institution) {
            return Err("模板数量超限或同一来源名称不一致".into());
        }
        let mut rule = Rule { id:String::new(),owner:self.owner.clone(),source_id:t.source_id.clone(),institution:t.institution.clone(),version:t.version.clone(),columns:t.columns.clone(),saved_by:self.owner.clone(),saved_ms:now,
            seed_original_id:o.id,seed_original_sha256:o.document_sha256,seed_parser_version:p.parser_version.clone(),seed_preview_fingerprint:p.fingerprint.clone() };
        rule.id = rule.identity();
        let b = serde_json::to_vec(&Stored {rule:rule.clone(),seed:p}).map_err(|e|e.to_string())?;
        self.vault.database().write_domain(|cn| -> Result<(),StoreError> {
            cn.execute_batch("CREATE TABLE IF NOT EXISTS archive_mapping_templates(id TEXT PRIMARY KEY,owner TEXT NOT NULL,source_id TEXT NOT NULL,version TEXT NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL,UNIQUE(owner,source_id,version));
                CREATE TRIGGER IF NOT EXISTS archive_mapping_immutable_update BEFORE UPDATE ON archive_mapping_templates BEGIN SELECT RAISE(ABORT,'mapping template versions are immutable'); END;
                CREATE TRIGGER IF NOT EXISTS archive_mapping_immutable_delete BEFORE DELETE ON archive_mapping_templates BEGIN SELECT RAISE(ABORT,'mapping template versions are immutable'); END;")?;
            cn.execute("INSERT INTO archive_mapping_templates(id,owner,source_id,version,body,sha256) VALUES(?1,?2,?3,?4,?5,?6)",params![rule.id,rule.owner,rule.source_id,rule.version,b,bytes_hash(&b)])?;
            Ok(())
        }).map_err(|e|e.to_string())?;
        Ok(rule)
    }
}
