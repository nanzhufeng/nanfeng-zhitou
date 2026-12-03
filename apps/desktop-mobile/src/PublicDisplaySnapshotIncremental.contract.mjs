import assert from 'node:assert/strict';
import {createServer} from 'vite';
const original=Object.getOwnPropertyDescriptor(globalThis,'localStorage'),store=new Map(),writes=[];
const history={body:'public-history:'.padEnd(450000,'h'),fetchedMs:Date.now()},quote={body:'public-quote:205.25',fetchedMs:Date.now()};
store.set('nanfeng.public-display.v1',JSON.stringify({version:1,entries:{history,quote}}));
let fail=false,failIndex=false;
Object.defineProperty(globalThis,'localStorage',{configurable:true,value:{getItem:k=>store.get(k)??null,setItem:(key,value)=>{writes.push({key,size:value.length});if(fail||failIndex&&key==='nanfeng.public-display.v2')throw Error('isolated quota failure');store.set(key,value)},removeItem:key=>store.delete(key)}});
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const settle=()=>new Promise(r=>setTimeout(r,30));
try{
 const cache=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts');
 assert.deepEqual(cache.readPublicSnapshot('history',r=>r),history,'legacy public history remains readable');
 cache.savePublicSnapshot('quote',{...quote,fetchedMs:quote.fetchedMs+1});await settle();
 const offset=writes.length;
 const latest={body:'public-quote:205.26',fetchedMs:quote.fetchedMs+2};cache.savePublicSnapshot('quote',latest);await settle();
 const updateBytes=writes.slice(offset).reduce((n,v)=>n+v.size,0);
 assert.ok(updateBytes<10000,`a tiny new quote must not rewrite unchanged 450KB history; wrote ${updateBytes} chars`);
 const reloaded=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts?restart=1');assert.deepEqual(reloaded.readPublicSnapshot('history',r=>r),history);assert.deepEqual(reloaded.readPublicSnapshot('quote',r=>r),latest);
 fail=true;const retry={body:'public-quote:205.27',fetchedMs:quote.fetchedMs+3};cache.savePublicSnapshot('quote',retry);await settle();assert.deepEqual(cache.readPublicSnapshot('quote',r=>r),retry,'failed persistence retains fresh in-memory display');fail=false;cache.savePublicSnapshot('quote',{...retry});await settle();
 const recovered=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts?restart=2');assert.deepEqual(recovered.readPublicSnapshot('quote',r=>r),retry,'identical receipt retries failed persistence');assert.deepEqual(recovered.readPublicSnapshot('history',r=>r),history);
 store.clear();const old=Object.fromEntries(Array.from({length:16},(_,i)=>['symbol-'+i,{body:'price-'+i,fetchedMs:quote.fetchedMs}]));store.set('nanfeng.public-display.v1',JSON.stringify({version:1,entries:old}));
 const migration=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts?migration=1');assert.deepEqual(migration.readPublicSnapshot('symbol-0',r=>r),old['symbol-0']);failIndex=true;migration.savePublicSnapshot('symbol-15',{...old['symbol-15'],fetchedMs:quote.fetchedMs+1});await settle();assert.ok(store.has('nanfeng.public-display.v1'),'failed migration retains the old projection');const fallback=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts?migration=2');assert.deepEqual(fallback.readPublicSnapshot('symbol-0',r=>r),old['symbol-0']);
 failIndex=false;migration.savePublicSnapshot('symbol-15',{...old['symbol-15'],fetchedMs:quote.fetchedMs+1});await settle();assert.equal(store.has('nanfeng.public-display.v1'),false,'legacy cache is removed only after the new directory commits');
 failIndex=true;const added={body:'new security price',fetchedMs:quote.fetchedMs+2};migration.savePublicSnapshot('new-symbol',added);await settle();
 const interrupted=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts?interrupted=1');assert.equal(interrupted.readPublicSnapshot('symbol-0',r=>r),undefined,'a reused slot must never be interpreted as the evicted security');assert.equal(interrupted.readPublicSnapshot('new-symbol',r=>r),undefined,'an uncommitted new key is not published on restart');assert.deepEqual(interrupted.readPublicSnapshot('symbol-1',r=>r),old['symbol-1']);
 failIndex=false;migration.savePublicSnapshot('new-symbol',{...added});await settle();const resumed=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts?interrupted=2');assert.deepEqual(resumed.readPublicSnapshot('new-symbol',r=>r),added);assert.deepEqual(resumed.readPublicSnapshot('symbol-1',r=>r),old['symbol-1']);assert.ok(store.size<=17,'fixed slots also bound interrupted writes');
 const directory=JSON.parse(store.get('nanfeng.public-display.v2'));const bad=directory.entries.find(([key])=>key==='symbol-1')[1];store.set('nanfeng.public-display.v2.entry.'+bad,'broken public slot');const damaged=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts?damaged=1');assert.equal(damaged.readPublicSnapshot('symbol-1',r=>r),undefined);assert.deepEqual(damaged.readPublicSnapshot('new-symbol',r=>r),added,'one damaged slot does not hide valid public quotes');
 console.log(JSON.stringify({passed:true,updateBytes,legacyHistory:true,restart:true,failedWriteRetry:true,interruptedMigration:true,slotIdentity:true,bounded:true,damagedSlot:true}));
}finally{await server.close();if(original)Object.defineProperty(globalThis,'localStorage',original);else delete globalThis.localStorage}
