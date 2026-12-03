import {useCallback,useContext,useEffect,useState,useSyncExternalStore,type ReactNode} from 'react';
import {assetDisplayRevision,subscribeAssetDisplay} from './assetDisplayUpdates';
import {AssetMarketContext,FundMarketContext} from './AssetMarketContext';
import {AssetLiveContext} from './AssetSourceContext';
import {usePublicQuotes} from './usePublicMarket';
import {ibkrQuotePositions,eastmoneyQuotePositions} from './snapshotQuoteValuation';
import type {IbkrRecord} from './ibkrScreenshot';
import type {EastmoneyRecord} from './eastmoneySnapshot';
import type {SnapshotRequest} from './fundSnapshotStore';
import {useFundSnapshotAssetsLocal} from './useFundSnapshotAssets';
import {useAssetHistoricalFx} from './useAssetHistoricalFx';
import {useAssetExchangeRates,type DisplayCurrency} from './useAssetExchangeRates';
/** One foreground feed for every confirmed platform, even when another card is
 * selected. Private quantities remain only in the granted display session. */
export function AssetMarketProvider({cache,scope,brokerScope,request,fundBootstrapKey,children}:{cache:Map<string,unknown>|null;scope:string;brokerScope?:string;request?:SnapshotRequest;fundBootstrapKey?:string;children:ReactNode}){
 const live=useContext(AssetLiveContext),active=!!cache&&live;
 const subscribe=useCallback((fn:()=>void)=>subscribeAssetDisplay(cache,fn),[cache]);
 const revision=useCallback(()=>assetDisplayRevision(cache),[cache]);
 useSyncExternalStore(subscribe,revision,revision);
 const positions=[];
 if(cache){
  if(brokerScope){
   const prefix=`ibkr-screenshot:${brokerScope}:`;
   for(const [key,value] of cache){
    if(!key.startsWith(prefix))continue;
    const record=(value as {value?:IbkrRecord})?.value;
    if(record?.snapshot&&key===prefix+record.snapshot.account)positions.push(...ibkrQuotePositions(record.snapshot));
   }
  }
  const em=cache.get('eastmoney:'+scope) as {scope:string;record:EastmoneyRecord}|undefined;
  if(em?.scope===scope)positions.push(...eastmoneyQuotePositions(em.record.snapshot));
 }
 const feed=usePublicQuotes(positions,active),[now,setNow]=useState(Date.now);
 const currentFx=useAssetExchangeRates(active),historicalRate=useAssetHistoricalFx(active&&positions.some(p=>p.currency==='HKD'));
 const fx={rate:(base:string,target:string)=>currentFx.rate(base,target as DisplayCurrency),historicalRate};
 useEffect(()=>{if(!active)return;setNow(Date.now());const timer=setInterval(()=>setNow(Date.now()),5000);return()=>clearInterval(timer)},[active]);
 const funds=useFundSnapshotAssetsLocal(cache?request:undefined,active,scope,fundBootstrapKey);
 return <AssetMarketContext.Provider value={{...feed,now,fx}}><FundMarketContext.Provider value={request&&cache?{scope,value:funds}:null}>{children}</FundMarketContext.Provider></AssetMarketContext.Provider>;
}
