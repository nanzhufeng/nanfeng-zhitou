use nanfeng_core::{
    events::{AccountContext, Evidence},
    term_deposits::{CashRoot, DepositStatus, Settlement, SettlementKind, Terms, project},
};

const DAY: i64 = 86_400_000;

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn context() -> AccountContext {
    AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    }
}

fn evidence(n: u32) -> Evidence {
    Evidence {
        source: "isolated bank statement".into(),
        natural_key: format!("deposit-{n}"),
        version: "1".into(),
        raw: format!("synthetic evidence {n}").into_bytes(),
    }
}

fn terms() -> Terms {
    Terms {
        id: id(10),
        context: context(),
        principal: "1000".parse().unwrap(),
        opened_ms: DAY,
        maturity_ms: 31 * DAY,
        funding_cash_root: id(20),
        evidence: evidence(1),
    }
}

fn cash(n: u32, amount: &str, day: i64) -> CashRoot {
    CashRoot {
        id: id(n),
        context: context(),
        amount: amount.parse().unwrap(),
        effective_ms: day * DAY,
        active: true,
    }
}

#[test]
fn principal_remains_an_asset_until_an_actual_maturity_receipt_is_confirmed() {
    let open = terms();
    let funding = cash(20, "-1000", 1);
    let active = project(&open, &funding, None, None, 10 * DAY).unwrap();
    assert_eq!(active.status, DepositStatus::Active);
    assert_eq!(active.outstanding_principal.to_string(), "1000");
    assert_eq!(active.actual_interest, None);
    let due = project(&open, &funding, None, None, 32 * DAY).unwrap();
    assert_eq!(due.status, DepositStatus::MaturedAwaitingReceipt);
    assert_eq!(due.outstanding_principal.to_string(), "1000");
    assert_eq!(
        due.actual_interest, None,
        "contractual interest is not actual credited interest"
    );
}

#[test]
fn maturity_requires_exact_principal_interest_tax_and_matching_confirmed_cash() {
    let open = terms();
    let funding = cash(20, "-1000", 1);
    let settlement = Settlement {
        id: id(30),
        deposit_id: open.id.clone(),
        kind: SettlementKind::Matured,
        settled_ms: 31 * DAY,
        interest: "12.50".parse().unwrap(),
        tax: "2.50".parse().unwrap(),
        penalty: "0".parse().unwrap(),
        receipt_cash_root: id(40),
        evidence: evidence(2),
    };
    let receipt = cash(40, "1010", 31);
    let closed = project(&open, &funding, Some(&settlement), Some(&receipt), 32 * DAY).unwrap();
    assert_eq!(closed.status, DepositStatus::ClosedMatured);
    assert_eq!(closed.outstanding_principal.to_string(), "0");
    assert_eq!(closed.actual_interest.unwrap().to_string(), "12.5");
    assert_eq!(closed.net_interest.unwrap().to_string(), "10");
    assert!(
        project(
            &open,
            &funding,
            Some(&settlement),
            Some(&cash(40, "1009", 31)),
            32 * DAY
        )
        .is_err()
    );
}

#[test]
fn early_withdrawal_is_explicit_and_cannot_reuse_the_funding_cash_root() {
    let open = terms();
    let funding = cash(20, "-1000", 1);
    let mut settlement = Settlement {
        id: id(31),
        deposit_id: open.id.clone(),
        kind: SettlementKind::EarlyWithdrawal,
        settled_ms: 15 * DAY,
        interest: "1".parse().unwrap(),
        tax: "0".parse().unwrap(),
        penalty: "5".parse().unwrap(),
        receipt_cash_root: id(41),
        evidence: evidence(3),
    };
    let early = project(
        &open,
        &funding,
        Some(&settlement),
        Some(&cash(41, "996", 15)),
        16 * DAY,
    )
    .unwrap();
    assert_eq!(early.status, DepositStatus::ClosedEarly);
    assert_eq!(early.net_interest.unwrap().to_string(), "-4");
    settlement.kind = SettlementKind::Matured;
    assert!(
        project(
            &open,
            &funding,
            Some(&settlement),
            Some(&cash(41, "996", 15)),
            16 * DAY
        )
        .is_err()
    );
    settlement.kind = SettlementKind::EarlyWithdrawal;
    settlement.receipt_cash_root = funding.id.clone();
    assert!(project(&open, &funding, Some(&settlement), Some(&funding), 16 * DAY).is_err());
}
