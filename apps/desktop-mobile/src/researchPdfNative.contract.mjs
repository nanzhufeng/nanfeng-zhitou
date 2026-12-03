import assert from 'node:assert/strict';
import {test} from 'node:test';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {resolve} from 'node:path';
import {createServer} from 'vite';
test('new PDF file candidate dispatches native text parser, preserves CJK raw/text/page facts and rejects tampering',async()=>{
 const repo=resolve('../..'),library=resolve(repo,'target/pdf-parser-package/library'),node=resolve(repo,'target/identity-service-package/node.exe'),worker=resolve(repo,'target/pdf-parser-package/src/worker.mjs');
 const raw=readFileSync(resolve(repo,'.runtime/pdf-general-fixtures/reportlab-cjk.pdf')),expected=JSON.parse(readFileSync(resolve(repo,'.runtime/pdf-general-fixtures/expected.json'))).cjk_pages;
 const parser=spawnSync(node,['--max-old-space-size=64','--disallow-code-generation-from-strings','--permission',`--allow-fs-read=${resolve(worker,'..')}`,`--allow-fs-read=${library}`,worker,library],{input:raw,encoding:'utf8',windowsHide:true,timeout:8000,maxBuffer:1_064_960,env:{SystemRoot:process.env.SystemRoot,NODE_DISABLE_COLORS:'1'}});
 assert.equal(parser.status,0);const result=JSON.parse(parser.stdout);assert.equal(result.text,expected.join('\n'));
 const priorWindow=globalThis.window,priorTauri=globalThis.isTauri;let response=result,calls=0;
 globalThis.isTauri=true;globalThis.window={__TAURI_INTERNALS__:{invoke:async(command,args)=>{if(command==='build_capabilities')return {platform:'windows',ledger:true};assert.equal(command,'extract_pdf_text');assert.deepEqual(args.document,[...raw]);calls++;return structuredClone(response);}}};
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts'),{readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
  const selected=await readOriginalFile(new File([raw],'合成中文.pdf'));assert.equal(selected.text,expected.join('\n'));
  const draft=await prepareOriginalDraft({...selected,sourceKind:'archive',publishedUtc:'2024-01-01T00:00'},{owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},'4'.repeat(32),1704153600000);
  assert.deepEqual(draft.fact.document,[...raw]);assert.equal(draft.fact.document_sha256,createHash('sha256').update(raw).digest('hex'));assert.deepEqual(await readResearchArchive(draft.fact),result);assert.equal(calls,3);
  const bad=structuredClone(draft.fact);bad.archive_extraction.parser_version='unknown';await assert.rejects(()=>readResearchArchive(bad));assert.equal(calls,3);
  const {prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts');
  const selectedText='利润与风险：仅作隔离测试。',start=result.text.indexOf(selectedText),end=start+selectedText.length;
  const input={title:'独立中文片段',author:'合成作者',kind:'author_opinion',start,end,locatorLabel:'中文第一页',applicableFromMs:1704067200000,applicableToMs:null,model:'',promptVersion:''};
  const evidence=await prepareEvidenceDraft(input,draft.fact,draft.fact.scope,'5'.repeat(32),1704153601000);
  assert.deepEqual(evidence.fact.document,[...Buffer.from(result.text)]);assert.equal(evidence.fact.document_sha256,result.text_sha256);
  assert.deepEqual(evidence.fact.archive_text_reference,{original_sha256:draft.fact.document_sha256,parser_version:result.parser_version,format:'pdf',positions:[result.pages[0]]});
  assert.equal(Buffer.from(evidence.fact.document).subarray(evidence.fact.locator.byte_start,evidence.fact.locator.byte_end).toString(),selectedText);
  const tampered=structuredClone(draft.fact);tampered.archive_extraction.text+='forged';await assert.rejects(()=>prepareEvidenceDraft(input,tampered,draft.fact.scope,'5'.repeat(32),1704153601000));
  for(const change of [x=>x.pages[0].byte_end=1,x=>x.text_sha256='0'.repeat(64),x=>x.parser_version='pdf-basic-pages-v1']){response=structuredClone(result);change(response);await assert.rejects(()=>readOriginalFile(new File([raw],'合成中文.pdf')));}
  response=result;globalThis.isTauri=false;await assert.rejects(()=>readOriginalFile(new File([raw],'合成中文.pdf')),/需要Windows程序/);
 }finally{await server.close();globalThis.window=priorWindow;globalThis.isTauri=priorTauri;}
});
test('simultaneously opened PDF sources share an in-flight extraction and distinct archives respect one native Job',async()=>{
 const priorWindow=globalThis.window,priorTauri=globalThis.isTauri;
 let active=0,maxActive=0,calls=0,failNext=false;
 globalThis.isTauri=true;globalThis.window={__TAURI_INTERNALS__:{invoke:async(_command,args)=>{
  if(_command==='build_capabilities')return {platform:'windows',ledger:true};
  calls++;active++;maxActive=Math.max(maxActive,active);
  try{
   await new Promise(resolve=>setTimeout(resolve,10));
   // Hash completion can reorder admission. Reject the chosen document, not
   // whichever independent SHA promise happens to finish first on this machine.
   if(failNext&&args.document[0]===3){failNext=false;throw Error('independent parser rejection')}
   return {format:'pdf',parser_version:'pdfjs-6.3.289-text-layer-v1',text:'A',text_sha256:createHash('sha256').update('A').digest('hex'),paragraphs:[],pages:[{number:1,byte_start:0,byte_end:1}]};
  }finally{active--;}
 }}};
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {extractPdfText}=await server.ssrLoadModule('/src/researchPdfNative.ts');
  const results=await Promise.all([extractPdfText(Uint8Array.of(1)),extractPdfText(Uint8Array.of(1)),extractPdfText(Uint8Array.of(2))]);
  assert.equal(calls,2);assert.equal(maxActive,1);assert.deepEqual(results[0],results[1]);
  results[0].pages[0].number=99;assert.equal(results[1].pages[0].number,1);
  await extractPdfText(Uint8Array.of(1));assert.equal(calls,3,'completed archives must be re-extracted, never cached');
  failNext=true;
  const recovered=await Promise.allSettled([extractPdfText(Uint8Array.of(3)),extractPdfText(Uint8Array.of(4))]);
  assert.equal(recovered[0].status,'rejected');assert.equal(recovered[1].status,'fulfilled');assert.equal(calls,5,'rejection is not retried and cannot poison the next file');
  assert.equal(maxActive,1);
 }finally{await server.close();globalThis.window=priorWindow;globalThis.isTauri=priorTauri;}
});
test('unsupported native PDF platforms fail with an actionable message before sending document bytes',async()=>{
 const priorWindow=globalThis.window,priorTauri=globalThis.isTauri;
 const calls=[];let capabilities;
 globalThis.isTauri=true;globalThis.window={__TAURI_INTERNALS__:{invoke:async(command)=>{
  calls.push(command);
  if(command==='build_capabilities')return capabilities;
  throw Error('Command extract_pdf_text not found');
 }}};
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {readOriginalFile}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');
  for(const platform of ['android','macos','linux','windows']){
   capabilities={platform,ledger:platform!=='windows'};calls.length=0;
   await assert.rejects(()=>readOriginalFile(new File(['%PDF-1.7\nsynthetic'],'report.pdf')),/需要Windows程序.*DOCX/);
   assert.deepEqual(calls,['build_capabilities']);
  }
 }finally{await server.close();globalThis.window=priorWindow;globalThis.isTauri=priorTauri;}
});
