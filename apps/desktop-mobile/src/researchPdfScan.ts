import {createContext} from 'react';
import {sha256} from './researchDocx';
import {imageDimensions,processedDimensions,cropRectangle,inverseImageBounds,validateImage,type ImageExtraction,type ImageProcessingOptions} from './researchImage';
import type {DocumentScope as OriginalScope} from './researchOriginalDraft';
import {validateRectification,sameRectification,type ImageRectification} from './researchImageRectification';
import {PNG_RECTIFICATION_VERSION} from './researchImage';
export const PDF_SCAN_VERSION='windows-pdf-scan-archive-v1' as const;
export const PDF_SCAN_AUTO_VERSION='windows-pdf-scan-orientation-v2' as const;
export const PDF_SCAN_CROP_VERSION='windows-pdf-scan-crop-v3' as const;
export const PDF_SCAN_RECTIFICATION_VERSION='windows-pdf-scan-rectification-v4' as const;
export const PDF_SCAN_PREVIEW_VERSION='windows-pdf-scan-preview-v1' as const;
type Box=[number,number,number,number];
export type PdfPageCrop={number:number;crop_bounds:Box;rotation_quarters:number;scale_divisor:number};
export type PdfPageRectification={number:number;rectification:ImageRectification;rotation_quarters:number;scale_divisor:number};
export type PdfScanPage={number:number;crop_box_millipoints:Box;rotation_quarters:number;kind:'text_layer'|'blank'|'scan_preview'|'ocr_text'|'ocr_complete_empty'|'orientation_pending';text:string;render_png:number[];render_sha256:string;render_width:number;render_height:number;processed_width:number;processed_height:number;crop_processing?:PdfPageCrop;rectification_processing?:PdfPageRectification;extraction:ImageExtraction|null;pdf_bounds:Box[]};
export type PdfScanExtraction={format:'pdf';parser_version:typeof PDF_SCAN_VERSION|typeof PDF_SCAN_AUTO_VERSION|typeof PDF_SCAN_CROP_VERSION|typeof PDF_SCAN_RECTIFICATION_VERSION|typeof PDF_SCAN_PREVIEW_VERSION;text:string;text_sha256:string;paragraphs:[];pages:{number:number;byte_start:number;byte_end:number}[];pdf_scan:{candidate_id:string;original_sha256:string;plan_version:string;worker_version:string;language:string;processing:ImageProcessingOptions;reviewed:boolean;pages:PdfScanPage[]}};
export type PdfScanRecognizer=(raw:Uint8Array,scope:OriginalScope,language:string,processing:ImageProcessingOptions,automatic?:boolean,cropPages?:PdfPageCrop[],preview?:boolean,rectificationPages?:PdfPageRectification[])=>Promise<PdfScanExtraction>;
export const ResearchPdfScanContext=createContext<PdfScanRecognizer|null>(null);
export const ResearchPdfChooseContext=createContext<((raw:Uint8Array,scope:OriginalScope,candidate:string,page:number,rotation:number)=>Promise<PdfScanExtraction>)|null>(null);
const fail=()=>new Error('扫描PDF原件、冻结版本、页码、文字或三套坐标不完整；未生成部分候选。');
const exact=(x:unknown,names:string[])=>Boolean(x&&typeof x==='object'&&!Array.isArray(x)&&Object.keys(x).every(k=>names.includes(k)));
export function validatePdfRectificationRequest(pages:PdfPageRectification[],result?:PdfScanExtraction):void{
 if(!Array.isArray(pages)||!pages.length||pages.length>64)throw fail();let previous=0;
 for(const p of pages){if(!exact(p,['number','rectification','rotation_quarters','scale_divisor'])||!Number.isSafeInteger(p.number)||p.number<=previous||p.number>64||!Array.isArray(p.rectification?.corners)||p.rectification.corners.length!==4||p.rectification.corners.some(c=>!Array.isArray(c)||c.length!==2))throw fail();previous=p.number;validateRectification(Math.max(1,...p.rectification.corners.map(c=>c[0])),Math.max(1,...p.rectification.corners.map(c=>c[1])),p.rectification);processedDimensions(p.rectification.width,p.rectification.height,p.rotation_quarters,p.scale_divisor);}
 if(result){const scan=result.pdf_scan.pages.filter(p=>p.render_png.length);if(scan.length!==pages.length||![PDF_SCAN_PREVIEW_VERSION,PDF_SCAN_RECTIFICATION_VERSION].includes(result.parser_version as typeof PDF_SCAN_PREVIEW_VERSION))throw fail();scan.forEach((p,i)=>{const c=pages[i];if(p.number!==c.number)throw fail();validateRectification(p.render_width,p.render_height,c.rectification);if(result.parser_version===PDF_SCAN_RECTIFICATION_VERSION){const saved=p.rectification_processing;if(!saved||saved.number!==c.number||saved.rotation_quarters!==c.rotation_quarters||saved.scale_divisor!==c.scale_divisor||!sameRectification(saved.rectification,c.rectification))throw fail();}});}
}
export function validatePdfCropRequest(crops:PdfPageCrop[],result?:PdfScanExtraction):void{
 if(!Array.isArray(crops)||!crops.length||crops.length>64)throw fail();let previous=0;
 for(const c of crops){if(!exact(c,['number','crop_bounds','rotation_quarters','scale_divisor'])||!Number.isSafeInteger(c.number)||c.number<=previous||c.number>64)throw fail();previous=c.number;const [l,t,r,b]=cropRectangle(2048,2048,c.crop_bounds);processedDimensions(r-l,b-t,c.rotation_quarters,c.scale_divisor);}
 if(result){const scan=result.pdf_scan.pages.filter(p=>p.render_png.length);if(result.parser_version!==PDF_SCAN_CROP_VERSION||scan.length!==crops.length)throw fail();scan.forEach((p,i)=>{const c=crops[i],saved=p.crop_processing;if(!saved||p.number!==c.number||saved.number!==c.number||saved.rotation_quarters!==c.rotation_quarters||saved.scale_divisor!==c.scale_divisor||saved.crop_bounds.some((n,j)=>n!==c.crop_bounds[j]))throw fail()});}
}
export function pdfRenderDimensions(crop:Box,q:number):[number,number]{
 if(!Array.isArray(crop)||crop.length!==4||crop.some(n=>!Number.isSafeInteger(n)||Math.abs(n)>10_000_000)||!Number.isSafeInteger(q)||q<0||q>3)throw fail();
 const [l,b,r,t]=crop;if(l>=r||b>=t)throw fail();let w=r-l,h=t-b;if(q%2)[w,h]=[h,w];const longest=Math.max(w,h),scale=(n:number)=>Math.max(1,Math.floor(longest<=1_024_000?n*2/1000:n*2048/longest));const result:[number,number]=[scale(w),scale(h)];if(result[0]*result[1]>4_000_000)throw fail();return result;
}
export function inversePdfBounds(crop:Box,q:number,render:[number,number],bounds:Box):Box{
 const expected=pdfRenderDimensions(crop,q);if(expected.some((n,i)=>n!==render[i])||!Array.isArray(bounds)||bounds.length!==4||bounds.some(n=>!Number.isSafeInteger(n)||n<0))throw fail();
 const [x,y,right,top]=crop,w=right-x,h=top-y,[dw,dh]=q%2?[h,w]:[w,h];let [l,t,r,b]=bounds;if(l>=r||t>=b||r>render[0]||b>render[1])throw fail();
 [l,t,r,b]=[Math.floor(l*dw/render[0]),Math.floor(t*dh/render[1]),Math.ceil(r*dw/render[0]),Math.ceil(b*dh/render[1])];
 switch(q){case 0:return [x+l,y+h-b,x+r,y+h-t];case 1:return [x+t,y+l,x+b,y+r];case 2:return [x+w-r,y+t,x+w-l,y+b];case 3:return [x+w-b,y+h-r,x+w-t,y+h-l];default:throw fail()}
}
export async function validatePdfScan(raw:Uint8Array,value:unknown,reviewed:boolean):Promise<PdfScanExtraction>{
 const x=value as PdfScanExtraction,s=x?.pdf_scan;
 if(x?.parser_version===PDF_SCAN_PREVIEW_VERSION){
  if(reviewed||s?.reviewed)throw fail();
  // Reuse full immutable envelope validation: preview scan pages become successful
  // empty full-image pages only in a validation copy, never in the returned snapshot.
  const check=structuredClone(x);check.parser_version=PDF_SCAN_VERSION;check.pdf_scan.worker_version='windows-pdf-scan-worker-v1';
  if(check.pdf_scan.processing.rotation_quarters!==0||check.pdf_scan.processing.scale_divisor!==1)throw fail();
  for(const p of check.pdf_scan.pages){if(!['scan_preview','text_layer','blank'].includes(p.kind)||p.extraction!==null||p.pdf_bounds.length||p.crop_processing!==undefined||p.rectification_processing!==undefined)throw fail();if(p.kind==='scan_preview'){if(p.processed_width!==0||p.processed_height!==0)throw fail();p.kind='ocr_complete_empty';p.processed_width=p.render_width;p.processed_height=p.render_height;}}
  if(s.worker_version!=='windows-pdf-scan-preview-worker-v1')throw fail();await validatePdfScan(raw,check,false);return structuredClone(x);
 }
 const auto=x?.parser_version===PDF_SCAN_AUTO_VERSION;
 const cropped=x?.parser_version===PDF_SCAN_CROP_VERSION;
 const rectified=x?.parser_version===PDF_SCAN_RECTIFICATION_VERSION;
 if(!raw.length||raw.length>1_048_576||!/^%PDF-(1\.|2\.)/.test(new TextDecoder().decode(raw.slice(0,8)))||!exact(x,['format','parser_version','text','text_sha256','paragraphs','pages','pdf_scan'])||x.format!=='pdf'||(!auto&&!cropped&&!rectified&&x.parser_version!==PDF_SCAN_VERSION)||!exact(s,['candidate_id','original_sha256','plan_version','worker_version','language','processing','reviewed','pages'])||!/^[0-9a-f]{32}$/.test(s.candidate_id)||await sha256(raw)!==s.original_sha256||s.plan_version!=='pdfjs-6.3.289-scan-plan-v1'||s.worker_version!==(rectified?'windows-pdf-scan-rectification-worker-v4':cropped?'windows-pdf-scan-crop-worker-v3':auto?'windows-pdf-scan-orientation-worker-v2':'windows-pdf-scan-worker-v1')||!['zh-Hans-CN','en-US'].includes(s.language)||s.reviewed!==reviewed||!exact(s.processing,['rotation_quarters','scale_divisor'])||(auto&&s.processing.rotation_quarters!==0)||((cropped||rectified)&&(s.processing.rotation_quarters!==0||s.processing.scale_divisor!==1))||typeof x.text!=='string'||x.text.includes('\0')||!Array.isArray(x.paragraphs)||x.paragraphs.length||!Array.isArray(s.pages)||!s.pages.length||s.pages.length>64||!Array.isArray(x.pages)||x.pages.length!==s.pages.length)throw fail();
 processedDimensions(1,1,s.processing.rotation_quarters,s.processing.scale_divisor);
 const encoded=new TextEncoder().encode(x.text);if(encoded.length>200_000||await sha256(encoded)!==x.text_sha256)throw fail();
 let end=0,totalPng=0;
 for(const [i,p] of s.pages.entries()){
  const pos=x.pages[i];if(!exact(p,['number','crop_box_millipoints','rotation_quarters','kind','text','render_png','render_sha256','render_width','render_height','processed_width','processed_height','extraction','pdf_bounds','crop_processing','rectification_processing'])||(!cropped&&p.crop_processing!==undefined)||(!rectified&&p.rectification_processing!==undefined)||p.number!==i+1||typeof p.text!=='string'||!exact(pos,['number','byte_start','byte_end'])||pos.number!==p.number||pos.byte_start!==end+Number(i>0)||pos.byte_end!==pos.byte_start+new TextEncoder().encode(p.text).length||(i>0&&encoded[end]!==10)||new TextDecoder('utf-8',{fatal:true}).decode(encoded.slice(pos.byte_start,pos.byte_end))!==p.text||!Array.isArray(p.render_png)||!Array.isArray(p.pdf_bounds))throw fail();end=pos.byte_end;
  const expected=pdfRenderDimensions(p.crop_box_millipoints,p.rotation_quarters);
  if(rectified&&['ocr_text','ocr_complete_empty'].includes(p.kind)){
   const c=p.rectification_processing;if(!c||!exact(c,['number','rectification','rotation_quarters','scale_divisor'])||c.number!==p.number)throw fail();validateRectification(p.render_width,p.render_height,c.rectification);
   if(p.render_png.some(n=>!Number.isInteger(n)||n<0||n>255)||(totalPng+=p.render_png.length)>524288)throw fail();const png=Uint8Array.from(p.render_png),actual=imageDimensions(png,'png'),processed=processedDimensions(c.rectification.width,c.rectification.height,c.rotation_quarters,c.scale_divisor);
   if(expected[0]!==p.render_width||expected[1]!==p.render_height||actual[0]!==p.render_width||actual[1]!==p.render_height||processed[0]!==p.processed_width||processed[1]!==p.processed_height||await sha256(png)!==p.render_sha256)throw fail();
   if(p.kind==='ocr_complete_empty'){if(p.text!==''||p.extraction!==null||p.pdf_bounds.length)throw fail();}
   else{const e=await validateImage(png,p.extraction,false),img=e.image_ocr,processing=img.processing;if(e.parser_version!==PNG_RECTIFICATION_VERSION||img.orientation||img.reviewed||e.text!==p.text||!processing||processing.crop_bounds!==undefined||!sameRectification(processing.rectification,c.rectification)||img.candidate_id!==s.candidate_id||img.language!==s.language||processing.rotation_quarters!==c.rotation_quarters||processing.scale_divisor!==c.scale_divisor||processing.processed_width!==p.processed_width||processing.processed_height!==p.processed_height||p.pdf_bounds.length!==img.words.length)throw fail();img.words.forEach((word,j)=>{const rendering=inverseImageBounds(p.render_width,p.render_height,processing,processing.processed_bounds[j]),pdf=inversePdfBounds(p.crop_box_millipoints,p.rotation_quarters,[p.render_width,p.render_height],rendering);if(!Array.isArray(p.pdf_bounds[j])||p.pdf_bounds[j].length!==4||pdf.some((n,k)=>n!==p.pdf_bounds[j][k])||rendering.some((n,k)=>n!==word.bounds[k]))throw fail();});}
  }else if(auto&&['ocr_text','ocr_complete_empty','orientation_pending'].includes(p.kind)){
   if(p.render_png.some(n=>!Number.isInteger(n)||n<0||n>255)||(totalPng+=p.render_png.length)>524288)throw fail();
   const png=Uint8Array.from(p.render_png),actual=imageDimensions(png,'png'),e=await validateImage(png,p.extraction,false),img=e.image_ocr,o=img.orientation;
   if(!o||e.parser_version!=='windows-media-ocr-png-orientation-v3'||img.candidate_id!==s.candidate_id||img.language!==s.language||o.scale_divisor!==s.processing.scale_divisor||expected[0]!==p.render_width||expected[1]!==p.render_height||actual[0]!==p.render_width||actual[1]!==p.render_height||await sha256(png)!==p.render_sha256)throw fail();
   if(o.selected_rotation===null){
    const empty=o.trials.every(t=>t.outcome==='empty');if(p.kind!==(empty?'ocr_complete_empty':'orientation_pending')||(s.reviewed&&!empty)||p.text!==''||p.pdf_bounds.length||p.processed_width!==0||p.processed_height!==0)throw fail();
   }else{
    const processing=img.processing;if(p.kind!=='ocr_text'||!o.selection_confirmed||!processing||e.text!==p.text||p.processed_width!==processing.processed_width||p.processed_height!==processing.processed_height||p.pdf_bounds.length!==img.words.length)throw fail();
    img.words.forEach((w,j)=>{const render=inverseImageBounds(p.render_width,p.render_height,processing,processing.processed_bounds[j]),pdf=inversePdfBounds(p.crop_box_millipoints,p.rotation_quarters,[p.render_width,p.render_height],render);if(render.some((n,k)=>n!==w.bounds[k])||!Array.isArray(p.pdf_bounds[j])||p.pdf_bounds[j].length!==4||pdf.some((n,k)=>n!==p.pdf_bounds[j][k]))throw fail()});
   }
  }else if(p.kind==='ocr_text'||p.kind==='ocr_complete_empty'){
   const c=p.crop_processing;if(cropped&&(!c||!exact(c,['number','crop_bounds','rotation_quarters','scale_divisor'])||c.number!==p.number))throw fail();
   const options=c??s.processing,[l,t,r,b]=cropRectangle(p.render_width,p.render_height,c?.crop_bounds);
   if(p.render_png.some(n=>!Number.isInteger(n)||n<0||n>255)||(totalPng+=p.render_png.length)>524288)throw fail();const png=Uint8Array.from(p.render_png),actual=imageDimensions(png,'png'),processed=processedDimensions(r-l,b-t,options.rotation_quarters,options.scale_divisor);
   if(expected[0]!==p.render_width||expected[1]!==p.render_height||actual[0]!==p.render_width||actual[1]!==p.render_height||processed[0]!==p.processed_width||processed[1]!==p.processed_height||await sha256(png)!==p.render_sha256)throw fail();
   if(p.kind==='ocr_complete_empty'){if(p.text!==''||p.extraction!==null||p.pdf_bounds.length)throw fail()}
   else{
    const e=await validateImage(png,p.extraction,false),img=e.image_ocr,processing=img.processing;
    if(img.orientation||e.text!==p.text||!processing||processing.rectification!==undefined||JSON.stringify(processing.crop_bounds)!==JSON.stringify(c?.crop_bounds)||img.candidate_id!==s.candidate_id||img.language!==s.language||processing.rotation_quarters!==options.rotation_quarters||processing.scale_divisor!==options.scale_divisor||p.pdf_bounds.length!==img.words.length)throw fail();
    img.words.forEach((word,j)=>{const rendering=inverseImageBounds(p.render_width,p.render_height,processing,processing.processed_bounds[j]),pdf=inversePdfBounds(p.crop_box_millipoints,p.rotation_quarters,[p.render_width,p.render_height],rendering);if(!Array.isArray(p.pdf_bounds[j])||p.pdf_bounds[j].length!==4||pdf.some((n,k)=>n!==p.pdf_bounds[j][k])||rendering.some((n,k)=>n!==word.bounds[k]))throw fail()});
   }
  }else if(!['text_layer','blank'].includes(p.kind)||p.crop_processing!==undefined||p.rectification_processing!==undefined||(p.kind==='text_layer')===!p.text.trim()||p.render_png.length||p.render_sha256!==''||p.render_width!==0||p.render_height!==0||p.processed_width!==0||p.processed_height!==0||p.extraction!==null||p.pdf_bounds.length)throw fail();
 }
 if(end!==encoded.length||(cropped&&!s.pages.some(p=>p.crop_processing))||(rectified&&!s.pages.some(p=>p.rectification_processing)))throw fail();return structuredClone(x);
}
