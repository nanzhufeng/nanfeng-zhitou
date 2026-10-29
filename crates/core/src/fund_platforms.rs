use crate::identity::valid_id;
use serde::{Deserialize, Serialize};
pub const MAX_TIME_MS: i64 = 253_402_300_799_999;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum FundPlatform {
    Southern,
    Ccb,
    Huaan,
    InvescoGreatWall,
    Gf,
    Registered([u8; 16]),
}
impl FundPlatform {
    pub fn institution_id(self) -> Option<String> {
        match self { Self::Registered(bytes) => Some(bytes.iter().map(|v| format!("{v:02x}")).collect()), _ => None }
    }
    pub fn valid(self) -> bool { !matches!(self, Self::Registered(bytes) if bytes == [0; 16]) }
}
impl From<FundPlatform> for String {
    fn from(value: FundPlatform) -> Self {
        match value {
            FundPlatform::Southern => "southern".into(), FundPlatform::Ccb => "ccb".into(),
            FundPlatform::Huaan => "huaan".into(), FundPlatform::InvescoGreatWall => "invesco_great_wall".into(),
            FundPlatform::Gf => "gf".into(), FundPlatform::Registered(_) => format!("institution_{}", value.institution_id().unwrap()),
        }
    }
}
impl TryFrom<String> for FundPlatform {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(match value.as_str() {
            "southern" => Self::Southern, "ccb" => Self::Ccb, "huaan" => Self::Huaan,
            "invesco_great_wall" => Self::InvescoGreatWall, "gf" => Self::Gf,
            other => {
                let id=other.strip_prefix("institution_").ok_or("基金购买渠道标识无效")?;
                if id.len()!=32 || !id.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)) { return Err("基金购买渠道标识无效".into()); }
                let mut bytes=[0;16];
                for (i,byte) in bytes.iter_mut().enumerate(){ *byte=u8::from_str_radix(&id[i*2..i*2+2],16).map_err(|_|"基金购买渠道标识无效")?; }
                let platform=Self::Registered(bytes);if !platform.valid(){return Err("基金购买渠道标识无效".into());}platform
            }
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundPlatformCapability {
    ImportFile,
    ManualConfirmation,
    OfficialNav,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FundPlatformProfile {
    pub id: String,
    pub platform: FundPlatform,
    pub account_reference: String,
    pub capabilities: Vec<FundPlatformCapability>,
    pub enabled: bool,
    pub consent_version: String,
    pub recorded_ms: i64,
    pub source_summary: String,
}
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FundPlatformError {
    #[error("基金平台配置无效或未授权")]
    Invalid,
}
fn safe_summary(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 160
        && !v.contains("://")
        && !v.contains('@')
        && !v.to_ascii_lowercase().contains("token")
        && !v.to_ascii_lowercase().contains("password")
}
impl FundPlatformProfile {
    pub fn validate(&self) -> Result<(), FundPlatformError> {
        if !self.platform.valid()
            || !valid_id(&self.id)
            || !valid_id(&self.account_reference)
            || self.capabilities.is_empty()
            || !self.capabilities.windows(2).all(|p| p[0] < p[1])
            || self.consent_version.is_empty()
            || self.consent_version.len() > 64
            || !(0..=MAX_TIME_MS).contains(&self.recorded_ms)
            || !safe_summary(&self.source_summary)
        {
            return Err(FundPlatformError::Invalid);
        };
        Ok(())
    }
    pub fn authorizes(&self, capability: FundPlatformCapability) -> bool {
        self.enabled && self.capabilities.contains(&capability)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registered_sales_channels_keep_legacy_wire_and_distinct_identity() {
        for tag in ["southern", "ccb", "huaan", "invesco_great_wall", "gf"] {
            let wire = format!("\"{tag}\"");
            let value: FundPlatform = serde_json::from_str(&wire).unwrap();
            assert_eq!(serde_json::to_string(&value).unwrap(), wire);
        }
        let a = "institution_11111111111111111111111111111111";
        let b = "institution_22222222222222222222222222222222";
        let first: FundPlatform = serde_json::from_value(serde_json::json!(a)).unwrap();
        let second: FundPlatform = serde_json::from_value(serde_json::json!(b)).unwrap();
        assert_ne!(first, second);
        assert_eq!(serde_json::to_value(first).unwrap(), serde_json::json!(a));
        for invalid in ["alipay", "institution_", "institution_00000000000000000000000000000000", "institution_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"] {
            assert!(serde_json::from_value::<FundPlatform>(serde_json::json!(invalid)).is_err());
        }
    }
}
