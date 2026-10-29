//! Single-use, credential-free PDF process with a real private-commit/time boundary.
//! The packaged text-only parser runs once per document, outside identity-service.
use std::{ffi::c_void,fs::File,io::{Read,Write},mem::{size_of,forget},os::windows::io::FromRawHandle,path::Path,thread};
use windows::{core::{PCWSTR,PWSTR},Win32::{Foundation::*,Security::SECURITY_ATTRIBUTES,System::{JobObjects::*,Pipes::CreatePipe,Threading::*}}};
pub(crate) const PRIVATE_BYTES:usize=256*1024*1024;
const INPUT:usize=1_048_576;const OUTPUT:usize=INPUT+16384;
pub(crate) struct Outcome{pub stdout:Vec<u8>,pub stderr:Vec<u8>,pub exit_code:u32,pub timed_out:bool,pub pipe_limit_hit:bool,pub peak_private_bytes:usize}
struct Handle(HANDLE);
impl Drop for Handle{fn drop(&mut self){unsafe{let _=CloseHandle(self.0);}}}
impl Handle{fn file(self)->File{let h=self.0;forget(self);unsafe{File::from_raw_handle(h.0)}}}
struct Process{job:Handle,process:Handle}
impl Drop for Process{fn drop(&mut self){unsafe{let _=TerminateJobObject(self.job.0,1);let _=TerminateProcess(self.process.0,1);let _=WaitForSingleObject(self.process.0,1000);}}}
struct Attributes{_storage:Vec<usize>,list:LPPROC_THREAD_ATTRIBUTE_LIST}
impl Drop for Attributes{fn drop(&mut self){unsafe{DeleteProcThreadAttributeList(self.list);}}}
fn err(value:impl std::fmt::Display)->String{#[cfg(test)]eprintln!("PDF_PROCESS_SETUP_ERROR: {value}");let _=value;"PDF解析隔离进程无法安全启动或回收；未生成正文。".into()}
fn wide(s:&str)->Result<Vec<u16>,String>{if s.contains('\0'){return Err(err("embedded NUL"));}Ok(s.encode_utf16().chain(Some(0)).collect())}
fn path(p:&Path)->Result<String,String>{let s=p.to_str().ok_or_else(||err("path"))?;Ok(s.strip_prefix(r"\\?\").unwrap_or(s).to_owned())}
const VERSION:&str="pdfjs-6.3.289-text-layer-v1";
static BUSY:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
struct Permit;
impl Permit{fn acquire()->Result<Self,String>{BUSY.compare_exchange(false,true,std::sync::atomic::Ordering::AcqRel,std::sync::atomic::Ordering::Acquire).map(|_|Self).map_err(|_|"PDF提取正在进行，请等待当前文件完成后重试。".into())}}
impl Drop for Permit{fn drop(&mut self){BUSY.store(false,std::sync::atomic::Ordering::Release);}}
fn extraction(outcome:Outcome)->Result<nanfeng_core::research::ArchiveExtraction,String>{
 let failure=||"PDF文字层提取失败或超出安全限额；未生成部分正文。扫描/OCR未评估。".to_string();
 if outcome.exit_code!=0||outcome.timed_out||outcome.pipe_limit_hit||outcome.peak_private_bytes>PRIVATE_BYTES{return Err(failure());}
 let x:nanfeng_core::research::ArchiveExtraction=serde_json::from_slice(&outcome.stdout).map_err(|_|failure())?;
 if x.format!="pdf"||x.parser_version!=VERSION||x.text.trim().is_empty()||x.text.len()>INPUT||x.text.contains('\0')||x.text_sha256!=nanfeng_core::research::bytes_hash(x.text.as_bytes())||!x.paragraphs.is_empty()||x.pages.is_empty()||x.pages.len()>64{return Err(failure());}
 let mut end=0usize;
 for(i,p)in x.pages.iter().enumerate(){let start=p.byte_start as usize;let next=p.byte_end as usize;
  if p.number as usize!=i+1||start!=end+usize::from(i>0)||next<start||!x.text.is_char_boundary(start)||!x.text.is_char_boundary(next)||(i>0&&x.text.as_bytes().get(end)!=Some(&b'\n')){return Err(failure());}end=next;
 }
 if end!=x.text.len(){return Err(failure());}Ok(x)
}
#[tauri::command]
pub(crate) async fn extract_pdf_text(app:tauri::AppHandle,document:Vec<u8>)->Result<nanfeng_core::research::ArchiveExtraction,String>{
 use tauri::Manager;
 let result=async {
 if document.is_empty()||document.len()>INPUT||!(document.starts_with(b"%PDF-1.")||document.starts_with(b"%PDF-2.")){return Err("PDF原件无效或超过1MiB。".into());}
 let permit=Permit::acquire()?;
 let resources=app.path().resource_dir().map_err(err)?;
 tauri::async_runtime::spawn_blocking(move||{
  let _permit=permit;let package=resources.join("runtime-resources/pdf-parser");let library=package.join("library");
  let manifest:serde_json::Value=serde_json::from_slice(&std::fs::read(package.join("nanfeng-pdf-bundle.json")).map_err(err)?).map_err(err)?;
  if manifest["format"]!=1||manifest["parser_version"]!=VERSION{return Err(err("bundle version"));}
  // Reuse only the executable file; never grant permission to the identity directory.
  extraction(run(&resources.join("runtime-resources/identity-service/node.exe"),&package.join("src/worker.mjs"),&library,&[path(&library)?],&document)?)
 }).await.map_err(err)?
 }.await;
 crate::local_diagnostics::record(crate::local_diagnostics::Event::PdfExtraction,
  if result.is_ok(){crate::local_diagnostics::Outcome::Completed}else{crate::local_diagnostics::Outcome::Failed});
 result
}
unsafe fn pipe(parent_is_read:bool)->Result<(Handle,Handle),String>{
 let attributes=SECURITY_ATTRIBUTES{nLength:size_of::<SECURITY_ATTRIBUTES>() as u32,lpSecurityDescriptor:std::ptr::null_mut(),bInheritHandle:true.into()};
 let(mut read,mut write)=(HANDLE::default(),HANDLE::default());unsafe{CreatePipe(&mut read,&mut write,Some(&attributes),0).map_err(err)?;}
 let(read,write)=(Handle(read),Handle(write));let parent=if parent_is_read{read.0}else{write.0};unsafe{SetHandleInformation(parent,HANDLE_FLAG_INHERIT.0,HANDLE_FLAGS(0)).map_err(err)?;}Ok((read,write))
}
fn drain(mut file:File,limit:usize)->thread::JoinHandle<Result<Vec<u8>,String>>{thread::spawn(move||{let mut data=Vec::new();Read::by_ref(&mut file).take((limit+1)as u64).read_to_end(&mut data).map_err(err)?;Ok(data)})}
// All arguments/paths are trusted packaged configuration, never document strings or URLs.
pub(crate) fn run(node:&Path,script:&Path,library:&Path,args:&[String],input:&[u8])->Result<Outcome,String>{run_with_timeout(node,script,library,args,input,8000)}
fn run_with_timeout(node:&Path,script:&Path,library:&Path,args:&[String],input:&[u8],timeout:u32)->Result<Outcome,String>{
 if input.len()>INPUT||!node.is_file()||!script.is_file()||!library.is_dir(){return Err(err("input"));}
 let node=path(node)?;let script=path(script)?;let library=path(library)?;let helper=path(Path::new(&script).parent().ok_or_else(||err("helper"))?)?;
 let mut words=vec![node.clone(),"--max-old-space-size=64".into(),"--max-semi-space-size=4".into(),"--disallow-code-generation-from-strings".into(),"--permission".into(),format!("--allow-fs-read={helper}"),format!("--allow-fs-read={library}"),script];words.extend_from_slice(args);
 run_owned(&node,&helper,&words,input,timeout,INPUT)
}
// Fixed worker mode; paths come from the ordinary executable, never a document.
pub(crate) fn run_scan(executable:&Path,input:&[u8])->Result<Outcome,String>{
 run_scan_with_timeout(executable,input,15000)
}
pub(crate) fn run_scan_orientation(executable:&Path,input:&[u8])->Result<Outcome,String>{
 if !executable.is_file(){return Err(err("scan orientation executable"))}
 let exe=path(executable)?;let cwd=path(executable.parent().ok_or_else(||err("scan orientation parent"))?)?;
 run_owned(&exe,&cwd,&[exe.clone(),"--research-pdf-scan-orientation-worker-v2".into()],input,15000,INPUT+32768)
}
pub(crate) fn run_scan_crop(executable:&Path,input:&[u8])->Result<Outcome,String>{
 if !executable.is_file(){return Err(err("scan crop executable"))}
 let exe=path(executable)?;let cwd=path(executable.parent().ok_or_else(||err("scan crop parent"))?)?;
 run_owned(&exe,&cwd,&[exe.clone(),"--research-pdf-scan-crop-worker-v3".into()],input,15000,INPUT+32768)
}
pub(crate) fn run_scan_rectification(executable:&Path,input:&[u8])->Result<Outcome,String>{
 if !executable.is_file(){return Err(err("scan rectification executable"))}
 let exe=path(executable)?;let cwd=path(executable.parent().ok_or_else(||err("scan rectification parent"))?)?;
 run_owned(&exe,&cwd,&[exe.clone(),"--research-pdf-scan-rectification-worker-v4".into()],input,15000,INPUT+32768)
}
pub(crate) fn run_image_orientation(executable:&Path,input:&[u8])->Result<Outcome,String>{
 run_image_orientation_with_timeout(executable,input,15000)
}
pub(crate) fn run_image_crop(executable:&Path,input:&[u8])->Result<Outcome,String>{
 if !executable.is_file(){return Err(err("crop executable"))}
 let exe=path(executable)?;let cwd=path(executable.parent().ok_or_else(||err("crop parent"))?)?;
 run_owned(&exe,&cwd,&[exe.clone(),"--research-image-crop-worker-v1".into()],input,15000,INPUT+32768)
}
pub(crate) fn run_image_archive(executable:&Path,input:&[u8])->Result<Outcome,String>{
 if !executable.is_file(){return Err(err("image executable"))}
 let exe=path(executable)?;let cwd=path(executable.parent().ok_or_else(||err("image parent"))?)?;
 run_owned(&exe,&cwd,&[exe.clone(),"--research-image-archive-worker-v1".into()],input,15000,INPUT+32768)
}
pub(crate) fn run_image_rectification(executable:&Path,input:&[u8])->Result<Outcome,String>{
 if !executable.is_file(){return Err(err("rectification executable"))}
 let exe=path(executable)?;let cwd=path(executable.parent().ok_or_else(||err("rectification parent"))?)?;
 run_owned(&exe,&cwd,&[exe.clone(),"--research-image-rectification-worker-v1".into()],input,15000,INPUT+32768)
}
pub(crate) fn run_image_orientation_with_timeout(executable:&Path,input:&[u8],timeout:u32)->Result<Outcome,String>{
 if !executable.is_file(){return Err(err("orientation executable"))}
 let exe=path(executable)?;let cwd=path(executable.parent().ok_or_else(||err("orientation parent"))?)?;
 run_owned(&exe,&cwd,&[exe.clone(),"--research-image-orientation-worker-v1".into()],input,timeout,INPUT+32768)
}
fn run_scan_with_timeout(executable:&Path,input:&[u8],timeout:u32)->Result<Outcome,String>{
 if !executable.is_file(){return Err(err("scan executable"))}
 let exe=path(executable)?;let cwd=path(executable.parent().ok_or_else(||err("scan parent"))?)?;
 run_owned(&exe,&cwd,&[exe.clone(),"--research-pdf-scan-worker-v1".into()],input,timeout,INPUT+32768)
}
fn run_owned(executable:&str,working_directory:&str,words:&[String],input:&[u8],timeout:u32,input_limit:usize)->Result<Outcome,String>{
 if input.len()>input_limit{return Err(err("input"))}
 let command=words.iter().map(|s|{if s.contains('"'){return Err(err("argument quote"));}wide(s)?;Ok(format!("\"{s}\""))}).collect::<Result<Vec<_>,String>>()?.join(" ");if command.len()>16000{return Err(err("command"));}
 let app=wide(executable)?;let cwd=wide(working_directory)?;let mut command=wide(&command)?;
 // Only this allowlist survives; no identity variables, NODE_OPTIONS, user home or APPDATA.
 let system_root=std::env::var("SystemRoot").map_err(err)?;
 let environment=format!("NODE_DISABLE_COLORS=1\0SystemRoot={system_root}\0\0").encode_utf16().collect::<Vec<_>>();
 unsafe{
  let job=Handle(CreateJobObjectW(None,PCWSTR::null()).map_err(err)?);
  let mut limits=JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();limits.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_PROCESS_MEMORY|JOB_OBJECT_LIMIT_ACTIVE_PROCESS|JOB_OBJECT_LIMIT_PROCESS_TIME|JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
  limits.ProcessMemoryLimit=PRIVATE_BYTES;limits.BasicLimitInformation.ActiveProcessLimit=1;limits.BasicLimitInformation.PerProcessUserTimeLimit=5*10_000_000;
  SetInformationJobObject(job.0,JobObjectExtendedLimitInformation,&limits as *const _ as *const c_void,size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()as u32).map_err(err)?;
  // Verify the configured OS limits before any parser instructions may execute.
  let mut verified=JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();QueryInformationJobObject(Some(job.0),JobObjectExtendedLimitInformation,&mut verified as *mut _ as *mut c_void,size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()as u32,None).map_err(err)?;
  if verified.ProcessMemoryLimit!=PRIVATE_BYTES||verified.BasicLimitInformation.LimitFlags!=limits.BasicLimitInformation.LimitFlags||verified.BasicLimitInformation.ActiveProcessLimit!=1||verified.BasicLimitInformation.PerProcessUserTimeLimit!=5*10_000_000{return Err(err("job limits"));}
  let(child_in,parent_in)=pipe(false)?;let(parent_out,child_out)=pipe(true)?;let(parent_err,child_err)=pipe(true)?;
  let inherited=[child_in.0,child_out.0,child_err.0];let mut bytes=0usize;let _=InitializeProcThreadAttributeList(None,1,None,&mut bytes);
  if bytes==0||bytes>4096{return Err(err("attributes"));}
  let mut storage=vec![0usize;bytes.div_ceil(size_of::<usize>())];let list=LPPROC_THREAD_ATTRIBUTE_LIST(storage.as_mut_ptr() as *mut c_void);
  InitializeProcThreadAttributeList(Some(list),1,None,&mut bytes).map_err(err)?;let attributes=Attributes{_storage:storage,list};
  UpdateProcThreadAttribute(attributes.list,0,PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,Some(inherited.as_ptr()as *const c_void),size_of::<[HANDLE;3]>(),None,None).map_err(err)?;
  let mut startup=STARTUPINFOEXW::default();startup.StartupInfo.cb=size_of::<STARTUPINFOEXW>()as u32;startup.StartupInfo.dwFlags=STARTF_USESTDHANDLES;startup.StartupInfo.hStdInput=child_in.0;startup.StartupInfo.hStdOutput=child_out.0;startup.StartupInfo.hStdError=child_err.0;startup.lpAttributeList=attributes.list;
  let mut info=PROCESS_INFORMATION::default();
  CreateProcessW(PCWSTR(app.as_ptr()),Some(PWSTR(command.as_mut_ptr())),None,None,true,CREATE_SUSPENDED|CREATE_NO_WINDOW|CREATE_UNICODE_ENVIRONMENT|EXTENDED_STARTUPINFO_PRESENT,Some(environment.as_ptr()as *const c_void),PCWSTR(cwd.as_ptr()),&startup.StartupInfo,&mut info).map_err(err)?;
  let child=Process{job,process:Handle(info.hProcess)};let main_thread=Handle(info.hThread);
  AssignProcessToJobObject(child.job.0,child.process.0).map_err(err)?;
  drop(child_in);drop(child_out);drop(child_err);drop(attributes);
  if ResumeThread(main_thread.0)==u32::MAX{return Err(err("resume"));}drop(main_thread);
  let payload=input.to_vec();let mut stdin=parent_in.file();let writer=thread::spawn(move||stdin.write_all(&payload));let stdout=drain(parent_out.file(),OUTPUT);let stderr=drain(parent_err.file(),16384);
  let waited=WaitForSingleObject(child.process.0,timeout);let timed_out=waited==WAIT_TIMEOUT;
  if waited!=WAIT_OBJECT_0{TerminateJobObject(child.job.0,1).map_err(err)?;if WaitForSingleObject(child.process.0,1000)!=WAIT_OBJECT_0{return Err(err("terminate"));}}
  let mut exit_code=0;GetExitCodeProcess(child.process.0,&mut exit_code).map_err(err)?;
  let mut metrics=JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();QueryInformationJobObject(Some(child.job.0),JobObjectExtendedLimitInformation,&mut metrics as *mut _ as *mut c_void,size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()as u32,None).map_err(err)?;
  let wrote=writer.join().map_err(|_|err("writer"))?;let stdout=stdout.join().map_err(|_|err("stdout"))??;let stderr=stderr.join().map_err(|_|err("stderr"))??;
  if exit_code==0&&wrote.is_err(){return Err(err("input write"));}let pipe_limit_hit=stdout.len()>OUTPUT||stderr.len()>16384;
  Ok(Outcome{stdout,stderr,exit_code,timed_out,pipe_limit_hit,peak_private_bytes:metrics.PeakProcessMemoryUsed})
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 include!("pdf_worker_privacy_tests.rs");
 fn node()->std::path::PathBuf{std::env::var("NANFENG_PDF_TEST_NODE").expect("explicit isolated Node runtime").into()}
 #[test]
 #[ignore="ordinary explicit worker executable"]
 fn actual_scan_worker_zero_wait_terminates_job_and_has_no_partial_output(){
  let exe=std::path::PathBuf::from(std::env::var("NANFENG_SCAN_WORKER_EXE").unwrap());
  let outcome=run_scan_with_timeout(&exe,b"invalid synthetic input",0).unwrap();
  assert!(outcome.timed_out);assert_ne!(outcome.exit_code,0);assert!(outcome.stdout.is_empty());assert!(outcome.peak_private_bytes<=PRIVATE_BYTES);
  println!("SCAN_WORKER_FORCED_TIMEOUT reclaimed=true partial_output=0");
 }
 #[test]
 fn parser_gate_and_protocol_refuse_overlap_and_invalid_result(){
  let permit=Permit::acquire().unwrap();assert!(Permit::acquire().is_err());drop(permit);drop(Permit::acquire().unwrap());
  let result=serde_json::json!({"format":"pdf","parser_version":VERSION,"text":"甲\n","text_sha256":nanfeng_core::research::bytes_hash("甲\n".as_bytes()),"paragraphs":[],"pages":[{"number":1,"byte_start":0,"byte_end":3},{"number":2,"byte_start":4,"byte_end":4}]});
  let outcome=|value:&serde_json::Value|Outcome{stdout:serde_json::to_vec(value).unwrap(),stderr:vec![],exit_code:0,timed_out:false,pipe_limit_hit:false,peak_private_bytes:1};
  assert!(extraction(outcome(&result)).is_ok());
  for change in 0..4{let mut bad=result.clone();match change{0=>bad["pages"][0]["byte_end"]=1.into(),1=>bad["parser_version"]="unknown".into(),2=>bad["text_sha256"]="0".repeat(64).into(),_=>bad["extra"]=true.into()};assert!(extraction(outcome(&bad)).is_err());}
  let mut failed=outcome(&result);failed.timed_out=true;assert!(extraction(failed).is_err());
 }
 #[test]
 #[ignore="Prepared portable PDF bundle and independent ReportLab samples required"]
 fn packaged_pdf_text_reads_cjk_and_retains_empty_image_page(){
  let repo=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap();
  let package=repo.join("target/pdf-parser-package");let library=package.join("library");let node=repo.join("target/identity-service-package/node.exe");
  let expected:serde_json::Value=serde_json::from_slice(&std::fs::read(repo.join(".runtime/pdf-general-fixtures/expected.json")).unwrap()).unwrap();
  assert!(!library.join("node_modules").exists());assert!(!library.join("standard_fonts").exists());assert!(library.join("cmaps/LICENSE").is_file());
  for(file,key)in[("reportlab-cjk.pdf","cjk_pages"),("reportlab-mixed-image.pdf","mixed_pages")]{
   let raw=std::fs::read(repo.join(".runtime/pdf-general-fixtures").join(file)).unwrap();
   let x=extraction(run(&node,&package.join("src/worker.mjs"),&library,&[path(&library).unwrap()],&raw).unwrap()).unwrap();
   let pages=expected[key].as_array().unwrap();assert_eq!(x.text,pages.iter().map(|p|p.as_str().unwrap()).collect::<Vec<_>>().join("\n"));
   let mut end=0;for(i,p)in pages.iter().enumerate(){let start=end+usize::from(i>0);end=start+p.as_str().unwrap().len();assert_eq!(x.pages[i].byte_start as usize,start);assert_eq!(x.pages[i].byte_end as usize,end);assert_eq!(x.pages[i].number as usize,i+1);}assert_eq!(x.pages.len(),pages.len());
   println!("PACKAGED_PDF {file} bytes={} text={} pages={}",raw.len(),x.text.len(),x.pages.len());
  }
 }
 #[test]
 #[ignore = "Isolated PDF PoC; run scripts/test-pdf-parser-poc.ps1 with prepared assets"]
 fn private_commit_external_buffers_timeout_output_and_credential_environment_are_bounded(){
  let dir=tempfile::tempdir().unwrap();let script=dir.path().join("fixture.mjs");
  std::fs::write(&script,"process.stdout.write(JSON.stringify({keys:Object.keys(process.env).sort(),input:await new Promise(r=>{let s='';process.stdin.on('data',b=>s+=b);process.stdin.on('end',()=>r(s))})}));").unwrap();
  let o=run(&node(),&script,dir.path(),&[],b"synthetic input").unwrap();assert_eq!(o.exit_code,0);assert!(!o.pipe_limit_hit);assert!(!o.timed_out);assert!(o.peak_private_bytes<=PRIVATE_BYTES);
  let value:serde_json::Value=serde_json::from_slice(&o.stdout).unwrap();assert_eq!(value["input"],"synthetic input");assert_eq!(value["keys"],serde_json::json!(["NODE_DISABLE_COLORS","SystemRoot"]));
  std::fs::write(&script,"const buffers=[];for(let i=0;i<64;i++)buffers.push(Buffer.alloc(16*1024*1024,1));process.stdout.write('allocation unexpectedly passed');").unwrap();
  let o=run(&node(),&script,dir.path(),&[],b"").unwrap();assert_ne!(o.exit_code,0);assert!(o.peak_private_bytes<=PRIVATE_BYTES);assert!(o.peak_private_bytes>128*1024*1024);assert!(!String::from_utf8_lossy(&o.stdout).contains("unexpectedly passed"));println!("PDF_JOB_EXTERNAL_BUFFER peak_private_bytes={} exit_code={} limit={PRIVATE_BYTES}",o.peak_private_bytes,o.exit_code);
  std::fs::write(&script,"for(;;){}").unwrap();let o=run_with_timeout(&node(),&script,dir.path(),&[],b"",500).unwrap();assert!(o.timed_out);assert_ne!(o.exit_code,0);
  std::fs::write(&script,"process.stdout.write('x'.repeat(2*1024*1024));").unwrap();let o=run(&node(),&script,dir.path(),&[],b"").unwrap();assert!(o.pipe_limit_hit);assert_eq!(o.stdout.len(),OUTPUT+1);
  let outside=tempfile::tempdir().unwrap();let outside_file=outside.path().join("synthetic.txt");std::fs::write(&outside_file,"synthetic outside document; no user data").unwrap();let denied_write=dir.path().join("denied.txt");
  let code=format!("import fs from 'node:fs';import {{execFileSync}} from 'node:child_process';import {{Worker}} from 'node:worker_threads';const operations=[()=>fs.readFileSync({}),()=>fs.writeFileSync({},'synthetic'),()=>execFileSync(process.execPath,['--version']),()=>new Worker('0',{{eval:true}})];const denied=operations.map(f=>{{try{{f();return 'unexpectedly allowed'}}catch(e){{return e.code}}}});process.stdout.write(JSON.stringify(denied));",serde_json::to_string(&path(&outside_file).unwrap()).unwrap(),serde_json::to_string(&path(&denied_write).unwrap()).unwrap());
  std::fs::write(&script,code).unwrap();let o=run(&node(),&script,dir.path(),&[],b"").unwrap();assert_eq!(o.exit_code,0);let denied:serde_json::Value=serde_json::from_slice(&o.stdout).unwrap();assert_eq!(denied,serde_json::json!(["ERR_ACCESS_DENIED","ERR_ACCESS_DENIED","ERR_ACCESS_DENIED","ERR_ACCESS_DENIED"]));assert!(!denied_write.exists());println!("PDF_PERMISSION read_outside/write/child_process/worker_threads denied");
 }
 #[test]
 #[ignore = "Isolated PDF PoC; run scripts/test-pdf-parser-poc.ps1 with prepared assets"]
 fn isolated_pdfjs_reads_independent_reportlab_cjk_and_ascii_and_refuses_no_text(){
  let repo=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap();
  let worker=repo.join("apps/pdf-parser/src/worker.mjs");let library=repo.join(".runtime/pdfjs-poc/package");
  let expected:serde_json::Value=serde_json::from_slice(&std::fs::read(repo.join(".runtime/pdf-general-fixtures/expected.json")).unwrap()).unwrap();
  for (file,key) in [("reportlab-cjk.pdf","cjk_pages"),("reportlab-ascii.pdf","ascii_pages"),("reportlab-mixed-image.pdf","mixed_pages")]{
   let input=std::fs::read(repo.join(".runtime/pdf-general-fixtures").join(file)).unwrap();
   let o=run(&node(),&worker,&library,&[path(&library).unwrap()],&input).unwrap();
   assert_eq!(o.exit_code,0,"{file}: stderr {}",String::from_utf8_lossy(&o.stderr));assert!(!o.pipe_limit_hit);assert!(!o.timed_out);assert!(o.peak_private_bytes<=PRIVATE_BYTES);
   let value:serde_json::Value=serde_json::from_slice(&o.stdout).unwrap();let pages=expected[key].as_array().unwrap();let text=pages.iter().map(|p|p.as_str().unwrap()).collect::<Vec<_>>().join("\n");
   assert_eq!(value["text"],text,"independent producer full text");assert_eq!(value["parser_version"],"pdfjs-6.3.289-text-layer-v1");
   let mut end=0usize;for(i,p)in pages.iter().enumerate(){let start=end+usize::from(i>0);end=start+p.as_str().unwrap().len();assert_eq!(value["pages"][i],serde_json::json!({"number":i+1,"byte_start":start,"byte_end":end}));}
   println!("PDFJS_POC file={file} input_bytes={} text_bytes={} pages={} peak_private_bytes={} diagnostics_bytes={}",input.len(),text.len(),pages.len(),o.peak_private_bytes,o.stderr.len());
  }
  let input=std::fs::read(repo.join(".runtime/pdf-general-fixtures/reportlab-no-text.pdf")).unwrap();let o=run(&node(),&worker,&library,&[path(&library).unwrap()],&input).unwrap();assert_ne!(o.exit_code,0);assert!(o.stdout.is_empty());
  let input=std::fs::read(repo.join(".runtime/pdf-general-fixtures/expansion-bomb.pdf")).unwrap();assert!(input.len()<INPUT);let o=run(&node(),&worker,&library,&[path(&library).unwrap()],&input).unwrap();assert_ne!(o.exit_code,0);assert!(o.stdout.is_empty());assert!(o.peak_private_bytes<=PRIVATE_BYTES);println!("PDF_EXPANSION_BOMB input_bytes={} peak_private_bytes={} exit_code={} timed_out={}",input.len(),o.peak_private_bytes,o.exit_code,o.timed_out);
 }
}
