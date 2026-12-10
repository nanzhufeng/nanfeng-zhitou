import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Synthetic HTTP seam; production hooks, request cache and source parsers run unchanged.
const browser=new Window({url:'http://market-fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node','ResizeObserver','DOMParser','localStorage'])globalThis[name]=name==='window'?browser:browser[name];
globalThis.getComputedStyle=browser.getComputedStyle.bind(browser);
Object.defineProperty(globalThis,'navigator',{value:browser.navigator,configurable:true});globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {usePublicQuotes,usePublicCharts}=await server.ssrLoadModule('/src/usePublicMarket.ts');
const market=await server.ssrLoadModule('/src/publicMarket.ts');
after(async()=>{await server.close();await browser.happyDOM.close();delete globalThis.isTauri});
function quote(price,time='20261102110000'){const fields=Array(60).fill('');Object.assign(fields,{1:'腾讯控股',2:'00700',3:price,4:'500',5:'505',30:time,32:String((Number(price)-500)/5),33:'520',34:'490'});return `v_hk00700="${fields.join('~')}";`;}
test('foreground refresh bypasses the warm quote cache and updates both a quote consumer and a chart header',async()=>{
 const calls=[];let price='510';browser.__TAURI_INTERNALS__={invoke:async(command,{request})=>{assert.equal(command,'public_market_request');calls.push(request);if(request.action!=='quotes')throw Error('Synthetic chart outage');return {body:quote(price),fetchedMs:Date.now()}}};
 function Probe(){const a=usePublicQuotes([{symbol:'0700.HK',venue:'HK'}]),b=usePublicCharts(['0700.HK'],'1d');return h('output',null,JSON.stringify({quote:a.quotes.hk00700?.price,header:b.values['0700.HK']?.price}));}
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{await act(async()=>root.render(h(Probe)));assert.deepEqual(JSON.parse(host.textContent),{quote:'510',header:'510'});price='515';await act(async()=>window.dispatchEvent(new Event('focus')));assert.deepEqual(JSON.parse(host.textContent),{quote:'515',header:'515'});assert.ok(calls.filter(r=>r.action==='quotes').length>=2,'resume must reach the native transport within the existing 5 second cache TTL');}
 finally{await act(async()=>root.unmount());host.remove();}
});

test('ordinary watchlist shows an independent BOATS quote and an explicit missing overnight quote',async t=>{
 const {OrdinaryWatchlist}=await server.ssrLoadModule('/src/OrdinaryWatchlist.tsx');
 const host=document.createElement('div');
 document.body.append(host);
 const root=createRoot(host);
 const now=Date.parse('2026-12-04T02:01:00Z');
 t.mock.method(Date,'now',()=>now);
 const entries=['MSFT','AAPL'].map(symbol=>({id:`US:${symbol}:USD:stock`,symbol,name:symbol,venue:'US',currency:'USD',kind:'stock',changed_ms:1}));
 const calls=[];
 browser.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
  assert.equal(command,'public_market_request');
  calls.push(request);
  const fields=symbol=>Object.assign(Array(84).fill(''),{2:symbol+'.OQ',3:'467.11',4:'476.54',30:'20261203160001',32:'-1.98'});
  if(request.action==='quotes')return {body:entries.map(({symbol})=>`v_us${symbol}="${fields(symbol).join('~')}";`).join(''),fetchedMs:now};
  const symbol=request.symbol.replace(/^us/,'');
  if(request.action==='tencentChart')return {fetchedMs:now,body:JSON.stringify({
   code:0,data:{['us'+symbol]:{qt:{['us'+symbol]:fields(symbol)},pandata:{tag:'after',last:'467.11',
    netchange:'0.00',pct:'0.00',time:'2026-12-03 20:01:00',season:'EST'}}},
  })};
  if(request.action==='overnightQuote'&&symbol==='MSFT')return {fetchedMs:now,body:JSON.stringify({
   symbol,currency:'USD',time:1796349609,price:466.09,referencePrice:467.11,changeRatio:-0.0021836164,
  })};
  throw Error('No other source receipt');
 }};
 const watchlist={state:{view:{revision:1,entries},busy:false,error:''},readonly:true};
 try{
  await act(async()=>root.render(h(OrdinaryWatchlist,{namespace:'isolated-overnight-pair',watchlist,onResearch(){}})));
  const msft=host.querySelector('[data-security-id="US:MSFT:USD:stock"]');
  const aapl=host.querySelector('[data-security-id="US:AAPL:USD:stock"]');
  assert.equal(msft.querySelector('.watchlist-row-price')?.textContent,'467.11');
  assert.equal(msft.querySelector('.watchlist-change-pill')?.textContent,'-1.98%');
  assert.equal(msft.querySelector('.watchlist-extended-change')?.textContent,'-0.22%夜盘');
  assert.equal(msft.querySelector('.watchlist-extended-price')?.textContent,'466.09');
  assert.equal(aapl.querySelector('.watchlist-extended-price')?.textContent,'—');
  assert.equal(aapl.querySelector('.watchlist-extended-change')?.getAttribute('aria-label'),'夜盘暂无报价');
  assert.equal(calls.filter(r=>r.action==='overnightQuote').length,2);
 }finally{
  await act(async()=>root.unmount());
  host.remove();
 }
});
test('older extended session receipts never replace a newer observed price or disappear on a partial response',()=>{
 const regular={price:'100',change:'+1%',direction:'up',time:'20261101160000',fetchedMs:1000,source:'synthetic'};
 const newest={regular,sessions:{post:{session:'post',price:'110',change:'+10%',time:200,fetchedMs:2000,source:'synthetic',referencePrice:'100'}}};
 const late={regular:{...regular,time:'20261031160000',fetchedMs:3000},sessions:{post:{...newest.sessions.post,price:'105',time:190,fetchedMs:3000}}};
 assert.equal(typeof market.mergePublicSessionReceipts,'function','extended receipts require the same monotonic rule as regular quotes');
 const merged=market.mergePublicSessionReceipts(newest,late);assert.equal(merged.regular.time,regular.time);assert.equal(merged.sessions.post.price,'110');assert.equal(market.mergePublicSessionReceipts(merged,{regular,sessions:{}}).sessions.post.price,'110');
});
test('a forced recovery does not reuse a public request that started before recovery',async()=>{
 let release;let calls=0;browser.__TAURI_INTERNALS__={invoke:async()=>{calls++;if(calls===1)await new Promise(r=>release=r);return {body:String(calls),fetchedMs:Date.now()}}};
 const request={action:'quotes',symbols:['hk09988']};const original=market.publicMarketRequest(request);await Promise.resolve();const recovered=market.publicMarketRequest(request,true);release();await original;const result=await recovered;assert.equal(calls,2);assert.equal(result.body,'2');
});

for (const [symbol,tag,label,time,stamp,regularStamp] of [
 ['AMZN','before','盘前','2026-11-02T13:00:00Z','2026-11-02 08:00:00','20261030160000'],
 ['NVDA','after','盘后','2026-11-02T22:00:00Z','2026-11-02 17:00:00','20261102160000'],
]) test(`ordinary watchlist keeps its regular quote distinct from ${tag}`,async t=>{
 browser.localStorage.clear();
 const {OrdinaryWatchlist}=await server.ssrLoadModule('/src/OrdinaryWatchlist.tsx');
 const host=document.createElement('div');
 document.body.append(host);
 const root=createRoot(host);
 const quoteTime=Date.parse(time);
 t.mock.method(Date,'now',()=>quoteTime+60_000);
 const fields=Array(84).fill('');
 Object.assign(fields,{2:symbol+'.OQ',3:'100',4:'95',30:regularStamp,32:'5.26'});
 browser.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
  assert.equal(command,'public_market_request');
  if(request.action==='quotes')return {body:`v_us${symbol}="${fields.join('~')}";`,fetchedMs:Date.now()};
  assert.equal(request.action,'tencentChart');
  return {fetchedMs:Date.now(),body:JSON.stringify({
   code:0,data:{['us'+symbol]:{qt:{['us'+symbol]:fields},pandata:{tag,last:'101',netchange:'1',
    pct:'1',time:stamp,season:'EST'}}},
  })};
 }};
 const entry={id:`US:${symbol}:USD:stock`,symbol,name:'合成证券',venue:'US',currency:'USD',kind:'stock',changed_ms:1};
 const watchlist={state:{view:{revision:1,entries:[entry]},busy:false,error:''},readonly:true};
 try{
  await act(async()=>root.render(h(OrdinaryWatchlist,{namespace:'isolated-session-pair',watchlist,onResearch(){}})));
  const row=host.querySelector(`[data-security-id="${entry.id}"]`);
  assert.ok(row);
  assert.equal(row.querySelector('.watchlist-extended-change')?.textContent,'+1.00%'+label);
  assert.equal(row.querySelector('.watchlist-change-pill')?.textContent,'+5.26%');
  assert.equal(row.querySelector('.watchlist-row-price')?.textContent,'100');
 }finally{
  await act(async()=>root.unmount());
  host.remove();
 }
});

test('ordinary watchlist replaces the prior phase when a night quote returns during premarket',async t=>{
 const {OrdinaryWatchlist}=await server.ssrLoadModule('/src/OrdinaryWatchlist.tsx');
 const host=document.createElement('div');
 document.body.append(host);
 const root=createRoot(host);
 const at=value=>Date.parse(value)/1000;
 const regularTime=at('2026-12-03T21:00:00Z');
 const preStart=at('2026-12-04T09:00:00Z');
 const preEnd=at('2026-12-04T14:30:00Z');
 let now=preStart*1000-1000;
 t.mock.method(Date,'now',()=>now);
 const fields=Object.assign(Array(84).fill(''),{2:'TSLA.OQ',3:'100',4:'90',30:'20261203160000',32:'11.11'});
 let finishNight;
 const calls=[];
 browser.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
  assert.equal(command,'public_market_request');
  calls.push(request);
  const fetchedMs=now;
  if(request.action==='quotes')return {fetchedMs,body:`v_usTSLA="${fields.join('~')}";`};
  if(request.action==='overnightQuote'){
   await new Promise(resolve=>{finishNight=resolve});
   return {fetchedMs,body:JSON.stringify({symbol:'TSLA',currency:'USD',time:preStart-60,price:99,referencePrice:100,changeRatio:-.01})};
  }
  if(request.action==='tencentChart')return {fetchedMs,body:JSON.stringify({
   code:0,data:{usTSLA:{qt:{usTSLA:fields},pandata:{tag:'after',last:'99',netchange:'-1',
    pct:'-1',time:'2026-12-03 19:59:00',season:'EST'}}},
  })};
  assert.equal(request.action,'sessions');
  return {fetchedMs,body:JSON.stringify({chart:{result:[{
   meta:{symbol:'TSLA',regularMarketTime:regularTime,regularMarketPrice:100,previousClose:90,
    exchangeTimezoneName:'America/New_York',currentTradingPeriod:{pre:{start:preStart,end:preEnd}}},
   timestamp:[preStart],indicators:{quote:[{close:[100]}]},
  }]}})};
 }};
 const entry={id:'US:TSLA:USD:stock',symbol:'TSLA',name:'TSLA',venue:'US',currency:'USD',kind:'stock',changed_ms:1};
 const watchlist={state:{view:{revision:1,entries:[entry]},busy:false,error:''},readonly:true};
 const subRow=()=>host.querySelector('.watchlist-extended-change');
 try{
  await act(async()=>root.render(h(OrdinaryWatchlist,{namespace:'isolated-phase-switch',watchlist,onResearch(){}})));
  assert.equal(subRow()?.getAttribute('aria-label'),'夜盘暂无报价');
  assert.equal(typeof finishNight,'function');
  now=preStart*1000;
  await act(async()=>window.dispatchEvent(new Event('focus')));
  assert.equal(subRow()?.textContent,'0.00%盘前');
  assert.ok(calls.some(r=>r.action==='sessions'),'a stale Tencent postmarket quote must allow the premarket fallback');
  await act(async()=>finishNight());
  assert.equal(subRow()?.textContent,'0.00%盘前');
  assert.equal(host.querySelector('.watchlist-change-pill')?.textContent,'+11.11%');
  now=preEnd*1000;
  await act(async()=>window.dispatchEvent(new Event('focus')));
  assert.equal(subRow(),null);
  now=Date.parse('2026-12-05T01:00:00Z'); // Friday 20:00 New York
  await act(async()=>window.dispatchEvent(new Event('focus')));
  assert.equal(subRow(),null);
  assert.equal(calls.filter(r=>r.action==='overnightQuote').length,1);
 }finally{
  await act(async()=>root.unmount());
  host.remove();
 }
});

test('the open watchlist changes at each market boundary without a refresh',async t=>{
 const {OrdinaryWatchlist}=await server.ssrLoadModule('/src/OrdinaryWatchlist.tsx');
 const host=document.createElement('div');
 document.body.append(host);
 const root=createRoot(host);
 const open=Date.parse('2026-12-03T14:30:00Z');
 const post=Date.parse('2026-12-03T21:00:00Z');
 const night=Date.parse('2026-12-04T01:00:00Z');
 const nextPre=Date.parse('2026-12-04T09:00:00Z');
 let now=open-1000;
 t.mock.method(Date,'now',()=>now);
 t.mock.timers.enable({apis:['setTimeout']});
 browser.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
  assert.equal(command,'public_market_request');
  const fields=Object.assign(Array(84).fill(''),{2:'META.OQ',3:'100',4:'95',32:'5.26',
   30:now<post?'20261202160000':'20261203160000'});
  if(request.action==='quotes')return {fetchedMs:now,body:`v_usMETA="${fields.join('~')}";`};
  if(request.action==='overnightQuote')return {fetchedMs:now,body:JSON.stringify({
   symbol:'META',currency:'USD',time:night/1000,price:98,referencePrice:100,changeRatio:-.02,
  })};
  if(request.action!=='tencentChart')throw Error('No quote from other sources');
  const [tag,last,netchange,pct,time]=now<open?['before','101','1','1','2026-12-03 09:29:00']
   :now>=nextPre?['before','100','0','0','2026-12-04 04:00:00']
   :['after','102','2','2','2026-12-03 16:00:00'];
  return {fetchedMs:now,body:JSON.stringify({code:0,data:{usMETA:{
   qt:{usMETA:fields},pandata:{tag,last,netchange,pct,time,season:'EST'},
  }}})};
 }};
 const entry={id:'US:META:USD:stock',symbol:'META',name:'META',venue:'US',currency:'USD',kind:'stock',changed_ms:1};
 const watchlist={state:{view:{revision:1,entries:[entry]},busy:false,error:''},readonly:true};
 const label=()=>host.querySelector('.watchlist-extended-change')?.textContent;
 const extendedPrice=()=>host.querySelector('.watchlist-extended-price')?.textContent;
 const passBoundary=async boundary=>{
  await act(async()=>{now=boundary-1000;window.dispatchEvent(new Event('focus'));});
  // Only the clock timer fires at the boundary. No refresh, visibility or focus event.
  await act(async()=>{now=boundary;t.mock.timers.tick(1000);});
  assert.equal(host.querySelector('.watchlist-row-price')?.textContent,'100');
  assert.equal(host.querySelector('.watchlist-change-pill')?.textContent,'+5.26%');
 };
 try{
  await act(async()=>root.render(h(OrdinaryWatchlist,{namespace:'isolated-whole-session-clock',watchlist,onResearch(){}})));
  assert.equal(label(),'+1.00%盘前');
  assert.equal(extendedPrice(),'101');
  await passBoundary(open);
  assert.equal(label(),undefined);
  assert.equal(extendedPrice(),undefined);
  await passBoundary(post);
  assert.equal(label(),'+2.00%盘后');
  assert.equal(extendedPrice(),'102');
  await passBoundary(night);
  assert.equal(label(),'-2.00%夜盘');
  assert.equal(extendedPrice(),'98');
  await passBoundary(nextPre);
  assert.equal(label(),'0.00%盘前');
  assert.equal(extendedPrice(),'100');
 }finally{
  await act(async()=>root.unmount());
  host.remove();
 }
});

test('volatility closes and official events update together and an event-feed outage retains verified history',async t=>{
 const now=Date.parse('2026-12-12T10:00:00Z');
 t.mock.method(Date,'now',()=>now);
 const {parseFedVolatilityEvents}=await server.ssrLoadModule('/src/volatilityEvents.ts');
 const statement=(date,published,host='www.federalreserve.gov')=>`<item><title>Federal Reserve issues FOMC statement</title><link>https://${host}/newsevents/pressreleases/monetary${date}a.htm</link><pubDate>${published}</pubDate></item>`;
 const old=statement('20261028','Wed, 28 Oct 2026 18:00:00 GMT');
 const current=statement('20261209','Wed, 09 Dec 2026 19:00:00 GMT');
 const unsafe=statement('20261209','Wed, 09 Dec 2026 19:00:00 GMT','example.invalid');
 const future=statement('20270127','Wed, 27 Jan 2027 19:00:00 GMT');
 const xml=items=>`<rss><channel>${items}</channel></rss>`;
 assert.deepEqual(parseFedVolatilityEvents(xml(unsafe+future+current),now).map(event=>event.id),['fed-20261209']);

 let stage=0,releaseFeed;
 const requests=[];
 browser.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
  assert.equal(command,'public_market_request');
  if(request.action==='volatilityEvents'){
   requests.push(request.action);
   if(stage===2)throw Error('event source offline');
   if(stage===1)await new Promise(resolve=>{releaseFeed=resolve;});
   return {fetchedMs:now,body:xml(stage===0?old:current)};
  }
  if(request.action!=='chart'||!['^VIX','^VXN'].includes(request.symbol))throw Error('unneeded public source');
  requests.push(request.symbol);
  const vix=request.symbol==='^VIX';
  const rows=['DATE,OPEN,HIGH,LOW,CLOSE','12/07/2026,,,,29',`12/08/2026,,,,${vix?31:32}`];
  if(stage>=1)rows.push(`12/09/2026,,,,${vix?42:36}`);
  if(stage>=2)rows.push(`12/10/2026,,,,${vix?45:38}`);
  return {fetchedMs:now,body:rows.join('\n')};
 }};
 function Probe(){
  const history=usePublicCharts(['^VIX','^VXN'],'5y',true,true);
  return h('output',null,JSON.stringify({
   date:history.chartValues['^VIX']?.tradingDate,
   ids:history.volatilityEvents.map(event=>event.id),
  }));
 }
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const output=()=>JSON.parse(host.textContent);
 const resume=()=>window.dispatchEvent(new Event('nanfeng:app-resume'));
 try{
  await act(async()=>root.render(h(Probe)));
  assert.deepEqual(output(),{date:'2026-12-08',ids:['fed-20261028']});
  stage=1;
  await act(async()=>resume());
  assert.deepEqual(requests.slice(-3),['volatilityEvents','^VIX','^VXN']);
  assert.deepEqual(output(),{date:'2026-12-08',ids:['fed-20261028']},'new close waits for its accompanying event read');
  await act(async()=>releaseFeed());
  assert.deepEqual(output(),{date:'2026-12-09',ids:['fed-20261028','fed-20261209']});
  stage=2;
  await act(async()=>resume());
  assert.deepEqual(output(),{date:'2026-12-10',ids:['fed-20261028','fed-20261209']});
 }finally{await act(async()=>root.unmount());host.remove();}
});
