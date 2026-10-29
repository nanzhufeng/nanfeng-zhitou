use nanfeng_core::research::*;
fn archive()->(Vec<u8>,ArchiveExtraction){
 let raw=b"%PDF-1.7\nsynthetic frozen envelope, not renderer evidence".to_vec();
 let text="甲\n\n".to_string();
 let positions=vec![ArchiveParagraph{number:1,byte_start:0,byte_end:3},ArchiveParagraph{number:2,byte_start:4,byte_end:4},ArchiveParagraph{number:3,byte_start:5,byte_end:5}];
 let pages=(1..=3).map(|number|ArchivePdfScanPage{number,crop_box_millipoints:[10000,30000,810000,255000],rotation_quarters:0,kind:if number==1{"text_layer"}else{"blank"}.into(),text:if number==1{"甲"}else{""}.into(),render_png:vec![],render_sha256:String::new(),render_width:0,render_height:0,processed_width:0,processed_height:0,crop_processing:None,rectification_processing:None,extraction:None,pdf_bounds:vec![]}).collect();
 let x=ArchiveExtraction{format:"pdf".into(),parser_version:PDF_SCAN_VERSION.into(),text_sha256:bytes_hash(text.as_bytes()),text,paragraphs:vec![],pages:positions,image_ocr:None,pdf_scan:Some(ArchivePdfScan{candidate_id:"a".repeat(32),original_sha256:bytes_hash(&raw),plan_version:"pdfjs-6.3.289-scan-plan-v1".into(),worker_version:"windows-pdf-scan-worker-v1".into(),language:"zh-Hans-CN".into(),processing:ImageProcessingOptions{rotation_quarters:0,scale_divisor:1},reviewed:false,pages})};(raw,x)
}
#[test]
fn frozen_pdf_retains_true_empty_pages_and_rejects_unknown_or_tampered_metadata(){
 let(raw,mut x)=archive();assert!(valid_pdf_scan(&raw,&x,false));assert!(!valid_pdf_scan(&raw,&x,true));x.pdf_scan.as_mut().unwrap().reviewed=true;assert!(valid_pdf_scan(&raw,&x,true));
 let json=serde_json::to_vec(&x).unwrap();let reopened:ArchiveExtraction=serde_json::from_slice(&json).unwrap();assert_eq!(reopened,x);assert!(valid_pdf_scan(&raw,&reopened,true));
 for change in 0..9{let mut bad=x.clone();match change{0=>bad.parser_version="future".into(),1=>bad.pages[1].number=3,2=>bad.pages[2].byte_start=4,3=>bad.pdf_scan.as_mut().unwrap().pages[1].text="幻觉".into(),4=>bad.pdf_scan.as_mut().unwrap().original_sha256="f".repeat(64),5=>bad.pdf_scan.as_mut().unwrap().pages[0].rotation_quarters=4,6=>bad.pdf_scan.as_mut().unwrap().processing.scale_divisor=3,7=>bad.pdf_scan.as_mut().unwrap().pages[1].kind="ocr_complete_empty".into(),_=>bad.pdf_scan.as_mut().unwrap().pages[0].pdf_bounds.push([0,0,1,1])};assert!(!valid_pdf_scan(&raw,&bad,true),"branch {change}");}
}
#[test]
fn completely_empty_frozen_pdf_can_archive_without_inventing_evidence_text(){
 let(raw,mut x)=archive();x.pdf_scan.as_mut().unwrap().pages.remove(0);for(i,p)in x.pdf_scan.as_mut().unwrap().pages.iter_mut().enumerate(){p.number=i as u32+1}
 x.text="\n".into();x.text_sha256=bytes_hash(b"\n");x.pages=vec![ArchiveParagraph{number:1,byte_start:0,byte_end:0},ArchiveParagraph{number:2,byte_start:1,byte_end:1}];assert!(valid_pdf_scan(&raw,&x,false));
}
