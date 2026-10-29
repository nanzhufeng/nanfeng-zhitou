import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});after(()=>server.close());
const raw=new Uint8Array(readFileSync('../../.runtime/g11-crop-fixtures/upright.png')),hash=b=>createHash('sha256').update(b).digest('hex');
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const x={format:'png',parser_version:'windows-media-ocr-png-crop-v4',text:'合成',text_sha256:hash(Buffer.from('合成')),paragraphs:[{number:1,byte_start:0,byte_end:6}],image_ocr:{candidate_id:'a'.repeat(32),width:1601,height:451,language:'zh-Hans-CN',reviewed:false,words:[{line:1,text:'合成',bounds:[120,90,161,111]}],processing:{rotation_quarters:0,scale_divisor:2,crop_bounds:[100,70,1501,411],processed_width:700,processed_height:170,processed_bounds:[[10,10,30,20]]}}};
test('public reader binds exact requested ROI, including absent ROI, and preflights before recognition',async()=>{
 const {readOriginalFile}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');const {validateImage}=await server.ssrLoadModule('/src/researchImage.ts');
 assert.deepEqual(await validateImage(raw,structuredClone(x),false),x);let calls=0;
 const file=new File([raw],'裁切.png'),recognize=async()=>{calls++;return structuredClone(x)};
 // Both complete snapshots/ROIs are valid; a different requested ROI must still be rejected.
 await assert.rejects(()=>readOriginalFile(file,{scope,language:'zh-Hans-CN',processing:{rotation_quarters:0,scale_divisor:2,crop_bounds:[110,80,1511,421]},recognize}));
 await assert.rejects(()=>readOriginalFile(file,{scope,language:'zh-Hans-CN',processing:{rotation_quarters:0,scale_divisor:2},recognize}));
 const before=calls;for(const crop of [[0,0,1602,451],[100,70,100,411],[100,70,1501],[100.5,70,1501,411],[-1,0,100,100],null])await assert.rejects(()=>readOriginalFile(file,{scope,language:'zh-Hans-CN',processing:{rotation_quarters:0,scale_divisor:2,crop_bounds:crop},recognize}));assert.equal(calls,before);
 await assert.rejects(()=>readOriginalFile(file,{scope,language:'zh-Hans-CN',automatic:true,processing:{rotation_quarters:0,scale_divisor:2,crop_bounds:[100,70,1501,411]},recognize}));assert.equal(calls,before);
});
test('four cropped odd inverse boxes and RGBA pixels match independent goldens',async()=>{
 const {inverseImageBounds,cropImageRgba}=await server.ssrLoadModule('/src/researchImage.ts');
 for(const [q,b,expected] of [[0,[5,3,15,10],[23,23,44,38]],[1,[3,5,10,15],[23,47,44,62]],[2,[5,3,15,10],[83,47,104,62]],[3,[3,5,10,15],[83,23,104,38]]]){const p={rotation_quarters:q,scale_divisor:2,crop_bounds:[13,17,114,68],processed_width:q%2?25:50,processed_height:q%2?50:25,processed_bounds:[]};assert.deepEqual(inverseImageBounds(201,101,p,b),expected);}
 const color=n=>[n,n+40,n+80,255],pixels=new Uint8ClampedArray(Array.from({length:35},(_,i)=>color(i+1)).flat());
 for(const [d,goldens] of [[1,[[9,10,11,12,13,16,17,18,19,20,23,24,25,26,27],[23,16,9,24,17,10,25,18,11,26,19,12,27,20,13],[27,26,25,24,23,20,19,18,17,16,13,12,11,10,9],[13,20,27,12,19,26,11,18,25,10,17,24,9,16,23]]],[2,[[9,11],[23,25],[27,25],[13,11]]]])for(let q=0;q<4;q++){const p={rotation_quarters:q,scale_divisor:d,crop_bounds:[1,1,6,4],processed_width:Math.max(1,Math.floor((q%2?3:5)/d)),processed_height:Math.max(1,Math.floor((q%2?5:3)/d)),processed_bounds:[]};assert.deepEqual([...cropImageRgba(pixels,7,5,p)],goldens[q].flatMap(color));}
});
test('cropped archive preserves original and complete history; read never invokes recognizer',async()=>{
 const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');const {prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts');let calls=0;
 const selected=await readOriginalFile(new File([raw],'裁切.png'),{scope,language:'zh-Hans-CN',processing:{rotation_quarters:0,scale_divisor:2,crop_bounds:[100,70,1501,411]},recognize:async()=>{calls++;return structuredClone(x)}});
 const input={...selected,sourceKind:'archive',publishedUtc:'2024-01-01T00:00'};await assert.rejects(()=>prepareOriginalDraft(input,scope,'4'.repeat(32),1704153600000));input.archive.extraction.image_ocr.reviewed=true;const prepared=await prepareOriginalDraft(input,scope,'4'.repeat(32),1704153600000);
 assert.deepEqual(prepared.fact.document,[...raw]);assert.deepEqual(await readResearchArchive(prepared.fact),input.archive.extraction);assert.equal(calls,1);
 const evidence=await prepareEvidenceDraft({title:'裁切原文片段',author:'合成',kind:'public_fact',start:0,end:2,locatorLabel:'OCR行1原图框',applicableFromMs:1704067200000,applicableToMs:null,model:'',promptVersion:''},prepared.fact,scope,'5'.repeat(32),1704153600100);assert.equal(evidence.fact.archive_text_reference.parser_version,x.parser_version);assert.equal(calls,1);
 for(const mutate of [v=>v.archive_extraction.image_ocr.processing.crop_bounds[0]++,v=>v.archive_extraction.image_ocr.words[0].bounds[0]++,v=>v.archive_extraction.parser_version='windows-media-ocr-png-transform-v2',v=>delete v.archive_extraction.image_ocr.processing.crop_bounds]){const bad=structuredClone(prepared.fact);mutate(bad);await assert.rejects(()=>readResearchArchive(bad));}
});
test('actual new Native crop snapshots reopen in the client with the complete frozen history',async()=>{
 const snapshots=JSON.parse(readFileSync('../../.runtime/g11-crop-native-snapshots.json','utf8'));assert.equal(snapshots.length,5);
 const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
 for(const {fixture,original}of snapshots){const x=await readResearchArchive(original);assert.deepEqual(x,original.archive_extraction);assert.equal(x.parser_version,fixture.endsWith('jpg')?'windows-media-ocr-jpeg-crop-v4':'windows-media-ocr-png-crop-v4');assert.equal(x.image_ocr.reviewed,true);assert.equal(x.image_ocr.processing.processed_width,700);assert.equal(x.image_ocr.processing.processed_height,170);assert.ok(x.text.replaceAll(' ','').includes('本地裁切合成资料'));}
});
test('legacy PDF scan rejects even a geometrically valid full-image crop sub-snapshot',async()=>{
 const snapshots=JSON.parse(readFileSync('../../.runtime/g11-pdf-orientation-old-scan-snapshots.json','utf8'));const original=snapshots[0].original;
 const {validatePdfScan}=await server.ssrLoadModule('/src/researchPdfScan.ts');const {validateImage}=await server.ssrLoadModule('/src/researchImage.ts');const bytes=Uint8Array.from(original.document),value=structuredClone(original.archive_extraction);
 await validatePdfScan(bytes,value,true);const page=value.pdf_scan.pages.find(p=>p.kind==='ocr_text'),e=page.extraction;
 e.parser_version='windows-media-ocr-png-crop-v4';e.image_ocr.processing.crop_bounds=[0,0,page.render_width,page.render_height];await validateImage(Uint8Array.from(page.render_png),e,false);
 await assert.rejects(()=>validatePdfScan(bytes,value,true));
});
