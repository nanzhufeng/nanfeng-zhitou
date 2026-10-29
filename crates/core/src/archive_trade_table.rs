//! Explicitly mapped archive text is a derived candidate, never an institution CSV.
use crate::{research::{OriginalReport, ArchiveExtraction, fingerprint, valid_import_original},decimal::DecimalValue};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub const VERSION: &str = "nanfeng-reviewed-archive-trade-table-v1";
pub const FIELDS: [&str;13] = ["reference","symbol","venue","currency","side","quantity","price","fee","tax","trade_utc","settlement_utc","description","gross"];
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Template {
    pub source_id: String,
    pub institution: String,
    pub version: String,
    pub columns: Vec<String>,
    pub lines: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spans: Vec<FieldSpan>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub row_ranges: Vec<RowRange>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing_fields: Vec<MissingField>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub manual_evidence: Vec<ManualEvidence>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub omitted_text: Vec<OmittedText>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedText {pub line:u32,pub byte_start:u64,pub byte_end:u64,pub raw:String,pub page:Option<u32>,pub reason:String}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissingField {pub line:u32,pub field:String}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualEvidence {pub line:u32,pub field:String,pub original_sha256:String,pub page:Option<u32>,pub original_bounds:[u32;4],pub value:String,pub reason:String}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowRange {pub line:u32,pub end_line:u32}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldSpan {pub line:u32,pub field:String,pub byte_start:u64,pub byte_end:u64}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Correction { pub line:u32, pub field:String, pub value:String, pub reason:String }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub page:Option<u32>, pub original_bounds:[u32;4],
    pub processed_bounds:Option<[u32;4]>, pub pdf_bounds:Option<[i64;4]>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageFragment {pub page:u32,pub byte_start:u64,pub byte_end:u64,pub raw:String,pub regions:Vec<Region>}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cell {pub field:String, pub raw:String, pub value:String, pub byte_start:Option<u64>, pub byte_end:Option<u64>, pub page:Option<u32>, pub regions:Vec<Region>,#[serde(default,skip_serializing_if="Option::is_none")] pub manual_evidence:Option<ManualEvidence>,#[serde(default,skip_serializing_if="Vec::is_empty")] pub page_fragments:Vec<PageFragment>}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {pub line:u32, pub cells:Vec<Cell>, pub issues:Vec<String>}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview {pub original_id:String,pub original_sha256:String,pub parser_version:String,pub template:Template,pub corrections:Vec<Correction>,pub rows:Vec<Row>,pub fingerprint:String}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Confirmation {pub original_id:String,pub original_sha256:String,pub scope:crate::research::ResearchScope,pub template:Template,pub corrections:Vec<Correction>,pub expected_preview:String,pub checked:Vec<String>}
fn small(s:&str,max:usize)->bool {!s.trim().is_empty() && s.len()<=max && !s.chars().any(char::is_control)}
fn audited_gap(body:&str,t:&Template,line:u32,start:usize,end:usize)->bool {
    if start>end{return false}
    let mut at=start;
    for omitted in t.omitted_text.iter().filter(|v|v.line==line&&v.byte_start>=start as u64&&v.byte_end<=end as u64){
        let a=omitted.byte_start as usize;let b=omitted.byte_end as usize;
        if a<at||!body[at..a].chars().all(char::is_whitespace){return false}at=b;
    }
    body[at..end].chars().all(char::is_whitespace)
}
fn text(o:&OriginalReport)->Result<(&str,&str),String> {
    if !valid_import_original(o) {return Err("原件或冻结提取无效".into())}
    if let Some(x)=&o.archive_extraction {Ok((&x.text,&x.parser_version))}
    else {Ok((std::str::from_utf8(&o.document).map_err(|_|"原件没有可用的已归档文字层")?,"utf8-original-v1"))}
}
fn regions(x:&ArchiveExtraction,base:u64,page:Option<u32>,pdf:Option<&[[i64;4]]>,start:u64,end:u64)->Vec<Region>{
    let Some(image)=&x.image_ocr else{return vec![]};
    let mut cursor=0usize;
    let mut out=vec![];
    for (i,w) in image.words.iter().enumerate(){
        let Some(at)=x.text[cursor..].find(&w.text).map(|n|cursor+n) else{return vec![]};
        cursor=at+w.text.len();
        if base+(at as u64)<end && base+(cursor as u64)>start {
            out.push(Region{page,original_bounds:w.bounds,processed_bounds:image.processing.as_ref().map(|p|p.processed_bounds[i]),pdf_bounds:pdf.map(|p|p[i])});
        }
    }
    out
}
fn page_fragments(x:&ArchiveExtraction,start:u64,end:u64)->Result<Vec<PageFragment>,String>{
    let mut at=start;let mut out=vec![];
    for p in &x.pages {
        let a=start.max(u64::from(p.byte_start));let b=end.min(u64::from(p.byte_end));
        if a>=b {continue}
        if a<at||!x.text[at as usize..a as usize].chars().all(char::is_whitespace)||x.text[a as usize..b as usize].trim().is_empty() {return Err("跨页字段须连续覆盖非空真页片段；页间仅允许冻结空白分隔，不得跳过原文".into())}
        let boxes=x.pdf_scan.as_ref().and_then(|s|s.pages.iter().find(|s|s.number==p.number)).and_then(|s|s.extraction.as_ref().map(|e|regions(e,u64::from(p.byte_start),Some(p.number),Some(&s.pdf_bounds),a,b))).unwrap_or_default();
        out.push(PageFragment{page:p.number,byte_start:a,byte_end:b,raw:x.text[a as usize..b as usize].into(),regions:boxes});at=b;
    }
    if out.len()<2||out.first().is_none_or(|p|p.byte_start!=start)||at!=end||out.windows(2).any(|p|p[0].page.checked_add(1)!=Some(p[1].page)) {return Err("跨页字段须从首尾真页正文开始结束并逐页连续，不得越过空页或页外位置".into())}
    Ok(out)
}
pub fn preview(o:&OriginalReport,t:&Template,corrections:&[Correction])->Result<Preview,String>{
    let (body,parser)=text(o)?;
    if !small(&t.source_id,128)||t.source_id.trim()!=t.source_id||!small(&t.institution,128)||!small(&t.version,64)||t.columns.len()!=13||t.columns.iter().map(String::as_str).collect::<BTreeSet<_>>()!=FIELDS.into_iter().collect()||t.lines.is_empty()||t.lines.len()>64||t.lines.windows(2).any(|p|p[0]>=p[1])||t.lines[0]==0 {return Err("需稳定声明来源标识、本人命名版本、13个唯一列及递增的1至64个实际行号".into())}
    let mut missing=BTreeSet::new();
    for m in &t.missing_fields {if !t.lines.contains(&m.line)||!FIELDS.contains(&m.field.as_str())||!missing.insert((m.line,m.field.as_str())) {return Err("缺失字段声明须对应实际成交行及唯一字段".into())}}
    let expected=t.lines.iter().flat_map(|line|t.columns.iter().filter(|f|!missing.contains(&(*line,f.as_str()))).map(move|f|(*line,f.as_str()))).collect::<Vec<_>>();
    if (!t.spans.is_empty()||!missing.is_empty()) && (t.spans.len()!=expected.len()||t.spans.iter().zip(&expected).any(|(s,(line,f))|s.line!=*line||s.field!=*f)) {return Err("本人原文划分须覆盖每个选定行的全部13字段并保持列序；缺失字段单独声明，不伪造跨度".into())}
    if t.omitted_text.len()>256||(!t.omitted_text.is_empty()&&t.spans.is_empty()) {return Err("未作字段原文须伴随完整字段跨度声明，至多256段".into())}
    for (i,v) in t.omitted_text.iter().enumerate(){
        let a=usize::try_from(v.byte_start).map_err(|_|"未作字段原文字节越界")?;let b=usize::try_from(v.byte_end).map_err(|_|"未作字段原文字节越界")?;
        if !t.lines.contains(&v.line)||a>=b||b>body.len()||!body.is_char_boundary(a)||!body.is_char_boundary(b)||v.raw.len()>4096||v.raw.trim().is_empty()||v.raw!=body[a..b]||!small(&v.reason,1024)||t.spans.iter().any(|s|s.line==v.line&&s.byte_start<v.byte_end&&s.byte_end>v.byte_start)||i>0&&(t.omitted_text[i-1].line>v.line||t.omitted_text[i-1].line==v.line&&t.omitted_text[i-1].byte_end>v.byte_start) {return Err("未作字段原文须递增且不重叠，精确保留UTF-8原文及本人理由；不得吞并字段".into())}
        let page=o.archive_extraction.as_ref().filter(|x|x.format=="pdf").map(|x|x.pages.iter().find(|p|u64::from(p.byte_start)<=v.byte_start&&u64::from(p.byte_end)>=v.byte_end).map(|p|p.number));
        if page.is_some_and(|p|p.is_none()||p!=v.page)||page.is_none()&&v.page.is_some() {return Err("未作字段原文须完整属于一个冻结PDF真页并声明正确页号".into())}
    }
    let mut manual=BTreeSet::new();
    for m in &t.manual_evidence {
        if !missing.contains(&(m.line,m.field.as_str()))||!manual.insert((m.line,m.field.as_str()))||m.original_sha256!=o.document_sha256||!small(&m.value,512)||!small(&m.reason,1024) {return Err("手工证据须绑定当前原件哈希、唯一缺失字段、本人值及理由".into())}
        let x=o.archive_extraction.as_ref().ok_or("手工区域须有可见已归档原图或PDF页")?;
        let (w,h)=if x.format=="pdf" {let p=x.pdf_scan.as_ref().and_then(|s|s.pages.iter().find(|p|Some(p.number)==m.page)).ok_or("手工区域PDF真页无效")?;if p.render_png.is_empty(){return Err("PDF页缺少可见冻结渲染原图".into())}(p.render_width,p.render_height)}else {if m.page.is_some(){return Err("原图手工区域不能声明PDF页".into())}let i=x.image_ocr.as_ref().ok_or("缺少已归档原图尺寸")?;(i.width,i.height)};
        let [a,b,c,d]=m.original_bounds;if a>=c||b>=d||c>w||d>h {return Err("手工区域须为有效原图坐标，不得越界或使用处理图坐标".into())}
    }
    if !t.row_ranges.is_empty() && (t.spans.is_empty() || t.row_ranges.len()!=t.lines.len() || t.row_ranges.iter().zip(&t.lines).any(|(r,line)|r.line!=*line||r.end_line<r.line||r.end_line-r.line>=64) || t.row_ranges.windows(2).any(|r|r[0].end_line>=r[1].line)) {return Err("本人跨行结构须按递增起始行对应完整13字段，每笔至多64个连续原文行且不得重叠".into())}
    let mut seen=BTreeSet::new();
    for c in corrections {if !t.lines.contains(&c.line)||!FIELDS.contains(&c.field.as_str())||missing.contains(&(c.line,c.field.as_str()))||!small(&c.value,512)||!small(&c.reason,1024)||!seen.insert((c.line,c.field.clone())){return Err("人工修正需字段、原行、唯一值与理由；缺失字段须单独提供原件区域手工证据".into())}}
    let mut offset=0usize;let mut physical=vec![];let mut rows=vec![];
    for line in body.split_inclusive('\n') {physical.push((offset,offset+line.len()));offset+=line.len();}
    // An empty final PDF page has a real zero-length position in the frozen
    // page map. Preserve that position without adding OCR text or field spans.
    let empty_image=o.archive_extraction.as_ref().is_some_and(|x|crate::research::valid_image_empty(&o.document,x,true));
    if empty_image || (body.is_empty()||body.ends_with('\n')) && o.archive_extraction.as_ref().is_some_and(|x|x.format=="pdf"&&x.pages.iter().any(|p|p.byte_start as usize==body.len()&&p.byte_end as usize==body.len())) {
        physical.push((body.len(),body.len()));
    }
    for (index,number) in t.lines.iter().copied().enumerate(){
            let end_line=t.row_ranges.get(index).map_or(number,|r|r.end_line);
            let (Some(&(offset,_)),Some(&(_,end)))=(physical.get(number as usize-1),physical.get(end_line as usize-1)) else{return Err("选定行不在冻结原文中".into())};
            let line=&body[offset..end];
            if empty_image&&(!t.columns.iter().all(|f|missing.contains(&(number,f.as_str())))||!t.spans.is_empty()||!t.row_ranges.is_empty()||!t.omitted_text.is_empty()) {return Err("零OCR原图须声明全部13字段缺失；仅一个本人声明位置，无原文行或跨度".into())}
            if t.omitted_text.iter().any(|v|v.line==number&&(v.byte_start<offset as u64||v.byte_end>end as u64)){return Err("未作字段原文须在当前成交声明范围内".into())}
            let empty_pdf_page=if line.trim().is_empty() && o.archive_extraction.as_ref().is_some_and(|x|x.format=="pdf") {
                if !t.columns.iter().all(|f|missing.contains(&(number,f.as_str()))) {return Err("空PDF页须明确声明全部13字段缺失，不生成OCR原文或跨度".into())}
                let x=o.archive_extraction.as_ref().unwrap();
                Some(x.pages.iter().find(|p|p.byte_start as usize==offset&&p.byte_end as usize==offset&&x.pdf_scan.as_ref().is_some_and(|s|s.pages.iter().any(|s|s.number==p.number&&!s.render_png.is_empty()))).ok_or("空PDF页须绑定当前冻结页位置及可见原页渲染")?.number)
            }else{None};
            let mut local=0usize;let mut tokens=vec![];
            if t.spans.is_empty() && missing.is_empty() {
                for value in line.split_whitespace(){let at=line[local..].find(value).unwrap()+local;local=at+value.len();tokens.push(Some((value,offset+at,offset+local)));}
            } else {
                let mut prior=offset;
                for field in &t.columns {
                    if missing.contains(&(number,field.as_str())) {tokens.push(None);continue}
                    let s=t.spans.iter().find(|s|s.line==number&&s.field==*field).ok_or("字段跨度缺失")?;
                    let a=usize::try_from(s.byte_start).map_err(|_|"原文字节范围越界")?;let b=usize::try_from(s.byte_end).map_err(|_|"原文字节范围越界")?;
                    if a<prior||a>=b||b>offset+line.trim_end_matches(['\r','\n']).len()||!body.is_char_boundary(a)||!body.is_char_boundary(b)||!audited_gap(body,t,number,prior,a)||body[a..b].trim()!=&body[a..b] {return Err("本人字段划分重叠、遗漏原文、越行或破坏UTF-8边界；非字段内容须逐段声明原文及理由".into())}
                    if !t.row_ranges.is_empty() {if let Some(x)=o.archive_extraction.as_ref().filter(|x|x.format=="pdf"&&!x.pages.iter().any(|p|p.byte_start as usize<=a&&p.byte_end as usize>=b)){page_fragments(x,a as u64,b as u64)?;}}
                    tokens.push(Some((&body[a..b],a,b)));prior=b;
                }
                if !audited_gap(body,t,number,prior,offset+line.len()){return Err("本人字段划分遗漏原文；非字段内容须逐段声明原文及理由".into())}
            }
            let mut row=Row{line:number,cells:vec![],issues:vec![]};
            if tokens.len()!=13{row.issues.push("缺失或多余列：需13个字段；跨行或含空格字段必须由本人明确划分完整原文".into())}
            else {for (index,field) in t.columns.iter().enumerate(){
                let Some((value,a,b))=tokens[index] else {
                    let evidence=t.manual_evidence.iter().find(|m|m.line==number&&m.field==*field).cloned();
                    if let Some(m)=&evidence {
                        let start=offset+line.len()-line.trim_start().len();let end=offset+line.trim_end().len();
                        if empty_pdf_page.is_some_and(|page|m.page!=Some(page)) || (empty_pdf_page.is_none()&&o.archive_extraction.as_ref().is_some_and(|x|x.format=="pdf"&&!x.pages.iter().any(|p|Some(p.number)==m.page&&if t.row_ranges.is_empty(){p.byte_start as usize<=start&&p.byte_end as usize>=end}else{(p.byte_start as usize)<end&&(p.byte_end as usize)>start}))) {return Err("手工区域真页须属于当前明确成交范围；单行或空页须同页".into())}
                    }
                    if evidence.is_none(){row.issues.push(format!("字段{field}：OCR缺失，需从可见原件选区域并填写本人值及理由"))}
                    row.cells.push(Cell{field:field.clone(),raw:String::new(),value:evidence.as_ref().map_or(String::new(),|m|m.value.clone()),byte_start:None,byte_end:None,page:evidence.as_ref().and_then(|m|m.page),regions:vec![],manual_evidence:evidence,page_fragments:vec![]});continue
                };
                let mut cell=Cell{field:field.clone(),raw:value.into(),value:corrections.iter().find(|c|c.line==number&&c.field==*field).map(|c|c.value.clone()).unwrap_or_else(||value.into()),byte_start:Some(a as u64),byte_end:Some(b as u64),page:None,regions:vec![],manual_evidence:None,page_fragments:vec![]};
                if let Some(x)=&o.archive_extraction {
                    if let Some(position)=x.pages.iter().find(|p|p.byte_start as usize<=a && p.byte_end as usize>=b){cell.page=Some(position.number);
                        if let Some(p)=x.pdf_scan.as_ref().and_then(|s|s.pages.iter().find(|p|p.number==position.number)){if let Some(e)=&p.extraction {cell.regions=regions(e,position.byte_start as u64,cell.page,Some(&p.pdf_bounds),a as u64,b as u64)}}
                    }else if x.format=="pdf"&&!t.row_ranges.is_empty()&&!t.spans.is_empty(){
                        cell.page_fragments=page_fragments(x,a as u64,b as u64)?;
                        cell.regions=cell.page_fragments.iter().flat_map(|p|p.regions.clone()).collect();
                        if !corrections.iter().any(|c|c.line==number&&c.field==*field){row.issues.push(format!("字段{field}跨PDF真页：须对照全部片段填写本人核对值及理由，不自动拼接"))}
                    }else if x.format=="pdf"{row.issues.push("字段跨页或不在冻结页正文内".into())}
                    else {cell.regions=regions(x,0,None,None,a as u64,b as u64)}
                }
                row.cells.push(cell);
            }
            if !t.row_ranges.is_empty()&&o.archive_extraction.as_ref().is_some_and(|x|x.format=="pdf") {
                let pages=row.cells.iter().flat_map(|c|c.page.into_iter().chain(c.page_fragments.iter().map(|p|p.page))).collect::<Vec<_>>();
                if pages.windows(2).any(|p|p[0]>p[1]){return Err("手工区域真页须保持声明字段页序，不得越过两侧已定位字段".into())}
            }
            let get=|f:&str|row.cells.iter().find(|c|c.field==f).unwrap().value.as_str();
            let decimal=|f:&str|get(f).parse::<DecimalValue>().ok();
            let zero="0".parse::<DecimalValue>().unwrap();
            if !matches!(get("side"),"buy"|"sell")||get("currency").len()!=3||!get("currency").bytes().all(|b|b.is_ascii_uppercase()) {row.issues.push("买卖方向或三位币种无效".into())}
            let quantity=decimal("quantity");let price=decimal("price");let fee=decimal("fee");let tax=decimal("tax");let gross=decimal("gross");
            let valid=quantity.is_some_and(|v|v.is_positive())&&price.is_some_and(|v|v.is_positive())&&fee.is_some_and(|v|v==zero||v.is_positive())&&tax.is_some_and(|v|v==zero||v.is_positive())&&gross.is_some_and(|v|v.is_positive());
            if !valid {row.issues.push("数量/价格/成交额需正精确小数，费用与税额需非负；不修补OCR字符或千分位".into())}
            else if quantity.unwrap().checked_mul_lossless(price.unwrap()).ok()!=gross {row.issues.push("成交额与数量×价格不一致：当前模板要求精确相等，不猜测舍入容差".into())}
            let times=utc_ms(get("trade_utc")).and_then(|a|utc_ms(get("settlement_utc")).map(|b|(a,b)));
            match times {Err(reason)=>row.issues.push(reason),Ok((a,b)) if b<a=>row.issues.push("交收不可早于交易".into()),_=>{}}
            if row.cells.iter().any(|c|!small(&c.value,512)||c.value.contains(['\n','\r'])){row.issues.push("单元格为空或超限".into())}
            }
            rows.push(row);
    }
    if rows.len()!=t.lines.len(){return Err("选定行不在冻结原文中".into())}
    let mut p=Preview{original_id:o.id.clone(),original_sha256:o.document_sha256.clone(),parser_version:parser.into(),template:t.clone(),corrections:corrections.into(),rows,fingerprint:String::new()};p.fingerprint=fingerprint(&p);Ok(p)
}
pub fn csv(p:&Preview)->Result<String,String>{
    if p.rows.iter().any(|r|!r.issues.is_empty()||r.cells.len()!=13){return Err("存在未通过金额/结构校验的字段，禁止进入导入预览".into())}
    let mut out=format!("Trades,Header,{}",crate::broker_csv::HEADER.join(","));
    for row in &p.rows {out.push_str("\nTrades,Data,");for (i,f) in FIELDS[..12].iter().enumerate(){if i>0{out.push(',')}let v=&row.cells.iter().find(|c|c.field==*f).ok_or("字段缺失")?.value;out.push('"');out.push_str(&v.replace('"',"\"\""));out.push('"')}}
    Ok(out)
}
pub fn derive(o:&OriginalReport,t:&Template)->Result<String,String>{csv(&preview(o,t,&[])?) }
pub fn utc_ms(value:&str)->Result<i64,String>{
    let timestamp=value.parse::<jiff::Timestamp>().map_err(|_|"需明确带UTC偏移的完整交易/交收时间")?;
    if timestamp.subsec_nanosecond()%1_000_000!=0 {return Err("当前账本时间仅支持精确毫秒；亚毫秒原文需本人依据来源修正并说明理由，不自动截断或舍入".into())}
    let t=timestamp.as_millisecond();
    if !(0..=253_402_300_799_999).contains(&t){return Err("时间超出支持范围".into())}Ok(t)
}
/// User-declared source identity, stable across original documents and mapping versions.
pub fn declared_source(t:&Template)->String {format!("declared-archive-table:{}",fingerprint(&t.source_id))}
pub fn confirmed(o:&OriginalReport,c:&Confirmation)->Result<Preview,String>{
    let p=preview(o,&c.template,&c.corrections)?;
    let expected=p.rows.iter().flat_map(|r|r.cells.iter().flat_map(move|cell|std::iter::once(format!("{}:{}",r.line,cell.field)).chain(cell.page_fragments.iter().map(move|v|format!("{}:{}:page:{}:{}:{}",r.line,cell.field,v.page,v.byte_start,v.byte_end))))).chain(p.template.omitted_text.iter().map(|v|format!("{}:omitted:{}:{}",v.line,v.byte_start,v.byte_end))).collect::<BTreeSet<_>>();
    if c.scope!=o.scope||c.original_id!=o.id||c.original_sha256!=o.document_sha256||c.expected_preview!=p.fingerprint||c.checked.len()!=expected.len()||c.checked.iter().cloned().collect::<BTreeSet<_>>()!=expected {return Err("需逐字段确认当前原件、模板、修正和预览；旧授权无效".into())}
    csv(&p)?;Ok(p)
}
