//! The only Windows source-file reader. No frontend-provided path is accepted.
use nanfeng_core::file_input::MAX_FILE_BYTES;
use std::{
    fs::OpenOptions,
    io::Read,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND},
        Storage::FileSystem::*,
        System::Com::*,
        UI::Shell::{Common::COMDLG_FILTERSPEC, *},
    },
    core::{PCWSTR, w},
};
use zeroize::Zeroizing;

pub struct SelectedFile {
    pub name: String,
    pub bytes: Zeroizing<Vec<u8>>,
}

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn system_error(stage: &str, e: windows::core::Error) -> String {
    format!("{stage}失败（Windows {:08X}），请重试。", e.code().0 as u32)
}

/// Must run on a dedicated STA thread; the owning application window is passed
/// natively. COM allocations and interfaces never cross this thread boundary.
pub fn pick(owner: usize) -> Result<Option<SelectedFile>, String> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).ok() }
        .map_err(|e| system_error("打开文件选择窗口", e))?;
    let _apartment = Apartment;
    // SAFETY: this thread owns the initialized COM apartment and drops every COM
    // object before Apartment. The HWND was obtained from the live Tauri window.
    let path = unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| system_error("创建文件选择窗口", e))?;
        dialog
            .SetOptions(
                FOS_FORCEFILESYSTEM
                    | FOS_FILEMUSTEXIST
                    | FOS_PATHMUSTEXIST
                    | FOS_NOCHANGEDIR
                    | FOS_DONTADDTORECENT
                    | FOS_NODEREFERENCELINKS,
            )
            .map_err(|e| system_error("设置文件选择范围", e))?;
        dialog
            .SetFileTypes(&[COMDLG_FILTERSPEC {
                pszName: w!("文本工程样本 (*.txt; *.csv)"),
                pszSpec: w!("*.txt;*.csv"),
            }])
            .map_err(|e| system_error("设置文件格式", e))?;
        dialog
            .SetTitle(w!("选择本地 TXT / CSV 工程样本（最多 1 MiB）"))
            .map_err(|e| system_error("设置窗口标题", e))?;
        match dialog.Show(Some(HWND(owner as *mut _))) {
            Ok(()) => (),
            Err(e) if e.code().0 == 0x8007_04c7_u32 as i32 => return Ok(None),
            Err(e) => return Err(system_error("文件选择", e)),
        }
        let item = dialog
            .GetResult()
            .map_err(|e| system_error("取得选中文件", e))?;
        let allocated = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|e| system_error("取得本地文件", e))?;
        let text = allocated.to_string();
        CoTaskMemFree(Some(allocated.0.cast()));
        PathBuf::from(text.map_err(|_| "所选文件路径无法解析。")?)
    };
    read_selected(&path).map(Some)
}

fn local_disk_path(path: &str) -> Result<(), String> {
    let text = path.strip_prefix(r"\\?\").unwrap_or(path);
    let bytes = text.as_bytes();
    if bytes.len() < 3
        || !bytes[0].is_ascii_alphabetic()
        || bytes[1] != b':'
        || bytes[2] != b'\\'
        || text[2..].contains(':')
    {
        return Err("仅支持本机磁盘上的普通文件；不读取网络、设备或备用数据流。".into());
    }
    let root = [bytes[0] as u16, b':' as u16, b'\\' as u16, 0];
    let drive = unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) };
    // DRIVE_REMOVABLE, DRIVE_FIXED, DRIVE_RAMDISK; mapped remote drives fail.
    if ![2, 3, 6].contains(&drive) {
        return Err("请选择本地磁盘文件，网络盘不在此工程入口范围内。".into());
    }
    Ok(())
}

/// Native adapter seam; callers supply only the exact result of the system picker.
pub fn read_selected(path: &Path) -> Result<SelectedFile, String> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("文件名无效。")?
        .to_owned();
    if !matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("txt" | "csv")
    ) {
        return Err("仅支持 TXT 和 CSV 工程样本。".into());
    }
    let file = open_local_file(path, MAX_FILE_BYTES as u64)?;
    let size = file.metadata().map_err(|_| "无法读取文件大小。")?.len();
    let mut bytes = Zeroizing::new(Vec::new());
    file.take(MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "读取所选文件失败，请重试。")?;
    if bytes.len() as u64 != size || bytes.len() > MAX_FILE_BYTES {
        return Err("读取期间文件大小发生变化，请重新选择。".into());
    }
    Ok(SelectedFile { name, bytes })
}

pub(crate) fn open_local_file(path: &Path, max_bytes: u64) -> Result<std::fs::File, String> {
    local_disk_path(path.to_str().ok_or("文件路径编码无效。")?)?;
    let file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0 | FILE_FLAG_OPEN_NO_RECALL.0)
        .open(path)
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::PermissionDenied => {
                "文件读取被拒绝或正被其他程序占用，请关闭占用后重试。"
            }
            std::io::ErrorKind::NotFound => "所选文件已移动或不存在，请重新选择。",
            _ => "无法打开所选文件；请确认本地文件可读且未被占用。",
        })?;
    let handle = HANDLE(file.as_raw_handle());
    if unsafe { GetFileType(handle) } != FILE_TYPE_DISK {
        return Err("所选对象不是普通磁盘文件。".into());
    }
    let meta = file.metadata().map_err(|_| "无法校验文件属性。")?;
    let excluded = FILE_ATTRIBUTE_REPARSE_POINT.0
        | FILE_ATTRIBUTE_OFFLINE.0
        | FILE_ATTRIBUTE_RECALL_ON_OPEN.0
        | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0;
    if !meta.is_file() || meta.file_attributes() & excluded != 0 {
        return Err("不读取链接、占位或离线文件；请先准备实际本地副本。".into());
    }
    let mut buffer = vec![0u16; 32768];
    let length =
        unsafe { GetFinalPathNameByHandleW(handle, &mut buffer, FILE_NAME_NORMALIZED) } as usize;
    if length == 0 || length >= buffer.len() {
        return Err("无法确认所选文件的实际位置。".into());
    }
    local_disk_path(&String::from_utf16(&buffer[..length]).map_err(|_| "文件实际路径编码无效。")?)?;
    if meta.len() == 0 {
        return Err("所选文件为空。".into());
    }
    if meta.len() > max_bytes {
        if max_bytes == MAX_FILE_BYTES as u64 {
            return Err("文件超过 1 MiB 工程限制，请选择较小的合成样本。".into());
        }
        return Err("文件超过此工程入口的大小限制。".into());
    }
    Ok(file)
}

#[derive(Clone, Copy)]
pub(crate) enum RecoveryPicker {
    Backup,
    Material,
    SaveMaterial,
}

pub(crate) fn pick_recovery_path(
    owner: usize,
    purpose: RecoveryPicker,
    folder: &Path,
    file_name: &str,
) -> Result<Option<PathBuf>, String> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).ok() }
        .map_err(|e| system_error("打开恢复文件窗口", e))?;
    let _apartment = Apartment;
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    // SAFETY: all interfaces and UTF-16 buffers are owned by this STA call.
    unsafe {
        let save = matches!(purpose, RecoveryPicker::SaveMaterial);
        let class = if save {
            &FileSaveDialog
        } else {
            &FileOpenDialog
        };
        let dialog: IFileDialog = CoCreateInstance(class, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| system_error("创建恢复文件窗口", e))?;
        let mut flags = FOS_FORCEFILESYSTEM
            | FOS_PATHMUSTEXIST
            | FOS_NOCHANGEDIR
            | FOS_DONTADDTORECENT
            | FOS_NODEREFERENCELINKS;
        if !save {
            flags |= FOS_FILEMUSTEXIST;
        }
        dialog
            .SetOptions(flags)
            .map_err(|e| system_error("设置恢复文件范围", e))?;
        let (title, name, spec, extension) = match purpose {
            RecoveryPicker::Backup => (
                w!("选择隔离工程备份（只预览，不恢复）"),
                w!("南枫工程备份 (*.nfzbackup)"),
                w!("*.nfzbackup"),
                w!("nfzbackup"),
            ),
            RecoveryPicker::Material => (
                w!("选择恢复材料（仅在原生端校验）"),
                w!("南枫恢复材料 (*.nfzrecovery)"),
                w!("*.nfzrecovery"),
                w!("nfzrecovery"),
            ),
            RecoveryPicker::SaveMaterial => (
                w!("将恢复材料保存到独立工程材料目录"),
                w!("南枫恢复材料 (*.nfzrecovery)"),
                w!("*.nfzrecovery"),
                w!("nfzrecovery"),
            ),
        };
        dialog
            .SetTitle(title)
            .map_err(|e| system_error("设置标题", e))?;
        dialog
            .SetFileTypes(&[COMDLG_FILTERSPEC {
                pszName: name,
                pszSpec: spec,
            }])
            .map_err(|e| system_error("设置格式", e))?;
        dialog
            .SetDefaultExtension(extension)
            .map_err(|e| system_error("设置扩展名", e))?;
        let folder = wide(folder.to_str().ok_or("工程目录编码无效。")?);
        let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(folder.as_ptr()), None)
            .map_err(|e| system_error("设置工程目录", e))?;
        dialog
            .SetFolder(&item)
            .map_err(|e| system_error("设置工程目录", e))?;
        if save {
            let name = wide(file_name);
            dialog
                .SetFileName(PCWSTR(name.as_ptr()))
                .map_err(|e| system_error("设置材料文件名", e))?;
        }
        match dialog.Show(Some(HWND(owner as *mut _))) {
            Ok(()) => {}
            Err(e) if e.code().0 == 0x8007_04c7_u32 as i32 => return Ok(None),
            Err(e) => return Err(system_error("选择恢复文件", e)),
        }
        let item = dialog
            .GetResult()
            .map_err(|e| system_error("读取选择结果", e))?;
        let allocated = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|e| system_error("读取文件路径", e))?;
        let result = allocated.to_string();
        CoTaskMemFree(Some(allocated.0.cast()));
        let path = result.map_err(|_| "所选路径编码无效。")?;
        local_disk_path(&path)?;
        Ok(Some(PathBuf::from(path)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_local_file_is_read_only_and_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.csv");
        std::fs::write(&path, b"name,value\nSYNTHETIC,12.50\n").unwrap();
        let selected = read_selected(&path).unwrap();
        assert_eq!(selected.bytes.as_slice(), b"name,value\nSYNTHETIC,12.50\n");
        assert_eq!(std::fs::read(&path).unwrap(), selected.bytes.as_slice());
        let huge = dir.path().join("huge.txt");
        std::fs::File::create(&huge)
            .unwrap()
            .set_len(MAX_FILE_BYTES as u64 + 1)
            .unwrap();
        assert!(read_selected(&huge).err().unwrap().contains("1 MiB"));
        assert!(read_selected(&dir.path().join("missing.csv")).is_err());
    }
    #[test]
    fn open_writer_and_stream_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("locked.csv");
        let writer = std::fs::File::create(&path).unwrap();
        assert!(read_selected(&path).is_err());
        drop(writer);
        assert!(read_selected(&PathBuf::from(format!("{}:secret", path.display()))).is_err());
    }
}
