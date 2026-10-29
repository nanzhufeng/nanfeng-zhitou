//! Two endpoint protocol; relay contains authenticated ciphertext only.
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::Ledger,
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    research::{ResearchFact, fingerprint},
    sync_notes::{self as domain, Note, Operation, Source},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;
pub const SCHEMA: &str = include_str!("sync_notes.sql");
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|x| x.to_string()).map_err(err)
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub owner: String,
    pub group: String,
    pub device: String,
    pub peer: String,
    pub source: Source,
}
#[derive(Clone)]
pub struct Initialization {
    pub config: Config,
    key: Zeroizing<Vec<u8>>,
}
impl Initialization {
    pub fn peer(&self) -> Self {
        let mut c = self.config.clone();
        std::mem::swap(&mut c.device, &mut c.peer);
        Self {
            config: c,
            key: self.key.clone(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub version: u32,
    pub owner: String,
    pub group: String,
    pub device: String,
    pub sequence: u64,
    pub operation: String,
    pub nonce: Vec<u8>,
    pub ciphertext: Vec<u8>,
    pub tag: Vec<u8>,
}
fn aad(e: &Envelope) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&(
        e.version,
        &e.owner,
        &e.group,
        &e.device,
        e.sequence,
        &e.operation,
    ))
    .map_err(err)
}
fn seal(c: &Config, key: &[u8], o: &Operation) -> Result<Envelope, String> {
    let mut e = Envelope {
        version: 1,
        owner: c.owner.clone(),
        group: c.group.clone(),
        device: o.device.clone(),
        sequence: o.sequence,
        operation: o.id.clone(),
        nonce: vec![0; 12],
        ciphertext: vec![],
        tag: vec![0; 16],
    };
    getrandom::fill(&mut e.nonce).map_err(err)?;
    e.ciphertext = openssl::symm::encrypt_aead(
        openssl::symm::Cipher::aes_256_gcm(),
        key,
        Some(&e.nonce),
        &aad(&e)?,
        &serde_json::to_vec(o).map_err(err)?,
        &mut e.tag,
    )
    .map_err(|_| "加密失败".to_string())?;
    Ok(e)
}
fn unseal(c: &Config, key: &[u8], e: &Envelope) -> Result<Operation, String> {
    if e.version != 1
        || e.owner != c.owner
        || e.group != c.group
        || !(&e.device == &c.device || &e.device == &c.peer)
        || e.nonce.len() != 12
        || e.tag.len() != 16
        || e.ciphertext.len() > 65536
    {
        return Err("包版本或身份绑定不一致".into());
    }
    let raw = Zeroizing::new(
        openssl::symm::decrypt_aead(
            openssl::symm::Cipher::aes_256_gcm(),
            key,
            Some(&e.nonce),
            &aad(e)?,
            &e.ciphertext,
            &e.tag,
        )
        .map_err(|_| "包认证失败，游标未前进".to_string())?,
    );
    let o: Operation = serde_json::from_slice(&raw).map_err(|_| "包内容无效".to_string())?;
    if o.id != e.operation
        || o.owner != e.owner
        || o.group != e.group
        || o.device != e.device
        || o.sequence != e.sequence
    {
        return Err("包头与操作不一致".into());
    }
    Ok(o)
}
fn init(cn: &Connection) -> Result<Option<Initialization>, String> {
    let r=cn.query_row("SELECT owner,group_id,device,peer,source_json,secret FROM local_sync_config WHERE singleton=1",[],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,Vec<u8>>(4)?,r.get::<_,Vec<u8>>(5)?))).optional().map_err(err)?;
    r.map(|(owner, group, device, peer, source, key)| {
        Ok(Initialization {
            config: Config {
                owner,
                group,
                device,
                peer,
                source: serde_json::from_slice(&source).map_err(err)?,
            },
            key: Zeroizing::new(key),
        })
    })
    .transpose()
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub config: Option<Config>,
    pub notes: Vec<Note>,
    pub operations: Vec<Operation>,
    pub cursor: u64,
    pub fingerprint: String,
    pub outbox_count: usize,
    pub network_allowed: bool,
    pub financial_write_allowed: bool,
}
fn snapshot(cn: &Connection, owner: &str) -> Result<View, String> {
    let exists: bool = cn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='local_sync_config')",
            [],
            |r| r.get(0),
        )
        .map_err(err)?;
    if !exists {
        return Ok(View {
            config: None,
            notes: vec![],
            operations: vec![],
            cursor: 0,
            fingerprint: fingerprint(&("legacy-no-sync", owner)),
            outbox_count: 0,
            network_allowed: false,
            financial_write_allowed: false,
        });
    }

    let initial = init(cn)?;
    let rows = cn
        .prepare("SELECT operation_json,envelope_json FROM local_sync_ops ORDER BY seq")
        .map_err(err)?
        .query_map([], |r| {
            Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?))
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut h = vec![];
    if let Some(i) = &initial {
        if i.config.owner != owner
            || i.key.len() != 32
            || ![
                &i.config.group,
                &i.config.device,
                &i.config.peer,
                &i.config.source.research_id,
            ]
            .iter()
            .all(|v| nanfeng_core::identity::valid_id(v))
            || i.config.device == i.config.peer
            || i.config.source.fingerprint.len() != 64
            || !i
                .config
                .source
                .fingerprint
                .bytes()
                .all(|b| b.is_ascii_hexdigit())
            || i.config.source.title.trim().is_empty()
            || i.config.source.body.len() > 32768
        {
            return Err("同步身份或密钥无效".into());
        }
        for (raw, packet) in rows {
            let o: Operation = serde_json::from_slice(&raw).map_err(err)?;
            let e: Envelope = serde_json::from_slice(&packet).map_err(err)?;
            if unseal(&i.config, &i.key, &e)? != o {
                return Err("批注事实与认证包不一致".into());
            }
            domain::append(
                &mut h,
                &o,
                owner,
                &i.config.group,
                &[i.config.device.clone(), i.config.peer.clone()],
                &i.config.source,
            )?;
        }
    } else if !rows.is_empty() {
        return Err("同步配置丢失".into());
    }
    let cursor: i64 = cn
        .query_row(
            "SELECT position FROM local_sync_cursor WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .map_err(err)?;
    let config = initial.map(|i| i.config);
    let outbox_count = config
        .as_ref()
        .map_or(0, |c| h.iter().filter(|o| o.device == c.device).count());
    Ok(View {
        notes: domain::notes(&h),
        fingerprint: fingerprint(&(&config, &h, cursor)),
        config,
        operations: h,
        cursor: cursor as u64,
        outbox_count,
        network_allowed: false,
        financial_write_allowed: false,
    })
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    db.read(|cn| {
        Ok((|| {
            let exists: bool = cn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='local_sync_config')",
                    [],
                    |r| r.get(0),
                )
                .map_err(err)?;
            if !exists {
                return Ok(vec![]);
            }
            let v = snapshot(cn, owner)?;
            if v.config.is_none() {
                Ok(vec![])
            } else {
                serde_json::to_vec(&v).map_err(err)
            }
        })())
    })
    .map_err(err)?
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Packet {
    pub position: u64,
    pub envelope: Envelope,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Pair {
        valuation_id: String,
    },
    Edit {
        target: String,
        object: Option<String>,
        text: Option<String>,
        resolve_conflict: bool,
    },
    Push {
        target: String,
        offline: bool,
    },
    Pull {
        target: String,
        fault: String,
    },
    ResetCursor {
        target: String,
    },
    BackupPeer,
}
impl<K: KeyRepository> Ledger<K> {
    fn sync_writable(&self) -> Result<(), String> {
        if self.recovery_readonly {
            Err("恢复工作区只读，禁止同步修改".into())
        } else {
            Ok(())
        }
    }
    pub fn sync_view(&mut self) -> Result<View, String> {
        self.vault
            .database()
            .read(|cn| Ok(snapshot(cn, &self.owner)))
            .map_err(err)?
    }
    pub fn sync_pair_prepare(&mut self, valuation_id: &str) -> Result<Initialization, String> {
        self.sync_writable()?;
        self.vault.database().read(|cn|Ok((||{if let Some(i)=init(cn)?{if i.config.owner!=self.owner{return Err("身份错误".into())}return Ok(i)}let(catalog,entity):(String,String)=cn.query_row("SELECT catalog,entity FROM valuation_facts WHERE id=?1 AND owner=?2 AND kind='publication'",params![valuation_id,&self.owner],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;let scope=nanfeng_core::research::ResearchScope{owner:self.owner.clone(),catalog,entity};let v=crate::valuation::validated_facts(cn,&scope).map_err(err)?;let p=v.iter().find_map(|f|if let nanfeng_core::valuation::ValuationFact::Publication(p)=f{(p.id==valuation_id).then_some(p)}else{None}).ok_or("版本缺失")?;let(r,_)=crate::research::validated_snapshot(cn,&scope).map_err(err)?;let t=r.iter().find_map(|f|if let ResearchFact::Publication(t)=f{(t.id==p.frozen_candidate.thesis.id).then_some(t)}else{None}).ok_or("研究版本缺失")?;let source=Source{research_id:t.id.clone(),fingerprint:fingerprint(t),title:t.frozen_candidate.title.clone(),body:t.frozen_candidate.body.clone()};let mut key=Zeroizing::new(vec![0;32]);getrandom::fill(&mut key).map_err(err)?;Ok(Initialization{config:Config{owner:self.owner.clone(),group:id()?,device:id()?,peer:id()?,source},key})})())).map_err(err)?
    }
    pub fn sync_initialize(&mut self, i: &Initialization) -> Result<(), String> {
        self.sync_writable()?;
        if i.config.owner != self.owner {
            return Err("初始化身份不一致".into());
        }
        write(self.vault.database(), |tx| {
            if let Some(old) = init(tx)? {
                if old.config != i.config || *old.key != *i.key {
                    return Err("配对配置冲突".to_string());
                }
                return Ok(());
            }
            tx.execute(
                "INSERT INTO local_sync_config VALUES(1,?1,?2,?3,?4,?5,?6)",
                params![
                    i.config.owner,
                    i.config.group,
                    i.config.device,
                    i.config.peer,
                    serde_json::to_vec(&i.config.source).map_err(err)?,
                    &*i.key
                ],
            )
            .map_err(err)?;
            Ok(())
        })
    }
    pub fn sync_edit_prepare(
        &mut self,
        object: Option<String>,
        text: Option<String>,
        resolve: bool,
        now: i64,
    ) -> Result<Operation, String> {
        self.sync_writable()?;
        let v = self.sync_view()?;
        let c = v.config.ok_or("未配对")?;
        let o = domain::edit(
            &v.operations,
            Operation {
                id: id()?,
                owner: c.owner.clone(),
                group: c.group.clone(),
                device: c.device.clone(),
                sequence: v
                    .operations
                    .iter()
                    .filter(|o| o.device == c.device)
                    .map(|o| o.sequence)
                    .max()
                    .unwrap_or(0)
                    + 1,
                object: object.unwrap_or(id()?),
                parents: vec![],
                source: c.source.clone(),
                text,
                created_ms: now,
            },
            resolve,
        )?;
        domain::append(
            &mut v.operations.clone(),
            &o,
            &c.owner,
            &c.group,
            &[c.device, c.peer],
            &c.source,
        )?;
        Ok(o)
    }
    pub fn sync_edit_confirm(&mut self, o: &Operation, expected: &str) -> Result<(), String> {
        self.sync_writable()?;
        write(self.vault.database(), |tx| {
            let v = snapshot(tx, &self.owner)?;
            if v.operations.contains(o) {
                return Ok(());
            }
            if v.fingerprint != expected {
                return Err("批注预览已过期".to_string());
            }
            let i = init(tx)?.ok_or("未配对")?;
            if o.device != i.config.device {
                return Err("本地操作设备不一致".into());
            }
            let mut h = v.operations;
            domain::append(
                &mut h,
                o,
                &self.owner,
                &i.config.group,
                &[i.config.device.clone(), i.config.peer.clone()],
                &i.config.source,
            )?;
            let e = seal(&i.config, &i.key, o)?;
            tx.execute(
                "INSERT INTO local_sync_ops(id,operation_json,envelope_json) VALUES(?1,?2,?3)",
                params![
                    o.id,
                    serde_json::to_vec(o).map_err(err)?,
                    serde_json::to_vec(&e).map_err(err)?
                ],
            )
            .map_err(err)?;
            Ok(())
        })
    }
    pub fn sync_outbox(&mut self) -> Result<Vec<Envelope>, String> {
        let v = self.sync_view()?;
        let c = v.config.ok_or("未配对")?;
        self.vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let rows = cn
                        .prepare("SELECT envelope_json FROM local_sync_ops ORDER BY seq")
                        .map_err(err)?
                        .query_map([], |r| r.get::<_, Vec<u8>>(0))
                        .map_err(err)?
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(err)?;
                    rows.into_iter()
                        .map(|b| serde_json::from_slice::<Envelope>(&b).map_err(err))
                        .filter(|r| r.as_ref().map_or(true, |e| e.device == c.device))
                        .collect()
                })())
            })
            .map_err(err)?
    }
    pub fn sync_receive_preview(
        &mut self,
        packets: &[Packet],
        relay_end: u64,
    ) -> Result<View, String> {
        self.sync_writable()?;
        self.vault
            .database()
            .read(|cn| Ok(receive_projection(cn, &self.owner, packets, relay_end)))
            .map_err(err)?
    }
    pub fn sync_receive_confirm(
        &mut self,
        packets: &[Packet],
        relay_end: u64,
        expected: &str,
    ) -> Result<(), String> {
        self.sync_writable()?;
        write(self.vault.database(), |tx| {
            let old = snapshot(tx, &self.owner)?;
            if old.fingerprint != expected {
                return Err("同步预览已过期".to_string());
            }
            let v = receive_projection(tx, &self.owner, packets, relay_end)?;
            for p in packets {
                if !old.operations.iter().any(|o| o.id == p.envelope.operation) {
                    let i = init(tx)?.ok_or("未配对")?;
                    let o = unseal(&i.config, &i.key, &p.envelope)?;
                    tx.execute("INSERT OR IGNORE INTO local_sync_ops(id,operation_json,envelope_json) VALUES(?1,?2,?3)",params![o.id,serde_json::to_vec(&o).map_err(err)?,serde_json::to_vec(&p.envelope).map_err(err)?]).map_err(err)?;
                }
            }
            tx.execute(
                "UPDATE local_sync_cursor SET position=?1 WHERE singleton=1",
                [v.cursor as i64],
            )
            .map_err(err)?;
            Ok(())
        })
    }
    pub fn sync_reset_cursor(&mut self, expected: &str) -> Result<(), String> {
        self.sync_writable()?;
        write(self.vault.database(), |tx| {
            if snapshot(tx, &self.owner)?.fingerprint != expected {
                return Err("游标预览已过期".to_string());
            }
            tx.execute(
                "UPDATE local_sync_cursor SET position=0 WHERE singleton=1",
                [],
            )
            .map_err(err)?;
            Ok(())
        })
    }
}
fn receive_projection(
    cn: &Connection,
    owner: &str,
    packets: &[Packet],
    relay_end: u64,
) -> Result<View, String> {
    let mut v = snapshot(cn, owner)?;
    if v.cursor > relay_end {
        return Err("relay游标倒退/丢失，本地数据保留".into());
    }
    let i = init(cn)?.ok_or("未配对")?;
    for p in packets {
        let o = unseal(&i.config, &i.key, &p.envelope)?;
        if p.position <= v.cursor {
            if !v.operations.contains(&o) {
                return Err("旧游标包内容冲突".into());
            }
            continue;
        }
        if p.position != v.cursor + 1 {
            return Err("relay序号缺口或乱序，游标未前进".into());
        }
        domain::append(
            &mut v.operations,
            &o,
            owner,
            &i.config.group,
            &[i.config.device.clone(), i.config.peer.clone()],
            &i.config.source,
        )?;
        v.cursor = p.position;
    }
    v.notes = domain::notes(&v.operations);
    v.fingerprint = fingerprint(&(&v.config, &v.operations, v.cursor));
    Ok(v)
}
// Only ciphertext is accepted by this local relay file boundary.
pub fn relay_read(path: &std::path::Path) -> Result<Vec<Packet>, String> {
    if !path.exists() {
        return Ok(vec![]);
    }
    let b = std::fs::read(path).map_err(|_| "本地relay读取失败".to_string())?;
    if b.len() > 8 * 1024 * 1024 {
        return Err("relay包超限".into());
    }
    serde_json::from_slice(&b).map_err(|_| "relay损坏，本地仍可编辑".into())
}
pub fn relay_push(path: &std::path::Path, envelopes: &[Envelope]) -> Result<(), String> {
    let mut all = relay_read(path)?;
    for e in envelopes {
        if let Some(p) = all.iter().find(|p| p.envelope.operation == e.operation) {
            if p.envelope != *e {
                return Err("relay操作ID冲突".into());
            }
        } else {
            all.push(Packet {
                position: all.len() as u64 + 1,
                envelope: e.clone(),
            })
        }
    }
    let parent = path.parent().ok_or("relay路径无效")?;
    std::fs::create_dir_all(parent).map_err(err)?;
    use std::io::Write;
    let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(err)?;
    tmp.write_all(&serde_json::to_vec(&all).map_err(err)?)
        .map_err(err)?;
    tmp.as_file().sync_all().map_err(err)?;
    tmp.persist(path)
        .map_err(|_| "relay保存失败，本地发件箱保留".to_string())?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
enum WriteError {
    #[error(transparent)]
    Vault(#[from] crate::vault::VaultError),
    #[error("{0}")]
    Domain(String),
}
fn write<T>(
    db: &mut EncryptedDatabase,
    f: impl FnOnce(&rusqlite::Transaction<'_>) -> Result<T, String>,
) -> Result<T, String> {
    db.write_domain(|tx| f(tx).map_err(WriteError::Domain))
        .map_err(err)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrong_key_and_authenticated_header_are_rejected() {
        let c = Config {
            owner: "11111111111111111111111111111111".into(),
            group: "22222222222222222222222222222222".into(),
            device: "33333333333333333333333333333333".into(),
            peer: "44444444444444444444444444444444".into(),
            source: Source {
                research_id: "55555555555555555555555555555555".into(),
                fingerprint: "f".repeat(64),
                title: "synthetic".into(),
                body: "public reference".into(),
            },
        };
        let o = Operation {
            id: "66666666666666666666666666666666".into(),
            owner: c.owner.clone(),
            group: c.group.clone(),
            device: c.device.clone(),
            sequence: 1,
            object: "77777777777777777777777777777777".into(),
            parents: vec![],
            source: c.source.clone(),
            text: Some("secret annotation".into()),
            created_ms: 1,
        };
        let key = [7u8; 32];
        let e = seal(&c, &key, &o).unwrap();
        assert_eq!(unseal(&c, &key, &e).unwrap(), o);
        assert!(unseal(&c, &[8; 32], &e).is_err());
        let mut forged = e.clone();
        forged.sequence = 2;
        assert!(unseal(&c, &key, &forged).is_err());
        let mut forged = e;
        forged.ciphertext[0] ^= 1;
        assert!(unseal(&c, &key, &forged).is_err());
    }
}
