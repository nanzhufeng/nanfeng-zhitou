import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {prepareOriginalDraft,readOriginalTextFile}=await server.ssrLoadModule('/src/researchOriginalDraft.ts');
after(()=>server.close());
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},id='4'.repeat(32),now=1704153600000;
const input={sourceKind:'archive',source:'本人报告',publishedUtc:'2024-01-01T00:00',text:'甲\n'};
test('original form prepares exact UTF-8 and UTC provenance without publication or authorization',async()=>{
 const r=await prepareOriginalDraft(input,scope,id,now);
 assert.deepEqual(r,{kind:'original',fact:{id,scope,canonical_source:{archive:'本人报告'},published_ms:1704067200000,collected_ms:now,document:[231,148,178,10],document_sha256:createHash('sha256').update(Buffer.from([231,148,178,10])).digest('hex')}});
 assert.equal(input.text,'甲\n');
});
test('unsafe source schemes, credentials and invalid publication times reject before preparation',async()=>{
 for(const source of ['javascript:alert(1)','https://user:secret@example.invalid/report','https://example.invalid/a b','']){
  await assert.rejects(()=>prepareOriginalDraft({...input,sourceKind:'url',source},scope,id,now));
 }
 for(const publishedUtc of ['2024-02-30T00:00','2025-01-01T00:00','2024-01-01','1969-12-31T23:59'])await assert.rejects(()=>prepareOriginalDraft({...input,publishedUtc},scope,id,now));
 const r=await prepareOriginalDraft({...input,sourceKind:'url',source:'https://example.invalid/original'},scope,id,now);
 assert.deepEqual(r.fact.canonical_source,{url:'https://example.invalid/original'});
});
test('body stays lossless and caller scope is not mutated or silently widened',async()=>{
 const text='\uFEFF正文\r\n<script>text</script> ';
 const r=await prepareOriginalDraft({...input,text},scope,id,now);
 assert.equal(new TextDecoder('utf-8',{ignoreBOM:true}).decode(Uint8Array.from(r.fact.document)),text);
 assert.notEqual(r.fact.scope,scope);assert.deepEqual(r.fact.scope,scope);
 for(const text of ['', '  ', '\uD800', '甲'.repeat(349526)])await assert.rejects(()=>prepareOriginalDraft({...input,text},scope,id,now));
 await assert.rejects(()=>prepareOriginalDraft(input,{...scope,entity:'wrong'},id,now));
});
test('local UTF-8 report selection preserves exact bytes and binds source to content hash',async()=>{
 const bytes=Buffer.from('\uFEFF甲\r\n乙\n','utf8');
 const result=await readOriginalTextFile(new File([bytes],'报告.md'));
 assert.equal(result.text,'\uFEFF甲\r\n乙\n');
 assert.match(result.source,/报告\.md/);
 assert.match(result.source,new RegExp(createHash('sha256').update(bytes).digest('hex')));
 const draft=await prepareOriginalDraft({...input,source:result.source,text:result.text},scope,id,now);
 assert.deepEqual(draft.fact.document,[...bytes]);
 await assert.rejects(()=>readOriginalTextFile(new File([Buffer.from([0xff])],'bad.txt')));
 await assert.rejects(()=>readOriginalTextFile(new File(['<html/>'],'bad.html')));
 await assert.rejects(()=>readOriginalTextFile(new File(['x'.repeat(1_048_577)],'large.txt')));
});
