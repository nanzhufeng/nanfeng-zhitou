import assert from 'node:assert/strict';
import {test} from 'node:test';
import {parseChart} from './publicMarket.ts';
import {stockMinuteCandles} from './stockIntradaySeries.ts';
import {fixtureFetchedMs,stockIntradayFixture} from '../tests/fixtures/stock-intraday-recent.mjs';

const decode=fixture=>parseChart(JSON.stringify(fixture),'NVDA',fixtureFetchedMs,'intraday');

test('recent charts retain regular, pre and post windows and verified comparison bases on their own dates',()=>{
 const {intraday}=decode(stockIntradayFixture);
 assert.deepEqual(intraday.map(group=>[group.date,group.session,group.baseline]),[
  ['2026-10-20','pre',97],['2026-10-20','regular',97],['2026-10-20','post',100],
  ['2026-10-21','pre',100],['2026-10-21','regular',100],
 ]);
 const latest=intraday.at(-1),post=intraday[2];
 assert.deepEqual(latest.series.map(point=>point.x),[0,1/390,2/390],'opening samples occupy only elapsed exchange time');
 assert.equal(post.series[0].volume,undefined,'zero-filled extended volume is unknown');
 assert.equal(post.series[0].value,101,'most recent completed post-market remains available');
});

test('intraday candle aggregation uses actual OHLC and volume for the selected market day',()=>{
 const latest=decode(stockIntradayFixture).intraday.at(-1);
 for(const minutes of [5,15,30,60]){
  const bars=stockMinuteCandles(latest,minutes);
  assert.equal(bars.length,1);
  assert.deepEqual(bars[0],{x:0,time:latest.start,open:101,high:104,low:100,value:103,volume:600});
 }
});

test('A-share and Hong Kong minute candles anchor after lunch and retain the observed closing sample',()=>{
 for(const [symbol,zone,endClock] of [['600000.SS','Asia/Shanghai','15:00'],['0700.HK','Asia/Hong_Kong','16:10']]){
  const time=clock=>Date.parse(`2026-10-20T${clock}:00+08:00`)/1000;
  const start=time('09:30'),end=time(endClock),afternoon=time('13:00');
  const fixture={chart:{result:[{meta:{symbol,exchangeTimezoneName:zone,dataGranularity:'1m',range:'5d',
   regularMarketPrice:10,regularMarketTime:end,tradingPeriods:[[{start,end}]]},
   timestamp:[time('11:29'),afternoon,end],indicators:{quote:[{open:[10,10,10],high:[11,11,11],low:[9,9,9],close:[10,10,10],volume:[1,2,3]}]}}]}};
  const [session]=parseChart(JSON.stringify(fixture),symbol,end*1000,'intraday').intraday;
  assert.equal(session.series.at(-1).x,1);
  const bars=stockMinuteCandles(session,60);
  assert.equal(bars[1].time,afternoon);
  assert.ok(bars.at(-1).time<end);
  assert.equal(bars.at(-1).volume,3);
 }
});

test('intraday receipts reject unrelated symbols, sampling ranges and unsorted timestamps',()=>{
 assert.throws(()=>parseChart(JSON.stringify(stockIntradayFixture),'AAPL',fixtureFetchedMs,'intraday'),/证券不一致/);
 const range=structuredClone(stockIntradayFixture);
 range.chart.result[0].meta.dataGranularity='5m';
 assert.throws(()=>decode(range),/采样范围/);
 const order=structuredClone(stockIntradayFixture);
 order.chart.result[0].timestamp.reverse();
 assert.throws(()=>decode(order),/时间顺序/);
});
