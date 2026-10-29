#[path = "support/portfolio_returns_fixture.rs"]
mod fixture;
use nanfeng_core::{
    portfolio_returns::*, strict_returns::StrictTwrStatus, strict_xirr::StrictXirrStatus,
};
#[test]
fn same_currency_transfer_fee_tax_legs_are_exact_and_do_not_double_count_principal() {
    let legs = transfer_fee_tax_legs("USD", "100".parse().unwrap(), "2".parse().unwrap(), "3".parse().unwrap()).unwrap();
    assert_eq!(legs.debit_principal.to_string(), "-100");
    assert_eq!(legs.credit_principal.to_string(), "100");
    assert_eq!(legs.debit_fee.to_string(), "-2");
    assert_eq!(legs.debit_tax.to_string(), "-3");
    assert_eq!(legs.debit_fee_tax.to_string(), "-5");
    assert_eq!(legs.internal_total.to_string(), "0");
    assert_eq!(legs.account_total.to_string(), "-5");
    assert!(transfer_fee_tax_legs("USD", "100".parse().unwrap(), "-1".parse().unwrap(), "0".parse().unwrap()).is_err());
}
#[test]
fn same_day_cross_currency_transfer_freezes_debit_fee_tax_in_report_currency() {
    let accounts = fixture::cross_currency_fee_tax_accounts();
    let mut pair = fixture::pair();
    pair.zero_fees_confirmed = false;
    pair.fee_tax_legs = Some(
        transfer_fee_tax_legs(
            "USD",
            "100".parse().unwrap(),
            "2".parse().unwrap(),
            "3".parse().unwrap(),
        )
        .unwrap(),
    );
    let preview = preview_transfer(&accounts, &pair).unwrap();
    assert_eq!(preview.fee_tax_reporting_fx.unwrap().amount.unwrap().to_string(), "-4.5");
}
#[test]
fn fee_tax_legs_are_explicit_in_new_confirmation_json_while_legacy_zero_json_replays() {
    use nanfeng_core::portfolio_projection::ProjectionActor;
    let inputs = fixture::accounts(None);
    let command = fixture::command(&inputs);
    let encoded = serde_json::to_value(&command).unwrap();
    assert!(encoded["pair"]["fee_tax_legs"].is_object());
    assert_eq!(
        serde_json::from_value::<ConfirmTransfer>(encoded.clone()).unwrap(),
        command
    );

    let mut legacy_json = encoded;
    legacy_json["pair"].as_object_mut().unwrap().remove("fee_tax_legs");
    let mut legacy: ConfirmTransfer = serde_json::from_value(legacy_json).unwrap();
    assert!(legacy.pair.fee_tax_legs.is_none());
    legacy.expected_fingerprint = preview_transfer(&inputs, &legacy.pair).unwrap().input_fingerprint;
    let actor = ProjectionActor::Human { user_id: fixture::id(15000) };
    assert!(validate_existing_transfer(&inputs, &legacy, &actor).is_ok());
    assert_eq!(
        confirm_transfer(&inputs, &legacy, &actor).unwrap_err().0,
        "transfer_fee_tax_legs_required"
    );

    let mut nonzero = command;
    nonzero.pair.zero_fees_confirmed = false;
    nonzero.pair.fee_tax_legs = Some(
        transfer_fee_tax_legs("USD", "100".parse().unwrap(), "2".parse().unwrap(), "3".parse().unwrap()).unwrap(),
    );
    let roundtrip: ConfirmTransfer = serde_json::from_slice(&serde_json::to_vec(&nonzero).unwrap()).unwrap();
    assert_eq!(roundtrip, nonzero);
    assert_eq!(
        serde_json::to_value(&nonzero).unwrap()["pair"]["fee_tax_legs"]["debit_fee_tax"],
        "-5"
    );
}
#[test]
fn missing_grid_never_becomes_a_strict_portfolio_return() {
    let (mut q, i) = fixture::fixture(None);
    q.grid.clear();
    let r = calculate(&q, &i);
    assert_eq!(r.status, PortfolioReturnStatus::NotAvailable);
    assert!(r.money_pnl.is_none());
    assert!(matches!(r.twr, StrictTwrStatus::NotAvailable { .. }));
    assert!(matches!(
        r.xirr.status,
        StrictXirrStatus::NotAvailable { .. }
    ));
    assert_eq!(r.issues, vec!["portfolio_grid_incomplete"]);
}

#[test]
fn bilateral_transfer_is_excluded_from_portfolio_returns_with_independent_goldens() {
    let (q, i) = fixture::fixture(None);
    let before = serde_json::to_vec(&i).unwrap();
    let r = calculate(&q, &i);
    assert_eq!(r.status, PortfolioReturnStatus::Certified, "{:?}", r.issues);
    assert_eq!(r.money_pnl.unwrap().to_string(), "720");
    match &r.twr {
        StrictTwrStatus::Certified {
            numerator,
            denominator,
            subperiods,
            ..
        } => {
            assert_eq!(numerator, "4113");
            assert_eq!(denominator, "20450");
            assert_eq!(*subperiods, 2);
        }
        x => panic!("{x:?}"),
    }
    let StrictXirrStatus::Unique { root } = &r.xirr.status else {
        panic!("{:?}", r.xirr)
    };
    let target: rust_decimal::Decimal = "0.1".parse().unwrap();
    assert!(
        root.lower
            .to_string()
            .parse::<rust_decimal::Decimal>()
            .unwrap()
            <= target
    );
    assert!(
        root.upper
            .to_string()
            .parse::<rust_decimal::Decimal>()
            .unwrap()
            >= target
    );
    assert_eq!(r.converted_grid.len(), 6);
    assert!(!r.writes_financial_facts);
    assert_eq!(before, serde_json::to_vec(&i).unwrap());
    assert_eq!(r, calculate(&q, &i));
}

#[test]
fn confirmed_fee_tax_cost_is_portfolio_performance_not_an_external_flow() {
    let (q, i) = fixture::fee_tax_fixture();
    let r = calculate(&q, &i);
    assert_eq!(r.status, PortfolioReturnStatus::Certified, "{:?}", r.issues);
    // EUR grid: 3000 -> 2970 -> 2965.5 (the USD 5 cost at 0.9), then the
    // separate USD 1000 external contribution is 900 -> 3865.5 -> 4625.
    assert_eq!(r.money_pnl.unwrap().to_string(), "725");
    match &r.twr {
        StrictTwrStatus::Certified { numerator, denominator, .. } => {
            // (2965.5 / 3000) * (4625 / 3865.5) - 1 = 3767 / 20616.
            assert_eq!(numerator, "3767");
            assert_eq!(denominator, "20616");
        }
        x => panic!("{x:?}"),
    }
    assert!(matches!(r.xirr.status, StrictXirrStatus::Unique { .. }));
    assert_eq!(r.version, "strict-matched-portfolio-return-v4-fee-tax");
}

#[test]
fn fee_tax_boundary_reordering_unknown_conflict_and_unfrozen_cost_close_strict_returns() {
    let (q, i) = fixture::fee_tax_fixture();
    let baseline = calculate(&q, &i);
    let mut reordered = q.clone();
    reordered.flows.swap(0, 1);
    let reordered_report = calculate(&reordered, &i);
    assert_eq!(reordered_report.status, baseline.status);
    assert_eq!(reordered_report.money_pnl, baseline.money_pnl);
    assert_eq!(reordered_report.twr, baseline.twr);
    assert_eq!(reordered_report.xirr, baseline.xirr);

    let mut unknown = q.clone();
    unknown.flows[0].kind = BoundaryKind::Unknown;
    unavailable(&unknown, &i, "boundary_unknown");

    let mut conflicting = i.clone();
    conflicting.approvals.push(conflicting.approvals[0].clone());
    unavailable(&q, &conflicting, "invalid_or_stale");

    let mut unfrozen = i;
    unfrozen.approvals[0].matched.fee_tax_reporting_fx = None;
    unavailable(&q, &unfrozen, "invalid_or_stale");
}

#[test]
fn fee_tax_revision_uses_one_active_replacement_not_two_costs() {
    use nanfeng_core::portfolio_projection::ProjectionActor;
    let (mut q, mut i) = fixture::fee_tax_fixture();
    let baseline = calculate(&q, &i);
    let replacement = fixture::fee_tax_pair();
    let replacement = ConfirmTransfer {
        id: fixture::id(51301),
        expected_fingerprint: preview_transfer(&i.accounts, &replacement)
            .unwrap()
            .input_fingerprint,
        pair: replacement,
        confirmed_ms: fixture::KNOWN + 3,
        reason: "Human confirmed the corrected fee and tax binding".into(),
    };
    let request = TransferRevisionRequest {
        owner: fixture::id(15000),
        revoke_approval_id: fixture::id(51300),
        replacement: Some(replacement),
    };
    let preview = preview_transfer_revision(&i.accounts, &i.approvals, &[], &request).unwrap();
    let revision = confirm_transfer_revision(
        &i.accounts,
        &i.approvals,
        &[],
        &ConfirmTransferRevision {
            id: fixture::id(51310),
            expected_fingerprint: preview.input_fingerprint,
            request,
            confirmed_ms: fixture::KNOWN + 3,
            reason: "Human atomically replaced the active fee and tax binding".into(),
        },
        &ProjectionActor::Human { user_id: fixture::id(15000) },
    )
    .unwrap();
    i.revisions.push(revision);
    q.approval_ids = vec![fixture::id(51301)];
    for flow in &mut q.flows[..2] {
        flow.kind = BoundaryKind::Internal {
            approval_id: fixture::id(51301),
        };
    }
    let revised = calculate(&q, &i);
    assert_eq!(revised.status, baseline.status);
    assert_eq!(revised.money_pnl, baseline.money_pnl);
    assert_eq!(revised.twr, baseline.twr);
    assert_eq!(revised.xirr, baseline.xirr);
    assert_eq!(revised.version, FEE_TAX_VERSION);
}

#[test]
fn cross_day_transfer_requires_and_values_one_continuous_human_confirmed_transit_asset() {
    let (q, i) = fixture::cross_day_fixture();
    let before = serde_json::to_vec(&i).unwrap();
    let r = calculate(&q, &i);
    assert_eq!(r.status, PortfolioReturnStatus::Certified, "{:?}", r.issues);
    assert_eq!(r.version, TRANSIT_VERSION);
    assert_eq!(r.money_pnl.unwrap().to_string(), "720");
    match &r.twr {
        StrictTwrStatus::Certified {
            numerator,
            denominator,
            subperiods,
            ..
        } => {
            assert_eq!(numerator, "4113");
            assert_eq!(denominator, "20450");
            assert_eq!(*subperiods, 2);
        }
        x => panic!("{x:?}"),
    }
    let StrictXirrStatus::Unique { root } = &r.xirr.status else {
        panic!("{:?}", r.xirr)
    };
    let target: rust_decimal::Decimal = "0.1".parse().unwrap();
    assert!(
        root.lower
            .to_string()
            .parse::<rust_decimal::Decimal>()
            .unwrap()
            <= target
    );
    assert!(
        root.upper
            .to_string()
            .parse::<rust_decimal::Decimal>()
            .unwrap()
            >= target
    );
    assert_eq!(r.converted_grid.len(), 8);
    assert_eq!(
        r.converted_grid
            .iter()
            .map(|g| g.transit.len())
            .sum::<usize>(),
        6
    );
    assert!(!r.writes_financial_facts);
    assert_eq!(before, serde_json::to_vec(&i).unwrap());
    assert_eq!(r, calculate(&q, &i));
}

fn unavailable(q: &PortfolioReturnRequest, i: &PortfolioReturnInputs, needle: &str) {
    let r = calculate(q, i);
    assert_eq!(r.status, PortfolioReturnStatus::NotAvailable, "{r:?}");
    assert!(r.money_pnl.is_none());
    assert!(matches!(r.twr, StrictTwrStatus::NotAvailable { .. }));
    assert!(matches!(
        r.xirr.status,
        StrictXirrStatus::NotAvailable { .. }
    ));
    assert!(
        r.issues.iter().any(|v| v.contains(needle)),
        "{:?}",
        r.issues
    );
}

fn replace_cross_day_approval(i: &mut PortfolioReturnInputs, pair: PairRequest) {
    use nanfeng_core::portfolio_projection::ProjectionActor;
    let command = ConfirmTransfer {
        id: fixture::id(51300),
        expected_fingerprint: preview_transfer(&i.accounts, &pair)
            .unwrap()
            .input_fingerprint,
        pair,
        confirmed_ms: fixture::KNOWN + 2,
        reason: "Human reviewed the modified synthetic transit evidence".into(),
    };
    i.approvals = vec![
        confirm_transfer(
            &i.accounts,
            &command,
            &ProjectionActor::Human {
                user_id: fixture::id(15000),
            },
        )
        .unwrap(),
    ];
}

#[test]
fn incomplete_conflicting_or_unconfirmed_transit_values_never_internalize_the_legs() {
    for case in 0..6 {
        let (q, mut i) = fixture::cross_day_fixture();
        let mut pair = i.approvals[0].command.pair.clone();
        let points = &mut pair.transit.as_mut().unwrap().points;
        match case {
            0 => {
                points.remove(2);
            }
            1 => points[2].confirmed_by = fixture::id(42),
            2 => points[2].native_amount = "99".parse().unwrap(),
            3 => points[2].report_amount = "89".parse().unwrap(),
            4 => points[2].role = points[1].role.clone(),
            _ => points[2].evidence.raw.clear(),
        }
        replace_cross_day_approval(&mut i, pair);
        unavailable(&q, &i, "transit_");
    }
}

#[test]
fn cross_day_pairing_requires_transit_zero_fee_tax_and_exact_direct_fx() {
    let accounts = fixture::cross_day_accounts();
    let mut pair = fixture::cross_day_pair();
    pair.transit = None;
    assert!(preview_transfer(&accounts, &pair).is_err());
    let mut pair = fixture::cross_day_pair();
    pair.zero_fees_confirmed = false;
    assert_eq!(
        preview_transfer(&accounts, &pair).unwrap_err().0,
        "transfer_status_or_fee_basis_unknown"
    );
    let mut pair = fixture::cross_day_pair();
    pair.transit.as_mut().unwrap().zero_taxes_confirmed = false;
    assert_eq!(
        preview_transfer(&accounts, &pair).unwrap_err().0,
        "transfer_transit_invalid"
    );
    let mut missing_fx = accounts.clone();
    missing_fx.fx.rates.retain(|r| r.id != fixture::id(51204));
    missing_fx
        .fx
        .contexts
        .retain(|c| c.observation_id != fixture::id(51204));
    assert!(preview_transfer(&missing_fx, &fixture::cross_day_pair()).is_err());
    let mut same_point = fixture::pair();
    same_point.transit = fixture::cross_day_pair().transit;
    assert_eq!(
        preview_transfer(&fixture::accounts(None), &same_point)
            .unwrap_err()
            .0,
        "transfer_transit_not_applicable"
    );
}

#[test]
fn transfer_confirmation_requires_owner_human_and_exact_preview() {
    use nanfeng_core::portfolio_projection::ProjectionActor;
    let i = fixture::accounts(None);
    let c = fixture::command(&i);
    for actor in [
        ProjectionActor::Automated,
        ProjectionActor::Human {
            user_id: fixture::id(42),
        },
    ] {
        assert_eq!(
            confirm_transfer(&i, &c, &actor).unwrap_err().0,
            "human_required"
        );
    }
    let actor = ProjectionActor::Human {
        user_id: fixture::id(15000),
    };
    assert_eq!(
        confirm_transfer(&i, &c, &actor).unwrap(),
        confirm_transfer(&i, &c, &actor).unwrap()
    );
    let mut stale = c.clone();
    stale.expected_fingerprint = "stale".into();
    assert_eq!(
        confirm_transfer(&i, &stale, &actor).unwrap_err().0,
        "stale_transfer_confirmation"
    );
    let mut premature = c;
    premature.confirmed_ms = fixture::KNOWN;
    assert_eq!(
        confirm_transfer(&i, &premature, &actor).unwrap_err().0,
        "invalid_transfer_confirmation"
    );
}

#[test]
fn append_only_revision_revokes_the_old_binding_and_activates_one_exact_replacement() {
    use nanfeng_core::portfolio_projection::ProjectionActor;
    let (mut q, mut i) = fixture::fixture(None);
    let mut replacement = fixture::command(&i.accounts);
    replacement.id = fixture::id(51301);
    replacement.confirmed_ms = fixture::KNOWN + 3;
    replacement.reason = "Human confirmed the corrected binding".into();
    let request = TransferRevisionRequest {
        owner: fixture::id(15000),
        revoke_approval_id: fixture::id(51300),
        replacement: Some(replacement),
    };
    let preview = preview_transfer_revision(&i.accounts, &i.approvals, &[], &request).unwrap();
    let command = ConfirmTransferRevision {
        id: fixture::id(51310),
        request,
        expected_fingerprint: preview.input_fingerprint,
        confirmed_ms: fixture::KNOWN + 3,
        reason: "Human revoked the mistaken confirmation and replaced it atomically".into(),
    };
    let revision = confirm_transfer_revision(
        &i.accounts,
        &i.approvals,
        &[],
        &command,
        &ProjectionActor::Human {
            user_id: fixture::id(15000),
        },
    )
    .unwrap();
    i.revisions.push(revision.clone());
    q.approval_ids = vec![fixture::id(51301)];
    for flow in &mut q.flows[..2] {
        flow.kind = BoundaryKind::Internal {
            approval_id: fixture::id(51301),
        };
    }
    assert_eq!(calculate(&q, &i).status, PortfolioReturnStatus::Certified);
    let mut old = q.clone();
    old.approval_ids = vec![fixture::id(51300)];
    for flow in &mut old.flows[..2] {
        flow.kind = BoundaryKind::Internal {
            approval_id: fixture::id(51300),
        };
    }
    unavailable(&old, &i, "approval");
    assert!(
        preview_transfer_revision(&i.accounts, &i.approvals, &[revision], &command.request)
            .is_err()
    );
}

#[test]
fn revision_requires_owner_exact_preview_active_target_and_acyclic_history() {
    use nanfeng_core::portfolio_projection::ProjectionActor;
    let (q, mut i) = fixture::fixture(None);
    let request = TransferRevisionRequest {
        owner: fixture::id(15000),
        revoke_approval_id: fixture::id(51300),
        replacement: None,
    };
    let preview = preview_transfer_revision(&i.accounts, &i.approvals, &[], &request).unwrap();
    let mut command = ConfirmTransferRevision {
        id: fixture::id(51310),
        request,
        expected_fingerprint: preview.input_fingerprint,
        confirmed_ms: fixture::KNOWN + 3,
        reason: "Human revoked the incorrect binding without replacement".into(),
    };
    assert_eq!(
        confirm_transfer_revision(
            &i.accounts,
            &i.approvals,
            &[],
            &command,
            &ProjectionActor::Automated
        )
        .unwrap_err()
        .0,
        "human_required"
    );
    let expected = command.expected_fingerprint.clone();
    command.expected_fingerprint = "stale".into();
    assert!(
        confirm_transfer_revision(
            &i.accounts,
            &i.approvals,
            &[],
            &command,
            &ProjectionActor::Human {
                user_id: fixture::id(15000)
            }
        )
        .is_err()
    );
    command.expected_fingerprint = expected;
    let mut self_replacing = fixture::command(&i.accounts);
    self_replacing.id = fixture::id(51310);
    self_replacing.confirmed_ms = fixture::KNOWN + 3;
    let self_request = TransferRevisionRequest {
        owner: fixture::id(15000),
        revoke_approval_id: fixture::id(51300),
        replacement: Some(self_replacing),
    };
    let self_preview =
        preview_transfer_revision(&i.accounts, &i.approvals, &[], &self_request).unwrap();
    let self_command = ConfirmTransferRevision {
        id: fixture::id(51310),
        request: self_request,
        expected_fingerprint: self_preview.input_fingerprint,
        confirmed_ms: fixture::KNOWN + 3,
        reason: "Human attempted a cyclic identifier reuse".into(),
    };
    assert!(
        confirm_transfer_revision(
            &i.accounts,
            &i.approvals,
            &[],
            &self_command,
            &ProjectionActor::Human {
                user_id: fixture::id(15000)
            }
        )
        .is_err()
    );
    let revision = confirm_transfer_revision(
        &i.accounts,
        &i.approvals,
        &[],
        &command,
        &ProjectionActor::Human {
            user_id: fixture::id(15000),
        },
    )
    .unwrap();
    assert!(
        preview_transfer_revision(
            &i.accounts,
            &i.approvals,
            std::slice::from_ref(&revision),
            &command.request
        )
        .is_err()
    );
    i.revisions.push(revision);
    unavailable(&q, &i, "approval");
    i.revisions[0].confirmed_by = fixture::id(42);
    unavailable(&q, &i, "transfer_revision");
}

#[test]
fn transfer_matching_requires_settlement_sign_scope_date_and_exact_direct_fx() {
    use nanfeng_core::{
        events::{Action, Journal},
        fx_reporting, strict_returns,
    };
    let i = fixture::accounts(None);
    let base = fixture::pair();
    for case in 0..6 {
        let mut q = base.clone();
        match case {
            0 => q.settled = false,
            1 => q.zero_fees_confirmed = false,
            2 => q.credit.owner = fixture::id(42),
            3 => q.credit.currency = "USD".into(),
            4 => std::mem::swap(&mut q.debit, &mut q.credit),
            _ => q.credit = q.debit.clone(),
        };
        assert!(preview_transfer(&i, &q).is_err(), "case {case}");
    }
    let mut bad = i.clone();
    bad.fx.rates[1].rate = Some("0.8".parse().unwrap());
    assert_eq!(
        preview_transfer(&bad, &base).unwrap_err().0,
        "transfer_amount_currency_or_fx_mismatch"
    );
    let mut bad = i.clone();
    let report = &mut bad.members[1].snapshot.as_mut().unwrap().report;
    let mut inputs = report.inputs.clone();
    let mut source = inputs.returns[0].clone();
    for record in &mut source.records {
        if record.event.id == fixture::id(51601) {
            let Action::Record { fact } = &mut record.event.action else {
                panic!()
            };
            fact.order = 2;
        }
    }
    for value in &mut source.spec.analysis.valuations {
        if value.at.effective_ms == fixture::MID {
            value.at.order = 2;
        }
    }
    let mut journal = Journal::new(fixture::context(1)).unwrap();
    for record in &source.records {
        journal
            .push(record.event.clone(), record.seq, record.recorded_ms)
            .unwrap();
    }
    inputs.cash[0].records = journal.records().to_vec();
    inputs.returns[0] = strict_returns::analyze(&journal, &source.spec).unwrap();
    *report = fx_reporting::report(&report.request, &inputs).unwrap();
    assert_eq!(
        preview_transfer(&bad, &base).unwrap_err().0,
        "transfer_sign_date_or_order_mismatch"
    );
}

#[test]
fn unknown_partial_duplicate_and_forged_approvals_never_net_to_external_flows() {
    let (q, i) = fixture::fixture(None);
    let mut x = q.clone();
    x.flows[0].kind = BoundaryKind::Unknown;
    unavailable(&x, &i, "boundary_unknown");
    let mut x = q.clone();
    x.flows[1].kind = BoundaryKind::External;
    unavailable(&x, &i, "partial_transfer_matching");
    let mut x = q.clone();
    x.flows[1] = x.flows[0].clone();
    unavailable(&x, &i, "duplicate_or_unknown");
    let mut x = q.clone();
    x.flows.pop();
    unavailable(&x, &i, "boundary_incomplete");
    let mut x = q.clone();
    x.approval_ids.push(x.approval_ids[0].clone());
    unavailable(&x, &i, "missing_or_duplicate");
    let mut bad = i.clone();
    bad.approvals[0].confirmed_by = fixture::id(42);
    unavailable(&q, &bad, "invalid_or_stale");
    let mut bad = i.clone();
    bad.approvals.clear();
    unavailable(&q, &bad, "missing_or_duplicate");
}

#[test]
fn every_grid_row_requires_complete_confirmed_same_time_account_values() {
    let (q, i) = fixture::fixture(None);
    for case in 0..10 {
        let mut x = q.clone();
        match case {
            0 => {
                x.grid.pop();
            }
            1 => {
                x.grid[0].values.pop();
            }
            2 => x.grid[0].values[0].confirmed_by = fixture::id(42),
            3 => x.grid[0].values[0].recorded_ms = fixture::KNOWN + 1,
            4 => x.grid[0].values[0].value = "999".parse().unwrap(),
            5 => x.grid[1].at.order_domain = "unrelated".into(),
            6 => x.grid[3].values[1].context.owner = fixture::id(42),
            7 => x.grid[4].values[1].value = "2300".parse().unwrap(),
            8 => x.grid[0].values[1] = x.grid[0].values[0].clone(),
            _ => x.grid[1].at.effective_ms += 1,
        };
        unavailable(&x, &i, "");
    }
}

#[test]
fn late_missing_conflicting_fx_and_incomplete_accounts_block_without_rewriting_frozen_inputs() {
    let (q, i) = fixture::fixture(None);
    let old = calculate(&q, &i);
    let mut bad = i.clone();
    bad.accounts.members[1]
        .source_issues
        .push("uncovered_account_cash_prefix".into());
    unavailable(&q, &bad, "account_boundary_unavailable");
    let mut bad = i.clone();
    bad.accounts.fx.rates.remove(1);
    unavailable(&q, &bad, "");
    let mut late = i.clone();
    let mut rate = late.accounts.fx.rates[1].clone();
    rate.id = fixture::id(51250);
    rate.rate = Some("0.8".parse().unwrap());
    rate.recorded_ms = fixture::KNOWN - 1;
    let mut context = late.accounts.fx.contexts[1].clone();
    context.id = fixture::id(51251);
    context.observation_id = rate.id.clone();
    context.recorded_ms = fixture::KNOWN;
    late.accounts.fx.rates.push(rate);
    late.accounts.fx.contexts.push(context);
    unavailable(&q, &late, "");
    late.accounts.fx.rates.last_mut().unwrap().recorded_ms = fixture::KNOWN + 1;
    late.accounts.fx.contexts.last_mut().unwrap().recorded_ms = fixture::KNOWN + 2;
    let future = calculate(&q, &late);
    assert_eq!(
        future.status,
        PortfolioReturnStatus::Certified,
        "{:?}",
        future.issues
    );
    assert_eq!(future.money_pnl, old.money_pnl);
    assert_eq!(future.twr, old.twr);
    assert_eq!(future.xirr, old.xirr);
    assert_eq!(old, calculate(&q, &i));
}

#[test]
fn multiple_roots_and_no_root_are_diagnostics_never_a_single_portfolio_rate() {
    for (w, d, multiple) in [(460, 464, true), (400, 600, false)] {
        let (q, i) = fixture::fixture(Some((w, d)));
        let r = calculate(&q, &i);
        unavailable(&q, &i, "portfolio_xirr_not_unique");
        if multiple {
            let Some(StrictXirrStatus::MultipleRoots { roots }) = r.solver_diagnostic else {
                panic!("{:?} {:?}", r.issues, r.solver_diagnostic)
            };
            assert_eq!(roots.len(), 2);
            for (root, expected) in roots.iter().zip(["0.1", "0.2"]) {
                let value: rust_decimal::Decimal = expected.parse().unwrap();
                assert!(
                    root.lower
                        .to_string()
                        .parse::<rust_decimal::Decimal>()
                        .unwrap()
                        <= value
                );
                assert!(
                    root.upper
                        .to_string()
                        .parse::<rust_decimal::Decimal>()
                        .unwrap()
                        >= value
                );
            }
        } else {
            assert_eq!(r.solver_diagnostic, Some(StrictXirrStatus::NoRootInRange));
        }
    }
}
