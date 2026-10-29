// Desktop launches are GUI-only in both debug and release builds; tests run through the library.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() {
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    if std::env::args().nth(1).as_deref()==Some("--research-image-archive-worker-v1") {
        std::process::exit(nanfeng_zhitou_app::research_image_archive_worker_cli());
    }
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    if std::env::args().nth(1).as_deref()==Some("--research-pdf-scan-rectification-worker-v4") {
        std::process::exit(nanfeng_zhitou_app::research_pdf_scan_rectification_worker_cli());
    }
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    if std::env::args().nth(1).as_deref()==Some("--research-image-rectification-worker-v1") {
        std::process::exit(nanfeng_zhitou_app::research_image_rectification_worker_cli());
    }
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    if std::env::args().nth(1).as_deref()==Some("--research-pdf-scan-crop-worker-v3") {
        std::process::exit(nanfeng_zhitou_app::research_pdf_scan_crop_worker_cli());
    }
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    if std::env::args().nth(1).as_deref()==Some("--research-image-crop-worker-v1") {
        std::process::exit(nanfeng_zhitou_app::research_image_crop_worker_cli());
    }
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    if std::env::args().nth(1).as_deref()==Some("--research-pdf-scan-orientation-worker-v2") {
        std::process::exit(nanfeng_zhitou_app::research_pdf_scan_orientation_worker_cli());
    }
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    if std::env::args().nth(1).as_deref()==Some("--research-image-orientation-worker-v1") {
        std::process::exit(nanfeng_zhitou_app::research_image_orientation_worker_cli());
    }
    #[cfg(all(feature = "windows-app", target_os = "windows"))]
    if std::env::args().nth(1).as_deref()==Some("--research-pdf-scan-worker-v1") {
        std::process::exit(nanfeng_zhitou_app::research_pdf_scan_worker_cli());
    }
    #[cfg(all(feature = "foundation-probe", target_os = "windows"))]
    if let Some(argument) = std::env::args().nth(1) {
        if argument == "--notification-activation-server"
            && std::env::args().skip(2).any(|value| {
                !["-embedding", "/embedding"].contains(&value.to_ascii_lowercase().as_str())
            })
        {
            eprintln!("工程通知激活启动参数无效。");
            std::process::exit(1);
        }
        if ["--send-notification-probe", "--cleanup-notification-probe"]
            .contains(&argument.as_str())
        {
            match nanfeng_zhitou_app::notification_probe_cli(
                argument == "--cleanup-notification-probe",
            ) {
                Ok(result) => println!("{result}"),
                Err(error) => {
                    eprintln!("{error}");
                    std::process::exit(1);
                }
            }
            return;
        }
        let prepare = match argument.as_str() {
            "--prepare-notification-probe-identity" => Some(true),
            "--inspect-notification-probe-identity" => Some(false),
            _ => None,
        };
        if let Some(prepare) = prepare {
            match nanfeng_zhitou_app::notification_identity_cli(prepare) {
                Ok(result) => println!("{result}"),
                Err(error) => {
                    eprintln!("{error}");
                    std::process::exit(1);
                }
            }
            return;
        }
    }
    nanfeng_zhitou_app::run();
}
