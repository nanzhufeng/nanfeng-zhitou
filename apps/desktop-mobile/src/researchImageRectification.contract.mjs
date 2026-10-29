import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});after(()=>server.close());
const pngSnapshotPath=process.env.NANFENG_RECTIFICATION_PNG_SNAPSHOTS??'../../.runtime/g11-rectification-native-first-snapshots.json';
test('independent rational two-axis H and identity pixels preserve edges and RGBA enhancement',async()=>{
 const {rectificationSample,rectificationBounds,rectifyImageRgba,validateRectification}=await server.ssrLoadModule('/src/researchImageRectification.ts');
 const s={corners:[[10,10],[60,10],[50,40],[20,55]],width:100,height:60,enhancement:'original'};
 assert.deepEqual(rectificationSample(121,81,s,50,30),[40,32]);
 assert.deepEqual(rectificationBounds(121,81,s,[20,14,70,44]),[27,20,49,45]);
 assert.deepEqual(rectificationSample(121,81,{corners:[[10,10],[110,10],[80,70],[30,70]],width:100,height:60,enhancement:'original'},50,30),[56,50]);
 // Independently declared H: (110u+30v+10, 10u+100v+10)/(1+u+v).
 for(const [x,y]of [[0,0],[99,0],[0,59],[99,59],[17,41]]){const u=(2*x+1)/200,v=(2*y+1)/120,den=1+u+v;assert.deepEqual(rectificationSample(121,81,s,x,y),[Math.floor((110*u+30*v+10)/den),Math.floor((10*u+100*v+10)/den)]);}
 const {inverseImageBounds}=await server.ssrLoadModule('/src/researchImage.ts');
 for(const [q,b]of [[0,[20,14,70,44]],[1,[16,20,46,70]],[2,[30,16,80,46]],[3,[14,30,44,80]]])assert.deepEqual(inverseImageBounds(121,81,{rotation_quarters:q,scale_divisor:1,rectification:s,processed_width:q%2?60:100,processed_height:q%2?100:60,processed_bounds:[]},b),[27,20,49,45]);
 for(const [q,b]of [[0,[10,7,35,22]],[1,[8,10,23,35]],[2,[15,8,40,23]],[3,[7,15,22,40]]])assert.deepEqual(inverseImageBounds(121,81,{rotation_quarters:q,scale_divisor:2,rectification:s,processed_width:q%2?30:50,processed_height:q%2?50:30,processed_bounds:[]},b),[27,20,49,45]);
 // Independent nonparallel x=(7u+1.4v)/(1+.4v), y=7v/(1+.4v), center-floor indices.
 for(const [q,d,indices]of [[0,1,[0,1,2,3,4,5,6,7,8,9,10,11,12,13,15,15,16,17,18,19,20,22,22,23,24,25,26,26,29,30,30,31,32,32,33]],[1,2,[29,15,30,16,32,18]]])for(const mode of ['original','grayscale','binary128']){const color=n=>[n*5+40,n*5+20,n*5,255],pixels=new Uint8ClampedArray(Array.from({length:35},(_,n)=>color(n)).flat()),p={rotation_quarters:q,scale_divisor:d,rectification:{corners:[[0,0],[7,0],[6,5],[1,5]],width:7,height:5,enhancement:mode},processed_width:q?2:7,processed_height:q?3:5,processed_bounds:[]};assert.deepEqual([...rectifyImageRgba(pixels,7,5,p)],indices.flatMap(n=>mode==='original'?color(n):mode==='grayscale'?[n*5+24,n*5+24,n*5+24,255]:[...Array(3).fill(n*5+24>=128?255:0),255]));}
 for(const [w,h]of [[1,1],[7,5],[201,101]]){const raw=new Uint8ClampedArray(Array.from({length:w*h*4},(_,i)=>i%256)),id={corners:[[0,0],[w,0],[w,h],[0,h]],width:w,height:h,enhancement:'original'},p={rotation_quarters:0,scale_divisor:1,rectification:id,processed_width:w,processed_height:h,processed_bounds:[]};assert.deepEqual(rectifyImageRgba(raw,w,h,p),raw);assert.deepEqual(rectificationSample(w,h,id,w-1,h-1),[w-1,h-1]);assert.throws(()=>rectificationSample(w,h,id,w,0));}
 // R,G,B,A ordering; red and blue must not be swapped. Alpha is retained.
 for(const [mode,expected]of [['original',[255,0,0,91,0,0,255,92,128,128,128,93,127,127,127,94]],['grayscale',[77,77,77,91,29,29,29,92,128,128,128,93,127,127,127,94]],['binary128',[0,0,0,91,0,0,0,92,255,255,255,93,0,0,0,94]]]){const raw=new Uint8ClampedArray([255,0,0,91,0,0,255,92,128,128,128,93,127,127,127,94]);assert.deepEqual([...rectifyImageRgba(raw,4,1,{rotation_quarters:0,scale_divisor:1,rectification:{corners:[[0,0],[4,0],[4,1],[0,1]],width:4,height:1,enhancement:mode},processed_width:4,processed_height:1,processed_bounds:[]})],expected);}
 for(const bad of [{...s,corners:[[0,0],[10,10],[0,10],[10,0]]},{...s,width:0},{...s,corners:[[10,10],[122,10],[50,40],[20,55]]},{...s,enhancement:'auto'},{...s,extra:1}])assert.throws(()=>validateRectification(121,81,bad));
});
test('public ResearchPanel dispatch separates v5 spec from legacy processing; old PDF scan rejects valid identity v5 child',async()=>{
 const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');const original=JSON.parse(readFileSync(pngSnapshotPath,'utf8'))[0][0],result=structuredClone(original.archive_extraction);result.image_ocr.reviewed=false;let sent;
 const tree=ResearchPanel({request:async request=>{sent=request;return {research_image_ocr:result}}}),recognize=tree.props.children.props.value,p=result.image_ocr.processing;
 await recognize(Uint8Array.from(original.document),original.scope,'zh-Hans-CN',{rotation_quarters:p.rotation_quarters,scale_divisor:p.scale_divisor,rectification:p.rectification});assert.deepEqual(sent.processing,{rotation_quarters:0,scale_divisor:1});assert.deepEqual(sent.rectification,p.rectification);assert.equal(sent.action,'research_image_ocr');assert.equal(sent.automatic,undefined);
 await assert.rejects(()=>recognize(Uint8Array.from(original.document),original.scope,'zh-Hans-CN',{rotation_quarters:0,scale_divisor:1,rectification:p.rectification,crop_bounds:[0,0,1601,501]}));
 const old=JSON.parse(readFileSync('../../.runtime/g11-rectification-compat-old-scan-snapshots.json','utf8'))[0].original,x=structuredClone(old.archive_extraction),{validatePdfScan}=await server.ssrLoadModule('/src/researchPdfScan.ts'),{validateImage}=await server.ssrLoadModule('/src/researchImage.ts');await validatePdfScan(Uint8Array.from(old.document),x,true);
 const page=x.pdf_scan.pages.find(p=>p.kind==='ocr_text'),e=page.extraction;e.parser_version='windows-media-ocr-png-rectification-v5';e.image_ocr.processing.rectification={corners:[[0,0],[page.render_width,0],[page.render_width,page.render_height],[0,page.render_height]],width:page.render_width,height:page.render_height,enhancement:'original'};await validateImage(Uint8Array.from(page.render_png),e,false);await assert.rejects(()=>validatePdfScan(Uint8Array.from(old.document),x,true));
});
test('actual frozen Native v5 Original and Evidence reopen without invoking OCR; request binds exact parameters',async()=>{
 const rows=[...JSON.parse(readFileSync(pngSnapshotPath,'utf8')),...JSON.parse(readFileSync('../../.runtime/g11-rectification-native-ui-jpeg-final-snapshots.json','utf8'))];
 const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts');
 const {readEvidenceOriginal,prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts');
 const {readOriginalFile,prepareOriginalDraft}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');
 assert.equal(rows.length,6);
 for(const [original,evidence]of rows){
  const x=await readResearchArchive(original);assert.deepEqual(x,original.archive_extraction);assert.equal(x.parser_version,x.format==='png'?'windows-media-ocr-png-rectification-v5':'windows-media-ocr-jpeg-rectification-v5');
  const read=await readEvidenceOriginal(original);assert.equal(read.reference.parser_version,x.parser_version);assert.equal(read.reference.original_sha256,original.document_sha256);
  const first=x.paragraphs[0],end=new TextDecoder().decode(new TextEncoder().encode(x.text).slice(0,first.byte_end)).length;
  const draft=await prepareEvidenceDraft({title:'透视冻结原文',author:'合成',kind:'public_fact',start:0,end,locatorLabel:'OCR行1原图框',applicableFromMs:original.published_ms,applicableToMs:null,model:'',promptVersion:''},original,original.scope,'f'.repeat(32),original.collected_ms+1000);
  assert.deepEqual(draft.fact.archive_text_reference,evidence.archive_text_reference);assert.equal(draft.fact.locator.byte_end,36);
  const raw=Uint8Array.from(original.document),processing=x.image_ocr.processing,file=new File([raw],x.format==='png'?'透视.png':'透视.jpg');let calls=0;
  const request={rotation_quarters:processing.rotation_quarters,scale_divisor:processing.scale_divisor,rectification:processing.rectification};
  const recognize=async()=>{calls++;const out=structuredClone(x);out.image_ocr.reviewed=false;return out;};
  const selected=await readOriginalFile(file,{recognize,scope:original.scope,language:x.image_ocr.language,processing:request});assert.equal(calls,1);
  const spec=request.rectification;await readOriginalFile(file,{recognize,scope:original.scope,language:x.image_ocr.language,processing:{...request,rectification:{enhancement:spec.enhancement,height:spec.height,width:spec.width,corners:spec.corners}}});assert.equal(calls,2);
  await assert.rejects(()=>prepareOriginalDraft({...selected,sourceKind:'archive',publishedUtc:'1970-01-01T00:00'},original.scope,'e'.repeat(32),original.collected_ms+2000));
  selected.archive.extraction.image_ocr.reviewed=true;await prepareOriginalDraft({...selected,sourceKind:'archive',publishedUtc:'1970-01-01T00:00'},original.scope,'e'.repeat(32),original.collected_ms+2000);
  await assert.rejects(()=>readOriginalFile(file,{recognize,scope:original.scope,language:x.image_ocr.language,processing:{...request,rectification:{...request.rectification,enhancement:request.rectification.enhancement==='original'?'grayscale':'original'}}}));
  const before=calls;for(const invalid of [{...request,crop_bounds:[0,0,1601,501]},{...request,rectification:{...request.rectification,width:0}}])await assert.rejects(()=>readOriginalFile(file,{recognize,scope:original.scope,language:x.image_ocr.language,processing:invalid}));
  await assert.rejects(()=>readOriginalFile(file,{recognize,scope:original.scope,language:x.image_ocr.language,processing:request,automatic:true}));assert.equal(calls,before);
  for(const mutate of [v=>v.archive_extraction.parser_version='windows-media-ocr-png-transform-v2',v=>delete v.archive_extraction.image_ocr.processing.rectification,v=>v.archive_extraction.image_ocr.words[0].bounds[0]++,v=>v.archive_extraction.image_ocr.processing.crop_bounds=[0,0,1601,501],v=>v.archive_extraction.image_ocr.processing.rectification.width++]){const bad=structuredClone(original);mutate(bad);await assert.rejects(()=>readResearchArchive(bad));}
 }
});
