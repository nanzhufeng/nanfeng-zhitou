//! Offline connector capability declarations.  They authorize no network call and never hold
//! credentials, account identifiers, raw responses, or an instruction to write a broker account.
use serde::{Deserialize, Serialize};

pub const CONNECTOR_CAPABILITY_VERSION: &str = "connector-capability-v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectorKind {
    IbkrOfficialExport,
    IbkrFlex,
    EastmoneyFile,
    EastmoneyQuoteEstimate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Market {
    Us,
    Cn,
    Hk,
    Fund,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Csv,
    Xml,
    QuoteEvidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    AccountSnapshot,
    CashBalance,
    Position,
    Trade,
    Fee,
    Tax,
    CorporateAction,
    Quote,
    Nav,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateFrequency {
    OnDemandFile,
    DailyReference,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Authorization {
    UserSelectedLocalFile,
    BrokerReadOnlyToken,
    PublicQuoteTerms,
}

/// The request vocabulary includes forbidden operations so a caller cannot express them as an
/// unspecified string or accidentally treat a configured connector as broadly authorized.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    ImportFile,
    ReadAccount,
    ReadPositions,
    ReadTrades,
    ReadCash,
    ReadQuoteEvidence,
    PlaceOrder,
    AmendOrder,
    CancelOrder,
    WriteAccount,
    TransferFunds,
    Unspecified,
}

impl Operation {
    fn is_read_or_import(self) -> bool {
        matches!(
            self,
            Self::ImportFile
                | Self::ReadAccount
                | Self::ReadPositions
                | Self::ReadTrades
                | Self::ReadCash
                | Self::ReadQuoteEvidence
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStatus {
    Declared,
    Verified,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectorCapability {
    pub version: String,
    pub kind: ConnectorKind,
    pub markets: Vec<Market>,
    pub formats: Vec<Format>,
    pub fields: Vec<Field>,
    /// The source's earliest and latest supported business times are not guessed here.
    pub time_coverage: String,
    pub update_frequency: UpdateFrequency,
    pub authorization: Authorization,
    pub allowed_operations: Vec<Operation>,
    /// Declared/configured is never a synonym for verified.
    pub verification_status: VerificationStatus,
    /// SHA-256 only, never the raw response or a credential.
    pub raw_response_fingerprint: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthorizationDecision {
    Allowed,
    DeniedForbidden,
    DeniedUndeclared,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CapabilityError {
    #[error("连接器能力声明无效")]
    Invalid,
}

fn sorted_unique<T: Ord>(values: &[T]) -> bool {
    !values.is_empty() && values.windows(2).all(|p| p[0] < p[1])
}
fn fingerprint(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|v| v.is_ascii_hexdigit() && !v.is_ascii_uppercase())
}

impl ConnectorCapability {
    pub fn validate(&self) -> Result<(), CapabilityError> {
        if self.version != CONNECTOR_CAPABILITY_VERSION
            || !sorted_unique(&self.markets)
            || !sorted_unique(&self.formats)
            || !sorted_unique(&self.fields)
            || !sorted_unique(&self.allowed_operations)
            || self.time_coverage.is_empty()
            || self
                .allowed_operations
                .iter()
                .any(|value| !value.is_read_or_import())
            || match self.verification_status {
                VerificationStatus::Declared => self.raw_response_fingerprint.is_some(),
                VerificationStatus::Verified => !self
                    .raw_response_fingerprint
                    .as_deref()
                    .is_some_and(fingerprint),
            }
        {
            return Err(CapabilityError::Invalid);
        }
        Ok(())
    }

    pub fn authorize(&self, operation: Operation) -> AuthorizationDecision {
        if !operation.is_read_or_import() {
            AuthorizationDecision::DeniedForbidden
        } else if self.allowed_operations.contains(&operation) {
            AuthorizationDecision::Allowed
        } else {
            AuthorizationDecision::DeniedUndeclared
        }
    }
}

/// The only built-in offline declarations.  They describe a future adapter boundary; each starts
/// as `declared`, so neither installation nor a saved configuration can claim live coverage.
pub fn declared_capability(kind: ConnectorKind) -> ConnectorCapability {
    let (markets, formats, fields, coverage, frequency, authorization, operations) = match kind {
        ConnectorKind::IbkrOfficialExport => (
            vec![Market::Us, Market::Hk],
            vec![Format::Csv],
            vec![
                Field::AccountSnapshot,
                Field::CashBalance,
                Field::Position,
                Field::Trade,
                Field::Fee,
                Field::Tax,
            ],
            "statement_period_declared_by_file",
            UpdateFrequency::OnDemandFile,
            Authorization::UserSelectedLocalFile,
            vec![Operation::ImportFile],
        ),
        ConnectorKind::IbkrFlex => (
            vec![Market::Us, Market::Hk],
            vec![Format::Csv, Format::Xml],
            vec![
                Field::AccountSnapshot,
                Field::CashBalance,
                Field::Position,
                Field::Trade,
                Field::Fee,
                Field::Tax,
            ],
            "report_period_declared_by_response",
            UpdateFrequency::Unknown,
            Authorization::BrokerReadOnlyToken,
            vec![
                Operation::ReadAccount,
                Operation::ReadPositions,
                Operation::ReadTrades,
                Operation::ReadCash,
            ],
        ),
        ConnectorKind::EastmoneyFile => (
            vec![Market::Cn, Market::Fund],
            vec![Format::Csv],
            vec![Field::CashBalance, Field::Position, Field::Trade],
            "statement_period_declared_by_file",
            UpdateFrequency::OnDemandFile,
            Authorization::UserSelectedLocalFile,
            vec![Operation::ImportFile],
        ),
        ConnectorKind::EastmoneyQuoteEstimate => (
            vec![Market::Cn, Market::Fund],
            vec![Format::QuoteEvidence],
            vec![Field::Quote, Field::Nav],
            "source_timestamp_declared_by_evidence",
            UpdateFrequency::DailyReference,
            Authorization::PublicQuoteTerms,
            vec![Operation::ReadQuoteEvidence],
        ),
    };
    ConnectorCapability {
        version: CONNECTOR_CAPABILITY_VERSION.into(),
        kind,
        markets,
        formats,
        fields,
        time_coverage: coverage.into(),
        update_frequency: frequency,
        authorization,
        allowed_operations: operations,
        verification_status: VerificationStatus::Declared,
        raw_response_fingerprint: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn declared() -> ConnectorCapability {
        ConnectorCapability {
            version: CONNECTOR_CAPABILITY_VERSION.into(),
            kind: ConnectorKind::IbkrOfficialExport,
            markets: vec![Market::Us],
            formats: vec![Format::Csv],
            fields: vec![Field::CashBalance, Field::Position, Field::Trade],
            time_coverage: "statement_period_declared_by_file".into(),
            update_frequency: UpdateFrequency::OnDemandFile,
            authorization: Authorization::UserSelectedLocalFile,
            allowed_operations: vec![Operation::ImportFile],
            verification_status: VerificationStatus::Declared,
            raw_response_fingerprint: None,
        }
    }
    #[test]
    fn declarations_never_authorize_broker_writes_or_upgrade_to_verified() {
        let value = declared();
        value.validate().unwrap();
        assert_eq!(
            value.authorize(Operation::ImportFile),
            AuthorizationDecision::Allowed
        );
        assert_eq!(
            value.authorize(Operation::PlaceOrder),
            AuthorizationDecision::DeniedForbidden
        );
        assert_eq!(
            value.authorize(Operation::ReadTrades),
            AuthorizationDecision::DeniedUndeclared
        );
        let mut invalid = value.clone();
        invalid.verification_status = VerificationStatus::Verified;
        assert!(invalid.validate().is_err());
        for kind in [
            ConnectorKind::IbkrOfficialExport,
            ConnectorKind::IbkrFlex,
            ConnectorKind::EastmoneyFile,
            ConnectorKind::EastmoneyQuoteEstimate,
        ] {
            let declared = declared_capability(kind);
            assert!(declared.validate().is_ok(), "{kind:?}");
            assert_eq!(declared.verification_status, VerificationStatus::Declared);
        }
    }
}
