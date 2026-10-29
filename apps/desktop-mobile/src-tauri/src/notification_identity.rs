//! Current-user engineering shortcut. No policy, startup, elevation or registry enumeration.
use std::path::{Path, PathBuf};
use windows::{
    Win32::{
        Foundation::PROPERTYKEY,
        Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW},
        System::{
            Com::{
                StructuredStorage::{InitPropVariantFromCLSID, PROPVARIANT, PropVariantToGUID},
                *,
            },
            Variant::VT_EMPTY,
        },
        UI::Shell::{PropertiesSystem::IPropertyStore, *},
    },
    core::{BSTR, GUID, HSTRING, Interface},
};

pub const APP_ID: &str = "com.nanzhufeng.zhitou.poc.notifications";
const APP_ID_KEY: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};
const ACTIVATOR_KEY: PROPERTYKEY = PROPERTYKEY {
    fmtid: APP_ID_KEY.fmtid,
    pid: 26,
};
const DESCRIPTION: &str = "南枫智投 V00 工程通知入口";
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}
fn initialize() -> Result<Apartment, String> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok() }
        .map_err(|_| "无法初始化快捷方式操作。")?;
    Ok(Apartment)
}
fn win_error(error: windows::core::Error) -> String {
    format!(
        "工程通知身份操作失败（Windows {:08X}）。",
        error.code().0 as u32
    )
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentityReport {
    pub app_id: &'static str,
    pub shortcut_valid: bool,
    pub created: bool,
    pub activation_shortcut_valid: bool,
    pub activation_class_id: &'static str,
    pub previous_shortcut_backup: Option<PathBuf>,
}

fn location() -> Result<PathBuf, String> {
    let value = unsafe { SHGetKnownFolderPath(&FOLDERID_Programs, KF_FLAG_DEFAULT, None) }
        .map_err(win_error)?;
    let path = unsafe { value.to_string() };
    unsafe { CoTaskMemFree(Some(value.0.cast())) };
    Ok(PathBuf::from(path.map_err(|_| "开始菜单路径编码无效。")?)
        .join("Nanfeng Zhitou Engineering.lnk"))
}

fn read_wide(buffer: &[u16]) -> Result<String, String> {
    String::from_utf16(
        &buffer[..buffer
            .iter()
            .position(|c| *c == 0)
            .ok_or("快捷方式字段超限。")?],
    )
    .map_err(|_| "快捷方式字段编码无效。".into())
}

/// Public adapter seam: validate only this one shortcut, never resolve or launch it.
pub fn verify_shortcut(path: &Path, executable: &Path) -> Result<bool, String> {
    verify_shortcut_identity(path, executable, APP_ID, DESCRIPTION)
}
fn verify_shortcut_identity(path: &Path, executable: &Path, app_id: &str, description_text: &str) -> Result<bool, String> {
    if !path.exists() {
        return Ok(false);
    }
    if path
        .symlink_metadata()
        .map_err(|_| "无法检查快捷方式。")?
        .file_type()
        .is_symlink()
    {
        return Err("工程快捷方式位置被链接占用，不会改动。".into());
    }
    if path.metadata().map_err(|_| "无法读取快捷方式大小。")?.len() > 65536 {
        return Err("工程快捷方式超限。".into());
    }
    unsafe {
        let link: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(win_error)?;
        link.cast::<IPersistFile>()
            .map_err(win_error)?
            .Load(&HSTRING::from(path.as_os_str()), STGM_READ)
            .map_err(win_error)?;
        let mut target = vec![0u16; 32768];
        link.GetPath(&mut target, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)
            .map_err(win_error)?;
        let mut args = vec![0u16; 1024];
        link.GetArguments(&mut args).map_err(win_error)?;
        let mut description = vec![0u16; 256];
        link.GetDescription(&mut description).map_err(win_error)?;
        let props: IPropertyStore = link.cast().map_err(win_error)?;
        let id = BSTR::try_from(&props.GetValue(&APP_ID_KEY).map_err(win_error)?)
            .map_err(win_error)?
            .to_string();
        if !read_wide(&target)?
            .eq_ignore_ascii_case(executable.to_str().ok_or("工程程序路径无效。")?)
            || !read_wide(&args)?.is_empty()
            || read_wide(&description)? != description_text
            || id != app_id
        {
            return Err("工程快捷方式已指向其他目标或身份，不会覆盖。".into());
        }
    }
    Ok(true)
}

/// Create through a same-directory temporary file, then publish without overwrite.
pub fn create_shortcut(path: &Path, executable: &Path) -> Result<bool, String> {
    create_shortcut_identity(path, executable, APP_ID, DESCRIPTION, true)
}
fn create_shortcut_identity(path: &Path, executable: &Path, app_id: &str, description: &str, activator: bool) -> Result<bool, String> {
    if verify_shortcut_identity(path, executable, app_id, description)? {
        return Ok(false);
    }
    let temporary = tempfile::NamedTempFile::new_in(path.parent().ok_or("快捷方式目录无效。")?)
        .map_err(|_| "无法准备快捷方式临时文件。")?
        .into_temp_path();
    unsafe {
        let link: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(win_error)?;
        link.SetPath(&HSTRING::from(executable.as_os_str()))
            .map_err(win_error)?;
        link.SetDescription(&HSTRING::from(description))
            .map_err(win_error)?;
        link.SetWorkingDirectory(&HSTRING::from(
            executable.parent().ok_or("工程程序目录无效。")?.as_os_str(),
        ))
        .map_err(win_error)?;
        let props: IPropertyStore = link.cast().map_err(win_error)?;
        props
            .SetValue(&APP_ID_KEY, &PROPVARIANT::from(app_id))
            .map_err(win_error)?;
        if activator { props
            .SetValue(
                &ACTIVATOR_KEY,
                &InitPropVariantFromCLSID(&crate::notification_activation::ACTIVATOR_ID)
                    .map_err(win_error)?,
            )
            .map_err(win_error)?; }
        props.Commit().map_err(win_error)?;
        link.cast::<IPersistFile>()
            .map_err(win_error)?
            .Save(&HSTRING::from(temporary.as_os_str()), true)
            .map_err(win_error)?;
    }
    if !verify_shortcut_identity(&temporary, executable, app_id, description)? {
        return Err("快捷方式写入校验失败。".into());
    }
    temporary
        .persist_noclobber(path)
        .map_err(|_| "快捷方式发布失败或目标已存在，不会覆盖。")?;
    Ok(true)
}

/// Explicit product opt-in prepares its own shortcut and current-user AUMID identity.
/// It does not change notification policy, other apps or register startup activation.
pub(crate) fn prepare_local_notifications(app_id: &str) -> Result<(), String> {
    let _apartment = initialize()?;
    let executable = std::env::current_exe().map_err(|_| "无法定位当前程序。")?;
    let value = unsafe { SHGetKnownFolderPath(&FOLDERID_Programs, KF_FLAG_DEFAULT, None) }.map_err(win_error)?;
    let path = unsafe { value.to_string() };
    unsafe { CoTaskMemFree(Some(value.0.cast())) };
    let name = if cfg!(debug_assertions) { "南枫智投本机提醒 Debug.lnk" } else { "南枫智投本机提醒.lnk" };
    create_shortcut_identity(&PathBuf::from(path.map_err(|_| "开始菜单路径编码无效。")?).join(name), &executable, app_id, "南枫智投本机通用提醒", false)?;
    let registry_path=format!("Software\\Classes\\AppUserModelId\\{app_id}");
    let display=if cfg!(debug_assertions){"南枫智投本机提醒 Debug"}else{"南枫智投本机提醒"};
    match windows_registry::CURRENT_USER.open(&registry_path) {
        Ok(key)=>{
            if key.get_string("DisplayName").ok().as_deref()!=Some(display) || key.get_string("NanfengExecutable").ok().as_deref()!=executable.to_str(){
                return Err("本应用通知登记与当前程序不匹配；不会覆盖既有登记。".into());
            }
        }
        Err(error) if error.code().0==0x80070002_u32 as i32=>{
            let key=windows_registry::CURRENT_USER.create(&registry_path).map_err(|_|"无法建立本应用通知登记。")?;
            key.set_string("NanfengExecutable",executable.to_str().ok_or("程序路径编码无效")?).map_err(|_|"无法登记本应用程序路径。")?;
            key.set_string("DisplayName",display).map_err(|_|"无法登记本应用通知名称。")?;
        }
        Err(_)=>return Err("无法核对本应用通知登记；不会更改系统通知策略。".into()),
    }
    Ok(())
}

pub fn verify_activation_shortcut(path: &Path, executable: &Path) -> Result<bool, String> {
    if !verify_shortcut(path, executable)? {
        return Ok(false);
    }
    unsafe {
        let link: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(win_error)?;
        link.cast::<IPersistFile>()
            .map_err(win_error)?
            .Load(&HSTRING::from(path.as_os_str()), STGM_READ)
            .map_err(win_error)?;
        let props: IPropertyStore = link.cast().map_err(win_error)?;
        let value = props.GetValue(&ACTIVATOR_KEY).map_err(win_error)?;
        if value.Anonymous.Anonymous.vt == VT_EMPTY {
            return Ok(false);
        }
        if PropVariantToGUID(&value).map_err(win_error)?
            != crate::notification_activation::ACTIVATOR_ID
        {
            return Err("工程快捷方式包含其他激活器，不会覆盖。".into());
        }
    }
    Ok(true)
}

/// Upgrade only the validated legacy shortcut. Preserve its exact prior file as backup.
pub fn prepare_activation_shortcut(
    path: &Path,
    executable: &Path,
) -> Result<Option<PathBuf>, String> {
    if verify_activation_shortcut(path, executable)? {
        return Ok(None);
    }
    if !verify_shortcut(path, executable)? {
        return Err("请先准备本应用工程快捷方式。".into());
    }
    let original = std::fs::read(path).map_err(|_| "无法保存旧快捷方式指纹。")?;
    let staged = tempfile::tempdir_in(path.parent().ok_or("快捷方式目录无效。")?)
        .map_err(|_| "无法准备激活快捷方式。")?;
    let replacement = staged.path().join("activation.lnk");
    create_shortcut(&replacement, executable)?;
    if !verify_activation_shortcut(&replacement, executable)? {
        return Err("新激活快捷方式校验失败。".into());
    }
    verify_shortcut(path, executable)?;
    if std::fs::read(path).map_err(|_| "无法再次核对旧快捷方式。")? != original {
        return Err("旧快捷方式已变化，未替换。".into());
    }
    let backup = path.with_extension(format!("lnk.previous-{}", uuid::Uuid::new_v4().simple()));
    if backup.exists() {
        return Err("快捷方式备份目标已存在。".into());
    }
    unsafe {
        ReplaceFileW(
            &HSTRING::from(path.as_os_str()),
            &HSTRING::from(replacement.as_os_str()),
            &HSTRING::from(backup.as_os_str()),
            REPLACE_FILE_FLAGS(0),
            None,
            None,
        )
    }
    .map_err(win_error)?;
    if !verify_activation_shortcut(path, executable)?
        || std::fs::read(&backup).map_err(|_| "无法核对旧快捷方式备份。")? != original
    {
        return Err("升级后的快捷方式核对失败，旧文件备份已保留。".into());
    }
    Ok(Some(backup))
}

pub fn inspect_or_prepare(prepare: bool) -> Result<IdentityReport, String> {
    let _apartment = initialize()?;
    let path = location()?;
    let executable = std::env::current_exe().map_err(|_| "无法定位当前工程程序。")?;
    let created = if prepare {
        create_shortcut(&path, &executable)?
    } else {
        false
    };
    let previous_shortcut_backup = if prepare {
        prepare_activation_shortcut(&path, &executable)?
    } else {
        None
    };
    Ok(IdentityReport {
        app_id: APP_ID,
        shortcut_valid: verify_shortcut(&path, &executable)?,
        created,
        activation_shortcut_valid: verify_activation_shortcut(&path, &executable)?,
        activation_class_id: crate::notification_activation::ACTIVATOR_ID_TEXT,
        previous_shortcut_backup,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcut_identity_is_idempotent_and_conflict_does_not_overwrite() {
        let _apartment = initialize().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let shortcut = dir.path().join("probe.lnk");
        let exe = std::env::current_exe().unwrap();
        assert!(!verify_shortcut(&shortcut, &exe).unwrap());
        assert!(create_shortcut(&shortcut, &exe).unwrap());
        assert!(verify_shortcut(&shortcut, &exe).unwrap());
        assert!(verify_activation_shortcut(&shortcut, &exe).unwrap());
        let bytes = std::fs::read(&shortcut).unwrap();
        assert!(!create_shortcut(&shortcut, &exe).unwrap());
        assert!(create_shortcut(&shortcut, &dir.path().join("different.exe")).is_err());
        assert_eq!(std::fs::read(&shortcut).unwrap(), bytes);
    }
    #[test]
    fn legacy_shortcut_upgrade_preserves_backup_and_rejects_foreign_activator() {
        let _apartment = initialize().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let shortcut = dir.path().join("legacy.lnk");
        let exe = std::env::current_exe().unwrap();
        create_shortcut(&shortcut, &exe).unwrap();
        let set_activator = |value: &PROPVARIANT| unsafe {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            let file: IPersistFile = link.cast().unwrap();
            file.Load(&HSTRING::from(shortcut.as_os_str()), STGM_READWRITE)
                .unwrap();
            let props: IPropertyStore = link.cast().unwrap();
            props.SetValue(&ACTIVATOR_KEY, value).unwrap();
            props.Commit().unwrap();
            file.Save(&HSTRING::from(shortcut.as_os_str()), true)
                .unwrap();
        };
        set_activator(&PROPVARIANT::default());
        let original = std::fs::read(&shortcut).unwrap();
        assert!(!verify_activation_shortcut(&shortcut, &exe).unwrap());
        let backup = prepare_activation_shortcut(&shortcut, &exe)
            .unwrap()
            .unwrap();
        assert_eq!(std::fs::read(backup).unwrap(), original);
        assert!(verify_activation_shortcut(&shortcut, &exe).unwrap());
        assert!(
            prepare_activation_shortcut(&shortcut, &exe)
                .unwrap()
                .is_none()
        );
        set_activator(&unsafe { InitPropVariantFromCLSID(&GUID::from_u128(1)).unwrap() });
        let foreign = std::fs::read(&shortcut).unwrap();
        assert!(prepare_activation_shortcut(&shortcut, &exe).is_err());
        assert_eq!(std::fs::read(shortcut).unwrap(), foreign);
    }
}
