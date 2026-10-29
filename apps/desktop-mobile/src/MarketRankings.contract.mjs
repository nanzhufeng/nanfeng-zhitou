import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {parseRankings} from './publicMarket.ts';
for(const [file,scope] of [['movers-cn','CN'],['movers-us','US'],['sectors-cn','SECTORS_CN']]){
 const raw=JSON.parse(readFileSync(`../../.runtime/public-market-20261021/${file}-probe.json`,'utf8')),rows=parseRankings(JSON.stringify(raw),scope);
 assert.equal(rows.length,10);assert.equal(rows[0].name,raw.data.diff[0].f14);assert.equal(rows[0].change,raw.data.diff[0].f3);
 const bad=structuredClone(raw);bad.data.diff=bad.data.diff.map(row=>({...row,f13:-1}));assert.throws(()=>parseRankings(JSON.stringify(bad),scope));
 const duplicate=structuredClone(raw);duplicate.data.diff=[raw.data.diff[0],raw.data.diff[0],{...raw.data.diff[1],f2:'-'},{...raw.data.diff[2],f3:null}];assert.equal(parseRankings(JSON.stringify(duplicate),scope).length,1);
 assert.throws(()=>parseRankings(JSON.stringify({...raw,rc:1}),scope));
}
assert.deepEqual(parseRankings('{"rc":0,"data":{"total":0,"diff":[]}}','CN'),[]);
console.log('PASS 3 real rankings snapshots; wrong venue, missing values, duplicate rows and service errors rejected');
