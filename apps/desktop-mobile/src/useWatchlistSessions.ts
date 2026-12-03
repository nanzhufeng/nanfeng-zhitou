import {useEffect,useState} from 'react';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {chartSymbol,quoteKey,parseChart,publicMarketRequest} from './publicMarket';
import {marketRefresh,startMarketPolling} from './marketRefresh';
import {selectWatchlistSession,type WatchlistSession,type WatchlistSessionQuote} from './watchlistSessions';
type Sessions=Partial<Record<WatchlistSession,WatchlistSessionQuote>>;
export function useWatchlistSessions(entries:Pick<OrdinarySecurity,'symbol'|'venue'>[],active:boolean){
 const key=JSON.stringify([...new Set(entries.filter(e=>e.venue==='US').map(chartSymbol))].sort());
 const [state,setState]=useState<{key:string;values:Record<string,Sessions>;now:number}>({key:'',values:{},now:Date.now()});
 useEffect(()=>{
  if(!active||key==='[]')return;let current=true;
  const stop=startMarketPolling(async()=>{
   const symbols=JSON.parse(key) as string[],values:Record<string,Sessions>={};let next=0,failed=false;
   await Promise.all(Array.from({length:Math.min(3,symbols.length)},async()=>{
    while(next<symbols.length){const symbol=symbols[next++];try{
     const reply=await publicMarketRequest({action:'chart',symbol,range:'1d'});
     values[symbol]=parseChart(reply.body,symbol,reply.fetchedMs,'1d').sessions??{};
    }catch{failed=true;}}
   }));
   if(current)setState(previous=>({key,values:{...(previous.key===key?previous.values:{}),...values},now:Date.now()}));
   return !failed;
  },marketRefresh.intraday);
  return()=>{current=false;stop()};
 },[key,active]);
 const sessionNow=Date.now();
 return Object.fromEntries(entries.filter(e=>e.venue==='US').map(e=>[quoteKey(e),selectWatchlistSession(state.key===key?state.values[chartSymbol(e)]:undefined,sessionNow)]));
}
