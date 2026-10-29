//! Native identity boundary for a physical local peer; no background service.
use super::*;
use nanfeng_core::{research::fingerprint, sync_notes::Operation};
use nanfeng_storage::{
    identity_workspace::LocalGrant, ledger_workflow::Ledger, sync_notes as store,
};
use serde_json::json;
use std::path::PathBuf;
pub(super) struct Pending {
    token: String,
    at: i64,
    local: String,
    peer: Option<String>,
    relay: String,
    action: Action,
}
enum Action {
    Pair(store::Initialization),
    Edit(String, Operation),
    Push(String, Vec<store::Envelope>, bool),
    Pull(String, Vec<store::Packet>, u64),
    Reset(String),
    BackupPeer,
}
impl<K: KeyRepository> Runtime<K> {
    fn sync_paths(&self, group: &str) -> (PathBuf, PathBuf) {
        let base = self.finance_root.join("local-sync-peers").join(group);
        let relay = self
            .finance_root
            .join("local-sync-relay")
            .join(format!("{group}.json"));
        (base, relay)
    }
    fn sync_state(
        &mut self,
        grant: &LocalGrant,
    ) -> Result<
        (
            store::View,
            Option<Ledger<K>>,
            Option<store::View>,
            Vec<store::Packet>,
            Option<String>,
        ),
        String,
    > {
        let a = self.finance.as_mut().ok_or("未打开工作区")?.sync_view()?;
        if self.finance_workspace.is_some() {
            return Ok((a, None, None, vec![], None));
        }
        let Some(c) = &a.config else {
            return Ok((a, None, None, vec![], None));
        };
        let (base, relay) = self.sync_paths(&c.group);
        let mut peer = if base.join(self.key.as_ref().ok_or("身份未解锁")?).exists() {
            Some(Ledger::open_identity(&base, self.keys.clone(), grant)?)
        } else {
            None
        };
        let b = peer.as_mut().map(|p| p.sync_view()).transpose()?;
        if let Some(b) = &b {
            if let Some(pc) = &b.config {
                if pc.owner != c.owner
                    || pc.group != c.group
                    || pc.peer != c.device
                    || pc.device != c.peer
                {
                    return Err("物理对端绑定冲突".into());
                }
            }
        }
        let (packets, relay_error) = match store::relay_read(&relay) {
            Ok(v) => (v, None),
            Err(e) => (vec![], Some(e)),
        };
        Ok((a, peer, b, packets, relay_error))
    }
    pub(super) fn handle_sync_operation(
        &mut self,
        op: &crate::ledger::Request,
        grant: &LocalGrant,
        now: i64,
    ) -> Result<bool, String> {
        if !matches!(
            op,
            crate::ledger::Request::SyncView
                | crate::ledger::Request::SyncPrepare { .. }
                | crate::ledger::Request::SyncConfirm { .. }
        ) {
            return Ok(false);
        }
        let mut extra = None;
        let mut public = None;
        match op {
            crate::ledger::Request::SyncPrepare { command } => {
                self.sync_pending = None;
                let (a, mut peer, b, packets, relay_error) = self.sync_state(grant)?;
                let target = |t: &str| -> Result<(), String> {
                    if t == "a" || t == "b" {
                        Ok(())
                    } else {
                        Err("明确选择A或B物理端点".into())
                    }
                };
                let action = match command.as_ref() {
                    store::Command::Pair { valuation_id } => Action::Pair(
                        self.finance
                            .as_mut()
                            .unwrap()
                            .sync_pair_prepare(valuation_id)?,
                    ),
                    store::Command::Edit {
                        target: t,
                        object,
                        text,
                        resolve_conflict,
                    } => {
                        target(t)?;
                        let l = if t == "a" {
                            self.finance.as_mut().unwrap()
                        } else {
                            peer.as_mut().ok_or("B副本未配对")?
                        };
                        Action::Edit(
                            t.clone(),
                            l.sync_edit_prepare(
                                object.clone(),
                                text.clone(),
                                *resolve_conflict,
                                now,
                            )?,
                        )
                    }
                    store::Command::Push { target: t, offline } => {
                        target(t)?;
                        let l = if t == "a" {
                            self.finance.as_mut().unwrap()
                        } else {
                            peer.as_mut().ok_or("B副本未配对")?
                        };
                        Action::Push(t.clone(), l.sync_outbox()?, *offline)
                    }
                    store::Command::Pull { target: t, fault } => {
                        target(t)?;
                        if let Some(e) = &relay_error {
                            return Err(e.clone());
                        }
                        let l = if t == "a" {
                            self.finance.as_mut().unwrap()
                        } else {
                            peer.as_mut().ok_or("B副本未配对")?
                        };
                        let mut incoming = packets.clone();
                        let mut end = packets.len() as u64;
                        match fault.as_str() {
                            "none" => {}
                            "duplicate" => {
                                if let Some(p) = incoming.first().cloned() {
                                    incoming.insert(1, p)
                                }
                            }
                            "reorder" => incoming.reverse(),
                            "corrupt" => {
                                if let Some(p) = incoming.last_mut() {
                                    p.envelope.tag[0] ^= 1
                                }
                            }
                            "lost_relay" => {
                                incoming.clear();
                                end = 0
                            }
                            "offline" => {
                                return Err("本地模拟网络失败；两端批注和发件箱保留".into());
                            }
                            _ => return Err("故障类型无效".into()),
                        }
                        let projection = l.sync_receive_preview(&incoming, end)?;
                        extra = Some(json!({"prospective":projection}));
                        Action::Pull(t.clone(), incoming, end)
                    }
                    store::Command::ResetCursor { target: t } => {
                        target(t)?;
                        Action::Reset(t.clone())
                    }
                    store::Command::BackupPeer => {
                        if peer.is_none() {
                            return Err("B副本未配对".into());
                        }
                        Action::BackupPeer
                    }
                };
                let summary = match &action {
                    Action::Pair(i) => {
                        json!({"configuration":i.config,"second_physical_vault":self.sync_paths(&i.config.group).0,"key":"仅端点加密存储，不显示"})
                    }
                    Action::Edit(t, o) => {
                        json!({"target":t,"operation":o,"prior":if t=="a"{Some(&a)}else{b.as_ref()}})
                    }
                    Action::Push(t, v, offline) => {
                        json!({"target":t,"encrypted_packets":v.len(),"simulated_offline":offline})
                    }
                    Action::Pull(t, _, _) => json!({"target":t,"projection":extra.take()}),
                    Action::Reset(t) => {
                        json!({"target":t,"effect":"仅游标归零，保留全部操作和墓碑；随后幂等重放"})
                    }
                    Action::BackupPeer => {
                        json!({"effect":"备份B到独立加密包并在新目录恢复只读审阅，不替换A/B"})
                    }
                };
                let token = nanfeng_storage::credentials::KeyId::generate()
                    .map_err(|e| e.to_string())?
                    .to_string();
                public = Some(
                    json!({"token":token,"command":command,"summary":summary,"prepared_ms":now}),
                );
                self.sync_pending = Some(Box::new(Pending {
                    token,
                    at: now,
                    local: a.fingerprint,
                    peer: b.map(|v| v.fingerprint),
                    relay: fingerprint(&(&packets, &relay_error)),
                    action,
                }));
            }
            crate::ledger::Request::SyncConfirm {
                token,
                publish,
                confirmed,
            } => {
                let pending = self.sync_pending.take().ok_or("请重新预览同步动作")?;
                if pending.token != *token || now < pending.at || now - pending.at > 300000 {
                    return Err("同步token错误或过期".into());
                }
                if *publish {
                    if !confirmed {
                        return Err("请独立勾选审阅同步动作".into());
                    }
                    let (a, mut peer, b, packets, relay_error) = self.sync_state(grant)?;
                    if a.fingerprint != pending.local
                        || b.as_ref().map(|v| v.fingerprint.clone()) != pending.peer
                        || fingerprint(&(&packets, &relay_error)) != pending.relay
                    {
                        return Err("同步来源/副本/relay已变化，请重新预览".into());
                    }
                    match pending.action {
                        Action::Pair(i) => {
                            let (base, _) = self.sync_paths(&i.config.group);
                            std::fs::create_dir_all(&base).map_err(|_| "创建本地对端目录失败")?;
                            self.finance.as_mut().unwrap().sync_initialize(&i)?;
                            if let Some(b) = peer.as_mut() {
                                b.sync_initialize(&i.peer())?;
                            } else {
                                let mut b = Ledger::open_identity(&base, self.keys.clone(), grant)?;
                                b.sync_initialize(&i.peer())?;
                            }
                        }
                        Action::Edit(t, o) => {
                            let (l, fp) = if t == "a" {
                                (self.finance.as_deref_mut().unwrap(), a.fingerprint)
                            } else {
                                (
                                    peer.as_mut().ok_or("B未配对")?,
                                    b.ok_or("B未配对")?.fingerprint,
                                )
                            };
                            l.sync_edit_confirm(&o, &fp)?;
                        }
                        Action::Push(_, v, offline) => {
                            if offline {
                                return Err("本地模拟relay发送失败，原发件箱保留".into());
                            }
                            let (_, path) = self.sync_paths(&a.config.ok_or("未配对")?.group);
                            store::relay_push(&path, &v)?;
                        }
                        Action::Pull(t, v, end) => {
                            let (l, fp) = if t == "a" {
                                (self.finance.as_deref_mut().unwrap(), a.fingerprint)
                            } else {
                                (
                                    peer.as_mut().ok_or("B未配对")?,
                                    b.ok_or("B未配对")?.fingerprint,
                                )
                            };
                            l.sync_receive_confirm(&v, end, &fp)?;
                        }
                        Action::Reset(t) => {
                            let (l, fp) = if t == "a" {
                                (self.finance.as_deref_mut().unwrap(), a.fingerprint)
                            } else {
                                (
                                    peer.as_mut().ok_or("B未配对")?,
                                    b.ok_or("B未配对")?.fingerprint,
                                )
                            };
                            l.sync_reset_cursor(&fp)?;
                        }
                        Action::BackupPeer => {
                            let b = peer.as_mut().ok_or("B未配对")?;
                            let before = b.sync_view()?;
                            let backup =
                                b.backup_finance(&self.finance_root.join("sync-peer-backups"))?;
                            let code = zeroize::Zeroizing::new(b.reveal_recovery(&backup.id)?);
                            let (p, pv) = nanfeng_storage::financial_recovery::prepare(
                                &self.finance_root.join("sync-peer-recovered"),
                                grant,
                                &std::fs::read(&backup.package_path).map_err(|_| "备份读取失败")?,
                                &code,
                                now,
                            )?;
                            let (mut restored, workspace) =
                                p.confirm(&pv.token, grant, self.keys.clone(), now)?;
                            let after = restored.sync_view()?;
                            if before.notes != after.notes {
                                return Err("B恢复批注不一致".into());
                            }
                            extra = Some(
                                json!({"peer_backup":backup,"recovered":workspace,"readonly_review":after}),
                            );
                        }
                    }
                }
            }
            _ => {}
        }
        let (a, _peer, b, packets, relay_error) = self.sync_state(grant)?;
        let mut response = self.current_finance_response(now)?;
        response.sync_view = Some(
            json!({"a":a,"b":b,"relay_packets":packets.len(),"relay_error":relay_error,"readonly":self.finance_workspace.is_some(),"backup_review":extra}),
        );
        response.sync_preview = public;
        self.finance_result = Some(Box::new(response));
        Ok(true)
    }
}
