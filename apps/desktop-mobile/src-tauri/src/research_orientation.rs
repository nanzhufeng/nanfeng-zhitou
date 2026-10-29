//! Four serial trials under one existing 256MiB/CPU5s/wall15s Job.
use nanfeng_core::research::*;
use std::io::{Read,Write};
#[derive(serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {language:String,scale_divisor:u32,original_sha256:String}
fn failure()->String{"方向试读失败或超出总限额；未保留部分候选，请手动选择方向重试。".into()}
fn payload(raw:&[u8],language:&str,divisor:u32)->Result<Vec<u8>,String>{
 let format=if raw.starts_with(b"\x89PNG\r\n\x1a\n"){"png"}else{"jpeg"};
 if image_dimensions(raw,format).is_none()||!matches!(language,"zh-Hans-CN"|"en-US")||!matches!(divisor,1|2){return Err(failure())}
 let h=serde_json::to_vec(&Header{language:language.into(),scale_divisor:divisor,original_sha256:bytes_hash(raw)}).map_err(|_|failure())?;
 if h.len()>1024{return Err(failure())}let mut input=(h.len() as u32).to_le_bytes().to_vec();input.extend(h);input.extend(raw);Ok(input)
}
pub(crate) fn worker_cli()->i32{
 if std::env::args().count()!=2||crate::research_pdf_scan::verify_worker_job().is_err(){return 2}
 let run=(||->Result<Vec<u8>,String>{
  let mut input=vec![];std::io::stdin().take(1_048_576+1029).read_to_end(&mut input).map_err(|_|failure())?;
  if input.len()<5||input.len()>1_048_576+1028{return Err(failure())}
  let n=u32::from_le_bytes(input[..4].try_into().map_err(|_|failure())?) as usize;
  if n>1024||n+4>=input.len(){return Err(failure())}
  let h:Header=serde_json::from_slice(&input[4..n+4]).map_err(|_|failure())?;let raw=&input[n+4..];
  payload(raw,&h.language,h.scale_divisor)?;if bytes_hash(raw)!=h.original_sha256{return Err(failure())}
  let x=recognize(raw,&h.language,h.scale_divisor,std::time::Instant::now())?;
  let output=serde_json::to_vec(&x).map_err(|_|failure())?;if output.len()>1_048_576+16384{return Err(failure())}Ok(output)
 })();
 match run{Ok(bytes)=>if std::io::stdout().write_all(&bytes).is_ok(){0}else{2},Err(_)=>2}
}
/// All pages and turns share the caller's one soft deadline and the same Job.
pub(crate) fn recognize(raw:&[u8],language:&str,divisor:u32,start:std::time::Instant)->Result<ArchiveExtraction,String>{
  payload(raw,language,divisor)?;let mut trials=vec![];
  for q in 0..4{
   if start.elapsed().as_secs_f64()>=12.0{return Err(failure())}
   trials.push(crate::research_image_ocr::recognize_trial(raw,language,q,divisor).map_err(|_|failure())?);
  }
  if start.elapsed().as_secs_f64()>=12.0{return Err(failure())}
  let format=if raw.starts_with(b"\x89PNG\r\n\x1a\n"){"png"}else{"jpeg"};let(w,height)=image_dimensions(raw,format).ok_or_else(failure)?;
  let recommendation=orientation_winner(&trials);
  // No automatic selection: a person's explicit choice precedes review/save.
  let x=ArchiveExtraction{format:format.into(),parser_version:if format=="png"{PNG_AUTO_VERSION}else{JPEG_AUTO_VERSION}.into(),text:String::new(),text_sha256:bytes_hash(b""),paragraphs:vec![],pages:vec![],pdf_scan:None,
   image_ocr:Some(ArchiveImageOcr{candidate_id:"0".repeat(32),width:w,height,language:language.into(),reviewed:false,words:vec![],processing:None,
    orientation:Some(ArchiveOrientation{policy:ORIENTATION_POLICY.into(),original_sha256:bytes_hash(raw),scale_divisor:divisor,trials,recommended_rotation:recommendation,selected_rotation:None,selection_confirmed:false})})};
  if !valid_image_ocr(raw,&x,false){return Err(failure())}
  Ok(x)
}
pub(crate) fn execute(exe:&std::path::Path,raw:&[u8],language:&str,divisor:u32)->Result<ArchiveExtraction,String>{
 let outcome=crate::pdf_process::run_image_orientation(exe,&payload(raw,language,divisor)?)?;
 if outcome.exit_code!=0||outcome.timed_out||outcome.pipe_limit_hit||outcome.peak_private_bytes>crate::pdf_process::PRIVATE_BYTES{
  #[cfg(test)] eprintln!("ORIENTATION_WORKER exit={} timed_out={} pipe_limit={} peak={} stderr={}",outcome.exit_code,outcome.timed_out,outcome.pipe_limit_hit,outcome.peak_private_bytes,String::from_utf8_lossy(&outcome.stderr));
  return Err(failure())
 }
 let x:ArchiveExtraction=serde_json::from_slice(&outcome.stdout).map_err(|_|failure())?;
 if !valid_image_ocr(raw,&x,false){return Err(failure())}
 let image=x.image_ocr.as_ref().ok_or_else(failure)?;let o=image.orientation.as_ref().ok_or_else(failure)?;
 if image.language!=language||image.reviewed||o.scale_divisor!=divisor||o.selection_confirmed||o.selected_rotation.is_some()
   ||o.trials.iter().filter_map(|t|t.extraction.as_ref()).any(|e|e.image_ocr.as_ref().and_then(|i|i.processing.as_ref()).is_none_or(|p|p.scale_divisor!=divisor)){return Err(failure())}
 Ok(x)
}
