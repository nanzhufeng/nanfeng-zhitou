import {invoke,isTauri} from '@tauri-apps/api/core';
import {sha256} from './researchDocx';
export const PDF_TEXT_VERSION='pdfjs-6.3.289-text-layer-v1' as const;
export type PdfTextExtraction={format:'pdf';parser_version:typeof PDF_TEXT_VERSION;text:string;text_sha256:string;paragraphs:[];pages:{number:number;byte_start:number;byte_end:number}[]};
const pending=new Map<string,Promise<PdfTextExtraction>>();
let tail:Promise<void>=Promise.resolve();
const unavailable=()=>new Error('通用PDF文字层提取需要Windows程序；请在Windows端读取，或导入DOCX／文本原件。');
export async function extractPdfText(raw:Uint8Array):Promise<PdfTextExtraction>{
 if(!isTauri())throw unavailable();
 if(!raw.length||raw.length>1_048_576)throw new Error('PDF原件不能为空或超过1MiB。');
 raw=raw.slice();
 const key=await sha256(raw),existing=pending.get(key);
 if(existing)return structuredClone(await existing);
 if(pending.size>=4)throw new Error('PDF待核对文件过多，请等待当前文件完成后重新展开正文。');
 // Multiple views can open the same archive after a research refresh. Share only
 // an in-flight extraction; retain no result cache and keep the native single Job.
 const job=tail.then(()=>extractPdfOnce(raw));
 pending.set(key,job);tail=job.then(()=>undefined,()=>undefined);
 try{return structuredClone(await job)}finally{pending.delete(key)}
}
async function extractPdfOnce(raw:Uint8Array):Promise<PdfTextExtraction>{
 // Tauri is also present on Android, which does not register this command.
 // Ask the native build before transferring a potentially private document.
 const capabilities=await invoke<{platform?:string;ledger?:boolean}>('build_capabilities');
 if(capabilities?.platform!=='windows'||capabilities.ledger!==true)throw unavailable();
 const x=await invoke<PdfTextExtraction>('extract_pdf_text',{document:Array.from(raw)});
 const fail=()=>new Error('PDF提取正文、摘要或页定位无效；未生成候选。');
 if(x?.format!=='pdf'||x.parser_version!==PDF_TEXT_VERSION||typeof x.text!=='string'||!x.text.trim()||x.text.includes('\0')||!Array.isArray(x.paragraphs)||x.paragraphs.length||!Array.isArray(x.pages)||!x.pages.length||x.pages.length>64)throw fail();
 const bytes=new TextEncoder().encode(x.text);if(bytes.length>1_048_576||await sha256(bytes)!==x.text_sha256)throw fail();
 let end=0;
 const boundary=(offset:number)=>offset===bytes.length||(offset>=0&&offset<bytes.length&&(bytes[offset]&0xc0)!==0x80);
 for(const [i,p] of x.pages.entries()){
  if(p.number!==i+1||!Number.isSafeInteger(p.byte_start)||!Number.isSafeInteger(p.byte_end)||p.byte_start!==end+Number(i>0)||p.byte_end<p.byte_start||!boundary(p.byte_start)||!boundary(p.byte_end)||(i>0&&bytes[end]!==10))throw fail();end=p.byte_end;
 }
 if(end!==bytes.length)throw fail();return x;
}
