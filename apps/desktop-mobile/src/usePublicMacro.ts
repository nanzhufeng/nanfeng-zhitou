import {useEffect,useState} from 'react';
import {publicMarketRequest} from './publicMarket';
import {parseCreditSpread,parsePutCall,type PublicMacro} from './publicMacro';
import {startMarketPolling,marketRefresh} from './marketRefresh';
export function usePublicMacro(active=true){
 const [state,set]=useState<{values:Partial<Record<'credit'|'put-call',PublicMacro>>;errors:Record<string,string>;loading:boolean}>({values:{},errors:{},loading:false});
 useEffect(()=>{if(!active)return;let current=true;const stop=startMarketPolling(async()=>{
  set(s=>({...s,loading:true}));const values:typeof state.values={},errors:Record<string,string>={};
  await Promise.all(([['credit','creditSpread',parseCreditSpread],['put-call','putCall',parsePutCall]] as const).map(async([id,action,parse])=>{
   try{const result=await publicMarketRequest({action});values[id]=parse(result.body,result.fetchedMs)}catch(e){errors[id]=e instanceof Error?e.message:typeof e==='string'?e:'宏观数据连接失败。'}
  }));if(current)set(s=>({values:{...s.values,...values},errors,loading:false}));return !Object.keys(errors).length;
 },marketRefresh.daily);return()=>{current=false;stop()}},[active]);return state;
}
