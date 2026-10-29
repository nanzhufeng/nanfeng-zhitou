import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const store=await server.ssrLoadModule('/src/ordinaryWatchlistStore.ts');
after(()=>server.close());
test('ordinary export snapshots the authoritative scope under the same lock without writing',async()=>{
 const expected={version:1,revision:4,entries:[{id:'US:ONE:USD:stock',symbol:'ONE',name:'One',venue:'US',currency:'USD',kind:'stock',changed_ms:123}]};
 let locked=false,reads=0;const locks={request:async(key,fn)=>{assert.equal(key,store.ordinaryWatchlistKey('guest'));locked=true;try{return await fn()}finally{locked=false}}};
 const storage={getItem:key=>{assert.ok(locked);assert.equal(key,store.ordinaryWatchlistKey('guest'));reads++;return JSON.stringify(expected)},setItem:()=>assert.fail('export must not write')};
 assert.equal(typeof store.snapshotOrdinaryWatchlist,'function');
 assert.deepEqual(await store.snapshotOrdinaryWatchlist(storage,locks,'guest',()=>true),expected);assert.equal(reads,1);
 await assert.rejects(()=>store.snapshotOrdinaryWatchlist(storage,locks,'guest',()=>false),/范围/);
 await assert.rejects(()=>store.snapshotOrdinaryWatchlist(storage,undefined,'guest',()=>true),/安全锁/);
});
