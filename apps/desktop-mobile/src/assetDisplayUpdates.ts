// Private, grant-scoped memory only. Successful source writes notify summaries.
const stores=new WeakMap<Map<string,unknown>,{revision:number;listeners:Set<()=>void>}>();
import type {MonthRaw} from './BrokerMonthSettings';
import {validateStatement,type StatementDisplay} from './brokerStatement';
export type BrokerTotalSource={scope:string;raw:MonthRaw;data:StatementDisplay};
export function rememberBrokerTotal(cache:Map<string,unknown>,key:string,value:unknown){
 if(!key.startsWith('ibkr:'))return;
 if(key.endsWith(':prices')){const prices=value as {rawId?:string};if(prices?.rawId)cache.set(key+':'+prices.rawId,value);return;}
 const next=value as BrokerTotalSource;if(!next?.raw||key!=='ibkr:'+next.scope)return;
 try{validateStatement(next.data,next.raw)}catch{return;}
 const totalKey='ibkr-totals:'+next.scope,prior=cache.get(totalKey) as Record<string,BrokerTotalSource>|undefined,old=prior?.[next.raw.account];
 if(old&&(old.raw.period>next.raw.period||old.raw.period===next.raw.period&&old.raw.version>next.raw.version))return;
 cache.set(totalKey,{...prior,[next.raw.account]:next});
}
function store(cache:Map<string,unknown>){let value=stores.get(cache);if(!value){value={revision:0,listeners:new Set()};stores.set(cache,value)}return value;}
export function writeAssetDisplay(cache:Map<string,unknown>|null,key:string,value:unknown){
 if(!cache)return;cache.set(key,value);rememberBrokerTotal(cache,key,value);const s=store(cache);s.revision++;for(const listener of s.listeners)listener();
}
export function assetDisplayRevision(cache:Map<string,unknown>|null){return cache?store(cache).revision:0;}
export function subscribeAssetDisplay(cache:Map<string,unknown>|null,listener:()=>void){if(!cache)return()=>{};const s=store(cache);s.listeners.add(listener);return()=>{s.listeners.delete(listener)};}
