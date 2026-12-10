mod configuration_backup;
#[cfg(target_os = "android")]
mod android_keys;
#[cfg(target_os = "android")]
mod android_asset_access;
#[cfg(all(target_os = "android", feature = "windows-app"))]
mod android_identity;
#[cfg(all(target_os = "android", feature = "windows-app"))]
mod android_financial_file;
#[cfg(all(target_os = "android", feature = "windows-app"))]
mod android_ordinary_file;
#[cfg(all(target_os = "android", feature = "windows-app"))]
mod android_configuration_file;
#[cfg(all(any(target_os = "windows", target_os = "android"), feature = "windows-app"))]
mod broker_adapter;
#[cfg(all(any(target_os = "windows",target_os = "android"), feature = "windows-app"))]
mod ai_provider_http;
#[cfg(all(any(target_os = "windows",target_os = "android"), feature = "windows-app"))]
mod broker_flex_http;
#[cfg(all(feature = "foundation-probe", target_os = "windows"))]
mod ecb_http;
#[cfg(all(feature = "foundation-probe", target_os = "windows"))]
mod file_probe;
#[cfg(all(feature = "foundation-probe", target_os = "windows"))]
mod fx_probe;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod identity_client;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod identity_protocol;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod identity_auth;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod mobile_identity;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod local_watch_session;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod fund_session;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod research_session;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod ordinary_research;
mod ordinary_overview_transport;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod ordinary_market;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod public_market;
#[cfg(any(test, all(feature = "windows-app", any(target_os = "windows", target_os = "android"))))]
mod public_overnight;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod monitoring_rules;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod ordinary_backup;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod local_diagnostics;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod pdf_process;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod research_image_ocr;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod research_image_crop;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod research_image_rectification;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
pub fn research_image_rectification_worker_cli()->i32 { research_image_rectification::worker_cli() }
#[cfg(all(feature = "windows-app", target_os = "windows"))]
pub fn research_image_crop_worker_cli()->i32 { research_image_crop::worker_cli() }
#[cfg(all(feature = "windows-app", target_os = "windows"))]
pub fn research_image_archive_worker_cli()->i32 { research_image_crop::worker_cli_mode(true) }
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod research_orientation;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
pub fn research_image_orientation_worker_cli()->i32 { research_orientation::worker_cli() }
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod research_pdf_scan;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
pub fn research_pdf_scan_worker_cli()->i32 { research_pdf_scan::worker_cli() }
#[cfg(all(feature = "windows-app", target_os = "windows"))]
pub fn research_pdf_scan_orientation_worker_cli()->i32 { research_pdf_scan::worker_cli_mode(true) }
#[cfg(all(feature = "windows-app", target_os = "windows"))]
pub fn research_pdf_scan_crop_worker_cli()->i32 { research_pdf_scan::crop_worker_cli() }
#[cfg(all(feature = "windows-app", target_os = "windows"))]
pub fn research_pdf_scan_rectification_worker_cli()->i32 { research_pdf_scan::rectification_worker_cli() }
#[cfg(all(feature = "windows-app", target_os = "windows", test))]
mod research_pdf_scan_poc;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod identity_service_host;
mod identity_workspace_root;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod candidate_runtime;
#[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
mod ledger;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod notification_activation;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod notification_identity;
#[cfg(all(feature = "foundation-probe", target_os = "windows"))]
mod notification_probe;
#[cfg(all(feature = "windows-app", target_os = "windows"))]
mod notification_receipt;
#[cfg(all(feature = "foundation-probe", target_os = "windows"))]
mod recovery_probe;
#[cfg(all(feature = "foundation-probe", target_os = "windows"))]
mod recovery_workflow;

#[cfg(all(feature = "foundation-probe", target_os = "windows"))]
pub fn notification_identity_cli(prepare: bool) -> Result<String, String> {
    serde_json::to_string(&notification_identity::inspect_or_prepare(prepare)?)
        .map_err(|_| "通知身份结果编码失败。".into())
}

#[cfg(all(feature = "foundation-probe", target_os = "windows"))]
pub fn notification_probe_cli(cleanup: bool) -> Result<String, String> {
    if cleanup {
        return Ok(
            serde_json::json!({"sampleRemoved":notification_probe::cleanup_sample()?}).to_string(),
        );
    }
    serde_json::to_string(&notification_probe::submit_and_observe(None)?)
        .map_err(|_| "通知结果编码失败。".into())
}
#[cfg(all(feature = "foundation-probe", target_os = "android"))]
mod ocr_probe;
#[cfg(all(
    feature = "foundation-probe",
    any(target_os = "windows", target_os = "android")
))]
mod persistent_probe;
#[cfg(feature = "foundation-probe")]
mod probe;
#[cfg(all(feature = "foundation-probe", target_os = "windows"))]
mod windows_file_source;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct BuildCapabilities {
    app_version: Option<String>,
    build_number: Option<u32>,
    git_commit: &'static str,
    source_state: &'static str,
    build_epoch_seconds: &'static str,
    foundation_probe: bool,
    persistent_probe: bool,
    notification_probe: bool,
    ocr_probe: bool,
    file_probe: bool,
    fx_probe: bool,
    recovery_probe: bool,
    ledger: bool,
    identity: bool,
    asset_access: bool,
    platform: &'static str,
}

fn package_capabilities(app_version: Option<String>, build_number: Option<u32>) -> BuildCapabilities {
    BuildCapabilities {
        app_version,
        build_number,
        git_commit: env!("NANFENG_BUILD_COMMIT"),
        source_state: env!("NANFENG_BUILD_SOURCE_STATE"),
        build_epoch_seconds: env!("NANFENG_BUILD_EPOCH_SECONDS"),
        foundation_probe: cfg!(feature = "foundation-probe"),
        persistent_probe: cfg!(all(
            feature = "foundation-probe",
            any(target_os = "windows", target_os = "android")
        )),
        notification_probe: cfg!(all(feature = "foundation-probe", target_os = "windows")),
        ocr_probe: cfg!(all(feature = "foundation-probe", target_os = "android")),
        file_probe: cfg!(all(feature = "foundation-probe", target_os = "windows")),
        fx_probe: cfg!(all(feature = "foundation-probe", target_os = "windows")),
        recovery_probe: cfg!(all(feature = "foundation-probe", target_os = "windows")),
        ledger: cfg!(all(feature = "windows-app", any(target_os = "windows", target_os = "android"))),
        identity: cfg!(all(feature = "windows-app", any(target_os = "windows", target_os = "android"))),
        asset_access: cfg!(target_os = "android"),
        platform: std::env::consts::OS,
    }
}

#[cfg(target_os = "android")]
async fn android_package_release(window: &tauri::WebviewWindow) -> Option<(String, u32)> {
    use jni::objects::JString;

    let (sender, mut receiver) = tauri::async_runtime::channel(1);
    window.with_webview(move |webview| {
        webview.jni_handle().exec(move |env, activity, _| {
            let release = env.with_local_frame(4, |env| -> jni::errors::Result<(String, u32)> {
                let version = env.call_method(activity, "packagedVersionName", "()Ljava/lang/String;", &[])?.l()?;
                let version: String = env.get_string(&JString::from(version))?.into();
                let number = env.call_method(activity, "packagedVersionCode", "()I", &[])?.i()?;
                Ok((version, number as u32))
            });
            let _ = sender.try_send(release.ok());
        });
    }).ok()?;
    receiver.recv().await.flatten()
}

#[tauri::command]
async fn build_capabilities(window: tauri::WebviewWindow) -> BuildCapabilities {
    #[cfg(target_os = "android")]
    {
        if let Some((version, number)) = android_package_release(&window).await {
            return package_capabilities(Some(version), Some(number));
        }
        package_capabilities(None, None)
    }
    #[cfg(not(target_os = "android"))]
    {
        use tauri::Manager;
        package_capabilities(Some(window.app_handle().package_info().version.to_string()), None)
    }
}

#[cfg(all(test, target_os = "windows"))]
mod product_build_contract {
    #[test]
    fn default_windows_build_exposes_identity_and_finance_without_engineering_probes() {
        let capabilities = super::package_capabilities(Some(env!("CARGO_PKG_VERSION").into()), None);
        assert!(capabilities.identity, "normal Windows build must support identity login");
        assert!(capabilities.ledger, "normal Windows build must support the encrypted ledger");
        if !cfg!(feature = "foundation-probe") {
            assert!(!capabilities.foundation_probe);
            assert!(!capabilities.file_probe);
            assert!(!capabilities.recovery_probe);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut context = tauri::generate_context!();
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    {
        let Some(local) = dirs::data_local_dir() else { return; };
        let identifier = &context.config().identifier;
        let mut defaults = vec![local.join(identifier)];
        if let Some(roaming) = dirs::data_dir() { defaults.push(roaming.join(identifier)); }
        if let Err(reason) = candidate_runtime::initialize(&defaults) {
            // Fail before any Tauri window, service or database initialization.
            eprintln!("候选启动拒绝：{reason}");
            std::process::exit(2);
        }
        if candidate_runtime::active().is_some() {
            for window in &mut context.config_mut().app.windows { window.create = false; }
        }
    }
    let builder = tauri::Builder::default().plugin(tauri_plugin_opener::init());
    #[cfg(target_os = "android")]
    let builder = builder.plugin(android_asset_access::init());
    #[cfg(all(target_os = "android", feature = "windows-app"))]
    let builder = builder.plugin(android_identity::init()).plugin(android_financial_file::init()).plugin(android_ordinary_file::init()).plugin(android_configuration_file::init());
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    let builder = builder.setup(|app| {
        use tauri::Manager;
        #[cfg(feature = "foundation-probe")]
        notification_activation::setup(app);
        let status = app.state::<identity_service_host::Host>().ensure_started(&app.handle());
        if let Some(candidate) = candidate_runtime::active() {
            if status != identity_client::ServiceStatus::Ready {
                app.state::<identity_service_host::Host>().stop();
                return Err("候选身份服务归属验证失败".into());
            }
            for window in &app.config().app.windows {
                tauri::WebviewWindowBuilder::from_config(app, window)?
                    .data_directory(candidate.root.join("webview"))
                    .title("南枫智投 · 普通候选")
                    .build()?;
            }
        }
        identity_client::start_watch_scheduler(app.state::<identity_client::IdentityState>().inner(),app.handle().clone())?;
        Ok(())
    });
    #[cfg(all(feature = "foundation-probe", target_os = "windows"))]
    let builder = builder.manage(file_probe::FileState::default());
    #[cfg(all(feature = "foundation-probe", target_os = "windows"))]
    let builder = builder.manage(fx_probe::FxState::default());
    #[cfg(all(feature = "foundation-probe", target_os = "windows"))]
    let builder = builder.manage(recovery_probe::RecoveryState::default());
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    let builder = builder.manage(ledger::LedgerState::default());
    #[cfg(all(feature = "windows-app", any(target_os = "windows", target_os = "android")))]
    let builder = builder.manage(ordinary_research::State::default()).manage(ordinary_market::State::default());
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    let builder = builder.manage(identity_client::IdentityState::default());
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    let builder = builder.manage(identity_service_host::Host::default());
    #[cfg(all(feature = "foundation-probe", target_os = "android"))]
    let builder = builder.plugin(ocr_probe::init());
    #[cfg(all(feature = "foundation-probe", target_os = "windows"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        build_capabilities,
        identity_client::identity_service_status,
        local_diagnostics::local_diagnostic_check,
        local_diagnostics::local_diagnostic_export,
        pdf_process::extract_pdf_text,
        ledger::ledger_action,
        identity_client::identity_action,
        ordinary_research::ordinary_research_action,
        ordinary_market::ordinary_market_action,
        public_market::public_market_request,
        public_market::public_market_background,
        monitoring_rules::monitoring_rules_action,
        ordinary_research::ordinary_security_overview,
        ordinary_research::ordinary_valuation_attribution,
        ordinary_research::ordinary_estimate_capture,
        ordinary_research::ordinary_cash_capture,
        ordinary_research::ordinary_financial_capture,
        identity_client::identity_provider_key_save,
        identity_client::identity_provider_key_reveal,
        identity_client::identity_broker_credentials,
        ordinary_backup::ordinary_backup_action,
        identity_client::identity_ai_route,
        identity_client::identity_ai_service_settings,
        identity_client::identity_ai_connection_test,
        probe::run_storage_probe,
        persistent_probe::prepare_persistent_probe,
        persistent_probe::read_persistent_probe,
        persistent_probe::rotate_persistent_probe,
        notification_probe::run_notification_probe,
        notification_probe::read_notification_probe,
        notification_activation::read_notification_activation,
        file_probe::select_file_probe,
        file_probe::confirm_file_probe,
        file_probe::read_file_probe,
        fx_probe::fetch_fx_probe,
        fx_probe::read_fx_probe,
        recovery_probe::recovery_probe_action
    ]);
    #[cfg(all(feature = "windows-app", not(feature = "foundation-probe"), target_os = "windows"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        build_capabilities,
        identity_client::identity_service_status,
        local_diagnostics::local_diagnostic_check,
        local_diagnostics::local_diagnostic_export,
        pdf_process::extract_pdf_text,
        ledger::ledger_action,
        identity_client::identity_action,
        ordinary_research::ordinary_research_action,
        ordinary_market::ordinary_market_action,
        public_market::public_market_request,
        public_market::public_market_background,
        monitoring_rules::monitoring_rules_action,
        ordinary_research::ordinary_security_overview,
        ordinary_research::ordinary_valuation_attribution,
        ordinary_research::ordinary_estimate_capture,
        ordinary_research::ordinary_cash_capture,
        ordinary_research::ordinary_financial_capture,
        identity_client::identity_provider_key_save,
        identity_client::identity_provider_key_reveal,
        identity_client::identity_broker_credentials,
        ordinary_backup::ordinary_backup_action,
        identity_client::identity_ai_route,
        identity_client::identity_ai_service_settings,
        identity_client::identity_ai_connection_test
    ]);
    #[cfg(all(feature = "foundation-probe", target_os = "android"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        build_capabilities,
        local_diagnostics::local_diagnostic_check,
        local_diagnostics::local_diagnostic_export,
        android_asset_access::asset_access_action,
        android_identity::identity_service_status,
        android_identity::identity_action,
        android_identity::identity_ai_route,
        android_identity::identity_ai_service_settings,
        android_identity::identity_provider_key_save,
        android_identity::identity_provider_key_reveal,
        android_identity::identity_broker_credentials,
        android_identity::broker_month::identity_broker_month,
        android_identity::identity_ai_connection_test,
        ordinary_research::ordinary_research_action,
        ordinary_market::ordinary_market_action,
        public_market::public_market_request,
        public_market::public_market_background,
        monitoring_rules::monitoring_rules_action,
        ordinary_research::ordinary_security_overview,
        ordinary_research::ordinary_valuation_attribution,
        ordinary_research::ordinary_estimate_capture,
        ordinary_research::ordinary_cash_capture,
        ordinary_research::ordinary_financial_capture,
        android_financial_file::financial_file_action,
        android_financial_file::share_account_analysis_image,
        android_financial_file::financial_pdf_page,
        ordinary_backup::ordinary_backup_action,
        android_financial_file::financial_backup_file,
        android_ordinary_file::ordinary_backup_file,
        android_configuration_file::configuration_backup_file,
        probe::run_storage_probe,
        persistent_probe::prepare_persistent_probe,
        persistent_probe::read_persistent_probe,
        persistent_probe::rotate_persistent_probe,
        ocr_probe::capture_ocr_probe,
        ocr_probe::confirm_ocr_probe,
        ocr_probe::read_ocr_probe
    ]);
    #[cfg(all(
        feature = "foundation-probe",
        not(any(target_os = "windows", target_os = "android"))
    ))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        build_capabilities,
        probe::run_storage_probe
    ]);
    #[cfg(all(not(feature = "foundation-probe"), feature = "windows-app", target_os = "android"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        build_capabilities,
        local_diagnostics::local_diagnostic_check,
        local_diagnostics::local_diagnostic_export,
        android_asset_access::asset_access_action,
        android_identity::identity_service_status,
        android_identity::identity_action
        ,android_identity::identity_ai_route
        ,android_identity::identity_ai_service_settings
        ,android_identity::identity_provider_key_save
        ,android_identity::identity_provider_key_reveal
        ,android_identity::identity_broker_credentials
        ,android_identity::broker_month::identity_broker_month
        ,android_identity::identity_ai_connection_test
        ,ordinary_research::ordinary_research_action
        ,ordinary_market::ordinary_market_action
        ,public_market::public_market_request
        ,public_market::public_market_background
        ,monitoring_rules::monitoring_rules_action
        ,ordinary_research::ordinary_security_overview
        ,ordinary_research::ordinary_valuation_attribution
        ,ordinary_research::ordinary_estimate_capture
        ,ordinary_research::ordinary_cash_capture
        ,ordinary_research::ordinary_financial_capture
        ,ordinary_backup::ordinary_backup_action
        ,android_financial_file::financial_file_action
        ,android_financial_file::share_account_analysis_image
        ,android_financial_file::financial_pdf_page
        ,android_financial_file::financial_backup_file
        ,android_ordinary_file::ordinary_backup_file
        ,android_configuration_file::configuration_backup_file
    ]);
    #[cfg(all(not(feature = "windows-app"), target_os = "android"))]
    let builder = builder.invoke_handler(tauri::generate_handler![build_capabilities,android_asset_access::asset_access_action]);
    #[cfg(all(not(feature = "foundation-probe"), not(target_os = "android"), not(all(feature = "windows-app", target_os = "windows"))))]
    let builder = builder.invoke_handler(tauri::generate_handler![build_capabilities]);
    let app = builder
        .build(context)
        .expect("南枫智投窗口初始化失败");
    app.run(|_app, _event| {
        #[cfg(all(feature = "windows-app", target_os = "windows"))]
        if matches!(_event, tauri::RunEvent::Exit) {
            use tauri::Manager;
            #[cfg(feature = "foundation-probe")]
            if let Some(service) = _app.try_state::<notification_activation::ActivationService>() {
                service.stop();
            }
            if let Some(service) = _app.try_state::<identity_service_host::Host>() {
                service.stop();
            }
        }
    });
}
