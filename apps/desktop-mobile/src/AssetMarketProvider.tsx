import {useCallback,useContext,useEffect,useRef,useState,useSyncExternalStore,type ReactNode} from 'react';
import {assetDisplayRevision,subscribeAssetDisplay,writeAssetDisplay} from './assetDisplayUpdates';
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
import {holdingCloseInput,recentHoldingClose,validHoldingDays} from './brokerHoldingDays';
import {parseQuotes,publicMarketRequest,quoteKey,type PublicQuote} from './publicMarket';
import {startMarketPolling} from './marketRefresh';
import type {LedgerResponse} from './Ledger';

type CloseRequest=(operation:Record<string,unknown>,mayRun:()=>boolean)=>Promise<LedgerResponse>;

/** Mounted by the granted workspace on every route. Only public symbols leave the vault. */
export function BrokerCloseCollection({cache,scope,request}:{cache:Map<string,unknown>;scope:string;request:CloseRequest}){
 const transport=useRef(request);
 transport.current=request;
 useEffect(()=>{
  let current=true;
  const scanKey='ibkr-close-scan:'+scope;
  const mayRun=()=>current&&document.visibilityState!=='hidden';
  const stop=startMarketPolling(async()=>{
   const close=recentHoldingClose(Date.now());
   if(!close||Date.now()<Number(cache.get(scanKey)??0))return;
   const sourceReply=await transport.current({action:'broker_holding_close_sources'},mayRun);
   if(!mayRun())return;
   const sources=sourceReply.broker_holding_close_sources;
   if(!Array.isArray(sources))return false;
   if(!sources.length){
    cache.set(scanKey,Date.now()+15*60*1000);
    return;
   }
   const prepared=sources.map(source=>({
    ...source,securities:source.symbols.map(symbol=>({venue:'US',symbol}))
   }));
   const keys=[...new Set(prepared.flatMap(source=>source.securities.map(quoteKey)))].sort();
   const quotes:Record<string,PublicQuote>={};
   for(let offset=0;offset<keys.length&&mayRun();offset+=50){
    const symbols=keys.slice(offset,offset+50);
    const receipt=await publicMarketRequest({action:'quotes',symbols});
    Object.assign(quotes,parseQuotes(receipt.body,symbols,receipt.fetchedMs));
   }
   let savedAll=true;
   for(const source of prepared){
    if(!mayRun())return;
    const input=holdingCloseInput(source.securities,quotes,Date.now());
    if(!input){savedAll=false;continue;}
    try{
     const reply=await transport.current({action:'broker_holding_day_record',account:source.account,basis_id:source.basis_id,quotes:input.quotes},mayRun);
     const day=reply.broker_holding_day;
     if(!day||day.date!==close.date||!validHoldingDays([day],source.account)){savedAll=false;continue;}
     if(mayRun())writeAssetDisplay(cache,'ibkr-close:'+source.account,day.captured_ms);
    }catch{savedAll=false;}
   }
   if(savedAll&&mayRun())cache.set(scanKey,Date.now()+15*60*1000);
   return savedAll;
  },60_000);
  return()=>{current=false;stop();};
 },[cache,scope]);
 return null;
}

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
