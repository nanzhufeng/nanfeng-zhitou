import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
after(()=>server.close());
const hash=raw=>createHash('sha256').update(raw).digest('hex');
test('JPEG original remains exact through explicit review, frozen reopen and OCR evidence reference',async()=>{
 const raw=new Uint8Array(readFileSync('../../.runtime/g11-synthetic-research.jpg'));
 const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');
 const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
 const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
 const text='合成资料';
 const x={format:'jpeg',parser_version:'windows-media-ocr-jpeg-v1',text,text_sha256:hash(Buffer.from(text)),paragraphs:[{number:1,byte_start:0,byte_end:12}],image_ocr:{candidate_id:'a'.repeat(32),width:1600,height:450,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text,bounds:[50,50,350,150]}]}};
 let calls=0;
 const recognize=async bytes=>{calls++;assert.deepEqual(bytes,raw);return structuredClone(x)};
 const selected=await readOriginalFile(new File([raw],'合成.jpg'),{scope,language:'zh-Hans-CN',recognize});
 const input={...selected,sourceKind:'archive',publishedUtc:'2024-01-01T00:00'};
 await assert.rejects(()=>prepareOriginalDraft(input,scope,'4'.repeat(32),1704153600000));
 input.archive.extraction.image_ocr.reviewed=true;
 const prepared=await prepareOriginalDraft(input,scope,'4'.repeat(32),1704153600000);
 assert.deepEqual(prepared.fact.document,[...raw]);assert.equal(prepared.fact.document_sha256,hash(raw));
 assert.deepEqual(await readResearchArchive(prepared.fact),input.archive.extraction);assert.equal(calls,1);
 const {prepareEvidenceDraft,readEvidenceOriginal}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts');
 assert.equal((await readEvidenceOriginal(prepared.fact)).unit,'OCR行');
 const evidence=await prepareEvidenceDraft({title:'合成JPEG片段',author:'测试',kind:'public_fact',start:0,end:text.length,locatorLabel:'OCR行1',applicableFromMs:1704067200000,applicableToMs:null,model:'',promptVersion:''},prepared.fact,scope,'5'.repeat(32),1704153600100);
 assert.equal(evidence.fact.archive_text_reference.format,'jpeg');assert.deepEqual(evidence.fact.archive_text_reference.positions,x.paragraphs);
 for(const mutate of [f=>f.archive_extraction.parser_version='windows-media-ocr-png-v1',f=>f.archive_extraction.image_ocr.width=1599,f=>f.archive_extraction.image_ocr.words[0].bounds[2]=1601,f=>f.archive_extraction.image_ocr.reviewed=false,f=>f.document.pop()]){
  const bad=structuredClone(prepared.fact);mutate(bad);bad.document_sha256=hash(Uint8Array.from(bad.document));await assert.rejects(()=>readResearchArchive(bad));
 }
 const png=new Uint8Array(readFileSync('../../.runtime/g11-synthetic-research.png'));
 await assert.rejects(()=>readOriginalFile(new File([png],'wrong.jpg'),{scope,language:'zh-Hans-CN',recognize:async()=>structuredClone(x)}));
 const metadata=new Uint8Array(readFileSync('../../.runtime/g11-synthetic-research-with-exif.jpg'));
 await assert.rejects(()=>readOriginalFile(new File([metadata],'metadata.jpg'),{scope,language:'zh-Hans-CN',recognize:async()=>{throw Error('metadata must fail before engine')}}));
});
