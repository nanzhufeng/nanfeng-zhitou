//! Reviewable corporate-action planning only; no booking or source mutation.
use crate::{
    corporate_actions::{CorporateActionKind, CorporateActionResolution},
    decimal::{DecimalOverflow, DecimalValue},
    identity::valid_id,
    position_projection::PositionProjection,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenPositionSnapshot {
    pub id: String,
    pub projection: PositionProjection,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RightsEntitlementPlan {
    pub deliverable_instrument: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deliverable_listing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deliverable_listing_revision: Option<u32>,
    pub quantity: DecimalValue,
    pub subscription_price_per_unit: DecimalValue,
    pub maximum_subscription_cash: DecimalValue,
    #[serde(with = "crate::integer_text")]
    pub exercise_deadline_ms: i64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuccessorPositionPlan {
    pub instrument: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listing_revision: Option<u32>,
    pub quantity: DecimalValue,
    pub book_cost: DecimalValue,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_book_cost: Option<DecimalValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_currency: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum CorporateActionProposal {
    Proposal {
        action_id: String,
        position_id: String,
        kind: CorporateActionKind,
        settled_quantity_after: DecimalValue,
        unsettled_quantity_after: DecimalValue,
        book_cost_after: DecimalValue,
        cash_entitlement: Option<DecimalValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rights_entitlement: Option<Box<RightsEntitlementPlan>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        successor_position: Option<Box<SuccessorPositionPlan>>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        successor_positions: Vec<SuccessorPositionPlan>,
        source_fingerprint: String,
    },
    NoProposal {
        action_id: Option<String>,
        reason: String,
        source_fingerprint: String,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProposalError {
    #[error("公司行为与冻结持仓快照不匹配")]
    Invalid,
    #[error(transparent)]
    Overflow(#[from] DecimalOverflow),
}
fn hash<T: Serialize>(v: &T) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(v).expect("serializable proposal"))
    )
}
pub fn plan(
    resolution: &CorporateActionResolution,
    position: &FrozenPositionSnapshot,
) -> Result<CorporateActionProposal, ProposalError> {
    if !valid_id(&position.id) {
        return Err(ProposalError::Invalid);
    }
    let base = hash(&(resolution, position));
    let CorporateActionResolution::Pending(action) = resolution else {
        return Ok(CorporateActionProposal::NoProposal {
            action_id: None,
            reason: match resolution {
                CorporateActionResolution::Conflict => "action_conflict",
                CorporateActionResolution::Unknown => "action_unknown",
                _ => unreachable!(),
            }
            .into(),
            source_fingerprint: base,
        });
    };
    if action.catalog != position.projection.catalog
        || action.instrument != position.projection.instrument
    {
        return Err(ProposalError::Invalid);
    }
    let no = |reason: &str| {
        Ok(CorporateActionProposal::NoProposal {
            action_id: Some(action.id.clone()),
            reason: reason.into(),
            source_fingerprint: base.clone(),
        })
    };
    match action.kind {
        CorporateActionKind::StockDividend
        | CorporateActionKind::AdrRatio
        | CorporateActionKind::Split
        | CorporateActionKind::ReverseSplit
        | CorporateActionKind::FundSplit => {
            let n = action
                .terms
                .ratio_numerator
                .ok_or(ProposalError::Invalid)?
                .decimal();
            let d = action
                .terms
                .ratio_denominator
                .ok_or(ProposalError::Invalid)?
                .decimal();
            let scale = DecimalValue::from_decimal(n.checked_div(d).ok_or(ProposalError::Invalid)?);
            Ok(CorporateActionProposal::Proposal {
                action_id: action.id.clone(),
                position_id: position.id.clone(),
                kind: action.kind,
                settled_quantity_after: position
                    .projection
                    .settled_quantity
                    .checked_mul_exact(scale)?,
                unsettled_quantity_after: position
                    .projection
                    .unsettled_quantity
                    .checked_mul_exact(scale)?,
                book_cost_after: position.projection.book_cost,
                cash_entitlement: None,
                rights_entitlement: None,
                successor_position: None,
                successor_positions: vec![],
                source_fingerprint: base,
            })
        }
        CorporateActionKind::CashDividend | CorporateActionKind::FundDistribution => {
            let per = action.terms.cash_per_unit.ok_or(ProposalError::Invalid)?;
            let qty = position
                .projection
                .settled_quantity
                .checked_add_exact(position.projection.unsettled_quantity)?;
            Ok(CorporateActionProposal::Proposal {
                action_id: action.id.clone(),
                position_id: position.id.clone(),
                kind: action.kind,
                settled_quantity_after: position.projection.settled_quantity,
                unsettled_quantity_after: position.projection.unsettled_quantity,
                book_cost_after: position.projection.book_cost,
                cash_entitlement: Some(qty.checked_mul_exact(per)?),
                rights_entitlement: None,
                successor_position: None,
                successor_positions: vec![],
                source_fingerprint: base,
            })
        }
        _ => no("unsupported_action_kind"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::corporate_actions::{
        CorporateActionObservation, CorporateActionState, CorporateActionTerms,
    };
    fn action(kind: CorporateActionKind) -> CorporateActionObservation {
        CorporateActionObservation {
            id: format!("{:032x}", 1),
            catalog: format!("{:032x}", 2),
            instrument: format!("{:032x}", 3),
            listing: format!("{:032x}", 4),
            listing_revision: 1,
            kind,
            terms: CorporateActionTerms {
                ratio_numerator: Some("2".parse().unwrap()),
                ratio_denominator: Some("1".parse().unwrap()),
                cash_per_unit: None,
                cash_in_lieu_per_fractional_successor_unit: None,
                successor_instrument: None,
                successors: vec![],
            },
            state: CorporateActionState::Pending,
            effective_ms: 10,
            recorded_ms: 10,
            source: "golden".into(),
            semantic_version: "v1".into(),
            raw: vec![1],
        }
    }
    fn pos() -> FrozenPositionSnapshot {
        FrozenPositionSnapshot {
            id: format!("{:032x}", 9),
            projection: PositionProjection {
                owner: format!("{:032x}", 5),
                account: format!("{:032x}", 6),
                catalog: format!("{:032x}", 2),
                instrument: format!("{:032x}", 3),
                currency: "USD".into(),
                as_of_ms: 9,
                settled_quantity: "3".parse().unwrap(),
                unsettled_quantity: "1".parse().unwrap(),
                book_cost: "40".parse().unwrap(),
                average_cost: None,
                realized_pnl: "0".parse().unwrap(),
                input_fingerprint: "0".repeat(64),
                input_count: 1,
                cost_basis_version: "x".into(),
            },
        }
    }
    #[test]
    fn split_and_dividend_are_proposals_only() {
        let r = CorporateActionResolution::Pending(Box::new(action(CorporateActionKind::Split)));
        assert!(
            matches!(plan(&r,&pos()).unwrap(),CorporateActionProposal::Proposal{settled_quantity_after,..}if settled_quantity_after.to_string()=="6")
        );
        let stock_dividend = CorporateActionResolution::Pending(Box::new(action(
            CorporateActionKind::StockDividend,
        )));
        assert!(
            matches!(plan(&stock_dividend,&pos()).unwrap(),CorporateActionProposal::Proposal{kind:CorporateActionKind::StockDividend,settled_quantity_after,cash_entitlement:None,..}if settled_quantity_after.to_string()=="6")
        );
        let adr_ratio =
            CorporateActionResolution::Pending(Box::new(action(CorporateActionKind::AdrRatio)));
        assert!(
            matches!(plan(&adr_ratio,&pos()).unwrap(),CorporateActionProposal::Proposal{kind:CorporateActionKind::AdrRatio,settled_quantity_after,cash_entitlement:None,..}if settled_quantity_after.to_string()=="6")
        );
        let fund_split = CorporateActionResolution::Pending(Box::new(action(
            CorporateActionKind::FundSplit,
        )));
        assert!(
            matches!(plan(&fund_split,&pos()).unwrap(),CorporateActionProposal::Proposal{kind:CorporateActionKind::FundSplit,settled_quantity_after,book_cost_after,cash_entitlement:None,..}if settled_quantity_after.to_string()=="6" && book_cost_after.to_string()=="40")
        );
        let mut fund_distribution = action(CorporateActionKind::FundDistribution);
        fund_distribution.terms.ratio_numerator = None;
        fund_distribution.terms.ratio_denominator = None;
        fund_distribution.terms.cash_per_unit = Some("1".parse().unwrap());
        let fund_distribution = CorporateActionResolution::Pending(Box::new(fund_distribution));
        assert!(
            matches!(plan(&fund_distribution,&pos()).unwrap(),CorporateActionProposal::Proposal{kind:CorporateActionKind::FundDistribution,settled_quantity_after,book_cost_after,cash_entitlement:Some(cash),..}if settled_quantity_after.to_string()=="3" && book_cost_after.to_string()=="40" && cash.to_string()=="4")
        );
        assert!(matches!(
            plan(&CorporateActionResolution::Conflict, &pos()).unwrap(),
            CorporateActionProposal::NoProposal { .. }
        ));
    }
}
