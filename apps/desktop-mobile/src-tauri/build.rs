fn main() {
    // Library test executables also reach Tauri window activation. They need the
    // same Common Controls v6 identity as the GUI, rather than System32 v5.82.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("windows-common-controls.manifest");
        println!("cargo:rerun-if-changed={}",manifest.display());
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}",manifest.display());
    }
    // tauri-build's generated Windows resources must follow changes to the ICO.
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=../src");
    println!("cargo:rerun-if-changed=../../../crates");
    println!("cargo:rerun-if-changed=../../identity-service/src");
    println!("cargo:rerun-if-changed=../../../Cargo.lock");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for part in ["HEAD", "index"] {
        if let Ok(output) = std::process::Command::new("git")
            .current_dir(root)
            .args(["rev-parse", "--git-path", part])
            .output()
        {
            if output.status.success() {
                let path = String::from_utf8_lossy(&output.stdout);
                println!("cargo:rerun-if-changed={}", path.trim());
            }
        }
    }
    let status = std::process::Command::new("git")
        .current_dir(root)
        .args(["status", "--porcelain", "--untracked-files=normal"])
        .output();
    let source_state = match status {
        Ok(result) if result.status.success() && result.stdout.is_empty() => "clean",
        Ok(result) if result.status.success() => "dirty",
        _ => "unknown",
    };
    // HEAD identifies the base revision; dirty inputs are reported separately,
    // never represented as a reproducible snapshot of that commit.
    let commit = std::process::Command::new("git")
                .current_dir(root)
                .args(["rev-parse", "HEAD"])
                .output()
                .ok()
        .filter(|result| result.status.success())
        .map(|result| String::from_utf8_lossy(&result.stdout).trim().to_owned())
        .filter(|sha| sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .unwrap_or_else(|| "unavailable".to_owned());
    println!("cargo:rustc-env=NANFENG_BUILD_COMMIT={commit}");
    println!("cargo:rustc-env=NANFENG_BUILD_SOURCE_STATE={source_state}");
    let build_epoch_seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock predates Unix epoch")
        .as_secs();
    println!("cargo:rustc-env=NANFENG_BUILD_EPOCH_SECONDS={build_epoch_seconds}");
    tauri_build::build();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Tauri already supplies the executable manifest through resource.lib.
        // Keep its existing manifest; automatic linker embedding is for lib tests.
        println!("cargo:rustc-link-arg-bin=nanfeng-zhitou-app=/MANIFEST:NO");
        // The development-only source contract also receives resource.lib.
        // Do not embed a second manifest, or change library-test activation.
        println!("cargo:rustc-link-arg-bin=mobile-broker-source-contract=/MANIFEST:NO");
        println!("cargo:rustc-link-arg-bin=mobile-broker-history-contract=/MANIFEST:NO");
    }
}
