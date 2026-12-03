import assert from 'node:assert/strict';
import {parseChart,parseTencentChart} from './publicMarket.ts';
const fields=Array(84).fill('');Object.assign(fields,{2:'MSFT.OQ',3:'531.87',4:'533.52',30:'2026-10-20 16:00:01',32:'-0.31'});
const tencent=JSON.stringify({code:0,data:{usMSFT:{qt:{usMSFT:fields},data:{date:'20261020',data:['0930 533.28 100','1600 531.87 300']}}}});
const yahoo=JSON.stringify({chart:{error:null,result:[{meta:{symbol:'MSFT',currency:'USD',regularMarketPrice:531.87,previousClose:533.52,regularMarketTime:1792526401},timestamp:[1792503000,1792526400],indicators:{quote:[{close:[533.28,531.87]}]}}]}});
const fetched=Date.parse('2026-10-21T08:00:00Z'),original=JSON.parse;
for(const body of [yahoo,tencent]){
 let decodes=0;JSON.parse=function(...args){decodes++;return original.apply(this,args)};
 let chart;try{chart=parseChart(body,'MSFT',fetched,'1d')}finally{JSON.parse=original}
 assert.equal(chart.price,'531.87');assert.equal(chart.series.length,2);
 assert.equal(decodes,1,'a public chart receipt must not decode the same JSON body twice');
 assert.throws(()=>parseChart(body,'AAPL',fetched,'1d'));
 assert.throws(()=>parseChart(body,'MSFT',fetched-86400000,'1d'));
 assert.equal(parseChart(body,'MSFT',fetched+1000,'1d').fetchedMs,fetched+1000);
}
assert.deepEqual(parseTencentChart(tencent,'MSFT',fetched,'1d'),parseChart(tencent,'MSFT',fetched,'1d'));
assert.throws(()=>parseChart('{bad','MSFT',fetched,'1d'));
console.log('PASS single JSON decode per public chart, unchanged identity/time validation, fresh receipt metadata and direct Tencent API');
