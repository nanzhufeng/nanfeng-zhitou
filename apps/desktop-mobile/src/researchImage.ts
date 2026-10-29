import {createContext} from 'react';
import {sha256} from './researchDocx';
import type {DocumentScope as OriginalScope} from './researchOriginalDraft';
import {validateOrientation,type Orientation} from './researchOrientation';
import {validateRectification,rectificationBounds,type ImageRectification} from './researchImageRectification';
export const PNG_RECTIFICATION_VERSION='windows-media-ocr-png-rectification-v5' as const;
export const JPEG_RECTIFICATION_VERSION='windows-media-ocr-jpeg-rectification-v5' as const;
export const PNG_AUTO_VERSION='windows-media-ocr-png-orientation-v3' as const;
export const JPEG_AUTO_VERSION='windows-media-ocr-jpeg-orientation-v3' as const;
export const IMAGE_OCR_VERSION='windows-media-ocr-png-v1' as const;
export const JPEG_OCR_VERSION='windows-media-ocr-jpeg-v1' as const;
export const PNG_EMPTY_VERSION='windows-media-ocr-png-complete-empty-v1' as const;
export const JPEG_EMPTY_VERSION='windows-media-ocr-jpeg-complete-empty-v1' as const;
export const PNG_TRANSFORM_VERSION='windows-media-ocr-png-transform-v2' as const;
export const JPEG_TRANSFORM_VERSION='windows-media-ocr-jpeg-transform-v2' as const;
export const PNG_CROP_VERSION='windows-media-ocr-png-crop-v4' as const;
export const JPEG_CROP_VERSION='windows-media-ocr-jpeg-crop-v4' as const;
export type ImageProcessingOptions={rotation_quarters:number;scale_divisor:number;crop_bounds?:[number,number,number,number];rectification?:ImageRectification};
export type ImageProcessing=ImageProcessingOptions&{processed_width:number;processed_height:number;processed_bounds:[number,number,number,number][]};
export type ImageExtraction={format:'png'|'jpeg';parser_version:typeof IMAGE_OCR_VERSION|typeof JPEG_OCR_VERSION|typeof PNG_EMPTY_VERSION|typeof JPEG_EMPTY_VERSION|typeof PNG_TRANSFORM_VERSION|typeof JPEG_TRANSFORM_VERSION|typeof PNG_AUTO_VERSION|typeof JPEG_AUTO_VERSION|typeof PNG_CROP_VERSION|typeof JPEG_CROP_VERSION|typeof PNG_RECTIFICATION_VERSION|typeof JPEG_RECTIFICATION_VERSION;text:string;text_sha256:string;paragraphs:{number:number;byte_start:number;byte_end:number}[];pages?:[];image_ocr:{candidate_id:string;width:number;height:number;language:string;reviewed:boolean;words:{line:number;text:string;bounds:[number,number,number,number]}[];processing?:ImageProcessing;orientation?:Orientation}};
export const isEmptyImage=(x:{parser_version?:string}|undefined)=>x?.parser_version===PNG_EMPTY_VERSION||x?.parser_version===JPEG_EMPTY_VERSION;
export type ImageRecognizer=(raw:Uint8Array,scope:OriginalScope,language:string,processing?:ImageProcessingOptions,automatic?:boolean)=>Promise<ImageExtraction>;
export const ResearchImageContext=createContext<ImageRecognizer|null>(null);
export const ResearchImageChooseContext=createContext<((raw:Uint8Array,scope:OriginalScope,token:string,q:number)=>Promise<ImageExtraction>)|null>(null);
const keys=(x:object,allowed:string[])=>Object.keys(x).every(k=>allowed.includes(k));
const fail=()=>new Error('图像OCR原件、版本、文字或坐标不完整；未生成部分候选。');
export function processedDimensions(w:number,h:number,q:number,d:number):[number,number]{
 if(![w,h,q,d].every(Number.isSafeInteger)||w<1||h<1||w>2048||h>2048||q<0||q>3||![1,2].includes(d))throw fail();
 const [rw,rh]=q%2?[h,w]:[w,h];return [Math.max(1,Math.floor(rw/d)),Math.max(1,Math.floor(rh/d))];
}
export function inverseImageBounds(w:number,h:number,p:ImageProcessing,bounds:number[]):[number,number,number,number]{
 if(p.rectification!==undefined){if(p.crop_bounds!==undefined)throw fail();validateRectification(w,h,p.rectification);const {rectification,...plain}=p;return rectificationBounds(w,h,rectification,inverseImageBounds(rectification.width,rectification.height,plain,bounds));}
 const [ox,oy,rightEdge,bottomEdge]=cropRectangle(w,h,p.crop_bounds);w=rightEdge-ox;h=bottomEdge-oy;
 const [pw,ph]=processedDimensions(w,h,p.rotation_quarters,p.scale_divisor);
 if(pw!==p.processed_width||ph!==p.processed_height||!Array.isArray(bounds)||bounds.length!==4||bounds.some(n=>!Number.isSafeInteger(n)||n<0))throw fail();
 const [l,t,r,b]=bounds;if(l>=r||t>=b||r>pw||b>ph)throw fail();
 const [rw,rh]=p.rotation_quarters%2?[h,w]:[w,h];
 const [left,top,right,bottom]=[Math.floor(l*rw/pw),Math.floor(t*rh/ph),Math.ceil(r*rw/pw),Math.ceil(b*rh/ph)];
 const original:[number,number,number,number]=p.rotation_quarters===0?[left,top,right,bottom]:p.rotation_quarters===1?[top,h-right,bottom,h-left]:p.rotation_quarters===2?[w-right,h-bottom,w-left,h-top]:[w-bottom,left,w-top,right];
 return [original[0]+ox,original[1]+oy,original[2]+ox,original[3]+oy];
}
export function cropRectangle(w:number,h:number,crop?:[number,number,number,number]):[number,number,number,number]{
 processedDimensions(w,h,0,1);const b=crop===undefined?[0,0,w,h]:crop;
 if(!Array.isArray(b)||b.length!==4||b.some(n=>!Number.isSafeInteger(n)||n<0)||b[0]>=b[2]||b[1]>=b[3]||b[2]>w||b[3]>h)throw fail();
 return [b[0],b[1],b[2],b[3]];
}
/** Matches the frozen Native nearest-neighbour sampling, including odd dimensions. */
export function cropImageRgba(raw:Uint8ClampedArray,w:number,h:number,p:ImageProcessing):Uint8ClampedArray<ArrayBuffer>{
 const [l,t,r,b]=cropRectangle(w,h,p.crop_bounds),cw=r-l,ch=b-t,[pw,ph]=processedDimensions(cw,ch,p.rotation_quarters,p.scale_divisor);
 if(raw.length!==w*h*4||pw!==p.processed_width||ph!==p.processed_height)throw fail();
 const out=new Uint8ClampedArray(pw*ph*4),[rw,rh]=p.rotation_quarters%2?[ch,cw]:[cw,ch];
 for(let y=0;y<ph;y++)for(let x=0;x<pw;x++){
  const rx=Math.floor(x*rw/pw),ry=Math.floor(y*rh/ph),[sx,sy]=p.rotation_quarters===0?[rx,ry]:p.rotation_quarters===1?[ry,ch-1-rx]:p.rotation_quarters===2?[cw-1-rx,ch-1-ry]:[cw-1-ry,rx];
  const at=((sy+t)*w+sx+l)*4;out.set(raw.subarray(at,at+4),(y*pw+x)*4);
 }
 return out;
}
export function imageDimensions(raw:Uint8Array,format:unknown):[number,number]{
 if(format==='jpeg')return jpegDimensions(raw);
 if(format!=='png')throw fail();
 if(!raw.length||raw.length>1_048_576||raw.length<33||!raw.subarray(0,8).every((b,i)=>b===[137,80,78,71,13,10,26,10][i]))throw fail();
 const view=new DataView(raw.buffer,raw.byteOffset,raw.byteLength);const w=view.getUint32(16),h=view.getUint32(20);
 if(!w||!h||w>2048||h>2048||w*h>4_000_000)throw fail();
 let at=8,ended=false;
 while(at+12<=raw.length){const n=view.getUint32(at),chunk=new TextDecoder().decode(raw.subarray(at+4,at+8)),end=at+n+12;if(end>raw.length||(at===8&&(chunk!=='IHDR'||n!==13))||['acTL','fcTL','fdAT','eXIf'].includes(chunk))throw fail();if(chunk==='IEND'){if(n||end!==raw.length)throw fail();ended=true;break}at=end}
 if(!ended)throw fail();return [w,h];
}
function jpegDimensions(raw:Uint8Array):[number,number]{
 if(raw.length>1_048_576||raw[0]!==255||raw[1]!==216)throw fail();
 let at=2,dimensions:[number,number]|undefined,scanned=false,entropy=false;
 while(at<raw.length){
  if(entropy){while(at<raw.length&&raw[at]!==255)at++}
  if(raw[at++]!==255)throw fail();while(raw[at]===255)at++;
  if(at>=raw.length)throw fail();const marker=raw[at++];
  if(entropy&&(marker===0||(marker>=208&&marker<=215)))continue;
  entropy=false;
  if(marker===217){if(scanned&&at===raw.length&&dimensions)return dimensions;throw fail()}
  if(marker===0||marker===1||(marker>=208&&marker<=216)||[220,222,223,225].includes(marker)||at+2>raw.length)throw fail();
  const n=raw[at]*256+raw[at+1],end=at+n;if(n<2||end>raw.length)throw fail();const data=raw.subarray(at+2,end);
  if(marker===226&&data[0]===77&&data[1]===80&&data[2]===70&&data[3]===0)throw fail();
  if(marker>=192&&marker<=207&&![192,194,196].includes(marker))throw fail();
  if(marker===192||marker===194){
   if(dimensions||data.length<6||data[0]!==8||![1,3].includes(data[5])||data.length!==6+3*data[5])throw fail();
   const h=data[1]*256+data[2],w=data[3]*256+data[4];if(!w||!h||w>2048||h>2048||w*h>4_000_000)throw fail();dimensions=[w,h];
  }
  if(marker===218){if(!dimensions||!data.length||data[0]<1||data[0]>3||data.length!==4+2*data[0])throw fail();scanned=true;entropy=true}
  at=end;
 }
 throw fail();
}
export async function validateImage(raw:Uint8Array,value:unknown,reviewed:boolean):Promise<ImageExtraction>{
 const x=value as ImageExtraction,img=x?.image_ocr;
 const [w,h]=imageDimensions(raw,x?.format);
 if(isEmptyImage(x)){
  if(!keys(x,['format','parser_version','text','text_sha256','paragraphs','pages','image_ocr'])||x.parser_version!==(x.format==='png'?PNG_EMPTY_VERSION:JPEG_EMPTY_VERSION)||!img||!keys(img,['candidate_id','width','height','language','reviewed','words','processing'])||!/^[0-9a-f]{32}$/.test(img.candidate_id)||img.width!==w||img.height!==h||!['zh-Hans-CN','en-US'].includes(img.language)||img.reviewed!==reviewed||!Array.isArray(img.words)||img.words.length||x.text!==''||x.text_sha256!==await sha256(new Uint8Array())||!Array.isArray(x.paragraphs)||x.paragraphs.length||(x.pages!==undefined&&(!Array.isArray(x.pages)||x.pages.length)))throw fail();
  const p=img.processing;if(p!==undefined){if(!p||!keys(p,['rotation_quarters','scale_divisor','processed_width','processed_height','processed_bounds'])||!Array.isArray(p.processed_bounds)||p.processed_bounds.length)throw fail();const [pw,ph]=processedDimensions(w,h,p.rotation_quarters,p.scale_divisor);if(p.processed_width!==pw||p.processed_height!==ph)throw fail()}
  return structuredClone(x);
 }
 if(img?.orientation!==undefined)return validateOrientation(raw,x,reviewed);
 const version=img?.processing===undefined?(x.format==='png'?IMAGE_OCR_VERSION:JPEG_OCR_VERSION):img.processing?.rectification!==undefined?(x.format==='png'?PNG_RECTIFICATION_VERSION:JPEG_RECTIFICATION_VERSION):img.processing?.crop_bounds!==undefined?(x.format==='png'?PNG_CROP_VERSION:JPEG_CROP_VERSION):(x.format==='png'?PNG_TRANSFORM_VERSION:JPEG_TRANSFORM_VERSION);
 if(!x||!keys(x,['format','parser_version','text','text_sha256','paragraphs','pages','image_ocr'])||x.parser_version!==version||!img||!keys(img,['candidate_id','width','height','language','reviewed','words','processing'])||!/^[0-9a-f]{32}$/.test(img.candidate_id)||img.width!==w||img.height!==h||!['zh-Hans-CN','en-US'].includes(img.language)||img.reviewed!==reviewed||!Array.isArray(img.words)||!img.words.length||img.words.length>4096||typeof x.text!=='string'||!x.text.trim()||x.text.includes('\0')||!Array.isArray(x.paragraphs)||!x.paragraphs.length||x.paragraphs.length>1000||(x.pages!==undefined&&(!Array.isArray(x.pages)||x.pages.length)))throw fail();
 const processing=img.processing;
 if(processing!==undefined){
  if(!processing||!keys(processing,['rotation_quarters','scale_divisor','crop_bounds','rectification','processed_width','processed_height','processed_bounds'])||!Array.isArray(processing.processed_bounds)||processing.processed_bounds.length!==img.words.length)throw fail();
  img.words.forEach((word,i)=>{const original=inverseImageBounds(w,h,processing,processing.processed_bounds[i]);if(!Array.isArray(word?.bounds)||word.bounds.length!==4||original.some((n,j)=>n!==word.bounds[j]))throw fail()});
 }
 const bytes=new TextEncoder().encode(x.text);if(bytes.length>200_000||await sha256(bytes)!==x.text_sha256)throw fail();
 const boundary=(n:number)=>Number.isSafeInteger(n)&&n>=0&&(n===bytes.length||(n<bytes.length&&(bytes[n]&0xc0)!==0x80));
 let end=0;
 for(const [i,p] of x.paragraphs.entries()){
  if(!p||!keys(p,['number','byte_start','byte_end'])||p.number!==i+1||p.byte_start!==end+Number(i>0)||p.byte_end<=p.byte_start||!boundary(p.byte_start)||!boundary(p.byte_end)||(i>0&&bytes[end]!==10))throw fail();
  const words=img.words.filter(word=>word?.line===p.number);if(!words.length)throw fail();
  for(const word of words){if(!keys(word,['line','text','bounds'])||typeof word.text!=='string'||!word.text.trim()||/[\0\n\r]/.test(word.text)||!Array.isArray(word.bounds)||word.bounds.length!==4||word.bounds.some(n=>!Number.isSafeInteger(n)||n<0))throw fail();const [l,t,r,b]=word.bounds;if(l>=r||t>=b||r>w||b>h)throw fail()}
  if(words.map(word=>word.text).join(' ')!==new TextDecoder().decode(bytes.slice(p.byte_start,p.byte_end)))throw fail();end=p.byte_end;
 }
 if(end!==bytes.length||img.words.some(word=>!Number.isSafeInteger(word?.line)||word.line<1||word.line>x.paragraphs.length))throw fail();return structuredClone(x);
}
