use nanfeng_core::research::*;
#[path = "support/research_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn reviewed_jpeg_freezes_original_pixel_coordinates_and_rejects_metadata_and_version_mismatch(){
    // Header/entropy integrity envelope, not a claim that this is decodable JPEG.
    let raw=vec![0xff,0xd8,0xff,0xc0,0,11,8,1,0x90,3,0x20,1,1,0x11,0,0xff,0xda,0,8,1,1,0,0,63,0,1,0xff,0,2,0xff,0xd9];
    let mut o=original();o.document=raw;o.document_sha256=bytes_hash(&o.document);o.canonical_source=SourceReference::Archive("synthetic JPEG envelope; native decoding separately verified".into());
    o.archive_extraction=Some(ArchiveExtraction{format:"jpeg".into(),parser_version:"windows-media-ocr-jpeg-v1".into(),text:"合成".into(),text_sha256:bytes_hash("合成".as_bytes()),paragraphs:vec![ArchiveParagraph{number:1,byte_start:0,byte_end:6}],pages:vec![],pdf_scan:None,image_ocr:Some(ArchiveImageOcr{candidate_id:"a".repeat(32),width:800,height:400,language:"zh-Hans-CN".into(),reviewed:true,words:vec![ArchiveOcrWord{line:1,text:"合成".into(),bounds:[10,10,100,80]}],processing:None,orientation:None})});
    let valid=|v:&OriginalReport|validate_append(&[],&ResearchFact::Original(v.clone()),&book());assert!(valid(&o).is_ok());
    for change in 0..8 {
        let mut bad=o.clone();match change {
            0=>bad.archive_extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().reviewed=false,
            1=>bad.archive_extraction.as_mut().unwrap().parser_version=IMAGE_OCR_VERSION.into(),
            2=>bad.archive_extraction.as_mut().unwrap().image_ocr.as_mut().unwrap().words[0].bounds[2]=801,
            3=>bad.document.push(0),4=>{bad.document.pop();},
            5=>{bad.document.splice(2..2,[0xff,0xe1,0,4,0,0]);},
            6=>bad.document[7]=9,
            _=>{bad.document.splice(2..2,[0xff,0xe2,0,6,b'M',b'P',b'F',0]);},
        };bad.document_sha256=bytes_hash(&bad.document);assert!(valid(&bad).is_err(),"mutation {change}");
    }
}
#[test]
fn reviewed_png_uses_frozen_ocr_line_and_pixel_integrity_without_claiming_image_decode(){
    let mut raw=b"\x89PNG\r\n\x1a\n".to_vec();raw.extend(13u32.to_be_bytes());raw.extend(b"IHDR");raw.extend(800u32.to_be_bytes());raw.extend(400u32.to_be_bytes());raw.extend([8,2,0,0,0]);raw.extend([0;4]);raw.extend([0;4]);raw.extend(b"IEND");raw.extend([0;4]);
    let mut o=original();o.document=raw;o.document_sha256=bytes_hash(&o.document);o.canonical_source=SourceReference::Archive("synthetic PNG integrity envelope, native decoder separately tested".into());
    o.archive_extraction=Some(ArchiveExtraction{format:"png".into(),parser_version:IMAGE_OCR_VERSION.into(),text:"合成".into(),text_sha256:bytes_hash("合成".as_bytes()),paragraphs:vec![ArchiveParagraph{number:1,byte_start:0,byte_end:6}],pages:vec![],pdf_scan:None,image_ocr:Some(ArchiveImageOcr{candidate_id:"a".repeat(32),width:800,height:400,language:"zh-Hans-CN".into(),reviewed:true,words:vec![ArchiveOcrWord{line:1,text:"合成".into(),bounds:[10,10,100,80]}],processing:None,orientation:None})});
    let valid=|v:&OriginalReport|validate_append(&[],&ResearchFact::Original(v.clone()),&book());assert!(valid(&o).is_ok());
    for change in 0..8 {let mut bad=o.clone();let x=bad.archive_extraction.as_mut().unwrap();match change{0=>x.image_ocr.as_mut().unwrap().reviewed=false,1=>x.image_ocr.as_mut().unwrap().words[0].bounds[2]=801,2=>x.paragraphs[0].byte_end=1,3=>x.parser_version="unknown".into(),4=>x.image_ocr.as_mut().unwrap().language="unknown".into(),5=>x.image_ocr.as_mut().unwrap().words[0].text="changed".into(),6=>x.image_ocr.as_mut().unwrap().width=801,_=>x.image_ocr.as_mut().unwrap().candidate_id="invalid".into()};assert!(valid(&bad).is_err(),"mutation {change}");}
}
#[test]
fn derived_evidence_binds_original_version_exact_text_and_intersecting_nonempty_pages(){
    let mut o=original();o.document=b"%PDF-1.4\nsynthetic core envelope, not PDF parser evidence".to_vec();o.document_sha256=bytes_hash(&o.document);
    let positions=vec![ArchiveParagraph{number:1,byte_start:0,byte_end:6},ArchiveParagraph{number:2,byte_start:7,byte_end:10},ArchiveParagraph{number:3,byte_start:11,byte_end:11}];
    o.archive_extraction=Some(ArchiveExtraction{format:"pdf".into(),parser_version:"pdfjs-6.3.289-text-layer-v1".into(),text:"甲乙\n丙\n".into(),text_sha256:bytes_hash("甲乙\n丙\n".as_bytes()),paragraphs:vec![],pages:positions.clone(),image_ocr:None,pdf_scan:None});
    let original=ResearchFact::Original(o.clone());assert!(validate_append(&[],&original,&book()).is_ok());
    let mut e=evidence(11);e.source=o.canonical_source.clone();e.published_ms=o.published_ms;e.document="甲乙\n丙\n".as_bytes().to_vec();e.document_sha256=bytes_hash(&e.document);e.locator.byte_start=3;e.locator.byte_end=10;
    e.archive_text_reference=Some(ArchiveTextReference{original_sha256:o.document_sha256.clone(),parser_version:o.archive_extraction.as_ref().unwrap().parser_version.clone(),format:"pdf".into(),positions:positions[..2].to_vec()});
    let valid=|e:&ResearchEvidence|validate_append(std::slice::from_ref(&original),&ResearchFact::Evidence(e.clone()),&book());assert!(valid(&e).is_ok());
    let mut docx=o.clone();docx.document=b"PK\x03\x04synthetic DOCX envelope".to_vec();docx.document_sha256=bytes_hash(&docx.document);
    let x=docx.archive_extraction.as_mut().unwrap();x.format="docx".into();x.parser_version="docx-main-paragraphs-v1".into();x.paragraphs=std::mem::take(&mut x.pages);
    let mut docx_e=e.clone();let reference=docx_e.archive_text_reference.as_mut().unwrap();reference.original_sha256=docx.document_sha256.clone();reference.format="docx".into();reference.parser_version="docx-main-paragraphs-v1".into();
    let docx_fact=ResearchFact::Original(docx);assert!(validate_append(&[],&docx_fact,&book()).is_ok());assert!(validate_append(&[docx_fact],&ResearchFact::Evidence(docx_e),&book()).is_ok());
    for change in 0..9{let mut bad=e.clone();match change{0=>bad.archive_text_reference.as_mut().unwrap().original_sha256="0".repeat(64),1=>bad.archive_text_reference.as_mut().unwrap().parser_version="pdf-basic-pages-v1".into(),2=>bad.document.push(b'!'),3=>bad.locator.byte_start=1,4=>{bad.locator.byte_start=10;bad.locator.byte_end=11;},5=>bad.archive_text_reference.as_mut().unwrap().positions.push(positions[2].clone()),6=>bad.archive_text_reference.as_mut().unwrap().format="docx".into(),7=>bad.source=SourceReference::Archive("forged source".into()),_=>{bad.document=o.document.clone();bad.document_sha256=o.document_sha256.clone();}};assert!(valid(&bad).is_err(),"mutation {change}");}
}
#[test]
fn legacy_evidence_fingerprint_is_the_independently_encoded_pre_reference_json(){
    let e=evidence(11);assert_eq!(fingerprint(&e),"cd7301a8a992e09b8ab8b3a35cd85a614ead900418f951a8c98fbee5191a60ed");
    let value=serde_json::to_value(&e).unwrap();assert!(value.get("archive_text_reference").is_none());assert_eq!(serde_json::from_value::<ResearchEvidence>(value).unwrap(),e);
}
#[test]
fn pdfjs_version_retains_cjk_byte_positions_and_empty_page_without_upgrading_legacy_facts(){
    let mut o=original();o.document=b"%PDF-2.0\nsynthetic envelope, parser separately tested".to_vec();o.document_sha256=bytes_hash(&o.document);
    o.archive_extraction=Some(ArchiveExtraction{format:"pdf".into(),parser_version:"pdfjs-6.3.289-text-layer-v1".into(),text:"甲\n".into(),text_sha256:bytes_hash("甲\n".as_bytes()),paragraphs:vec![],pages:vec![ArchiveParagraph{number:1,byte_start:0,byte_end:3},ArchiveParagraph{number:2,byte_start:4,byte_end:4}],image_ocr:None,pdf_scan:None});
    let valid=|o:&OriginalReport|validate_append(&[],&ResearchFact::Original(o.clone()),&book());assert!(valid(&o).is_ok());
    for change in 0..4{let mut bad=o.clone();let x=bad.archive_extraction.as_mut().unwrap();match change{0=>x.pages[0].byte_end=1,1=>x.pages[1].byte_start=3,2=>x.parser_version="pdfjs-unknown".into(),_=>x.parser_version="pdf-basic-pages-v1".into()};assert!(valid(&bad).is_err());}
}
#[test]
fn legacy_original_fingerprint_and_json_remain_unchanged() {
    let original = original();
    let json = serde_json::to_value(&original).unwrap();
    assert!(json.get("archive_extraction").is_none());
    // Independently encoded pre-archive JSON, with fixed historical field ordering.
    assert_eq!(fingerprint(&original), "632764855b2dd57a7849ad209bf175c6d0e3c546196a57bf584c94468bd41248");
    assert_eq!(serde_json::from_value::<OriginalReport>(json).unwrap(), original);
}
#[test]
fn owner_scope_raw_and_derived_integrity_and_paragraph_boundaries_are_enforced() {
    let mut original = original();
    original.document = b"PK\x03\x04synthetic raw container".to_vec();
    original.document_sha256 = bytes_hash(&original.document);
    original.archive_extraction = Some(ArchiveExtraction {
        format: "docx".into(), parser_version: "docx-main-paragraphs-v1".into(),
        text: "甲\n乙".into(), text_sha256: bytes_hash("甲\n乙".as_bytes()),
        paragraphs: vec![ArchiveParagraph { number: 1, byte_start: 0, byte_end: 3 }, ArchiveParagraph { number: 2, byte_start: 4, byte_end: 7 }],
        pages: vec![], image_ocr:None, pdf_scan:None,
    });
    let valid = |o: &OriginalReport| validate_append(&[], &ResearchFact::Original(o.clone()), &book());
    assert!(valid(&original).is_ok());
    // Independently encoded DOCX JSON before pages existed; empty pages must disappear.
    assert_eq!(fingerprint(&original), "612b11cee6b8ddbc8cfc039d617502567976b65310eabbed956e93a601a287ad");
    assert!(serde_json::to_value(&original).unwrap()["archive_extraction"].get("pages").is_none());
    for change in 0..5 {
        let mut bad = original.clone();
        match change {
            0 => bad.document[0] ^= 1,
            1 => bad.archive_extraction.as_mut().unwrap().text.push('丙'),
            2 => bad.archive_extraction.as_mut().unwrap().paragraphs[0].byte_end = 1,
            3 => bad.archive_extraction.as_mut().unwrap().paragraphs[1].number = 8,
            _ => bad.scope.catalog = id(9999),
        }
        assert!(valid(&bad).is_err());
    }
}
#[test]
fn pdf_pages_raw_hash_derived_hash_scope_and_format_are_checked_without_claiming_pdf_reparse() {
    let mut original = original();
    original.document = b"%PDF-1.4\nsynthetic core integrity envelope, not a parsed PDF".to_vec();
    original.document_sha256 = bytes_hash(&original.document);
    original.archive_extraction = Some(ArchiveExtraction {
        format: "pdf".into(), parser_version: "pdf-basic-pages-v1".into(),
        text: "Alpha\nBeta".into(), text_sha256: bytes_hash(b"Alpha\nBeta"), paragraphs: vec![],
        pages: vec![ArchiveParagraph { number: 1, byte_start: 0, byte_end: 5 }, ArchiveParagraph { number: 2, byte_start: 6, byte_end: 10 }], image_ocr:None, pdf_scan:None,
    });
    let valid = |o: &OriginalReport| validate_append(&[], &ResearchFact::Original(o.clone()), &book());
    assert!(valid(&original).is_ok());
    for change in 0..11 {
        let mut bad = original.clone();
        match change {
            0 => bad.document[0] ^= 1,
            1 => bad.archive_extraction.as_mut().unwrap().text.push('!'),
            2 => bad.archive_extraction.as_mut().unwrap().pages[1].byte_start = 5,
            3 => bad.archive_extraction.as_mut().unwrap().pages[1].number = 1,
            4 => bad.archive_extraction.as_mut().unwrap().paragraphs.push(ArchiveParagraph { number: 1, byte_start: 0, byte_end: 5 }),
            5 => bad.archive_extraction.as_mut().unwrap().parser_version = "docx-main-paragraphs-v1".into(),
            6 => bad.archive_extraction.as_mut().unwrap().pages[1].byte_end = u32::MAX,
            7 => bad.archive_extraction.as_mut().unwrap().pages.clear(),
            8 => bad.canonical_source = SourceReference::Url("https://example.invalid/".into()),
            9 => bad.scope.owner = "invalid-owner-id".into(), // Actor ownership belongs to the authenticated application boundary.
            _ => bad.scope.entity = id(9999),
        }
        if change == 0 { bad.document_sha256 = bytes_hash(&bad.document); }
        assert!(valid(&bad).is_err(), "mutation {change}");
    }
    let mut docx = original.clone();
    let x = docx.archive_extraction.as_mut().unwrap();x.format = "docx".into();x.parser_version = "docx-main-paragraphs-v1".into();
    docx.document = b"PK\x03\x04synthetic".to_vec();docx.document_sha256 = bytes_hash(&docx.document);
    assert!(valid(&docx).is_err(), "DOCX must not carry PDF pages");
}
