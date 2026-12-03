//! One ordinary overview, one SQLite read snapshot. Nothing survives the request.
use crate::{identity_research, identity_valuation, ordinary_research::Store};
use nanfeng_core::{cash_quality::CashSnapshot, company_financials::FinancialSupplement,
    earnings_revisions::EstimateSnapshot};

pub struct Overview {
    pub research: Result<identity_research::View, String>,
    pub valuation: Result<identity_valuation::View, String>,
    pub estimates: Result<Vec<EstimateSnapshot>, String>,
    pub cash: Result<Vec<CashSnapshot>, String>,
    pub financial: Result<Vec<FinancialSupplement>, String>,
}

impl Store {
    /// Retains each domain's validation and independent failure result. The shared
    /// facts and cash parents are decoded only within this read transaction.
    pub fn read_overview(&self, now: i64) -> Result<Overview, String> {
        if !self.readonly { return Err("概览快照只允许普通只读来源".into()); }
        let tx = self.cn.unchecked_transaction().map_err(|e| e.to_string())?;
        let facts = self.facts();
        let research = self.view_with_facts(&identity_research::Selection {
            catalog: self.scope.catalog.clone(), entity: self.scope.entity.clone(),
            thesis_id: "0".repeat(32), branch: "main".into(),
        }, now, Some(&facts));
        let valuation = self.valuation_view_with_facts(&identity_valuation::Selection {
            catalog: self.scope.catalog.clone(), entity: self.scope.entity.clone(),
        }, now, Some(&facts));
        let estimates = self.estimate_snapshots_with_facts(Some(&facts));
        let cash = self.cash_snapshots_with_facts(Some(&facts));
        let financial = self.financial_supplements_from_cash(&cash);
        tx.commit().map_err(|e| e.to_string())?;
        Ok(Overview { research, valuation, estimates, cash, financial })
    }
}
