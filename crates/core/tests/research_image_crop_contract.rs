use nanfeng_core::research::*;
#[test]
fn cropped_odd_dimensions_all_four_inverse_envelopes_use_original_offsets(){
 for(q,b,expected)in [(0,[5,3,15,10],[23,23,44,38]),(1,[3,5,10,15],[23,47,44,62]),(2,[5,3,15,10],[83,47,104,62]),(3,[3,5,10,15],[83,23,104,38])]{
  let options=ImageProcessingOptions{rotation_quarters:q,scale_divisor:2};let crop=[13,17,114,68];
  let(pw,ph)=processing_dimensions(201,101,&options,Some(crop)).unwrap();assert_eq!((pw,ph),if q%2==0{(50,25)}else{(25,50)});
  let p=ArchiveImageProcessing{rotation_quarters:q,scale_divisor:2,crop_bounds:Some(crop),rectification:None,processed_width:pw,processed_height:ph,processed_bounds:vec![]};
  assert_eq!(inverse_image_bounds(201,101,&p,b),Some(expected));assert_eq!(inverse_image_bounds(201,101,&p,[0,0,pw,ph]),Some(crop));
  let mut bad=p.clone();bad.crop_bounds=Some([13,17,202,68]);assert_eq!(inverse_image_bounds(201,101,&bad,b),None);
 }
}
#[test]
fn new_crop_snapshot_refuses_legacy_version_or_partial_geometry_and_keeps_legacy_bytes(){
 let mut raw=b"\x89PNG\r\n\x1a\n".to_vec();raw.extend(13u32.to_be_bytes());raw.extend(b"IHDR");raw.extend(201u32.to_be_bytes());raw.extend(101u32.to_be_bytes());raw.extend([8,2,0,0,0]);raw.extend([0;4]);raw.extend([0;4]);raw.extend(b"IEND");raw.extend([0;4]);
 let value=serde_json::json!({"format":"png","parser_version":PNG_CROP_VERSION,"text":"合成","text_sha256":bytes_hash("合成".as_bytes()),"paragraphs":[{"number":1,"byte_start":0,"byte_end":6}],"image_ocr":{"candidate_id":"a".repeat(32),"width":201,"height":101,"language":"zh-Hans-CN","reviewed":true,"words":[{"line":1,"text":"合成","bounds":[23,47,44,62]}],"processing":{"rotation_quarters":1,"scale_divisor":2,"crop_bounds":[13,17,114,68],"processed_width":25,"processed_height":50,"processed_bounds":[[3,5,10,15]]}}});
 let x:ArchiveExtraction=serde_json::from_value(value.clone()).unwrap();assert!(valid_image_ocr(&raw,&x,true));
 for version in [IMAGE_OCR_VERSION,PNG_TRANSFORM_VERSION,PNG_AUTO_VERSION]{let mut v=x.clone();v.parser_version=version.into();assert!(!valid_image_ocr(&raw,&v,true));}
 for mutation in 0..6{let mut v=x.clone();let p=v.image_ocr.as_mut().unwrap().processing.as_mut().unwrap();match mutation{0=>p.crop_bounds=None,1=>p.crop_bounds=Some([13,17,202,68]),2=>p.crop_bounds=Some([13,17,13,68]),3=>p.processed_height=49,4=>p.processed_bounds[0][2]=26,_=>p.rotation_quarters=3};assert!(!valid_image_ocr(&raw,&v,true),"mutation {mutation}");}
 let legacy=serde_json::json!({"rotation_quarters":1,"scale_divisor":2,"processed_width":25,"processed_height":50,"processed_bounds":[[3,5,10,15]]});
 let p:ArchiveImageProcessing=serde_json::from_value(legacy.clone()).unwrap();assert!(p.crop_bounds.is_none());assert_eq!(serde_json::to_value(p).unwrap(),legacy);
}
