import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewTransport.ts');
after(()=>server.close());
const args={request:{namespace:'guest',security:{id:'US:MSFT:USD:stock'}}};
const wrap=(overview,documents)=>({ordinary_overview_transport:'documents-base64-v1',overview,documents:documents.map(b=>Buffer.from(b).toString('base64'))});
test('overview IPC restores exact binary originals before consumers validate the receipt',async()=>{
 const bytes=[0,255,195,40,13,10,34,92];
 const original={kind:'original',fact:{id:'first',scope:{owner:'guest'},document:{document_index:0},document_sha256:'original hash'}};
 const wire=wrap({research_view:{facts:[structuredClone(original)]},valuation_view:{research:[structuredClone(original)]},cash_view:{snapshots:[]}},[bytes]);
 const response=await readOrdinaryOverview(args,async(command,parameters)=>{
  assert.equal(command,'ordinary_security_overview');assert.equal(parameters.compactDocuments,true);assert.deepEqual(parameters.request,args.request);return wire;
 });
 assert.deepEqual(response.research_view.facts[0].fact.document,bytes);
 assert.deepEqual(response.valuation_view.research[0].fact.document,bytes);
 response.research_view.facts[0].fact.document[0]=99;
 assert.equal(response.valuation_view.research[0].fact.document[0],0,'independent original objects remain independent');
 assert.equal(response.research_view.facts[0].fact.document_sha256,'original hash');
});
test('malformed wire documents fail closed and never reach source validation as empty originals',async()=>{
 for(const change of [w=>w.ordinary_overview_transport='unknown',w=>w.documents[0]='!',w=>w.overview.research_view.facts[0].fact.document.document_index=2,w=>w.overview.research_view.facts[0].fact.document.document_index=-1]){
  const wire=wrap({research_view:{facts:[{kind:'original',fact:{document:{document_index:0}}}]}},[[1,2]]);change(wire);
  await assert.rejects(readOrdinaryOverview(args,async()=>wire));
 }
});
test('large document expansion yields to pending UI work before publishing the complete bytes',async()=>{
 const bytes=Array.from({length:1_000_000},(_,i)=>i%256),wire=wrap({research_view:{facts:[{kind:'original',fact:{document:{document_index:0}}}]}},[bytes]);
 let progressed=false;const timer=setTimeout(()=>{progressed=true},0);
 try{const restored=await readOrdinaryOverview(args,async()=>wire);assert.equal(progressed,true);assert.deepEqual(restored.research_view.facts[0].fact.document,bytes);}finally{clearTimeout(timer)}
});
test('legacy receipt is preserved for clients without the transport extension',async()=>{
 const raw={research_error:'read failed',cash_capture_allowed:false};assert.equal(await readOrdinaryOverview(args,async()=>raw),raw);
});
if(process.env.NANFENG_NATIVE_FINANCIAL_RECEIPT&&process.env.NANFENG_COMPACT_FINANCIAL_RECEIPT)test('actual Rust-encoded Native receipt round-trips every original byte and field',async()=>{
 const raw=JSON.parse(readFileSync(process.env.NANFENG_NATIVE_FINANCIAL_RECEIPT)),wire=JSON.parse(readFileSync(process.env.NANFENG_COMPACT_FINANCIAL_RECEIPT));
 assert.deepEqual(await readOrdinaryOverview(args,async()=>wire),raw);
});
