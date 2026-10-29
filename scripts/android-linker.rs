//! Build-only adapter for the Windows NDK's long response-file path encoding.
//! All replacements refer to the same project via a verified ASCII drive alias.
use std::{env, ffi::OsString, fs, io::{self,Write}, path::{Path,PathBuf}, process::Command};

fn configured_clang(ndk: &Path) -> io::Result<PathBuf> {
    if !ndk.is_absolute() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput,"NDK_HOME must be absolute"));
    }
    let clang=ndk.join("toolchains/llvm/prebuilt/windows-x86_64/bin/clang.exe");
    if !clang.is_file() {
        return Err(io::Error::new(io::ErrorKind::NotFound,"NDK_HOME does not contain the configured Windows Clang"));
    }
    Ok(clang)
}

fn replace_root(text: &str, physical: &str, alias: &str) -> String {
    let windows = physical.replace('/', "\\");
    let replacement = format!("{}/", alias.trim_end_matches(['/', '\\']));
    text.replace(
        &format!("{}\\\\", windows.replace('\\', "\\\\")),
        &replacement,
    )
    .replace(&format!("{windows}\\"), &replacement)
    .replace(&format!("{}/", physical.replace('\\', "/")), &replacement)
}

fn run() -> Result<i32, Box<dyn std::error::Error>> {
    let alias = env::var("NANFENG_ANDROID_ALIAS")?;
    if !alias.is_ascii() || !PathBuf::from(&alias).is_absolute() {
        return Err("Android linker requires an absolute ASCII project alias".into());
    }
    let canonical = fs::canonicalize(&alias)?;
    let canonical = canonical.to_str().ok_or("Project path is not Unicode")?;
    let physical = canonical.strip_prefix(r"\\?\").unwrap_or(canonical);
    let ndk=env::var_os("NDK_HOME").ok_or("NDK_HOME is not configured by the Android build entry")?;
    let clang=configured_clang(Path::new(&ndk))?;
    let mut args = Vec::<OsString>::new();
    let mut response_files = Vec::new();
    for (index, argument) in env::args().skip(1).enumerate() {
        if let Some(response_path) = argument.strip_prefix('@') {
            // rustc's gcc-style response file is UTF-8. Reject other encodings.
            let original = fs::read_to_string(response_path)?;
            let normalized = replace_root(&original, physical, &alias);
            let output = PathBuf::from(&alias).join(format!(
                ".runtime/android-link-{}-{index}.rsp",
                std::process::id()
            ));
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&output)?;
            file.write_all(normalized.as_bytes())?;
            drop(file);
            args.push(format!("@{}", output.display()).into());
            response_files.push(output);
        } else {
            args.push(replace_root(&argument, physical, &alias).into());
        }
    }
    let result = Command::new(clang).args(args).status();
    for path in response_files {
        // Only delete response files this process created. Never alter rustc's.
        fs::remove_file(path)?;
    }
    Ok(result?.code().unwrap_or(1))
}

#[cfg(test)]
mod contract {
    use super::*;
    #[test]
    fn external_user_sdk_is_the_only_linker_source() {
        let root=env::temp_dir().join(format!("nanfeng-linker-{}",std::process::id()));
        let bin=root.join("SDK with spaces/ndk/toolchains/llvm/prebuilt/windows-x86_64/bin");
        fs::create_dir_all(&bin).unwrap();
        let expected=bin.join("clang.exe");fs::write(&expected,[]).unwrap();
        let ndk=root.join("SDK with spaces/ndk");
        assert_eq!(configured_clang(&ndk).unwrap(),expected);
        fs::remove_file(&expected).unwrap();
        assert_eq!(configured_clang(&ndk).unwrap_err().kind(),io::ErrorKind::NotFound);
        // The fixture's unique absolute root is checked before its recursive cleanup.
        assert_eq!(root.parent(),Some(env::temp_dir().as_path()));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn relative_or_missing_ndk_does_not_fall_back_to_project_sdk() {
        assert_eq!(configured_clang(Path::new(".tools/android-sdk/ndk")).unwrap_err().kind(),io::ErrorKind::InvalidInput);
    }
}

fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("Android build linker: {error}");
            std::process::exit(1);
        }
    }
}
