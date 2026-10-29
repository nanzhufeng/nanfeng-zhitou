import assert from 'node:assert/strict';
import {test} from 'node:test';
import {readResearchDocument} from './researchDocumentRead.ts';
test('Chinese evidence location uses UTF-8 bytes, not character positions',()=>{
 const raw=[...new TextEncoder().encode('甲乙😀丙')];
 const result=readResearchDocument(raw,{byte_start:3,byte_end:10,label:'精确片段'});
 assert.deepEqual(result,{available:true,text:'甲乙😀丙',selection:{before:'甲',excerpt:'乙😀',after:'丙',start:3,end:10,label:'精确片段'}});
});
test('binary, malformed bytes and split characters stay explicitly unavailable',()=>{
 for(const raw of [[255],[256],[-1],[1.5],[],null])assert.equal(readResearchDocument(raw).available,false);
 const raw=[...new TextEncoder().encode('甲乙')];
 for(const [start,end] of [[1,3],[0,4],[-1,3],[0,7],[3,3],[0.5,3]]){
  assert.equal(readResearchDocument(raw,{byte_start:start,byte_end:end,label:'invalid'}).available,false);
 }
});
test('original text preserves BOM, line endings and markup as literal text',()=>{
 const text='\uFEFF甲\r\n<script>x</script>';
 const raw=[...new TextEncoder().encode(text)],snapshot=[...raw];
 assert.deepEqual(readResearchDocument(raw),{available:true,text});
 assert.deepEqual(raw,snapshot);
});
test('full byte span and invalid locator do not silently fall back to another excerpt',()=>{
 const raw=[...new TextEncoder().encode('证据')];
 const result=readResearchDocument(raw,{byte_start:0,byte_end:6,label:'全文'});
 assert.equal(result.selection.excerpt,'证据');
 assert.equal(result.selection.before,'');assert.equal(result.selection.after,'');
 assert.equal(readResearchDocument(raw,null).available,false);
 assert.equal(readResearchDocument(raw,{byte_start:'0',byte_end:6,label:'wrong'}).available,false);
});
