import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createServer } from 'vite';
const server = await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {bindOrdinaryAccount,ordinaryAccountBindingsKey:key} = await server.ssrLoadModule('/src/ordinaryAccountBinding.ts');
after(()=>server.close());
const a={authority:'a'.repeat(32),user_id:'b'.repeat(32),username:'原姓名'};
function fixture(){const values=new Map([['ordinary-research-original','unchanged'],['nanfeng.ordinary-watchlist.v1:account%3A%E5%8E%9F%E5%A7%93%E5%90%8D','original-list']]);return {values,getItem:k=>values.get(k)??null,setItem:(k,v)=>values.set(k,v)};}
test('rename, email-independent login and reload keep the original partition and record bytes',()=>{
 const store=fixture(),before=[...store.values];
 assert.equal(bindOrdinaryAccount(store,a),'account:原姓名');
 const index=store.getItem(key);
 assert.equal(bindOrdinaryAccount(store,{...a,username:'新姓名'}),'account:原姓名');
 assert.equal(store.getItem(key),index);
 for(const [k,v] of before)assert.equal(store.getItem(k),v);
 const reopened={getItem:k=>store.getItem(k),setItem:(k,v)=>store.setItem(k,v)};
 assert.equal(bindOrdinaryAccount(reopened,{...a,username:'再次改名'}),'account:原姓名');
});
test('same-name different accounts cannot share a legacy partition; separate accounts stay separate',()=>{
 const store=fixture();bindOrdinaryAccount(store,a);const saved=[...store.values];
 assert.throws(()=>bindOrdinaryAccount(store,{...a,user_id:'c'.repeat(32)}),/同名账号/);
 assert.deepEqual([...store.values],saved);
 assert.equal(bindOrdinaryAccount(store,{...a,user_id:'c'.repeat(32),username:'第二账号'}),'account:第二账号');
 assert.equal(bindOrdinaryAccount(store,a),'account:原姓名');
});
test('corrupt or ambiguous index is never replaced with an empty index',()=>{
 for(const raw of ['{broken',JSON.stringify({version:2,bindings:[]}),JSON.stringify({version:1,bindings:[{owner:`${a.authority}:${a.user_id}`,namespace:'account:原姓名'},{owner:`${a.authority}:${'c'.repeat(32)}`,namespace:'account:原姓名'}]})]){
  const store=fixture();store.setItem(key,raw);const saved=[...store.values];
  assert.throws(()=>bindOrdinaryAccount(store,a));assert.deepEqual([...store.values],saved);
 }
});
test('quota failure or lost write receipt does not report a usable namespace',()=>{
 const store=fixture(),saved=[...store.values];
 assert.throws(()=>bindOrdinaryAccount({getItem:store.getItem,setItem:()=>{throw Error('quota');}},a),/quota/);
 assert.throws(()=>bindOrdinaryAccount({getItem:store.getItem,setItem:()=>{}},a),/未完成/);
 assert.deepEqual([...store.values],saved);
});
