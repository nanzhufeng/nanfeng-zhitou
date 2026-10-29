use nanfeng_core::research::*;
#[path="support/research_fixture.rs"] mod fixture;
fn archive()->(Vec<u8>,ArchiveExtraction){
 let raw=b"%PDF-1.7 synthetic frozen orientation; not renderer evidence".to_vec();
 let mut png=b"\x89PNG\r\n\x1a\n".to_vec();png.extend(13u32.to_be_bytes());png.extend(b"IHDR");png.extend(800u32.to_be_bytes());png.extend(400u32.to_be_bytes());png.extend([8,2,0,0,0]);png.extend([0;4]);png.extend([0;4]);png.extend(b"IEND");png.extend([0;4]);
 let mut trials=vec![];
 for q in 0..4{
  let text=if q==0{"甲乙1234567890"}else if q==2{"次"}else{""};
  let e=if text.is_empty(){None}else{Some(Box::new(serde_json::from_value::<ArchiveExtraction>(serde_json::json!({"format":"png","parser_version":PNG_TRANSFORM_VERSION,"text":text,"text_sha256":bytes_hash(text.as_bytes()),"paragraphs":[{"number":1,"byte_start":0,"byte_end":text.len()}],"image_ocr":{"candidate_id":"0".repeat(32),"width":800,"height":400,"language":"zh-Hans-CN","reviewed":false,"words":[{"line":1,"text":text,"bounds":if q==0{[10,20,30,40]}else{[770,360,790,380]}}],"processing":{"rotation_quarters":q,"scale_divisor":1,"processed_width":800,"processed_height":400,"processed_bounds":[[10,20,30,40]]}}})).unwrap()))};
  trials.push(OrientationTrial{rotation_quarters:q,angle_millidegrees:None,outcome:if e.is_some(){"text"}else{"empty"}.into(),text:text.into(),text_sha256:bytes_hash(text.as_bytes()),readable_characters:readable_characters(text),extraction:e});
 }
 let image=ArchiveExtraction{format:"png".into(),parser_version:PNG_AUTO_VERSION.into(),text:String::new(),text_sha256:bytes_hash(b""),paragraphs:vec![],pages:vec![],pdf_scan:None,image_ocr:Some(ArchiveImageOcr{candidate_id:"a".repeat(32),width:800,height:400,language:"zh-Hans-CN".into(),reviewed:false,words:vec![],processing:None,orientation:Some(ArchiveOrientation{policy:ORIENTATION_POLICY.into(),original_sha256:bytes_hash(&png),scale_divisor:1,recommended_rotation:None,selected_rotation:None,selection_confirmed:false,trials})})};
 assert!(valid_image_ocr(&png,&image,false));
 let page=ArchivePdfScanPage{number:1,crop_box_millipoints:[10000,30000,410000,230000],rotation_quarters:0,kind:"orientation_pending".into(),text:String::new(),render_sha256:bytes_hash(&png),render_png:png,render_width:800,render_height:400,processed_width:0,processed_height:0,crop_processing:None,rectification_processing:None,extraction:Some(Box::new(image)),pdf_bounds:vec![]};
 let x=ArchiveExtraction{format:"pdf".into(),parser_version:"windows-pdf-scan-orientation-v2".into(),text:String::new(),text_sha256:bytes_hash(b""),paragraphs:vec![],pages:vec![ArchiveParagraph{number:1,byte_start:0,byte_end:0}],image_ocr:None,pdf_scan:Some(ArchivePdfScan{candidate_id:"a".repeat(32),original_sha256:bytes_hash(&raw),plan_version:"pdfjs-6.3.289-scan-plan-v1".into(),worker_version:"windows-pdf-scan-orientation-worker-v2".into(),language:"zh-Hans-CN".into(),processing:ImageProcessingOptions{rotation_quarters:0,scale_divisor:1},reviewed:false,pages:vec![page]})};(raw,x)
}
fn join_pages(x:&mut ArchiveExtraction){
 x.text.clear();x.pages.clear();for(i,p)in x.pdf_scan.as_ref().unwrap().pages.iter().enumerate(){if i>0{x.text.push('\n')}let start=x.text.len() as u32;x.text.push_str(&p.text);x.pages.push(ArchiveParagraph{number:p.number,byte_start:start,byte_end:x.text.len() as u32})}x.text_sha256=bytes_hash(x.text.as_bytes());
}
fn original(raw:&[u8],x:&ArchiveExtraction)->ResearchFact{
 let mut o=fixture::original();o.document=raw.to_vec();o.document_sha256=bytes_hash(raw);o.canonical_source=SourceReference::Archive("independent PDF direction contract".into());o.archive_extraction=Some(x.clone());ResearchFact::Original(o)
}
#[test]
fn mixed_pages_require_every_choice_keep_empty_pages_and_rebuild_utf8_for_explicit_save(){
 let(raw,mut x)=archive();let first=x.pdf_scan.as_ref().unwrap().pages[0].clone();let mut second=first.clone();second.number=3;second.rotation_quarters=1;second.crop_box_millipoints=[10000,30000,210000,430000];
 let mut text=first.clone();text.number=2;text.kind="text_layer".into();text.text="丙丁".into();text.render_png.clear();text.render_sha256.clear();text.render_width=0;text.render_height=0;text.extraction=None;
 let mut empty=first.clone();empty.number=4;empty.kind="ocr_complete_empty".into();let o=empty.extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().orientation.as_mut().unwrap();for t in &mut o.trials{t.outcome="empty".into();t.text.clear();t.text_sha256=bytes_hash(b"");t.readable_characters=0;t.extraction=None;}
 let mut blank=text.clone();blank.number=5;blank.kind="blank".into();blank.text.clear();x.pdf_scan.as_mut().unwrap().pages=vec![first,text,second,empty,blank];join_pages(&mut x);
 assert!(valid_pdf_scan(&raw,&x,false));assert!(validate_append(&[],&original(&raw,&x),&fixture::book()).is_err());
 let first=select_pdf_orientation(&x,1,0).unwrap();let mut pending=first.clone();pending.pdf_scan.as_mut().unwrap().reviewed=true;assert!(!valid_pdf_scan(&raw,&pending,false));assert!(validate_append(&[],&original(&raw,&pending),&fixture::book()).is_err());
 let mut chosen=select_pdf_orientation(&first,3,2).unwrap();assert_eq!(chosen.text,"甲乙1234567890\n丙丁\n次\n\n");assert_eq!(chosen.pages.iter().map(|p|(p.number,p.byte_start,p.byte_end)).collect::<Vec<_>>(),vec![(1,0,16),(2,17,23),(3,24,27),(4,28,28),(5,29,29)]);
 assert_eq!(chosen.pdf_scan.as_ref().unwrap().pages[2].pdf_bounds,vec![[190000,415000,200000,425000]]);assert_eq!(chosen.pdf_scan.as_ref().unwrap().pages[0],first.pdf_scan.as_ref().unwrap().pages[0]);assert!(validate_append(&[],&original(&raw,&chosen),&fixture::book()).is_err());
 chosen.pdf_scan.as_mut().unwrap().reviewed=true;assert!(validate_append(&[],&original(&raw,&chosen),&fixture::book()).is_ok());let changed=select_pdf_orientation(&chosen,1,2).unwrap();assert!(!changed.pdf_scan.as_ref().unwrap().reviewed);assert_eq!(changed.pdf_scan.as_ref().unwrap().pages[2..],chosen.pdf_scan.as_ref().unwrap().pages[2..]);assert!(validate_append(&[],&original(&raw,&changed),&fixture::book()).is_err());
 for c in 0..5{let mut bad=chosen.clone();let s=bad.pdf_scan.as_mut().unwrap();match c{0=>s.pages[2].extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().candidate_id="f".repeat(32),1=>s.pages[2].number=1,2=>s.pages[2].extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().language="en-US".into(),3=>s.pages[2].extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().orientation.as_mut().unwrap().scale_divisor=2,_=>s.pages[2].extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().orientation.as_mut().unwrap().trials[2].angle_millidegrees=Some(180000)};assert!(!valid_pdf_scan(&raw,&bad,true));}
 let empty=chosen.pdf_scan.as_ref().unwrap().pages[3].clone();x.pdf_scan.as_mut().unwrap().pages=vec![empty];x.pdf_scan.as_mut().unwrap().pages[0].number=1;join_pages(&mut x);assert!(valid_pdf_scan(&raw,&x,false));x.pdf_scan.as_mut().unwrap().reviewed=true;assert!(validate_append(&[],&original(&raw,&x),&fixture::book()).is_ok());assert!(x.text.is_empty()&&x.pdf_scan.as_ref().unwrap().pages[0].pdf_bounds.is_empty());
}
#[test]
fn frozen_pdf_person_selects_exact_page_before_review_and_inverse_pdf_bounds(){
 let(raw,x)=archive();assert!(valid_pdf_scan(&raw,&x,false));assert!(!valid_pdf_scan(&raw,&x,true));
 assert!(select_pdf_orientation(&x,0,0).is_none());assert!(select_pdf_orientation(&x,1,1).is_none());
 for(q,text,bounds)in [(0,"甲乙1234567890",[15000,210000,25000,220000]),(2,"次",[395000,40000,405000,50000])]{
  let mut chosen=select_pdf_orientation(&x,1,q).unwrap();let s=chosen.pdf_scan.as_ref().unwrap();assert!(!s.reviewed);assert_eq!(chosen.text,text);assert_eq!(chosen.pages[0].byte_end,text.len() as u32);assert_eq!(s.pages[0].pdf_bounds,vec![bounds]);assert!(!s.pages[0].extraction.as_ref().unwrap().image_ocr.as_ref().unwrap().reviewed);
  assert!(valid_pdf_scan(&raw,&chosen,false));assert!(!valid_pdf_scan(&raw,&chosen,true));chosen.pdf_scan.as_mut().unwrap().reviewed=true;assert!(valid_pdf_scan(&raw,&chosen,true));
  let reopened:ArchiveExtraction=serde_json::from_slice(&serde_json::to_vec(&chosen).unwrap()).unwrap();assert_eq!(reopened,chosen);
  for c in 0..5{let mut bad=chosen.clone();let p=&mut bad.pdf_scan.as_mut().unwrap().pages[0];match c{0=>p.pdf_bounds[0][0]+=1,1=>p.extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().orientation.as_mut().unwrap().trials[0].readable_characters+=1,2=>p.kind="orientation_pending".into(),3=>bad.pdf_scan.as_mut().unwrap().worker_version="windows-pdf-scan-worker-v1".into(),_=>bad.pdf_scan.as_mut().unwrap().processing.rotation_quarters=2};assert!(!valid_pdf_scan(&raw,&bad,true));}
 }
 let mut pending=x.clone();pending.pdf_scan.as_mut().unwrap().reviewed=true;assert!(!valid_pdf_scan(&raw,&pending,true));assert!(!valid_pdf_scan(&raw,&pending,false),"reviewed pending must also be rejected on history read");
 let mut old=x;old.parser_version=PDF_SCAN_VERSION.into();old.pdf_scan.as_mut().unwrap().worker_version="windows-pdf-scan-worker-v1".into();assert!(!valid_pdf_scan(&raw,&old,false));
}
