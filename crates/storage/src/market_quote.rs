//! Identity route to the existing market-intake snapshot owner.
use crate::{credentials::KeyRepository, ledger_workflow::Ledger};
use nanfeng_core::market_intake::{ConfirmMarket, MarketView};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_ids: Option<Vec<String>>,
    pub listing: String,
    pub target_ms: i64,
    pub known_ms: i64,
    pub offset: i16,
    pub max_age_ms: i64,
    #[serde(default)]
    pub quote_action_basis: nanfeng_core::market_intake::QuoteActionBasis,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preview {
    pub token: String,
    pub prepared_ms: i64,
    pub prefix: [i64; 2],
    pub command: Box<ConfirmMarket>,
    pub view: Box<MarketView>,
    pub inventory: Inventory,
}
fn clock(prepared: i64, now: i64) -> Result<(), String> {
    if prepared < 0 || now < prepared || now > 253402300799999 || now - prepared > 300000 {
        Err("行情快照预览时点无效或已过期".into())
    } else {
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceOption {
    pub id: String,
    pub source: String,
    pub kind: String,
    pub received_ms: i64,
    pub effective_ms: Option<i64>,
    pub offset: i16,
    pub market_date: String,
    pub excluded: bool,
    pub issues: Vec<String>,
    pub raw_sha256: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inventory {
    pub listing: String,
    pub currency: String,
    pub known_ms: i64,
    pub total: usize,
    pub items: Vec<SourceOption>,
    pub truncated: bool,
    pub next_after: Option<String>,
}
impl<K: KeyRepository> Ledger<K> {
    pub fn market_quote_inputs(
        &mut self,
        listing: &str,
        known_ms: i64,
        now: i64,
    ) -> Result<Inventory, String> {
        self.market_quote_inputs_page(listing, known_ms, None, now)
    }
    pub fn market_quote_inputs_page(
        &mut self,
        listing: &str,
        known_ms: i64,
        after: Option<&str>,
        now: i64,
    ) -> Result<Inventory, String> {
        if after.is_some_and(|v| !nanfeng_core::identity::valid_id(v)) {
            return Err("报价来源分页游标无效".into());
        }
        if known_ms < 0 || known_ms > now || now > 253402300799999 {
            return Err("报价来源知识截止无效".into());
        }
        let (s, revision) = self.terminal_security(listing)?;
        let q = nanfeng_core::market_intake::MarketQuery {
            input_ids: None,
            owner: self.owner.clone(),
            catalog: s.catalog,
            listing: s.listing.clone(),
            listing_revision: revision,
            currency: s.currency.clone(),
            kind: nanfeng_core::market_intake::DataKind::Quote,
            target_ms: known_ms,
            known_at_ms: known_ms,
            timezone: s.timezone,
            utc_offset_minutes: 0,
            market_date: nanfeng_core::market_sessions::market_date_at(known_ms, 0)
                .map_err(|e| e.to_string())?,
            max_age_ms: 0,
        };
        let page =
            crate::market_intake::reviewed_inputs_page(self.vault.database(), &q, after, 256)
                .map_err(|e| e.to_string())?;
        let items: Vec<_> = page
            .items
            .into_iter()
            .map(|r| {
                let effective_ms = match &r.input.observation {
                    Some(nanfeng_core::market_intake::Observation::Quote(v)) => {
                        Some(v.effective_ms)
                    }
                    Some(nanfeng_core::market_intake::Observation::Session(v)) => {
                        Some(v.effective_ms)
                    }
                    _ => None,
                };
                SourceOption {
                    id: r.input.request.id,
                    source: r.input.request.source.name,
                    kind: if r.input.request.source.kind
                        == nanfeng_core::market_intake::DataKind::Quote
                    {
                        "quote"
                    } else {
                        "session"
                    }
                    .into(),
                    received_ms: r.input.request.received_ms,
                    effective_ms,
                    offset: r.input.request.utc_offset_minutes,
                    market_date: r.input.request.market_date,
                    excluded: r.excluded,
                    issues: r.input.issues,
                    raw_sha256: r.input.raw_sha256,
                }
            })
            .collect();
        let total = page.total;
        let truncated = page.has_more;
        let next_after = if truncated {
            items.last().map(|r| r.id.clone())
        } else {
            None
        };
        Ok(Inventory {
            listing: s.listing,
            currency: s.currency,
            known_ms,
            total,
            items,
            truncated,
            next_after,
        })
    }
    pub fn prepare_market_quote(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        clock(now, now)?;
        if draft.known_ms > now
            || draft.target_ms > draft.known_ms
            || !nanfeng_core::market_intake::valid_confirmation_reason(&draft.reason)
        {
            return Err("行情目标、知识截止或理由无效；理由须为不超过128个UTF-8字节的单行正文，且无首尾空白".into());
        }
        let inventory = self.market_quote_inputs(&draft.listing, draft.known_ms, now)?;
        let input_ids = if let Some(mut ids) = draft.input_ids.clone() {
            ids.sort();
            if ids.is_empty() || ids.windows(2).any(|w| w[0] == w[1]) {
                return Err("本次来源集合为空或重复".into());
            }
            Some(ids)
        } else {
            None
        };
        let (s, revision) = self.terminal_security(&draft.listing)?;
        let query = nanfeng_core::market_intake::MarketQuery {
            input_ids,
            owner: self.owner.clone(),
            catalog: s.catalog,
            listing: s.listing,
            listing_revision: revision,
            currency: s.currency,
            kind: nanfeng_core::market_intake::DataKind::Quote,
            target_ms: draft.target_ms,
            known_at_ms: draft.known_ms,
            timezone: s.timezone,
            utc_offset_minutes: draft.offset,
            market_date: nanfeng_core::market_sessions::market_date_at(
                draft.target_ms,
                draft.offset,
            )
            .map_err(|e| e.to_string())?,
            max_age_ms: draft.max_age_ms,
        };
        let view = Box::new(
            crate::market_intake::inspect(self.vault.database(), &query)
                .map_err(|e| e.to_string())?,
        );
        let token = crate::credentials::KeyId::generate()
            .map_err(|e| e.to_string())?
            .to_string();
        let command = Box::new(ConfirmMarket {
            id: token.clone(),
            query,
            expected_fingerprint: view.input_fingerprint.clone(),
            confirmed_by: self.owner.clone(),
            confirmed_ms: now,
            quote_action_basis: draft.quote_action_basis,
            reason: draft.reason,
        });
        let prefix = self
            .vault
            .database()
            .read(crate::market_intake::current_prefix)
            .map_err(|e| e.to_string())?;
        Ok(Preview {
            token,
            prepared_ms: now,
            prefix,
            command,
            view,
            inventory,
        })
    }
    pub fn finish_market_quote(
        &mut self,
        p: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<Option<nanfeng_core::market_intake::MarketSnapshot>, String> {
        self.financial_writable()?;
        clock(p.prepared_ms, now)?;
        if p.command.query.owner != self.owner
            || p.command.confirmed_by != self.owner
            || p.command.id != p.token
            || p.command.query.known_at_ms > p.prepared_ms
            || p.command.query.kind != nanfeng_core::market_intake::DataKind::Quote
        {
            return Err("行情快照身份或查询绑定错误".into());
        }
        if !publish {
            return Ok(None);
        }
        let current = crate::market_intake::inspect(self.vault.database(), &p.command.query)
            .map_err(|e| e.to_string())?;
        if serde_json::to_vec(&current).map_err(|e| e.to_string())?
            != serde_json::to_vec(&p.view).map_err(|e| e.to_string())?
        {
            return Err("行情预览来源已变化".into());
        }
        if current.blocked
            || current.value.is_none()
            || !matches!(
                current.quality,
                nanfeng_core::market_intake::Quality::DeclaredOfficialRealtime
                    | nanfeng_core::market_intake::Quality::DeclaredOfficialDelayed
                    | nanfeng_core::market_intake::Quality::Estimate
                    | nanfeng_core::market_intake::Quality::LastKnown
            )
        {
            return Err("当前行情质量不可确认成可用报价快照".into());
        }
        let mut command = (*p.command).clone();
        command.confirmed_ms = now;
        crate::market_intake::confirm_snapshot_guarded(
            self.vault.database(),
            &command,
            &nanfeng_core::market_intake::MarketActor::Human {
                user_id: self.owner.clone(),
            },
            p.prefix,
        )
        .map(Some)
        .map_err(|e| e.to_string())
    }
    pub fn market_quote_snapshot(
        &mut self,
        id: &str,
    ) -> Result<nanfeng_core::market_intake::MarketSnapshot, String> {
        let s = load_owned_snapshot(self.vault.database(), &self.owner, id)?;
        if !self.securities()?.iter().any(|x| {
            x.catalog == s.command.query.catalog
                && x.listing == s.command.query.listing
                && x.instrument == s.view.instrument.id
        }) {
            return Err("行情快照证券不属于当前工作区".into());
        }
        Ok(s)
    }
    pub fn find_market_quote_snapshot(
        &mut self,
        id: &str,
    ) -> Result<Option<nanfeng_core::market_intake::MarketSnapshot>, String> {
        let found = crate::market_intake::find_snapshot(self.vault.database(), id)
            .map_err(|error| error.to_string())?;
        // A present row must pass the same ownership, kind and identity checks as ordinary reads.
        found.map(|_| self.market_quote_snapshot(id)).transpose()
    }
}

pub(crate) fn load_owned_snapshot(
    db: &crate::vault::EncryptedDatabase,
    owner: &str,
    id: &str,
) -> Result<nanfeng_core::market_intake::MarketSnapshot, String> {
    let s = crate::market_intake::load_snapshot(db, id).map_err(|e| e.to_string())?;
    if s.command.query.owner != owner
        || s.command.confirmed_by != owner
        || s.command.query.kind != nanfeng_core::market_intake::DataKind::Quote
    {
        return Err("行情快照不属于当前身份".into());
    }
    if ![
        crate::ledger_workflow::CATALOG,
        crate::ledger_workflow::USER_CATALOG,
    ]
    .contains(&s.command.query.catalog.as_str())
    {
        return Err("行情快照证券不属于当前工作区".into());
    }
    // load_snapshot replays this exact catalog/listing/instrument against the local identity book.
    Ok(s)
}

#[cfg(test)]
mod long_history_contract {
    use super::*;
    use crate::{
        credentials::{CredentialError, KeyId},
        identity_workspace::{ADAPTER, IdentityCache, Profile},
        vault::DatabaseKey,
    };
    use nanfeng_core::{
        auth::AuthenticatedSession,
        market_intake::{
            self, Coverage, DataKind, InputRequest, MarketFact, Permission, SourceContract,
        },
        research::bytes_hash,
        securities::InstrumentKind,
    };
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };

    #[derive(Default)]
    struct TestKeys(Mutex<HashMap<String, [u8; 32]>>);
    impl KeyRepository for TestKeys {
        fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            let mut keys = self.0.lock().unwrap();
            if keys.contains_key(&id.to_string()) {
                return Err(CredentialError::AlreadyExists);
            }
            let mut value = [0; 32];
            getrandom::fill(&mut value).unwrap();
            keys.insert(id.to_string(), value);
            Ok(DatabaseKey::from_bytes(value))
        }
        fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            self.0
                .lock()
                .unwrap()
                .get(&id.to_string())
                .copied()
                .map(DatabaseKey::from_bytes)
                .ok_or(CredentialError::Missing)
        }
    }
    fn profile() -> Profile {
        Profile {
            authority: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
            user_id: "11111111111111111111111111111111".into(),
            username: "fixture".into(),
            email: "fixture@example.test".into(),
            device_id: "dddddddddddddddddddddddddddddddd".into(),
            device_label: "test".into(),
            verified_ms: 100,
            expires_ms: 200,
        }
    }
    fn session(p: &Profile) -> AuthenticatedSession {
        AuthenticatedSession::new(
            p.user_id.clone(),
            ADAPTER.into(),
            p.device_id.clone(),
            p.verified_ms,
        )
        .unwrap()
    }

    #[test]
    fn explicit_selection_streams_65539_history_records_through_preview_confirmation_and_recovery()
    {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(TestKeys::default());
        let parent = root.path().join("finance");
        std::fs::create_dir(&parent).unwrap();
        let profile = profile();
        let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
        let grant = cache
            .save_verified(&profile, "fixture", &session(&profile))
            .unwrap();
        let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        let security = ledger
            .define_security(
                "LONG",
                "XNAS",
                "USD",
                "Long history",
                "fixture",
                InstrumentKind::Stock,
                "UTC",
                1,
                100,
            )
            .unwrap();
        let source = SourceContract {
            name: "long-history-fixture".into(),
            version: "1".into(),
            kind: DataKind::Quote,
            permission: Permission::LocalUseDeclared,
            allows_cache: true,
            allows_display: true,
            coverage: Coverage::Complete,
            from_ms: 1,
            to_ms: 100_000,
            delay_ms: Some(0),
        };
        let quote_raw = br#"{"kind":"quote","effective_ms":150,"price":"120","status":"official_realtime","interval":"tick"}"#;
        let session_raw = br#"{"kind":"session","effective_ms":150,"status":"trading"}"#;
        let chosen: Vec<String> = (0..2).map(|n| format!("f{:031x}", n)).collect();
        let owner = ledger.owner.clone();
        let catalog = security.catalog.clone();
        let instrument = security.instrument.clone();
        let listing = security.listing.clone();
        ledger.vault.database().write_domain::<_, crate::vault::VaultError>(|tx| {
            let mut insert = tx.prepare("INSERT INTO market_intake_facts(id,owner,catalog,listing,listing_revision,kind,recorded_ms,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)")?;
            for n in 0..65_539usize {
                let id = format!("f{:031x}", n);
                let mut record_source = source.clone(); let raw: &[u8] = if n == 1 { record_source.kind = DataKind::Session; session_raw } else { quote_raw };
                let request = InputRequest { id:id.clone(), owner:owner.clone(), catalog:catalog.clone(), instrument:instrument.clone(), listing:listing.clone(), listing_revision:1, currency:"USD".into(), timezone:"UTC".into(), utc_offset_minutes:0, market_date:"1970-01-01".into(), received_ms:160+n as i64, source:record_source };
                let record = market_intake::ingest(&request, raw).map_err(|_| crate::vault::VaultError::InvalidVault)?;
                let fact = MarketFact::Input(Box::new(record)); let bytes = serde_json::to_vec(&fact).map_err(|_| crate::vault::VaultError::InvalidVault)?; let hash = bytes_hash(&bytes);
                insert.execute(rusqlite::params![id, owner, catalog, listing, 1u32, "input", 160+n as i64, bytes, hash])?;
            }
            Ok(())
        }).unwrap();
        let draft = Draft {
            input_ids: Some(chosen),
            listing: security.listing.clone(),
            target_ms: 70_000,
            known_ms: 70_000,
            offset: 0,
            max_age_ms: 100_000,
            quote_action_basis: Default::default(),
            reason: "streamed explicit source selection".into(),
        };
        let preview = ledger.prepare_market_quote(draft, 70_000).unwrap();
        assert_eq!(
            preview.view.version,
            "local-market-intake-v3-explicit-source-proof"
        );
        assert_eq!(preview.view.records.len(), 2);
        assert_eq!(
            preview.view.unselected_input_proof.as_ref().unwrap().count,
            65_537
        );
        let snapshot = ledger
            .finish_market_quote(&preview, true, 70_001)
            .unwrap()
            .unwrap();
        let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
        let code = ledger.reveal_recovery(&backup.id).unwrap();
        let backup_bytes = std::fs::read(backup.package_path).unwrap();
        let (pending, recovery) = crate::financial_recovery::prepare(
            &root.path().join("recovered"),
            &grant,
            &backup_bytes,
            &code,
            70_002,
        )
        .unwrap();
        let (mut restored, _) = pending
            .confirm(&recovery.token, &grant, keys, 70_003)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(
                &restored
                    .market_quote_snapshot(&snapshot.command.id)
                    .unwrap()
            )
            .unwrap(),
            serde_json::to_vec(&snapshot).unwrap()
        );
    }
}
