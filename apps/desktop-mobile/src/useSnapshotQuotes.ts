import {useContext,useEffect,useMemo,useState} from 'react';
import {AssetMarketContext} from './AssetMarketContext';
import {usePublicQuotes} from './usePublicMarket';
import {startMarketPolling} from './marketRefresh';
import {snapshotQuoteValuation,type SnapshotQuotePosition} from './snapshotQuoteValuation';
export function useSnapshotQuotes(positions:SnapshotQuotePosition[],active:boolean){
 const shared=useContext(AssetMarketContext),local=usePublicQuotes(shared?[]:positions,active&&!shared),[localNow,setNow]=useState(Date.now);
 const feed=shared??local,now=shared?.now??localNow;
 useEffect(()=>{if(active&&!shared)return startMarketPolling(async()=>{setNow(Date.now());return true},5000)},[active,!!shared]);
 const priced=useMemo(()=>snapshotQuoteValuation(positions,feed.quotes,now),[positions,feed.quotes,now]);
 return {...feed,...priced,fx:shared?.fx};
}
