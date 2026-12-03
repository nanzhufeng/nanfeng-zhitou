import assert from 'node:assert/strict';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
try{
 const {snapshotQuoteValuation,eastmoneyQuotePositions}=await server.ssrLoadModule('/src/snapshotQuoteValuation.ts');
 const now=Date.parse('2026-10-30T15:00:01Z'),sourceMs=Date.parse('2026-10-30T14:00:00Z');
 const row={symbol:'NVDA',venue:'US',currency:'USD',quantity:'2',marketValue:'200',profit:'20',sourceMs};
 const quote={price:'110',previousClose:'100',time:'2026-10-30 11:00:00',source:'fixture',fetchedMs:now,change:'+10%',direction:'up'};
 const result=snapshotQuoteValuation([row],{usNVDA:quote},now);
 assert.equal(result.rows[0].marketValue,'220');assert.equal(result.rows[0].unrealized,'40');assert.equal(result.rows[0].profitPercent,'22.22');assert.equal(result.rows[0].priceMovement,'20');assert.equal(result.totals.USD,'220.00');
 for(const change of [{time:'2026-10-30 09:00:00'},{fetchedMs:now+300_001},{time:'2026-10-30 12:00:00'}])assert.equal(snapshotQuoteValuation([row],{usNVDA:{...quote,...change}},now).priced,0);
 assert.equal(snapshotQuoteValuation([{...row,sourceMs:NaN}],{usNVDA:quote},now).priced,0);
 assert.equal(snapshotQuoteValuation([row,{...row,symbol:'MSFT'}],{usNVDA:quote},now).totals.USD,undefined);
 const mixed=snapshotQuoteValuation([row,{...row,symbol:'000001.SZ',venue:'CN',currency:'CNY',sourceMs:Date.parse('2026-10-30T01:00:00Z')}],{usNVDA:quote,sz000001:{...quote,time:'20261030150000'}},now);
 assert.equal(mixed.totals.USD,'220.00');assert.equal(mixed.totals.CNY,'220.00');
 assert.deepEqual(eastmoneyQuotePositions({captured_ms:sourceMs,positions:[{symbol:'000001.SZ',currency:'CNY',quantity:'0'}]}),[]);
 assert.equal(row.marketValue,'200');assert.equal(row.profit,'20');
 const {mergePublicQuotes}=await server.ssrLoadModule('/src/publicMarket.ts');
 const old={...quote,time:'2026-10-30 10:59:59',price:'90',fetchedMs:now+1};
 assert.equal(mergePublicQuotes({usNVDA:quote},{usNVDA:old}).usNVDA.price,'110');
 assert.equal(mergePublicQuotes({usNVDA:quote},{usNVDA:{...quote,fetchedMs:now-1,price:'95'}}).usNVDA.price,'110');
 console.log('PASS snapshot quote valuation: exact amounts, source times, missing quotes, currency separation and no source writes');
}finally{await server.close()}
