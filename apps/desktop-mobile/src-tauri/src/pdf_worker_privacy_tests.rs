// Run only with an explicitly bound ordinary executable and synthetic source.
#[test]
#[ignore = "Explicit ordinary Release resources and retained synthetic mixed PDF"]
fn production_pdf_worker_modes_preserve_success_protocol_and_reject_private_failure_output() {
 use crate::research_pdf_scan::*;
 use nanfeng_core::research::*;
 let exe=std::path::PathBuf::from(std::env::var("NF_G16_BOUNDED_EXE").unwrap());
 let resources=exe.parent().unwrap();
 let fixture=std::path::PathBuf::from(std::env::var("NF_G16_BOUNDED_PDF").unwrap());
 let raw=std::fs::read(&fixture).unwrap();let original_hash=bytes_hash(&raw);
 let package=resources.join("runtime-resources/pdf-parser");let library=package.join("library");
 let plan_out=run(&resources.join("runtime-resources/identity-service/node.exe"),&package.join("src/worker.mjs"),&library,&[path(&library).unwrap(),"--scan-plan-v1".into()],&raw).unwrap();
 assert_eq!(plan_out.exit_code,0);assert!(!plan_out.timed_out&&!plan_out.pipe_limit_hit);assert!(plan_out.peak_private_bytes<=PRIVATE_BYTES);
 let plan:ScanPlan=serde_json::from_slice(&plan_out.stdout).unwrap();validate_plan(&raw,&plan).unwrap();
 assert!(plan.pages.iter().any(|p|p.kind=="scan"));assert!(plan.pages.iter().any(|p|p.kind=="text_layer"));
 let processing=ImageProcessingOptions{rotation_quarters:0,scale_divisor:1};
 let crops=plan.pages.iter().filter(|p|p.kind=="scan").map(|p|{
  let(w,h)=pdf_render_dimensions(p.crop_box_millipoints,p.rotation_quarters).unwrap();
  PdfPageCrop{number:p.number,crop_bounds:[0,0,w,h],rotation_quarters:0,scale_divisor:1}
 }).collect::<Vec<_>>();
 let rectifications=plan.pages.iter().filter(|p|p.kind=="scan").map(|p|{
  let(w,h)=pdf_render_dimensions(p.crop_box_millipoints,p.rotation_quarters).unwrap();
  PdfPageRectification{number:p.number,rectification:ImageRectification{corners:[[0,0],[w,0],[w,h],[0,h]],width:w,height:h,enhancement:ImageEnhancement::Original},rotation_quarters:0,scale_divisor:1}
 }).collect::<Vec<_>>();
 type Runner=fn(&Path,&[u8])->Result<Outcome,String>;
 let modes:[(&str,&str,Runner);5]=[
  ("preview",PREVIEW_WORKER_VERSION,run_scan_crop),
  ("manual",WORKER_VERSION,run_scan),
  ("orientation",AUTO_WORKER_VERSION,run_scan_orientation),
  ("crop",CROP_WORKER_VERSION,run_scan_crop),
  ("rectification",RECTIFICATION_WORKER_VERSION,run_scan_rectification),
 ];
 let mut rows=vec![];
 for(mode,version,runner)in modes {
  let header=WorkerHeader{language:"zh-Hans-CN".into(),processing:processing.clone(),plan:plan.clone(),crop_pages:if mode=="crop"{Some(crops.clone())}else{None},rectification_pages:if mode=="rectification"{Some(rectifications.clone())}else{None},preview:mode=="preview"};
  let input=payload(&raw,&header).unwrap();
  // Same production run_owned path creates the exact Job before resuming EXE.
  let normal=runner(&exe,&input).unwrap();
  println!("G16_WORKER_STAGE mode={mode} exit={} stdoutBytes={} stderrBytes={} timedOut={} pipeLimit={} peak={}",normal.exit_code,normal.stdout.len(),normal.stderr.len(),normal.timed_out,normal.pipe_limit_hit,normal.peak_private_bytes);
  assert_eq!(normal.exit_code,0,"normal {mode}");assert!(!normal.timed_out&&!normal.pipe_limit_hit);assert!(normal.peak_private_bytes<=PRIVATE_BYTES);assert!(normal.stderr.is_empty(),"normal worker stderr {mode}");
  let result=decode_result(&normal.stdout).unwrap();assert_eq!(result.version,version);assert_eq!(result.document_sha256,original_hash);
  assert_eq!(result.pages.iter().map(|p|p.plan.clone()).collect::<Vec<_>>(),plan.pages);
  let frozen=freeze(result,header.language.clone(),processing.clone()).unwrap();assert!(valid_pdf_scan(&raw,&frozen,false),"complete frozen protocol {mode}");
  // Valid framing/hash/geometry reaches native PDF loading; private bytes are
  // synthetic document content, never executable paths or environment changes.
  let bad=b"%PDF-1.7\nsynthetic-private-worker-C:/private/token-account\ninvalid-native-document";
  let mut bad_header=header.clone();bad_header.plan.document_sha256=bytes_hash(bad);
  let bad_input=payload(bad,&bad_header).unwrap();
  let rejected=runner(&exe,&bad_input).unwrap();assert_eq!(rejected.exit_code,2,"native failure {mode}");assert!(!rejected.timed_out&&!rejected.pipe_limit_hit);assert!(rejected.peak_private_bytes<=PRIVATE_BYTES);
  assert!(rejected.stdout.is_empty(),"no partial candidate {mode}");assert!(rejected.stderr.is_empty(),"no private error/path/stack {mode}");
  assert_eq!(std::fs::read(&fixture).unwrap(),raw,"source bytes preserved");
  rows.push(serde_json::json!({"mode":mode,"workerVersion":version,"normalExit":normal.exit_code,"failureExit":rejected.exit_code,"successBytes":normal.stdout.len(),"successSha256":bytes_hash(&normal.stdout),"normalStderrBytes":normal.stderr.len(),"failureStdoutBytes":rejected.stdout.len(),"failureStderrBytes":rejected.stderr.len(),"normalPeakPrivateBytes":normal.peak_private_bytes,"failurePeakPrivateBytes":rejected.peak_private_bytes,"frozen":frozen}));
 }
 println!("G16_BOUNDED_WORKER_ACTUAL={}",serde_json::json!({"sourceSha256":original_hash,"sourceBytes":raw.len(),"pages":plan.pages.len(),"rows":rows,"productionJobLauncher":true,"ordinaryAuthenticatedFinancialIpcVerified":false,"productionPanicVerified":false}));
}

#[test]
#[ignore = "Explicit ordinary Release and retained synthetic PNG"]
fn production_pdf_worker_modes_preserve_success_protocol_and_reject_private_failure_output_and_image_modes() {
 use nanfeng_core::research::*;
 let exe=std::path::PathBuf::from(std::env::var("NF_G16_BOUNDED_EXE").unwrap());
 let repo=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
 let fixture=repo.join(".runtime/g11-crop-fixtures/upright.png");
 let raw=std::fs::read(&fixture).unwrap();let(w,h)=png_dimensions(&raw).unwrap();
 // Preserve dimensions/chunk lengths but use the illegal PNG bit depth zero
 // and corrupt compressed image bytes. The shape gate accepts this frame.
 let mut bad=raw.clone();let mut at=8;let mut corrupted=false;
 while at+12<=bad.len(){let n=u32::from_be_bytes(bad[at..at+4].try_into().unwrap())as usize;
  if &bad[at+4..at+8]==b"IDAT"&&n>=64 {
   let private=b"synthetic-private-worker-C:/private/token-account";
   for(i,b)in bad[at+8..at+8+n].iter_mut().enumerate(){*b=private[i%private.len()]}
   corrupted=true;break;
  }at+=n+12;
 }
 assert!(corrupted);bad[24]=0;assert_eq!(png_dimensions(&bad),Some((w,h)));
 let options=serde_json::json!({"rotation_quarters":0,"scale_divisor":1});
 let rectification=serde_json::json!({"corners":[[0,0],[w,0],[w,h],[0,h]],"width":w,"height":h,"enhancement":"original"});
 type Runner=fn(&Path,&[u8])->Result<Outcome,String>;
 let modes:[(&str,Runner);4]=[("image_plain",run_image_archive),("image_orientation",run_image_orientation),("image_crop",run_image_crop),("image_rectification",run_image_rectification)];
 let frame=|mode:&str,bytes:&[u8]|{
  let mut header=if mode=="image_orientation"{serde_json::json!({"language":"zh-Hans-CN","scale_divisor":1})}else if mode=="image_rectification"{serde_json::json!({"language":"zh-Hans-CN","processing":options,"rectification":rectification})}else{serde_json::json!({"language":"zh-Hans-CN","processing":options,"crop_bounds":if mode=="image_crop"{serde_json::json!([100,70,1501,411])}else{serde_json::Value::Null},"original":mode=="image_plain"})};
  header["original_sha256"]=serde_json::json!(bytes_hash(bytes));let metadata=serde_json::to_vec(&header).unwrap();
  let mut input=(metadata.len()as u32).to_le_bytes().to_vec();input.extend(metadata);input.extend(bytes);input
 };
 let mut rows=vec![];
 for(mode,runner)in modes {
  let normal=runner(&exe,&frame(mode,&raw)).unwrap();
  println!("G16_IMAGE_STAGE mode={mode} exit={} stdoutBytes={} stderrBytes={} timedOut={} pipeLimit={} peak={}",normal.exit_code,normal.stdout.len(),normal.stderr.len(),normal.timed_out,normal.pipe_limit_hit,normal.peak_private_bytes);
  assert_eq!(normal.exit_code,0,"normal {mode}");assert!(!normal.timed_out&&!normal.pipe_limit_hit);assert!(normal.peak_private_bytes<=PRIVATE_BYTES);assert!(normal.stderr.is_empty());
  let frozen:ArchiveExtraction=serde_json::from_slice(&normal.stdout).unwrap();assert!(valid_image_ocr(&raw,&frozen,false)||valid_image_empty(&raw,&frozen,false));
  let image=frozen.image_ocr.as_ref().unwrap();assert_eq!((image.width,image.height),(w,h));assert_eq!(image.language,"zh-Hans-CN");assert!(!image.reviewed);assert_eq!(frozen.text_sha256,bytes_hash(frozen.text.as_bytes()));
  let rejected=runner(&exe,&frame(mode,&bad)).unwrap();assert_eq!(rejected.exit_code,2,"native decoding failure {mode}");assert!(!rejected.timed_out&&!rejected.pipe_limit_hit);assert!(rejected.peak_private_bytes<=PRIVATE_BYTES);assert!(rejected.stdout.is_empty());assert!(rejected.stderr.is_empty());
  assert_eq!(std::fs::read(&fixture).unwrap(),raw);
  rows.push(serde_json::json!({"mode":mode,"normalExit":normal.exit_code,"failureExit":rejected.exit_code,"successBytes":normal.stdout.len(),"normalStderrBytes":normal.stderr.len(),"failureStdoutBytes":rejected.stdout.len(),"failureStderrBytes":rejected.stderr.len(),"normalPeakPrivateBytes":normal.peak_private_bytes,"failurePeakPrivateBytes":rejected.peak_private_bytes,"frozen":frozen}));
 }
 println!("G16_BOUNDED_IMAGE_ACTUAL={}",serde_json::json!({"sourceSha256":bytes_hash(&raw),"sourceBytes":raw.len(),"corruptDimensionsPreserved":true,"rows":rows,"productionJobLauncher":true,"productionPanicVerified":false}));
}
