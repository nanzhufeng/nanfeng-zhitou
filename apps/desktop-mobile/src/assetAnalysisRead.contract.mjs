import assert from 'node:assert/strict';
import {test} from 'node:test';
import {sameAssetScope,assetObservations,analysisStart} from './assetAnalysisRead.ts';
const query={currency:'USD',at_ms:Date.UTC(2026,9,5),known_ms:1000,valuation_policy:'trade_date_v2',market_offset:480,market_max_age:300000,fx_max_age:300000};
const current={query,rows:[{account:'a',currency:'USD'},{account:'b',currency:'USD'}]};
test('scope comparison rejects missing accounts even when a duplicate replaces one',()=>{
 assert.equal(sameAssetScope(current,{query,rows:[{account:'a',currency:'USD'},{account:'a',currency:'USD'}]}),false);
 assert.equal(sameAssetScope(current,{query,rows:[...current.rows].reverse()}),true);
});
test('frozen observations exclude future knowledge and future business times',()=>{
 const frozen=(id,q)=>({id,created_ms:1000,report:{...current,query:{...query,...q}}});
 assert.deepEqual(assetObservations(current,[frozen('included',{}),frozen('later-knowledge',{known_ms:1001}),frozen('future',{at_ms:query.at_ms+1})],'全部').map(r=>r.id),['included']);
});
test('month subtraction clamps the day without changing time of day',()=>{
 assert.equal(analysisStart('近1月',Date.UTC(2026,2,31,15,45)),Date.UTC(2026,1,28,15,45));
});
