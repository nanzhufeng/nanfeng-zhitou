use nanfeng_core::research::*;
#[path="support/research_fixture.rs"] mod fixture;
fn frozen(q:u32)->(Vec<u8>,ArchiveExtraction){
 let raw=b"%PDF-1.7 synthetic frozen envelope; no rendering proof".to_vec();
 let render=[[15,21,38,66],[17,43,62,66],[89,19,112,64],[65,19,110,42]][q as usize];
 let pdf=[[17500,47500,29000,70000],[31500,38500,43000,61000],[54500,39500,66000,62000],[39500,75500,51000,98000]][q as usize];
 let cropbox=if q%2==0{[10000,30000,110500,80500]}else{[10000,30000,60500,130500]};
 let mut png=b"\x89PNG\r\n\x1a\n".to_vec();png.extend(13u32.to_be_bytes());png.extend(b"IHDR");png.extend(201u32.to_be_bytes());png.extend(101u32.to_be_bytes());png.extend([8,2,0,0,0]);png.extend([0;4]);png.extend([0;4]);png.extend(b"IEND");png.extend([0;4]);
 let(pw,ph)=if q%2==0{(50,25)}else{(25,50)};
 let e:ArchiveExtraction=serde_json::from_value(serde_json::json!({"format":"png","parser_version":PNG_CROP_VERSION,"text":"合成","text_sha256":bytes_hash("合成".as_bytes()),"paragraphs":[{"number":1,"byte_start":0,"byte_end":6}],"image_ocr":{"candidate_id":"a".repeat(32),"width":201,"height":101,"language":"zh-Hans-CN","reviewed":false,"words":[{"line":1,"text":"合成","bounds":render}],"processing":{"rotation_quarters":q,"scale_divisor":2,"crop_bounds":[13,17,114,68],"processed_width":pw,"processed_height":ph,"processed_bounds":[[1,2,12,24]]}}})).unwrap();
 let x:ArchiveExtraction=serde_json::from_value(serde_json::json!({"format":"pdf","parser_version":PDF_SCAN_CROP_VERSION,"text":"合成","text_sha256":bytes_hash("合成".as_bytes()),"paragraphs":[],"pages":[{"number":1,"byte_start":0,"byte_end":6}],"pdf_scan":{"candidate_id":"a".repeat(32),"original_sha256":bytes_hash(&raw),"plan_version":"pdfjs-6.3.289-scan-plan-v1","worker_version":"windows-pdf-scan-crop-worker-v3","language":"zh-Hans-CN","processing":{"rotation_quarters":0,"scale_divisor":1},"reviewed":true,"pages":[{"number":1,"crop_box_millipoints":cropbox,"rotation_quarters":q,"kind":"ocr_text","text":"合成","render_png":png,"render_sha256":bytes_hash(&png),"render_width":201,"render_height":101,"processed_width":pw,"processed_height":ph,"crop_processing":{"number":1,"crop_bounds":[13,17,114,68],"rotation_quarters":q,"scale_divisor":2},"extraction":e,"pdf_bounds":[pdf]}]}})).unwrap();(raw,x)
}
#[test]
fn public_append_checks_independent_odd_roi_four_rotations_and_nonzero_pdf_cropbox(){
 for q in 0..4{let(raw,x)=frozen(q);let mut original=fixture::original();original.document=raw.clone();original.document_sha256=bytes_hash(&raw);original.archive_extraction=Some(x.clone());assert!(validate_append(&[],&ResearchFact::Original(original.clone()),&fixture::book()).is_ok(),"q={q}");
  for m in 0..8{let mut bad=original.clone();let e=bad.archive_extraction.as_mut().unwrap();let s=e.pdf_scan.as_mut().unwrap();let p=&mut s.pages[0];match m{0=>p.crop_processing=None,1=>p.crop_processing.as_mut().unwrap().number=2,2=>p.crop_processing.as_mut().unwrap().crop_bounds=[13,17,202,68],3=>p.pdf_bounds[0][0]+=1,4=>p.processed_height-=1,5=>e.parser_version=PDF_SCAN_VERSION.into(),6=>p.extraction.as_mut().unwrap().parser_version=PNG_TRANSFORM_VERSION.into(),_=>s.processing.scale_divisor=2};assert!(validate_append(&[],&ResearchFact::Original(bad),&fixture::book()).is_err(),"q={q} mutation={m}");}
 }
}
#[test]
fn successful_empty_crop_freezes_history_and_preview_cannot_be_reviewed_or_saved(){
 let(raw,mut x)=frozen(1);x.text.clear();x.text_sha256=bytes_hash(b"");x.pages[0].byte_end=0;let p=&mut x.pdf_scan.as_mut().unwrap().pages[0];p.kind="ocr_complete_empty".into();p.text.clear();p.extraction=None;p.pdf_bounds.clear();assert!(valid_pdf_scan(&raw,&x,true));
 x.parser_version=PDF_SCAN_PREVIEW_VERSION.into();let s=x.pdf_scan.as_mut().unwrap();s.worker_version="windows-pdf-scan-preview-worker-v1".into();s.reviewed=false;let p=&mut s.pages[0];p.kind="scan_preview".into();p.crop_processing=None;p.processed_width=0;p.processed_height=0;assert!(valid_pdf_scan(&raw,&x,false));assert!(!valid_pdf_scan(&raw,&x,true));
 for reviewed in [false,true]{x.pdf_scan.as_mut().unwrap().reviewed=reviewed;let mut original=fixture::original();original.document=raw.clone();original.document_sha256=bytes_hash(&raw);original.archive_extraction=Some(x.clone());assert!(validate_append(&[],&ResearchFact::Original(original),&fixture::book()).is_err());}assert!(!valid_pdf_scan(&raw,&x,false));
}
