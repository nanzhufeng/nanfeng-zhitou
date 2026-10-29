use nanfeng_core::trade_executions::TradeSide;
use nanfeng_storage::{
    credentials::{CredentialError, KeyId, KeyRepository},
    engineering_ledger::{Input, Ledger},
    vault::DatabaseKey,
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

// Disposable random fixture credentials, never an authentication adapter or runtime store.
struct FixtureKeys(PathBuf);
impl KeyRepository for FixtureKeys {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).unwrap();
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.0.join(id.to_string()))
            .map_err(|_| CredentialError::AlreadyExists)?;
        f.write_all(&bytes).unwrap();
        Ok(DatabaseKey::from_bytes(bytes))
    }
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let b = std::fs::read(self.0.join(id.to_string())).map_err(|_| CredentialError::Missing)?;
        DatabaseKey::from_secret(&b).map_err(|_| CredentialError::Unavailable)
    }
}
fn keys(dir: &Path) -> Arc<FixtureKeys> {
    Arc::new(FixtureKeys(dir.into()))
}
fn opening(value: &str) -> Input {
    Input::Account {
        label: "隔离账户".into(),
        opening: value.parse().unwrap(),
        opening_ms: 10,
        evidence: "人工明确期初".into(),
    }
}
fn cash(account: &str, value: &str) -> Input {
    Input::Cash {
        account: account.into(),
        amount: value.parse().unwrap(),
        effective_ms: 20,
        order: 1,
        evidence: "现金来源依据".into(),
    }
}
// Keep independent golden inputs explicit; this is only a fixture constructor.
#[allow(clippy::too_many_arguments)]
fn trade(
    account: &str,
    side: TradeSide,
    q: &str,
    p: &str,
    fee: &str,
    tax: &str,
    at: i64,
    settlement: i64,
) -> Input {
    Input::Trade {
        account: account.into(),
        side,
        quantity: q.parse().unwrap(),
        price: p.parse().unwrap(),
        fee: fee.parse().unwrap(),
        tax: tax.parse().unwrap(),
        trade_ms: at,
        settlement_ms: settlement,
        evidence: "人工成交依据".into(),
    }
}
fn confirm(l: &mut Ledger<FixtureKeys>, input: Input) -> String {
    let p = l.preview(input, 100).unwrap();
    l.confirm(&p.token, 100).unwrap();
    p.token
}

#[test]
fn preview_cancel_exact_money_duplicate_and_reopen() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("ledger");
    let mut l = Ledger::open(&root, keys(d.path()), true).unwrap();
    let p = l
        .preview(opening("9007199254740993.12345678"), 100)
        .unwrap();
    assert!(l.accounts().unwrap().is_empty());
    l.cancel(&p.token).unwrap();
    assert!(l.confirm(&p.token, 100).is_err());
    let a = confirm(&mut l, opening("9007199254740993.12345678"));
    let p = l.preview(cash(&a, "0.00000001"), 100).unwrap();
    assert_eq!(p.result.view.cash.to_string(), "9007199254740993.12345679");
    assert!(l.read(&a, 100).unwrap().cash_events.is_empty());
    assert!(l.confirm("wrong-token", 100).is_err());
    assert!(!l.confirm(&p.token, 100).unwrap().already_confirmed);
    assert!(l.confirm(&p.token, 100).unwrap().already_confirmed);
    let mut next = cash(&a, "123");
    if let Input::Cash { order, .. } = &mut next {
        *order = 2;
    }
    let canceled = l.preview(next, 100).unwrap();
    l.cancel(&canceled.token).unwrap();
    drop(l);
    let mut reopened = Ledger::open(&root, keys(d.path()), false).unwrap();
    let result = reopened.confirm(&p.token, 101).unwrap();
    assert!(result.already_confirmed);
    assert_eq!(result.result.cash_events.len(), 1);
    assert_eq!(
        result.result.view.cash.to_string(),
        "9007199254740993.12345679"
    );
    assert!(reopened.confirm(&canceled.token, 101).is_err());
    assert!(
        reopened
            .read("00000000000000000000000000000000", 101)
            .is_err()
    );
}

#[test]
fn manual_cash_buy_sell_and_fee_tax_replay_independent_golden_values() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("ledger");
    let mut l = Ledger::open(&root, keys(d.path()), true).unwrap();
    let a = confirm(&mut l, opening("1000"));
    confirm(&mut l, cash(&a, "100.25"));
    confirm(
        &mut l,
        trade(&a, TradeSide::Buy, "2", "12.5", "0.1", "0.05", 30, 31),
    );
    let v = l.read(&a, 100).unwrap();
    assert_eq!(v.view.cash.to_string(), "1075.1");
    assert_eq!(v.view.positions[0].book_cost.to_string(), "25.15");
    confirm(
        &mut l,
        trade(&a, TradeSide::Sell, "1", "20", "0.2", "0", 40, 41),
    );
    let v = l.read(&a, 100).unwrap();
    assert_eq!(v.view.cash.to_string(), "1094.9");
    assert_eq!(v.view.positions[0].settled_quantity.to_string(), "1");
    assert_eq!(v.view.positions[0].book_cost.to_string(), "12.575");
    assert_eq!(v.view.positions[0].realized_pnl.to_string(), "7.225");
    assert!(
        l.preview(trade(&a, TradeSide::Sell, "2", "20", "0", "0", 50, 51), 100)
            .is_err()
    );
    drop(l);
    let mut l = Ledger::open(&root, keys(d.path()), false).unwrap();
    assert_eq!(
        serde_json::to_value(l.read(&a, 100).unwrap()).unwrap(),
        serde_json::to_value(v).unwrap()
    );
}

#[test]
fn future_settlement_and_cancel_keep_facts_separate() {
    let d = tempfile::tempdir().unwrap();
    let mut l = Ledger::open(&d.path().join("ledger"), keys(d.path()), true).unwrap();
    let a = confirm(&mut l, opening("100"));
    confirm(
        &mut l,
        trade(&a, TradeSide::Buy, "1", "10", "0", "0", 30, 200),
    );
    let v = l.read(&a, 100).unwrap();
    assert_eq!(v.view.cash.to_string(), "100");
    assert_eq!(v.view.positions[0].unsettled_quantity.to_string(), "1");
    assert!(v.cash_events.is_empty());
    assert_eq!(l.read(&a, 200).unwrap().view.cash.to_string(), "90");
    let mut invalid = cash(&a, "1");
    if let Input::Cash { effective_ms, .. } = &mut invalid {
        *effective_ms = 10;
    }
    assert!(l.preview(invalid, 100).is_err());
}

#[test]
fn net_trade_effects_do_not_overflow_when_large_balance_cancels() {
    let d = tempfile::tempdir().unwrap();
    let mut l = Ledger::open(&d.path().join("ledger"), keys(d.path()), true).unwrap();
    let a = confirm(&mut l, opening("79228162514264337593543950330"));
    confirm(
        &mut l,
        trade(&a, TradeSide::Buy, "1", "10", "0", "0", 30, 60),
    );
    confirm(
        &mut l,
        trade(&a, TradeSide::Sell, "1", "10", "0", "0", 40, 50),
    );
    assert_eq!(
        l.read(&a, 100).unwrap().view.cash.to_string(),
        "79228162514264337593543950330"
    );
}

#[test]
fn missing_keys_existing_root_never_reinitializes_and_ipc_owner_is_rejected() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("ledger");
    let mut l = Ledger::open(&root, keys(d.path()), true).unwrap();
    let a = confirm(&mut l, opening("8"));
    drop(l);
    let absent = tempfile::tempdir().unwrap();
    assert!(Ledger::open(&root, keys(absent.path()), true).is_err());
    let mut l = Ledger::open(&root, keys(d.path()), false).unwrap();
    assert_eq!(l.read(&a, 100).unwrap().view.cash.to_string(), "8");
    assert!(serde_json::from_value::<Input>(serde_json::json!({"kind":"cash","owner":"forged","account":a,"amount":"1","effective_ms":20,"evidence":"x"})).is_err());
}

#[test]
fn child_process_entry() {
    let Ok(mode) = std::env::var("NF_LEDGER_TEST_MODE") else {
        return;
    };
    let base = PathBuf::from(std::env::var_os("NF_LEDGER_TEST_ROOT").unwrap());
    let root = base.join("ledger");
    if mode == "locked" {
        match Ledger::open(&root, keys(&base), false) {
            Err(e) => assert!(e.contains("另一个程序")),
            Ok(_) => panic!("second process entered leased vault"),
        }
        return;
    }
    let mut l = Ledger::open(&root, keys(&base), false).unwrap();
    let a = l.accounts().unwrap()[0].id.clone();
    if mode == "commit-exit" {
        let token = confirm(&mut l, cash(&a, "2.50"));
        std::fs::write(base.join("receipt"), token).unwrap();
        std::process::exit(83);
    }
    let token = std::fs::read_to_string(base.join("receipt")).unwrap();
    let receipt = l.recent_receipt(100).unwrap().unwrap();
    assert_eq!(receipt.token, token);
    assert!(receipt.committed);
    let r = l.confirm(&token, 100).unwrap();
    assert!(r.already_confirmed);
    assert_eq!(r.result.view.cash.to_string(), "12.5");
    assert_eq!(r.result.cash_events.len(), 1);
}
#[test]
fn process_lease_lost_reply_and_restart_recovery() {
    let d = tempfile::tempdir().unwrap();
    let mut l = Ledger::open(&d.path().join("ledger"), keys(d.path()), true).unwrap();
    confirm(&mut l, opening("10"));
    let run = |mode: &str| {
        let mut c = std::process::Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "child_process_entry"])
            .env("NF_LEDGER_TEST_MODE", mode)
            .env("NF_LEDGER_TEST_ROOT", d.path());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x08000000);
        }
        c.output().unwrap()
    };
    let output = run("locked");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    drop(l);
    assert_eq!(run("commit-exit").status.code(), Some(83));
    let output = run("read");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
