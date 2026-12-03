import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
try{
 const {parsePublicSessionReceipt}=await server.ssrLoadModule('/src/publicMarket.ts');
 const {selectPublicQuote}=await server.ssrLoadModule('/src/publicQuoteSelection.ts');
 const {snapshotQuoteValuation}=await server.ssrLoadModule('/src/snapshotQuoteValuation.ts');
 const weekend=Date.parse('2026-11-01T13:00:00Z'),receipt=parsePublicSessionReceipt(readFileSync(new URL('./fixtures/extended-market-20261101/NVDA-tencent.json',import.meta.url),'utf8'),'NVDA',weekend);
 const quote=selectPublicQuote(receipt.regular,receipt.sessions,weekend),position={symbol:'NVDA',venue:'US',currency:'USD',quantity:'2',marketValue:'200',profit:'20',sourceMs:Date.parse('2026-10-30T14:00:00Z')};
 const row=snapshotQuoteValuation([position],{usNVDA:quote},weekend).rows[0];
 assert.equal(row.marketValue,'410.50');assert.equal(row.unrealized,'230.50');
 assert.equal(row.priceMovement,undefined,'Friday movement cannot be called Sunday profit or invented as zero');
 const friday=Date.parse('2026-10-31T00:02:00Z');
 assert.equal(snapshotQuoteValuation([position],{usNVDA:{...quote,fetchedMs:friday}},friday).rows[0].priceMovement,'-16.82','same New York date retains the whole-day movement including postmarket');
 console.log('PASS real receipt -> shared selection -> exact holding value and unrealized P/L; weekend day comparison stays unknown');
}finally{await server.close()}
