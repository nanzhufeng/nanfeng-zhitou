//! Frozen scan archive validation never invokes a current renderer or OCR engine.
use super::*;
pub const PDF_SCAN_VERSION:&str="windows-pdf-scan-archive-v1";
pub const PDF_SCAN_AUTO_VERSION:&str="windows-pdf-scan-orientation-v2";
pub const PDF_SCAN_CROP_VERSION:&str="windows-pdf-scan-crop-v3";
pub const PDF_SCAN_RECTIFICATION_VERSION:&str="windows-pdf-scan-rectification-v4";
pub const PDF_SCAN_PREVIEW_VERSION:&str="windows-pdf-scan-preview-v1";
pub fn valid_pdf_scan(raw:&[u8],x:&ArchiveExtraction,require_review:bool)->bool {
 let Some(s)=&x.pdf_scan else{return false};
 let automatic=x.parser_version==PDF_SCAN_AUTO_VERSION;
 let cropped=x.parser_version==PDF_SCAN_CROP_VERSION;
 let rectified=x.parser_version==PDF_SCAN_RECTIFICATION_VERSION;
 let preview=x.parser_version==PDF_SCAN_PREVIEW_VERSION;
 if (preview&&(require_review||s.reviewed))||x.format!="pdf"||(!rectified&&!preview&&!automatic&&!cropped&&x.parser_version!=PDF_SCAN_VERSION)||x.image_ocr.is_some()||!x.paragraphs.is_empty()
  ||raw.is_empty()||raw.len()>1_048_576||!(raw.starts_with(b"%PDF-1.")||raw.starts_with(b"%PDF-2."))
  ||s.original_sha256!=bytes_hash(raw)||!crate::identity::valid_id(&s.candidate_id)
  ||s.plan_version!="pdfjs-6.3.289-scan-plan-v1"||s.worker_version!=if rectified{"windows-pdf-scan-rectification-worker-v4"}else if preview{"windows-pdf-scan-preview-worker-v1"}else if cropped{"windows-pdf-scan-crop-worker-v3"}else if automatic{"windows-pdf-scan-orientation-worker-v2"}else{"windows-pdf-scan-worker-v1"}
  ||!matches!(s.language.as_str(),"zh-Hans-CN"|"en-US")||(require_review&&!s.reviewed)
  ||s.processing.rotation_quarters>3||(automatic&&s.processing.rotation_quarters!=0)||!matches!(s.processing.scale_divisor,1|2)
  ||((rectified||cropped||preview)&&(s.processing.rotation_quarters!=0||s.processing.scale_divisor!=1))
  ||s.pages.is_empty()||s.pages.len()>64||x.pages.len()!=s.pages.len()||x.text.len()>200_000||x.text.contains('\0')
  ||x.text_sha256!=bytes_hash(x.text.as_bytes()){return false}
 let(mut end,mut png_bytes)=(0usize,0usize);
 for(i,(p,pos))in s.pages.iter().zip(&x.pages).enumerate(){
  let start=end+usize::from(i>0);let next=start+p.text.len();
  if p.number as usize!=i+1||pos.number!=p.number||pos.byte_start as usize!=start||pos.byte_end as usize!=next
   ||x.text.get(start..next)!=Some(p.text.as_str())||(i>0&&x.text.as_bytes().get(end)!=Some(&b'\n'))
   ||pdf_render_dimensions(p.crop_box_millipoints,p.rotation_quarters).is_none(){return false}
  end=next;
  if !cropped&&p.crop_processing.is_some(){return false}
  if !rectified&&p.rectification_processing.is_some(){return false}
  if preview&&p.kind=="scan_preview"{
   png_bytes+=p.render_png.len();if png_bytes>524288||png_dimensions(&p.render_png)!=Some((p.render_width,p.render_height))||pdf_render_dimensions(p.crop_box_millipoints,p.rotation_quarters)!=Some((p.render_width,p.render_height))||bytes_hash(&p.render_png)!=p.render_sha256||!p.text.is_empty()||p.processed_width!=0||p.processed_height!=0||p.extraction.is_some()||!p.pdf_bounds.is_empty(){return false}
  }else if preview&&matches!(p.kind.as_str(),"ocr_text"|"ocr_complete_empty"|"orientation_pending"){return false
  }else if automatic&&matches!(p.kind.as_str(),"ocr_text"|"ocr_complete_empty"|"orientation_pending"){
   png_bytes+=p.render_png.len();if png_bytes>524288||!valid_auto_page(s,p,require_review||s.reviewed){return false}
  }else if matches!(p.kind.as_str(),"ocr_text"|"ocr_complete_empty"){
   let options=if rectified{let Some(c)=&p.rectification_processing else{return false};if c.number!=p.number{return false}c.options()}else if cropped{let Some(c)=&p.crop_processing else{return false};if c.number!=p.number{return false}c.options()}else{s.processing.clone()};
   let crop=p.crop_processing.as_ref().map(|c|c.crop_bounds);
   let dimensions=if let Some(c)=&p.rectification_processing{c.dimensions(p.render_width,p.render_height)}else{processing_dimensions(p.render_width,p.render_height,&options,crop)};
   png_bytes+=p.render_png.len();
   if png_bytes>524288||png_dimensions(&p.render_png)!=Some((p.render_width,p.render_height))
    ||pdf_render_dimensions(p.crop_box_millipoints,p.rotation_quarters)!=Some((p.render_width,p.render_height))
    ||bytes_hash(&p.render_png)!=p.render_sha256||dimensions!=Some((p.processed_width,p.processed_height)){return false}
   if p.kind=="ocr_complete_empty" {
    if !p.text.is_empty()||p.extraction.is_some()||!p.pdf_bounds.is_empty(){return false}
   }else{
    let Some(e)=p.extraction.as_deref() else{return false};let Some(image)=&e.image_ocr else{return false};let Some(processing)=&image.processing else{return false};
    if e.pdf_scan.is_some()||image.orientation.is_some()||processing.rectification.as_ref()!=p.rectification_processing.as_ref().map(|c|&c.rectification)||(rectified&&e.parser_version!=PNG_RECTIFICATION_VERSION)||processing.crop_bounds!=crop||!valid_image_ocr(&p.render_png,e,false)||e.text!=p.text||image.reviewed
     ||image.candidate_id!=s.candidate_id||image.language!=s.language||processing.rotation_quarters!=options.rotation_quarters
     ||processing.scale_divisor!=options.scale_divisor||(processing.processed_width,processing.processed_height)!=(p.processed_width,p.processed_height)
     ||p.pdf_bounds.len()!=image.words.len(){return false}
    for ((word,processed),pdf) in image.words.iter().zip(&processing.processed_bounds).zip(&p.pdf_bounds){
     if inverse_image_bounds(p.render_width,p.render_height,processing,*processed)!=Some(word.bounds)
      ||inverse_pdf_bounds(p.crop_box_millipoints,p.rotation_quarters,(p.render_width,p.render_height),word.bounds)!=Some(*pdf){return false}
    }
   }
  }else if !matches!(p.kind.as_str(),"text_layer"|"blank")||(p.kind=="text_layer")==p.text.trim().is_empty()
   ||p.crop_processing.is_some()||p.rectification_processing.is_some()||!p.render_png.is_empty()||!p.render_sha256.is_empty()||p.render_width!=0||p.render_height!=0||p.processed_width!=0||p.processed_height!=0||p.extraction.is_some()||!p.pdf_bounds.is_empty(){return false}
 }
 end==x.text.len()&&(!cropped||s.pages.iter().any(|p|p.crop_processing.is_some()))&&(!rectified||s.pages.iter().any(|p|p.rectification_processing.is_some()))
}
fn valid_auto_page(s:&ArchivePdfScan,p:&ArchivePdfScanPage,require_review:bool)->bool{
 let Some(e)=p.extraction.as_deref()else{return false};let Some(i)=&e.image_ocr else{return false};let Some(o)=&i.orientation else{return false};
 if e.parser_version!=PNG_AUTO_VERSION||!valid_image_ocr(&p.render_png,e,false)||i.reviewed||i.candidate_id!=s.candidate_id||i.language!=s.language||o.scale_divisor!=s.processing.scale_divisor
  ||png_dimensions(&p.render_png)!=Some((p.render_width,p.render_height))||pdf_render_dimensions(p.crop_box_millipoints,p.rotation_quarters)!=Some((p.render_width,p.render_height))||bytes_hash(&p.render_png)!=p.render_sha256{return false}
 if o.selected_rotation.is_none(){
  let empty=o.trials.iter().all(|t|t.outcome=="empty");
  return p.kind==if empty{"ocr_complete_empty"}else{"orientation_pending"}&&(!require_review||empty)&&p.text.is_empty()&&p.pdf_bounds.is_empty()&&p.processed_width==0&&p.processed_height==0
 }
 let Some(processing)=&i.processing else{return false};
 if p.kind!="ocr_text"||!o.selection_confirmed||e.text!=p.text||p.processed_width!=processing.processed_width||p.processed_height!=processing.processed_height||p.pdf_bounds.len()!=i.words.len(){return false}
 i.words.iter().zip(&processing.processed_bounds).zip(&p.pdf_bounds).all(|((w,b),pdf)|inverse_image_bounds(p.render_width,p.render_height,processing,*b)==Some(w.bounds)&&inverse_pdf_bounds(p.crop_box_millipoints,p.rotation_quarters,(p.render_width,p.render_height),w.bounds)==Some(*pdf))
}
/// Person's choice reuses the complete frozen page; no decoder/OCR/network access.
pub fn select_pdf_orientation(x:&ArchiveExtraction,number:u32,q:u32)->Option<ArchiveExtraction>{
 if x.parser_version!=PDF_SCAN_AUTO_VERSION||number==0||q>3{return None}
 let mut chosen=x.clone();let s=chosen.pdf_scan.as_mut()?;let page=s.pages.get_mut((number-1) as usize)?;
 if page.number!=number{return None}
 let mut e=select_orientation(page.extraction.as_deref()?,q)?;let i=e.image_ocr.as_mut()?;i.candidate_id=s.candidate_id.clone();i.reviewed=false;
 let p=i.processing.as_ref()?;page.processed_width=p.processed_width;page.processed_height=p.processed_height;
 page.pdf_bounds=i.words.iter().map(|w|inverse_pdf_bounds(page.crop_box_millipoints,page.rotation_quarters,(page.render_width,page.render_height),w.bounds)).collect::<Option<Vec<_>>>()?;
 page.text=e.text.clone();page.kind="ocr_text".into();page.extraction=Some(Box::new(e));s.reviewed=false;
 chosen.text.clear();chosen.pages.clear();for(i,p)in s.pages.iter().enumerate(){if i>0{chosen.text.push('\n')}let start=chosen.text.len() as u32;chosen.text.push_str(&p.text);chosen.pages.push(ArchiveParagraph{number:p.number,byte_start:start,byte_end:chosen.text.len() as u32})}
 chosen.text_sha256=bytes_hash(chosen.text.as_bytes());Some(chosen)
}
