//! Versioned read projection. Independent prices never mutate frozen summaries.
use crate::{financial_summary::Report, vault::EncryptedDatabase};
use nanfeng_core::{
    decimal::DecimalValue as D,
    fund_nav::{FundNavKind, FundNavObservation, FundNavResolution},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FundNavSource {
    pub owner: String,
    pub prefix: i64,
    pub sha256: String,
}

pub(super) fn read(
    db: &EncryptedDatabase,
    owner: &str,
    bound: Option<&FundNavSource>,
) -> Result<(FundNavSource, Vec<FundNavObservation>), String> {
    db.read(|cn| Ok((|| {
        crate::identity_funds::bound(cn, owner)?;
        let head: i64 = cn.query_row("SELECT COALESCE(MAX(rowid),0) FROM fund_nav_observations", [], |r| r.get(0)).map_err(|e| e.to_string())?;
        let prefix = bound.map_or(head, |v| v.prefix);
        if prefix < 0 || prefix > head || bound.is_some_and(|v| v.owner != owner) { return Err("基金净值来源前缀身份不一致".into()); }
        let count: i64 = cn.query_row("SELECT COUNT(*) FROM fund_nav_observations WHERE rowid<=?1", [prefix], |r| r.get(0)).map_err(|e| e.to_string())?;
        if count > 20000 { return Err("官方净值历史超过单次核对范围".into()); }
        let mut stmt = cn.prepare("SELECT id,catalog,fund,currency,collected_ms,observation_json,observation_sha256 FROM fund_nav_observations WHERE rowid<=?1 ORDER BY rowid").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([prefix], crate::fund_nav::decode).map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>().map_err(|_| "官方净值历史完整性校验失败".to_owned())?;
        let bytes = serde_json::to_vec(&("fund-analysis-nav-v1", owner, prefix, &rows)).map_err(|e| e.to_string())?;
        let source = FundNavSource {owner: owner.into(), prefix, sha256: format!("{:x}", Sha256::digest(bytes))};
        if bound.is_some_and(|v| v != &source) { return Err("官方净值历史来源已变化".into()); }
        Ok((source, rows))
    })())).map_err(|_| "基金净值来源读取失败".to_owned())?
}

pub(super) fn project(
    mut report: Report,
    source: &FundNavSource,
    observations: &[FundNavObservation],
) -> Result<Report, String> {
    let at = report.query.at_ms;
    let known = report.query.known_ms;
    let Some(portfolio) = report.fund_portfolio.as_mut() else {
        return Ok(report);
    };
    for row in &mut portfolio.rows {
        let Some(currency) = row.currency.as_deref() else {
            continue;
        };
        let mut values = observations
            .iter()
            .filter(|v| {
                v.catalog == row.group.catalog
                    && v.fund == row.group.fund
                    && v.currency == currency
                    && v.kind == FundNavKind::OfficialDisclosed
                    && v.nav_date_ms.is_some_and(|d| d <= at)
                    && v.disclosure_date_ms.is_some_and(|d| d <= known)
                    && v.collected_ms <= known
            })
            .cloned()
            .collect::<Vec<_>>();
        if values.is_empty() {
            continue;
        }
        // The statement's official price remains a fact and participates in conflict detection.
        if let FundNavResolution::Official {
            observation_id,
            nav,
            nav_date_ms,
            disclosure_date_ms,
        } = &row.nav
        {
            values.push(FundNavObservation {
                id: observation_id.clone(),
                catalog: row.group.catalog.clone(),
                fund: row.group.fund.clone(),
                currency: currency.into(),
                kind: FundNavKind::OfficialDisclosed,
                nav: *nav,
                nav_date_ms: Some(*nav_date_ms),
                disclosure_date_ms: Some(*disclosure_date_ms),
                collected_ms: known,
                qdii: false,
                source: "confirmed position statement".into(),
                raw_fingerprint: report.fingerprint.clone(),
                confidence: "confirmed statement".into(),
            });
        }
        let nav = nanfeng_core::fund_nav::resolve(
            &values,
            &row.group.catalog,
            &row.group.fund,
            currency,
            known,
        );
        row.issues.retain(|i| {
            !matches!(
                i.code.as_str(),
                "nav_outside_effective_window" | "missing_nav" | "estimated_nav_not_complete"
            )
        });
        row.nav = nav;
        row.value = match (&row.nav, row.confirmed_shares) {
            (
                FundNavResolution::Official {
                    nav, nav_date_ms, ..
                },
                Some(shares),
            ) if at >= *nav_date_ms && at - nav_date_ms <= portfolio.nav_max_age_ms => shares
                .checked_mul_lossless(*nav)
                .and_then(|v| {
                    v.checked_add_exact(
                        row.pending_distribution
                            .as_ref()
                            .map_or("0".parse::<D>().unwrap(), |v| v.amount),
                    )
                })
                .ok(),
            (_, Some(shares)) if shares == "0".parse::<D>().unwrap() => Some(shares),
            _ => None,
        };
        if row.value.is_none() {
            row.issues.push(crate::fund_portfolio::Issue {
                code: "independent_official_nav_unavailable".into(),
                order: None,
                known_amount: None,
            });
        }
    }
    let bytes = serde_json::to_vec(&("fund-account-nav-projection-v1", &report, source))
        .map_err(|e| e.to_string())?;
    report.fingerprint = format!("{:x}", Sha256::digest(bytes));
    Ok(report)
}
