//! Owns the engineering recovery candidate, secret material and confirmation.
//! Only the explicitly serializable views may cross the WebView boundary.
use nanfeng_storage::{
    credentials::KeyRepository,
    managed::ManagedVault,
    recovery::{BackupPolicy, BackupPreview, RecoveryCode, VerifiedBackup},
    vault::{EncryptedDatabase, Migration, VaultError},
};
use serde::Serialize;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;

const SAMPLE: &str = "9007199254740993.12345678";
fn catalog() -> [Migration<'static>; 1] {
    [Migration {
        version: 1,
        name: "isolated_recovery_ui_v1",
        sql: "CREATE TABLE recovery_ui_sample(id INTEGER PRIMARY KEY CHECK(id=1), amount TEXT NOT NULL, original BLOB NOT NULL); INSERT INTO recovery_ui_sample VALUES (1, '9007199254740993.12345678', X'00FF1080');",
    }]
}
fn policy<'a>(catalog: &'a [Migration<'static>]) -> BackupPolicy<'a, 'static> {
    BackupPolicy {
        data_version: 1,
        algorithm_version: 1,
        catalog,
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportView {
    pub export_id: String,
    pub backup_path: String,
    pub material_directory: String,
    pub material_saved: bool,
    pub acknowledged: bool,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewView {
    pub candidate_id: String,
    pub backup_id: String,
    pub source_id: String,
    pub source_revision: String,
    pub created_at_ms: String,
    pub schema_version: String,
    pub encrypted_bytes: String,
    pub target_path: String,
    pub verified: bool,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredView {
    pub location: String,
    pub revision: String,
    pub decimal_echo: String,
    pub original_hex: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryView {
    pub export: Option<ExportView>,
    pub preview: Option<PreviewView>,
    pub stored: Option<StoredView>,
    pub cancelled: bool,
}
struct Export {
    view: ExportView,
    code: Option<RecoveryCode>,
    material_path: Option<PathBuf>,
}
struct Pending {
    view: PreviewView,
    preview: BackupPreview,
    verified: Option<VerifiedBackup>,
    target: PathBuf,
}

pub struct RecoveryWorkflow<K: KeyRepository> {
    root: PathBuf,
    keys: Arc<K>,
    export: Option<Export>,
    pending: Option<Pending>,
    stored: Option<StoredView>,
}

impl<K: KeyRepository> RecoveryWorkflow<K> {
    pub fn new(root: PathBuf, keys: Arc<K>) -> Result<Self, String> {
        for name in ["sources", "backups", "materials", "staging", "restored"] {
            fs::create_dir_all(root.join(name)).map_err(|_| "无法准备独立恢复工程目录。")?;
        }
        Ok(Self {
            root,
            keys,
            export: None,
            pending: None,
            stored: None,
        })
    }
    pub fn folder(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }
    pub fn view(&self, cancelled: bool) -> RecoveryView {
        RecoveryView {
            export: self.export.as_ref().map(|e| e.view.clone()),
            preview: self.pending.as_ref().map(|p| p.view.clone()),
            stored: self.stored.clone(),
            cancelled,
        }
    }
    pub fn reset_pending(&mut self) {
        self.pending = None;
    }
    pub fn prepare_export(&mut self) -> Result<(), String> {
        if self.export.as_ref().is_some_and(|e| !e.view.acknowledged) {
            return Err("请先保存并确认当前恢复材料。".into());
        }
        let id = uuid::Uuid::new_v4().to_string();
        let source = self.folder("sources").join(&id);
        let path = self.folder("backups").join(format!("{id}.nfzbackup"));
        let mut vault =
            ManagedVault::create(&source, self.keys.clone()).map_err(|e| e.to_string())?;
        vault
            .database()
            .migrate(&catalog())
            .map_err(|e| e.to_string())?;
        let (_, code) = vault
            .create_recovery_backup(&path, &policy(&catalog()))
            .map_err(|e| e.to_string())?;
        self.export = Some(Export {
            view: ExportView {
                export_id: id,
                backup_path: path.display().to_string(),
                material_directory: self.folder("materials").display().to_string(),
                material_saved: false,
                acknowledged: false,
            },
            code: Some(code),
            material_path: None,
        });
        Ok(())
    }
    fn require_owned_file(&self, path: &Path, folder: &str, extension: &str) -> Result<(), String> {
        if path.extension().and_then(|e| e.to_str()) != Some(extension) {
            return Err("文件扩展名不符合此恢复工程入口。".into());
        }
        let parent = path
            .parent()
            .ok_or("文件位置无效。")?
            .canonicalize()
            .map_err(|_| "无法核对文件目录。")?;
        if parent
            != self
                .folder(folder)
                .canonicalize()
                .map_err(|_| "无法核对工程目录。")?
        {
            return Err("此入口只处理本次独立恢复工程目录中的文件，请使用窗口显示的目录。".into());
        }
        Ok(())
    }
    pub fn export_material(&mut self, id: &str, path: &Path) -> Result<(), String> {
        self.require_owned_file(path, "materials", "nfzrecovery")?;
        let export = self
            .export
            .as_mut()
            .filter(|e| e.view.export_id == id && !e.view.acknowledged)
            .ok_or("导出候选已失效，请重新核对。")?;
        let code = export
            .code
            .as_ref()
            .ok_or("恢复材料已清除，不能重复导出。")?;
        let mut staging = tempfile::Builder::new()
            .prefix(".nf-material-")
            .tempfile_in(path.parent().ok_or("材料目录无效。")?)
            .map_err(|_| "无法准备恢复材料文件。")?;
        staging
            .write_all(code.expose().as_bytes())
            .map_err(|_| "恢复材料写入失败。")?;
        staging
            .as_file()
            .sync_all()
            .map_err(|_| "恢复材料尚未保存到磁盘。")?;
        staging
            .persist_noclobber(path)
            .map_err(|_| "材料目标已存在或无法保存，不会覆盖；请选择新文件名。")?;
        export.material_path = Some(path.to_owned());
        export.view.material_saved = true;
        Ok(())
    }
    pub fn acknowledge_export(&mut self, id: &str, confirmed: bool) -> Result<(), String> {
        if !confirmed {
            return Err("请明确确认已经分开保管恢复材料。".into());
        }
        let export = self
            .export
            .as_ref()
            .filter(|e| e.view.export_id == id)
            .ok_or("导出候选已失效。")?;
        if export.view.acknowledged {
            return Ok(());
        }
        let path = export.material_path.as_ref().ok_or("请先保存恢复材料。")?;
        let code = self.read_material(path)?;
        drop(
            VerifiedBackup::open_in(
                Path::new(&export.view.backup_path),
                &code,
                &policy(&catalog()),
                &self.folder("staging"),
            )
            .map_err(|_| "保存的材料无法验证此备份，请重新保存材料。")?,
        );
        let export = self.export.as_mut().ok_or("导出候选已失效。")?;
        export.code = None;
        export.view.acknowledged = true;
        Ok(())
    }
    pub fn select_backup(&mut self, path: &Path) -> Result<(), String> {
        self.pending = None;
        self.require_owned_file(path, "backups", "nfzbackup")?;
        let mut file = crate::windows_file_source::open_local_file(path, 2 * 1024 * 1024 * 1024)?;
        let preview =
            BackupPreview::read_from(&mut file, &policy(&catalog()), &self.folder("staging"))
                .map_err(|e| e.to_string())?;
        let id = uuid::Uuid::new_v4().to_string();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "本机时间无效。")?
            .as_millis();
        let target = self.folder("restored").join(format!("{now:020}-{id}"));
        let manifest = preview.unverified_manifest();
        let view = PreviewView {
            candidate_id: id,
            backup_id: manifest.backup_id.to_string(),
            source_id: manifest.source_vault_id.to_string(),
            source_revision: manifest.source_revision.to_string(),
            created_at_ms: manifest.created_at_ms.to_string(),
            schema_version: manifest.schema_version.to_string(),
            encrypted_bytes: manifest.encrypted_bytes.to_string(),
            target_path: target.display().to_string(),
            verified: false,
        };
        self.pending = Some(Pending {
            view,
            preview,
            verified: None,
            target,
        });
        Ok(())
    }
    fn read_material(&self, path: &Path) -> Result<RecoveryCode, String> {
        self.require_owned_file(path, "materials", "nfzrecovery")?;
        let file = crate::windows_file_source::open_local_file(path, 512)?;
        let mut bytes = Zeroizing::new(Vec::new());
        file.take(513)
            .read_to_end(&mut bytes)
            .map_err(|_| "无法读取恢复材料。")?;
        if bytes.len() > 512 {
            return Err("恢复材料超出长度限制。".into());
        }
        RecoveryCode::parse(std::str::from_utf8(&bytes).map_err(|_| "恢复材料编码无效。")?)
            .map_err(|_| "恢复材料格式或校验错误，未创建恢复目标。".into())
    }
    pub fn verify_material(&mut self, id: &str, path: &Path) -> Result<(), String> {
        let pending = self
            .pending
            .as_mut()
            .filter(|p| p.view.candidate_id == id)
            .ok_or("备份候选已失效，请重新选择。")?;
        pending.verified = None;
        pending.view.verified = false;
        let code = self.read_material(path)?;
        let verified = self
            .pending
            .as_ref()
            .ok_or("备份候选已失效。")?
            .preview
            .verify(&code, &policy(&catalog()), &self.folder("staging"))
            .map_err(|_| "恢复材料与备份不匹配，或备份校验失败；未创建恢复目标。")?;
        let pending = self.pending.as_mut().ok_or("备份候选已失效。")?;
        pending.verified = Some(verified);
        pending.view.verified = true;
        Ok(())
    }
    pub fn invalidate_verification(&mut self, id: &str) -> Result<(), String> {
        let pending = self
            .pending
            .as_mut()
            .filter(|p| p.view.candidate_id == id)
            .ok_or("备份候选已失效，请重新选择。")?;
        pending.verified = None;
        pending.view.verified = false;
        Ok(())
    }
    pub fn confirm_restore(&mut self, id: &str, confirmed: bool) -> Result<(), String> {
        if !confirmed {
            return Err("请核对新目标并明确确认恢复。".into());
        }
        let pending = self
            .pending
            .as_mut()
            .filter(|p| p.view.candidate_id == id)
            .ok_or("备份候选已失效，请重新选择。")?;
        let verified = pending.verified.take().ok_or("请先校验恢复材料。")?;
        pending.view.verified = false;
        let mut vault = verified
            .restore_to_new(&pending.target, self.keys.clone(), verify_sample)
            .map_err(|e| e.to_string())?;
        self.stored = Some(read_report(&mut vault, &pending.target)?);
        self.pending = None;
        Ok(())
    }
    pub fn read_latest(&mut self) -> Result<(), String> {
        self.pending = None;
        let mut paths = vec![];
        for entry in fs::read_dir(self.folder("restored")).map_err(|_| "无法读取恢复目录。")?
        {
            let entry = entry.map_err(|_| "无法读取恢复记录。")?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.len() == 57
                && name.as_bytes()[..20].iter().all(u8::is_ascii_digit)
                && name.as_bytes()[20] == b'-'
                && uuid::Uuid::parse_str(&name[21..]).is_ok()
            {
                paths.push(entry.path());
            }
        }
        paths.sort();
        let root = paths.last().ok_or("尚无已确认的恢复目标。")?;
        let mut vault = ManagedVault::open(root, self.keys.clone())
            .map_err(|e| format!("最近的恢复目标无法打开：{e}"))?;
        self.stored = Some(read_report(&mut vault, root)?);
        Ok(())
    }
}

fn verify_sample(db: &EncryptedDatabase) -> Result<(), VaultError> {
    let (count,amount,bytes):(i64,String,Vec<u8>)=db.read(|c|c.query_row("SELECT (SELECT count(*) FROM recovery_ui_sample),amount,original FROM recovery_ui_sample WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))))?;
    if count != 1 || amount != SAMPLE || bytes != [0, 255, 16, 128] {
        return Err(VaultError::InvalidVault);
    }
    Ok(())
}
fn read_report<K: KeyRepository>(
    vault: &mut ManagedVault<K>,
    root: &Path,
) -> Result<StoredView, String> {
    verify_sample(vault.database()).map_err(|_| "恢复样本整体读取校验失败。")?;
    Ok(StoredView {
        location: root.display().to_string(),
        revision: vault.revision().to_string(),
        decimal_echo: SAMPLE.into(),
        original_hex: "00 FF 10 80".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nanfeng_storage::{
        credentials::{CredentialError, KeyId},
        vault::DatabaseKey,
    };
    use std::{collections::HashMap, sync::Mutex};
    #[derive(Default)]
    struct Keys(Mutex<HashMap<String, [u8; 32]>>);
    impl KeyRepository for Keys {
        fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            let mut map = self.0.lock().unwrap();
            let seed = (map.len() + 1) as u8;
            map.insert(id.to_string(), [seed; 32]);
            Ok(DatabaseKey::from_bytes([seed; 32]))
        }
        fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            self.0
                .lock()
                .unwrap()
                .get(&id.to_string())
                .copied()
                .map(DatabaseKey::from_bytes)
                .ok_or(CredentialError::Missing)
        }
    }
    #[test]
    fn material_never_crosses_view_and_preview_requires_fresh_confirmation() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Arc::new(Keys::default());
        let mut flow = RecoveryWorkflow::new(dir.path().join("ui"), keys.clone()).unwrap();
        flow.prepare_export().unwrap();
        let export = flow.view(false).export.unwrap();
        let material = flow.folder("materials").join("secret.nfzrecovery");
        assert!(flow.acknowledge_export(&export.export_id, true).is_err());
        flow.export_material(&export.export_id, &material).unwrap();
        assert!(flow.export_material(&export.export_id, &material).is_err());
        let secret = Zeroizing::new(fs::read_to_string(&material).unwrap());
        assert!(
            !serde_json::to_string(&flow.view(false))
                .unwrap()
                .contains(secret.as_str())
        );
        flow.acknowledge_export(&export.export_id, true).unwrap();
        assert!(flow.export.as_ref().unwrap().code.is_none());
        flow.select_backup(Path::new(&export.backup_path)).unwrap();
        let p = flow.view(false).preview.unwrap();
        assert!(!p.verified);
        assert!(!Path::new(&p.target_path).exists());
        assert!(flow.confirm_restore(&p.candidate_id, true).is_err());
        let wrong = flow.folder("materials").join("wrong.nfzrecovery");
        fs::write(&wrong, b"NFZR1-invalid").unwrap();
        assert!(flow.verify_material(&p.candidate_id, &wrong).is_err());
        assert!(!Path::new(&p.target_path).exists());
        flow.verify_material(&p.candidate_id, &material).unwrap();
        assert!(flow.confirm_restore(&p.candidate_id, false).is_err());
        assert!(flow.confirm_restore("stale", true).is_err());
        flow.confirm_restore(&p.candidate_id, true).unwrap();
        assert!(flow.confirm_restore(&p.candidate_id, true).is_err());
        drop(flow);
        let mut reopened = RecoveryWorkflow::new(dir.path().join("ui"), keys).unwrap();
        reopened.read_latest().unwrap();
        assert_eq!(reopened.view(false).stored.unwrap().decimal_echo, SAMPLE);
    }
    #[test]
    fn replaced_source_is_not_reopened_and_bad_material_revokes_previous_verification() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Arc::new(Keys::default());
        let mut flow = RecoveryWorkflow::new(dir.path().join("ui"), keys).unwrap();
        flow.prepare_export().unwrap();
        let e = flow.view(false).export.unwrap();
        let path = flow.folder("materials").join("material.nfzrecovery");
        flow.export_material(&e.export_id, &path).unwrap();
        flow.acknowledge_export(&e.export_id, true).unwrap();
        flow.select_backup(Path::new(&e.backup_path)).unwrap();
        let p = flow.view(false).preview.unwrap();
        fs::write(&e.backup_path, b"source replaced after selection").unwrap();
        flow.verify_material(&p.candidate_id, &path).unwrap();
        let bad = flow.folder("materials").join("bad.nfzrecovery");
        fs::write(&bad, b"invalid").unwrap();
        assert!(flow.verify_material(&p.candidate_id, &bad).is_err());
        assert!(flow.confirm_restore(&p.candidate_id, true).is_err());
        assert!(!Path::new(&p.target_path).exists());
        flow.verify_material(&p.candidate_id, &path).unwrap();
        flow.reset_pending();
        assert!(flow.confirm_restore(&p.candidate_id, true).is_err());
        assert!(!Path::new(&p.target_path).exists());
        assert!(flow.select_backup(Path::new(&e.backup_path)).is_err());
        assert!(flow.view(false).preview.is_none());
        let outside = dir.path().join("outside.nfzrecovery");
        assert!(flow.export_material(&e.export_id, &outside).is_err());
        assert!(!outside.exists());
    }
}
