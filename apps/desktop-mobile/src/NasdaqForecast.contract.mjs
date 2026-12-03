import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {readNasdaqForecast}=await server.ssrLoadModule('/src/nasdaqForecast.ts');
after(()=>server.close());
const body=readFileSync(new URL('./fixtures/nasdaq-forecast-20261102/msft-earnings-forecast.json',import.meta.url),'utf8');
const now=Date.parse('2026-11-02T09:16:59Z');
test('exact official forecast keeps four fiscal years and five quarters, with missing metadata explicit',()=>{
 const value=readNasdaqForecast(body,'MSFT',now);
 assert.equal(value.rows.length,9);
 assert.deepEqual(value.rows[0],{kind:'annual',period:'Jun 2027',periodMonth:'2027-06',consensus:'19.71',high:'20.4',low:'18.92',analysts:21,up:5,down:3});
 assert.equal(value.rows[1].low,'22.0','source decimal token is preserved');
 assert.equal(value.rows[4].consensus,'4.84');assert.equal(value.rows[4].periodMonth,'2026-12');
 assert.equal(value.currency,null);assert.equal(value.accountingBasis,null);assert.equal(value.shareBasis,null);assert.equal(value.yearlyAsOf,null);assert.equal(value.quarterlyAsOf,null);assert.equal(value.fetchedMs,now);
 assert.equal(value.captureAllowed,false);assert.equal(value.sourceUrl,'https://api.nasdaq.com/api/analyst/MSFT/earnings-forecast');
});
test('partial forecasts never invent zero, currency, revision history or accounting from the traded stock',()=>{
 const raw=JSON.parse(body);raw.data.yearlyForecast.rows[0].consensusEPSForecast=null;raw.data.quarterlyForecast.rows[0].noOfEstimates=null;
 const value=readNasdaqForecast(JSON.stringify(raw),'MSFT',now);assert.equal(value.rows[0].consensus,null);assert.equal(value.rows[4].analysts,null);assert.equal(value.captureAllowed,false);assert.equal(value.currency,null);assert.ok(!('history' in value));
});
test('foreign symbols, bad status, dates, counts and lossy/exponent values reject instead of masquerading as consensus',()=>{
 assert.throws(()=>readNasdaqForecast(body,'BABA',now),/公司/);
 for(const mutate of [r=>r.status.rCode=403,r=>r.data.symbol='aapl',r=>r.data.yearlyForecast.rows[0].fiscalEnd='Jun 27',r=>r.data.yearlyForecast.rows[0].noOfEstimates=-1,r=>r.data.yearlyForecast.rows.push(r.data.yearlyForecast.rows[0])]){const r=JSON.parse(body);mutate(r);assert.throws(()=>readNasdaqForecast(JSON.stringify(r),'MSFT',now));}
 assert.throws(()=>readNasdaqForecast(body.replace('19.71','1.971e1'),'MSFT',now));
 assert.throws(()=>readNasdaqForecast(body.replace('19.71','19.71000000000000000000000000001'),'MSFT',now));
});
