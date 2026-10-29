import assert from 'node:assert/strict';
import {test} from 'node:test';
import {deflateRawSync} from 'node:zlib';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {createHash} from 'node:crypto';
import {extractDocx,crc32} from './researchDocx.ts';
globalThis.DOMParser=new Window().DOMParser;
const ns='http://schemas.openxmlformats.org/wordprocessingml/2006/main';
export function docxFixture(xml=`<w:document xmlns:w="${ns}"><w:body><w:p><w:r><w:t>合成公司报告</w:t></w:r></w:p><w:p><w:r><w:t>利润 &amp; 风险</w:t><w:tab/><w:t>仅作测试</w:t></w:r></w:p></w:body></w:document>`,method=8){
 const content='<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>';
 const relationships='<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>';
 const entries=[['[Content_Types].xml',content],['_rels/.rels',relationships],['word/document.xml',xml]];
 const local=[],central=[];let offset=0;
 for(const [name,text] of entries){const raw=Buffer.from(text),data=method===8?deflateRawSync(raw):raw,n=Buffer.from(name),crc=crc32(raw);const l=Buffer.alloc(30);l.writeUInt32LE(0x04034b50);l.writeUInt16LE(20,4);l.writeUInt16LE(method,8);l.writeUInt32LE(crc,14);l.writeUInt32LE(data.length,18);l.writeUInt32LE(raw.length,22);l.writeUInt16LE(n.length,26);local.push(l,n,data);const c=Buffer.alloc(46);c.writeUInt32LE(0x02014b50);c.writeUInt16LE(20,6);c.writeUInt16LE(method,10);c.writeUInt32LE(crc,16);c.writeUInt32LE(data.length,20);c.writeUInt32LE(raw.length,24);c.writeUInt16LE(n.length,28);c.writeUInt32LE(offset,42);central.push(c,n);offset+=l.length+n.length+data.length;}
 const dir=Buffer.concat(central),end=Buffer.alloc(22);end.writeUInt32LE(0x06054b50);end.writeUInt16LE(entries.length,8);end.writeUInt16LE(entries.length,10);end.writeUInt32LE(dir.length,12);end.writeUInt32LE(offset,16);return Buffer.concat([...local,dir,end]);
}
test('stored and deflated DOCX preserve paragraphs and bind extraction to exact bytes',async()=>{
 for(const method of [0,8]){const bytes=docxFixture(undefined,method),result=await extractDocx(bytes);assert.equal(result.text,'合成公司报告\n利润 & 风险\t仅作测试');assert.equal(result.paragraphs.length,2);assert.equal(result.paragraphs[0].byte_start,0);assert.equal(result.paragraphs[1].byte_start,19);assert.equal(result.parser_version,'docx-main-paragraphs-v1');assert.equal(bytes[0],0x50);}
});
test('unsafe XML, unsupported document content, corruption and binary impostors reject',async()=>{
 for(const xml of [`<!DOCTYPE x [<!ENTITY x SYSTEM "https://example.invalid/">]><w:document xmlns:w="${ns}"><w:body><w:p>&x;</w:p></w:body></w:document>`,`<w:document xmlns:w="${ns}"><w:body><w:altChunk/></w:body></w:document>`,`<w:document xmlns:w="${ns}"><w:body><w:p><w:r><w:instrText>DDE</w:instrText></w:r></w:p></w:body></w:document>`])await assert.rejects(()=>extractDocx(docxFixture(xml)));
 await assert.rejects(()=>extractDocx(Buffer.from('fake docx')));
 const damaged=docxFixture();damaged[45]^=1;await assert.rejects(()=>extractDocx(damaged));
 const oversized=docxFixture();oversized.writeUInt32LE(4_194_305,oversized.indexOf(Buffer.from([0x50,0x4b,0x01,0x02]))+24);await assert.rejects(()=>extractDocx(oversized));
});
test('file candidate and archive reader keep original bytes separate from verified derived text',async()=>{
 const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
 try{
  const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');
  const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
  const bytes=docxFixture(),selected=await readOriginalFile(new File([bytes],'合成报告.docx'));
  const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
  const draft=await prepareOriginalDraft({...selected,sourceKind:'archive',publishedUtc:'2024-01-01T00:00'},scope,'4'.repeat(32),1704153600000);
  assert.deepEqual(draft.fact.document,[...bytes]);assert.equal(draft.fact.document_sha256,createHash('sha256').update(bytes).digest('hex'));
  const {prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts');
  const excerpt='利润 & 风险',start=selected.text.indexOf(excerpt);assert(start>=0);
  const evidence=await prepareEvidenceDraft({title:'DOCX派生选区',author:'合成作者',kind:'author_opinion',start,end:start+excerpt.length,locatorLabel:'主文档第二段',applicableFromMs:1704067200000,applicableToMs:null,model:'',promptVersion:''},draft.fact,scope,'5'.repeat(32),1704153601000);
  assert.deepEqual(evidence.fact.archive_text_reference,{original_sha256:draft.fact.document_sha256,parser_version:'docx-main-paragraphs-v1',format:'docx',positions:[selected.archive.extraction.paragraphs[1]]});
  assert.equal(Buffer.from(evidence.fact.document).subarray(evidence.fact.locator.byte_start,evidence.fact.locator.byte_end).toString(),excerpt);
  assert.deepEqual(await readResearchArchive(JSON.parse(JSON.stringify(draft.fact))),selected.archive.extraction);
  const reordered=structuredClone(draft.fact);reordered.archive_extraction.paragraphs=reordered.archive_extraction.paragraphs.map(p=>({byte_end:p.byte_end,byte_start:p.byte_start,number:p.number}));
  assert.deepEqual(await readResearchArchive(reordered),selected.archive.extraction,'native JSON key order is not a changed paragraph location');
  const changed=structuredClone(draft.fact);changed.archive_extraction.text+='spoof';await assert.rejects(()=>readResearchArchive(changed));
  const displaced=structuredClone(draft.fact);displaced.archive_extraction.paragraphs[0].byte_end++;await assert.rejects(()=>readResearchArchive(displaced));
  const corrupt=structuredClone(draft.fact);corrupt.document[0]^=1;await assert.rejects(()=>readResearchArchive(corrupt));
  await assert.rejects(()=>prepareOriginalDraft({...selected,text:'changed',sourceKind:'archive',publishedUtc:'2024-01-01T00:00'},scope,'4'.repeat(32),1704153600000));
  for(const name of ['report.pdf','report.doc','report.docm'])await assert.rejects(()=>readOriginalFile(new File([bytes],name)));
 }finally{await server.close();}
});
