import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
let prepareEvidenceDraft;
try{({prepareEvidenceDraft}=await server.ssrLoadModule('/src/researchEvidenceDraft.ts'));}catch(error){await server.close();throw error;}
after(async()=>{await server.close();});
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},id='5'.repeat(32);
const bytes=[...new TextEncoder().encode('甲乙😀丙')];
const original={id:'4'.repeat(32),scope,canonical_source:{archive:'本人原报告'},published_ms:1000,collected_ms:2000,document:bytes,document_sha256:createHash('sha256').update(Buffer.from(bytes)).digest('hex')};
const input={title:'风险原句',author:'原作者',kind:'author_opinion',start:1,end:4,locatorLabel:'中间片段',applicableFromMs:1000,applicableToMs:null,model:'',promptVersion:''};

test('explicit correction creates a new evidence link without mutating the previous record',async()=>{
 const previous={id:'6'.repeat(32),scope,collected_ms:2500,title:'旧观点'};
 const before=structuredClone(previous);
 const r=await prepareEvidenceDraft(input,original,scope,id,3000,previous);
 assert.equal(r.fact.supersedes,previous.id);
 assert.notEqual(r.fact.id,previous.id);
 assert.deepEqual(previous,before);
 for(const invalid of [{...previous,id},{...previous,scope:{...scope,entity:'7'.repeat(32)}},{...previous,collected_ms:4000}])await assert.rejects(()=>prepareEvidenceDraft(input,original,scope,id,3000,invalid));
});
test('manual evidence preserves the original source and creates the exact native envelope and UTF-8 span',async()=>{
 const r=await prepareEvidenceDraft(input,original,scope,id,3000);
 assert.deepEqual(r,{kind:'evidence',fact:{id,scope,original_report_id:original.id,source:original.canonical_source,title:'风险原句',author:'原作者',published_ms:1000,collected_ms:3000,applicable_from_ms:1000,applicable_to_ms:null,locator:{label:'中间片段',byte_start:3,byte_end:10},document:bytes,document_sha256:original.document_sha256,kind:'author_opinion',extraction:'manual',model:null,supersedes:null}});
 assert.notEqual(r.fact.document,original.document);
});
test('wrong owner, altered bytes and future origin are rejected before a draft can be saved',async()=>{
 await assert.rejects(()=>prepareEvidenceDraft(input,original,{...scope,entity:'6'.repeat(32)},id,3000));
 await assert.rejects(()=>prepareEvidenceDraft(input,{...original,document:[65]},scope,id,3000));
 await assert.rejects(()=>prepareEvidenceDraft(input,{...original,collected_ms:4000},scope,id,3000));
 await assert.rejects(()=>prepareEvidenceDraft({...input,applicableToMs:999},original,scope,id,3000));
});
test('split emoji, empty span and binary original do not create a misleading quotation',async()=>{
 for(const [start,end] of [[0,0],[3,4],[2,3],[-1,2],[0,99]])await assert.rejects(()=>prepareEvidenceDraft({...input,start,end},original,scope,id,3000));
 await assert.rejects(()=>prepareEvidenceDraft(input,{...original,document:[255]},scope,id,3000));
});
test('model inference needs explicit provenance and never silently becomes a public fact',async()=>{
 await assert.rejects(()=>prepareEvidenceDraft({...input,kind:'model_inference'},original,scope,id,3000));
 const r=await prepareEvidenceDraft({...input,kind:'model_inference',model:'recorded-model',promptVersion:'recorded-v1'},original,scope,id,3000);
 assert.equal(r.fact.kind,'model_inference');assert.equal(r.fact.extraction,'manual');
 assert.deepEqual(r.fact.model,{model:'recorded-model',prompt_version:'recorded-v1'});
 assert.equal(r.fact.original_report_id,original.id);
 assert.deepEqual(r.fact.source,original.canonical_source);
});
test('an in-flight digest cannot pair changed source bytes with the old hash',async()=>{
 const changing=structuredClone(original),selection={...input};
 const pending=prepareEvidenceDraft(selection,changing,scope,id,3000);
 changing.document[0]=65;changing.canonical_source.archive='changed after preparation';selection.title='changed';
 const r=await pending;
 assert.deepEqual(r.fact.document,bytes);
 assert.deepEqual(r.fact.source,{archive:'本人原报告'});
 assert.equal(r.fact.title,'风险原句');
});
