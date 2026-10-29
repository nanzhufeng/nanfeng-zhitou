//! Identity evidence for hypothetical return analysis, never authorization to apply actions to a ledger.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger};
use nanfeng_core::{corporate_action_sources as core, research::sell_total_return};
use serde::{Deserialize, Serialize};
pub const SCHEMA: &str = include_str!("corporate_return_sources.sql");
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Frozen {
    pub body: Box<core::Body>,
    pub confirmed_by: String,
    pub confirmed_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preview {
    pub token: String,
    pub prepared_ms: i64,
    pub prefix: [i64; 2],
    pub body: Box<core::Body>,
    pub relations: Vec<core::Relation>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Summary {
    pub id: String,
    pub listing: String,
    pub source: String,
    pub source_namespace: String,
    pub version: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub received_ms: i64,
    pub confirmed_ms: i64,
    pub coverage: core::Coverage,
    pub events: usize,
    pub normalized: usize,
    pub issues: usize,
    pub raw_sha256: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct View {
    pub prefix: [i64; 2],
    pub known_ms: i64,
    pub total: usize,
    pub items: Vec<Summary>,
    pub next_before: Option<i64>,
    pub relations: Vec<core::Relation>,
}
pub const MIGRATION: &str = concat!(
    include_str!("corporate_actions.sql"),
    "\n",
    include_str!("corporate_return_sources.sql")
);
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn invalid() -> rusqlite::Error {
    rusqlite::Error::InvalidQuery
}
fn bytes<T: Serialize>(v: &T) -> rusqlite::Result<Vec<u8>> {
    serde_json::to_vec(v).map_err(|_| invalid())
}
fn clock(prepared: i64, now: i64) -> Result<(), String> {
    if prepared < 0 || now < prepared || now > 253402300799999 || now - prepared > 300000 {
        Err("公司行为档案预览时点无效或已过期".into())
    } else {
        Ok(())
    }
}
fn exists(cn: &Connection, table: &str) -> rusqlite::Result<bool> {
    cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name=?1)",
        [table],
        |r| r.get(0),
    )
}
struct Scan {
    prefix: [i64; 2],
    latest_ms: i64,
    total: usize,
    items: Vec<(i64, Summary)>,
    checked: Vec<core::CheckedSet>,
    frozen: Option<Frozen>,
    audit: Vec<u8>,
}
fn scan(
    cn: &Connection,
    owner: &str,
    known: i64,
    before: Option<i64>,
    read: Option<&str>,
) -> rusqlite::Result<Scan> {
    let mut out = Scan {
        prefix: [0, 0],
        latest_ms: 0,
        total: 0,
        items: vec![],
        checked: vec![],
        frozen: None,
        audit: vec![],
    };
    if !exists(cn, "corporate_return_sources")? {
        if exists(cn, "corporate_action_observations")?
            && cn.query_row(
                "SELECT count(*) FROM corporate_action_observations",
                [],
                |r| r.get::<_, i64>(0),
            )? > 0
        {
            return Err(invalid());
        }
        return Ok(out);
    }
    let mut expected = std::collections::BTreeMap::new();
    let mut hash = Sha256::new();
    let mut count = 0usize;
    let mut books = std::collections::BTreeMap::new();
    let mut stmt =
        cn.prepare("SELECT seq,id,owner,body,sha256 FROM corporate_return_sources ORDER BY seq")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let seq: i64 = row.get(0)?;
        let id: String = row.get(1)?;
        let binding: String = row.get(2)?;
        let raw: Vec<u8> = row.get(3)?;
        let digest: String = row.get(4)?;
        let f: Frozen = serde_json::from_slice(&raw).map_err(|_| invalid())?;
        if binding != owner
            || f.confirmed_by != owner
            || f.body.context.owner != owner
            || f.body.context.id != id
            || bytes(&f)? != raw
            || nanfeng_core::research::bytes_hash(&raw) != digest
            || clock(f.body.context.received_ms, f.confirmed_ms).is_err()
        {
            return Err(invalid());
        }
        let c = &f.body.context;
        if ![
            crate::ledger_workflow::CATALOG,
            crate::ledger_workflow::USER_CATALOG,
        ]
        .contains(&c.catalog.as_str())
        {
            return Err(invalid());
        }
        if !books.contains_key(&c.catalog) {
            books.insert(
                c.catalog.clone(),
                crate::securities::load_book(cn, &c.catalog)
                    .map_err(|_| invalid())?
                    .snapshot(),
            );
        }
        let book = books.get(&c.catalog).unwrap();
        if !book.listing_versions.iter().any(|l| {
            l.id == c.listing
                && l.revision == c.revision
                && l.instrument == c.instrument
                && l.currency == c.currency
                && l.recorded_ms <= c.received_ms
        }) || !book
            .instruments
            .iter()
            .any(|i| i.id == c.instrument && i.recorded_ms <= c.received_ms)
        {
            return Err(invalid());
        }
        let checked = core::check(&f.body).map_err(|_| invalid())?;
        for e in &f.body.events {
            if let Some(o) = &e.observation {
                let h = nanfeng_core::research::bytes_hash(&bytes(o)?);
                if expected.insert(o.id.clone(), h).is_some() {
                    return Err(invalid());
                }
            }
        }
        hash.update(seq.to_le_bytes());
        hash.update((raw.len() as u64).to_le_bytes());
        hash.update(&raw);
        count += 1;
        out.prefix[0] = seq;
        out.latest_ms = out.latest_ms.max(f.confirmed_ms);
        if f.confirmed_ms <= known {
            out.total += 1;
            out.checked.push(checked);
            if before.is_none_or(|b| seq < b) {
                out.items.push((
                    seq,
                    Summary {
                        id: id.clone(),
                        listing: c.listing.clone(),
                        source: f.body.input.source.clone(),
                        source_namespace: f.body.input.source_namespace.clone(),
                        version: f.body.input.version.clone(),
                        from_ms: f.body.input.from_ms,
                        to_ms: f.body.input.to_ms,
                        received_ms: c.received_ms,
                        confirmed_ms: f.confirmed_ms,
                        coverage: f.body.input.coverage.clone(),
                        events: f.body.events.len(),
                        normalized: f
                            .body
                            .events
                            .iter()
                            .filter(|e| e.observation.is_some())
                            .count(),
                        issues: f.body.events.iter().map(|e| e.issues.len()).sum(),
                        raw_sha256: f.body.raw_sha256.clone(),
                    },
                ));
                if out.items.len() > 21 {
                    out.items.remove(0);
                }
            }
        }
        if read == Some(id.as_str()) {
            out.frozen = Some(f)
        }
    }
    let normalized = crate::corporate_actions::validated_each(cn, |o| {
        let h = nanfeng_core::research::bytes_hash(&bytes(&o)?);
        if expected.remove(&o.id).as_deref() != Some(h.as_str()) {
            return Err(invalid());
        }
        Ok(())
    })?;
    if !expected.is_empty() {
        return Err(invalid());
    }
    out.prefix[1] = normalized as i64;
    if count > 0 || normalized > 0 {
        out.audit = format!("corporate-return-sources-v1:{:x}", hash.finalize()).into_bytes();
    }
    Ok(out)
}
pub(crate) fn audit(cn: &Connection, owner: &str) -> rusqlite::Result<Vec<u8>> {
    Ok(scan(cn, owner, 253402300799999, None, None)?.audit)
}
pub(crate) fn total_return_source(
    db: &crate::vault::EncryptedDatabase,
    owner: &str,
    id: &str,
    known_ms: i64,
) -> Result<sell_total_return::Source, String> {
    if !nanfeng_core::identity::valid_id(id) || known_ms < 0 || known_ms > 253402300799999 {
        return Err("总收益公司来源或知识截止无效".into());
    }
    db.read(|cn| {
        let current = scan(cn, owner, known_ms, None, Some(id))?;
        let frozen = current.frozen.ok_or_else(invalid)?;
        if frozen.confirmed_ms > known_ms {
            return Err(invalid());
        }
        let relations = core::relations_checked(&current.checked).map_err(|_| invalid())?;
        if !frozen.body.events.is_empty()
            && !relations
                .iter()
                .any(|r| r.source_set_ids.iter().any(|source| source == id))
        {
            return Err(invalid());
        }
        Ok(sell_total_return::Source {
            body: frozen.body,
            confirmed_ms: frozen.confirmed_ms,
            relations,
        })
    })
    .map_err(err)
}
impl<K: KeyRepository> Ledger<K> {
    pub fn prepare_corporate_source(
        &mut self,
        input: core::Input,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        let input=if input.source==crate::broker_corporate_sources::SOURCE {self.broker_corporate_input(&input,now)?} else {input};
        let (s, revision) = self.terminal_security(&input.listing)?;
        let token = if input.source==crate::broker_corporate_sources::SOURCE {
            let r:crate::broker_corporate_sources::Review=serde_json::from_str(&input.reason).map_err(err)?;
            nanfeng_core::research::fingerprint(&(&self.owner,&input.source,&r.raw_id,&r.stable_id,&r.account,&r.listing))[..32].to_string()
        } else { crate::credentials::KeyId::generate()
            .map_err(err)?
            .to_string() };
        if input.source==crate::broker_corporate_sources::SOURCE {
            let current=self.vault.database().read(|cn|scan(cn,&self.owner,now,None,Some(&token))).map_err(err)?;
            if let Some(old)=current.frozen {
                if old.body.input!=input{return Err("BROKER_CORPORATE_ARCHIVE_CONFLICT".into())}
                return Ok(Preview{token,prepared_ms:old.body.context.received_ms,prefix:current.prefix,body:old.body,relations:core::relations_checked(&current.checked)?});
            }
        }
        let body = Box::new(core::prepare(
            &core::Context {
                id: token.clone(),
                owner: self.owner.clone(),
                catalog: s.catalog,
                instrument: s.instrument,
                listing: s.listing,
                revision,
                currency: s.currency,
                received_ms: now,
            },
            &input,
        )?);
        let mut current = self
            .vault
            .database()
            .read(|cn| scan(cn, &self.owner, now, None, None))
            .map_err(err)?;
        if current.latest_ms > now {
            return Err("公司行为来源时钟不能倒退".into());
        }
        current.checked.push(core::check(&body)?);
        let relations = core::relations_checked(&current.checked)?;
        Ok(Preview {
            token,
            prepared_ms: now,
            prefix: current.prefix,
            body,
            relations,
        })
    }
    pub fn finish_corporate_source(
        &mut self,
        preview: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<Option<Frozen>, String> {
        self.financial_writable()?;
        clock(preview.prepared_ms, now)?;
        if preview.body.context.owner != self.owner {
            return Err("公司行为档案身份不一致".into());
        }
        if !publish {
            return Ok(None);
        }
        self.finish_corporate_source_with_checkpoint(preview, now, |_| Ok(()))
            .map(Some)
    }
    #[doc(hidden)]
    pub fn finish_corporate_source_with_checkpoint(
        &mut self,
        p: &Preview,
        now: i64,
        mut checkpoint: impl FnMut(usize) -> Result<(), String>,
    ) -> Result<Frozen, String> {
        self.financial_writable()?;
        clock(p.prepared_ms, now)?;
        if p.body.context.owner != self.owner
            || p.body.context.id != p.token
            || p.body.context.received_ms != p.prepared_ms
        {
            return Err("公司行为预览绑定无效".into());
        }
        core::check(&p.body)?;
        let current = self
            .vault
            .database()
            .read(|cn| scan(cn, &self.owner, now, None, Some(&p.token)))
            .map_err(err)?;
        if let Some(old) = current.frozen {
            if old.body == p.body && old.confirmed_by == self.owner && old.confirmed_ms <= now {
                return Ok(old);
            }
            return Err("公司行为档案ID已有不同正文".into());
        }
        if current.prefix != p.prefix || current.latest_ms > now {
            return Err("公司行为来源前缀或时点已变化，请重新预览".into());
        }
        self.broker_corporate_validate(&p.body,None,now)?;
        let mut checked = current.checked;
        checked.push(core::check(&p.body)?);
        if core::relations_checked(&checked)? != p.relations {
            return Err("公司行为关系预览已变化".into());
        }
        let owner = self.owner.clone();
        let frozen = Frozen {
            body: p.body.clone(),
            confirmed_by: owner.clone(),
            confirmed_ms: now,
        };
        self.vault.database().write(|tx|{
   let current=scan(tx,&owner,now,None,Some(&p.token))?;if let Some(old)=current.frozen{if old.body==p.body&&old.confirmed_by==owner&&old.confirmed_ms<=now{return Ok(old)}return Err(invalid())}
   if current.prefix!=p.prefix||current.latest_ms>now{return Err(invalid())}
   for (i,e) in p.body.events.iter().enumerate(){if let Some(o)=&e.observation{crate::corporate_actions::save_connection(tx,o)?;}checkpoint(i+1).map_err(|_|invalid())?;}
   let raw=bytes(&frozen)?;let digest=nanfeng_core::research::bytes_hash(&raw);tx.execute("INSERT INTO corporate_return_sources(id,owner,body,sha256) VALUES(?1,?2,?3,?4)",params![p.token,owner,raw,digest])?;checkpoint(p.body.events.len()+1).map_err(|_|invalid())?;
   scan(tx,&owner,now,None,Some(&p.token))?;Ok(frozen)
  }).map_err(err)
    }
    pub fn corporate_source_read(&mut self, id: &str) -> Result<Frozen, String> {
        if !nanfeng_core::identity::valid_id(id) {
            return Err("档案ID无效".into());
        }
        self.vault
            .database()
            .read(|cn| scan(cn, &self.owner, 253402300799999, None, Some(id)))
            .map_err(err)?
            .frozen
            .ok_or("该身份工作区不存在此公司行为档案".into())
    }
    pub fn corporate_source_view(
        &mut self,
        known_ms: i64,
        before: Option<i64>,
        now: i64,
    ) -> Result<View, String> {
        clock(now, now)?;
        if known_ms < 0 || known_ms > now || before.is_some_and(|b| b <= 0) {
            return Err("公司行为知识截止或分页游标无效".into());
        }
        let mut current = self
            .vault
            .database()
            .read(|cn| scan(cn, &self.owner, known_ms, before, None))
            .map_err(err)?;
        current.items.reverse();
        let more = current.items.len() > 20;
        current.items.truncate(20);
        let next_before = if more {
            current.items.last().map(|(seq, _)| *seq)
        } else {
            None
        };
        let items: Vec<_> = current.items.into_iter().map(|(_, s)| s).collect();
        let mut relations = core::relations_checked(&current.checked)?;
        relations.retain(|r| {
            r.source_set_ids
                .iter()
                .any(|id| items.iter().any(|s| &s.id == id))
        });
        Ok(View {
            prefix: current.prefix,
            known_ms,
            total: current.total,
            items,
            next_before,
            relations,
        })
    }
}
