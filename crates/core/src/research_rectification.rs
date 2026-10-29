//! Exact integer homogeneous geometry, independent of OCR and financial writes.
use super::{ImageRectification,ImageEnhancement};
pub const PNG_RECTIFICATION_VERSION:&str="windows-media-ocr-png-rectification-v5";
pub const JPEG_RECTIFICATION_VERSION:&str="windows-media-ocr-jpeg-rectification-v5";
pub fn valid_rectification(w:u32,h:u32,s:&ImageRectification)->bool {
 if w==0||h==0||w>2048||h>2048||w*h>4_000_000||s.width==0||s.height==0||s.width>2048||s.height>2048||s.width*s.height>4_000_000{return false}
 if s.corners.iter().any(|p|p[0]>w||p[1]>h){return false}
 for n in 0..4 {
  let a=s.corners[n].map(i128::from);let b=s.corners[(n+1)%4].map(i128::from);let c=s.corners[(n+2)%4].map(i128::from);
  if (b[0]-a[0])*(c[1]-b[1])-(b[1]-a[1])*(c[0]-b[0])<=0{return false}
 }
 matrix(s).is_some()
}
fn matrix(s:&ImageRectification)->Option<[i128;9]> {
 let [[x0,y0],[x1,y1],[x2,y2],[x3,y3]]=s.corners.map(|p|p.map(i128::from));
 let(dx1,dx2,dx3)=(x1-x2,x3-x2,x0-x1+x2-x3);
 let(dy1,dy2,dy3)=(y1-y2,y3-y2,y0-y1+y2-y3);
 let det=dx1*dy2-dx2*dy1;if det==0{return None}
 let g=dx3*dy2-dx2*dy3;let h=dx1*dy3-dx3*dy1;
 let mut m=[(x1-x0)*det+g*x1,(x3-x0)*det+h*x3,x0*det,(y1-y0)*det+g*y1,(y3-y0)*det+h*y3,y0*det,g,h,det];
 if det<0{for v in &mut m{*v=-*v}}
 ([m[8],m[6]+m[8],m[7]+m[8],m[6]+m[7]+m[8]].iter().all(|v|*v>0)).then_some(m)
}
fn point(s:&ImageRectification,x:i128,y:i128,scale:i128)->Option<[(i128,i128);2]> {
 point_matrix(matrix(s)?,s.width,s.height,x,y,scale)
}
fn point_matrix(m:[i128;9],width:u32,height:u32,x:i128,y:i128,scale:i128)->Option<[(i128,i128);2]> {
 let [a,b,c,d,e,f,g,h,i]=m;let(w,ht)=(i128::from(width),i128::from(height));
 let den=g*x*ht+h*y*w+i*scale*w*ht;if den<=0{return None}
 Some([(a*x*ht+b*y*w+c*scale*w*ht,den),(d*x*ht+e*y*w+f*scale*w*ht,den)])
}
pub struct RectificationSampler {matrix:[i128;9],width:u32,height:u32,original:[u32;2]}
impl RectificationSampler {
 pub fn new(w:u32,h:u32,s:&ImageRectification)->Option<Self>{
  valid_rectification(w,h,s).then_some(())?;Some(Self{matrix:matrix(s)?,width:s.width,height:s.height,original:[w,h]})
 }
 pub fn sample(&self,x:u32,y:u32)->Option<[u32;2]>{
  if x>=self.width||y>=self.height{return None}
  let p=point_matrix(self.matrix,self.width,self.height,i128::from(x)*2+1,i128::from(y)*2+1,2)?;
  let out=p.map(|(n,d)|u32::try_from(n.div_euclid(d)).ok());let out=[out[0]?,out[1]?];
  (out[0]<self.original[0]&&out[1]<self.original[1]).then_some(out)
 }
}
pub fn rectification_sample(w:u32,h:u32,s:&ImageRectification,x:u32,y:u32)->Option<[u32;2]> {
 RectificationSampler::new(w,h,s)?.sample(x,y)
}
pub fn rectification_bounds(w:u32,h:u32,s:&ImageRectification,b:[u32;4])->Option<[u32;4]> {
 let[l,t,r,bt]=b;if !valid_rectification(w,h,s)||l>=r||t>=bt||r>s.width||bt>s.height{return None}
 let mut low=[u32::MAX;2];let mut high=[0;2];
 for(x,y)in [(l,t),(r,t),(r,bt),(l,bt)]{
  let p=point(s,x.into(),y.into(),1)?;
  for n in 0..2 {let(num,den)=p[n];let floor=u32::try_from(num.div_euclid(den)).ok()?;let ceil=u32::try_from(-(-num).div_euclid(den)).ok()?;low[n]=low[n].min(floor);high[n]=high[n].max(ceil)}
 }
 (low[0]<high[0]&&low[1]<high[1]&&high[0]<=w&&high[1]<=h).then_some([low[0],low[1],high[0],high[1]])
}
pub fn enhance_bgra(p:[u8;4],mode:ImageEnhancement)->[u8;4] {
 if mode==ImageEnhancement::Original{return p}
 let gray=((77*u32::from(p[2])+150*u32::from(p[1])+29*u32::from(p[0])+128)>>8) as u8;
 let value=if mode==ImageEnhancement::Binary128{if gray>=128{255}else{0}}else{gray};[value,value,value,p[3]]
}
