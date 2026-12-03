import {readOrdinaryOverview} from './ordinaryOverviewTransport';
import {supportsSecFinancials} from './secFinancialCapture';
import {useEffect,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {checkedOrdinaryOverview,emptyOrdinaryOverview,ordinaryOverviewKey} from './ordinaryOverviewRead';
import {refreshSecFinancials} from './secFinancialProvider';
/** Read the original Store first, then bounded official public facts. Late replies have no UI owner. */
export function useOrdinaryOverview(namespace:string,entry:OrdinarySecurity,active:boolean,revision=0){
 const key=ordinaryOverviewKey(namespace,entry),[data,setData]=useState(()=>emptyOrdinaryOverview(key));
 useEffect(()=>{if(!active)return;let cancelled=false;setData(previous=>previous.key===key?{...previous,loading:true}:emptyOrdinaryOverview(key));
  void(async()=>{try{if(!isTauri())throw Error('原生普通资料尚未就绪。');
   const response=await readOrdinaryOverview({request:{namespace,security:ordinarySecurityDeclaration(entry)},initializeMissing:supportsSecFinancials(entry)});
   const checked=checkedOrdinaryOverview(namespace,entry,response);if(cancelled)return;setData(checked);
   try{const refreshed=await refreshSecFinancials(namespace,entry,checked,invoke,()=>!cancelled);if(!cancelled)setData(refreshed);}catch{
    // A partial append may have succeeded before a lost receipt. Read the Store;
    // never replace a saved partial fact with the older pre-capture empty view.
    if(!cancelled)try{const saved=await readOrdinaryOverview({request:{namespace,security:ordinarySecurityDeclaration(entry)}});if(!cancelled)setData(checkedOrdinaryOverview(namespace,entry,saved));}catch{/* Retain the last checked local view while offline. */}
   }
  }catch{if(!cancelled)setData({...emptyOrdinaryOverview(key),loading:false,researchError:'本机证券映射尚未核实，公开研究暂不可读取。',valuationError:'估值与机会未知。'});}})();
  return()=>{cancelled=true;};
 },[key,active,revision]);
 return data.key===key?data:emptyOrdinaryOverview(key);
}
