import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});after(()=>server.close());
const {readResearchArchive}=await server.ssrLoadModule('/src/researchArchiveRead.ts'),{readEvidenceOriginal,prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts');
const {original,evidence}=JSON.parse(readFileSync(process.env.NANFENG_PDF_CROP_HISTORY_SNAPSHOTS??'../../.runtime/g11-pdf-crop-native-final-snapshots.json','utf8'));
test('final ordinary EXE seven-page Native archive reads without OCR and manual Evidence preserves actual nonempty page positions',async()=>{
 const x=await readResearchArchive(original);assert.deepEqual(x,original.archive_extraction);assert.equal(x.pdf_scan.pages.length,7);const read=await readEvidenceOriginal(original);assert.equal(read.text,x.text);assert.equal(read.unit,'PDF页');assert.equal(read.reference.parser_version,'windows-pdf-scan-crop-v3');assert.deepEqual(evidence.archive_text_reference.positions,[x.pages[0]]);
 const chars=byte=>Buffer.from(x.text,'utf8').subarray(0,byte).toString('utf8').length;
 for(const n of [1,2,3,4,7]){const p=x.pages[n-1];const draft=await prepareEvidenceDraft({title:'合成手工来源',author:'合成',kind:'public_fact',start:chars(p.byte_start),end:chars(p.byte_end),locatorLabel:`PDF第${n}页`,applicableFromMs:1,applicableToMs:null,model:'',promptVersion:''},original,original.scope,'b'.repeat(32),100);assert.equal(draft.fact.archive_text_reference.original_sha256,original.document_sha256);assert.equal(draft.fact.archive_text_reference.parser_version,x.parser_version);assert.deepEqual(draft.fact.archive_text_reference.positions,[p]);assert.equal(draft.fact.locator.byte_start,p.byte_start);assert.equal(draft.fact.locator.byte_end,p.byte_end);}
 for(const n of [5,6]){const p=x.pages[n-1];assert.equal(p.byte_start,p.byte_end);await assert.rejects(prepareEvidenceDraft({title:'不得补字',author:'合成',kind:'public_fact',start:chars(p.byte_start),end:chars(p.byte_end),locatorLabel:`PDF第${n}页`,applicableFromMs:1,applicableToMs:null,model:'',promptVersion:''},original,original.scope,'c'.repeat(32),100));}
});
