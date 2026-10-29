import type {ImageProcessing} from './researchImage';
export type ImageRectification={corners:[[number,number],[number,number],[number,number],[number,number]];width:number;height:number;enhancement:'original'|'grayscale'|'binary128'};
export function sameRectification(a:ImageRectification|undefined,b:ImageRectification|undefined):boolean{return a===undefined||b===undefined?a===b:a.width===b.width&&a.height===b.height&&a.enhancement===b.enhancement&&a.corners.every((p,i)=>p.every((n,j)=>n===b.corners[i][j]));}
const fail=()=>new Error('透视四角、输出尺寸、增强方式或像素坐标无效；未生成部分候选。');
const size=(w:number,h:number)=>Number.isSafeInteger(w)&&Number.isSafeInteger(h)&&w>0&&h>0&&w<=2048&&h<=2048&&w*h<=4_000_000;
type Matrix=bigint[];
function matrix(s:ImageRectification):Matrix{
 const [[x0,y0],[x1,y1],[x2,y2],[x3,y3]]=s.corners.map(p=>p.map(BigInt));
 const [dx1,dx2,dx3]=[x1-x2,x3-x2,x0-x1+x2-x3],[dy1,dy2,dy3]=[y1-y2,y3-y2,y0-y1+y2-y3];
 const det=dx1*dy2-dx2*dy1,g=dx3*dy2-dx2*dy3,h=dx1*dy3-dx3*dy1;if(det===0n)throw fail();
 const m=[(x1-x0)*det+g*x1,(x3-x0)*det+h*x3,x0*det,(y1-y0)*det+g*y1,(y3-y0)*det+h*y3,y0*det,g,h,det].map(v=>det<0n?-v:v);
 if([m[8],m[6]+m[8],m[7]+m[8],m[6]+m[7]+m[8]].some(v=>v<=0n))throw fail();return m;
}
export function validateRectification(w:number,h:number,s:ImageRectification):void{
 if(!size(w,h)||!s||typeof s!=='object'||Array.isArray(s)||Object.keys(s).some(k=>!['corners','width','height','enhancement'].includes(k))||!size(s.width,s.height)||!['original','grayscale','binary128'].includes(s.enhancement)||!Array.isArray(s.corners)||s.corners.length!==4||s.corners.some(p=>!Array.isArray(p)||p.length!==2||p.some(n=>!Number.isSafeInteger(n)||n<0)||p[0]>w||p[1]>h))throw fail();
 for(let i=0;i<4;i++){const a=s.corners[i],b=s.corners[(i+1)%4],c=s.corners[(i+2)%4];if((b[0]-a[0])*(c[1]-b[1])-(b[1]-a[1])*(c[0]-b[0])<=0)throw fail();}matrix(s);
}
function point(m:Matrix,s:ImageRectification,x:number,y:number,scale:1|2):[bigint,bigint,bigint]{
 const [a,b,c,d,e,f,g,h,i]=m,w=BigInt(s.width),ht=BigInt(s.height),xx=BigInt(x),yy=BigInt(y),k=BigInt(scale),den=g*xx*ht+h*yy*w+i*k*w*ht;
 if(den<=0n)throw fail();return [a*xx*ht+b*yy*w+c*k*w*ht,d*xx*ht+e*yy*w+f*k*w*ht,den];
}
function sample(m:Matrix,w:number,h:number,s:ImageRectification,x:number,y:number):[number,number]{
 if(![x,y].every(Number.isSafeInteger)||x<0||y<0||x>=s.width||y>=s.height)throw fail();
 const [a,b,d]=point(m,s,2*x+1,2*y+1,2);if(a<0n||b<0n)throw fail();const out:[number,number]=[Number(a/d),Number(b/d)];if(out[0]>=w||out[1]>=h)throw fail();return out;
}
export function rectificationSample(w:number,h:number,s:ImageRectification,x:number,y:number):[number,number]{validateRectification(w,h,s);return sample(matrix(s),w,h,s,x,y);}
export function rectificationBounds(w:number,h:number,s:ImageRectification,b:number[]):[number,number,number,number]{
 validateRectification(w,h,s);if(!Array.isArray(b)||b.length!==4||b.some(n=>!Number.isSafeInteger(n)||n<0)||b[0]>=b[2]||b[1]>=b[3]||b[2]>s.width||b[3]>s.height)throw fail();
 const m=matrix(s),lo=[Infinity,Infinity],hi=[0,0];for(const [x,y]of [[b[0],b[1]],[b[2],b[1]],[b[2],b[3]],[b[0],b[3]]]){const [a,c,d]=point(m,s,x,y,1);[a,c].forEach((n,i)=>{if(n<0n)throw fail();lo[i]=Math.min(lo[i],Number(n/d));hi[i]=Math.max(hi[i],Number((n+d-1n)/d));});}
 if(lo[0]>=hi[0]||lo[1]>=hi[1]||hi[0]>w||hi[1]>h)throw fail();return [lo[0],lo[1],hi[0],hi[1]];
}
/** Integer homography, center-floor sampling, then explicit rotation/downsampling and RGBA enhancement. */
export function rectifyImageRgba(raw:Uint8ClampedArray,w:number,h:number,p:ImageProcessing):Uint8ClampedArray<ArrayBuffer>{
 const s=p.rectification;if(!s||p.crop_bounds!==undefined)throw fail();validateRectification(w,h,s);
 const q=p.rotation_quarters,d=p.scale_divisor;if(!Number.isSafeInteger(q)||q<0||q>3||![1,2].includes(d)||raw.length!==w*h*4)throw fail();
 const [rw,rh]=q%2?[s.height,s.width]:[s.width,s.height],pw=Math.max(1,Math.floor(rw/d)),ph=Math.max(1,Math.floor(rh/d));if(p.processed_width!==pw||p.processed_height!==ph)throw fail();
 const m=matrix(s),out=new Uint8ClampedArray(pw*ph*4);
 for(let y=0;y<ph;y++)for(let x=0;x<pw;x++){
  const rx=Math.floor(x*rw/pw),ry=Math.floor(y*rh/ph),[cx,cy]=q===0?[rx,ry]:q===1?[ry,s.height-1-rx]:q===2?[s.width-1-rx,s.height-1-ry]:[s.width-1-ry,rx];
  const [sx,sy]=sample(m,w,h,s,cx,cy),at=(sy*w+sx)*4,to=(y*pw+x)*4;out.set(raw.subarray(at,at+4),to);
  if(s.enhancement!=='original'){const gray=(77*raw[at]+150*raw[at+1]+29*raw[at+2]+128)>>8,value=s.enhancement==='binary128'?(gray>=128?255:0):gray;out[to]=out[to+1]=out[to+2]=value;}
 }return out;
}
