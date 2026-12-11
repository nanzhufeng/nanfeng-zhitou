import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {parseChart} from './publicMarket.ts';
for(const [name,range,field] of [['day','kday','qfqday'],['week','kweek','qfqweek'],['month','kmonth','qfqmonth']]){
 const receiptFolder=process.env.NANFENG_STOCK_KLINE_RECEIPTS??'../../.runtime/public-market-20261021';
 const body=readFileSync(`${receiptFolder}/kline-probe-${name}.json`,'utf8'),chart=parseChart(body,'MSFT',Date.now(),range);
 assert.equal(chart.series.length,120);assert.ok(chart.series.every(p=>p.high>=Math.max(p.open,p.value)&&p.low<=Math.min(p.open,p.value)));assert.ok(chart.range.max>=Math.max(...chart.series.map(p=>p.high)));assert.ok(chart.range.min<=Math.min(...chart.series.map(p=>p.low)));
 const broken=JSON.parse(body);broken.data['usMSFT.OQ'][field][0][3]='0';assert.throws(()=>parseChart(JSON.stringify(broken),'MSFT',Date.now(),range));
}
console.log('PASS real provider day/week/month OHLC, axis bounds, bad candle rejection');
