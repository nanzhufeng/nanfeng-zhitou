import assert from 'node:assert/strict';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
try{
 const {snapshotQuoteValuation,ibkrQuotePositions,eastmoneyQuotePositions}=await server.ssrLoadModule('/src/snapshotQuoteValuation.ts');
 const {ibkrMarketAccount,eastmoneyMarketAccount}=await server.ssrLoadModule('/src/accountMarketValuation.ts');
 const now=Date.parse('2026-10-30T15:00:01Z'),q={price:'110',previousClose:'105',time:'2026-10-30 11:00:00',source:'synthetic',fetchedMs:now};
 const s={currency:'USD',source_date:'2026-10-30',source_time:'10:00',securities_value:'200',positions:[{symbol:'SYN',quantity:'2',market_value:'200',profit:'20'}],account_summary:{source_date:'2026-10-30',source_time:'10:01',net_asset:'170',securities_value:'200',floating_profit:'18',cash_balance:'-30',financing:'30'}};
 const a=ibkrMarketAccount(s,snapshotQuoteValuation(ibkrQuotePositions(s),{usSYN:q},now));
 assert.equal(Number(a.total),190,'same-day separately timed snapshots with an explicitly reconciled securities baseline must update');assert.equal(Number(a.securities),220);assert.equal(a.today,'10');assert.equal(a.summary.cash_balance,'-30');assert.equal(a.summary.financing,'30');assert.equal(a.complete,false,'different source times remain a partial estimate');
 const changed={...s,securities_value:'201',account_summary:{...s.account_summary,securities_value:'201'}};assert.equal(ibkrMarketAccount(changed,snapshotQuoteValuation(ibkrQuotePositions(changed),{usSYN:q},now)).total,'170','unreconciled balances cannot re-anchor NAV');
 const crossDay={...s,account_summary:{...s.account_summary,source_date:'2026-10-29'}};assert.equal(ibkrMarketAccount(crossDay,snapshotQuoteValuation(ibkrQuotePositions(crossDay),{usSYN:q},now)).total,'170');
 const pair={...s,securities_value:'200',positions:[{symbol:'SYN',quantity:'1',market_value:'100',profit:'10'},{symbol:'OTHER',quantity:'1',market_value:'100',profit:'10'}]};
 const partial=ibkrMarketAccount(pair,snapshotQuoteValuation(ibkrQuotePositions(pair),{usSYN:q},now));assert.equal(partial.total,'170','cross-time reconciled subtotals require every position to be repriced, not a partial delta');assert.equal(partial.estimated,false);
 const fullPair=ibkrMarketAccount(pair,snapshotQuoteValuation(ibkrQuotePositions(pair),{usSYN:q,usOTHER:{...q,price:'100'}},now));assert.equal(Number(fullPair.total),180);
 const newerAccount={...s,account_summary:{...s.account_summary,source_time:'23:50'}};
 const olderQuote={...q,time:'2026-10-30 10:03:00'};
 const beforeAccount=ibkrMarketAccount(newerAccount,snapshotQuoteValuation(ibkrQuotePositions(newerAccount),{usSYN:olderQuote},Date.parse('2026-10-30T16:05:00Z')));
 assert.equal(beforeAccount.total,'170','a quote older than the newer account summary cannot update account NAV');assert.equal(beforeAccount.estimated,false);
 const mixedTime={...pair,account_summary:{...pair.account_summary,source_time:'23:50'}};const mixed=ibkrMarketAccount(mixedTime,snapshotQuoteValuation(ibkrQuotePositions(mixedTime),{usSYN:{...q,time:'2026-10-30 12:00:00'},usOTHER:olderQuote},Date.parse('2026-10-30T16:05:00Z')));assert.equal(mixed.total,'170','one quote filtered by newer account time leaves cross-time coverage incomplete');assert.equal(mixed.estimated,false);
 const em={captured_ms:Date.parse('2026-10-30T02:00:00Z'),total_wan:'1.25',securities_wan:'0.18',profit_cny:'20',available_cny:'10700',positions:[{symbol:'00883.HK',currency:'HKD',quantity:'100',market_value:'2000',profit:'20'}]};
 const fx={rate:()=> '0.9',historicalRate:()=>undefined};
 const before=JSON.stringify(em);
 for(const [price,total,securities]of [['21','12590.00','1890.00'],['22','12680.00','1980.00']]){
  const m=snapshotQuoteValuation(eastmoneyQuotePositions(em),{hk00883:{...q,price,previousClose:'20',time:'2026-10-30 15:00:00'}},now),p=eastmoneyMarketAccount(em,m,fx);
  assert.equal(Number(p.total),Number(total));assert.equal(Number(p.securities),Number(securities));assert.equal(p.complete,false,'unavailable baseline FX must not claim full FX coverage');assert.equal(p.estimated,true);assert.equal(Number(p.today),Number(price==='21'?'90':'180'));assert.match(p.reason,/汇率/);
 }
 assert.equal(JSON.stringify(em),before);console.log('PASS safe same-day reconciled NAV and price-only foreign movement without fabricating historical FX');
}finally{await server.close()}
