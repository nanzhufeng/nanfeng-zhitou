use nanfeng_core::{archive_trade_table::{derive, Template},research::*};
fn original(text: &str) -> OriginalReport {
    OriginalReport {id:"a".repeat(32),scope:ResearchScope{owner:"owner".into(),catalog:"catalog".into(),entity:"entity".into()},canonical_source:SourceReference::Archive("本人提供".into()),published_ms:1,collected_ms:2,document:text.as_bytes().to_vec(),document_sha256:bytes_hash(text.as_bytes()),archive_extraction:None}
}
fn template() -> Template {
    Template{source_id:"本人来源-账户A".into(),institution:"本人命名模板，非官方适配".into(),version:"v1".into(),columns:["reference","symbol","venue","currency","side","quantity","price","fee","tax","trade_utc","settlement_utc","description","gross"].map(str::to_owned).to_vec(),lines:vec![2],spans:vec![],row_ranges:vec![],missing_fields:vec![],manual_evidence:vec![],omitted_text:vec![]}
}
#[test]
fn missing_ocr_field_is_explicit_without_fabricated_text_or_utf8_anchor() {
    use nanfeng_core::archive_trade_table::*;
    let chunks=["R1","AAPL","XNAS","USD","buy","2","12.5","0.1","0","2026-10-01T00:00:00Z","2026-10-02T00:00:00Z","sample"];
    let o=original(&format!("heading\n{}",chunks.join(" ")));
    let mut value=serde_json::to_value(template()).unwrap();let mut at=8;let mut spans=vec![];
    for (field,raw) in FIELDS[..12].iter().zip(chunks){spans.push(serde_json::json!({"line":2,"field":field,"byte_start":at,"byte_end":at+raw.len()}));at+=raw.len()+1;}
    value["spans"]=serde_json::json!(spans);value["missing_fields"]=serde_json::json!([{"line":2,"field":"gross"}]);
    let t:Template=serde_json::from_value(value).expect("missing OCR must be representable separately from real spans");
    let p=preview(&o,&t,&[]).unwrap();let cell=serde_json::to_value(&p.rows[0].cells[12]).unwrap();
    assert_eq!(p.rows[0].cells.len(),13);assert_eq!(cell["raw"],"");assert!(cell["byte_start"].is_null());assert!(cell["byte_end"].is_null());assert_eq!(cell["regions"],serde_json::json!([]));assert!(p.rows[0].issues.iter().any(|i|i.contains("缺失")));assert!(csv(&p).is_err());
    assert!(preview(&o,&t,&[Correction{line:2,field:"gross".into(),value:"25".into(),reason:"不能用文字修正伪装原件区域证据".into()}]).is_err());
    let mut all=serde_json::to_value(t).unwrap();all["spans"]=serde_json::json!([]);all["missing_fields"]=serde_json::json!(FIELDS.map(|f|serde_json::json!({"line":2,"field":f})));
    let all:Template=serde_json::from_value(all).unwrap();assert!(preview(&o,&all,&[]).is_err(),"explicit all-missing must not fall back to OCR tokenization or swallow text");
    let blank=preview(&original("heading\n\n"),&all,&[]).unwrap();assert_eq!(blank.rows[0].cells.len(),13);assert!(blank.rows[0].cells.iter().all(|c|c.raw.is_empty()&&c.byte_start.is_none()));assert!(csv(&blank).is_err());
}
#[test]
fn explicit_multiline_row_retains_raw_boundaries_requires_correction_and_revokes_old_authority() {
    use nanfeng_core::archive_trade_table::*;
    for eol in ["\n", "\r\n"] {
        let chunks=["R1","TEST","XNAS","USD","buy","2","12.5","0.1","0","2026-10-01T00:00:00Z","2026-10-02T00:00:00Z"];
        let prefix=format!("头😀{eol}");
        let head=chunks.join(" ");
        let description=format!("中文{eol}😀交易");
        let o=original(&format!("{prefix}{head}{eol}{description} 25{eol}尾注"));
        let mut t=serde_json::to_value(template()).unwrap();
        t["row_ranges"]=serde_json::json!([{"line":2,"end_line":4}]);
        let mut at=prefix.len(); let mut spans=vec![];
        for (field,raw) in FIELDS[..11].iter().zip(chunks) {spans.push(serde_json::json!({"line":2,"field":field,"byte_start":at,"byte_end":at+raw.len()}));at+=raw.len()+1;}
        at=prefix.len()+head.len()+eol.len();
        spans.push(serde_json::json!({"line":2,"field":"description","byte_start":at,"byte_end":at+description.len()}));
        at+=description.len()+1;
        spans.push(serde_json::json!({"line":2,"field":"gross","byte_start":at,"byte_end":at+2}));
        t["spans"]=serde_json::json!(spans);
        let mapped:Template=serde_json::from_value(t.clone()).expect("explicit logical row must be representable");
        let raw=preview(&o,&mapped,&[]).unwrap();assert_eq!(raw.rows.len(),1);
        assert_eq!(raw.rows[0].cells[11].raw,description);assert_eq!(raw.rows[0].cells[11].byte_start.unwrap() as usize,prefix.len()+head.len()+eol.len());
        assert!(csv(&raw).is_err(),"multiline value needs independent explicit correction");
        let corrections=vec![Correction{line:2,field:"description".into(),value:"中文😀交易".into(),reason:"对照原件确认同一成交描述换行".into()}];
        let p=preview(&o,&mapped,&corrections).unwrap();assert!(p.rows[0].issues.is_empty());
        let mut c=Confirmation{original_id:o.id.clone(),original_sha256:o.document_sha256.clone(),scope:o.scope.clone(),template:mapped,corrections,expected_preview:raw.fingerprint,checked:FIELDS.map(|f|format!("2:{f}")).to_vec()};
        assert!(confirmed(&o,&c).is_err());c.expected_preview=p.fingerprint;assert!(confirmed(&o,&c).is_ok());
        for mutation in 0..6 {let mut bad=t.clone();match mutation {
            0=>bad["row_ranges"][0]["end_line"]=serde_json::json!(3),
            1=>bad["row_ranges"][0]["end_line"]=serde_json::json!(5),
            2=>bad["row_ranges"][0]["line"]=serde_json::json!(3),
            3=>bad["spans"]=serde_json::json!([]),
            4=>bad["row_ranges"][0]["end_line"]=serde_json::json!(66),
            _=>{bad["lines"]=serde_json::json!([2,4]);bad["row_ranges"]=serde_json::json!([{"line":2,"end_line":4},{"line":4,"end_line":4}]);},
        };let bad:Template=serde_json::from_value(bad).unwrap();assert!(preview(&o,&bad,&[]).is_err(),"unsafe range mutation {mutation}");}
        assert_eq!(o.document_sha256,bytes_hash(&o.document));
    }
    let legacy=serde_json::to_value(template()).unwrap();assert!(legacy.get("spans").is_none());assert!(legacy.get("row_ranges").is_none());
}
#[test]
fn explicitly_marked_ocr_spans_preserve_internal_spaces_utf8_and_reject_overlap() {
    use nanfeng_core::archive_trade_table::*;
    let row="r1 TEST XNAS USD b uy 2 12 . 5 0 . 1 0 2026 - 10 - 01T00:00:00Z 2026 - 10 - 02T00:00:00Z 中文 25";
    let chunks=["r1","TEST","XNAS","USD","b uy","2","12 . 5","0 . 1","0","2026 - 10 - 01T00:00:00Z","2026 - 10 - 02T00:00:00Z","中文","25"];
    let o=original(&format!("原件\n{row}"));
    let mut at="原件\n".len(); let mut spans=vec![];
    for (field,raw) in FIELDS.iter().zip(chunks) {spans.push(serde_json::json!({"line":2,"field":field,"byte_start":at,"byte_end":at+raw.len()}));at+=raw.len()+1;}
    let mut value=serde_json::to_value(template()).unwrap(); value["spans"]=serde_json::json!(spans);
    let t:Template=serde_json::from_value(value.clone()).unwrap();
    let p=preview(&o,&t,&[]).unwrap(); assert_eq!(p.rows[0].cells.len(),13);
    assert_eq!(p.rows[0].cells[4].raw,"b uy");assert_eq!(p.rows[0].cells[9].raw,chunks[9]);
    let corrections=vec![("side","buy"),("price","12.5"),("fee","0.1"),("trade_utc","2026-10-01T00:00:00Z"),("settlement_utc","2026-10-02T00:00:00Z")].into_iter().map(|(field,value)|Correction{line:2,field:field.into(),value:value.into(),reason:"对照完整原件逐字核对".into()}).collect::<Vec<_>>();
    let corrected=preview(&o,&t,&corrections).unwrap();assert!(corrected.rows[0].issues.is_empty());
    let c=Confirmation{original_id:o.id.clone(),original_sha256:o.document_sha256.clone(),scope:o.scope.clone(),template:t.clone(),corrections,expected_preview:corrected.fingerprint,checked:FIELDS.iter().map(|f|format!("2:{f}")).collect()};assert!(confirmed(&o,&c).is_ok());
    for mutation in 0..5 {let mut bad=value.clone();match mutation{0=>bad["spans"][1]["byte_start"]=bad["spans"][0]["byte_start"].clone(),1=>{bad["spans"].as_array_mut().unwrap().pop();},2=>bad["spans"][11]["byte_start"]=serde_json::json!(bad["spans"][11]["byte_start"].as_u64().unwrap()+1),3=>bad["spans"][0]["byte_start"]=serde_json::json!(0),_=>bad["spans"][4]["byte_end"]=serde_json::json!(bad["spans"][4]["byte_end"].as_u64().unwrap()-1)};let bad:Template=serde_json::from_value(bad).unwrap();assert!(preview(&o,&bad,&[]).is_err());}
}
#[test]
fn explicit_column_map_preserves_original_and_checks_amount() {
    let o=original("原件表头\nr1 TEST XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 本人交易 25\n");
    let csv=derive(&o,&template()).unwrap();
    let parsed=nanfeng_core::broker_csv::parse(csv.as_bytes()).unwrap();
    assert_eq!(parsed.rows[0].reference,"r1");
    assert_eq!(parsed.rows[0].quantity,"2");
    assert_eq!(parsed.rows[0].description,"本人交易");
    assert!(derive(&original("表头\nr1 TEST XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 本人交易 26"),&template()).is_err());
    assert_eq!(o.document_sha256,bytes_hash(&o.document));
}
#[test]
fn every_cell_confirmation_binds_source_template_and_corrections(){
    use nanfeng_core::archive_trade_table::*;
    let o=original("头\nr1 TEST XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 中文 25");
    let p=preview(&o,&template(),&[]).unwrap();
    let description=p.rows[0].cells.iter().find(|c|c.field=="description").unwrap();
    assert_eq!(&o.document[description.byte_start.unwrap() as usize..description.byte_end.unwrap() as usize],"中文".as_bytes());
    let mut c=Confirmation{original_id:o.id.clone(),original_sha256:o.document_sha256.clone(),scope:o.scope.clone(),template:template(),corrections:vec![],expected_preview:p.fingerprint.clone(),checked:p.rows[0].cells.iter().map(|v|format!("2:{}",v.field)).collect()};
    assert!(confirmed(&o,&c).is_ok());
    let saved=c.clone();c.checked.pop();assert!(confirmed(&o,&c).is_err());
    c=saved.clone();c.checked[1]=c.checked[0].clone();assert!(confirmed(&o,&c).is_err());
    c=saved.clone();c.template.version="v2".into();assert!(confirmed(&o,&c).is_err());
    c=saved.clone();c.scope.owner="other".into();assert!(confirmed(&o,&c).is_err());
    c=saved.clone();c.corrections.push(Correction{line:2,field:"gross".into(),value:"25.00".into(),reason:"对照原件".into()});assert!(confirmed(&o,&c).is_err());
    c.expected_preview=preview(&o,&c.template,&c.corrections).unwrap().fingerprint;
    assert!(confirmed(&o,&c).is_ok());
    let mut changed=o.clone();changed.document.push(b' ');assert!(confirmed(&changed,&c).is_err());
}
#[test]
fn invalid_dates_ocr_numbers_overflow_and_columns_stay_blocked(){
    use nanfeng_core::archive_trade_table::*;
    for row in [
        "r1 TEST XNAS USD buy 2 12.5 0 0 invalid 2026-10-02T00:00:00Z 中文 25",
        "r1 TEST XNAS USD buy 2 12.5 0 0 2026-10-02T00:00:00Z 2026-10-01T00:00:00Z 中文 25",
        "r1 TEST XNAS USD buy O 12.5 0 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 中文 25",
        "r1 TEST XNAS USD buy 79228162514264337593543950335 2 0 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 中文 1",
        "r1 TEST XNAS USD buy 2 12.5 0 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 中文",
    ]{let p=preview(&original(&format!("头\n{row}")),&template(),&[]).unwrap();assert!(!p.rows[0].issues.is_empty());assert!(csv(&p).is_err())}
    let mut t=template();t.columns[1]=t.columns[0].clone();assert!(preview(&original("头\n行"),&t,&[]).is_err());
}
#[test]
fn declared_source_is_stable_across_template_versions_but_distinct_between_sources(){
    use nanfeng_core::archive_trade_table::*;
    let a=template();let mut b=a.clone();b.version="v2".into();b.institution="新版列标签".into();
    assert_eq!(declared_source(&a),declared_source(&b));b.source_id="本人另一来源".into();assert_ne!(declared_source(&a),declared_source(&b));
}
#[test]
fn noncontiguous_fields_require_exact_omitted_text_reason_and_fresh_review() {
    use nanfeng_core::archive_trade_table::*;
    for eol in ["\n","\r\n"] {
        let first="r1 TEST XNAS USD buy 2";
        let header="页头😀：本页非成交标题";
        let last="12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z 中文 25";
        let o=original(&format!("外部表头{eol}{first}{eol}{header}{eol}{last}{eol}外部尾注"));
        let mut t=template();t.row_ranges=vec![RowRange{line:2,end_line:4}];
        let chunks=["r1","TEST","XNAS","USD","buy","2","12.5","0.1","0","2026-10-01T00:00:00Z","2026-10-02T00:00:00Z","中文","25"];
        let mut at=format!("外部表头{eol}").len();
        for (i,(field,raw)) in FIELDS.iter().zip(chunks).enumerate(){if i==6{at+=header.len()+eol.len()-1+eol.len();}t.spans.push(FieldSpan{line:2,field:field.to_string(),byte_start:at as u64,byte_end:(at+raw.len()) as u64});at+=raw.len()+1;}
        let a=format!("外部表头{eol}{first}{eol}").len();
        t.omitted_text=serde_json::from_value(serde_json::json!([{"line":2,"byte_start":a,"byte_end":a+header.len(),"raw":header,"page":null,"reason":"本人核对：这是页头，非当前成交字段"}])).unwrap();
        let p=preview(&o,&t,&[]).expect("explicitly audited header must allow disjoint fields");
        assert!(p.rows[0].issues.is_empty());assert_eq!(p.template.omitted_text[0].raw,header);
        assert_eq!(p.rows[0].cells[6].raw,"12.5");assert_eq!(o.document_sha256,bytes_hash(&o.document));
        let mut c=Confirmation{original_id:o.id.clone(),original_sha256:o.document_sha256.clone(),scope:o.scope.clone(),template:t.clone(),corrections:vec![],expected_preview:p.fingerprint.clone(),checked:FIELDS.map(|f|format!("2:{f}")).to_vec()};
        assert!(confirmed(&o,&c).is_err(),"omitted content needs explicit review too");
        c.checked.push(format!("2:omitted:{a}:{}",a+header.len()));assert!(confirmed(&o,&c).is_ok());
        c.template.omitted_text[0].reason="本人重新核对页头用途".into();assert!(confirmed(&o,&c).is_err(),"reason edit revokes authority");
        for mutation in 0..9 {let mut bad=t.clone();match mutation{
            0=>bad.omitted_text.clear(),1=>bad.omitted_text[0].raw="虚构页头".into(),2=>bad.omitted_text[0].reason=" ".into(),3=>bad.omitted_text[0].byte_start+=1,
            4=>bad.omitted_text[0].byte_end-=1,5=>bad.omitted_text.push(bad.omitted_text[0].clone()),6=>bad.omitted_text[0].line=3,
            7=>{bad.omitted_text[0].byte_start=bad.spans[6].byte_start;bad.omitted_text[0].byte_end=bad.spans[6].byte_end;bad.omitted_text[0].raw="12.5".into()},
            _=>{bad.omitted_text[0].byte_start=0;bad.omitted_text[0].byte_end="外部表头".len() as u64;bad.omitted_text[0].raw="外部表头".into()},
        };assert!(preview(&o,&bad,&[]).is_err(),"unsafe omitted mutation {mutation}");}
    }
    assert!(serde_json::to_value(template()).unwrap().get("omitted_text").is_none(),"legacy JSON unchanged");
}
#[test]
fn table_times_require_lossless_milliseconds_and_preserve_original_for_correction(){
    use nanfeng_core::archive_trade_table::*;
    for (trade,settlement) in [
        ("2026-10-01T00:00:00.000900Z","2026-10-01T00:00:00.000100Z"),
        ("2026-10-01T00:00:00.000100Z","2026-10-01T00:00:00.000900Z"),
        ("1969-12-31T23:59:59.999999Z","1970-01-01T00:00:00Z"),
        ("9999-12-30T22:00:00.999999Z","9999-12-30T22:00:00.999999Z"),
    ] {
        let o=original(&format!("头\nr1 TEST XNAS USD buy 2 12.5 0 0 {trade} {settlement} 中文 25"));
        let p=preview(&o,&template(),&[]).unwrap();
        assert!(p.rows[0].issues.iter().any(|i|i.contains("毫秒")),"submillisecond input must stay blocked: {trade}");
        assert_eq!(p.rows[0].cells.iter().find(|c|c.field=="trade_utc").unwrap().raw,trade);
        assert!(derive(&o,&template()).is_err());
        let mut c=Confirmation{original_id:o.id.clone(),original_sha256:o.document_sha256.clone(),scope:o.scope.clone(),template:template(),corrections:vec![],expected_preview:p.fingerprint,checked:FIELDS.map(|f|format!("2:{f}")).to_vec()};
        assert!(confirmed(&o,&c).is_err());
        c.corrections=vec![Correction{line:2,field:"trade_utc".into(),value:"2026-10-01T00:00:00.001Z".into(),reason:"本人依据毫秒交易回执重新确认，非自动舍入".into()},Correction{line:2,field:"settlement_utc".into(),value:"2026-10-01T00:00:00.002Z".into(),reason:"本人依据毫秒交收回执重新确认".into()}];
        let corrected=preview(&o,&c.template,&c.corrections).unwrap();assert!(corrected.rows[0].issues.is_empty());assert!(confirmed(&o,&c).is_err(),"old field authority revoked");c.expected_preview=corrected.fingerprint;assert!(confirmed(&o,&c).is_ok());
    }
    assert_eq!(utc_ms("1970-01-01T00:00:00Z").unwrap(),0);
    assert_eq!(utc_ms("1970-01-01T08:00:00.001000000+08:00").unwrap(),1);
    // jiff's timestamp maximum reserves space for every supported UTC offset.
    assert_eq!(utc_ms("9999-12-30T22:00:00.999Z").unwrap(),253_402_207_200_999);
    assert!(utc_ms("9999-12-30T22:00:01Z").is_err());assert!(utc_ms("9999-12-31T23:59:59.999Z").is_err());
    assert!(utc_ms("1969-12-31T23:59:59.999Z").is_err());assert!(utc_ms("10000-01-01T00:00:00Z").is_err());
    let o=original("头\nr1 TEST XNAS USD buy 2 12.5 0 0 2026-10-01T08:00:00.001+08:00 2026-10-01T00:00:00.001Z 中文 25");assert!(derive(&o,&template()).is_ok());
}
