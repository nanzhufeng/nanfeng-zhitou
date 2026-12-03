import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {parseChart,parsePublicSessionReceipt,publicMarketRequest,quoteKey,chartSymbol} from './publicMarket.ts';
const body=readFileSync(new URL('./fixtures/extended-market-20261101/BRK-B-yahoo.json',import.meta.url),'utf8');
const fetched=Date.parse('2026-11-01T15:19:16Z');
test('a real Yahoo BRK-B fallback serves the existing Tencent BRK.B identity',()=>{
 assert.equal(quoteKey({symbol:'BRK.B',venue:'US'}),'usBRK.B');
 assert.equal(chartSymbol({symbol:'BRK.B',venue:'US'}),'BRK-B');
 const receipt=parsePublicSessionReceipt(body,'BRK.B',fetched);
 assert.equal(receipt.regular.price,'542.49');
 assert.match(receipt.regular.source,/Yahoo/);
 assert.equal(receipt.sessions.post.price,'543.3');
 assert.deepEqual(parsePublicSessionReceipt(body,'BRK-B',fetched),receipt);
 assert.equal(parseChart(body,'BRK.B',fetched,'1d').price,'542.49','the same cached fallback also remains valid for chart consumers');
});
test('class-share compatibility never accepts a different class or base company',()=>{
 for(const symbol of ['BRK.A','BRK-A','BRK','AAPL'])assert.throws(()=>parsePublicSessionReceipt(body,symbol,fetched),/行情证券/);
});
test('the real request boundary sends Yahoo the class-share chart identity',async()=>{
 const priorWindow=globalThis.window,priorTauri=globalThis.isTauri,calls=[];
 globalThis.isTauri=true;globalThis.window={__TAURI_INTERNALS__:{invoke:async(command,{request})=>{calls.push({command,request});return{body,fetchedMs:fetched}}}};
 try{
  const reply=await publicMarketRequest({action:'sessions',symbol:'BRK.B',range:'1d'},true);
  assert.deepEqual(calls,[{command:'public_market_request',request:{action:'sessions',symbol:'BRK-B',range:'1d'}}]);
  assert.equal(parsePublicSessionReceipt(reply.body,'BRK.B',reply.fetchedMs).regular.price,'542.49');
 }finally{if(priorWindow===undefined)delete globalThis.window;else globalThis.window=priorWindow;if(priorTauri===undefined)delete globalThis.isTauri;else globalThis.isTauri=priorTauri;}
});
