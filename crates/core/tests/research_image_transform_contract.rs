use nanfeng_core::research::*;
#[test]
fn inverse_half_open_boxes_match_independent_goldens_in_all_directions_and_odd_sizes(){
    for(q,w,h,b,expected)in [
        (0,200,100,[10,5,30,15],[20,10,60,30]),
        (1,200,100,[10,20,30,40],[40,40,80,80]),
        (2,200,100,[10,5,30,15],[140,70,180,90]),
        (3,200,100,[10,20,30,40],[120,20,160,60]),
        (0,201,101,[10,5,30,15],[20,10,61,31]),
        (1,201,101,[10,20,30,40],[40,40,81,81]),
        (2,201,101,[10,5,30,15],[140,70,181,91]),
        (3,201,101,[10,20,30,40],[120,20,161,61]),
    ] {
        let(pw,ph)=processed_dimensions(w,h,q,2).unwrap();
        let p=ArchiveImageProcessing{rotation_quarters:q,scale_divisor:2,crop_bounds:None,rectification:None,processed_width:pw,processed_height:ph,processed_bounds:vec![]};
        assert_eq!(inverse_image_bounds(w,h,&p,b),Some(expected),"q={q}, original={w}x{h}");
        assert_eq!(inverse_image_bounds(w,h,&p,[0,0,pw,ph]),Some([0,0,w,h]));
    }
}
#[test]
fn transformed_ocr_preserves_original_coordinates_and_refuses_inconsistent_snapshot() {
    let mut raw=b"\x89PNG\r\n\x1a\n".to_vec();raw.extend(13u32.to_be_bytes());raw.extend(b"IHDR");raw.extend(800u32.to_be_bytes());raw.extend(400u32.to_be_bytes());raw.extend([8,2,0,0,0]);raw.extend([0;4]);raw.extend([0;4]);raw.extend(b"IEND");raw.extend([0;4]);
    let value=serde_json::json!({"format":"png","parser_version":"windows-media-ocr-png-transform-v2","text":"合成","text_sha256":bytes_hash("合成".as_bytes()),"paragraphs":[{"number":1,"byte_start":0,"byte_end":6}],"image_ocr":{"candidate_id":"a".repeat(32),"width":800,"height":400,"language":"zh-Hans-CN","reviewed":true,"words":[{"line":1,"text":"合成","bounds":[40,340,120,380]}],"processing":{"rotation_quarters":1,"scale_divisor":2,"processed_width":200,"processed_height":400,"processed_bounds":[[10,20,30,60]]}}});
    let x:ArchiveExtraction=serde_json::from_value(value.clone()).expect("v2 frozen transform accepted");
    assert!(valid_image_ocr(&raw,&x,true));
    for mutation in 0..7 {let mut v=value.clone();match mutation {
        0=>v["image_ocr"]["processing"]["rotation_quarters"]=4.into(),
        1=>v["image_ocr"]["processing"]["scale_divisor"]=3.into(),
        2=>v["image_ocr"]["processing"]["processed_width"]=201.into(),
        3=>v["image_ocr"]["words"][0]["bounds"][0]=41.into(),
        4=>v["parser_version"]=IMAGE_OCR_VERSION.into(),
        5=>v["image_ocr"]["processing"]["processed_bounds"]=serde_json::json!([]),
        _=>v["image_ocr"]["processing"]["processed_bounds"][0][2]=201.into()
    };let parsed=serde_json::from_value::<ArchiveExtraction>(v);assert!(parsed.is_err()||!valid_image_ocr(&raw,&parsed.unwrap(),true),"mutation {mutation}");}
}
