//! PDF user-space millipoints (bottom-left origin), separate from bitmap pixels.
pub fn pdf_render_dimensions(crop:[i64;4],rotation:u32)->Option<(u32,u32)>{
 let [l,b,r,t]=crop;if rotation>3||l>=r||b>=t||crop.iter().any(|v|v.unsigned_abs()>10_000_000){return None}
 let(w,h)=((r-l) as u64,(t-b) as u64);let(w,h)=if rotation%2==0{(w,h)}else{(h,w)};
 let longest=w.max(h);let scaled=|n:u64|if longest<=1_024_000{n*2/1000}else{n*2048/longest};
 let(w,h)=(scaled(w).max(1) as u32,scaled(h).max(1) as u32);
 (u64::from(w)*u64::from(h)<=4_000_000).then_some((w,h))
}
/// Outward rounded envelope in original PDF user space; no pixel-center subtraction.
pub fn inverse_pdf_bounds(crop:[i64;4],rotation:u32,render:(u32,u32),bounds:[u32;4])->Option<[i64;4]>{
 if pdf_render_dimensions(crop,rotation)?!=render{return None}
 let [x,y,right,top]=crop;let(w,h)=((right-x) as u64,(top-y) as u64);let(dw,dh)=if rotation%2==0{(w,h)}else{(h,w)};
 let[l,t,r,b]=bounds;if l>=r||t>=b||r>render.0||b>render.1{return None}
 let floor=|v:u32,n:u64,d:u32|(u64::from(v)*n/u64::from(d)) as i64;
 let ceil=|v:u32,n:u64,d:u32|(u64::from(v)*n).div_ceil(u64::from(d)) as i64;
 let(l,t,r,b)=(floor(l,dw,render.0),floor(t,dh,render.1),ceil(r,dw,render.0),ceil(b,dh,render.1));let(w,h)=(w as i64,h as i64);
 Some(match rotation {0=>[x+l,y+h-b,x+r,y+h-t],1=>[x+t,y+l,x+b,y+r],2=>[x+w-r,y+t,x+w-l,y+b],3=>[x+w-b,y+h-r,x+w-t,y+h-l],_=>return None})
}
