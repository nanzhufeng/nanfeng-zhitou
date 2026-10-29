use nanfeng_core::accounts::*;
fn id(n: u32) -> String {
    format!("{n:032x}")
}
#[test]
fn owner_currency_and_account_states_gate_writes_and_keep_history() {
    let disabled = Currency::register(id(1), "USD".into(), 2, 100).unwrap();
    assert!(Account::open(id(1), id(2), &disabled, 100).is_err());
    let currency = disabled.change_enabled(1, true, 100).unwrap();
    assert!(Account::open(id(3), id(2), &currency, 100).is_err());
    let opened = Account::open(id(1), id(2), &currency, 100).unwrap();
    assert_eq!(opened.state, AccountState::Draft);
    assert!(opened.validate_write(&currency).is_err());
    let active = opened
        .transition(1, AccountState::Active, &currency, 99)
        .unwrap();
    active.validate_write(&currency).unwrap();
    assert!(
        active
            .transition(1, AccountState::Closed, &currency, 100)
            .is_err()
    );
    let closed = active
        .transition(2, AccountState::Closed, &currency, 100)
        .unwrap();
    assert!(closed.validate_write(&currency).is_err());
    assert!(
        closed
            .transition(3, AccountState::Active, &currency, 101)
            .is_err()
    );
    assert!(
        active
            .validate_write(&currency.change_enabled(2, false, 101).unwrap())
            .is_err()
    );
}
#[test]
fn currency_precision_is_metadata_and_invalid_definitions_fail() {
    assert!(Currency::register(id(1), "USD".into(), 29, 100).is_err());
    assert!(Currency::register(id(1), " usd ".into(), 2, 100).is_err());
    let c = Currency::register(id(1), "JPY".into(), 0, 100).unwrap();
    assert_eq!(c.minor_unit, 0);
    assert!(c.change_enabled(2, true, 100).is_err());
}
