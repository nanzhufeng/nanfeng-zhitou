import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'https://fixture.invalid'});
globalThis.document=window.document;
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
after(async()=>{await server.close();await window.happyDOM.close()});
const {discoverVolatilityEvents}=await server.ssrLoadModule('/src/volatilityAutoEvents.ts');
const {calendarDay}=await server.ssrLoadModule('/src/volatilityHistory.ts');
const date='2026-11-20',now=Date.parse('2026-11-21T03:00:00Z');
const path='/rthk/ch/component/k2/1878662-20261121.htm';
const url='https://news.rthk.hk'+path;
const index='<a href="'+path+'?archive_date=2026-11-21">道指低收949點　納指急挫逾5%</a>';
const article=(body,published='2026-11-21 HKT 06:16',canonical=url)=>
 '<link rel="canonical" href="'+canonical+'"><h2 class="itemTitle">道指低收949點，納指急挫逾5%</h2><div class="createddate">'+published+
 '</div><div class="itemFullText">'+body+'</div>';
const supported='美股三大指數急跌，多隻科技股重挫。<br>據報OpenAI收入增長低於內部目標。<br>標普500指數收報6910點，跌幅3.7%。';
const data=(vix,vxn)=>[{date,day:calendarDay(date),vix,vxn}];
function transport(list=index,body=article(supported)){
 const calls=[];
 return {calls,request:async operation=>{
  calls.push(operation);
  return {body:operation.action==='volatilityNewsIndex'?list:body,fetchedMs:now};
 }};
}
test('verified dual closes at or below 30 do not fetch news',async()=>{
 const {request,calls}=transport();
 assert.deepEqual(await discoverVolatilityEvents(data(30,29),now,new Set(),request),[]);
 assert.deepEqual(calls,[]);
});
test('one verified close over 30 produces a sourced Chinese event from the matching market session',async()=>{
 const {request,calls}=transport();
 const [event]=await discoverVolatilityEvents(data(29,31),now,new Set(),request);
 assert.equal(event.date,date);
 assert.equal(event.url,url);
 assert.equal(event.source,'香港电台财经新闻');
 assert.match(event.title,/美股.*科技股/);
 assert.match(event.detail,/科技股下跌/);
 assert.match(event.detail,/报道还转述，OpenAI 的收入增长低于其内部目标/);
 assert.deepEqual(calls,[
  {action:'volatilityNewsIndex',query:'2026-11-21'},
  {action:'volatilityNewsArticle',query:'1878662-20261121'},
 ]);
});
test('foreign links, stale or premature reporting, and headlines without corroborating text yield no event',async()=>{
 for(const [list,body] of [
  [index.replace(path,'https://fixture.invalid'+path),article(supported)],
  [index,article(supported,'2026-11-20 HKT 06:16')],
  [index,article(supported,'2026-11-21 HKT 02:16')],
  [index,article(supported,undefined,'https://fixture.invalid'+path)],
  [index,article('美股三大指數收市下跌。')],
  [index,article('美股三大指數收市下跌。分析師預計科技股大跌。')],
 ]){
  assert.deepEqual(await discoverVolatilityEvents(data(35,40),now,new Set(),transport(list,body).request),[]);
 }
});
test('an existing event date does not run the same discovery again',async()=>{
 const {request,calls}=transport();
 assert.deepEqual(await discoverVolatilityEvents(data(33,null),now,new Set([date]),request),[]);
 assert.deepEqual(calls,[]);
});
