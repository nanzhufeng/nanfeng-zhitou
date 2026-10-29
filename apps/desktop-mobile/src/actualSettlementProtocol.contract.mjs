import {after,test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true},appType:'custom'});
after(async()=>server.close());
const protocol=await server.ssrLoadModule('/src/actualSettlementProtocol.ts');
const dto=JSON.parse(readFileSync('../../.runtime/g09-actual-source-native-dto.json','utf8'));
const {validActualPreview,actualReceiptMatches,validActualItem,validActualPage,actualComparisonText,actualAmount}=protocol;
const d=dto.preview.draft;
test('real authenticated Native DTO retains exact cash identity and independent comparison',()=>{
 assert.equal(validActualPreview(dto.preview),true);assert.equal(actualReceiptMatches(dto.receipt,dto.preview),true);
 assert.equal(validActualItem(dto.lookup.item,d.account,d.profile_id),true);
 assert.equal(validActualPage(dto.page,d.account,d.profile_id,null,[null]),true);
 assert.match(actualComparisonText(dto.preview.comparison),/98.*97.75.*0.25/);
 assert.equal(actualAmount(''),null);assert.equal(actualAmount('-98'),'-98');assert.throws(()=>actualAmount('1e2'));
});
test('numeric sequences, wrong cash identity, invented fee and inconsistent comparison scope reject',()=>{
 for(const mutate of [p=>p.boundary.orders.facts=9007199254740993,p=>p.boundary.cash_records=1,p=>p.comparison.cash_event_id='foreign-cash',p=>p.comparison.currency='USD',p=>p.comparison.cutoff_ms=null,p=>p.comparison.knowledge_end='0',p=>p.comparison.amounts[0].unexplained_difference=0,p=>p.comparison.amounts[0].fee_amount='NaN']){
  const p=structuredClone(dto.preview);mutate(p);assert.equal(validActualPreview(p),false);
 }
});
test('confirmation recovery requires whole same-content receipt, not matching ID alone',()=>{
 for(const mutate of [r=>r.frozen.draft.mapping_reason+=' changed',r=>r.frozen.boundary.aliases='0',r=>r.frozen.comparison.amounts[0].actual_amount='99',r=>r.source='foreign-source',r=>r.recorded_ms='0']){
  const r=structuredClone(dto.receipt);mutate(r);assert.equal(actualReceiptMatches(r,dto.preview),false);
 }
 assert.equal(actualReceiptMatches(dto.receipt,dto.preview),true);
});
test('history and current preserve exact profile/account/cash scope and unknown fee',()=>{
 assert.equal(validActualItem(dto.restored.fund_settlement_source_lookup.item,d.account,d.profile_id),true);
 assert.equal(validActualItem(dto.lookup.item,'foreign-account',d.profile_id),false);
 assert.equal(validActualItem(dto.lookup.item,d.account,'foreign-profile'),false);
 const item=structuredClone(dto.lookup.item);item.current.cash_event_id='foreign-cash';assert.equal(validActualItem(item,d.account,d.profile_id),false);
 assert.equal(dto.lookup.item.receipt.frozen.comparison.amounts[0].fee_amount,null);
});
test('bounded history rejects duplicates and non-progressing cursors',()=>{
 assert.equal(validActualPage({rows:[dto.lookup.item,dto.lookup.item],next_before:null},d.account,d.profile_id,null,[null]),false);
 assert.equal(validActualPage({rows:[dto.lookup.item],next_before:dto.receipt.id},d.account,d.profile_id,null,[null]),false);
 assert.equal(validActualPage({rows:Array(31).fill(dto.lookup.item),next_before:null},d.account,d.profile_id,null,[null]),false);
});
test('real Native missing amount and cutoff stay Unknown and null without zero fabrication',()=>{
 assert.equal(validActualPreview(dto.unknown_preview),true);
 assert.equal(dto.unknown_preview.draft.amount,null);assert.equal(dto.unknown_preview.draft.cutoff_ms,null);
 assert.match(actualComparisonText(dto.unknown_preview.comparison),/Unknown/);
 assert.deepEqual(dto.unknown_preview.comparison.amounts,[]);
 assert.deepEqual(dto.unknown_preview.comparison.settlement_ids,[]);
});
