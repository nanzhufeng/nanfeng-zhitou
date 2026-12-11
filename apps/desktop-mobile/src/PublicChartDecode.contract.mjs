import assert from 'node:assert/strict';
import {parseChart,parseTencentChart} from './publicMarket.ts';
import {formatSecurityPrice,formatSecurityQuoteTime,formatStockChartPrice,stockChartIndicators,stockPriceBounds,stockPriceGaps} from './stockChartPresentation.ts';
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
const bars=[['2026-10-19','530','533','535','529','24000.25'],['2026-10-20','533','531','534','530','0']];
const kline=key=>parseTencentChart(JSON.stringify({code:0,data:{usMSFT:{qt:{usMSFT:fields},[key]:bars}}}),'MSFT',fetched,'kday');
assert.equal(kline('qfqday').basis,'adjusted');
assert.equal(kline('day').basis,'raw');
assert.match(kline('day').source,/原始价/);
assert.deepEqual(kline('qfqday').series.map(point=>point.volume),[24000.25,0]);
const asChart=(series,range,basis)=>parseChart(JSON.stringify({code:0,data:{usMSFT:{qt:{usMSFT:fields},...series}}}),'MSFT',fetched,range,basis);
const scaleBars=by=>bars.map(([stamp,open,close,high,low,volume])=>[stamp,...[open,close,high,low].map(value=>String(Number(value)*by)),volume]);
const modes={qfqday:bars,hfqday:scaleBars(2),day:scaleBars(3)};
assert.equal(asChart(modes,'kday','adjusted').series[0].value,533);
assert.equal(asChart(modes,'kday','backward').series[0].value,1066);
assert.equal(asChart(modes,'kday','raw').series[0].value,1599);
assert.throws(()=>asChart({day:bars},'kday','backward'),/所选复权口径/);
assert.throws(()=>asChart({qfqday:bars},'kday','raw'),/所选复权口径/);
assert.throws(()=>asChart({data:{date:'20261020',data:['0930 533.28 100']}},'1d','adjusted'),/只提供原始价/);
const monthBars=[['2026-07-31','10','15','16','8','30'],['2026-08-31','15','14','20','13','40'],['2026-09-30','14','17','18','11','10'],['2026-10-20','17','18','20','16','0.00']];
const quarters=asChart({hfqmonth:monthBars},'kquarter','backward');
assert.deepEqual(quarters.series.map(({open,high,low,value,volume})=>[open,high,low,value,volume]),[[10,20,8,17,80],[17,20,16,18,0]]);
assert.equal(quarters.basis,'backward');
assert.match(quarters.source,/后复权.*同口径月线汇总/);
const signedMonths=[['2026-07-31','-2','-1','0','-3','10'],['2026-08-31','-1','0','1','-2','10'],['2026-09-30','0','1','2','0','10']];
const signed=asChart({qfqmonth:signedMonths},'kquarter','adjusted');
assert.deepEqual(signed.series.map(({open,high,low,value})=>[open,high,low,value]),[[-2,2,-3,1]]);
assert.ok(stockPriceBounds(signed.series).min<-3);
assert.equal(formatStockChartPrice(-1.25),'-1.25');
assert.equal(formatStockChartPrice(0),'0.00');
assert.throws(()=>asChart({month:signedMonths},'kmonth','raw'),/开高低收/);
const eastmoney={rc:0,data:{code:'MSFT',market:105,klines:['2026-10-19,530,533,535,529,24000','2026-10-20,533,531,534,530,0']}};
const secondary=parseChart(JSON.stringify(eastmoney),'MSFT',fetched,'kday','adjusted');
assert.equal(secondary.basis,'adjusted');
assert.equal(secondary.price,'','historical alternate must not replace the quote');
assert.deepEqual(secondary.series.map(({value,volume})=>[value,volume]),[[533,24000],[531,0]]);
assert.match(secondary.source,/东方财富 · 前复权/);
assert.throws(()=>parseChart(JSON.stringify(eastmoney),'CSIQ',fetched,'kday','adjusted'),/证券/);
assert.throws(()=>parseChart(JSON.stringify(eastmoney),'MSFT',fetched,'1d','adjusted'),/所选复权口径/);
assert.throws(()=>parseChart(JSON.stringify({...eastmoney,data:{...eastmoney.data,klines:['2026-10-20,530,533,535,531,100']}}),'MSFT',fetched,'kday','adjusted'),/开高低收/);
const fullYear=Array.from({length:12},(_,i)=>[`2025-${String(i+1).padStart(2,'0')}-25`,'12','13','14','10','2']);
assert.deepEqual(asChart({month:fullYear},'kyear','raw').series.map(({open,high,low,value,volume})=>[open,high,low,value,volume]),[[12,14,10,13,24]]);
assert.throws(()=>asChart({month:fullYear.filter((_,i)=>i!==5)},'kyear','raw'),/月线不足/);
const fiveDays=asChart({data:[{date:'20261020',data:['0930 533.28 100','0931 533.20 150']},{date:'20261019',data:['0930 534.00 100']}]},'5d');
assert.deepEqual(fiveDays.series.map(point=>[point.sessionDate,point.value]),[['20261019',534],['20261020',533.28],['20261020',533.2]]);
assert.ok(fiveDays.series.every(point=>point.volume===undefined),'unverified intraday counters must stay out of per-sample volume');
assert.equal(formatSecurityPrice('278.59000000000003','US'),'278.59');
assert.equal(formatSecurityPrice('2.943000000000001','CN'),'2.943');
assert.equal(formatSecurityPrice(undefined,'US'),'—');
assert.equal(formatSecurityQuoteTime('2026-10-20 08:21','America/New_York',Date.parse('2026-10-20T12:30:00Z')),'08:21');
assert.equal(formatSecurityQuoteTime('2026-10-19 08:21','America/New_York',Date.parse('2026-10-20T12:30:00Z')),'2026-10-19 08:21');
const indicators=stockChartIndicators(Array.from({length:40},(_,i)=>({x:i/39,value:10+i})));
assert.deepEqual(indicators[19].averages,[27,24.5,19.5]);
assert.equal(indicators[32].macd,undefined);
assert.ok(Number.isFinite(indicators[39].macd.histogram));
// A touch at the far edge closes the zone; a wick returning only part way
// leaves precisely the still-open price interval. The same rule mirrors down.
const bands=(ranges)=>stockPriceGaps(ranges.map(([low,high],i)=>({x:i/4,low,high,value:(low+high)/2})))
 .map(({direction,previous,formed,start,end,bottom,top})=>[direction,previous,formed,start,end,bottom,top]);
assert.deepEqual(bands([[90,100],[130,140],[116,135],[100,140]]),[
 ['up',0,.25,.25,.5,100,130],['up',0,.25,.5,.75,100,116],
]);
assert.deepEqual(bands([[130,140],[90,100],[95,118],[80,130]]),[
 ['down',0,.25,.25,.5,100,130],['down',0,.25,.5,.75,118,130],
]);
assert.deepEqual(bands([[90,100],[130,140],[85,95]]),[
 ['up',0,.25,.25,.5,100,130],['down',.25,.5,.5,1,95,130],
]);
assert.deepEqual(bands([[90,100],[100,120]]),[],'touching adjacent candles do not form a gap');
console.log('PASS single JSON decode per public chart, unchanged identity/time validation, fresh receipt metadata and direct Tencent API');
