import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {createServer} from 'vite';
const folder=process.env.NANFENG_LEGACY_REVIEW_FIXTURE_DIR;
assert.ok(folder,'Generate the current actual public SDK receipts before this consumer contract; no fabricated fallback');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
after(()=>server.close());
const {validateReviewPreview,validateReviewProof}=await server.ssrLoadModule('/src/brokerCashOrderReview.ts');
for(const [name,count] of [['legacy-dividend-sdk.json',1],['legacy-mixed-sdk.json',2]]){
 const dto=JSON.parse(readFileSync(join(folder,name),'utf8'));
 test('actual SDK '+name+' complete review proof is accepted without cash calculation',async()=>{
  assert.equal(dto.source_layer,'actual public SDK, not Native Runtime or App');assert.equal(dto.preview.same_clock_events.length,count);
  const {effective_ms,...origin}=dto.preview.provenance;
  validateReviewPreview(dto.preview,origin,dto.preview.reason,dto.proof.confirmed_ms);
  assert.deepEqual(await validateReviewProof(dto.proof,dto.preview,dto.proof.owner,dto.proof.confirmed_ms),dto.proof);
  for(const mutate of [p=>{p.order_domain='foreign-domain'},p=>{p.same_clock_events[0].event.action.fact.order_domain='foreign-domain'},p=>{p.unexpected_field=true}]){
   const altered=structuredClone(dto.preview);mutate(altered);assert.throws(()=>validateReviewPreview(altered,origin,dto.preview.reason,dto.proof.confirmed_ms));
  }
  await assert.rejects(()=>validateReviewProof({...dto.proof,owner:'different-owner'},dto.preview,dto.proof.owner,dto.proof.confirmed_ms));
 });
}
