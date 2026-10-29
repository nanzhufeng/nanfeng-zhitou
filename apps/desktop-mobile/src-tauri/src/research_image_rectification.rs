//! One complete perspective/enhancement operation under the original bounded Job.
use nanfeng_core::research::*;
use std::io::{Read,Write};
#[derive(serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {language:String,processing:ImageProcessingOptions,rectification:ImageRectification,original_sha256:String}
fn failure()->String{"透视或增强识别失败、无可定位文字或超出限额；未生成部分候选。".into()}
fn payload(raw:&[u8],h:&Header)->Result<Vec<u8>,String>{
 let format=if raw.starts_with(b"\x89PNG\r\n\x1a\n"){"png"}else{"jpeg"};let(w,height)=image_dimensions(raw,format).ok_or_else(failure)?;
 if !matches!(h.language.as_str(),"zh-Hans-CN"|"en-US")||h.original_sha256!=bytes_hash(raw)||!valid_rectification(w,height,&h.rectification)||processed_dimensions(h.rectification.width,h.rectification.height,h.processing.rotation_quarters,h.processing.scale_divisor).is_none(){return Err(failure())}
 let header=serde_json::to_vec(h).map_err(|_|failure())?;if header.len()>1024{return Err(failure())}
 let mut input=(header.len() as u32).to_le_bytes().to_vec();input.extend(header);input.extend(raw);Ok(input)
}
pub(crate) fn worker_cli()->i32{
 if std::env::args().count()!=2||crate::research_pdf_scan::verify_worker_job().is_err(){return 2}
 let run=(||->Result<Vec<u8>,String>{
  let start=std::time::Instant::now();let mut input=vec![];std::io::stdin().take(1_048_576+1029).read_to_end(&mut input).map_err(|_|failure())?;
  if input.len()<5||input.len()>1_048_576+1028{return Err(failure())}let n=u32::from_le_bytes(input[..4].try_into().map_err(|_|failure())?) as usize;
  if n>1024||n+4>=input.len(){return Err(failure())}let h:Header=serde_json::from_slice(&input[4..n+4]).map_err(|_|failure())?;let raw=&input[n+4..];payload(raw,&h)?;
  let x=crate::research_image_ocr::recognize_rectified(raw,&h.language,&h.processing,&h.rectification,start)?;
  if start.elapsed().as_secs_f64()>=12.0{return Err(failure())}let output=serde_json::to_vec(&x).map_err(|_|failure())?;if output.len()>1_048_576+16384{return Err(failure())}Ok(output)
 })();match run{Ok(bytes)=>if std::io::stdout().write_all(&bytes).is_ok(){0}else{2},Err(_)=>2}
}
pub(crate) fn execute(exe:&std::path::Path,raw:&[u8],language:&str,processing:&ImageProcessingOptions,s:&ImageRectification)->Result<ArchiveExtraction,String>{
 let h=Header{language:language.into(),processing:processing.clone(),rectification:s.clone(),original_sha256:bytes_hash(raw)};
 let out=crate::pdf_process::run_image_rectification(exe,&payload(raw,&h)?)?;
 if out.exit_code!=0||out.timed_out||out.pipe_limit_hit||out.peak_private_bytes>crate::pdf_process::PRIVATE_BYTES{return Err(failure())}
 let x:ArchiveExtraction=serde_json::from_slice(&out.stdout).map_err(|_|failure())?;let i=x.image_ocr.as_ref().ok_or_else(failure)?;let p=i.processing.as_ref().ok_or_else(failure)?;
 if !valid_image_ocr(raw,&x,false)||i.reviewed||i.orientation.is_some()||i.language!=language||p.crop_bounds.is_some()||p.rectification.as_ref()!=Some(s)||p.rotation_quarters!=processing.rotation_quarters||p.scale_divisor!=processing.scale_divisor{return Err(failure())}Ok(x)
}
