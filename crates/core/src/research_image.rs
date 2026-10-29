//! Versioned, frozen local OCR. Integrity is not a claim of recognition accuracy.
use super::*;
pub const IMAGE_OCR_VERSION: &str = "windows-media-ocr-png-v1";
pub const JPEG_OCR_VERSION: &str = "windows-media-ocr-jpeg-v1";
pub const PNG_EMPTY_VERSION: &str = "windows-media-ocr-png-complete-empty-v1";
pub const JPEG_EMPTY_VERSION: &str = "windows-media-ocr-jpeg-complete-empty-v1";
/// Successful zero-line engine completion is a separate frozen outcome, never OCR text.
pub fn valid_image_empty(raw:&[u8],x:&ArchiveExtraction,require_review:bool)->bool {
    let Some((w,h))=image_dimensions(raw,&x.format) else{return false};
    let Some(i)=&x.image_ocr else{return false};
    if x.parser_version!=if x.format=="png"{PNG_EMPTY_VERSION}else{JPEG_EMPTY_VERSION}
        ||x.pdf_scan.is_some()||!x.pages.is_empty()||!x.text.is_empty()||x.text_sha256!=bytes_hash(b"")||!x.paragraphs.is_empty()
        ||!crate::identity::valid_id(&i.candidate_id)||i.width!=w||i.height!=h||!matches!(i.language.as_str(),"zh-Hans-CN"|"en-US")
        ||(require_review&&!i.reviewed)||!i.words.is_empty()||i.orientation.is_some(){return false}
    i.processing.as_ref().is_none_or(|p|p.crop_bounds.is_none()&&p.rectification.is_none()&&p.processed_bounds.is_empty()
        &&processed_dimensions(w,h,p.rotation_quarters,p.scale_divisor)==Some((p.processed_width,p.processed_height)))
}
pub const PNG_TRANSFORM_VERSION: &str = "windows-media-ocr-png-transform-v2";
pub const JPEG_TRANSFORM_VERSION: &str = "windows-media-ocr-jpeg-transform-v2";
pub const PNG_AUTO_VERSION: &str = "windows-media-ocr-png-orientation-v3";
pub const JPEG_AUTO_VERSION: &str = "windows-media-ocr-jpeg-orientation-v3";
pub const PNG_CROP_VERSION: &str = "windows-media-ocr-png-crop-v4";
pub const JPEG_CROP_VERSION: &str = "windows-media-ocr-jpeg-crop-v4";
pub const ORIENTATION_POLICY: &str = "four-turn-readable-v1";
pub fn readable_characters(text:&str)->u32 {
    text.chars().filter(|c|c.is_ascii_alphanumeric()||('\u{4e00}'..='\u{9fff}').contains(c)).count() as u32
}
/// Requires four successful trials; a recommendation is never a probability.
pub fn orientation_winner(trials:&[OrientationTrial])->Option<u32>{
    if trials.len()!=4{return None}
    for (q,t) in trials.iter().enumerate(){
        if t.rotation_quarters!=q as u32||t.text.len()>200_000||t.text.contains('\0')
            ||bytes_hash(t.text.as_bytes())!=t.text_sha256||readable_characters(&t.text)!=t.readable_characters
            ||t.angle_millidegrees.is_some_and(|a|a.unsigned_abs()>360_000){return None}
    }
    let score=|t:&OrientationTrial|if t.outcome!="text"||t.angle_millidegrees.is_some_and(|a|a.unsigned_abs()>100){0}else{t.readable_characters};
    let best=trials.iter().max_by_key(|t|score(t))?;let n=score(best);
    let runner=trials.iter().filter(|t|t.rotation_quarters!=best.rotation_quarters).map(score).max()?;
    (n>=12&&n>=runner.saturating_add(12)&&n>=runner.saturating_mul(2)).then_some(best.rotation_quarters)
}
pub fn select_orientation(x:&ArchiveExtraction,q:u32)->Option<ArchiveExtraction>{
    let image=x.image_ocr.as_ref()?;let mut orientation=image.orientation.clone()?;
    let mut selected=orientation.trials.get(q as usize)?.extraction.as_deref()?.clone();
    if q>3||selected.image_ocr.as_ref()?.orientation.is_some(){return None}
    orientation.selected_rotation=Some(q);orientation.selection_confirmed=true;
    selected.parser_version=if selected.format=="png"{PNG_AUTO_VERSION}else{JPEG_AUTO_VERSION}.into();
    let i=selected.image_ocr.as_mut()?;i.candidate_id=image.candidate_id.clone();i.orientation=Some(orientation);
    Some(selected)
}
pub fn processed_dimensions(w:u32,h:u32,q:u32,d:u32)->Option<(u32,u32)> {
    if w==0||h==0||w>2048||h>2048||q>3||!matches!(d,1|2){return None}
    let(rw,rh)=if q%2==0{(w,h)}else{(h,w)};
    Some(((rw/d).max(1),(rh/d).max(1)))
}
pub fn inverse_image_bounds(w:u32,h:u32,p:&ArchiveImageProcessing,bounds:[u32;4])->Option<[u32;4]> {
    if let Some(s)=&p.rectification {
        if p.crop_bounds.is_some()||!super::valid_rectification(w,h,s){return None}
        let mut plain=p.clone();plain.rectification=None;
        let b=inverse_image_bounds(s.width,s.height,&plain,bounds)?;
        return super::rectification_bounds(w,h,s,b)
    }
    let [ox,oy,right,bottom]=crop_rectangle(w,h,p.crop_bounds)?;
    let (w,h)=(right-ox,bottom-oy);
    let(pw,ph)=processed_dimensions(w,h,p.rotation_quarters,p.scale_divisor)?;
    if (pw,ph)!=(p.processed_width,p.processed_height){return None}
    let[l,t,r,b]=bounds;if l>=r||t>=b||r>pw||b>ph{return None}
    let(rw,rh)=if p.rotation_quarters%2==0{(w,h)}else{(h,w)};
    let floor=|v:u32,n:u32,den:u32|(u64::from(v)*u64::from(n)/u64::from(den)) as u32;
    let ceil=|v:u32,n:u32,den:u32|(u64::from(v)*u64::from(n)).div_ceil(u64::from(den)) as u32;
    let(l,t,r,b)=(floor(l,rw,pw),floor(t,rh,ph),ceil(r,rw,pw),ceil(b,rh,ph));
    let [l,t,r,b]=match p.rotation_quarters {0=>[l,t,r,b],1=>[t,h-r,b,h-l],2=>[w-r,h-b,w-l,h-t],3=>[w-b,l,w-t,r],_=>return None};
    Some([l+ox,t+oy,r+ox,b+oy])
}
pub fn crop_rectangle(w:u32,h:u32,crop:Option<[u32;4]>)->Option<[u32;4]>{
    processed_dimensions(w,h,0,1)?;
    let [l,t,r,b]=crop.unwrap_or([0,0,w,h]);
    (l<r&&t<b&&r<=w&&b<=h).then_some([l,t,r,b])
}
pub fn processing_dimensions(w:u32,h:u32,p:&ImageProcessingOptions,crop:Option<[u32;4]>)->Option<(u32,u32)>{
    let [l,t,r,b]=crop_rectangle(w,h,crop)?;
    processed_dimensions(r-l,b-t,p.rotation_quarters,p.scale_divisor)
}
pub fn jpeg_dimensions(raw: &[u8]) -> Option<(u32,u32)> {
    if raw.len()>1_048_576||raw.get(..2)?!=[0xff,0xd8] {return None}
    let(mut at,mut dimensions,mut scanned,mut entropy)=(2usize,None,false,false);
    while at<raw.len() {
        if entropy {
            while *raw.get(at)?!=0xff {at+=1;}
        }
        if *raw.get(at)?!=0xff {return None}at+=1;
        while *raw.get(at)?==0xff {at+=1;}
        let marker=*raw.get(at)?;at+=1;
        if entropy&&(marker==0||matches!(marker,0xd0..=0xd7)) {continue}
        entropy=false;
        if marker==0xd9 {return if scanned&&at==raw.len(){dimensions}else{None}}
        if matches!(marker,0|0x01|0xd0..=0xd8|0xdc|0xde|0xdf|0xe1) {return None}
        let n=u16::from_be_bytes(raw.get(at..at+2)?.try_into().ok()?) as usize;
        if n<2 {return None}let end=at.checked_add(n)?;let data=raw.get(at+2..end)?;
        if marker==0xe2&&data.starts_with(b"MPF\0") {return None}
        if matches!(marker,0xc0..=0xcf)&&!matches!(marker,0xc0|0xc2|0xc4) {return None}
        if matches!(marker,0xc0|0xc2) {
            if dimensions.is_some()||data.len()<6||data[0]!=8 {return None}
            let h=u16::from_be_bytes(data[1..3].try_into().ok()?) as u32;
            let w=u16::from_be_bytes(data[3..5].try_into().ok()?) as u32;
            if !matches!(data[5],1|3)||data.len()!=6+3*data[5] as usize
                ||w==0||h==0||w>2048||h>2048||u64::from(w)*u64::from(h)>4_000_000 {return None}
            dimensions=Some((w,h));
        }
        if marker==0xda {
            if dimensions.is_none()||data.is_empty()||!matches!(data[0],1..=3)||data.len()!=4+2*data[0] as usize {return None}
            scanned=true;entropy=true;
        }
        at=end;
    }
    None
}
pub fn image_dimensions(raw:&[u8],format:&str)->Option<(u32,u32)> {
    match format {"png"=>png_dimensions(raw),"jpeg"=>jpeg_dimensions(raw),_=>None}
}
pub fn png_dimensions(raw: &[u8]) -> Option<(u32,u32)> {
    if raw.len()>1_048_576 || raw.get(..8)?!=b"\x89PNG\r\n\x1a\n" {return None}
    let mut at=8usize; let mut dimensions=None;
    while at.checked_add(12)?<=raw.len() {
        let n=u32::from_be_bytes(raw.get(at..at+4)?.try_into().ok()?) as usize;
        let end=at.checked_add(n)?.checked_add(12)?;
        let chunk=raw.get(at+4..at+8)?;raw.get(at..end)?;
        if at==8 {
            if chunk!=b"IHDR"||n!=13 {return None}
            let w=u32::from_be_bytes(raw.get(at+8..at+12)?.try_into().ok()?);
            let h=u32::from_be_bytes(raw.get(at+12..at+16)?.try_into().ok()?);
            if w==0||h==0||w>2048||h>2048||u64::from(w)*u64::from(h)>4_000_000 {return None}
            dimensions=Some((w,h));
        }
        // Animated images and orientation metadata are not silently flattened.
        if matches!(chunk,b"acTL"|b"fcTL"|b"fdAT"|b"eXIf") {return None}
        if chunk==b"IEND" {return if n==0&&end==raw.len(){dimensions}else{None}}
        at=end;
    }
    None
}
pub fn valid_image_ocr(raw:&[u8],x:&ArchiveExtraction,require_review:bool)->bool {
    if x.pdf_scan.is_some(){return false}
    let Some((w,h))=image_dimensions(raw,&x.format) else{return false};
    let Some(image)=&x.image_ocr else{return false};
    if let Some(o)=&image.orientation {
        let version=if x.format=="png"{PNG_AUTO_VERSION}else{JPEG_AUTO_VERSION};
        if x.parser_version!=version||o.policy!=ORIENTATION_POLICY||o.original_sha256!=bytes_hash(raw)||!matches!(o.scale_divisor,1|2)||o.trials.len()!=4
            ||o.recommended_rotation!=orientation_winner(&o.trials)||!crate::identity::valid_id(&image.candidate_id)
            ||image.width!=w||image.height!=h||!matches!(image.language.as_str(),"zh-Hans-CN"|"en-US")
            ||!x.pages.is_empty()||(require_review&&!image.reviewed)||(!o.selection_confirmed&&(require_review||image.reviewed)){return false}
        let mut divisor=None;
        for (q,t) in o.trials.iter().enumerate(){
            if t.rotation_quarters!=q as u32||t.text.len()>200_000||t.text.contains('\0')||bytes_hash(t.text.as_bytes())!=t.text_sha256
                ||readable_characters(&t.text)!=t.readable_characters||t.angle_millidegrees.is_some_and(|a|a.unsigned_abs()>360_000){return false}
            match (&t.extraction,t.outcome.as_str()){
                (Some(e),"text")=>{
                    let Some(i)=&e.image_ocr else{return false};let Some(p)=&i.processing else{return false};
                    if i.orientation.is_some()||p.crop_bounds.is_some()||i.reviewed||i.language!=image.language||e.text!=t.text||p.rotation_quarters!=q as u32
                        ||t.angle_millidegrees.is_some_and(|a|a.unsigned_abs()>100)||!valid_image_ocr(raw,e,false){return false}
                    if p.scale_divisor!=o.scale_divisor||divisor.is_some_and(|d|d!=p.scale_divisor){return false}divisor=Some(p.scale_divisor);
                },
                (None,"empty")=>if !t.text.is_empty()||t.angle_millidegrees.is_some_and(|a|a.unsigned_abs()>100){return false},
                (None,"unaligned")=>if !t.angle_millidegrees.is_some_and(|a|a.unsigned_abs()>100){return false},
                _=>return false,
            }
        }
        if let Some(q)=o.selected_rotation{
            let Some(mut expected)=select_orientation(x,q) else{return false};
            expected.image_ocr.as_mut().unwrap().reviewed=image.reviewed;
            expected.image_ocr.as_mut().unwrap().orientation.as_mut().unwrap().selection_confirmed=o.selection_confirmed;
            return &expected==x;
        }
        return !o.selection_confirmed&&!image.reviewed&&image.processing.is_none()&&image.words.is_empty()
            &&x.text.is_empty()&&x.text_sha256==bytes_hash(b"")&&x.paragraphs.is_empty();
    }
    let version=if image.processing.as_ref().is_some_and(|p|p.rectification.is_some()) {if x.format=="png"{super::PNG_RECTIFICATION_VERSION}else{super::JPEG_RECTIFICATION_VERSION}} else if image.processing.as_ref().is_some_and(|p|p.crop_bounds.is_some()) {if x.format=="png"{PNG_CROP_VERSION}else{JPEG_CROP_VERSION}} else {match (x.format.as_str(),image.processing.is_some()){("png",false)=>IMAGE_OCR_VERSION,("jpeg",false)=>JPEG_OCR_VERSION,("png",true)=>PNG_TRANSFORM_VERSION,("jpeg",true)=>JPEG_TRANSFORM_VERSION,_=>return false}};
    if x.parser_version!=version||!x.pages.is_empty()
        ||!crate::identity::valid_id(&image.candidate_id)
        ||image.width!=w||image.height!=h||!matches!(image.language.as_str(),"zh-Hans-CN"|"en-US")
        ||(require_review&&!image.reviewed)||image.words.is_empty()||image.words.len()>4096
        ||x.paragraphs.is_empty()||x.paragraphs.len()>1000||x.text.len()>200_000 {return false}
    if let Some(p)=&image.processing {
        if p.processed_bounds.len()!=image.words.len()||image.words.iter().zip(&p.processed_bounds).any(|(word,b)|inverse_image_bounds(w,h,p,*b)!=Some(word.bounds)){return false}
    }
    let mut end=0usize;
    for(i,p)in x.paragraphs.iter().enumerate() {
        let start=p.byte_start as usize;let next=p.byte_end as usize;
        if p.number as usize!=i+1||start!=end+usize::from(i>0)||next<=start
            ||!x.text.is_char_boundary(start)||!x.text.is_char_boundary(next)
            ||(i>0&&x.text.as_bytes().get(end)!=Some(&b'\n')) {return false}
        let words=image.words.iter().filter(|word|word.line==p.number).collect::<Vec<_>>();
        if words.is_empty()||words.iter().any(|word|word.text.trim().is_empty()||word.text.contains(['\0','\n','\r'])
            ||{let [l,t,r,b]=word.bounds;l>=r||t>=b||r>w||b>h}) {return false}
        if words.iter().map(|word|word.text.as_str()).collect::<Vec<_>>().join(" ")!=x.text[start..next] {return false}
        end=next;
    }
    end==x.text.len()&&image.words.iter().all(|word|word.line>0&&word.line as usize<=x.paragraphs.len())
        &&bytes_hash(x.text.as_bytes())==x.text_sha256
}
