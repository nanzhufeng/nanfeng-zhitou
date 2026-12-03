import assert from 'node:assert/strict';
import {test} from 'node:test';
import {readFileSync} from 'node:fs';
import {parseQuotes,mergePublicQuotes} from './publicMarket.ts';
const fixture=new URL('./fixtures/public-hk-route-20261102/',import.meta.url),provenance=JSON.parse(readFileSync(new URL('provenance.json',fixture)));
const bodies=[1,2].map(i=>readFileSync(new URL(`quotes-${i}.txt`,fixture),'utf8'));
test('actual Tencent r_hk receipts retain the canonical Hong Kong company/index identity and newest observed tick',()=>{
 const first=parseQuotes(bodies[0],['hk00700','hkHSI'],provenance.fetchedMs[0]),second=parseQuotes(bodies[1],['hk00700','hkHSI'],provenance.fetchedMs[1]);
 assert.equal(first.hk00700.price,'395.400');assert.equal(first.hk00700.previousClose,'383.600');assert.equal(first.hk00700.time,'2026/11/02 13:58:43');assert.equal(second.hkHSI.price,'23450.520');assert.equal(second.hkHSI.change,'+0.67%');assert.equal(second.hkHSI.time,'2026/11/02 13:58:50');
 const reordered=bodies[0].split(';').reverse().join(';');assert.equal(parseQuotes(reordered,['hk00700'],provenance.fetchedMs[0]).hk00700.price,'395.400','delayed alias cannot overwrite a newer tick in a mixed response');assert.equal(mergePublicQuotes(second,first).hkHSI.price,'23450.520');
 const wrong=bodies[0].replace(/~00700~/g,'~09988~');assert.equal(parseQuotes(wrong,['hk00700'],provenance.fetchedMs[0]).hk00700,undefined,'response company must match requested identity');assert.equal(parseQuotes(bodies[0],['us00700'],provenance.fetchedMs[0]).us00700,undefined);
});
