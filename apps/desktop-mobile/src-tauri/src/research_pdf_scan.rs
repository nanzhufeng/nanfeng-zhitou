//! Credential-free bounded protocol. Parent must place this worker in a Job first.
use std::{io::{Read,Write},time::{Instant,Duration}};
use serde::{Serialize,Deserialize};
use nanfeng_core::research::{ArchiveExtraction,ImageProcessingOptions,PdfPageCrop,PdfPageRectification,bytes_hash};
use windows::{Data::Pdf::{PdfDocument,PdfPageRenderOptions},Storage::Streams::{InMemoryRandomAccessStream,DataWriter,DataReader},Graphics::Imaging::BitmapDecoder,Win32::System::WinRT::{RoInitialize,RoUninitialize,RO_INIT_MULTITHREADED}};
pub(crate) const PLAN_VERSION:&str="pdfjs-6.3.289-scan-plan-v1";
pub(crate) const WORKER_VERSION:&str="windows-pdf-scan-worker-v1";
pub(crate) const AUTO_WORKER_VERSION:&str="windows-pdf-scan-orientation-worker-v2";
pub(crate) const CROP_WORKER_VERSION:&str="windows-pdf-scan-crop-worker-v3";
pub(crate) const RECTIFICATION_WORKER_VERSION:&str="windows-pdf-scan-rectification-worker-v4";
pub(crate) const PREVIEW_WORKER_VERSION:&str="windows-pdf-scan-preview-worker-v1";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScanPagePlan {pub number:u32,pub crop_box_millipoints:[i64;4],pub rotation_quarters:u32,pub kind:String,pub text:String}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScanPlan {pub version:String,pub document_sha256:String,pub pages:Vec<ScanPagePlan>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkerHeader {pub language:String,pub processing:ImageProcessingOptions,pub plan:ScanPlan,#[serde(default,skip_serializing_if="Option::is_none")] pub crop_pages:Option<Vec<PdfPageCrop>>,#[serde(default,skip_serializing_if="Option::is_none")] pub rectification_pages:Option<Vec<PdfPageRectification>>,#[serde(default,skip_serializing_if="std::ops::Not::not")] pub preview:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScanPageResult {
 pub plan:ScanPagePlan,pub media_box_dip:[f32;4],pub crop_box_dip:[f32;4],pub display_size_dip:[f32;2],
 pub render_width:u32,pub render_height:u32,
 #[serde(skip)] pub render_png:Vec<u8>,pub render_png_bytes:usize,pub outcome:String,pub extraction:Option<ArchiveExtraction>,
 #[serde(default,skip_serializing_if="Option::is_none")] pub crop_processing:Option<PdfPageCrop>,
 #[serde(default,skip_serializing_if="Option::is_none")] pub rectification_processing:Option<PdfPageRectification>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkerResult {pub version:String,pub document_sha256:String,pub pages:Vec<ScanPageResult>}
pub(crate) fn freeze(result:WorkerResult,language:String,processing:ImageProcessingOptions)->Result<ArchiveExtraction,String>{
 use nanfeng_core::research::*;
 let automatic=result.version==AUTO_WORKER_VERSION;
 let cropped=result.version==CROP_WORKER_VERSION;
 let rectified=result.version==RECTIFICATION_WORKER_VERSION;
 let preview=result.version==PREVIEW_WORKER_VERSION;
 let mut text=String::new();let mut positions=vec![];let mut pages=vec![];
 for (i,mut page) in result.pages.into_iter().enumerate(){
  if i>0{text.push('\n')}let start=text.len() as u32;
  let body=page.extraction.as_ref().map(|x|x.text.clone()).unwrap_or_else(||page.plan.text.clone());text.push_str(&body);
  positions.push(ArchiveParagraph{number:page.plan.number,byte_start:start,byte_end:text.len() as u32});
  let mut pdf_bounds=vec![];
  if let Some(x)=&mut page.extraction{
   let image=x.image_ocr.as_mut().ok_or_else(invalid)?;image.candidate_id="0".repeat(32);
   for word in &image.words{pdf_bounds.push(inverse_pdf_bounds(page.plan.crop_box_millipoints,page.plan.rotation_quarters,(page.render_width,page.render_height),word.bounds).ok_or_else(invalid)?)}
  }
  let options=page.crop_processing.as_ref().map(PdfPageCrop::options).unwrap_or_else(||processing.clone());
  let(pw,ph)=if page.plan.kind=="scan"&&!automatic&&!preview{if let Some(c)=&page.rectification_processing{c.dimensions(page.render_width,page.render_height)}else{processing_dimensions(page.render_width,page.render_height,&options,page.crop_processing.as_ref().map(|c|c.crop_bounds))}.ok_or_else(invalid)?}else{(0,0)};
  pages.push(ArchivePdfScanPage{number:page.plan.number,crop_box_millipoints:page.plan.crop_box_millipoints,rotation_quarters:page.plan.rotation_quarters,kind:page.outcome,text:body,
   render_sha256:if page.render_png.is_empty(){String::new()}else{bytes_hash(&page.render_png)},render_png:page.render_png,render_width:page.render_width,render_height:page.render_height,processed_width:pw,processed_height:ph,crop_processing:page.crop_processing,rectification_processing:page.rectification_processing,extraction:page.extraction.map(Box::new),pdf_bounds});
 }
 Ok(ArchiveExtraction{format:"pdf".into(),parser_version:if rectified{PDF_SCAN_RECTIFICATION_VERSION}else if preview{PDF_SCAN_PREVIEW_VERSION}else if cropped{PDF_SCAN_CROP_VERSION}else if automatic{PDF_SCAN_AUTO_VERSION}else{PDF_SCAN_VERSION}.into(),text_sha256:bytes_hash(text.as_bytes()),text,paragraphs:vec![],pages:positions,image_ocr:None,
  pdf_scan:Some(ArchivePdfScan{candidate_id:"0".repeat(32),original_sha256:result.document_sha256,plan_version:PLAN_VERSION.into(),worker_version:result.version,language,processing,reviewed:false,pages})})
}
fn invalid()->String{"扫描PDF渲染/OCR失败、超限或几何不一致；未生成部分候选。".into()}
pub(crate) fn validate_plan(raw:&[u8],plan:&ScanPlan)->Result<(),String>{
 if raw.is_empty()||raw.len()>1_048_576||!(raw.starts_with(b"%PDF-1.")||raw.starts_with(b"%PDF-2."))||plan.version!=PLAN_VERSION||plan.document_sha256!=bytes_hash(raw)||plan.pages.is_empty()||plan.pages.len()>64{return Err(invalid())}
 let mut total=0;
 for(i,p)in plan.pages.iter().enumerate(){let [l,b,r,t]=p.crop_box_millipoints;total+=p.text.len();
  if p.number as usize!=i+1||p.rotation_quarters>3||l>=r||b>=t||p.crop_box_millipoints.iter().any(|v|v.unsigned_abs()>10_000_000)||p.text.contains('\0')||total>200000||!matches!(p.kind.as_str(),"text_layer"|"scan"|"blank")||(p.kind=="text_layer")==p.text.trim().is_empty(){return Err(invalid())}
 }
 Ok(())
}
pub(crate) fn payload(raw:&[u8],header:&WorkerHeader)->Result<Vec<u8>,String>{
 validate_plan(raw,&header.plan)?;
 if !matches!(header.language.as_str(),"zh-Hans-CN"|"en-US")||header.processing.rotation_quarters>3||!matches!(header.processing.scale_divisor,1|2){return Err(invalid())}
 if let Some(rectifications)=&header.rectification_pages {
  let scans=header.plan.pages.iter().filter(|p|p.kind=="scan").collect::<Vec<_>>();
  if header.preview||header.crop_pages.is_some()||header.processing.rotation_quarters!=0||header.processing.scale_divisor!=1||rectifications.is_empty()||rectifications.len()!=scans.len(){return Err(invalid())}
  for(c,p)in rectifications.iter().zip(scans){let(w,h)=nanfeng_core::research::pdf_render_dimensions(p.crop_box_millipoints,p.rotation_quarters).ok_or_else(invalid)?;if c.number!=p.number||c.dimensions(w,h).is_none(){return Err(invalid())}}
 }
 if header.preview&&(header.crop_pages.is_some()||header.processing.rotation_quarters!=0||header.processing.scale_divisor!=1){return Err(invalid())}
 if let Some(crops)=&header.crop_pages {
  let scans=header.plan.pages.iter().filter(|p|p.kind=="scan").collect::<Vec<_>>();
  if crops.is_empty()||crops.len()!=scans.len()||header.processing.rotation_quarters!=0||header.processing.scale_divisor!=1{return Err(invalid())}
  for(c,p)in crops.iter().zip(scans){let(w,h)=nanfeng_core::research::pdf_render_dimensions(p.crop_box_millipoints,p.rotation_quarters).ok_or_else(invalid)?;
   if c.number!=p.number||nanfeng_core::research::processing_dimensions(w,h,&c.options(),Some(c.crop_bounds)).is_none(){return Err(invalid())}
  }
 }
 let json=serde_json::to_vec(header).map_err(|_|invalid())?;if json.len()>32764{return Err(invalid())}
 let mut input=(json.len() as u32).to_le_bytes().to_vec();input.extend(json);input.extend(raw);Ok(input)
}
// This entry cannot start GUI, identity service, KeyRepository or product runtime.
pub(crate) fn worker_cli()->i32 {
 worker_cli_mode(false)
}
pub(crate) fn worker_cli_mode(automatic:bool)->i32 {
 worker_cli_options(automatic,false,false)
}
pub(crate) fn crop_worker_cli()->i32 {worker_cli_options(false,true,false)}
pub(crate) fn rectification_worker_cli()->i32 {worker_cli_options(false,false,true)}
fn worker_cli_options(automatic:bool,cropped:bool,rectified:bool)->i32 {
 if std::env::args().count()!=2{return 2}
 // Direct invocation without this exact verified Job must refuse before parsing.
 if verify_worker_job().is_err(){return 2}
 let result=(||->Result<Vec<u8>,String>{
  let mut input=Vec::new();std::io::stdin().take(1_048_576+32768+1).read_to_end(&mut input).map_err(|_|invalid())?;
  if input.len()>1_048_576+32768||input.len()<5{return Err(invalid())}
  let n=u32::from_le_bytes(input[..4].try_into().map_err(|_|invalid())?) as usize;
  if n>32764||n+4>=input.len(){return Err(invalid())}
  let header:WorkerHeader=serde_json::from_slice(&input[4..4+n]).map_err(|_|invalid())?;let raw=&input[4+n..];payload(raw,&header)?;
  if automatic&&header.processing.rotation_quarters!=0{return Err(invalid())}
  if (header.crop_pages.is_some()||header.preview)!=cropped||automatic&&header.preview{return Err(invalid())}
  if header.rectification_pages.is_some()!=rectified{return Err(invalid())}
  encode_result(&render(raw,header,automatic)?)
 })();
 match result {Ok(output)=>if std::io::stdout().write_all(&output).is_ok(){0}else{2},Err(_)=>2}
}
// PNGs are binary frames, not JSON byte arrays; the pipe budget stays unchanged.
fn encode_result(result:&WorkerResult)->Result<Vec<u8>,String>{
 let metadata=serde_json::to_vec(result).map_err(|_|invalid())?;if metadata.len()>262144{return Err(invalid())}
 let mut output=b"NSW1".to_vec();output.extend((metadata.len() as u32).to_le_bytes());output.extend(metadata);
 for page in &result.pages {if page.render_png.len()!=page.render_png_bytes{return Err(invalid())}output.extend(&page.render_png)}
 if output.len()>1_048_576+16384{return Err(invalid())}Ok(output)
}
pub(crate) fn decode_result(output:&[u8])->Result<WorkerResult,String>{
 if output.len()<8||output.len()>1_048_576+16384||&output[..4]!=b"NSW1"{return Err(invalid())}
 let n=u32::from_le_bytes(output[4..8].try_into().map_err(|_|invalid())?) as usize;if n>262144||n+8>output.len(){return Err(invalid())}
 let mut result:WorkerResult=serde_json::from_slice(&output[8..8+n]).map_err(|_|invalid())?;let mut at=n+8;let mut total=0usize;
 for page in &mut result.pages {total=total.checked_add(page.render_png_bytes).ok_or_else(invalid)?;if total>524288{return Err(invalid())}let end=at.checked_add(page.render_png_bytes).ok_or_else(invalid)?;page.render_png=output.get(at..end).ok_or_else(invalid)?.to_vec();at=end;}
 if at!=output.len()||!matches!(result.version.as_str(),WORKER_VERSION|AUTO_WORKER_VERSION|CROP_WORKER_VERSION|RECTIFICATION_WORKER_VERSION|PREVIEW_WORKER_VERSION){return Err(invalid())}Ok(result)
}
/// Trusted packaged resources only. Inspection always precedes isolated rendering.
pub(crate) fn execute(resources:&std::path::Path,executable:&std::path::Path,raw:&[u8],language:&str,processing:ImageProcessingOptions)->Result<WorkerResult,String>{
 execute_mode(resources,executable,raw,language,processing,false)
}
pub(crate) fn execute_mode(resources:&std::path::Path,executable:&std::path::Path,raw:&[u8],language:&str,processing:ImageProcessingOptions,automatic:bool)->Result<WorkerResult,String>{
 execute_options(resources,executable,raw,language,processing,automatic,None,false)
}
pub(crate) fn execute_options(resources:&std::path::Path,executable:&std::path::Path,raw:&[u8],language:&str,processing:ImageProcessingOptions,automatic:bool,crop_pages:Option<Vec<PdfPageCrop>>,preview:bool)->Result<WorkerResult,String>{
 execute_specs(resources,executable,raw,language,processing,automatic,crop_pages,preview,None)
}
pub(crate) fn execute_specs(resources:&std::path::Path,executable:&std::path::Path,raw:&[u8],language:&str,processing:ImageProcessingOptions,automatic:bool,crop_pages:Option<Vec<PdfPageCrop>>,preview:bool,rectification_pages:Option<Vec<PdfPageRectification>>)->Result<WorkerResult,String>{
 if automatic&&processing.rotation_quarters!=0{return Err(invalid())}
 if automatic&&(crop_pages.is_some()||preview||rectification_pages.is_some()){return Err(invalid())}
 let cropped=crop_pages.is_some();
 let rectified=rectification_pages.is_some();
 let package=resources.join("runtime-resources/pdf-parser");let library=package.join("library");let node=resources.join("runtime-resources/identity-service/node.exe");
 let marker:serde_json::Value=serde_json::from_slice(&std::fs::read(package.join("nanfeng-pdf-bundle.json")).map_err(|_|invalid())?).map_err(|_|invalid())?;
 if marker["format"]!=1||marker["parser_version"]!="pdfjs-6.3.289-text-layer-v1"{return Err(invalid())}
 let library_arg=library.to_str().ok_or_else(invalid)?.strip_prefix(r"\\?\").unwrap_or(library.to_str().ok_or_else(invalid)?).to_string();
 let checked=|outcome:crate::pdf_process::Outcome|->Result<Vec<u8>,String>{if outcome.exit_code!=0||outcome.timed_out||outcome.pipe_limit_hit||outcome.peak_private_bytes>crate::pdf_process::PRIVATE_BYTES{return Err(invalid())}Ok(outcome.stdout)};
 let plan:ScanPlan=serde_json::from_slice(&checked(crate::pdf_process::run(&node,&package.join("src/worker.mjs"),&library,&[library_arg,"--scan-plan-v1".into()],raw)?)?).map_err(|_|invalid())?;
 let header=WorkerHeader{language:language.into(),processing,plan,crop_pages,preview,rectification_pages};let input=payload(raw,&header)?;
 let outcome=if rectified{crate::pdf_process::run_scan_rectification(executable,&input)?}else if cropped||preview{crate::pdf_process::run_scan_crop(executable,&input)?}else if automatic{crate::pdf_process::run_scan_orientation(executable,&input)?}else{crate::pdf_process::run_scan(executable,&input)?};
 let result=decode_result(&checked(outcome)?)?;
 if result.version!=if rectified{RECTIFICATION_WORKER_VERSION}else if preview{PREVIEW_WORKER_VERSION}else if cropped{CROP_WORKER_VERSION}else if automatic{AUTO_WORKER_VERSION}else{WORKER_VERSION}{return Err(invalid())}
 validate_result(raw,&header,&result)?;
 if !nanfeng_core::research::valid_pdf_scan(raw,&freeze(result.clone(),language.into(),header.processing.clone())?,false){return Err(invalid())}Ok(result)
}
fn validate_result(raw:&[u8],header:&WorkerHeader,result:&WorkerResult)->Result<(),String>{
 payload(raw,header)?;
 let automatic=result.version==AUTO_WORKER_VERSION;
 let cropped=result.version==CROP_WORKER_VERSION;
 let preview=result.version==PREVIEW_WORKER_VERSION;
 let rectified=result.version==RECTIFICATION_WORKER_VERSION;
 if rectified!=header.rectification_pages.is_some()||preview!=header.preview||cropped!=header.crop_pages.is_some()||(!rectified&&!preview&&!automatic&&!cropped&&result.version!=WORKER_VERSION)||result.document_sha256!=bytes_hash(raw)||result.pages.len()!=header.plan.pages.len(){return Err(invalid())}
 for (page,plan) in result.pages.iter().zip(&header.plan.pages){
  if &page.plan!=plan||page.render_png.len()!=page.render_png_bytes||!page.media_box_dip.iter().chain(&page.crop_box_dip).chain(&page.display_size_dip).all(|v|v.is_finite()){return Err(invalid())}
  let requested=header.crop_pages.as_ref().and_then(|cs|cs.iter().find(|c|c.number==plan.number));
  let spec=header.rectification_pages.as_ref().and_then(|cs|cs.iter().find(|c|c.number==plan.number));
  if page.crop_processing.as_ref()!=requested||page.rectification_processing.as_ref()!=spec{return Err(invalid())}
  if plan.kind=="scan" {
   if nanfeng_core::research::pdf_render_dimensions(plan.crop_box_millipoints,plan.rotation_quarters)!=Some((page.render_width,page.render_height))||nanfeng_core::research::png_dimensions(&page.render_png)!=Some((page.render_width,page.render_height)){return Err(invalid())}
   if preview {if page.outcome!="scan_preview"||page.extraction.is_some(){return Err(invalid())}
   }else if automatic {
    let x=page.extraction.as_ref().ok_or_else(invalid)?;let i=x.image_ocr.as_ref().ok_or_else(invalid)?;let o=i.orientation.as_ref().ok_or_else(invalid)?;
    if !nanfeng_core::research::valid_image_ocr(&page.render_png,x,false)||i.reviewed||i.language!=header.language||o.scale_divisor!=header.processing.scale_divisor||o.selected_rotation.is_some()||o.selection_confirmed||page.outcome!=if o.trials.iter().all(|t|t.outcome=="empty"){"ocr_complete_empty"}else{"orientation_pending"}{return Err(invalid())}
   }else{match (&page.extraction,page.outcome.as_str()){
    (Some(x),"ocr_text")=>{let image=x.image_ocr.as_ref().ok_or_else(invalid)?;let p=image.processing.as_ref().ok_or_else(invalid)?;
     let options=spec.map(PdfPageRectification::options).or_else(||requested.map(PdfPageCrop::options)).unwrap_or_else(||header.processing.clone());
     if image.orientation.is_some()||p.rectification.as_ref()!=spec.map(|c|&c.rectification)||p.crop_bounds!=requested.map(|c|c.crop_bounds)||!nanfeng_core::research::valid_image_ocr(&page.render_png,x,false)||image.reviewed||image.language!=header.language||p.rotation_quarters!=options.rotation_quarters||p.scale_divisor!=options.scale_divisor{return Err(invalid())}
    },(None,"ocr_complete_empty")=>(),_=>return Err(invalid())
   }}
  }else if page.outcome!=plan.kind||page.extraction.is_some()||!page.render_png.is_empty()||page.render_width!=0||page.render_height!=0{return Err(invalid())}
 }
 Ok(())
}
pub(crate) fn verify_worker_job()->Result<(),String>{
 use windows::Win32::System::JobObjects::*;
 let mut limits=JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
 unsafe{QueryInformationJobObject(None,JobObjectExtendedLimitInformation,&mut limits as *mut _ as *mut std::ffi::c_void,std::mem::size_of_val(&limits) as u32,None).map_err(|_|invalid())?;}
 let flags=JOB_OBJECT_LIMIT_PROCESS_MEMORY|JOB_OBJECT_LIMIT_ACTIVE_PROCESS|JOB_OBJECT_LIMIT_PROCESS_TIME|JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
 if limits.BasicLimitInformation.LimitFlags!=flags||limits.ProcessMemoryLimit!=crate::pdf_process::PRIVATE_BYTES||limits.BasicLimitInformation.ActiveProcessLimit!=1||limits.BasicLimitInformation.PerProcessUserTimeLimit!=5*10_000_000{return Err(invalid())}Ok(())
}
fn render(raw:&[u8],header:WorkerHeader,automatic:bool)->Result<WorkerResult,String>{
 unsafe{RoInitialize(RO_INIT_MULTITHREADED).map_err(|_|invalid())?};
 struct Apartment;impl Drop for Apartment{fn drop(&mut self){unsafe{RoUninitialize()}}}let _apartment=Apartment;
 let start=Instant::now();let stream=InMemoryRandomAccessStream::new().map_err(|_|invalid())?;let writer=DataWriter::CreateDataWriter(&stream).map_err(|_|invalid())?;writer.WriteBytes(raw).map_err(|_|invalid())?;writer.StoreAsync().map_err(|_|invalid())?.get().map_err(|_|invalid())?;stream.Seek(0).map_err(|_|invalid())?;
 let doc=PdfDocument::LoadFromStreamAsync(&stream).map_err(|_|invalid())?.get().map_err(|_|invalid())?;
 if doc.IsPasswordProtected().map_err(|_|invalid())?||doc.PageCount().map_err(|_|invalid())? as usize!=header.plan.pages.len(){return Err(invalid())}
 let mut pages=vec![];let mut rendered_bytes=0;
 let cropped=header.crop_pages.is_some();
 let rectified=header.rectification_pages.is_some();
 for plan in header.plan.pages {
  let crop_processing=header.crop_pages.as_ref().and_then(|cs|cs.iter().find(|c|c.number==plan.number)).cloned();
  let rectification_processing=header.rectification_pages.as_ref().and_then(|cs|cs.iter().find(|c|c.number==plan.number)).cloned();
  if start.elapsed()>Duration::from_secs(12){return Err(invalid())}
  let page=doc.GetPage(plan.number-1).map_err(|_|invalid())?;let dimensions=page.Dimensions().map_err(|_|invalid())?;let media=dimensions.MediaBox().map_err(|_|invalid())?;let crop=dimensions.CropBox().map_err(|_|invalid())?;let size=page.Size().map_err(|_|invalid())?;
  let [l,b,r,t]=plan.crop_box_millipoints;let expected=[l as f64/750.0,b as f64/750.0,(r-l) as f64/750.0,(t-b) as f64/750.0];
  if page.Rotation().map_err(|_|invalid())?.0!=plan.rotation_quarters as i32||[crop.X,crop.Y,crop.Width,crop.Height].iter().zip(expected).any(|(v,e)|!v.is_finite()||(*v as f64-e).abs()>0.002){return Err(invalid())}
  let(sw,sh)=if plan.rotation_quarters%2==0{(expected[2],expected[3])}else{(expected[3],expected[2])};
  if ![media.X,media.Y,media.Width,media.Height,size.Width,size.Height].iter().all(|v|v.is_finite())||(size.Width as f64-sw).abs()>0.002||(size.Height as f64-sh).abs()>0.002{return Err(invalid())}
  let(mut render_width,mut render_height,mut render_png,mut extraction)=(0,0,vec![],None);let mut outcome=plan.kind.clone();
  if plan.kind=="scan" {
   // Explicit 2 pixels/PDF point, with aspect ratio preserved by actual dimensions.
   (render_width,render_height)=nanfeng_core::research::pdf_render_dimensions(plan.crop_box_millipoints,plan.rotation_quarters).ok_or_else(invalid)?;
   if u64::from(render_width)*u64::from(render_height)>4_000_000{return Err(invalid())}
   let options=PdfPageRenderOptions::new().map_err(|_|invalid())?;options.SetDestinationWidth(render_width).map_err(|_|invalid())?;options.SetDestinationHeight(render_height).map_err(|_|invalid())?;
   let output=InMemoryRandomAccessStream::new().map_err(|_|invalid())?;page.RenderWithOptionsToStreamAsync(&output,&options).map_err(|_|invalid())?.get().map_err(|_|invalid())?;
   let length=output.Size().map_err(|_|invalid())? as usize;rendered_bytes+=length;if length==0||rendered_bytes>524288{return Err(invalid())}
   output.Seek(0).map_err(|_|invalid())?;let reader=DataReader::CreateDataReader(&output).map_err(|_|invalid())?;if reader.LoadAsync(length as u32).map_err(|_|invalid())?.get().map_err(|_|invalid())?!=length as u32{return Err(invalid())}render_png.resize(length,0);reader.ReadBytes(&mut render_png).map_err(|_|invalid())?;
   output.Seek(0).map_err(|_|invalid())?;let decoder=BitmapDecoder::CreateAsync(&output).map_err(|_|invalid())?.get().map_err(|_|invalid())?;
   if decoder.FrameCount().map_err(|_|invalid())?!=1||decoder.PixelWidth().map_err(|_|invalid())?!=render_width||decoder.PixelHeight().map_err(|_|invalid())?!=render_height{return Err(invalid())}
   if header.preview{outcome="scan_preview".into();
   }else if automatic{
    let x=crate::research_orientation::recognize(&render_png,&header.language,header.processing.scale_divisor,start)?;
    outcome=if x.image_ocr.as_ref().unwrap().orientation.as_ref().unwrap().trials.iter().all(|t|t.outcome=="empty"){"ocr_complete_empty"}else{"orientation_pending"}.into();extraction=Some(x);
   }else{extraction=if let Some(c)=&rectification_processing{crate::research_image_ocr::recognize_rectified_optional(&render_png,&header.language,&c.options(),&c.rectification,start)?}else if let Some(c)=&crop_processing{crate::research_image_ocr::recognize_cropped_optional(&render_png,&header.language,&c.options(),c.crop_bounds)?}else{crate::research_image_ocr::recognize_optional(&render_png,&header.language,Some(&header.processing))?};
    outcome=if extraction.is_some(){"ocr_text"}else{"ocr_complete_empty"}.into();}
  }
  let render_png_bytes=render_png.len();pages.push(ScanPageResult{plan,media_box_dip:[media.X,media.Y,media.Width,media.Height],crop_box_dip:[crop.X,crop.Y,crop.Width,crop.Height],display_size_dip:[size.Width,size.Height],render_width,render_height,render_png,render_png_bytes,outcome,extraction,crop_processing,rectification_processing});page.Close().map_err(|_|invalid())?;
 }
 if start.elapsed()>Duration::from_secs(12){return Err(invalid())}
 Ok(WorkerResult{version:if rectified{RECTIFICATION_WORKER_VERSION}else if header.preview{PREVIEW_WORKER_VERSION}else if cropped{CROP_WORKER_VERSION}else if automatic{AUTO_WORKER_VERSION}else{WORKER_VERSION}.into(),document_sha256:bytes_hash(raw),pages})
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn rectification_protocol_requires_every_scan_page_exact_specs_and_keeps_empty_pages(){
  use nanfeng_core::research::*;
  let raw=b"%PDF-1.7 synthetic bounded protocol";
  let plans=(1..=4).map(|number|ScanPagePlan{number,crop_box_millipoints:[10000,30000,70500,70500],rotation_quarters:0,kind:if number<=2{"scan"}else if number==3{"text_layer"}else{"blank"}.into(),text:if number==3{"原文"}else{""}.into()}).collect();
  let spec=ImageRectification{corners:[[10,10],[60,10],[50,40],[20,55]],width:100,height:60,enhancement:ImageEnhancement::Grayscale};
  let cs=vec![PdfPageRectification{number:1,rectification:spec.clone(),rotation_quarters:0,scale_divisor:1},PdfPageRectification{number:2,rectification:ImageRectification{enhancement:ImageEnhancement::Binary128,..spec},rotation_quarters:1,scale_divisor:2}];
  let h=WorkerHeader{language:"zh-Hans-CN".into(),processing:ImageProcessingOptions{rotation_quarters:0,scale_divisor:1},plan:ScanPlan{version:PLAN_VERSION.into(),document_sha256:bytes_hash(raw),pages:plans},crop_pages:None,preview:false,rectification_pages:Some(cs)};assert!(payload(raw,&h).is_ok());
  for m in 0..10{let mut bad=h.clone();match m{0=>{bad.rectification_pages.as_mut().unwrap().pop();},1=>bad.rectification_pages.as_mut().unwrap()[1].number=1,2=>bad.rectification_pages.as_mut().unwrap()[1].number=3,3=>bad.rectification_pages.as_mut().unwrap()[0].rectification.width=0,4=>bad.rectification_pages.as_mut().unwrap()[0].rectification.corners[0][0]=122,5=>bad.preview=true,6=>bad.processing.scale_divisor=2,7=>bad.crop_pages=Some(vec![]),8=>bad.rectification_pages.as_mut().unwrap().swap(0,1),_=>bad.rectification_pages.as_mut().unwrap()[1].rotation_quarters=4};assert!(payload(raw,&bad).is_err(),"request {m}");}
  let mut png=b"\x89PNG\r\n\x1a\n".to_vec();png.extend(13u32.to_be_bytes());png.extend(b"IHDR");png.extend(121u32.to_be_bytes());png.extend(81u32.to_be_bytes());png.extend([8,2,0,0,0]);png.extend([0;4]);png.extend([0;4]);png.extend(b"IEND");png.extend([0;4]);
  let pages=h.plan.pages.iter().map(|p|{let scan=p.kind=="scan";let bytes=if scan{png.clone()}else{vec![]};ScanPageResult{plan:p.clone(),media_box_dip:[0.0;4],crop_box_dip:[0.0;4],display_size_dip:[0.0;2],render_width:if scan{121}else{0},render_height:if scan{81}else{0},render_png_bytes:bytes.len(),render_png:bytes,outcome:if scan{"ocr_complete_empty"}else{&p.kind}.into(),extraction:None,crop_processing:None,rectification_processing:h.rectification_pages.as_ref().unwrap().iter().find(|c|c.number==p.number).cloned()}}).collect();
  let r=WorkerResult{version:RECTIFICATION_WORKER_VERSION.into(),document_sha256:bytes_hash(raw),pages};validate_result(raw,&h,&r).unwrap();let x=freeze(r.clone(),h.language.clone(),h.processing.clone()).unwrap();assert!(valid_pdf_scan(raw,&x,false));let s=x.pdf_scan.unwrap();assert_eq!(s.pages.len(),4);assert_eq!((s.pages[1].processed_width,s.pages[1].processed_height),(30,50));assert_eq!(s.pages[2].text,"原文");assert_eq!(s.pages[3].kind,"blank");assert_eq!(x.text,"\n\n原文\n");
  let mut bad=r.clone();bad.pages[1].rectification_processing.as_mut().unwrap().rectification.enhancement=ImageEnhancement::Original;assert!(validate_result(raw,&h,&bad).is_err());bad=r.clone();bad.pages.pop();assert!(validate_result(raw,&h,&bad).is_err());bad=r.clone();bad.version=CROP_WORKER_VERSION.into();assert!(validate_result(raw,&h,&bad).is_err());
  let mut over=h.clone();over.plan.pages=(1..=65).map(|number|ScanPagePlan{number,..h.plan.pages[0].clone()}).collect();assert!(payload(raw,&over).is_err());let mut over=r;over.pages[0].render_png=vec![0;524289];over.pages[0].render_png_bytes=524289;assert!(decode_result(&encode_result(&over).unwrap()).is_err());assert!(verify_worker_job().is_err());
 }
 #[test]
 fn scan_protocol_rejects_wrong_source_geometry_options_and_unprotected_worker(){
  let raw=b"%PDF-1.4 synthetic";
  let plan=ScanPlan{version:PLAN_VERSION.into(),document_sha256:bytes_hash(raw),pages:vec![ScanPagePlan{number:1,crop_box_millipoints:[10000,30000,310000,230000],rotation_quarters:0,kind:"scan".into(),text:String::new()}]};
  let header=WorkerHeader{language:"zh-Hans-CN".into(),processing:ImageProcessingOptions{rotation_quarters:0,scale_divisor:1},plan,crop_pages:None,preview:false,rectification_pages:None};assert!(payload(raw,&header).is_ok());
  for choice in 0..8 {let mut bad=header.clone();match choice{0=>bad.plan.document_sha256="0".repeat(64),1=>bad.plan.pages[0].number=2,2=>bad.plan.pages[0].rotation_quarters=4,3=>bad.plan.pages[0].crop_box_millipoints[2]=0,4=>bad.plan.pages[0].kind="unknown".into(),5=>bad.plan.pages[0].text="fabricated".into(),6=>bad.processing.scale_divisor=0,_=>bad.language="auto".into()};assert!(payload(raw,&bad).is_err(),"{choice}");}
  assert!(verify_worker_job().is_err());
  let result=WorkerResult{version:WORKER_VERSION.into(),document_sha256:bytes_hash(raw),pages:vec![ScanPageResult{plan:header.plan.pages[0].clone(),media_box_dip:[0.0;4],crop_box_dip:[0.0;4],display_size_dip:[0.0;2],render_width:1,render_height:1,render_png:vec![0,255,128],render_png_bytes:3,outcome:"ocr_complete_empty".into(),extraction:None,crop_processing:None,rectification_processing:None}]};
  let encoded=encode_result(&result).unwrap();assert_eq!(decode_result(&encoded).unwrap().pages[0].render_png,[0,255,128]);
  for choice in 0..3 {let mut bad=encoded.clone();match choice{0=>bad[0]=0,1=>{bad.pop();},_=>bad.push(0)};assert!(decode_result(&bad).is_err());}
  assert!(validate_result(raw,&header,&decode_result(&encoded).unwrap()).is_err());
 }
 #[test]
 #[ignore="ordinary worker executable and explicit synthetic PDF required"]
 fn actual_job_bounded_scan_and_mixed_page_numbers_survive_four_rotations(){
  let repo=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap();let package=repo.join("target/pdf-parser-package");let library=package.join("library");let node=repo.join("target/identity-service-package/node.exe");
  let raw=std::fs::read(std::env::var("NANFENG_SCAN_PDF_FIXTURE").unwrap()).unwrap();
  let outcome=crate::pdf_process::run(&node,&package.join("src/worker.mjs"),&library,&[library.to_str().unwrap().strip_prefix(r"\\?\").unwrap_or(library.to_str().unwrap()).into(),"--scan-plan-v1".into()],&raw).unwrap();
  assert_eq!(outcome.exit_code,0);assert!(!outcome.timed_out&&!outcome.pipe_limit_hit);assert!(outcome.peak_private_bytes<=crate::pdf_process::PRIVATE_BYTES);
  let plan:ScanPlan=serde_json::from_slice(&outcome.stdout).unwrap();validate_plan(&raw,&plan).unwrap();assert_eq!(plan.pages.len(),6);
  for q in 0..4 {let p=&plan.pages[q];assert_eq!(p.number,q as u32+1);assert_eq!(p.rotation_quarters,q as u32);assert_eq!(p.kind,"scan");assert_eq!(p.crop_box_millipoints,if q%2==0{[10000,30000,810000,255000]}else{[10000,30000,235000,830000]});}
  assert_eq!(plan.pages[4].kind,"blank");assert_eq!(plan.pages[4].number,5);assert_eq!(plan.pages[5].kind,"text_layer");assert_eq!(plan.pages[5].text,"Text layer 7");
  let input=payload(&raw,&WorkerHeader{language:"zh-Hans-CN".into(),processing:ImageProcessingOptions{rotation_quarters:0,scale_divisor:1},plan,crop_pages:None,preview:false,rectification_pages:None}).unwrap();
  let exe=std::path::PathBuf::from(std::env::var("NANFENG_SCAN_WORKER_EXE").unwrap());let outcome=crate::pdf_process::run_scan(&exe,&input).unwrap();
  assert_eq!(outcome.exit_code,0,"stderr={} timeout={} peak={}",String::from_utf8_lossy(&outcome.stderr),outcome.timed_out,outcome.peak_private_bytes);assert!(!outcome.timed_out&&!outcome.pipe_limit_hit);assert!(outcome.peak_private_bytes<=crate::pdf_process::PRIVATE_BYTES);
  let result=decode_result(&outcome.stdout).unwrap();assert_eq!(result.version,WORKER_VERSION);assert_eq!(result.document_sha256,bytes_hash(&raw));assert_eq!(result.pages.len(),6);
  for (q,p) in result.pages[..4].iter().enumerate(){assert_eq!((p.render_width,p.render_height),(1600,450));let x=p.extraction.as_ref().unwrap();assert!(nanfeng_core::research::valid_image_ocr(&p.render_png,x,false));assert_eq!(x.paragraphs.len(),2);assert!(!x.image_ocr.as_ref().unwrap().reviewed);assert_eq!(x.image_ocr.as_ref().unwrap().language,"zh-Hans-CN");assert_eq!(p.plan.rotation_quarters,q as u32);println!("ISOLATED_SCAN page={} lines={} words={} bytes={}",p.plan.number,x.paragraphs.len(),x.image_ocr.as_ref().unwrap().words.len(),x.text.len());}
  for p in &result.pages[4..]{assert!(p.extraction.is_none()&&p.render_png.is_empty());assert_eq!((p.render_width,p.render_height),(0,0));}
  let json_byte_arrays:usize=result.pages.iter().map(|p|serde_json::to_vec(&p.render_png).unwrap().len()).sum();println!("ISOLATED_SCAN_WORKER peak_private_bytes={} output_bytes={} json_byte_arrays={}",outcome.peak_private_bytes,outcome.stdout.len(),json_byte_arrays);std::fs::write(std::env::var("NANFENG_SCAN_PDF_OUTPUT").unwrap(),&outcome.stdout).unwrap();
  let extra=std::fs::read(std::env::var("NANFENG_SCAN_EXTRA_FIXTURE").unwrap()).unwrap();
  let result=execute(exe.parent().unwrap(),&exe,&extra,"zh-Hans-CN",ImageProcessingOptions{rotation_quarters:0,scale_divisor:1}).unwrap();assert_eq!(result.pages.len(),4);
  let p=&result.pages[0];assert_eq!(p.plan.crop_box_millipoints,[10000,30000,235500,830500]);assert_eq!(p.plan.rotation_quarters,1);assert_eq!((p.render_width,p.render_height),(1601,451));assert_eq!(p.outcome,"ocr_text");
  let white=&result.pages[1];assert_eq!(white.plan.kind,"scan");assert_eq!(white.outcome,"ocr_complete_empty");assert!(white.extraction.is_none());assert!(!white.render_png.is_empty());assert_eq!(white.plan.number,2);
  assert_eq!(result.pages[2].outcome,"blank");assert_eq!(result.pages[2].plan.number,3);assert_eq!(result.pages[3].outcome,"text_layer");assert_eq!(result.pages[3].plan.text,"Text layer 7");assert_eq!(result.pages[3].plan.number,4);
  println!("ISOLATED_SCAN_EXTRA odd=1601x451 drawn_white=ocr_complete_empty true_blank_page=3 text_layer_page=4");
 }
 #[test]
 #[ignore="prepared parser and independent synthetic active/attachment/bomb samples"]
 fn actual_scan_plan_refuses_active_documents_attachments_and_expansion_bomb(){
  let repo=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap();let package=repo.join("target/pdf-parser-package");let library=package.join("library");let node=repo.join("target/identity-service-package/node.exe");let arg=library.to_str().unwrap().strip_prefix(r"\\?\").unwrap_or(library.to_str().unwrap()).to_string();
  let mut samples=vec![];
  for attachment in [false,true]{
   let extra=if attachment{"/Names << /EmbeddedFiles << /Names [(a) 5 0 R] >> >>"}else{"/OpenAction << /S /JavaScript /JS (synthetic) >>"};
   let mut objects=vec![format!("<< /Type /Catalog /Pages 2 0 R {extra} >>").into_bytes(),b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Resources << >> /Contents 4 0 R >>".to_vec(),b"<< /Length 0 >>\nstream\n\nendstream".to_vec()];
   if attachment{objects.extend([b"<< /Type /Filespec /F (a) /EF << /F 6 0 R >> >>".to_vec(),b"<< /Type /EmbeddedFile /Length 1 >>\nstream\nx\nendstream".to_vec()]);}
   let mut raw=b"%PDF-1.4\n".to_vec();let mut offsets=vec![0usize];for(i,obj)in objects.iter().enumerate(){offsets.push(raw.len());raw.extend(format!("{} 0 obj\n",i+1).as_bytes());raw.extend(obj);raw.extend(b"\nendobj\n")}
   let xref=raw.len();raw.extend(format!("xref\n0 {}\n0000000000 65535 f \n",offsets.len()).as_bytes());for n in &offsets[1..]{raw.extend(format!("{n:010} 00000 n \n").as_bytes())}raw.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",offsets.len()).as_bytes());
   let name=if attachment{"attachment"}else{"active"};std::fs::write(repo.join(format!(".runtime/g11-scan-{name}.pdf")),&raw).unwrap();samples.push((name,raw));
  }
  samples.push(("expansion_bomb",std::fs::read(repo.join(".runtime/pdf-general-fixtures/expansion-bomb.pdf")).unwrap()));
  for(name,raw)in samples {let outcome=crate::pdf_process::run(&node,&package.join("src/worker.mjs"),&library,&[arg.clone(),"--scan-plan-v1".into()],&raw).unwrap();assert_ne!(outcome.exit_code,0,"{name}");assert!(outcome.stdout.is_empty());assert!(outcome.peak_private_bytes<=crate::pdf_process::PRIVATE_BYTES);println!("SCAN_PLAN_REFUSED {name} peak_private_bytes={} timeout={}",outcome.peak_private_bytes,outcome.timed_out);}
 }
}
