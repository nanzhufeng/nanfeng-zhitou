import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {parseRankings} from './publicMarket.ts';
const fixtures=Object.fromEntries(['CN','HK','US','SECTORS_CN'].map(scope=>[scope,readFileSync(new URL(`./fixtures/public-rankings/${scope}.txt`,import.meta.url),'utf8')]));
for(const [scope,body] of Object.entries(fixtures)){
 const rows=parseRankings(body,scope);assert.equal(rows.length,10,scope);assert.ok(rows.every(r=>r.price>0&&Number.isFinite(r.change)&&r.code&&r.name));assert.equal(new Set(rows.map(r=>r.code)).size,10);
 assert.ok(rows.every((r,i)=>!i||rows[i-1].change>=r.change),scope+' sorts percent descending');
}
assert.equal(parseRankings(fixtures.HK,'HK')[0].code,'06681');assert.equal(parseRankings(fixtures.US,'US')[0].code,'OCLTR');assert.equal(parseRankings(fixtures.CN,'CN')[0].code,'301718');
assert.throws(()=>parseRankings(fixtures.HK,'CN'));assert.throws(()=>parseRankings(fixtures.US,'HK'));
assert.throws(()=>parseRankings(fixtures.US+';alert(1)','US'));
assert.throws(()=>parseRankings(fixtures.SECTORS_CN.replace('var S_Finance_bankuai_sinaindustry','var unexpected'),'SECTORS_CN'));
const invalid=JSON.parse(fixtures.HK);invalid.forEach(r=>r.lasttrade='NaN');assert.throws(()=>parseRankings(JSON.stringify(invalid),'HK'));
const duplicate=JSON.parse(fixtures.HK);assert.equal(parseRankings(JSON.stringify([duplicate[0],duplicate[0],{...duplicate[1],symbol:'../invalid'}]),'HK').length,1);
assert.deepEqual(parseRankings('[]','HK'),[]);
console.log('PASS 4 real Sina ranking snapshots, venue validation, safe JSONP, descending ordering, invalid and duplicate rejection');
