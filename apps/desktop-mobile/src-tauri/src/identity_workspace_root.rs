use std::{ffi::OsString, path::PathBuf};

#[cfg_attr(not(feature = "foundation-probe"), allow(dead_code))]
pub(crate) fn resolve_identity_client_base(
    default_base: PathBuf,
    probe_root: Option<OsString>,
) -> Result<PathBuf, String> {
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    if let Some(candidate) = crate::candidate_runtime::active() {
        return Ok(candidate.root.join("identity-client-v1"));
    }
    #[cfg(feature = "foundation-probe")]
    if let Some(root) = probe_root {
        let root = PathBuf::from(root);
        if !root.is_absolute() {
            return Err("工程隔离目录必须是绝对路径".into());
        }
        return Ok(root.join("identity-client-v1"));
    }
    #[cfg(not(feature = "foundation-probe"))]
    let _ = probe_root;
    Ok(default_base)
}

#[cfg(feature = "foundation-probe")]
pub(crate) fn configured_probe_root() -> Option<OsString> {
    std::env::var_os("NANFENG_FOUNDATION_PROBE_ROOT")
}

#[cfg(not(feature = "foundation-probe"))]
pub(crate) fn configured_probe_root() -> Option<OsString> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "foundation-probe")]
    #[test]
    fn foundation_probe_uses_an_absolute_isolated_root_that_can_be_created() {
        let temp = tempfile::tempdir().unwrap();
        let requested = temp.path().join("probe-root");
        let base = resolve_identity_client_base(
            temp.path().join("default-root"),
            Some(requested.clone().into_os_string()),
        )
        .unwrap();
        assert_eq!(base, requested.join("identity-client-v1"));
        std::fs::create_dir_all(&base).unwrap();
        assert!(base.is_dir());
    }

    #[cfg(feature = "foundation-probe")]
    #[test]
    fn foundation_probe_rejects_relative_and_empty_roots() {
        for root in [OsString::from("relative-root"), OsString::new()] {
            assert_eq!(
                resolve_identity_client_base(PathBuf::from("default-root"), Some(root)),
                Err("工程隔离目录必须是绝对路径".into())
            );
        }
    }

    #[cfg(not(feature = "foundation-probe"))]
    #[test]
    fn normal_build_ignores_the_probe_root() {
        assert!(configured_probe_root().is_none());
        let default_base = PathBuf::from("normal-default-root");
        assert_eq!(
            resolve_identity_client_base(
                default_base.clone(),
                Some(OsString::from("ignored-probe-root"))
            )
            .unwrap(),
            default_base
        );
    }
}
