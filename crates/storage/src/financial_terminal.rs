//! Identity-bound read model. Market evidence never invokes a financial command.
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::{Ledger, SecurityInfo, Snapshot},
    market_intake,
};
use nanfeng_core::{
    connector_capabilities::{ConnectorCapability, ConnectorKind, declared_capability},
    decimal::DecimalValue as D,
    market_intake::{
        DataKind, InputRequest, MarketQuery, MarketRecord, MarketView, SourceContract,
    },
    market_sessions::iana_market_date_at,
};
use serde::Serialize;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[derive(Serialize)]
pub struct Position {
    pub evidence: Vec<crate::market_review::ReviewedInput>,
    pub security: Option<SecurityInfo>,
    pub quantity: D,
    pub cost: D,
    pub market: Option<MarketView>,
    pub estimated_value: Option<D>,
    pub issue: Option<String>,
}
#[derive(Serialize)]
pub struct Terminal {
    pub ledger: Snapshot,
    pub positions: Vec<Position>,
    pub capabilities: Vec<ConnectorCapability>,
    pub official_account_value: Option<D>,
    pub valuation_kind: String,
}
impl<K: KeyRepository> Ledger<K> {
    pub fn review_market_input(
        &mut self,
        input_id: &str,
        raw_hash: &str,
        choice: crate::market_review::Choice,
        reason: String,
        now: i64,
    ) -> Result<crate::market_review::Preview, String> {
        let input = market_intake::load_input(self.vault.database(), input_id).map_err(err)?;
        if input.request.owner != self.owner || input.raw_sha256 != raw_hash {
            return Err("精确输入或身份不一致".into());
        }
        let decisions = self
            .vault
            .database()
            .read(|cn| crate::market_review::history(cn).map_err(|_| rusqlite::Error::InvalidQuery))
            .map_err(err)?;
        if reason.trim().is_empty() || reason.len() > 1000 {
            return Err("必须说明排除或保留原因".into());
        }
        let decision = crate::market_review::Decision {
            version: 1,
            id: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            input_id: input_id.into(),
            raw_sha256: raw_hash.into(),
            previous: decisions
                .iter()
                .rev()
                .find(|d| d.input_id == input_id)
                .map(|d| d.id.clone()),
            choice,
            reason,
            recorded_ms: now,
            confirmed_by: self.owner.clone(),
        };
        Ok(crate::market_review::Preview { decision, input })
    }
    pub fn confirm_market_review_granted(
        &mut self,
        decision: &crate::market_review::Decision,
        grant: &crate::identity_workspace::LocalGrant,
    ) -> Result<crate::market_review::Decision, String> {
        let p = grant.profile();
        let binding: (String, String) = self
            .vault
            .database()
            .read(|cn| {
                cn.query_row(
                    "SELECT authority,principal FROM financial_identity WHERE singleton=1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
            })
            .map_err(err)?;
        if binding != (p.authority.clone(), p.user_id.clone()) {
            return Err("审阅授权与财务库身份不一致".into());
        }
        self.confirm_market_review(
            decision,
            &nanfeng_core::market_intake::MarketActor::Human {
                user_id: p.user_id.clone(),
            },
        )
    }
    pub fn confirm_market_review(
        &mut self,
        decision: &crate::market_review::Decision,
        actor: &nanfeng_core::market_intake::MarketActor,
    ) -> Result<crate::market_review::Decision, String> {
        if decision.owner != self.owner {
            return Err("审阅身份不一致".into());
        }
        crate::market_review::append(self.vault.database(), decision, actor)
    }
    pub fn market_decision(&mut self, id: &str) -> Result<crate::market_review::Decision, String> {
        self.vault
            .database()
            .read(|cn| crate::market_review::history(cn).map_err(|_| rusqlite::Error::InvalidQuery))
            .map_err(err)?
            .into_iter()
            .find(|d| d.id == id && d.owner == self.owner)
            .ok_or("已提交决定不存在".into())
    }
    pub(crate) fn terminal_security(
        &mut self,
        listing: &str,
    ) -> Result<(SecurityInfo, u32), String> {
        let s = self
            .securities()?
            .into_iter()
            .find(|s| s.listing == listing)
            .ok_or("证券映射不存在")?;
        let revision = self
            .vault
            .database()
            .read(|c| {
                c.query_row(
                    "SELECT max(revision) FROM listing_versions WHERE catalog=?1 AND listing=?2",
                    rusqlite::params![s.catalog, s.listing],
                    |r| r.get(0),
                )
            })
            .map_err(err)?;
        Ok((s, revision))
    }
    pub fn archive_market_file(
        &mut self,
        listing: &str,
        offset: i16,
        market_date: String,
        source: SourceContract,
        raw: Vec<u8>,
        now: i64,
    ) -> Result<MarketRecord, String> {
        self.financial_writable()?;
        if !matches!(source.kind, DataKind::Quote | DataKind::Session) {
            return Err("当前终端只审阅价格和市场状态文件".into());
        }
        let (s, revision) = self.terminal_security(listing)?;
        let req = InputRequest {
            id: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            catalog: s.catalog,
            instrument: s.instrument,
            listing: s.listing,
            listing_revision: revision,
            currency: s.currency,
            timezone: s.timezone,
            utc_offset_minutes: offset,
            market_date,
            received_ms: now,
            source,
        };
        market_intake::archive_input(self.vault.database(), &req, &raw).map_err(err)
    }
    pub fn terminal(
        &mut self,
        account: &str,
        offset: i16,
        max_age: i64,
        now: i64,
    ) -> Result<Terminal, String> {
        if !(-840..=840).contains(&offset) || !(0..=86_400_000).contains(&max_age) {
            return Err("明确市场UTC偏移与0至24小时可用时长".into());
        }
        let snapshot = self.read(account, now)?;
        let securities = self.securities()?;
        let mut positions = vec![];
        for pos in &snapshot.view.positions {
            let quantity = pos
                .settled_quantity
                .checked_add_exact(pos.unsettled_quantity)
                .map_err(err)?;
            let mapped: Vec<_> = securities
                .iter()
                .filter(|s| {
                    s.instrument == pos.instrument
                        && s.catalog == pos.catalog
                        && s.currency == pos.currency
                })
                .collect();
            if mapped.len() != 1 {
                positions.push(Position {
                    evidence: vec![],
                    security: None,
                    quantity,
                    cost: pos.book_cost,
                    market: None,
                    estimated_value: None,
                    issue: Some("缺少唯一上市地映射，估值Unknown".into()),
                });
                continue;
            }
            let (s, revision) = self.terminal_security(&mapped[0].listing)?;
            let (market_date, market_offset) =
                iana_market_date_at(now, &s.timezone).map_err(err)?;
            let q = MarketQuery {
                input_ids: None,
                owner: self.owner.clone(),
                catalog: s.catalog.clone(),
                listing: s.listing.clone(),
                listing_revision: revision,
                currency: s.currency.clone(),
                kind: DataKind::Quote,
                target_ms: now,
                known_at_ms: now,
                timezone: s.timezone.clone(),
                utc_offset_minutes: market_offset,
                market_date,
                max_age_ms: max_age,
            };
            match market_intake::inspect(self.vault.database(), &q) {
                Ok(market) => {
                    let usable = !market.blocked
                        && matches!(
                            market.quality,
                            nanfeng_core::market_intake::Quality::Estimate
                                | nanfeng_core::market_intake::Quality::DeclaredOfficialRealtime
                                | nanfeng_core::market_intake::Quality::DeclaredOfficialDelayed
                        );
                    let estimated_value = if usable {
                        market
                            .value
                            .and_then(|v| quantity.checked_mul_lossless(v).ok())
                    } else {
                        None
                    };
                    positions.push(Position {
                        evidence: market_intake::reviewed_inputs(self.vault.database(), &q)
                            .map_err(err)?,
                        security: Some(s),
                        quantity,
                        cost: pos.book_cost,
                        market: Some(market),
                        estimated_value,
                        issue: None,
                    })
                }
                Err(e) => positions.push(Position {
                    evidence: vec![],
                    security: Some(s),
                    quantity,
                    cost: pos.book_cost,
                    market: None,
                    estimated_value: None,
                    issue: Some(format!("行情读取失败：{e}")),
                }),
            }
        }
        Ok(Terminal {
            ledger: snapshot,
            positions,
            capabilities: [
                ConnectorKind::IbkrOfficialExport,
                ConnectorKind::IbkrFlex,
                ConnectorKind::EastmoneyFile,
                ConnectorKind::EastmoneyQuoteEstimate,
            ]
            .into_iter()
            .map(declared_capability)
            .collect(),
            official_account_value: None,
            valuation_kind: "estimate_only_no_cross_currency_total".into(),
        })
    }
}
