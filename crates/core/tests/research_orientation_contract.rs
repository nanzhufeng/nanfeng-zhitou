use nanfeng_core::research::*;
#[path="support/research_fixture.rs"] mod fixture;
fn fixture()->(Vec<u8>,ArchiveExtraction){
 // Synthetic integrity envelope; real decoder evidence belongs to Native tests.
 let mut raw=b"\x89PNG\r\n\x1a\n".to_vec();raw.extend(13u32.to_be_bytes());raw.extend(b"IHDR");raw.extend(800u32.to_be_bytes());raw.extend(400u32.to_be_bytes());raw.extend([8,2,0,0,0]);raw.extend([0;4]);raw.extend([0;4]);raw.extend(b"IEND");raw.extend([0;4]);
 let texts=["Independent Gold Text 1234567890","AB","C","D"];
 let bounds=[[10,20,30,40],[20,370,40,390],[770,360,790,380],[760,10,780,30]];
 let mut trials=vec![];
 for q in 0..4{
  let text=texts[q];let(pw,ph)=if q%2==0{(800,400)}else{(400,800)};
  let e:ArchiveExtraction=serde_json::from_value(serde_json::json!({"format":"png","parser_version":PNG_TRANSFORM_VERSION,"text":text,"text_sha256":bytes_hash(text.as_bytes()),"paragraphs":[{"number":1,"byte_start":0,"byte_end":text.len()}],"image_ocr":{"candidate_id":"0".repeat(32),"width":800,"height":400,"language":"en-US","reviewed":false,"words":[{"line":1,"text":text,"bounds":bounds[q]}],"processing":{"rotation_quarters":q,"scale_divisor":1,"processed_width":pw,"processed_height":ph,"processed_bounds":[[10,20,30,40]]}}})).unwrap();
  trials.push(OrientationTrial{rotation_quarters:q as u32,angle_millidegrees:None,outcome:"text".into(),text:text.into(),text_sha256:bytes_hash(text.as_bytes()),readable_characters:readable_characters(text),extraction:Some(Box::new(e))});
 }
 let x=ArchiveExtraction{format:"png".into(),parser_version:PNG_AUTO_VERSION.into(),text:String::new(),text_sha256:bytes_hash(b""),paragraphs:vec![],pages:vec![],pdf_scan:None,image_ocr:Some(ArchiveImageOcr{candidate_id:"a".repeat(32),width:800,height:400,language:"en-US".into(),reviewed:false,words:vec![],processing:None,orientation:Some(ArchiveOrientation{policy:ORIENTATION_POLICY.into(),original_sha256:bytes_hash(&raw),scale_divisor:1,recommended_rotation:Some(0),selected_rotation:None,selection_confirmed:false,trials})})};
 (raw,x)
}
#[test]
fn four_trials_are_frozen_selection_and_full_review_are_separate_and_tampering_is_rejected(){
 let(raw,x)=fixture();assert!(valid_image_ocr(&raw,&x,false));assert!(!valid_image_ocr(&raw,&x,true));
 for q in 0..4{
  let mut chosen=select_orientation(&x,q).unwrap();assert!(valid_image_ocr(&raw,&chosen,false));
  assert!(!valid_image_ocr(&raw,&chosen,true),"choice alone is not review");
  let mut original=fixture::original();original.document=raw.clone();original.document_sha256=bytes_hash(&raw);original.canonical_source=SourceReference::Archive("synthetic orientation".into());original.archive_extraction=Some(chosen.clone());
  assert!(validate_append(&[],&ResearchFact::Original(original.clone()),&fixture::book()).is_err());
  chosen.image_ocr.as_mut().unwrap().reviewed=true;assert!(valid_image_ocr(&raw,&chosen,true));
  original.archive_extraction=Some(chosen.clone());assert!(validate_append(&[],&ResearchFact::Original(original),&fixture::book()).is_ok());
  for c in 0..6{
   let mut bad=chosen.clone();let i=bad.image_ocr.as_mut().unwrap();let o=i.orientation.as_mut().unwrap();
   match c {0=>o.selection_confirmed=false,1=>o.trials[0].readable_characters+=1,2=>o.trials.swap(0,1),3=>o.recommended_rotation=Some(3),4=>o.trials[0].extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().reviewed=true,_=>i.words[0].bounds[0]+=1};
   assert!(!valid_image_ocr(&raw,&bad,true),"tampering {c}");
  }
 }
 assert!(select_orientation(&x,4).is_none());
}
#[test]
fn no_probability_is_inferred_from_null_angle_ties_or_short_text_and_unaligned_text_cannot_win(){
 let(_,x)=fixture();let mut trials=x.image_ocr.unwrap().orientation.unwrap().trials;
 assert_eq!(orientation_winner(&trials),Some(0));
 trials[1].text=trials[0].text.clone();trials[1].text_sha256=trials[0].text_sha256.clone();trials[1].readable_characters=trials[0].readable_characters;
 assert_eq!(orientation_winner(&trials),None);
 trials[1].outcome="unaligned".into();trials[1].angle_millidegrees=Some(90000);assert_eq!(orientation_winner(&trials),Some(0));
 for t in &mut trials{t.text="123".into();t.text_sha256=bytes_hash(b"123");t.readable_characters=3;t.outcome="text".into();t.angle_millidegrees=None}
 assert_eq!(orientation_winner(&trials),None);assert_eq!(orientation_winner(&trials[..3]),None);
 assert_eq!(readable_characters("A9中文 😀 é"),4);
}
