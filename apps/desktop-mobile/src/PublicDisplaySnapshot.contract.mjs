import assert from 'node:assert/strict';
import {createServer} from 'vite';
const original=Object.getOwnPropertyDescriptor(globalThis,'localStorage'),store=new Map();let writes=0,failing=false;
Object.defineProperty(globalThis,'localStorage',{configurable:true,value:{getItem:k=>store.get(k)??null,setItem:(k,v)=>{writes++;if(failing)throw Error("isolated storage failure");store.set(k,v)},removeItem:k=>store.delete(k)}});
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
try{const {savePublicSnapshot,readPublicSnapshot}=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts');const body='public-market-series:'.padEnd(40000,'x'),started=performance.now();
for(let i=0;i<50;i++)savePublicSnapshot('synthetic-public-'+i,{body,fetchedMs:Date.now()});
assert.equal(readPublicSnapshot('synthetic-public-49',r=>r.body),body,'fresh data is available before persistence');const elapsed=performance.now()-started;
console.log(JSON.stringify({burstCount:50,bodyChars:body.length,synchronousWrites:writes,synchronousMs:elapsed}));assert.equal(writes,0,'a quote burst must not synchronously serialize and write the entire cache per symbol');
await new Promise(r=>setTimeout(r,30));assert.equal(writes,17,'one bounded burst writes at most 16 changed slots and commits its directory once');const saved=JSON.parse(store.get('nanfeng.public-display.v2'));assert.ok(saved.entries.length<=16);assert.ok([...store.values()].reduce((n,v)=>n+v.length,0)<=1500000);const newest=saved.entries.find(([key])=>key==='synthetic-public-49');assert.equal(JSON.parse(store.get('nanfeng.public-display.v2.entry.'+newest[1])).value.body,body);
const receipt={body:'unchanged-source-receipt',fetchedMs:Date.now()};savePublicSnapshot('same-receipt',receipt);await new Promise(r=>setTimeout(r,30));const settledWrites=writes;
for(let i=0;i<10;i++)savePublicSnapshot('same-receipt',{...receipt});await new Promise(r=>setTimeout(r,30));assert.equal(writes,settledWrites,'returning to an identical verified receipt must not serialize and persist it again');
savePublicSnapshot('same-receipt',{...receipt,fetchedMs:receipt.fetchedMs+1});await new Promise(r=>setTimeout(r,30));assert.equal(writes,settledWrites+2,'a newer receipt writes its slot and directory even if source bytes are unchanged');
failing=true;const retry={body:'retry-after-quota',fetchedMs:Date.now()};savePublicSnapshot('retry',retry);await new Promise(r=>setTimeout(r,30));assert.equal(readPublicSnapshot('retry',r=>r.body),retry.body);failing=false;savePublicSnapshot('retry',{...retry});await new Promise(r=>setTimeout(r,30));const reloaded=await server.ssrLoadModule('/src/publicDisplaySnapshot.ts?retry=verified');assert.equal(reloaded.readPublicSnapshot('retry',r=>r.body),retry.body,'identical receipt retries a failed projection write');
console.log('PASS public display cache: immediate memory, one bounded persistence per burst, newest response retained');
}finally{await server.close();if(original)Object.defineProperty(globalThis,'localStorage',original);else delete globalThis.localStorage}
