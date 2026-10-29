//! Explicit USD(2) definition for synthetic tests, never a production default.
use nanfeng_core::{accounts::AccountState, events::AccountContext};
use nanfeng_storage::{accounts::*, events::JournalError, vault::EncryptedDatabase};
pub fn ready_account(db: &mut EncryptedDatabase, c: &AccountContext) -> Result<(), JournalError> {
    if c.currency != "USD" {
        return Err(JournalError::AccountMismatch);
    }
    let currency = register_currency(db, &c.owner, "USD", 2, 100)?;
    if !currency.enabled {
        set_currency_enabled(db, &c.owner, "USD", currency.revision, true, 100)?;
    }
    let account = open_account(db, &c.owner, &c.account, "USD", 100)?;
    if account.state == AccountState::Draft {
        set_account_state(
            db,
            &c.owner,
            &c.account,
            account.revision,
            AccountState::Active,
            100,
        )?;
    }
    Ok(())
}
