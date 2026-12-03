import assert from 'node:assert/strict';
import {createServer} from 'vite';
const server=await createServer({server:{watch:null,hmr:false}});
try {
 const {readPlatformRange,savePlatformRange,visiblePlatformSelection}=await server.ssrLoadModule('/src/assetPlatformRange.ts');
 const data=new Map(),storage={getItem:k=>data.get(k)??null,setItem:(k,v)=>data.set(k,v),removeItem:k=>data.delete(k)};
 assert.deepEqual(readPlatformRange(storage,'one').visible,['ibkr','funds','eastmoney']);
 assert.equal(savePlatformRange(storage,'one',['funds','eastmoney']).ok,true);
 assert.deepEqual(readPlatformRange(storage,'one').visible,['funds','eastmoney']);
 assert.equal(visiblePlatformSelection('ibkr',['funds','eastmoney']),'funds');
 assert.equal(visiblePlatformSelection('funds',['ibkr','eastmoney']),'eastmoney');
 assert.equal(visiblePlatformSelection('eastmoney',['ibkr','funds']),'ibkr');
 assert.deepEqual(readPlatformRange(storage,'two').visible,['ibkr','funds','eastmoney']);
 assert.equal(savePlatformRange(storage,'one',[]).ok,true);
 assert.equal(visiblePlatformSelection('funds',readPlatformRange(storage,'one').visible),null);
 assert.equal(savePlatformRange(storage,'one',['ibkr','funds','eastmoney']).ok,true);
 const bad={...storage,setItem(){throw Error('quota')}};
 assert.equal(savePlatformRange(bad,'one',['funds']).ok,false);
 assert.deepEqual(readPlatformRange(storage,'one').visible,['ibkr','funds','eastmoney']);
 const {portfolioTotal,portfolioSources}=await server.ssrLoadModule('/src/assetPortfolioTotals.ts');
 const sources=[{id:'ibkr',name:'盈透',currency:'USD'},{id:'funds',name:'基金',currency:'CNY',amount:'200.12'},{id:'eastmoney',name:'东方财富',currency:'CNY',amount:'700.01'}];
 assert.equal(portfolioTotal(sources,'CNY',()=>undefined,['funds','eastmoney']).amount,'900.13');
 assert.equal(portfolioTotal(sources,'CNY',()=>undefined,['funds']).amount,'200.12');
 assert.equal(portfolioTotal(sources,'CNY',()=>undefined,[]).amount,undefined);
 assert.equal(portfolioTotal(sources,'CNY',()=>undefined,['ibkr','funds','eastmoney']).amount,undefined);
 const brokenHiddenCache=new Map([['funds:o',{scope:'o',loaded:true,all:[{snapshot:null}]}]]);
 assert.deepEqual(portfolioSources(brokenHiddenCache,'o',undefined,undefined,['eastmoney']).map(s=>s.id),['eastmoney']);
 console.log('PASS platform range: default, hide, next, empty, restore, restart, owner isolation, save failure and exact scoped totals');
}finally{await server.close()}
