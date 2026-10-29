import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
after(()=>server.close());
const raw=new Uint8Array(readFileSync('../../.runtime/g11-synthetic-research.png'));
const text='本地研究合成资料\n收入123 风险456';
const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
const first=Buffer.byteLength('本地研究合成资料');
export const extraction={format:'png',parser_version:'windows-media-ocr-png-v1',text,text_sha256:hash(Buffer.from(text)),paragraphs:[{number:1,byte_start:0,byte_end:first},{number:2,byte_start:first+1,byte_end:Buffer.byteLength(text)}],image_ocr:{candidate_id:'a'.repeat(32),width:1600,height:450,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text:'本地研究合成资料',bounds:[50,50,850,150]},{line:2,text:'收入123',bounds:[50,180,400,280]},{line:2,text:'风险456',bounds:[450,180,800,280]}]}};
test('PNG review gate preserves original and frozen OCR, reading never invokes current engine',async()=>{
 const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');
 const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
 const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};let calls=0;
 const selected=await readOriginalFile(new File([raw],'合成研究.png'),{scope,language:'zh-Hans-CN',recognize:async(bytes,s,language)=>{assert.deepEqual(bytes,raw);assert.deepEqual(s,scope);assert.equal(language,'zh-Hans-CN');calls++;return structuredClone(extraction)}});
 const input={...selected,sourceKind:'archive',publishedUtc:'2024-01-01T00:00'};
 await assert.rejects(()=>prepareOriginalDraft(input,scope,'4'.repeat(32),1704153600000));
 input.archive.extraction.image_ocr.reviewed=true;
 const prepared=await prepareOriginalDraft(input,scope,'4'.repeat(32),1704153600000);
 assert.equal(prepared.fact.document_sha256,hash(raw));assert.deepEqual(prepared.fact.document,[...raw]);
 assert.deepEqual(await readResearchArchive(prepared.fact),input.archive.extraction);assert.equal(calls,1);
 const {prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts');
 const evidence=await prepareEvidenceDraft({title:'合成OCR片段',author:'测试作者',kind:'public_fact',start:0,end:'本地研究合成资料'.length,locatorLabel:'OCR行1',applicableFromMs:1704067200000,applicableToMs:null,model:'',promptVersion:''},prepared.fact,scope,'5'.repeat(32),1704153600100);
 assert.equal(evidence.fact.archive_text_reference.format,'png');assert.deepEqual(evidence.fact.archive_text_reference.positions,[extraction.paragraphs[0]]);
 assert.equal(calls,1,'evidence reads frozen original without recognition');
 for(const mutate of [x=>x.archive_extraction.image_ocr.words[0].bounds[2]=1601,x=>x.archive_extraction.paragraphs[0].byte_end=1,x=>x.archive_extraction.parser_version='unknown',x=>x.archive_extraction.image_ocr.reviewed=false,x=>x.document[0]=0,x=>x.archive_extraction.image_ocr.extra=true]){
  const bad=structuredClone(prepared.fact);mutate(bad);await assert.rejects(()=>readResearchArchive(bad));
 }
});
