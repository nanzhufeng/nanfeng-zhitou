import {useEffect,useState} from 'react';
import {marketRefresh,startMarketPolling} from './marketRefresh';
import {publicMarketRequest} from './publicMarket';
import {parseTreasuryRates,parseFredTreasuryRates,type TreasuryRates,type TreasuryProvider} from './treasuryRates';
export function useTreasuryRates(active=true){
 const [state,set]=useState<{values:TreasuryRates;loading:boolean;error:string;fetchedMs:number;provider:TreasuryProvider}>({values:{},loading:false,error:'',fetchedMs:0,provider:'treasury'});
 useEffect(()=>{if(!active)return;let current=true,busy=false;
  const run=async()=>{if(busy||document.visibilityState==='hidden')return;busy=true;set(s=>({...s,loading:true,error:''}));
   try{const today=new Date().toISOString().slice(0,10),year=Number(today.slice(0,4));let values:TreasuryRates={},fetchedMs=0,provider:TreasuryProvider='treasury';
    try{const result=await publicMarketRequest({action:'treasury',range:String(year)});values=parseTreasuryRates(result.body,today);fetchedMs=result.fetchedMs;
     if(!values.ust2y||!values.ust10y||Object.values(values).some(v=>v.changeBp===null)){try{const prior=await publicMarketRequest({action:'treasury',range:String(year-1)}),old=parseTreasuryRates(prior.body,today);for(const id of ['ust2y','ust10y'] as const){if(!values[id]&&old[id])values[id]=old[id];else if(values[id]?.changeBp===null&&old[id]&&old[id]!.date<values[id]!.date){const rate=values[id]!;values[id]={...rate,previousDate:old[id]!.date,changeBp:Math.round((rate.value-old[id]!.value)*10000)/100};}}}catch{/* Keep the valid current-year observation without inventing a prior value. */}}
    }catch{/* The independent official H.15 feed is a separate, labelled provider. */}
    if(!values.ust2y&&!values.ust10y){const result=await publicMarketRequest({action:'treasuryFed'});values=parseFredTreasuryRates(result.body,today);provider='fred';fetchedMs=result.fetchedMs;}
    if(!values.ust2y&&!values.ust10y)throw Error('尚无可核对的美债数据。');if(current)set({values,loading:false,error:'',fetchedMs,provider});return true;
   }catch(e){if(current)set(s=>({...s,loading:false,error:e instanceof Error?e.message:typeof e==='string'?e:'美债数据连接失败。'}));return false;}finally{busy=false}
  };const stop=startMarketPolling(run,marketRefresh.daily);return()=>{current=false;stop()};
 },[active]);return state;
}
