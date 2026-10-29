//! Local single PNG/JPEG extraction, no credentials, network or inferred confidence.
use nanfeng_core::research::*;
use windows::{core::HSTRING,Globalization::Language,Media::Ocr::OcrEngine,
    Graphics::Imaging::{BitmapDecoder,BitmapPixelFormat,BitmapAlphaMode,SoftwareBitmap},Storage::Streams::{InMemoryRandomAccessStream,DataWriter,DataReader,Buffer},
    Win32::System::WinRT::{RoInitialize,RoUninitialize,RO_INIT_MULTITHREADED}};
use std::time::{Instant,Duration};
use std::sync::atomic::{AtomicBool,Ordering};
static BUSY:AtomicBool=AtomicBool::new(false);
static TIMED_OUT:AtomicBool=AtomicBool::new(false);
struct Permit;
impl Drop for Permit {fn drop(&mut self){if !TIMED_OUT.load(Ordering::Acquire){BUSY.store(false,Ordering::Release)}}}
fn timeout()->String {TIMED_OUT.store(true,Ordering::Release);"本地OCR超时且取消结果未知；未保存。请重启程序后再识别。".into()}
fn failure()->String{"本地OCR不可用、结果为空或超出限额；未生成部分候选。".into()}
fn transform_bitmap(bitmap:SoftwareBitmap,w:u32,h:u32,p:&ArchiveImageProcessing,start:Instant)->Result<SoftwareBitmap,String>{
    let [left,top,right,bottom]=if let Some(s)=&p.rectification{if p.crop_bounds.is_some()||!valid_rectification(w,h,s){return Err(failure())}[0,0,s.width,s.height]}else{crop_rectangle(w,h,p.crop_bounds).ok_or_else(failure)?};
    let (cw,ch)=(right-left,bottom-top);
    let sampler=p.rectification.as_ref().map(|s|RectificationSampler::new(w,h,s).ok_or_else(failure)).transpose()?;
    let(pw,ph)=processed_dimensions(cw,ch,p.rotation_quarters,p.scale_divisor).ok_or_else(failure)?;
    if (pw,ph)!=(p.processed_width,p.processed_height)||bitmap.PixelWidth().map_err(|_|failure())? as u32!=w||bitmap.PixelHeight().map_err(|_|failure())? as u32!=h{return Err(failure())}
    let n=w*h*4;let buffer=Buffer::Create(n).map_err(|_|failure())?;buffer.SetLength(n).map_err(|_|failure())?;
    bitmap.CopyToBuffer(&buffer).map_err(|_|failure())?;
    let mut pixels=vec![0u8;n as usize];DataReader::FromBuffer(&buffer).map_err(|_|failure())?.ReadBytes(&mut pixels).map_err(|_|failure())?;
    let(rw,rh)=if p.rotation_quarters%2==0{(cw,ch)}else{(ch,cw)};
    let mut output=vec![0u8;(pw*ph*4) as usize];
    for y in 0..ph {
        if start.elapsed()>Duration::from_secs(10){return Err(failure())}
        for x in 0..pw {
            let(rx,ry)=(x*rw/pw,y*rh/ph);
            // Pixel centers here; inverse envelopes use half-open boundaries.
            let(ox,oy)=match p.rotation_quarters{0=>(rx,ry),1=>(ry,ch-1-rx),2=>(cw-1-rx,ch-1-ry),3=>(cw-1-ry,rx),_=>return Err(failure())};
            let(ox,oy)=if let Some(s)=&sampler{let at=s.sample(ox,oy).ok_or_else(failure)?;(at[0],at[1])}else{(ox+left,oy+top)};
            let from=((oy*w+ox)*4) as usize;let to=((y*pw+x)*4) as usize;
            let pixel:[u8;4]=pixels[from..from+4].try_into().map_err(|_|failure())?;
            output[to..to+4].copy_from_slice(&if let Some(s)=&p.rectification{enhance_bgra(pixel,s.enhancement)}else{pixel});
        }
    }
    let writer=DataWriter::new().map_err(|_|failure())?;writer.WriteBytes(&output).map_err(|_|failure())?;
    SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&writer.DetachBuffer().map_err(|_|failure())?,BitmapPixelFormat::Bgra8,pw as i32,ph as i32,BitmapAlphaMode::Ignore).map_err(|_|failure())
}
pub(crate) fn recognize(raw:&[u8],language:&str)->Result<ArchiveExtraction,String>{
    recognize_processed(raw,language,None)
}
pub(crate) fn recognize_processed(raw:&[u8],language:&str,options:Option<&ImageProcessingOptions>)->Result<ArchiveExtraction,String>{
    if let Some(x)=recognize_optional(raw,language,options)?{return Ok(x)}
    let format=if raw.starts_with(b"\x89PNG\r\n\x1a\n"){"png"}else{"jpeg"};
    let(w,h)=image_dimensions(raw,format).ok_or_else(failure)?;
    let processing=options.map(|o|{
        let(pw,ph)=processed_dimensions(w,h,o.rotation_quarters,o.scale_divisor).ok_or_else(failure)?;
        Ok::<_,String>(ArchiveImageProcessing{rotation_quarters:o.rotation_quarters,scale_divisor:o.scale_divisor,crop_bounds:None,rectification:None,processed_width:pw,processed_height:ph,processed_bounds:vec![]})
    }).transpose()?;
    let x=ArchiveExtraction{format:format.into(),parser_version:if format=="png"{PNG_EMPTY_VERSION}else{JPEG_EMPTY_VERSION}.into(),text:String::new(),text_sha256:bytes_hash(b""),paragraphs:vec![],pages:vec![],pdf_scan:None,image_ocr:Some(ArchiveImageOcr{candidate_id:uuid::Uuid::new_v4().simple().to_string(),width:w,height:h,language:language.into(),reviewed:false,words:vec![],processing,orientation:None})};
    if !valid_image_empty(raw,&x,false){return Err(failure())}Ok(x)
}
/// A successful engine completion with zero lines is distinct from an error.
/// PDF freezes this as an empty page; the plain image adapter freezes a distinct empty version.
pub(crate) fn recognize_optional(raw:&[u8],language:&str,options:Option<&ImageProcessingOptions>)->Result<Option<ArchiveExtraction>,String>{
    recognize_inner(raw,language,options,None,None)
}
pub(crate) fn recognize_cropped(raw:&[u8],language:&str,options:&ImageProcessingOptions,crop:[u32;4])->Result<ArchiveExtraction,String>{
    recognize_inner(raw,language,Some(options),None,Some(crop))?.ok_or_else(failure)
}
pub(crate) fn recognize_cropped_optional(raw:&[u8],language:&str,options:&ImageProcessingOptions,crop:[u32;4])->Result<Option<ArchiveExtraction>,String>{
    recognize_inner(raw,language,Some(options),None,Some(crop))
}
pub(crate) fn recognize_trial(raw:&[u8],language:&str,q:u32,divisor:u32)->Result<OrientationTrial,String>{
    let mut t=OrientationTrial{rotation_quarters:q,angle_millidegrees:None,outcome:String::new(),text:String::new(),text_sha256:String::new(),readable_characters:0,extraction:None};
    let x=recognize_inner(raw,language,Some(&ImageProcessingOptions{rotation_quarters:q,scale_divisor:divisor}),Some(&mut t),None)?;
    if let Some(mut x)=x {x.image_ocr.as_mut().ok_or_else(failure)?.candidate_id="0".repeat(32);t.text=x.text.clone();t.outcome="text".into();t.extraction=Some(Box::new(x));}
    else if t.outcome.is_empty(){t.outcome="empty".into()}
    t.text_sha256=bytes_hash(t.text.as_bytes());t.readable_characters=readable_characters(&t.text);Ok(t)
}
fn recognize_inner(raw:&[u8],language:&str,options:Option<&ImageProcessingOptions>,mut trial:Option<&mut OrientationTrial>,crop:Option<[u32;4]>)->Result<Option<ArchiveExtraction>,String>{
    recognize_inner_spec(raw,language,options,trial.take(),crop,None,None)
}
pub(crate) fn recognize_rectified(raw:&[u8],language:&str,options:&ImageProcessingOptions,s:&ImageRectification,start:Instant)->Result<ArchiveExtraction,String>{
    recognize_inner_spec(raw,language,Some(options),None,None,Some(s),Some(start))?.ok_or_else(failure)
}
/// PDF may freeze successful zero-line OCR; all pages retain the same job start.
pub(crate) fn recognize_rectified_optional(raw:&[u8],language:&str,options:&ImageProcessingOptions,s:&ImageRectification,start:Instant)->Result<Option<ArchiveExtraction>,String>{
    recognize_inner_spec(raw,language,Some(options),None,None,Some(s),Some(start))
}
fn recognize_inner_spec(raw:&[u8],language:&str,options:Option<&ImageProcessingOptions>,mut trial:Option<&mut OrientationTrial>,crop:Option<[u32;4]>,rectification:Option<&ImageRectification>,job_start:Option<Instant>)->Result<Option<ArchiveExtraction>,String>{
    let(format,version)=if raw.starts_with(b"\x89PNG\r\n\x1a\n"){("png",IMAGE_OCR_VERSION)}else{("jpeg",JPEG_OCR_VERSION)};
    let(w,h)=image_dimensions(raw,format).ok_or("仅支持无旋转元数据的单张PNG/JPEG，原件至多1MiB、边长2048及400万像素；多图JPEG和未知编码拒绝。")?;
    if rectification.is_some_and(|s|crop.is_some()||trial.is_some()||options.is_none()||!valid_rectification(w,h,s)){return Err(failure())}
    let dimensions=options.map(|o|if let Some(s)=rectification{processed_dimensions(s.width,s.height,o.rotation_quarters,o.scale_divisor)}else{processing_dimensions(w,h,o,crop)}.ok_or("图像裁切、方向或缩小选项无效".to_string())).transpose()?;
    let(pw,ph)=dimensions.unwrap_or((w,h));
    let version=if rectification.is_some(){if format=="png"{PNG_RECTIFICATION_VERSION}else{JPEG_RECTIFICATION_VERSION}}else if crop.is_some(){if format=="png"{PNG_CROP_VERSION}else{JPEG_CROP_VERSION}}else if options.is_some(){if format=="png"{PNG_TRANSFORM_VERSION}else{JPEG_TRANSFORM_VERSION}}else{version};
    let mut processing=options.map(|o|ArchiveImageProcessing{rotation_quarters:o.rotation_quarters,scale_divisor:o.scale_divisor,crop_bounds:crop,rectification:rectification.cloned(),processed_width:pw,processed_height:ph,processed_bounds:vec![]});
    if !matches!(language,"zh-Hans-CN"|"en-US"){return Err("OCR语言不支持；未切换语言或安装组件。".into())}
    BUSY.compare_exchange(false,true,Ordering::AcqRel,Ordering::Acquire).map_err(|_|"本地OCR仍在进行或上次取消状态未知；未重复识别".to_string())?;let _permit=Permit;
    unsafe{RoInitialize(RO_INIT_MULTITHREADED).map_err(|_|failure())?;}
    struct Apartment;impl Drop for Apartment{fn drop(&mut self){unsafe{RoUninitialize()}}}let _apartment=Apartment;
    let start=job_start.unwrap_or_else(Instant::now);
    let engine=OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&HSTRING::from(language)).map_err(|_|failure())?)
        .map_err(|_|"本机没有所选OCR语言或引擎；未安装组件。".to_string())?;
    let actual=engine.RecognizerLanguage().map_err(|_|failure())?.LanguageTag().map_err(|_|failure())?.to_string();
    if actual!=language{return Err("本机OCR实际语言与选择不符；未生成候选。".into())}
    let stream=InMemoryRandomAccessStream::new().map_err(|_|failure())?;
    let writer=DataWriter::CreateDataWriter(&stream).map_err(|_|failure())?;
    writer.WriteBytes(raw).map_err(|_|failure())?;
    let operation=writer.StoreAsync().map_err(|_|failure())?;
    while operation.Status().map_err(|_|failure())?.0==0 {
        if start.elapsed()>Duration::from_secs(10){let _=operation.Cancel();return Err(timeout())}std::thread::sleep(Duration::from_millis(5));
    }
    if operation.GetResults().map_err(|_|failure())? as usize!=raw.len(){return Err(failure())}
    writer.DetachStream().map_err(|_|failure())?;stream.Seek(0).map_err(|_|failure())?;
    let operation=BitmapDecoder::CreateAsync(&stream).map_err(|_|failure())?;
    while operation.Status().map_err(|_|failure())?.0==0 {
        if start.elapsed()>Duration::from_secs(10){let _=operation.Cancel();return Err(timeout())}std::thread::sleep(Duration::from_millis(5));
    }
    let decoder=operation.GetResults().map_err(|_|failure())?;
    if decoder.FrameCount().map_err(|_|failure())?!=1||decoder.PixelWidth().map_err(|_|failure())?!=w||decoder.PixelHeight().map_err(|_|failure())?!=h{return Err(failure())}
    let operation=decoder.GetSoftwareBitmapConvertedAsync(BitmapPixelFormat::Bgra8,BitmapAlphaMode::Ignore).map_err(|_|failure())?;
    while operation.Status().map_err(|_|failure())?.0==0 {
        if start.elapsed()>Duration::from_secs(10){let _=operation.Cancel();return Err(timeout())}std::thread::sleep(Duration::from_millis(5));
    }
    let bitmap=operation.GetResults().map_err(|_|failure())?;
    if bitmap.PixelWidth().map_err(|_|failure())? as u32!=w||bitmap.PixelHeight().map_err(|_|failure())? as u32!=h{return Err(failure())}
    let bitmap=if let Some(p)=&processing{transform_bitmap(bitmap,w,h,p,start)?}else{bitmap};
    if bitmap.PixelWidth().map_err(|_|failure())? as u32!=pw||bitmap.PixelHeight().map_err(|_|failure())? as u32!=ph{return Err(failure())}
    let operation=engine.RecognizeAsync(&bitmap).map_err(|_|failure())?;
    while operation.Status().map_err(|_|failure())?.0==0 {
        if start.elapsed()>Duration::from_secs(10){let _=operation.Cancel();return Err(timeout())}std::thread::sleep(Duration::from_millis(5));
    }
    let result=operation.GetResults().map_err(|_|failure())?;
    let angle=result.TextAngle().ok().map(|a|a.Value().map_err(|_|failure())).transpose()?;
    if angle.is_some_and(|v|!v.is_finite()||v.abs()>360.0){return Err(failure())}
    if let Some(t)=trial.as_deref_mut(){t.angle_millidegrees=angle.map(|a|(a*1000.0).round() as i32);}
    if angle.is_some_and(|a|a.abs()>0.1){
        if let Some(t)=trial {t.outcome="unaligned".into();t.text=result.Text().map_err(|_|failure())?.to_string();if t.text.len()>200_000||t.text.contains('\0'){return Err(failure())}return Ok(None)}
        return Err("图像仍需方向核对；请选择方向后重新识别，未自动旋转或生成部分候选。".into())
    }
    let lines=result.Lines().map_err(|_|failure())?;
    if lines.Size().map_err(|_|failure())?==0{if start.elapsed()>Duration::from_secs(10){return Err(timeout())}return Ok(None)}
    if lines.Size().map_err(|_|failure())?>1000{return Err(failure())}
    let mut text=String::new();let mut paragraphs=Vec::new();let mut words=Vec::new();
    for line in lines {
        if !paragraphs.is_empty(){text.push('\n')}
        let number=paragraphs.len() as u32+1;let byte_start=text.len() as u32;
        let source=line.Words().map_err(|_|failure())?;
        if words.len()+source.Size().map_err(|_|failure())? as usize>4096{return Err(failure())}
        for (i,word) in source.into_iter().enumerate(){
            let value=word.Text().map_err(|_|failure())?.to_string();let b=word.BoundingRect().map_err(|_|failure())?;
            if ![b.X,b.Y,b.Width,b.Height].iter().all(|v|v.is_finite())||b.X<0.0||b.Y<0.0||b.Width<=0.0||b.Height<=0.0||b.X+b.Width>pw as f32||b.Y+b.Height>ph as f32{return Err(failure())}
            if i>0{text.push(' ')}text.push_str(&value);
            let processed=[b.X.floor() as u32,b.Y.floor() as u32,(b.X+b.Width).ceil() as u32,(b.Y+b.Height).ceil() as u32];
            let bounds=if let Some(p)=&mut processing{let original=inverse_image_bounds(w,h,p,processed).ok_or_else(failure)?;p.processed_bounds.push(processed);original}else{processed};
            words.push(ArchiveOcrWord{line:number,text:value,bounds});
            if text.len()>200_000{return Err(failure())}
        }
        paragraphs.push(ArchiveParagraph{number,byte_start,byte_end:text.len() as u32});
    }
    let x=ArchiveExtraction{format:format.into(),parser_version:version.into(),text_sha256:bytes_hash(text.as_bytes()),text,paragraphs,pages:vec![],pdf_scan:None,image_ocr:Some(ArchiveImageOcr{candidate_id:uuid::Uuid::new_v4().simple().to_string(),width:w,height:h,language:actual,reviewed:false,words,processing,orientation:None})};
    if start.elapsed()>Duration::from_secs(10)||!valid_image_ocr(raw,&x,false){return Err(failure())}Ok(Some(x))
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn actual_bgra_buffers_match_asymmetric_pixel_goldens_all_rotations_and_odd_half_scale(){
  unsafe{RoInitialize(RO_INIT_MULTITHREADED).unwrap()};
  struct Apartment;impl Drop for Apartment{fn drop(&mut self){unsafe{RoUninitialize()}}}let _apartment=Apartment;
  // Distinct B/G/R channels, asymmetric rows; constants are independent of the implementation.
  for(w,h,d,expected)in [
   (3,2,1,vec![vec![1,2,3,4,5,6],vec![4,1,5,2,6,3],vec![6,5,4,3,2,1],vec![3,6,2,5,1,4]]),
   (5,3,2,vec![vec![1,3],vec![11,13],vec![15,13],vec![5,3]])
  ] {
   let color=|n:u8|[n,n+40,n+80,255];let input=(1..=(w*h) as u8).flat_map(color).collect::<Vec<_>>();
   for q in 0..4 {
    let writer=DataWriter::new().unwrap();writer.WriteBytes(&input).unwrap();
    let bitmap=SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&writer.DetachBuffer().unwrap(),BitmapPixelFormat::Bgra8,w as i32,h as i32,BitmapAlphaMode::Ignore).unwrap();
    let(pw,ph)=processed_dimensions(w,h,q,d).unwrap();let p=ArchiveImageProcessing{rotation_quarters:q,scale_divisor:d,crop_bounds:None,rectification:None,processed_width:pw,processed_height:ph,processed_bounds:vec![]};
    let bitmap=transform_bitmap(bitmap,w,h,&p,Instant::now()).unwrap();assert_eq!((bitmap.PixelWidth().unwrap(),bitmap.PixelHeight().unwrap()),(pw as i32,ph as i32));
    let buffer=Buffer::Create(pw*ph*4).unwrap();buffer.SetLength(pw*ph*4).unwrap();bitmap.CopyToBuffer(&buffer).unwrap();let mut actual=vec![0u8;(pw*ph*4) as usize];DataReader::FromBuffer(&buffer).unwrap().ReadBytes(&mut actual).unwrap();
    assert_eq!(actual,expected[q as usize].iter().copied().flat_map(color).collect::<Vec<_>>(),"actual Buffer/SoftwareBitmap q={q}, {w}x{h}, divisor={d}");
   }
  }
 }
 #[test]
 #[ignore="Explicit generated synthetic PNG fixture; run with NANFENG_RESEARCH_IMAGE_FIXTURE and --include-ignored"]
 fn synthetic_png_uses_actual_local_language_and_preserves_pixels_and_positions(){
  let raw=std::fs::read(std::env::var("NANFENG_RESEARCH_IMAGE_FIXTURE").expect("explicit synthetic PNG fixture")).unwrap();
  let x=recognize(&raw,"zh-Hans-CN").unwrap();assert!(valid_image_ocr(&raw,&x,false));
  assert!(!x.image_ocr.as_ref().unwrap().reviewed);assert_eq!(x.image_ocr.as_ref().unwrap().width,1600);
  let compact=x.text.replace(' ',"");assert!(compact.contains("本地研究合成资料"));assert!(compact.contains("123"));assert!(compact.contains("456"));
  assert!(recognize(&raw,"unsupported").is_err());
  let mut broken=raw.clone();broken.truncate(33);assert!(recognize(&broken,"zh-Hans-CN").is_err());
  println!("ACTUAL_LOCAL_PNG lines={} words={} bytes={}",x.paragraphs.len(),x.image_ocr.as_ref().unwrap().words.len(),x.text.len());
 }
 #[test]
 fn actual_cropped_bgra_buffers_match_independent_odd_rectangle_color_goldens(){
  unsafe{RoInitialize(RO_INIT_MULTITHREADED).unwrap()};struct Apartment;impl Drop for Apartment{fn drop(&mut self){unsafe{RoUninitialize()}}}let _a=Apartment;
  for(d,goldens)in [(1,vec![vec![9,10,11,12,13,16,17,18,19,20,23,24,25,26,27],vec![23,16,9,24,17,10,25,18,11,26,19,12,27,20,13],vec![27,26,25,24,23,20,19,18,17,16,13,12,11,10,9],vec![13,20,27,12,19,26,11,18,25,10,17,24,9,16,23]]),(2,vec![vec![9,11],vec![23,25],vec![27,25],vec![13,11]])]{
   let color=|n:u8|[n,n+40,n+80,255];let input=(1..=35).flat_map(color).collect::<Vec<_>>();
   for q in 0..4{let writer=DataWriter::new().unwrap();writer.WriteBytes(&input).unwrap();let bitmap=SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&writer.DetachBuffer().unwrap(),BitmapPixelFormat::Bgra8,7,5,BitmapAlphaMode::Ignore).unwrap();
    let(pw,ph)=processed_dimensions(5,3,q,d).unwrap();let p=ArchiveImageProcessing{rotation_quarters:q,scale_divisor:d,crop_bounds:Some([1,1,6,4]),rectification:None,processed_width:pw,processed_height:ph,processed_bounds:vec![]};
    let bitmap=transform_bitmap(bitmap,7,5,&p,Instant::now()).unwrap();let buffer=Buffer::Create(pw*ph*4).unwrap();buffer.SetLength(pw*ph*4).unwrap();bitmap.CopyToBuffer(&buffer).unwrap();let mut actual=vec![0;(pw*ph*4) as usize];DataReader::FromBuffer(&buffer).unwrap().ReadBytes(&mut actual).unwrap();
    assert_eq!(actual,goldens[q as usize].iter().copied().flat_map(color).collect::<Vec<_>>(),"crop q={q} d={d}");
   }
  }
 }
 #[test]
 fn actual_rectified_bgra_has_independent_nonparallel_center_and_enhancement_goldens(){
  unsafe{RoInitialize(RO_INIT_MULTITHREADED).unwrap()};struct Apartment;impl Drop for Apartment{fn drop(&mut self){unsafe{RoUninitialize()}}}let _a=Apartment;
  // Independently derived x=(7u+1.4v)/(1+.4v), y=7v/(1+.4v), floor edge coordinates.
  let all=vec![0,1,2,3,4,5,6,7,8,9,10,11,12,13,15,15,16,17,18,19,20,22,22,23,24,25,26,26,29,30,30,31,32,32,33];
  for(q,d,golden)in [(0,1,all),(1,2,vec![29,15,30,16,32,18])]{for mode in [ImageEnhancement::Original,ImageEnhancement::Grayscale,ImageEnhancement::Binary128]{
   let color=|n:u8|[n*5,n*5+20,n*5+40,255];let input=(0..35).flat_map(color).collect::<Vec<_>>();
   let writer=DataWriter::new().unwrap();writer.WriteBytes(&input).unwrap();let bitmap=SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&writer.DetachBuffer().unwrap(),BitmapPixelFormat::Bgra8,7,5,BitmapAlphaMode::Ignore).unwrap();
   let(pw,ph)=processed_dimensions(7,5,q,d).unwrap();let p=ArchiveImageProcessing{rotation_quarters:q,scale_divisor:d,crop_bounds:None,rectification:Some(ImageRectification{corners:[[0,0],[7,0],[6,5],[1,5]],width:7,height:5,enhancement:mode}),processed_width:pw,processed_height:ph,processed_bounds:vec![]};
   let bitmap=transform_bitmap(bitmap,7,5,&p,Instant::now()).unwrap();let buffer=Buffer::Create(pw*ph*4).unwrap();buffer.SetLength(pw*ph*4).unwrap();bitmap.CopyToBuffer(&buffer).unwrap();let mut actual=vec![0;(pw*ph*4) as usize];DataReader::FromBuffer(&buffer).unwrap().ReadBytes(&mut actual).unwrap();
   let expected=golden.iter().copied().flat_map(|n|match mode{ImageEnhancement::Original=>color(n),ImageEnhancement::Grayscale=>[n*5+24,n*5+24,n*5+24,255],ImageEnhancement::Binary128=>{let v=if n*5+24>=128{255}else{0};[v,v,v,255]}}).collect::<Vec<_>>();
   assert_eq!(actual,expected,"actual rectified bitmap q={q} d={d} enhancement={mode:?}");
  }}
 }
}
