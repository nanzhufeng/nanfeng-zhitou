// One document per process. The native parent owns process/memory/time and pipe limits.
import {createHash} from 'node:crypto';
import {join,resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const MAX=1_048_576,root=resolve(process.argv[2]);
// The stdout protocol never contains PDF.js warnings or source-derived diagnostics.
console.log=console.warn=console.info=console.error=()=>process.stderr.write('PDF parser diagnostic\n');
// These fixed local libraries/assets are selected by the parent, never by a PDF URL.
globalThis.fetch=()=>Promise.reject(new Error('Network is disabled in the PDF parser'));
let task;
try{
 const pieces=[];let inputLength=0;
 for await(const piece of process.stdin){inputLength+=piece.length;if(inputLength>MAX)throw Error('input limit');pieces.push(piece);}
 const data=new Uint8Array(Buffer.concat(pieces));if(!data.length)throw Error('empty input');const documentHash=createHash('sha256').update(data).digest('hex');
 const {getDocument,GlobalWorkerOptions,version}=await import(pathToFileURL(join(root,'legacy/build/pdf.mjs')).href);
 if(version!=='6.3.289')throw Error('unexpected parser version');
 GlobalWorkerOptions.workerSrc=pathToFileURL(join(root,'legacy/build/pdf.worker.mjs')).href;
 task=getDocument({data,cMapUrl:root.replaceAll('\\','/')+'/cmaps/',cMapPacked:true,useWorkerFetch:false,useSystemFonts:false,disableFontFace:true,useWasm:false,enableXfa:false,isEvalSupported:false,stopAtErrors:true,verbosity:0,disableAutoFetch:true,disableRange:true,disableStream:true});
 const doc=await task.promise;if(doc.numPages<1||doc.numPages>64)throw Error('page limit');
 if(await doc.getJSActions()||await doc.getAttachments())throw Error('active document or attachment');
 if(process.argv[3]==='--scan-plan-v1'){
  const pages=[];let totalBytes=0,totalItems=0;
  for(let number=1;number<=doc.numPages;number++){
   const page=await doc.getPage(number);if(await page.getJSActions()||page.userUnit!==1||![0,90,180,270].includes(page.rotate))throw Error('scan geometry unsupported');
   const crop=page.view.map(value=>{if(!Number.isFinite(value)||Math.abs(value)>10000)throw Error('geometry limit');const n=Math.round(value*1000);if(Math.abs(n/1000-value)>1e-8)throw Error('geometry precision');return n});
   if(crop.length!==4||crop[0]>=crop[2]||crop[1]>=crop[3])throw Error('crop invalid');
   const reader=page.streamTextContent({disableNormalization:true}).getReader();let text='';
   try{while(true){const next=await reader.read();if(next.done)break;for(const item of next.value.items){if(++totalItems>20000||typeof item.str!=='string'||/[\u0000\ufffd]/.test(item.str))throw Error('text invalid');text+=item.str+(item.hasEOL?'\n':'');if(Buffer.byteLength(text)>200000)throw Error('scan text limit');}}}finally{await reader.cancel();}
   text=text.replace(/\n+$/,'');totalBytes+=Buffer.byteLength(text);if(totalBytes>200000)throw Error('scan text limit');
   const kind=text.trim()?'text_layer':(await page.getOperatorList()).fnArray.length?'scan':'blank';
   pages.push({number,crop_box_millipoints:crop,rotation_quarters:page.rotate/90,kind,text});page.cleanup();
  }
  const output=JSON.stringify({version:'pdfjs-6.3.289-scan-plan-v1',document_sha256:documentHash,pages});if(Buffer.byteLength(output)>MAX+16384)throw Error('output limit');
  await task.destroy();task=undefined;process.stdout.write(output);
 }else{
 const parts=[],pages=[];let length=0,totalItems=0;
 for(let number=1;number<=doc.numPages;number++){
  const page=await doc.getPage(number);if(await page.getJSActions())throw Error('page action');
  const reader=page.streamTextContent({disableNormalization:true}).getReader();let text='',pageBytes=0;
  try{while(true){const next=await reader.read();if(next.done)break;for(const item of next.value.items){if(++totalItems>20000||typeof item.str!=='string'||/[\u0000\ufffd]/.test(item.str))throw Error('text limit or unmapped glyph');const fragment=item.str+(item.hasEOL?'\n':'');pageBytes+=Buffer.byteLength(fragment);if(pageBytes>MAX||length+pageBytes>MAX)throw Error('text limit');text+=fragment;}}}finally{await reader.cancel();}
  text=text.replace(/\n+$/,'');if(number>1)length++;const start=length;length+=Buffer.byteLength(text);if(length>MAX)throw Error('text limit');parts.push(text);pages.push({number,byte_start:start,byte_end:length});page.cleanup();
 }
 const text=parts.join('\n');if(!text.trim())throw Error('no text layer; OCR unknown');
 const result={format:'pdf',parser_version:'pdfjs-6.3.289-text-layer-v1',text,text_sha256:createHash('sha256').update(text).digest('hex'),paragraphs:[],pages};
 const output=JSON.stringify(result);if(Buffer.byteLength(output)>MAX+16384)throw Error('output limit');
 await task.destroy();task=undefined;process.stdout.write(output);
 }
}catch{
 // Neither document bytes nor library diagnostic strings cross the application error boundary.
 try{await task?.destroy();}catch{}
 process.exitCode=2;
}
