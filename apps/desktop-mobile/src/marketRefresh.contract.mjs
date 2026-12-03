import assert from 'node:assert/strict';
import {test} from 'node:test';
import {startMarketPolling,chartRefreshMs} from './marketRefresh.ts';
test('market polling updates, pauses offline/background, backs off, resumes and disposes without overlap',async t=>{
 const document=new EventTarget(),window=new EventTarget();document.visibilityState='visible';
 globalThis.document=document;globalThis.window=window;Object.defineProperty(globalThis,'navigator',{value:{onLine:true},configurable:true});
 t.mock.timers.enable({apis:['setTimeout']});
 let calls=0,finish;const stop=startMarketPolling(()=>{calls++;return new Promise(resolve=>finish=resolve)},5_000);
 const flush=async()=>{await Promise.resolve();await Promise.resolve()};
 assert.equal(calls,1);t.mock.timers.tick(60_000);assert.equal(calls,1,'in-flight request must not overlap');
 finish(true);await flush();t.mock.timers.tick(4_999);assert.equal(calls,1);t.mock.timers.tick(1);assert.equal(calls,2);
 finish(false);await flush();t.mock.timers.tick(14_999);assert.equal(calls,2);t.mock.timers.tick(1);assert.equal(calls,3,'first failure retries after 15 seconds');
 finish(false);await flush();t.mock.timers.tick(29_999);assert.equal(calls,3);t.mock.timers.tick(1);assert.equal(calls,4);
 document.visibilityState='hidden';document.dispatchEvent(new Event('visibilitychange'));finish(true);await flush();t.mock.timers.tick(900_000);assert.equal(calls,4);
 document.visibilityState='visible';document.dispatchEvent(new Event('visibilitychange'));assert.equal(calls,5,'resume fetches immediately');
 navigator.onLine=false;window.dispatchEvent(new Event('offline'));finish(true);await flush();t.mock.timers.tick(900_000);assert.equal(calls,5);
 navigator.onLine=true;window.dispatchEvent(new Event('online'));assert.equal(calls,6);stop();finish(true);await flush();t.mock.timers.tick(900_000);window.dispatchEvent(new Event('online'));assert.equal(calls,6);
 assert.equal(chartRefreshMs(['MSFT'],'1d'),15_000);assert.equal(chartRefreshMs(['MSFT'],'1mo'),300_000);assert.equal(chartRefreshMs(['^VIX','^VXN'],'1mo'),900_000);
});
test('resume while a request is in flight queues one fresh read immediately after completion',async t=>{
 const document=new EventTarget(),window=new EventTarget();document.visibilityState='visible';globalThis.document=document;globalThis.window=window;Object.defineProperty(globalThis,'navigator',{value:{onLine:true},configurable:true});t.mock.timers.enable({apis:['setTimeout']});
 const reasons=[];let finish;const stop=startMarketPolling(reason=>{reasons.push(reason);return new Promise(resolve=>finish=resolve)},5000);
 try{document.visibilityState='hidden';document.dispatchEvent(new Event('visibilitychange'));document.visibilityState='visible';document.dispatchEvent(new Event('visibilitychange'));window.dispatchEvent(new Event('focus'));assert.equal(reasons.length,1);finish(true);await Promise.resolve();await Promise.resolve();assert.equal(reasons.length,2,'foreground recovery must not wait for another timer after an old in-flight response');assert.equal(reasons[1],'resume');}finally{stop();finish(true)}
});
test('window focus requests a fresh read even without a visibility transition',async t=>{
 const document=new EventTarget(),window=new EventTarget();document.visibilityState='visible';globalThis.document=document;globalThis.window=window;Object.defineProperty(globalThis,'navigator',{value:{onLine:true},configurable:true});t.mock.timers.enable({apis:['setTimeout']});let calls=0;const stop=startMarketPolling(async()=>{calls++},5000);await Promise.resolve();window.dispatchEvent(new Event('focus'));assert.equal(calls,2);stop();
});
