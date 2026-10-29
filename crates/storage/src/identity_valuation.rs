//! Identity-local authority for the existing FCFF and opportunity domain.
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::Ledger,
    valuation as store,
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    decimal::DecimalValue as D,
    events::{AccountContext, Journal},
    research::{ResearchActor, ResearchFact, ResearchScope, fingerprint, require_human},
    valuation::*,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|v| v.to_string()).map_err(err)
}
fn source_sum(values: Vec<D>, missing: &str) -> Result<D, String> {
    if values.is_empty() {
        return Err(missing.into());
    }
    D::checked_sum_exact(&values).map_err(err)
}
fn portfolio_source(
    db: &EncryptedDatabase,
    owner: &str,
    summary_id: &str,
    selection: &Selection,
    concentration_mappings: Option<&[ConcentrationMapping]>,
    include_concentration_inventory: bool,
) -> Result<PortfolioSourceDerivation, String> {
    let frozen = crate::financial_summary::load_frozen(db, owner, summary_id)?;
    let report = &frozen.report;
    let portfolio_value = report
        .total
        .ok_or("冻结汇总并非完整组合，不能作为机会门禁来源")?;
    let investable_cash = source_sum(
        report
            .rows
            .iter()
            .map(|row| row.converted_cash.as_ref().and_then(|value| value.amount))
            .collect::<Option<Vec<_>>>()
            .ok_or("冻结汇总缺少可换算现金，不能作为机会门禁来源")?,
        "冻结汇总没有账户现金，不能作为机会门禁来源",
    )?;
    let account_ids: BTreeSet<String> = db
        .read(|cn| {
            cn.prepare("SELECT id FROM engineering_accounts WHERE rowid<=?1")?
                .query_map([report.cursor.accounts], |row| row.get(0))?
                .collect()
        })
        .map_err(err)?;
    let trade_ids: BTreeSet<String> = db
        .read(|cn| {
            cn.prepare("SELECT id FROM trade_executions WHERE rowid<=?1")?
                .query_map([report.cursor.trades], |row| row.get(0))?
                .collect()
        })
        .map_err(err)?;
    let mut positions = vec![];
    let mut markets = vec![];
    let mut values = vec![];
    let mut concentration_values = BTreeMap::<(String, String), D>::new();
    let fx = crate::financial_summary::fx_inputs(db, owner, &report.cursor)?;
    for account in crate::ledger_workflow::read_accounts(db)?
        .into_iter()
        .filter(|account| account_ids.contains(&account.id))
    {
        let row = report
            .rows
            .iter()
            .find(|row| row.account == account.id)
            .ok_or("冻结汇总账户行不完整")?;
        let context = AccountContext {
            owner: owner.into(),
            account: account.id.clone(),
            currency: account.currency.clone(),
        };
        let current = crate::events::read_journal(db, &context).map_err(err)?;
        let sequence = *report
            .cursor
            .cash
            .get(&account.id)
            .ok_or("冻结汇总缺少现金前缀")?;
        let journal = Journal::from_records(
            context,
            current
                .records()
                .iter()
                .filter(|record| record.seq <= sequence)
                .cloned()
                .collect(),
        )
        .map_err(err)?;
        let trades = crate::trade_executions::list(db, owner, &account.id)
            .map_err(err)?
            .into_iter()
            .filter(|trade| trade_ids.contains(&trade.id))
            .collect();
        let snapshot = crate::ledger_workflow::project_snapshot(
            owner,
            "human-identity-finance-v1",
            account,
            journal,
            trades,
            report.query.at_ms,
            report.query.known_ms,
        )?;
        for position in snapshot.view.positions {
            let selected =
                position.catalog == selection.catalog && position.instrument == selection.entity;
            if !selected && concentration_mappings.is_none() && !include_concentration_inventory {
                continue;
            }
            let quantity = position
                .settled_quantity
                .checked_add_exact(position.unsettled_quantity)
                .map_err(err)?;
            if quantity.to_string() == "0" {
                continue;
            }
            let market = row
                .markets
                .iter()
                .find(|market| {
                    market.instrument.catalog == position.catalog
                        && market.instrument.id == position.instrument
                        && market.query.currency == position.currency
                })
                .ok_or("冻结汇总缺少所选标的市场快照")?;
            if !matches!(
                market.instrument.kind,
                nanfeng_core::securities::InstrumentKind::Stock
                    | nanfeng_core::securities::InstrumentKind::Etf
            ) {
                return Err("当前机会门禁组合来源仅支持股票或 ETF".into());
            }
            let native_value = quantity
                .checked_mul_lossless(market.value.ok_or("冻结市场快照缺少可用价格")?)
                .map_err(err)?;
            let converted = crate::financial_summary::conversion(
                &fx,
                owner,
                &position.currency,
                native_value,
                &report.query,
            );
            let value = converted.amount.ok_or("冻结市场快照无法换算到报告币")?;
            if selected {
                values.push(value);
                positions.push(position.clone());
                markets.push(market.clone());
            }
            if concentration_mappings.is_some() || include_concentration_inventory {
                let key = (position.catalog.clone(), position.instrument.clone());
                let accumulated = concentration_values
                    .remove(&key)
                    .unwrap_or_else(|| "0".parse().expect("zero is valid"));
                concentration_values
                    .insert(key, accumulated.checked_add_exact(value).map_err(err)?);
            }
        }
    }
    let position_value = if values.is_empty() {
        // A complete frozen prefix proves absence; it must not turn an unknown
        // catalog/security or a future registration into a zero position.
        let book = crate::securities::read_book(db, &selection.catalog).map_err(err)?.snapshot();
        let instrument = book.instruments.iter().find(|instrument| instrument.id == selection.entity)
            .ok_or("所选证券不属于已登记目录")?;
        if instrument.recorded_ms > report.query.known_ms {
            return Err("所选证券在冻结知识时点尚未登记".into());
        }
        if !matches!(instrument.kind,
            nanfeng_core::securities::InstrumentKind::Stock | nanfeng_core::securities::InstrumentKind::Etf
        ) {
            return Err("当前机会门禁组合来源仅支持股票或 ETF".into());
        }
        "0".parse::<D>().map_err(err)?
    } else {
        source_sum(values, "冻结汇总中没有所选标的持仓")?
    };
    if position_value.to_string().starts_with('-') {
        return Err("冻结标的持仓为负，不能作为机会门禁来源".into());
    }
    let concentration_source = if let Some(mappings) = concentration_mappings {
        if mappings.len() != concentration_values.len()
            || mappings.is_empty()
            || mappings.iter().any(|mapping| {
                mapping.category.trim().is_empty()
                    || mapping.category.len() > 4096
                    || mapping.category.contains('\0')
            })
            || mappings.windows(2).any(|pair| {
                (&pair[0].catalog, &pair[0].entity) >= (&pair[1].catalog, &pair[1].entity)
            })
        {
            return Err("集中度映射必须完整、非空且按证券身份排序".into());
        }
        let mut resolved = Vec::with_capacity(mappings.len());
        for mapping in mappings {
            let value = concentration_values
                .get(&(mapping.catalog.clone(), mapping.entity.clone()))
                .copied()
                .ok_or("集中度映射包含不属于冻结组合的证券")?;
            if value.to_string().starts_with('-') || value.to_string() == "0" {
                return Err("集中度映射只能包含冻结组合中的正持仓证券".into());
            }
            resolved.push(OpportunityConcentrationMapping {
                catalog: mapping.catalog.clone(),
                instrument: mapping.entity.clone(),
                category: mapping.category.clone(),
                position_value: value,
            });
        }
        let category = resolved
            .iter()
            .find(|mapping| {
                mapping.catalog == selection.catalog && mapping.instrument == selection.entity
            })
            .map(|mapping| mapping.category.clone())
            .ok_or("集中度映射缺少所选证券")?;
        let category_value = D::checked_sum_exact(
            &resolved
                .iter()
                .filter(|mapping| mapping.category == category)
                .map(|mapping| mapping.position_value)
                .collect::<Vec<_>>(),
        )
        .map_err(err)?;
        Some(OpportunityConcentrationSource {
            version: OPPORTUNITY_CONCENTRATION_SOURCE_VERSION.into(),
            category,
            category_value,
            mapping_fingerprint: fingerprint(&resolved),
            mappings: resolved,
        })
    } else {
        None
    };
    let source = OpportunityPortfolioSource {
        version: OPPORTUNITY_PORTFOLIO_SOURCE_VERSION.into(),
        summary_id: frozen.id,
        summary_fingerprint: report.fingerprint.clone(),
        as_of_ms: report.query.at_ms,
        report_currency: report.query.currency.clone(),
        investable_cash,
        portfolio_value,
        position_value,
        position_projection_fingerprint: nanfeng_core::research::bytes_hash(
            &serde_json::to_vec(&positions).map_err(err)?,
        ),
        market_input_fingerprint: nanfeng_core::research::bytes_hash(
            &serde_json::to_vec(&markets).map_err(err)?,
        ),
        concentration_source,
    };
    let concentration_inventory = concentration_values
        .into_iter()
        .map(
            |((catalog, entity), position_value)| ConcentrationInventoryPosition {
                catalog,
                entity,
                position_value,
            },
        )
        .collect();
    Ok(PortfolioSourceDerivation {
        created_ms: frozen.created_ms,
        source,
        concentration_inventory,
    })
}
fn verify_portfolio_source(
    db: &EncryptedDatabase,
    owner: &str,
    observation: &OpportunityObservation,
) -> Result<(), String> {
    let Some(source) = &observation.portfolio_source else {
        return Ok(());
    };
    let mappings = source.concentration_source.as_ref().map(|concentration| {
        concentration
            .mappings
            .iter()
            .map(|mapping| ConcentrationMapping {
                catalog: mapping.catalog.clone(),
                entity: mapping.instrument.clone(),
                category: mapping.category.clone(),
            })
            .collect::<Vec<_>>()
    });
    let derived = portfolio_source(
        db,
        owner,
        &source.summary_id,
        &Selection {
            catalog: observation.scope.catalog.clone(),
            entity: observation.scope.entity.clone(),
        },
        mappings.as_deref(),
        mappings.is_some(),
    )?;
    derived.require_known_at(observation.recorded_ms)?;
    if derived.source != *source {
        return Err("机会组合来源与原冻结重放不一致，拒绝读取或保存".into());
    }
    Ok(())
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    crate::identity_research::audit(db, owner)?;
    let audited = db.read(|cn|Ok((|| -> Result<Option<store::ValuationAuditFacts>, String> {
        let exists:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='valuation_facts')",[],|r|r.get(0)).map_err(err)?;
        if !exists{return Ok(None)}
        let foreign:i64=cn.query_row("SELECT count(*) FROM valuation_facts WHERE owner!=?1",[owner],|r|r.get(0)).map_err(err)?;
        if foreign!=0{return Err("估值包含异身份事实".into())}
        Ok(Some(store::audit_facts(cn).map_err(err)?))
    })())).map_err(err)??;
    let Some(audited) = audited else {
        return Ok(vec![]);
    };
    // Leave the fact read before loading the separately owned financial sources.
    // Historical amounts must match their original frozen prefixes, not today's portfolio.
    for observation in &audited.source_observations {
        verify_portfolio_source(db, owner, observation)?;
    }
    Ok(
        if audited.candidates + audited.publications + audited.observations == 0 {
            vec![]
        } else {
            audited.canonical
        },
    )
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub catalog: String,
    pub entity: String,
}
/// A user-confirmed opaque category label for one frozen portfolio security.
/// The caller supplies no money: storage derives every amount from the frozen source.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConcentrationMapping {
    pub catalog: String,
    pub entity: String,
    pub category: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct ConcentrationInventoryPosition {
    pub catalog: String,
    pub entity: String,
    pub position_value: D,
}
#[derive(Clone, Debug, Serialize)]
pub struct ConcentrationInventory {
    pub summary_id: String,
    pub report_currency: String,
    pub positions: Vec<ConcentrationInventoryPosition>,
}
struct PortfolioSourceDerivation {
    created_ms: i64,
    source: OpportunityPortfolioSource,
    concentration_inventory: Vec<ConcentrationInventoryPosition>,
}
impl PortfolioSourceDerivation {
    fn require_known_at(&self, recorded_ms: i64) -> Result<(), String> {
        if self.created_ms > recorded_ms {
            return Err("机会观察记录时原组合汇总尚未形成，不能引用未来来源".into());
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct CandidateCalculation {
    pub candidate_id: String,
    pub calculation: ValuationCalculation,
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub scope: ResearchScope,
    pub publication_fingerprints: BTreeMap<String, String>,
    pub thesis_fingerprints: BTreeMap<String, String>,
    pub evidence_fingerprints: BTreeMap<String, String>,
    pub research: Vec<ResearchFact>,
    pub facts: Vec<ValuationFact>,
    pub calculations: Vec<CandidateCalculation>,
    pub reports: Vec<OpportunityReport>,
    /// Derived on read; never appended to valuation facts or existing frozen reports.
    pub price_comparisons: Vec<OpportunityPriceComparison>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub token: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub command: PublishValuation,
    pub publication: ValuationPublication,
}

pub(crate) fn build_view(scope: &ResearchScope, facts: Vec<ValuationFact>, research: Vec<ResearchFact>, book: &nanfeng_core::securities::IdentitySnapshot, now: i64) -> Result<View,String> {
    let mut calculations = vec![];
    let mut reports = vec![];
    for f in &facts {
        match f {
            ValuationFact::Candidate(c) => {
                calculations.push(CandidateCalculation {
                    candidate_id: c.id.clone(),
                    calculation: calculate(c, &research, &book).map_err(err)?,
                })
            }
            ValuationFact::Observation(o) => reports.push(
                report(
                    &facts,
                    &research,
                    &book,
                    &OpportunityRequest {
        scope: scope.clone(),
        observation_id: o.id.clone(),
        as_of_ms: now,
                    },
                )
                .map_err(err)?,
            ),
            _ => {}
        }
    }
    Ok(View {
        scope: scope.clone(),
        publication_fingerprints: facts.iter().filter_map(|fact| match fact {
            ValuationFact::Publication(value) => Some((value.id.clone(), fingerprint(value))),
            _ => None,
        }).collect(),
        thesis_fingerprints: research.iter().filter_map(|fact| match fact {
            ResearchFact::Publication(value) => Some((value.id.clone(), fingerprint(value))),
            _ => None,
        }).collect(),
        evidence_fingerprints: research.iter().filter_map(|fact| match fact {
            ResearchFact::Evidence(value) => Some((value.id.clone(), fingerprint(value))),
            _ => None,
        }).collect(),
        research,
        facts,
        calculations,
        price_comparisons: reports
            .iter()
            .map(OpportunityReport::price_comparison)
            .collect(),
        reports,
    })
}
impl<K: KeyRepository> Ledger<K> {
    fn valuation_writable(&self) -> Result<(), String> {
        if self.recovery_readonly {
            Err("恢复工作区只读，禁止估值写入与预览".into())
        } else {
            Ok(())
        }
    }
    pub fn valuation_view(&mut self, s: &Selection, now: i64) -> Result<View, String> {
        audit(self.vault.database(), &self.owner)?;
        let scope = ResearchScope {
            owner: self.owner.clone(),
            catalog: s.catalog.clone(),
            entity: s.entity.clone(),
        };
        self.vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let facts = store::validated_facts(cn, &scope).map_err(err)?;
                    let (research, book) =
                        crate::research::validated_snapshot(cn, &scope).map_err(err)?;
                    build_view(&scope, facts, research, &book, now)
                })())
            })
            .map_err(err)?
    }
    /// Derives a read-only, source-bound portfolio condition from an audited
    /// frozen summary.  This does not grant permission to submit a caller-made
    /// `OpportunityPortfolioSource`.
    pub fn valuation_portfolio_source(
        &mut self,
        summary_id: &str,
        selection: &Selection,
    ) -> Result<OpportunityPortfolioSource, String> {
        Ok(portfolio_source(
            self.vault.database(),
            &self.owner,
            summary_id,
            selection,
            None,
            false,
        )?
        .source)
    }
    pub fn valuation_concentration_inventory(
        &mut self,
        summary_id: &str,
        selection: &Selection,
    ) -> Result<ConcentrationInventory, String> {
        let derived = portfolio_source(
            self.vault.database(),
            &self.owner,
            summary_id,
            selection,
            None,
            true,
        )?;
        Ok(ConcentrationInventory {
            summary_id: derived.source.summary_id,
            report_currency: derived.source.report_currency,
            positions: derived.concentration_inventory,
        })
    }
    pub fn valuation_candidate(
        &mut self,
        c: &ValuationCandidate,
        confirmed: bool,
        now: i64,
    ) -> Result<ValuationCalculation, String> {
        self.valuation_writable()?;
        if !confirmed || c.scope.owner != self.owner || c.created_ms > now {
            return Err("需要当前身份明确确认估值输入".into());
        }
        require_human(&c.author, &c.scope).map_err(err)?;
        audit(self.vault.database(), &self.owner)?;
        let mut c = c.clone();
        c.author = ResearchActor::Human {
            user_id: self.owner.clone(),
        };
        store::save_candidate(self.vault.database(), &c).map_err(err)?;
        store::calculate_candidate(self.vault.database(), &c.id).map_err(err)
    }
    pub fn valuation_prepare(
        &mut self,
        candidate_id: &str,
        reason: &str,
        now: i64,
    ) -> Result<Preview, String> {
        self.valuation_writable()?;
        audit(self.vault.database(), &self.owner)?;
        self.valuation_prepare_validated(candidate_id, reason, now)
    }
    fn valuation_prepare_validated(
        &mut self,
        candidate_id: &str,
        reason: &str,
        now: i64,
    ) -> Result<Preview, String> {
        let ValuationFact::Candidate(c) =
            store::load_fact(self.vault.database(), candidate_id).map_err(err)?
        else {
            return Err("估值候选不存在".into());
        };
        if c.scope.owner != self.owner {
            return Err("估值候选身份不一致".into());
        }
        let calc = store::calculate_candidate(self.vault.database(), candidate_id).map_err(err)?;
        let command = PublishValuation {
            id: id()?,
            candidate_id: c.id.clone(),
            expected_calculation_fingerprint: fingerprint(&calc),
            expected_review_fingerprint: store::current_review_fingerprint(
                self.vault.database(),
                candidate_id,
            )
            .map_err(err)?,
            confirmed_ms: now,
            reason: reason.into(),
        };
        let publication = self
            .vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let h = store::validated_facts(cn, &c.scope).map_err(err)?;
                    let (r, b) = crate::research::validated_snapshot(cn, &c.scope).map_err(err)?;
                    prepare_publication(
                        &h,
                        &r,
                        &b,
                        &command,
                        &ResearchActor::Human {
                            user_id: self.owner.clone(),
                        },
                    )
                    .map_err(err)
                })())
            })
            .map_err(err)??;
        Ok(Preview {
            token: id()?,
            owner: self.owner.clone(),
            prepared_ms: now,
            command,
            publication,
        })
    }
    pub fn valuation_publish(
        &mut self,
        p: &Preview,
        confirmed: bool,
        now: i64,
    ) -> Result<ValuationPublication, String> {
        self.valuation_writable()?;
        if !confirmed
            || p.owner != self.owner
            || now < p.prepared_ms
            || now - p.prepared_ms > 300000
            || now > p.publication.frozen_candidate.valid_until_ms
        {
            return Err("估值预览未确认、过期或身份不一致".into());
        }
        audit(self.vault.database(), &self.owner)?;
        store::publish(
            self.vault.database(),
            &p.command,
            &ResearchActor::Human {
                user_id: self.owner.clone(),
            },
        )
        .map_err(err)
    }
    pub fn valuation_observation_prepare(
        &mut self,
        o: &OpportunityObservation,
        now: i64,
    ) -> Result<ObservationPreview, String> {
        self.valuation_writable()?;
        audit(self.vault.database(), &self.owner)?;
        self.valuation_observation_prepare_validated(o, now, false)
    }
    pub fn valuation_observation_from_summary_prepare(
        &mut self,
        o: &OpportunityObservation,
        summary_id: &str,
        now: i64,
    ) -> Result<ObservationPreview, String> {
        self.valuation_observation_from_summary_prepare_with_mappings(o, summary_id, None, now)
    }
    pub fn valuation_observation_from_summary_concentration_prepare(
        &mut self,
        o: &OpportunityObservation,
        summary_id: &str,
        mappings: Vec<ConcentrationMapping>,
        now: i64,
    ) -> Result<ObservationPreview, String> {
        self.valuation_observation_from_summary_prepare_with_mappings(
            o,
            summary_id,
            Some(mappings),
            now,
        )
    }
    fn valuation_observation_from_summary_prepare_with_mappings(
        &mut self,
        o: &OpportunityObservation,
        summary_id: &str,
        mappings: Option<Vec<ConcentrationMapping>>,
        now: i64,
    ) -> Result<ObservationPreview, String> {
        self.valuation_writable()?;
        audit(self.vault.database(), &self.owner)?;
        if o.portfolio_source.is_some() {
            return Err("组合来源只能由已审计冻结数据生成，不能由页面提交".into());
        }
        let mut generated = o.clone();
        let derived = portfolio_source(
            self.vault.database(),
            &self.owner,
            summary_id,
            &Selection {
                catalog: generated.scope.catalog.clone(),
                entity: generated.scope.entity.clone(),
            },
            mappings.as_deref(),
            mappings.is_some(),
        )?;
        derived.require_known_at(generated.recorded_ms)?;
        generated.portfolio_source = Some(derived.source);
        self.valuation_observation_prepare_validated(&generated, now, true)
    }
    fn valuation_observation_prepare_validated(
        &mut self,
        o: &OpportunityObservation,
        now: i64,
        generated_portfolio_source: bool,
    ) -> Result<ObservationPreview, String> {
        if o.scope.owner != self.owner || o.recorded_by != self.owner || o.recorded_ms > now {
            return Err("观察身份或时间不一致".into());
        }
        if o.portfolio_source.is_some() && !generated_portfolio_source {
            return Err("组合来源只能由已审计冻结数据生成，不能由页面提交".into());
        }
        self.vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let mut h = store::validated_facts(cn, &o.scope).map_err(err)?;
                    let (r, b) = crate::research::validated_snapshot(cn, &o.scope).map_err(err)?;
                    let expected = review_fingerprint(&h, &r, &o.id);
                    let fact = ValuationFact::Observation(o.clone());
                    validate_append(&h, &fact, &r, &b).map_err(err)?;
                    h.push(fact);
                    let report = report(
                        &h,
                        &r,
                        &b,
                        &OpportunityRequest {
                            scope: o.scope.clone(),
                            observation_id: o.id.clone(),
                            as_of_ms: now,
                        },
                    )
                    .map_err(err)?;
                    Ok(ObservationPreview {
                        token: id()?,
                        owner: self.owner.clone(),
                        prepared_ms: now,
                        observation: o.clone(),
                        review_fingerprint: expected,
                        report,
                    })
                })())
            })
            .map_err(err)?
    }
    pub fn valuation_observation_confirm(
        &mut self,
        p: &ObservationPreview,
        confirmed: bool,
        now: i64,
    ) -> Result<(), String> {
        self.valuation_writable()?;
        if !confirmed
            || p.owner != self.owner
            || now < p.prepared_ms
            || now - p.prepared_ms > 300000
            || now > p.observation.valid_until_ms
            || p.observation != p.report.observation
            || p.report.request.scope != p.observation.scope
            || p.report.request.observation_id != p.observation.id
            || p.report.request.as_of_ms != p.prepared_ms
        {
            return Err("观察预览未确认、过期或身份不一致".into());
        }
        audit(self.vault.database(), &self.owner)?;
        verify_portfolio_source(self.vault.database(), &self.owner, &p.observation)?;
        store::save_reviewed_observation(
            self.vault.database(),
            &p.observation,
            &ResearchActor::Human {
                user_id: self.owner.clone(),
            },
            &p.review_fingerprint,
        )
        .map_err(err)
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct ObservationPreview {
    pub token: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub observation: OpportunityObservation,
    pub review_fingerprint: String,
    pub report: OpportunityReport,
}
