//! Identity-bound product workflow for immutable first-level fund overlap facts.
use crate::{credentials::KeyId, fund_overlap as store, ledger_workflow::Ledger, securities};
use nanfeng_core::fund_overlap::{
    Coverage, DataQuality, DirectHoldingSnapshot, DirectPosition, FundComponent,
    FundHoldingDisclosure, OverlapReport, OverlapRequest, OverlapValuationInput,
    PersonalOverlapValueReport, SourceEvidence, value_personal_overlap,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisclosureDraft {
    /// Catalog containing the disclosed component securities.
    pub catalog: String,
    /// Separate authoritative fund-ledger identity catalog. Omitted only for
    /// legacy ETF disclosures where the fund itself lives in `catalog`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund_catalog: Option<String>,
    pub fund: String,
    pub as_of_ms: i64,
    pub published_ms: i64,
    pub source: String,
    pub record_key: String,
    pub evidence: String,
    pub coverage: Coverage,
    pub quality: DataQuality,
    pub components: Vec<FundComponent>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectDraft {
    pub account: String,
    pub catalog: String,
    pub as_of_ms: i64,
    pub source: String,
    pub record_key: String,
    pub evidence: String,
    pub coverage: Coverage,
    pub quality: DataQuality,
    pub positions: Vec<DirectPosition>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "draft",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Draft {
    Disclosure(DisclosureDraft),
    Direct(DirectDraft),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "fact",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum PreparedFact {
    Disclosure(FundHoldingDisclosure),
    Direct(DirectHoldingSnapshot),
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Prepared {
    Fact(PreparedFact),
    Report(OverlapReport),
}

#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub token: String,
    pub prepared_ms: i64,
    pub prepared: Prepared,
}

#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub disclosures: Vec<FundHoldingDisclosure>,
    pub directs: Vec<DirectHoldingSnapshot>,
    pub reports: Vec<OverlapReport>,
    pub summaries: Vec<SummaryReference>,
    pub funds: Vec<FundReference>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SummaryReference {
    pub id: String,
    pub currency: String,
    pub at_ms: i64,
    pub known_ms: i64,
    pub fingerprint: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct FundReference {
    pub catalog: String,
    pub fund: String,
    pub label: String,
    pub fund_code: String,
}

pub(crate) struct Pending {
    pub preview: Preview,
}

fn generated_id() -> Result<String, String> {
    KeyId::generate()
        .map(|value| value.to_string())
        .map_err(|error| error.to_string())
}

fn source_evidence(
    source: String,
    record_key: String,
    evidence: String,
    now: i64,
) -> Result<SourceEvidence, String> {
    if source.trim() != source
        || record_key.trim() != record_key
        || source.is_empty()
        || record_key.is_empty()
        || source.len() > 256
        || record_key.len() > 256
        || evidence.trim().is_empty()
        || evidence.len() > 65_536
        || source.chars().any(char::is_control)
        || record_key.chars().any(char::is_control)
    {
        return Err("基金披露来源、记录编号与证据摘要必须完整".into());
    }
    Ok(SourceEvidence {
        source,
        record_key,
        fingerprint: format!("{:x}", Sha256::digest(evidence.as_bytes())),
        recorded_ms: now,
    })
}

impl<K: crate::credentials::KeyRepository> Ledger<K> {
    pub fn fund_overlap_view(&mut self) -> Result<View, String> {
        let catalogs = self
            .securities()?
            .into_iter()
            .map(|security| security.catalog)
            .collect::<std::collections::BTreeSet<_>>();
        let mut disclosures = vec![];
        for catalog in catalogs {
            disclosures.extend(
                store::list_disclosures(self.vault.database(), &catalog)
                    .map_err(|error| error.to_string())?,
            );
        }
        let summaries = self
            .summary_history()?
            .into_iter()
            .filter(|summary| {
                summary.report.query.valuation_policy
                    == crate::financial_summary::ValuationPolicy::FundAssetsV3
            })
            .map(|summary| SummaryReference {
                id: summary.id,
                currency: summary.report.query.currency,
                at_ms: summary.report.query.at_ms,
                known_ms: summary.report.query.known_ms,
                fingerprint: summary.report.fingerprint,
            })
            .collect();
        let mut funds = self
            .fund_portfolio_inventory()?
            .groups
            .into_iter()
            .map(|value| FundReference {
                catalog: value.group.catalog,
                fund: value.group.fund,
                label: value.group.label,
                fund_code: value.group.fund_code,
            })
            .collect::<Vec<_>>();
        funds.sort_by(|a, b| {
            (&a.catalog, &a.fund, &a.label, &a.fund_code)
                .cmp(&(&b.catalog, &b.fund, &b.label, &b.fund_code))
        });
        funds.dedup_by(|a, b| a.catalog == b.catalog && a.fund == b.fund);
        Ok(View {
            disclosures,
            directs: store::list_directs(self.vault.database(), &self.owner)
                .map_err(|error| error.to_string())?,
            reports: store::list_reports(self.vault.database())
                .map_err(|error| error.to_string())?,
            summaries,
            funds,
        })
    }

    pub fn fund_overlap_value(
        &mut self,
        report_fingerprint: &str,
        summary_id: &str,
    ) -> Result<PersonalOverlapValueReport, String> {
        let overlap = store::list_reports(self.vault.database())
            .map_err(|error| error.to_string())?
            .into_iter()
            .find(|report| report.input_fingerprint == report_fingerprint)
            .ok_or("未找到精确基金重叠报告")?;
        let frozen = crate::financial_summary::load_frozen(
            self.vault.database(),
            &self.owner,
            summary_id,
        )?;
        if frozen.report.query.valuation_policy
            != crate::financial_summary::ValuationPolicy::FundAssetsV3
            || frozen.report.query.at_ms != overlap.direct_as_of_ms
            || frozen.report.query.known_ms < overlap.request.known_at_ms
        {
            return Err("冻结总览口径、业务时点或知识截止与重叠报告不一致".into());
        }
        let direct = store::load_direct(self.vault.database(), &overlap.request.direct_snapshot_id)
            .map_err(|error| error.to_string())?;
        if direct.owner != self.owner
            || direct.account != overlap.account
            || direct.catalog != overlap.catalog
        {
            return Err("直接持仓事实与重叠报告身份不一致".into());
        }
        let account = frozen
            .report
            .rows
            .iter()
            .find(|row| row.account == direct.account)
            .ok_or("冻结总览未包含直接持仓账户")?;
        let direct_basket_value = account
            .converted_holdings
            .as_ref()
            .and_then(|conversion| conversion.amount)
            .ok_or("冻结总览的直接持仓金额不完整")?;
        let declared = direct
            .positions
            .iter()
            .map(|position| position.instrument.clone())
            .collect::<std::collections::BTreeSet<_>>();
        let priced = account
            .markets
            .iter()
            .map(|market| market.instrument.id.clone())
            .collect::<std::collections::BTreeSet<_>>();
        if declared != priced {
            return Err("直接持仓快照与冻结总览的账户证券范围不一致".into());
        }
        let portfolio = frozen
            .report
            .fund_portfolio
            .as_ref()
            .ok_or("冻结总览未包含基金范围")?;
        let mut fund_values = std::collections::BTreeMap::new();
        for fund in &overlap.request.funds {
            let rows = portfolio
                .rows
                .iter()
                .filter(|row| {
                    row.group.catalog
                        == overlap.request.effective_fund_catalog(&overlap.catalog)
                        && row.group.fund == *fund
                })
                .collect::<Vec<_>>();
            if rows.is_empty() || rows.iter().any(|row| !row.issues.is_empty()) {
                return Err("冻结总览的基金金额缺失或不完整".into());
            }
            let amounts = rows
                .into_iter()
                .map(|row| {
                    row.converted
                        .as_ref()
                        .and_then(|conversion| conversion.amount)
                        .ok_or("冻结总览的基金换算金额不完整")
                })
                .collect::<Result<Vec<_>, _>>()?;
            let value = nanfeng_core::decimal::DecimalValue::checked_sum_exact(&amounts)
                .map_err(|error| error.to_string())?;
            fund_values.insert(fund.clone(), value);
        }
        value_personal_overlap(
            &overlap,
            &OverlapValuationInput {
                source_id: frozen.id,
                source_fingerprint: frozen.report.fingerprint,
                currency: frozen.report.query.currency,
                direct_basket_value,
                fund_values,
            },
        )
        .map_err(|error| error.to_string())
    }

    pub fn prepare_fund_overlap_fact(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        self.discard_review_previews();
        let fact = match draft {
            Draft::Disclosure(draft) => PreparedFact::Disclosure(FundHoldingDisclosure {
                id: generated_id()?,
                catalog: draft.catalog,
                fund_catalog: draft.fund_catalog,
                fund: draft.fund,
                as_of_ms: draft.as_of_ms,
                published_ms: draft.published_ms,
                evidence: source_evidence(draft.source, draft.record_key, draft.evidence, now)?,
                coverage: draft.coverage,
                quality: draft.quality,
                components: draft.components,
            }),
            Draft::Direct(draft) => {
                if !self
                    .accounts()?
                    .iter()
                    .any(|account| account.id == draft.account)
                {
                    return Err("直接持仓账户不属于当前身份".into());
                }
                PreparedFact::Direct(DirectHoldingSnapshot {
                    id: generated_id()?,
                    owner: self.owner.clone(),
                    account: draft.account,
                    catalog: draft.catalog,
                    as_of_ms: draft.as_of_ms,
                    evidence: source_evidence(draft.source, draft.record_key, draft.evidence, now)?,
                    coverage: draft.coverage,
                    quality: draft.quality,
                    positions: draft.positions,
                })
            }
        };
        let catalog = match &fact {
            PreparedFact::Disclosure(value) => &value.catalog,
            PreparedFact::Direct(value) => &value.catalog,
        };
        if let PreparedFact::Disclosure(value) = &fact
            && value.effective_fund_catalog() != value.catalog
        {
            let fund_catalog = value.effective_fund_catalog();
            let inventory = self.fund_portfolio_inventory()?;
            if !inventory.groups.iter().any(|candidate| {
                candidate.group.catalog == fund_catalog && candidate.group.fund == value.fund
            }) {
                return Err("基金披露未绑定当前身份账本中的精确基金".into());
            }
        }
        let book = securities::read_book(self.vault.database(), catalog)
            .map_err(|error| error.to_string())?
            .snapshot();
        match &fact {
            PreparedFact::Disclosure(value) => value.validate(&book),
            PreparedFact::Direct(value) => value.validate(&book),
        }
        .map_err(|error| error.to_string())?;
        let preview = Preview {
            token: generated_id()?,
            prepared_ms: now,
            prepared: Prepared::Fact(fact),
        };
        self.pending_fund_overlap = Some(Box::new(Pending {
            preview: preview.clone(),
        }));
        Ok(preview)
    }

    pub fn prepare_fund_overlap_report(
        &mut self,
        request: OverlapRequest,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        self.discard_review_previews();
        let report =
            store::preview(self.vault.database(), &request).map_err(|error| error.to_string())?;
        let preview = Preview {
            token: generated_id()?,
            prepared_ms: now,
            prepared: Prepared::Report(report),
        };
        self.pending_fund_overlap = Some(Box::new(Pending {
            preview: preview.clone(),
        }));
        Ok(preview)
    }

    pub fn finish_fund_overlap(
        &mut self,
        token: &str,
        publish: bool,
        confirmed: bool,
        now: i64,
    ) -> Result<View, String> {
        let pending = self
            .pending_fund_overlap
            .take()
            .ok_or("请重新预览基金披露或重叠报告")?;
        if pending.preview.token != token
            || now < pending.preview.prepared_ms
            || now - pending.preview.prepared_ms > 300_000
            || (publish && !confirmed)
        {
            return Err("基金重叠预览标识、时效或明确确认无效".into());
        }
        if publish {
            self.financial_writable()?;
            match pending.preview.prepared {
                Prepared::Fact(PreparedFact::Disclosure(fact)) => {
                    store::save_disclosure(self.vault.database(), &fact)
                        .map_err(|error| error.to_string())?;
                }
                Prepared::Fact(PreparedFact::Direct(fact)) => {
                    store::save_direct(self.vault.database(), &fact)
                        .map_err(|error| error.to_string())?;
                }
                Prepared::Report(expected) => {
                    let current = store::preview(self.vault.database(), &expected.request)
                        .map_err(|error| error.to_string())?;
                    if current != expected {
                        return Err("基金重叠来源已变化，请重新预览".into());
                    }
                    store::refresh(self.vault.database(), &expected.request)
                        .map_err(|error| error.to_string())?;
                }
            }
        }
        self.fund_overlap_view()
    }
}
