import {useEffect,useSyncExternalStore} from 'react';
import {parseFxHistory,historicalFxRate,type FxHistory} from './assetHistoricalFx';
import {publicMarketRequest} from './publicMarket';
import {readPublicSnapshot,savePublicSnapshot} from './publicDisplaySnapshot';
import {startMarketPolling} from './marketRefresh';
const key=(c:string)=>'asset-fx-history-v1:'+c;
type State={histories:Partial<Record<'CNY'|'HKD',FxHistory>>};
let state:State|undefined,users=0,generation=0,stop:(()=>void)|undefined;
const listeners=new Set<()=>void>(),subscribe=(fn:()=>void)=>{listeners.add(fn);return()=>{listeners.delete(fn)}};
const snapshot=()=>state??={histories:Object.fromEntries((['CNY','HKD'] as const).flatMap(c=>{const saved=readPublicSnapshot(key(c),r=>parseFxHistory(r.body,c,r.fetchedMs));return saved?[[c,saved]]:[]}))};
function retain(){users++;if(users===1){const ticket=++generation;stop=startMarketPolling(async()=>{
 const results=await Promise.all((['CNY','HKD'] as const).map(async c=>{try{const old=snapshot().histories[c];if(old&&Date.now()-old.fetchedMs<6*3600000)return {c,history:old};const response=await publicMarketRequest({action:'chart',symbol:c+'=X',range:'1y'});return {c,history:parseFxHistory(response.body,c,response.fetchedMs),response}}catch{return null}}));
 if(ticket!==generation)return false;const histories={...snapshot().histories};for(const result of results){if(!result)continue;const {c,history,response}=result;if(histories[c]&&histories[c]!.fetchedMs>history.fetchedMs)continue;histories[c]=history;if(response)savePublicSnapshot(key(c),response)}state={histories};for(const listener of listeners)listener();return results.every(Boolean);
 },6*3600000)}return()=>{if(--users===0){generation++;stop?.();stop=undefined}}}
export function useAssetHistoricalFx(active:boolean){const {histories}=useSyncExternalStore(subscribe,snapshot,snapshot);useEffect(()=>active?retain():undefined,[active]);return (base:string,target:string,at:number)=>historicalFxRate(histories,base,target,at)}
