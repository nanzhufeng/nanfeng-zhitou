//! Authoritative identity denial invalidates persistent device-auth reuse.
pub(crate) fn required(mode: &str, error: Option<&str>) -> bool {
    mode == "revoked" || matches!(error, Some(
        "DEVICE_REVOKED" | "SESSION_INVALID" | "SESSION_EXPIRED" | "GOOGLE_AUTH_REJECTED" |
        "GOOGLE_IDENTITY_REQUIRED" | "GOOGLE_EMAIL_UNVERIFIED" | "IDENTITY_MISMATCH"))
}

#[cfg(test)]
mod tests {
    use super::required;
    #[test]
    fn locked_response_with_authoritative_denial_cannot_retain_a_reusable_window() {
        assert!(required("locked", Some("DEVICE_REVOKED")));
        assert!(required("locked", Some("SESSION_INVALID")));
        assert!(required("locked", Some("SESSION_EXPIRED")));
        assert!(required("locked", Some("GOOGLE_AUTH_REJECTED")));
        assert!(required("locked", Some("GOOGLE_IDENTITY_REQUIRED")));
        assert!(required("locked", Some("GOOGLE_EMAIL_UNVERIFIED")));
        assert!(required("locked", Some("IDENTITY_MISMATCH")));
        assert!(required("revoked", None));
    }
    #[test]
    fn transport_failure_does_not_replace_identity_checks_with_extra_device_authentication() {
        assert!(!required("locked", None));
        assert!(!required("verification_pending", Some("NETWORK_UNAVAILABLE")));
        assert!(!required("offline", Some("CLOUD_NETWORK_UNAVAILABLE")));
        assert!(!required("offline", Some("RATE_LIMITED")));
    }
}
