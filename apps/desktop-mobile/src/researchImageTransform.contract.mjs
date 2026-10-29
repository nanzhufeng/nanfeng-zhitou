import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});after(()=>server.close());
const raw=new Uint8Array(readFileSync('../../.runtime/g11-synthetic-research.png'));
const hash=b=>createHash('sha256').update(b).digest('hex');
const x={format:'png',parser_version:'windows-media-ocr-png-transform-v2',text:'合成',text_sha256:hash(Buffer.from('合成')),paragraphs:[{number:1,byte_start:0,byte_end:6}],image_ocr:{candidate_id:'a'.repeat(32),width:1600,height:450,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text:'合成',bounds:[40,390,120,430]}],processing:{rotation_quarters:1,scale_divisor:2,processed_width:225,processed_height:800,processed_bounds:[[10,20,30,60]]}}};
test('transformed image keeps frozen original, both coordinates, review and evidence across reopen',async()=>{
 const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');
 const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
 const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};let calls=0;
 const selected=await readOriginalFile(new File([raw],'方向合成.png'),{scope,language:'zh-Hans-CN',processing:{rotation_quarters:1,scale_divisor:2},recognize:async(bytes,s,l,processing)=>{assert.deepEqual(processing,{rotation_quarters:1,scale_divisor:2});calls++;return structuredClone(x)}});
 const input={...selected,sourceKind:'archive',publishedUtc:'2024-01-01T00:00'};
 await assert.rejects(()=>prepareOriginalDraft(input,scope,'4'.repeat(32),1704153600000));input.archive.extraction.image_ocr.reviewed=true;
 const prepared=await prepareOriginalDraft(input,scope,'4'.repeat(32),1704153600000);
 assert.deepEqual(prepared.fact.document,[...raw]);assert.deepEqual(await readResearchArchive(prepared.fact),input.archive.extraction);assert.equal(calls,1);
 const {prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts');
 const evidence=await prepareEvidenceDraft({title:'方向原文片段',author:'合成',kind:'public_fact',start:0,end:2,locatorLabel:'OCR行1原图框',applicableFromMs:1704067200000,applicableToMs:null,model:'',promptVersion:''},prepared.fact,scope,'5'.repeat(32),1704153600100);
 assert.equal(evidence.fact.archive_text_reference.parser_version,x.parser_version);assert.equal(calls,1);
 for(const mutate of [v=>v.archive_extraction.image_ocr.words[0].bounds[0]++,v=>v.archive_extraction.image_ocr.processing.processed_width++,v=>v.archive_extraction.image_ocr.processing.processed_bounds[0][2]++,v=>v.archive_extraction.parser_version='windows-media-ocr-png-v1',v=>delete v.archive_extraction.image_ocr.processing]){const bad=structuredClone(prepared.fact);mutate(bad);await assert.rejects(()=>readResearchArchive(bad))}
});
test('front-end inverse envelopes match independent even and odd golden boxes',async()=>{
 const {inverseImageBounds}=await server.ssrLoadModule('/src/researchImage.ts');
 for(const [q,w,h,b,expected] of [[0,200,100,[10,5,30,15],[20,10,60,30]],[1,200,100,[10,20,30,40],[40,40,80,80]],[2,200,100,[10,5,30,15],[140,70,180,90]],[3,200,100,[10,20,30,40],[120,20,160,60]],[0,201,101,[10,5,30,15],[20,10,61,31]],[1,201,101,[10,20,30,40],[40,40,81,81]],[2,201,101,[10,5,30,15],[140,70,181,91]],[3,201,101,[10,20,30,40],[120,20,161,61]]]){
  const p={rotation_quarters:q,scale_divisor:2,processed_width:Math.floor((q%2?h:w)/2),processed_height:Math.floor((q%2?w:h)/2),processed_bounds:[]};assert.deepEqual(inverseImageBounds(w,h,p,b),expected);
 }
});
test('actual local Native directional snapshots reopen in client without current OCR',async()=>{
 const snapshots=JSON.parse(readFileSync('../../.runtime/g11-transform-native-snapshots.json','utf8'));assert.equal(snapshots.length,9);
 const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
 for(const {fixture,extraction} of snapshots){const raw=readFileSync(fixture);const fact={document:[...raw],document_sha256:hash(raw),archive_extraction:extraction};assert.deepEqual(await readResearchArchive(fact),extraction);assert.ok(extraction.text.replaceAll(' ','').includes('本地研究合成资料'));assert.equal(extraction.image_ocr.reviewed,true)}
});
