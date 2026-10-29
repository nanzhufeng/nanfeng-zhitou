use windows::{Data::Pdf::{PdfDocument,PdfPageRenderOptions},Storage::Streams::{InMemoryRandomAccessStream,DataWriter,DataReader,Buffer},Graphics::Imaging::{BitmapDecoder,BitmapPixelFormat,BitmapAlphaMode},Win32::System::WinRT::{RoInitialize,RoUninitialize,RO_INIT_MULTITHREADED}};
use std::time::{Duration,Instant};
#[test]
#[ignore = "explicit synthetic PDF path; actual Windows renderer"]
fn actual_crop_rotate_render_geometry_golden() {
 unsafe {RoInitialize(RO_INIT_MULTITHREADED).unwrap()};
 struct Apartment;impl Drop for Apartment{fn drop(&mut self){unsafe{RoUninitialize()}}}let _apartment=Apartment;
 let raw=std::fs::read(std::env::var("NANFENG_SCAN_GEOMETRY_FIXTURE").unwrap()).unwrap();
 let stream=InMemoryRandomAccessStream::new().unwrap();let writer=DataWriter::CreateDataWriter(&stream).unwrap();writer.WriteBytes(&raw).unwrap();writer.StoreAsync().unwrap().get().unwrap();stream.Seek(0).unwrap();
 let document=PdfDocument::LoadFromStreamAsync(&stream).unwrap().get().unwrap();assert_eq!(document.PageCount().unwrap(),4);
 let mut results=vec![];
 for i in 0..4 {
  let page=document.GetPage(i).unwrap();let dimensions=page.Dimensions().unwrap();let media=dimensions.MediaBox().unwrap();let crop=dimensions.CropBox().unwrap();let size=page.Size().unwrap();let rotation=page.Rotation().unwrap().0;
  // Independent input constants, PDF points * 4/3 = Windows DIP.
  for (actual,expected) in [media.X,media.Y,media.Width,media.Height,crop.X,crop.Y,crop.Width,crop.Height].into_iter().zip([-40.0,-80.0/3.0,560.0,400.0,40.0/3.0,40.0,400.0,800.0/3.0]) {assert!((actual-expected).abs()<0.0001);}
  assert_eq!(rotation,i as i32);let expected_size=if i%2==0{[400.0,800.0/3.0]}else{[800.0/3.0,400.0]};assert!((size.Width-expected_size[0]).abs()<0.0001&&(size.Height-expected_size[1]).abs()<0.0001);
  let options=PdfPageRenderOptions::new().unwrap();options.SetDestinationWidth(if i%2==0{600}else{400}).unwrap();options.SetDestinationHeight(if i%2==0{400}else{600}).unwrap();
  let output=InMemoryRandomAccessStream::new().unwrap();let action=page.RenderWithOptionsToStreamAsync(&output,&options).unwrap();let start=Instant::now();while action.Status().unwrap().0==0 {assert!(start.elapsed()<Duration::from_secs(10));std::thread::sleep(Duration::from_millis(5));}action.GetResults().unwrap();output.Seek(0).unwrap();
  let decoder=BitmapDecoder::CreateAsync(&output).unwrap().get().unwrap();let bitmap=decoder.GetSoftwareBitmapConvertedAsync(BitmapPixelFormat::Bgra8,BitmapAlphaMode::Ignore).unwrap().get().unwrap();let(w,h)=(bitmap.PixelWidth().unwrap(),bitmap.PixelHeight().unwrap());
  let buffer=Buffer::Create((w*h*4) as u32).unwrap();buffer.SetLength((w*h*4) as u32).unwrap();bitmap.CopyToBuffer(&buffer).unwrap();let mut pixels=vec![0;(w*h*4) as usize];DataReader::FromBuffer(&buffer).unwrap().ReadBytes(&mut pixels).unwrap();
  let samples:Vec<Vec<u8>>=[(w/4,h/4),(w*3/4,h/4),(w/4,h*3/4),(w*3/4,h*3/4)].into_iter().map(|(x,y)|{let n=((y*w+x)*4) as usize;pixels[n..n+4].to_vec()}).collect();
  assert_eq!((w,h),if i%2==0{(600,400)}else{(400,600)});
  let colors=[[0,0,255,255],[0,255,0,255],[255,0,0,255],[0,127,255,255]];
  let order=[[0,1,2,3],[2,0,3,1],[3,2,1,0],[1,3,0,2]][i as usize];
  for (actual,index) in samples.iter().zip(order) {assert_eq!(actual,&colors[index]);}
  // Crop omission would leave white MediaBox margins at these 5% points.
  for ((x,y),index) in [(w/20,h/20),(w*19/20,h/20),(w/20,h*19/20),(w*19/20,h*19/20)].into_iter().zip(order){let n=((y*w+x)*4) as usize;assert_eq!(&pixels[n..n+4],&colors[index]);}
  results.push(serde_json::json!({"page":i+1,"media":[media.X,media.Y,media.Width,media.Height],"crop":[crop.X,crop.Y,crop.Width,crop.Height],"size":[size.Width,size.Height],"rotation":rotation,"pixels":[w,h],"quadrants_bgra":samples}));page.Close().unwrap();
 }
 let out=std::env::var("NANFENG_SCAN_GEOMETRY_OUTPUT").unwrap();std::fs::write(out,serde_json::to_vec_pretty(&results).unwrap()).unwrap();println!("SCAN_PDF_GEOMETRY {}",serde_json::to_string(&results).unwrap());
}
