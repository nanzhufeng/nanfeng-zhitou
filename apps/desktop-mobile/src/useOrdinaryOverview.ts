import {useEffect,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {checkedOrdinaryOverview,emptyOrdinaryOverview,ordinaryOverviewKey} from './ordinaryOverviewRead';
/** Shares the existing readonly Native command. Late or inactive replies have no owner. */
export function useOrdinaryOverview(namespace:string,entry:OrdinarySecurity,active:boolean,revision=0){
 const key=ordinaryOverviewKey(namespace,entry),[data,setData]=useState(()=>emptyOrdinaryOverview(key));
 useEffect(()=>{if(!active)return;let cancelled=false;setData(previous=>previous.key===key?{...previous,loading:true}:emptyOrdinaryOverview(key));
  void(async()=>{try{if(!isTauri())throw Error('原生普通资料尚未就绪。');
   const response=await invoke('ordinary_security_overview',{request:{namespace,security:ordinarySecurityDeclaration(entry)}});
   if(!cancelled)setData(checkedOrdinaryOverview(namespace,entry,response));
  }catch{if(!cancelled)setData({...emptyOrdinaryOverview(key),loading:false,researchError:'本机证券映射尚未核实，公开研究暂不可读取。',valuationError:'估值与机会未知。'});}})();
  return()=>{cancelled=true;};
 },[key,active,revision]);
 return data.key===key?data:emptyOrdinaryOverview(key);
}
