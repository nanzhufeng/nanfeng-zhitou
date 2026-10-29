//! Ordinary candidate launch ownership. No authentication or finance shortcuts.
use std::{ffi::OsString, fs::{File, OpenOptions}, net::TcpListener, path::{Component, Path, PathBuf}, sync::OnceLock};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};

static ACTIVE: OnceLock<Candidate> = OnceLock::new();
const MARKER: &str = "candidate-runtime-v1.json";
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Marker { schema: u32, profile: String, id: String, root: PathBuf, port: u16, seal: Vec<u8> }
fn claim(marker:&Marker)->Vec<u8> { serde_json::to_vec(&(marker.schema,&marker.profile,&marker.id,&marker.root,marker.port)).expect("marker claim") }
fn protect(bytes:&[u8], decrypt:bool)->Result<Vec<u8>,String> {
    use windows::Win32::{Security::Cryptography::{CryptProtectData,CryptUnprotectData,CRYPT_INTEGER_BLOB,CRYPTPROTECT_UI_FORBIDDEN},Foundation::{LocalFree,HLOCAL}};
    let input=CRYPT_INTEGER_BLOB{cbData:bytes.len() as u32,pbData:bytes.as_ptr() as *mut u8};
    let mut output=CRYPT_INTEGER_BLOB::default();
    unsafe {
        let result=if decrypt {CryptUnprotectData(&input,None,None,None,None,CRYPTPROTECT_UI_FORBIDDEN,&mut output)} else {CryptProtectData(&input,None,None,None,None,CRYPTPROTECT_UI_FORBIDDEN,&mut output)};
        result.map_err(|_|"候选归属封印验证失败")?;
        let value=std::slice::from_raw_parts(output.pbData,output.cbData as usize).to_vec();
        let _=LocalFree(Some(HLOCAL(output.pbData.cast())));Ok(value)
    }
}
pub(crate) struct Candidate {
    pub root: PathBuf,
    pub port: u16,
    pub instance: String,
    _lock: File,
    _directories: Vec<File>,
}
pub(crate) fn active() -> Option<&'static Candidate> { ACTIVE.get() }

pub(crate) fn parse(args: impl IntoIterator<Item=OsString>) -> Result<Option<(PathBuf,u16)>,String> {
    let mut args=args.into_iter(); let mut root=None; let mut port=None;
    while let Some(arg)=args.next() {
        match arg.to_str() {
            Some("--candidate-root") if root.is_none() => root=Some(PathBuf::from(args.next().ok_or("候选根参数缺值")?)),
            Some("--candidate-port") if port.is_none() => port=Some(args.next().and_then(|v|v.to_str().and_then(|s|s.parse::<u16>().ok())).ok_or("候选端口无效")?),
            Some(s) if s.starts_with("--candidate") => return Err("候选参数未知或重复".into()),
            _ => (), // Preserve existing non-candidate launch arguments.
        }
    }
    match (root,port) {
        (None,None)=>Ok(None),
        (Some(root),Some(port)) if port>=1024 && port!=17365 && root.is_absolute() && !root.components().any(|c| matches!(c,Component::ParentDir|Component::CurDir)) => Ok(Some((root,port))),
        _=>Err("候选根须为绝对规范路径，端口须独立且完整指定".into()),
    }
}
fn directories(path: &Path) -> Result<Vec<File>,String> {
    let mut handles=Vec::new();
    for ancestor in path.ancestors() {
        let meta=std::fs::symlink_metadata(ancestor).map_err(|_|"候选目录无法核验")?;
        if !meta.is_dir() || meta.file_attributes() & 0x400 != 0 { return Err("候选目录不得包含重解析路径".into()); }
        // Prevent renaming/replacing ancestors while this process owns the runtime.
        handles.push(OpenOptions::new().read(true).share_mode(3).custom_flags(0x02000000).open(ancestor).map_err(|_|"候选目录无法锁定")?);
    }
    Ok(handles)
}
fn no_reparse_tree(path: &Path) -> Result<(),String> {
    for entry in std::fs::read_dir(path).map_err(|_|"候选资料无法核验")? {
        let entry=entry.map_err(|_|"候选资料无法核验")?;
        let meta=std::fs::symlink_metadata(entry.path()).map_err(|_|"候选资料无法核验")?;
        if meta.file_attributes() & 0x400 != 0 { return Err("候选资料含重解析路径".into()); }
        if meta.is_dir() { no_reparse_tree(&entry.path())?; }
    }
    Ok(())
}
fn folded(path: &Path) -> String { path.to_string_lossy().trim_start_matches(r"\\?\").trim_end_matches(['\\','/']).replace('/',"\\").to_lowercase() }
fn overlaps(a:&Path,b:&Path)->bool {
    let a=folded(a);let b=folded(b);
    a==b || a.starts_with(&(b.clone()+"\\")) || b.starts_with(&(a+"\\"))
}
pub(crate) fn acquire(root: PathBuf, port:u16, defaults:&[PathBuf]) -> Result<Candidate,String> {
    if port<1024 || port==17365 || !root.is_absolute() { return Err("候选参数无效".into()); }
    let parent=root.parent().ok_or("候选根无父目录")?;
    let mut handles=directories(parent)?;
    let parent=std::fs::canonicalize(parent).map_err(|_|"候选父目录无法解析")?;
    let resolved=parent.join(root.file_name().ok_or("候选根无名称")?);
    for default in defaults {
        // Compare the actual existing ancestor, including defaults not created yet.
        let mut base=default.as_path();let mut suffix=Vec::new();
        while !base.exists() { suffix.push(base.file_name().ok_or("正式目录无法解析")?.to_owned());base=base.parent().ok_or("正式目录无法解析")?; }
        let mut canonical=std::fs::canonicalize(base).map_err(|_|"正式目录无法核验")?;
        for name in suffix.into_iter().rev(){canonical.push(name);}
        if overlaps(&resolved,&canonical) { return Err("候选与正式目录重叠".into()); }
    }
    // Refuse occupied/unknown service before creating runtime data. Server binding
    // and OS listener ownership are checked again after spawn to cover races.
    let _port=TcpListener::bind((std::net::Ipv4Addr::LOCALHOST,port)).map_err(|_|"候选端口已被占用")?;
    let existed=resolved.exists();
    if existed {
        handles.extend(directories(&resolved)?);
        no_reparse_tree(&resolved)?;
        if !resolved.join(MARKER).is_file() { return Err("既有目录不是受支持候选资料".into()); }
    } else {
        std::fs::create_dir(&resolved).map_err(|_|"无法建立候选根")?;
        handles.extend(directories(&resolved)?);
    }
    let marker=if existed {
        let file=File::open(resolved.join(MARKER)).map_err(|_|"候选标记不可读")?;
        if file.metadata().map_err(|_|"候选标记不可读")?.len()>4096 {return Err("候选标记无效".into());}
        let value:Marker=serde_json::from_reader(file).map_err(|_|"候选标记无效")?;
        if value.schema!=1 || value.profile!="ordinary-candidate" || value.port!=port || !overlaps(&value.root,&resolved) || folded(&value.root)!=folded(&resolved) || uuid::Uuid::parse_str(&value.id).is_err() { return Err("候选标记归属不一致".into()); }
        if protect(&value.seal,true)? != claim(&value) {return Err("候选归属封印不一致".into());}
        value
    } else {
        let mut value=Marker{schema:1,profile:"ordinary-candidate".into(),id:uuid::Uuid::new_v4().to_string(),root:resolved.clone(),port,seal:vec![]};
        value.seal=protect(&claim(&value),false)?;
        let file=OpenOptions::new().write(true).create_new(true).open(resolved.join(MARKER)).map_err(|_|"候选标记创建失败")?;
        serde_json::to_writer(&file,&value).map_err(|_|"候选标记写入失败")?;file.sync_all().map_err(|_|"候选标记持久化失败")?; value
    };
    let lock=OpenOptions::new().read(true).write(true).create(!existed).truncate(false).share_mode(0).open(resolved.join("owner.lock")).map_err(|_|"候选目录已有拥有者或锁缺失")?;
    let _=marker;
    Ok(Candidate{root:resolved,port,instance:uuid::Uuid::new_v4().to_string(),_lock:lock,_directories:handles})
}
pub(crate) fn initialize(defaults: &[PathBuf]) -> Result<(),String> {
    let Some((root,port))=parse(std::env::args_os().skip(1))? else { return Ok(()); };
    if cfg!(feature="foundation-probe") { return Err("普通候选入口与工程probe互斥".into()); }
    ACTIVE.set(acquire(root,port,defaults)?).map_err(|_|"运行上下文重复初始化".into())
}
pub(crate) fn child_owns_port(pid:u32,port:u16)->bool {
    use windows::Win32::NetworkManagement::IpHelper::{GetExtendedTcpTable,MIB_TCPROW_OWNER_PID,TCP_TABLE_OWNER_PID_LISTENER};
    let mut size=0u32;
    unsafe {
        if GetExtendedTcpTable(None,&mut size,false,2,TCP_TABLE_OWNER_PID_LISTENER,0)!=122 || size<4 {return false;}
        // u32 alignment matches DWORD tables; validate the returned byte bounds.
        let mut buffer=vec![0u32;(size as usize+3)/4];
        if GetExtendedTcpTable(Some(buffer.as_mut_ptr().cast()),&mut size,false,2,TCP_TABLE_OWNER_PID_LISTENER,0)!=0 {return false;}
        let count=buffer[0] as usize;let row_size=std::mem::size_of::<MIB_TCPROW_OWNER_PID>();
        if 4+count*row_size>size as usize {return false;}
        let rows=std::slice::from_raw_parts(buffer.as_ptr().add(1).cast::<MIB_TCPROW_OWNER_PID>(),count);
        let matches:Vec<_>=rows.iter().filter(|r|u16::from_be(r.dwLocalPort as u16)==port).collect();
        matches.len()==1 && matches[0].dwOwningPid==pid && matches[0].dwLocalAddr==u32::from_ne_bytes([127,0,0,1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn candidate_launch_contract_preserves_default_and_rejects_unsafe_roots_ports_and_owners() {
        assert!(parse(Vec::new()).unwrap().is_none());
        for args in [vec!["--candidate-root","relative","--candidate-port","17366"],vec!["--candidate-root","C:/candidate","--candidate-port","17365"],vec!["--candidate-port","17366"],vec!["--candidate-root","C:/candidate","--candidate-root","C:/second","--candidate-port","17366"]] { assert!(parse(args.into_iter().map(OsString::from)).is_err()); }
        let temp=tempfile::tempdir().unwrap();let default=temp.path().join("formal");
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();let port=listener.local_addr().unwrap().port();
        let root=temp.path().join("candidate");
        assert!(acquire(root.clone(),port,&[default.clone()]).is_err());assert!(!root.exists());drop(listener);
        assert!(acquire(default.join("nested"),port,&[default.clone()]).is_err());assert!(!default.exists());
        let unknown=temp.path().join("unknown");std::fs::create_dir(&unknown).unwrap();
        assert!(acquire(unknown.clone(),port,&[default.clone()]).is_err());assert!(!unknown.join("owner.lock").exists());
        let fake=Marker{schema:1,profile:"ordinary-candidate".into(),id:uuid::Uuid::new_v4().to_string(),root:std::fs::canonicalize(&unknown).unwrap(),port,seal:vec![1,2,3]};
        std::fs::write(unknown.join(MARKER),serde_json::to_vec(&fake).unwrap()).unwrap();
        assert!(acquire(unknown.clone(),port,&[default.clone()]).is_err());assert!(!unknown.join("owner.lock").exists());
        let owned=acquire(root.clone(),port,&[default.clone()]).unwrap();
        assert_eq!(owned.root.file_name().unwrap(),"candidate");assert_eq!(owned.port,port);
        assert!(acquire(root.clone(),port,&[default.clone()]).is_err());drop(owned);
        let reopened=acquire(root.clone(),port,&[default.clone()]).unwrap();drop(reopened);
        assert!(acquire(root,port+1,&[default.clone()]).is_err());assert!(!default.exists());
        let listener=TcpListener::bind((std::net::Ipv4Addr::LOCALHOST,port)).unwrap();
        assert!(child_owns_port(std::process::id(),port));assert!(!child_owns_port(std::process::id()+1,port));drop(listener);
    }
}
