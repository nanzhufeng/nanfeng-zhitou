//! Owner-scoped currency definitions and account lifecycle. No money rounding.
use crate::identity::valid_id;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AccountError {
    #[error("账户或币种定义无效")]
    Invalid,
    #[error("账户与币种不属于同一所有者或币种不匹配")]
    ContextMismatch,
    #[error("币种未启用")]
    CurrencyDisabled,
    #[error("账户未启用或已经关闭")]
    AccountInactive,
    #[error("生命周期版本已变化，请读取当前状态")]
    RevisionConflict,
    #[error("不允许此生命周期变更")]
    InvalidTransition,
}
pub fn valid_currency_code(code: &str) -> bool {
    (3..=12).contains(&code.len())
        && code
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}
fn valid_time(time: i64) -> bool {
    (0..=253_402_300_799_999).contains(&time)
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Currency {
    pub owner: String,
    pub code: String,
    pub minor_unit: u8,
    pub enabled: bool,
    pub revision: u32,
    #[serde(with = "crate::integer_text")]
    pub changed_ms: i64,
}
impl Currency {
    pub fn register(
        owner: String,
        code: String,
        minor_unit: u8,
        changed_ms: i64,
    ) -> Result<Self, AccountError> {
        let value = Self {
            owner,
            code,
            minor_unit,
            enabled: false,
            revision: 1,
            changed_ms,
        };
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<(), AccountError> {
        if !valid_id(&self.owner)
            || !valid_currency_code(&self.code)
            || self.minor_unit > 28
            || self.revision == 0
            || !valid_time(self.changed_ms)
        {
            return Err(AccountError::Invalid);
        }
        Ok(())
    }
    pub fn change_enabled(
        &self,
        expected: u32,
        enabled: bool,
        changed_ms: i64,
    ) -> Result<Self, AccountError> {
        self.validate()?;
        if !valid_time(changed_ms) {
            return Err(AccountError::Invalid);
        }
        if expected.checked_add(1) == Some(self.revision)
            && self.enabled == enabled
            && self.changed_ms == changed_ms
        {
            return Ok(self.clone());
        }
        if expected != self.revision {
            return Err(AccountError::RevisionConflict);
        }
        if enabled == self.enabled {
            return Err(AccountError::InvalidTransition);
        }
        Ok(Self {
            enabled,
            revision: self.revision.checked_add(1).ok_or(AccountError::Invalid)?,
            changed_ms,
            ..self.clone()
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountState {
    Draft,
    Active,
    Closed,
}
impl AccountState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Closed => "closed",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    pub owner: String,
    pub id: String,
    pub currency: String,
    pub state: AccountState,
    pub revision: u32,
    pub currency_revision: u32,
    #[serde(with = "crate::integer_text")]
    pub changed_ms: i64,
}
impl Account {
    pub fn open(
        owner: String,
        id: String,
        currency: &Currency,
        changed_ms: i64,
    ) -> Result<Self, AccountError> {
        currency.validate()?;
        if currency.owner != owner {
            return Err(AccountError::ContextMismatch);
        }
        if !currency.enabled {
            return Err(AccountError::CurrencyDisabled);
        }
        let account = Self {
            owner,
            id,
            currency: currency.code.clone(),
            state: AccountState::Draft,
            revision: 1,
            currency_revision: currency.revision,
            changed_ms,
        };
        account.validate()?;
        Ok(account)
    }
    pub fn validate(&self) -> Result<(), AccountError> {
        if !valid_id(&self.owner)
            || !valid_id(&self.id)
            || !valid_currency_code(&self.currency)
            || self.revision == 0
            || self.currency_revision == 0
            || !valid_time(self.changed_ms)
        {
            return Err(AccountError::Invalid);
        }
        Ok(())
    }
    fn context(&self, currency: &Currency) -> Result<(), AccountError> {
        self.validate()?;
        currency.validate()?;
        if self.owner != currency.owner || self.currency != currency.code {
            return Err(AccountError::ContextMismatch);
        }
        Ok(())
    }
    pub fn validate_write(&self, currency: &Currency) -> Result<(), AccountError> {
        self.context(currency)?;
        if self.state != AccountState::Active {
            return Err(AccountError::AccountInactive);
        }
        if !currency.enabled {
            return Err(AccountError::CurrencyDisabled);
        }
        Ok(())
    }
    pub fn transition(
        &self,
        expected: u32,
        state: AccountState,
        currency: &Currency,
        changed_ms: i64,
    ) -> Result<Self, AccountError> {
        self.context(currency)?;
        if !valid_time(changed_ms) {
            return Err(AccountError::Invalid);
        }
        if expected.checked_add(1) == Some(self.revision)
            && self.state == state
            && self.changed_ms == changed_ms
        {
            return Ok(self.clone());
        }
        if expected != self.revision {
            return Err(AccountError::RevisionConflict);
        }
        match (self.state, state) {
            (AccountState::Draft, AccountState::Active) => {
                if !currency.enabled {
                    return Err(AccountError::CurrencyDisabled);
                }
            }
            (AccountState::Draft | AccountState::Active, AccountState::Closed) => {}
            _ => return Err(AccountError::InvalidTransition),
        }
        Ok(Self {
            state,
            revision: self.revision.checked_add(1).ok_or(AccountError::Invalid)?,
            currency_revision: currency.revision,
            changed_ms,
            ..self.clone()
        })
    }
}
