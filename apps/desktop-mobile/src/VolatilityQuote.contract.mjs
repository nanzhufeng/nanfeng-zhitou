import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {parseVolatilityQuote,newerVolatilityQuote,currentVolatilityQuote} from './volatilityQuote.ts';
const fetched=Date.parse('2026-11-06T17:30:00Z'),time=fetched/1000-900;
const receipt=(meta={})=>JSON.stringify({chart:{result:[{meta:{symbol:'^VIX',regularMarketPrice:20,regularMarketTime:time,chartPreviousClose:25,range:'1d',...meta}}],error:null}});
test('delayed intraday quote retains source timestamp and change against previous close',()=>{
 const q=parseVolatilityQuote(receipt(),'^VIX',fetched);
 assert.equal(q.price,'20');assert.equal(q.change,'-20.00%');assert.equal(q.changeAmount,'-5.00');assert.equal(q.time,time);assert.equal(q.fetchedMs,fetched);assert.equal(q.delayMinutes,15);
});
test('wrong identity, future time and daily receipt cannot become an intraday quote',()=>{
 assert.throws(()=>parseVolatilityQuote(receipt(),'^VXN',fetched));
 assert.throws(()=>parseVolatilityQuote(receipt({regularMarketTime:fetched/1000+301}),'^VIX',fetched));
 assert.throws(()=>parseVolatilityQuote('DATE,OPEN,HIGH,LOW,CLOSE\n11/05/2026,20,20,20,20\n11/06/2026,20,20,20,20','^VIX',fetched));
 assert.throws(()=>parseVolatilityQuote(receipt(),'^GSPC',fetched));
});
test('late response cannot regress quote time; older trading date cannot replace new history',()=>{
 const q=parseVolatilityQuote(receipt(),'^VIX',fetched),old={...q,time:q.time-86400,fetchedMs:fetched+1000};
 assert.equal(newerVolatilityQuote(q,old),q);
 const history={symbol:'^VIX',tradingDate:'2026-11-06',dailyHistory:[{date:'2026-11-06',value:21}],currentQuote:old};
 assert.equal(currentVolatilityQuote(history),undefined);history.currentQuote=q;assert.equal(currentVolatilityQuote(history),undefined);history.tradingDate='2026-11-05';assert.equal(currentVolatilityQuote(history),q);
 assert.deepEqual(history.dailyHistory,[{date:'2026-11-06',value:21}]);
});
test('missing reference does not manufacture a daily change',()=>{
 const q=parseVolatilityQuote(receipt({chartPreviousClose:null}),'^VIX',fetched);assert.equal(q.change,'');assert.equal(q.changeAmount,undefined);
});
test('captured public VIX and VXN receipts are accepted without altering raw values',{skip:!process.env.NANFENG_VOLATILITY_RECEIPTS},()=>{
 const dir=process.env.NANFENG_VOLATILITY_RECEIPTS,probes=JSON.parse(readFileSync(dir+'/iv-source-probe.json','utf8'));
 for(const probe of probes){const q=parseVolatilityQuote(readFileSync(dir+'/'+probe.symbol+'-intraday.json','utf8'),'^'+probe.symbol,probe.fetchedMs);assert.equal(q.price,String(probe.meta.regularMarketPrice));assert.equal(q.time,probe.meta.regularMarketTime);}
});
