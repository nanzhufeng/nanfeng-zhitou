import {sha256} from './researchDocx';
import {extractOriginalArchive,archiveMatches,type ArchiveExtraction} from './researchArchiveRead';
import {validateImage,imageDimensions,processedDimensions,cropRectangle,isEmptyImage,type ImageRecognizer,type ImageProcessingOptions} from './researchImage';
import {validateRectification,sameRectification} from './researchImageRectification';
import {validatePdfScan,validatePdfCropRequest,PDF_SCAN_VERSION,PDF_SCAN_AUTO_VERSION,PDF_SCAN_CROP_VERSION,PDF_SCAN_RECTIFICATION_VERSION,type PdfScanRecognizer,type PdfPageCrop} from './researchPdfScan';
export type OriginalInput={sourceKind:'url'|'archive';source:string;publishedUtc:string;text:string;archive?:{document:number[];extraction:ArchiveExtraction}};
export type AccountOriginalScope={owner:string;platform:string;account_reference:string;profile_id:string};
export type OriginalScope={owner:string;catalog:string;entity:string};
export type DocumentScope=OriginalScope|AccountOriginalScope;
export async function readOriginalImagePreview(file:Pick<File,'name'|'size'|'arrayBuffer'>){
 if(!/\.(png|jpe?g)$/i.test(file.name)||/[\u0000-\u001f\u007f-\u009f]/.test(file.name)||file.size<1||file.size>1_048_576)throw new Error('透视预览只接收1MiB内的PNG/JPEG原件。');
 const raw=new Uint8Array(await file.arrayBuffer());if(raw.length!==file.size)throw new Error('原图读取不完整。');
 const format=/\.png$/i.test(file.name)?'png' as const:'jpeg' as const,[width,height]=imageDimensions(raw,format),source=`本地文件 ${file.name} · SHA-256 ${await sha256(raw)}`;
 if(new TextEncoder().encode(source).length>2048)throw new Error('文件名过长。');return {document:Array.from(raw),name:file.name,format,width,height,source};
}
export async function readOriginalFile(file:Pick<File,'name'|'size'|'arrayBuffer'>,image?:{recognize:ImageRecognizer;scope:DocumentScope;language:string;processing?:ImageProcessingOptions;automatic?:boolean},scan?:{recognize:PdfScanRecognizer;scope:DocumentScope;language:string;processing:ImageProcessingOptions;automatic?:boolean;cropPages?:PdfPageCrop[]}){
 if(/\.(png|jpe?g)$/i.test(file.name)){
  if(!image)throw new Error('图像OCR需要当前身份的本地研究入口。');
  if(/[\u0000-\u001f\u007f-\u009f]/.test(file.name)||file.size<1||file.size>1_048_576)throw new Error('图像原件为空、文件名无效或超过1MiB。');
  const bytes=new Uint8Array(await file.arrayBuffer());if(bytes.length!==file.size)throw new Error('图像原件读取不完整。');
  const format=/\.png$/i.test(file.name)?'png':'jpeg';const [w,h]=imageDimensions(bytes,format);
  if(image.processing){const p=image.processing;if(p.rectification!==undefined){validateRectification(w,h,p.rectification);if(p.crop_bounds!==undefined||image.automatic)throw new Error('透视不能混用旧裁切或四方向试读。');processedDimensions(p.rectification.width,p.rectification.height,p.rotation_quarters,p.scale_divisor);}else{const [l,t,r,b]=cropRectangle(w,h,p.crop_bounds);processedDimensions(r-l,b-t,p.rotation_quarters,p.scale_divisor);if(image.automatic&&p.crop_bounds!==undefined)throw new Error('裁切版本不能混用旧四方向试读。');}}
  const extraction=await validateImage(bytes,await image.recognize(bytes,image.scope,image.language,image.processing,image.automatic),false);
  const actual=extraction.image_ocr.processing;
  if(extraction.image_ocr.language!==image.language||Boolean(extraction.image_ocr.orientation)!==Boolean(image.automatic)||(!image.automatic&&(Boolean(actual)!==Boolean(image.processing)||(actual&&image.processing&&(actual.rotation_quarters!==image.processing.rotation_quarters||actual.scale_divisor!==image.processing.scale_divisor||JSON.stringify(actual.crop_bounds)!==JSON.stringify(image.processing.crop_bounds)||!sameRectification(actual.rectification,image.processing.rectification)))))||(image.automatic&&extraction.image_ocr.orientation!.trials.some(t=>t.extraction?.image_ocr.processing?.scale_divisor!==(image.processing?.scale_divisor??1)&&t.extraction!==null)))throw new Error('实际OCR处理与所选透视、增强、裁切、方向、缩小或语言不符。');
  if(extraction.format!==format)throw new Error('识别格式与所选原件不符。');
  const source=`本地文件 ${file.name} · SHA-256 ${await sha256(bytes)}`;if(new TextEncoder().encode(source).length>2048)throw new Error('文件名过长。');
  return {source,text:extraction.text,archive:{document:Array.from(bytes),extraction}};
 }
 if(!/\.(docx|pdf)$/i.test(file.name))return readOriginalTextFile(file);
 if(scan?.processing.crop_bounds!==undefined||scan?.processing.rectification!==undefined)throw new Error('当前扫描PDF版本不接收单图裁切或透视选项。');
 if(/[\u0000-\u001f\u007f-\u009f]/.test(file.name)||file.size<1||file.size>1_048_576)throw new Error('原件不能为空、文件名含控制字符或超过1MiB。');
 const bytes=new Uint8Array(await file.arrayBuffer());if(bytes.length!==file.size)throw new Error('原件读取不完整。');
 if(scan?.cropPages){validatePdfCropRequest(scan.cropPages);if(scan.automatic||scan.processing.rotation_quarters!==0||scan.processing.scale_divisor!==1)throw new Error('逐页裁切参数存在歧义。');}
 const extraction=scan&&/\.pdf$/i.test(file.name)?await validatePdfScan(bytes,await scan.recognize(bytes,scan.scope,scan.language,scan.processing,scan.automatic,scan.cropPages),false):await extractOriginalArchive(bytes,/\.pdf$/i.test(file.name)?'pdf':'docx'),source=`本地文件 ${file.name} · SHA-256 ${await sha256(bytes)}`;
 if(scan?.cropPages)validatePdfCropRequest(scan.cropPages,extraction as import('./researchPdfScan').PdfScanExtraction);
 if(scan&&!scan.cropPages&&extraction.parser_version!==(scan.automatic?PDF_SCAN_AUTO_VERSION:PDF_SCAN_VERSION))throw new Error('扫描返回版本与请求不符。');
 if('pdf_scan' in extraction&&scan&&(extraction.pdf_scan.language!==scan.language||extraction.pdf_scan.processing.rotation_quarters!==scan.processing.rotation_quarters||extraction.pdf_scan.processing.scale_divisor!==scan.processing.scale_divisor||(extraction.parser_version===PDF_SCAN_AUTO_VERSION)!==Boolean(scan.automatic)))throw new Error('实际扫描选项与本人选择不符。');
 if(new TextEncoder().encode(source).length>2048)throw new Error('文件名过长。');
 return {source,text:extraction.text,archive:{document:Array.from(bytes),extraction}};
}
export async function readOriginalTextFile(file:Pick<File,'name'|'size'|'arrayBuffer'>):Promise<{source:string;text:string}>{
 if(!/\.(txt|md)$/i.test(file.name)||/[\u0000-\u001f\u007f-\u009f]/.test(file.name))throw new Error('只接收本地 .txt 或 .md UTF-8 原报告。');
 if(file.size<1||file.size>1_048_576)throw new Error('原报告文件不能为空或超过1MiB。');
 const bytes=new Uint8Array(await file.arrayBuffer());
 if(bytes.length!==file.size||bytes.length>1_048_576)throw new Error('文件读取不完整或超过1MiB，请重新选择。');
 let text:string;try{text=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes);}catch{throw new Error('文件不是有效的UTF-8文本；请先转换编码并核对原文。');}
 const reconstructed=new TextEncoder().encode(text);
 if(!text.trim()||reconstructed.length!==bytes.length||!reconstructed.every((value,index)=>value===bytes[index]))throw new Error('文件无法按原字节无损保存；请核对文本编码。');
 const digest=await crypto.subtle.digest('SHA-256',bytes);
 const hash=Array.from(new Uint8Array(digest),b=>b.toString(16).padStart(2,'0')).join('');
 const source=`本地文件 ${file.name} · SHA-256 ${hash}`;
 if(new TextEncoder().encode(source).length>2048)throw new Error('文件名过长，无法安全保存来源标识。');
 return {source,text};
}
export async function prepareOriginalDraft(input:OriginalInput,scope:DocumentScope,id:string,now:number):Promise<Record<string,unknown>>{
 const identifiers='account_reference' in scope?[id,scope.owner,scope.account_reference,scope.profile_id]:[id,scope.owner,scope.catalog,scope.entity];
 if(!identifiers.every(v=>/^[0-9a-f]{32}$/.test(v)))throw new Error('请先读取有效的原件身份与归属范围。');
 if('account_reference' in scope&&(input.sourceKind!=='archive'||!['southern','ccb','huaan','invesco_great_wall','gf'].includes(scope.platform)))throw new Error('账户原件仅支持当前平台的本地档案。');
 if(!Number.isSafeInteger(now)||now<0||now>253402300799999)throw new Error('采集时点无效。');
 if(!/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(input.publishedUtc))throw new Error('请填写完整UTC发布时间。');
 const published=Date.parse(input.publishedUtc+':00.000Z');
 if(!Number.isFinite(published)||published<0||published>now||new Date(published).toISOString().slice(0,16)!==input.publishedUtc)throw new Error('发布时间无效或晚于当前采集时点。');
 const encoder=new TextEncoder(),source=input.source.trim();
 if(!source||encoder.encode(source).length>2048||/[\u0000-\u001f\u007f-\u009f]/.test(source))throw new Error('来源不能为空、含控制字符或超过2048字节。');
 if(input.sourceKind==='url'){
  let url:URL;try{url=new URL(source);}catch{throw new Error('请提供完整HTTP或HTTPS原始来源网址。');}
  if(!/^https?:\/\//.test(source)||!['http:','https:'].includes(url.protocol)||!url.hostname||url.username||url.password||/\s/.test(source))throw new Error('来源网址只允许无账号密码的HTTP或HTTPS地址。');
 }else if(input.sourceKind!=='archive')throw new Error('来源类型无效。');
 let document=encoder.encode(input.text);
 let archive_extraction:ArchiveExtraction|undefined;
 if(input.archive){
  if(input.sourceKind!=='archive'||input.archive.extraction.text!==input.text)throw new Error('原件及提取正文不可手工改写；请重新选择文件。');
  const raw=input.archive.document;if(!Array.isArray(raw)||!raw.length||raw.length>1_048_576||!raw.every(b=>Number.isInteger(b)&&b>=0&&b<=255))throw new Error('原件字节无效。');
  document=Uint8Array.from(raw);
  if(input.archive.extraction.parser_version===PDF_SCAN_VERSION||input.archive.extraction.parser_version===PDF_SCAN_AUTO_VERSION||input.archive.extraction.parser_version===PDF_SCAN_CROP_VERSION||input.archive.extraction.parser_version===PDF_SCAN_RECTIFICATION_VERSION)archive_extraction=await validatePdfScan(document,input.archive.extraction,true);
  else if(input.archive.extraction.format==='png'||input.archive.extraction.format==='jpeg')archive_extraction=await validateImage(document,input.archive.extraction,true);
  else {
   archive_extraction=await extractOriginalArchive(document,input.archive.extraction.format,input.archive.extraction.parser_version);
   if(!archiveMatches(input.archive.extraction,archive_extraction))throw new Error('提取结果与原件不一致。');
  }
 }
 if((!input.text.trim()&&!isEmptyImage(archive_extraction)&&archive_extraction?.parser_version!==PDF_SCAN_VERSION&&archive_extraction?.parser_version!==PDF_SCAN_AUTO_VERSION&&archive_extraction?.parser_version!==PDF_SCAN_CROP_VERSION&&archive_extraction?.parser_version!==PDF_SCAN_RECTIFICATION_VERSION)||document.length>1_048_576)throw new Error('正文不能为空或超过1MiB；扫描完成零行可保留原件。');
 if(!input.archive&&new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(document)!==input.text)throw new Error('正文含无法无损保存的字符，请核对输入。');
 const digest=await crypto.subtle.digest('SHA-256',document);
 return {kind:'original',fact:{id,scope:{...scope},canonical_source:{[input.sourceKind]:source},published_ms:published,collected_ms:now,document:Array.from(document),document_sha256:Array.from(new Uint8Array(digest),b=>b.toString(16).padStart(2,'0')).join(''),...(archive_extraction?{archive_extraction}:{})}};
}
