import assert from 'node:assert/strict';
import {test} from 'node:test';
import {createHash} from 'node:crypto';
import {deflateSync} from 'node:zlib';
import {createServer} from 'vite';
import {pdfFixture} from './researchPdfFixture.mjs';
const loader=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {extractPdf}=await loader.ssrLoadModule('/src/researchPdf.ts');await loader.close();
test('basic PDF retains real page order and precise independently expected text bytes',async()=>{
 for(const compressed of [true,false]){const raw=pdfFixture({compressed}),result=await extractPdf(raw);assert.equal(result.text,'Synthetic PDF original\nProfit & risk: isolated test only.');assert.equal(result.parser_version,'pdf-basic-pages-v1');assert.deepEqual(result.pages,[{number:1,byte_start:0,byte_end:22},{number:2,byte_start:23,byte_end:57}]);assert.equal(result.text_sha256,createHash('sha256').update(result.text).digest('hex'));assert.deepEqual(result.paragraphs,[]);}
});
test('ambiguous, active, non-text, damaged, cyclic and compressed-object PDFs never produce partial archives',async()=>{
 const mutations=[o=>o[0]='<< /Type /Catalog /Pages 2 0 R /OpenAction 3 0 R >>',o=>o[0]='<< /Type /Catalog /Pages 2 0 R /#4fpenAction 3 0 R >>',o=>o[1]='<< /Type /Pages /Kids [2 0 R] /Count 1 >>',o=>o[1]='<< /Type /Pages /Kids [4 0 R 4 0 R] /Count 2 >>',o=>o[1]='<< /Type /Pages /Kids [4 0 R 6 0 R] /Count 1 >>',o=>o[2]='<< /Type /Font /Subtype /Type0 /BaseFont /Helvetica >>',o=>o[3]=o[3].replace('/Contents','/Annots [] /Contents'),o=>o[4]=Buffer.from('<< /Length 0 /Filter /DCTDecode >>\nstream\n\nendstream'),o=>o[4]=Buffer.from('<< /Length 3 >>\nstream\nBT \nendstream'),o=>o.push('<< /Type /ObjStm >>'),o=>o[0]='<< /Type /Catalog /Pages 2 0 R /Pages 2 0 R >>'];
 for(const mutate of mutations)await assert.rejects(()=>extractPdf(pdfFixture({mutate})));
 const bad=pdfFixture();bad[bad.indexOf(Buffer.from('0000000000 65535 f'))+25]^=1;await assert.rejects(()=>extractPdf(bad));
 await assert.rejects(()=>extractPdf(Buffer.concat([pdfFixture(),Buffer.from('trailing revision')])));
 await assert.rejects(()=>extractPdf(pdfFixture({texts:['中文']})));
 await assert.rejects(()=>extractPdf(pdfFixture({texts:['']})));
});
test('single-stream and aggregate decompression budgets reject compact expansion bombs',{timeout:10000},async()=>{
 const stream=bytes=>{const compressed=deflateSync(bytes);return Buffer.concat([Buffer.from(`<< /Length ${compressed.length} /Filter /FlateDecode >>\nstream\n`),compressed,Buffer.from('\nendstream')]);};
 await assert.rejects(()=>extractPdf(pdfFixture({texts:['only'],mutate:o=>o[4]=stream(Buffer.alloc(1_048_577,32))})));
 await assert.rejects(()=>extractPdf(pdfFixture({texts:['1','2','3','4','5'],mutate:o=>{for(let i=0;i<5;i++)o[4+2*i]=stream(Buffer.concat([Buffer.alloc(900000,32),Buffer.from('BT /F1 12 Tf (Bounded text) Tj ET')]));}})));
});
test('PDF normal file candidate preserves raw bytes and refuses altered page/text/version on archive read',async()=>{
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts'),{readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
  const raw=pdfFixture(),selected={source:'synthetic legacy PDF',text:(await extractPdf(raw)).text,archive:{document:[...raw],extraction:await extractPdf(raw)}},scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
  const draft=await prepareOriginalDraft({...selected,sourceKind:'archive',publishedUtc:'2024-01-01T00:00'},scope,'4'.repeat(32),1704153600000);
  assert.deepEqual(draft.fact.document,[...raw]);assert.equal(draft.fact.document_sha256,createHash('sha256').update(raw).digest('hex'));assert.deepEqual(await readResearchArchive(draft.fact),selected.archive.extraction);
  const reordered=structuredClone(draft.fact);reordered.archive_extraction.pages=reordered.archive_extraction.pages.map(p=>({byte_end:p.byte_end,number:p.number,byte_start:p.byte_start}));assert.deepEqual(await readResearchArchive(reordered),selected.archive.extraction);
  for(const change of [f=>f.document[0]^=1,f=>f.archive_extraction.pages[1].byte_start++,f=>f.archive_extraction.pages.reverse(),f=>f.archive_extraction.text+='forged',f=>f.archive_extraction.parser_version='unknown',f=>f.archive_extraction.paragraphs=[{number:1,byte_start:0,byte_end:57}]]){const bad=structuredClone(draft.fact);change(bad);await assert.rejects(()=>readResearchArchive(bad));}
  await assert.rejects(()=>prepareOriginalDraft({...selected,text:'forged',sourceKind:'archive',publishedUtc:'2024-01-01T00:00'},scope,'4'.repeat(32),1704153600000));
 }finally{await server.close();}
});
