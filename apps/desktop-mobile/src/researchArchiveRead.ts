import {extractDocx,sha256,type DocxExtraction} from './researchDocx';
import {extractPdf,type PdfExtraction} from './researchPdf';
import {extractPdfText,PDF_TEXT_VERSION,type PdfTextExtraction} from './researchPdfNative';
import {validateImage,type ImageExtraction} from './researchImage';
import {validatePdfScan,PDF_SCAN_VERSION,PDF_SCAN_AUTO_VERSION,PDF_SCAN_CROP_VERSION,PDF_SCAN_RECTIFICATION_VERSION,type PdfScanExtraction} from './researchPdfScan';
export type ArchiveExtraction=DocxExtraction|PdfExtraction|PdfTextExtraction|ImageExtraction|PdfScanExtraction;
export async function extractOriginalArchive(raw:Uint8Array,format:unknown,version:unknown=undefined):Promise<ArchiveExtraction>{
 if(version!==undefined&&!((format==='docx'&&version==='docx-main-paragraphs-v1')||(format==='pdf'&&['pdf-basic-pages-v1',PDF_TEXT_VERSION].includes(String(version)))))throw new Error('归档提取版本不受支持，未展示正文。');
 if(format==='docx')return extractDocx(raw);
 if(format==='pdf')return version==='pdf-basic-pages-v1'?extractPdf(raw):extractPdfText(raw);
 throw new Error('归档提取格式不受支持。');
}
export function archiveMatches(saved:ArchiveExtraction|undefined,extracted:ArchiveExtraction){
 if(!saved||saved.format!==extracted.format||saved.parser_version!==extracted.parser_version||saved.text!==extracted.text||saved.text_sha256!==extracted.text_sha256)return false;
 const same=(a:{number:number;byte_start:number;byte_end:number}[]|undefined,b:{number:number;byte_start:number;byte_end:number}[])=>Array.isArray(a)&&a.length===b.length&&a.every((p,i)=>p?.number===b[i].number&&p.byte_start===b[i].byte_start&&p.byte_end===b[i].byte_end);
 if(extracted.format==='pdf')return saved.format==='pdf'&&same(saved.pages,extracted.pages)&&same(saved.paragraphs,[]);
 return same(saved.paragraphs,extracted.paragraphs)&&(!('pages' in saved)||same(saved.pages,[]));
}
export async function readResearchArchive(fact:Record<string,unknown>):Promise<ArchiveExtraction>{
 const raw=fact.document;
 if(!Array.isArray(raw)||!raw.length||raw.length>1_048_576||!raw.every(b=>Number.isInteger(b)&&b>=0&&b<=255))throw new Error('原件字节无效，未展示提取正文。');
 const bytes=Uint8Array.from(raw);
 if(await sha256(bytes)!==fact.document_sha256)throw new Error('原件摘要不一致，未展示提取正文。');
 const saved=fact.archive_extraction as ArchiveExtraction|undefined;
 if(!saved?.parser_version)throw new Error('归档提取版本缺失，未展示正文。');
 if(saved.parser_version===PDF_SCAN_VERSION||saved.parser_version===PDF_SCAN_AUTO_VERSION||saved.parser_version===PDF_SCAN_CROP_VERSION||saved.parser_version===PDF_SCAN_RECTIFICATION_VERSION)return validatePdfScan(bytes,saved,true);
 if(saved.format==='png'||saved.format==='jpeg'){
  // Frozen historical OCR remains readable without current engine/language availability.
  return validateImage(bytes,saved,true);
 }
 const extracted=await extractOriginalArchive(bytes,saved.format,saved.parser_version);
 if(!archiveMatches(saved,extracted))throw new Error('提取正文、版本或定位与原件不一致，未展示。');
 return extracted;
}
