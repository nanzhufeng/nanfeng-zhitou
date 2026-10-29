//! The Windows client owns only the lifecycle of its bundled loopback service.
//! Authentication, passwords, sessions and invite rules remain in Better Auth.
use std::{
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
use std::os::windows::process::CommandExt;
use tauri::Manager;

use crate::identity_client::{ServiceStatus, probe_service_status};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn node_compatible_path(path: std::path::PathBuf) -> std::path::PathBuf {
    let display = path.to_string_lossy();
    if let Some(rest) = display.strip_prefix(r"\\?\UNC\") {
        return std::path::PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = display.strip_prefix(r"\\?\") {
        return std::path::PathBuf::from(rest);
    }
    path
}

fn trace_probe(message: &str) {
    use std::io::Write;
    let Some(root) = crate::identity_workspace_root::configured_probe_root() else { return; };
    let root = std::path::PathBuf::from(root);
    if !root.is_absolute() || !root.is_dir() { return; }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(root.join("identity-host-status.txt")) {
        let _ = writeln!(file, "{message}");
    }
}

#[derive(Default, Clone)]
pub(crate) struct Host(Arc<Mutex<Option<Child>>>);

impl Host {
    pub(crate) fn ensure_started(&self, app: &tauri::AppHandle) -> ServiceStatus {
        trace_probe("ensure_started");
        let Ok(mut child) = self.0.lock() else { return ServiceStatus::Offline; };
        let status = probe_service_status();
        if matches!(status, ServiceStatus::Ready | ServiceStatus::Incompatible) {
            if let Some(candidate) = crate::candidate_runtime::active() {
                return if child.as_ref().is_some_and(|process| candidate_service_owned(process.id(),candidate)) { ServiceStatus::Ready } else { ServiceStatus::Incompatible };
            }
            trace_probe("existing_service");
            return status;
        }
        if child.as_mut().is_some_and(|process| process.try_wait().ok().flatten().is_some()) {
            *child = None;
        }
        if child.is_none() {
            let Ok(resource_dir) = app.path().resource_dir() else { trace_probe("resource_dir_error"); return ServiceStatus::Offline; };
            trace_probe(&format!("resource_dir={}", resource_dir.display()));
            // Node's Windows entrypoint resolution rejects Tauri's extended-length \\?\ path.
            let package = node_compatible_path(resource_dir.join("runtime-resources/identity-service"));
            let node = package.join("node.exe");
            let server = package.join("src").join("server.mjs");
            if !node.is_file() || !server.is_file() || !package.join("node_modules").join("better-auth").is_dir() {
                trace_probe("missing_bundle_files");
                return ServiceStatus::Offline;
            }
            let Ok(data_dir) = app.path().app_local_data_dir() else { trace_probe("data_dir_error"); return ServiceStatus::Offline; };
            let data_dir = if let Some(candidate) = crate::candidate_runtime::active() {
                Some(candidate.root.clone())
            } else if let Some(probe_root) = crate::identity_workspace_root::configured_probe_root() {
                match crate::identity_workspace_root::resolve_identity_client_base(data_dir, Some(probe_root)) {
                    Ok(base) => base.parent().map(std::path::Path::to_path_buf),
                    Err(_) => None,
                }
            } else { Some(data_dir) };
            let Some(data_dir) = data_dir else { trace_probe("probe_root_error"); return ServiceStatus::Offline; };
            let data_dir = node_compatible_path(data_dir);
            let diagnostic_stderr = crate::identity_workspace_root::configured_probe_root()
                .map(std::path::PathBuf::from)
                .filter(|root| root.is_absolute() && root.is_dir())
                .and_then(|root| std::fs::File::create(root.join("identity-host-stderr.txt")).ok())
                .map(Stdio::from)
                .unwrap_or_else(Stdio::null);
            let mut command = Command::new(node);
            if let Some(candidate) = crate::candidate_runtime::active() {
                if std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST,candidate.port)).is_err() { return ServiceStatus::Incompatible; }
                command.env("NANFENG_IDENTITY_RUNTIME_PORT",candidate.port.to_string())
                    .env("NANFENG_IDENTITY_CANDIDATE_INSTANCE",&candidate.instance);
            } else {
                command.env_remove("NANFENG_IDENTITY_RUNTIME_PORT").env_remove("NANFENG_IDENTITY_CANDIDATE_INSTANCE");
            }
            let spawned = command.arg(server)
                .current_dir(package)
                .env("NANFENG_IDENTITY_SERVICE_ROOT", data_dir.join("identity-service-v1"))
                .env("NANFENG_IDENTITY_MANAGED", "1")
                .env("NANFENG_IDENTITY_PROBE_PORT", if crate::identity_workspace_root::configured_probe_root().is_some() { std::env::var("NANFENG_IDENTITY_PROBE_PORT").unwrap_or_default() } else { String::new() })
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(diagnostic_stderr)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
            let Ok(spawned) = spawned else { trace_probe("spawn_error"); return ServiceStatus::Offline; };
            trace_probe("spawned");
            *child = Some(spawned);
        }
        for _ in 0..25 {
            let status = probe_service_status();
            if !matches!(status, ServiceStatus::Offline) {
                if let Some(candidate) = crate::candidate_runtime::active() {
                    if child.as_ref().is_some_and(|process|candidate_service_owned(process.id(),candidate)) { return ServiceStatus::Ready; }
                    return ServiceStatus::Incompatible;
                }
                trace_probe("service_ready"); return status;
            }
            if child.as_mut().is_some_and(|process| process.try_wait().ok().flatten().is_some()) {
                *child = None;
                trace_probe("child_exited");
                return ServiceStatus::Offline;
            }
            thread::sleep(Duration::from_millis(100));
        }
        trace_probe("startup_timeout");
        ServiceStatus::Offline
    }

    pub(crate) fn stop(&self) {
        let Ok(mut guard) = self.0.lock() else { return; };
        let Some(mut child) = guard.take() else { return; };
        drop(child.stdin.take());
        for _ in 0..20 {
            if child.try_wait().ok().flatten().is_some() { return; }
            thread::sleep(Duration::from_millis(100));
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn candidate_service_owned(pid:u32,candidate:&crate::candidate_runtime::Candidate)->bool {
    if !crate::candidate_runtime::child_owns_port(pid,candidate.port) { return false; }
    let Ok(client)=reqwest::blocking::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(2)).build() else {return false;};
    let Ok(response)=client.get(format!("http://127.0.0.1:{}/health",candidate.port)).send() else {return false;};
    if !response.status().is_success(){return false;}
    use std::io::Read;
    let mut bytes=Vec::new();if response.take(513).read_to_end(&mut bytes).is_err() || bytes.len()>512{return false;}
    let Ok(value)=serde_json::from_slice::<serde_json::Value>(&bytes) else{return false;};
    value["candidateInstance"].as_str()==Some(candidate.instance.as_str()) && value["pid"].as_u64()==Some(u64::from(pid))
}
