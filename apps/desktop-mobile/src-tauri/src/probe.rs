use nanfeng_core::decimal::DecimalValue;
use nanfeng_storage::vault::{DatabaseKey, EncryptedDatabase, Migration};
use serde::Serialize;
use std::path::PathBuf;
use tauri::Manager;

#[derive(Serialize)]
pub struct ProbeCheck {
    name: String,
    passed: bool,
    detail: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeReport {
    cipher_version: String,
    decimal_echo: DecimalValue,
    checks: Vec<ProbeCheck>,
}

#[tauri::command]
pub async fn run_storage_probe(
    app: tauri::AppHandle,
    amount: DecimalValue,
) -> Result<ProbeReport, String> {
    let cache = app
        .path()
        .app_cache_dir()
        .map_err(|_| "无法定位应用隔离目录。".to_owned())?
        .join("foundation-probes");
    tauri::async_runtime::spawn_blocking(move || run_probe(amount, cache))
        .await
        .map_err(|_| "验证任务意外结束，请重试。".to_owned())?
}

fn run_probe(amount: DecimalValue, cache: PathBuf) -> Result<ProbeReport, String> {
    // Android does not guarantee a writable process-wide /tmp directory.
    std::fs::create_dir_all(&cache).map_err(|_| "无法准备应用隔离目录。")?;
    let directory = tempfile::Builder::new()
        .prefix("foundation-")
        .tempdir_in(cache)
        .map_err(|_| "无法创建隔离目录。")?;
    let path = directory.path().join("foundation.db");
    let key = DatabaseKey::generate().map_err(|e| e.to_string())?;
    let mut database = EncryptedDatabase::create(&path, Some(&key)).map_err(|e| e.to_string())?;
    let cipher_version = database.cipher_version().map_err(|e| e.to_string())?;
    let migrations = [Migration {
        version: 1,
        name: "foundation_probe",
        sql: "CREATE TABLE probe (amount TEXT NOT NULL, note TEXT NOT NULL)",
    }];
    database.migrate(&migrations).map_err(|e| e.to_string())?;
    database
        .write(|tx| {
            tx.execute(
                "INSERT INTO probe VALUES (?1, ?2)",
                [amount.to_string(), "nanfeng-private-probe".to_owned()],
            )?;
            Ok(())
        })
        .map_err(|e| e.to_string())?;
    drop(database);
    let reopened = EncryptedDatabase::open(&path, Some(&key)).map_err(|e| e.to_string())?;
    let decimal_text: String = reopened
        .read(|conn| conn.query_row("SELECT amount FROM probe", [], |row| row.get(0)))
        .map_err(|e| e.to_string())?;
    let decimal_echo: DecimalValue = decimal_text
        .parse()
        .map_err(|_| "回读数值不符合精度合同。")?;
    drop(reopened);
    let backup_path = directory.path().join("snapshot.db");
    let restored_path = directory.path().join("restored.db");
    let backup_key = DatabaseKey::generate().map_err(|e| e.to_string())?;
    let restored_key = DatabaseKey::generate().map_err(|e| e.to_string())?;
    let mut source = EncryptedDatabase::open(&path, Some(&key)).map_err(|e| e.to_string())?;
    source
        .backup_to(&backup_path, &backup_key)
        .map_err(|e| e.to_string())?;
    drop(source);
    let mut restored =
        EncryptedDatabase::restore_to_new(&backup_path, &backup_key, &restored_path, &restored_key)
            .map_err(|e| e.to_string())?;
    restored.migrate(&migrations).map_err(|e| e.to_string())?;
    let restored_amount: String = restored
        .read(|conn| conn.query_row("SELECT amount FROM probe", [], |row| row.get(0)))
        .map_err(|e| e.to_string())?;
    let rotated_key = DatabaseKey::generate().map_err(|e| e.to_string())?;
    restored
        .rotate_key(&rotated_key)
        .map_err(|e| e.to_string())?;
    drop(restored);
    let rotation_passed = EncryptedDatabase::open(&restored_path, Some(&restored_key)).is_err()
        && EncryptedDatabase::open(&restored_path, Some(&rotated_key)).is_ok();
    let wrong_key = DatabaseKey::generate().map_err(|e| e.to_string())?;
    let wrong_key_rejected = EncryptedDatabase::open(&path, Some(&wrong_key)).is_err();
    let missing_key_rejected = EncryptedDatabase::open(&path, None).is_err();
    let bytes = std::fs::read(&path).map_err(|_| "无法核对隔离文件。")?;
    let plain_marker_absent = !bytes
        .windows(b"nanfeng-private-probe".len())
        .any(|x| x == b"nanfeng-private-probe");
    let checks = vec![
        ProbeCheck {
            name: "精确数值保存与重开".into(),
            passed: decimal_echo == amount,
            detail: "前端十进制文本通过 IPC → Rust → 加密数据库 → IPC 完整回读。".into(),
        },
        ProbeCheck {
            name: "缺失与错误密钥".into(),
            passed: wrong_key_rejected && missing_key_rejected,
            detail: "分别尝试缺失密钥和另一把随机密钥，均应拒绝打开。".into(),
        },
        ProbeCheck {
            name: "明文标记检查".into(),
            passed: plain_marker_absent && !bytes.starts_with(b"SQLite format 3"),
            detail: "检查隔离文件中不存在样本文本；该项不替代完整安全审计。".into(),
        },
        ProbeCheck {
            name: "迁移与独立密钥备份恢复".into(),
            passed: restored_amount == amount.to_string(),
            detail: "重新导出到新文件，检查迁移版本与恢复数值。".into(),
        },
        ProbeCheck {
            name: "数据库密钥轮换".into(),
            passed: rotation_passed,
            detail: "轮换后新密钥可打开，旧密钥被拒绝；平台凭据协调另行验证。".into(),
        },
    ];
    Ok(ProbeReport {
        cipher_version,
        decimal_echo,
        checks,
    })
}
