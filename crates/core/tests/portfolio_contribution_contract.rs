#[path = "support/portfolio_returns_fixture.rs"]
mod fixture;

use nanfeng_core::portfolio_returns::{
    account_money_contribution, calculate, PortfolioReturnStatus,
};

#[test]
fn certified_portfolio_grid_yields_source_bound_account_contributions_that_reconcile_to_money_pnl()
{
    let (request, inputs) = fixture::fixture(None);
    let return_report = calculate(&request, &inputs);
    assert_eq!(
        return_report.status,
        PortfolioReturnStatus::Certified,
        "{:?}",
        return_report.issues
    );

    let contribution = account_money_contribution(&return_report).unwrap();
    assert_eq!(
        contribution.status,
        nanfeng_core::contribution_attribution::ContributionStatus::Certified
    );
    assert_eq!(
        contribution.total_money_contribution,
        return_report.money_pnl
    );
    assert!(contribution
        .components
        .iter()
        .all(|component| component.issue.is_none()));
    assert!(contribution
        .components
        .iter()
        .all(|component| !component.component_id.is_empty()));
}

#[test]
fn incomplete_portfolio_return_cannot_be_promoted_to_contribution_sources() {
    let (mut request, inputs) = fixture::fixture(None);
    request.grid.clear();
    let return_report = calculate(&request, &inputs);
    assert!(account_money_contribution(&return_report).is_err());
}
