//! Bind the provider's session response to the identity returned by login.
use nanfeng_core::auth::AuthenticatedSession;
use nanfeng_storage::identity_workspace::{ADAPTER, Profile};

pub(crate) fn bind(expected: &Profile, actual: Profile) -> Result<(Profile, AuthenticatedSession), String> {
    if actual.user_id != expected.user_id || actual.authority != expected.authority
        || actual.device_id != expected.device_id {
        return Err("IDENTITY_MISMATCH".into());
    }
    if actual.verified_ms <= 0 || actual.expires_ms <= actual.verified_ms {
        return Err("AUTH_SESSION_TIME_INVALID".into());
    }
    let session = AuthenticatedSession::new(actual.user_id.clone(), ADAPTER.into(),
        actual.device_id.clone(), actual.verified_ms).map_err(|_| "AUTH_PROTOCOL")?;
    Ok((actual, session))
}
