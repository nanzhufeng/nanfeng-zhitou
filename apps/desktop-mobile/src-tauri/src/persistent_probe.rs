//! Engineering fixture, scoped to this PoC application's data root.
#[cfg(target_os = "android")]
use crate::android_keys::AndroidKeyStore as PlatformKeyStore;
use nanfeng_core::decimal::DecimalValue;
#[cfg(target_os = "windows")]
use nanfeng_storage::credentials::WindowsKeyStore as PlatformKeyStore;
use nanfeng_storage::{managed::ManagedVault, vault::Migration};
use std::{path::PathBuf, sync::Arc};
use tauri::Manager;

fn platform_keys(app: &tauri::AppHandle) -> Result<Arc<PlatformKeyStore>, String> {
    #[cfg(target_os = "windows")]
    let result = {
        let _ = app;
        PlatformKeyStore::new()
    };
    #[cfg(target_os = "android")]
    let result = PlatformKeyStore::new(app);
    result.map(Arc::new).map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistentProbeReport {
    revision: String,
    decimal_echo: DecimalValue,
    location: String,
}

fn root(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map(|base| base.join("foundation-managed-v1"))
        .map_err(|_| "无法定位本应用的隔离数据目录。".into())
}

pub(crate) fn open_fixture(
    app: &tauri::AppHandle,
    create: bool,
) -> Result<(ManagedVault<PlatformKeyStore>, PathBuf), String> {
    let root = root(app)?;
    if !create && !root.exists() {
        return Err("尚未保存隔离工程样本。".into());
    }
    std::fs::create_dir_all(root.parent().ok_or("隔离目录无效。")?)
        .map_err(|_| "无法创建本应用的隔离目录。")?;
    let keys = platform_keys(app)?;
    let mut vault = if root.exists() {
        ManagedVault::open(&root, keys)
    } else {
        ManagedVault::create(&root, keys)
    }
    .map_err(|e| e.to_string())?;
    vault
        .database()
        .migrate(&fixture_migrations())
        .map_err(|e| e.to_string())?;
    Ok((vault, root))
}

fn read_report(
    vault: &mut ManagedVault<PlatformKeyStore>,
    root: &std::path::Path,
) -> Result<PersistentProbeReport, String> {
    let value: String = vault
        .database()
        .read(|conn| {
            conn.query_row("SELECT amount FROM desktop_sample WHERE id=1", [], |row| {
                row.get(0)
            })
        })
        .map_err(|e| e.to_string())?;
    Ok(PersistentProbeReport {
        revision: vault.revision().to_string(),
        decimal_echo: value.parse().map_err(|_| "样本金额格式不符合精度合同。")?,
        location: root.display().to_string(),
    })
}

#[tauri::command]
pub async fn prepare_persistent_probe(
    app: tauri::AppHandle,
    amount: DecimalValue,
) -> Result<PersistentProbeReport, String> {
    run_private(app, move |app| {
        let (mut vault, root) = open_fixture(app, true)?;
        vault
            .database()
            .write(|tx| {
                tx.execute(
                    "INSERT OR IGNORE INTO desktop_sample(id, amount) VALUES (1, ?1)",
                    [amount.to_string()],
                )
            })
            .map_err(|e| e.to_string())?;
        let report = read_report(&mut vault, &root)?;
        Ok(report)
    })
    .await
}

async fn run_private<T, F>(app: tauri::AppHandle, operation: F) -> Result<T, String>
where T: Send + 'static, F: FnOnce(&tauri::AppHandle) -> Result<T, String> + Send + 'static {
    #[cfg(target_os = "android")]
    { crate::android_asset_access::guarded(app, move |app, _| operation(app)).await }
    #[cfg(target_os = "windows")]
    { tauri::async_runtime::spawn_blocking(move || operation(&app)).await
        .map_err(|_| "样本任务意外结束。".to_owned())? }
}

#[tauri::command]
pub async fn read_persistent_probe(app: tauri::AppHandle) -> Result<PersistentProbeReport, String> {
    run_existing(app, false).await
}

#[tauri::command]
pub async fn rotate_persistent_probe(
    app: tauri::AppHandle,
) -> Result<PersistentProbeReport, String> {
    run_existing(app, true).await
}

async fn run_existing(
    app: tauri::AppHandle,
    rotate: bool,
) -> Result<PersistentProbeReport, String> {
    run_private(app, move |app| {
        let root = root(app)?;
        if !root.exists() {
            return Err("尚未保存隔离样本，请先保存样本。".into());
        }
        let keys = platform_keys(app)?;
        let mut vault = ManagedVault::open(&root, keys).map_err(|e| e.to_string())?;
        if rotate {
            vault.rotate_key().map_err(|e| e.to_string())?;
        }
        let report = read_report(&mut vault, &root)?;
        Ok(report)
    })
    .await
}

fn fixture_migrations() -> [Migration<'static>; 13] {
    [
        Migration {
            version: 1,
            name: "desktop_persistent_probe",
            sql: "CREATE TABLE desktop_sample(id INTEGER PRIMARY KEY CHECK(id=1), amount TEXT NOT NULL)",
        },
        Migration {
            version: 2,
            name: "ocr_review_probe",
            sql: "CREATE TABLE ocr_probe_samples(seq INTEGER PRIMARY KEY AUTOINCREMENT, candidate_id TEXT NOT NULL UNIQUE, document_json TEXT NOT NULL, original_image BLOB NOT NULL, confirmed_at TEXT NOT NULL)",
        },
        Migration {
            version: 3,
            name: "file_review_probe",
            sql: "CREATE TABLE file_probe_samples(seq INTEGER PRIMARY KEY AUTOINCREMENT, candidate_id TEXT NOT NULL UNIQUE, document_json TEXT NOT NULL, original_file BLOB NOT NULL, confirmed_at TEXT NOT NULL)",
        },
        Migration {
            version: 4,
            name: "reference_observation_probe",
            sql: nanfeng_market_data::repository::SCHEMA_SQL,
        },
        Migration {
            version: 5,
            name: "reference_observation_immutable_guards",
            sql: nanfeng_market_data::repository::IMMUTABLE_GUARDS_SQL,
        },
        Migration {
            version: 6,
            name: "cloud_privacy_audit",
            sql: nanfeng_storage::cloud_privacy::SCHEMA,
        },
        Migration {
            version: 7,
            name: "ai_frozen_plan_audit",
            sql: nanfeng_storage::ai_routing::SCHEMA,
        },
        Migration {
            version: 8,
            name: "market_price_observations",
            sql: nanfeng_storage::market_prices::SCHEMA,
        },
        Migration {
            version: 9,
            name: "fx_rate_observations",
            sql: nanfeng_storage::fx_rates::SCHEMA,
        },
        Migration {
            version: 10,
            name: "market_session_observations",
            sql: nanfeng_storage::market_sessions::SCHEMA,
        },
        Migration {
            version: 11,
            name: "corporate_action_observations",
            sql: nanfeng_storage::corporate_actions::SCHEMA,
        },
        Migration {
            version: 12,
            name: "trade_executions",
            sql: nanfeng_storage::trade_executions::SCHEMA,
        },
        Migration {
            version: 13,
            name: "position_projection_cache",
            sql: nanfeng_storage::position_projection::SCHEMA,
        },
    ]
}

#[cfg(test)]
mod migration_tests {
    use super::fixture_migrations;
    use nanfeng_storage::vault::{DatabaseKey, EncryptedDatabase};
    #[test]
    fn reference_upgrade_preserves_existing_precision_ocr_and_file_samples() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("upgrade.db");
        let key = DatabaseKey::from_bytes([72; 32]);
        let mut db = EncryptedDatabase::create(&path, Some(&key)).unwrap();
        let catalog = fixture_migrations();
        db.migrate(&catalog[..3]).unwrap();
        db.write(|tx| tx.execute_batch("INSERT INTO desktop_sample VALUES(1,'9007199254740993.12345678'); INSERT INTO ocr_probe_samples(candidate_id,document_json,original_image,confirmed_at) VALUES('ocr-legacy','{\"review\":\"保留OCR\"}',X'0102','123'); INSERT INTO file_probe_samples(candidate_id,document_json,original_file,confirmed_at) VALUES('file-legacy','{\"review\":\"保留文件\"}',X'0304','456')")).unwrap();
        db.migrate(&catalog).unwrap();
        drop(db);
        let mut db = EncryptedDatabase::open(&path, Some(&key)).unwrap();
        let amount: String = db
            .read(|c| c.query_row("SELECT amount FROM desktop_sample", [], |r| r.get(0)))
            .unwrap();
        assert_eq!(amount, "9007199254740993.12345678");
        let ocr: (String, Vec<u8>, String) = db
            .read(|c| {
                c.query_row(
                    "SELECT document_json,original_image,confirmed_at FROM ocr_probe_samples",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
            })
            .unwrap();
        assert_eq!(
            ocr,
            ("{\"review\":\"保留OCR\"}".into(), vec![1, 2], "123".into())
        );
        let file: (String, Vec<u8>, String) = db
            .read(|c| {
                c.query_row(
                    "SELECT document_json,original_file,confirmed_at FROM file_probe_samples",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
            })
            .unwrap();
        assert_eq!(
            file,
            ("{\"review\":\"保留文件\"}".into(), vec![3, 4], "456".into())
        );
        let refs: i64 = db
            .read(|c| {
                c.query_row(
                    "SELECT COUNT(*) FROM reference_probe_observations",
                    [],
                    |r| r.get(0),
                )
            })
            .unwrap();
        assert_eq!(refs, 0);
        assert!(db.migrate(&catalog[..3]).is_err());
    }
}
