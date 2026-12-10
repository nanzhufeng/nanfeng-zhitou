import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://fixture.invalid'});
for(const key of ['window','document','HTMLElement','Node','localStorage']){
 Object.defineProperty(globalThis,key,{configurable:true,value:key==='window'?window:window[key]});
}
Object.defineProperty(document,'visibilityState',{configurable:true,value:'visible'});
HTMLElement.prototype.checkVisibility=()=>true;
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {WatchlistSparkline}=await server.ssrLoadModule('/src/WatchlistSparkline.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

async function fixture(symbol,date,times,at,check){
 const now=Date.parse(at),oldNow=Date.now;
 const ticker='us'+symbol,fields=Array(40).fill('');
 fields[3]='101';fields[4]='100';fields[30]=date+'105300';
 const body=JSON.stringify({code:0,data:{[ticker]:{data:{date,data:times.map(([time,price])=>time+' '+price+' 100')},qt:{[ticker]:fields}}}});
 let requests=0;
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='public_market_request'&&args.request.action==='tencentChart'){
   requests++;
   return {body,fetchedMs:now};
  }
  throw Error('Independent live quote unavailable');
 }};
 Date.now=()=>now;
 document.body.replaceChildren();
 const host=document.createElement('div');document.body.appendChild(host);
 const root=createRoot(host);
 try{
  await act(async()=>root.render(h(WatchlistSparkline,{entry:{id:'US:'+symbol,symbol,venue:'US',currency:'USD'},tone:'up'})));
  for(let i=0;i<12;i++)await act(()=>new Promise(r=>setTimeout(r,10)));
  assert.ok(requests,'the watchlist must reach the normal minute chart transport');
  check(host);
 }finally{
  await act(async()=>root.unmount());
  Date.now=oldNow;
  delete globalThis.isTauri;
  delete window.__TAURI_INTERNALS__;
 }
}

test('the regular session keeps its width and only draws timestamped points already traded',async()=>{
 await fixture('MSFT','20261209',[['0910','100'],['0930','101'],['1053','102'],['1056','103']],
  '2026-12-09T15:53:04Z',host=>{
   const line=host.querySelector('polyline');
   assert.ok(line);
   const xs=line.getAttribute('points').split(' ').map(point=>Number(point.split(',')[0]));
   assert.equal(xs.length,2,'premarket points and future points must be excluded');
   assert.equal(xs[0],0);
   assert.ok(Math.abs(xs[1]-184*83/390)<0.01,'83 minutes occupy about one fifth of the session');
   assert.match(host.querySelector('.watchlist-row-trend').title,/2026-12-09.*10:53/);
   assert.equal(host.querySelector('.watchlist-sparkline-reference').getAttribute('x2'),'184');
  });
});

test('a previous session is not painted as the current regular session',async()=>{
 await fixture('NVDA','20261208',[['0930','101'],['1559','102']],'2026-12-09T15:53:04Z',host=>{
  assert.equal(host.querySelector('polyline'),null);
  assert.match(host.textContent,/暂无走势/);
 });
});

test('an early-close day ends the full-width axis at 13:00 Eastern',async()=>{
 await fixture('QQQM','20261127',[['0930','101'],['1200','102'],['1300','103'],['1301','105']],
  '2026-11-27T18:04:00Z',host=>{
   const xs=host.querySelector('polyline').getAttribute('points').split(' ').map(point=>Number(point.split(',')[0]));
   assert.equal(xs.length,3);
   assert.equal(xs.at(-1),184);
   assert.ok(Math.abs(xs[1]-184*150/210)<0.01);
  });
});

test('before today opens, a completed prior session retains its real date',async()=>{
 await fixture('TSM','20261208',[['0930','101'],['1600','102']],'2026-12-09T14:20:00Z',host=>{
  assert.match(host.querySelector('.watchlist-row-trend').title,/2026-12-08.*16:00/);
  assert.match(host.querySelector('polyline').getAttribute('points'),/ 184,/);
 });
});
