import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Synthetic HTTP seam; production hooks, request cache and source parsers run unchanged.
const browser=new Window({url:'http://market-fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node','localStorage'])globalThis[name]=name==='window'?browser:browser[name];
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
