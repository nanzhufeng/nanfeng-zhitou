//! Preview-confirm workflow for versioned symbol and listing identity changes.
//! This module never writes trades, cash, positions, or company-action application facts.
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::{Ledger, SOURCE, SecurityInfo, USER_CATALOG},
    securities,
};
use nanfeng_core::securities::{IdentityBook, IdentityEvidence, ListingVersion, SymbolPeriod};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct History {
    pub owner: String,
    pub listing: String,
    pub instrument: nanfeng_core::securities::Instrument,
    pub versions: Vec<ListingVersion>,
    pub evidence: Vec<IdentityEvidence>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Symbol,
    Listing,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub listing: String,
    pub expected_revision: u32,
    pub symbol: String,
    pub venue: String,
    pub currency: String,
    pub timezone: String,
    pub effective_ms: i64,
    pub evidence: String,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub owner: String,
    pub proof: String,
    pub publication_fingerprint: String,
    pub token: String,
    pub prepared_ms: i64,
    pub change: ChangeKind,
    pub before: SecurityInfo,
    pub after: SecurityInfo,
}

pub(crate) struct Pending {
    pub preview: Preview,
    evidence: IdentityEvidence,
    listings: Vec<ListingVersion>,
}

fn generated_id() -> Result<String, String> {
    KeyId::generate()
        .map(|value| value.to_string())
        .map_err(|error| error.to_string())
}

fn instrument_info(book: &IdentityBook, listing: &ListingVersion) -> Result<SecurityInfo, String> {
    let snapshot = book.snapshot();
    let instrument = snapshot
        .instruments
        .iter()
        .find(|value| value.id == listing.instrument)
        .ok_or("证券工具身份缺失")?;
    let period = listing.periods.last().ok_or("证券代码历史缺失")?;
    Ok(SecurityInfo {
        editable: listing.catalog == USER_CATALOG,
        catalog: listing.catalog.clone(),
        instrument: instrument.id.clone(),
        listing: listing.id.clone(),
        symbol: period.symbol.clone(),
        name: instrument.name.clone(),
        venue: listing.venue.clone(),
        currency: listing.currency.clone(),
        kind: instrument.kind,
        timezone: listing.timezone.clone(),
        from_ms: period.from_ms,
        revision: listing.revision,
    })
}

fn clean(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.trim() == value
        && value.len() <= max
        && !value.chars().any(char::is_control)
}
fn publication_fingerprint(evidence: &IdentityEvidence, listings: &[ListingVersion]) -> String {
    let mut ordered = listings.to_vec();
    ordered.sort_by(|a,b| (&a.id,a.revision).cmp(&(&b.id,b.revision)));
    nanfeng_core::research::fingerprint(&(evidence, ordered))
}

impl<K: KeyRepository> Ledger<K> {
    pub fn prepare_security_revision(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        self.discard_review_previews();
        if self.source_tag == SOURCE {
            return Err("工程入口不接收实际证券身份修订".into());
        }
        if !clean(&draft.listing, 256)
            || !clean(&draft.symbol, 64)
            || !draft.symbol.is_ascii()
            || !clean(&draft.venue, 4)
            || draft.venue.len() != 4
            || !draft
                .venue
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
            || !clean(&draft.currency, 3)
            || !clean(&draft.timezone, 128)
            || !clean(&draft.evidence, 65_536)
            || !clean(&draft.reason, 1_000)
        {
            return Err("证券代码、市场、币种、时区与变更依据必须完整".into());
        }
        let book = securities::read_book(self.vault.database(), USER_CATALOG)
            .map_err(|error| error.to_string())?;
        let current = book
            .current_listings()
            .find(|value| value.id == draft.listing)
            .cloned()
            .ok_or("证券上市身份不属于当前本人目录")?;
        let active = current.periods.last().ok_or("证券代码历史缺失")?;
        if current.revision != draft.expected_revision {
            return Err("证券身份版本已变化，请重新读取后预览".into());
        }
        if active.to_ms.is_some()
            || draft.effective_ms <= active.from_ms
            || draft.effective_ms > now
        {
            return Err("变更生效时点必须晚于当前代码起点且不晚于当前时间".into());
        }
        let listing_change = current.venue != draft.venue
            || current.currency != draft.currency
            || current.timezone != draft.timezone;
        if !listing_change && active.symbol == draft.symbol {
            return Err("证券代码和上市身份均未发生变化".into());
        }

        let proof = generated_id()?;
        let token = generated_id()?;
        let evidence = IdentityEvidence {
            catalog: USER_CATALOG.into(),
            id: proof.clone(),
            source: "human-security-identity-revision-v1".into(),
            record_key: format!("{}:{}", current.id, draft.effective_ms),
            source_version: "v1".into(),
            raw: draft.evidence.as_bytes().to_vec(),
            recorded_ms: now,
        };
        let before = instrument_info(&book, &current)?;
        let mut closed_periods = current.periods.clone();
        closed_periods.last_mut().ok_or("证券代码历史缺失")?.to_ms = Some(draft.effective_ms);
        let mut listings = vec![];
        let (change, after_listing) = if listing_change {
            listings.push(ListingVersion {
                revision: current.revision.checked_add(1).ok_or("证券身份版本已满")?,
                periods: closed_periods,
                evidence: proof.clone(),
                reason: draft.reason.clone(),
                recorded_ms: now,
                ..current.clone()
            });
            let next = ListingVersion {
                catalog: USER_CATALOG.into(),
                id: generated_id()?,
                instrument: current.instrument.clone(),
                venue: draft.venue,
                currency: draft.currency,
                timezone: draft.timezone,
                revision: 1,
                periods: vec![SymbolPeriod {
                    symbol: draft.symbol,
                    from_ms: draft.effective_ms,
                    to_ms: None,
                }],
                evidence: proof.clone(),
                reason: draft.reason,
                recorded_ms: now,
            };
            listings.push(next.clone());
            (ChangeKind::Listing, next)
        } else {
            closed_periods.push(SymbolPeriod {
                symbol: draft.symbol,
                from_ms: draft.effective_ms,
                to_ms: None,
            });
            let next = ListingVersion {
                revision: current.revision.checked_add(1).ok_or("证券身份版本已满")?,
                periods: closed_periods,
                evidence: proof.clone(),
                reason: draft.reason,
                recorded_ms: now,
                ..current.clone()
            };
            listings.push(next.clone());
            (ChangeKind::Symbol, next)
        };

        // Validate the complete proposed state in memory before exposing a preview.
        let mut validation = securities::read_book(self.vault.database(), USER_CATALOG)
            .map_err(|error| error.to_string())?;
        validation
            .add_evidence(evidence.clone())
            .map_err(|error| error.to_string())?;
        for listing in &listings {
            validation
                .put_listing(listing.clone())
                .map_err(|error| error.to_string())?;
        }
        let after = instrument_info(&validation, &after_listing)?;
        let preview = Preview {
            owner: self.owner.clone(),
            proof: proof.clone(),
            publication_fingerprint: publication_fingerprint(&evidence, &listings),
            token,
            prepared_ms: now,
            change,
            before,
            after,
        };
        self.pending_security_revision = Some(Box::new(Pending {
            preview: preview.clone(),
            evidence,
            listings,
        }));
        Ok(preview)
    }

    pub fn finish_security_revision(
        &mut self,
        token: &str,
        publish: bool,
        confirmed: bool,
        now: i64,
    ) -> Result<Vec<SecurityInfo>, String> {
        if !self.pending_security_revision.as_ref().is_some_and(|p| p.preview.token == token) {
            return Err("证券身份变更预览已取消或失效，请重新预览".into());
        }
        let pending = self
            .pending_security_revision
            .take()
            .ok_or("请重新预览证券身份变更")?;
        if pending.preview.token != token
            || now < pending.preview.prepared_ms
            || now - pending.preview.prepared_ms > 300_000
            || (publish && !confirmed)
        {
            return Err("证券身份变更预览标识、时效或明确确认无效".into());
        }
        if publish {
            self.financial_writable()?;
            self.vault
                .database()
                .write_domain(|transaction| {
                    securities::save_evidence_tx(transaction, pending.evidence)?;
                    for listing in pending.listings {
                        securities::save_listing_tx(transaction, listing)?;
                    }
                    Ok::<_, crate::events::JournalError>(())
                })
                .map_err(|error| error.to_string())?;
        }
        self.securities()
    }

    pub(crate) fn recover_security_revision(
        &mut self, token: &str, listing: &str, revision: u32, proof: &str,
    ) -> Result<Option<(SecurityInfo, String)>, String> {
        if self.pending_security_revision.as_ref().is_some_and(|p| p.preview.token == token) {
            let p = self.pending_security_revision.as_ref().unwrap();
            if p.preview.after.listing != listing || p.preview.after.revision != revision || p.preview.proof != proof {
                return Err("证券恢复身份与原预览不一致".into());
            }
            self.pending_security_revision = None;
        }
        let book = securities::read_book(self.vault.database(), USER_CATALOG)
            .map_err(|error| error.to_string())?;
        let snapshot = book.snapshot();
        let evidence = snapshot.evidence.iter().find(|value| value.id == proof);
        let versions: Vec<_> = snapshot.listing_versions.iter().filter(|value| value.evidence == proof).cloned().collect();
        match (book.listing_version(listing, revision), evidence) {
            (None, None) if versions.is_empty() => Ok(None),
            (Some(value), Some(evidence)) if value.evidence == proof =>
                Ok(Some((instrument_info(&book,value)?, publication_fingerprint(evidence,&versions)))),
            _ => Err("证券历史版本与原发布来源不完整或冲突".into()),
        }
    }

    pub fn security_history(&mut self, listing: &str) -> Result<History, String> {
        let book = securities::read_book(self.vault.database(), USER_CATALOG)
            .map_err(|error| error.to_string())?;
        let snapshot = book.snapshot();
        let selected = snapshot.listing_versions.iter().find(|v| v.id == listing)
            .ok_or("当前身份目录不存在该上市线")?;
        let instrument = snapshot.instruments.iter().find(|v| v.id == selected.instrument)
            .ok_or("证券工具来源缺失")?.clone();
        let versions: Vec<_> = snapshot.listing_versions.into_iter()
            .filter(|v| v.instrument == instrument.id).collect();
        if versions.len() > 256 { return Err("同一证券工具的完整上市历史超过256条，当前审阅入口无法读取；更换同工具上市线不会缩小历史".into()); }
        let mut ids: std::collections::BTreeSet<_> = versions.iter().map(|v| v.evidence.clone()).collect();
        ids.insert(instrument.evidence.clone());
        let evidence: Vec<_> = snapshot.evidence.into_iter().filter(|v| ids.contains(&v.id)).collect();
        if evidence.len() != ids.len() { return Err("证券历史发布来源不完整".into()); }
        Ok(History { owner: self.owner.clone(), listing: listing.into(), instrument, versions, evidence })
    }

    pub fn resolve_user_security(
        &mut self,
        venue: &str,
        currency: &str,
        symbol: &str,
        at: i64,
    ) -> Result<Option<SecurityInfo>, String> {
        let book = securities::read_book(self.vault.database(), USER_CATALOG)
            .map_err(|error| error.to_string())?;
        book.resolve_listing(venue, currency, symbol, at)
            .map_err(|error| error.to_string())?
            .map(|listing| instrument_info(&book, listing))
            .transpose()
    }
}
