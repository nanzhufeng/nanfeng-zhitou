import {useEffect,useSyncExternalStore} from 'react';
import {publicMarketRequest} from './publicMarket';
import {readPublicSnapshot,savePublicSnapshot} from './publicDisplaySnapshot';
import {startMarketPolling} from './marketRefresh';
import {quotient} from './brokerDisplayNumbers';
export type DisplayCurrency='USD'|'HKD'|'CNY';
export type ExchangeRate={currency:'HKD'|'CNY';rate:string;time:number};
export function parseAssetExchangeRate(body:string,currency:'HKD'|'CNY',fetchedMs:number):ExchangeRate{
 const m=JSON.parse(body)?.chart?.result?.[0]?.meta;
 if(m?.symbol!==currency+'=X'||m.currency!==currency||m.instrumentType!=='CURRENCY'||!Number.isFinite(m.regularMarketPrice)||m.regularMarketPrice<=0||m.regularMarketPrice>1000||!Number.isSafeInteger(m.regularMarketTime)||m.regularMarketTime<=0||m.regularMarketTime*1000>fetchedMs+300000)throw Error('汇率来源不匹配');
 return {currency,rate:m.regularMarketPrice.toFixed(8),time:m.regularMarketTime*1000};
}
const key=(currency:string)=>'asset-fx-v1:'+currency;
function saved(){const rates:Partial<Record<DisplayCurrency,ExchangeRate>>={};for(const c of ['HKD','CNY'] as const){const r=readPublicSnapshot(key(c),s=>parseAssetExchangeRate(s.body,c,s.fetchedMs));if(r)rates[c]=r;}return rates;}
// Public FX is shared by every asset card and the portfolio total. Mounting a
// different platform must not start an independent, potentially older rate set.
type FxState={rates:Partial<Record<DisplayCurrency,ExchangeRate>>;error:string};
let state:FxState|undefined,users=0,generation=0,stopPolling:(()=>void)|undefined;
const listeners=new Set<()=>void>();
const snapshot=()=>state??=( {rates:saved(),error:''} );
const subscribe=(listener:()=>void)=>{listeners.add(listener);return()=>{listeners.delete(listener)}};
function retain(){
 users++;
 if(users===1){const ticket=++generation;stopPolling=startMarketPolling(async()=>{
  const results=await Promise.all((['HKD','CNY'] as const).map(async currency=>{
   try{const response=await publicMarketRequest({action:'chart',symbol:currency+'=X',range:'1d'},true);return {currency,response,next:parseAssetExchangeRate(response.body,currency,response.fetchedMs)}}catch{return null}
  }));
  if(ticket!==generation)return false;
  const rates={...snapshot().rates};let failed=false;
  for(const result of results){if(!result){failed=true;continue;}const {currency,response,next}=result;if(rates[currency]&&rates[currency]!.time>next.time)continue;rates[currency]=next;savePublicSnapshot(key(currency),response);}
  state={rates,error:failed?'汇率更新暂未完成，保留上次汇率':''};for(const listener of listeners)listener();return !failed;
 },60000);}
 return()=>{if(--users===0){generation++;stopPolling?.();stopPolling=undefined}};
}
export function useAssetExchangeRates(active=true){
 const {rates,error}=useSyncExternalStore(subscribe,snapshot,snapshot);
 useEffect(()=>active?retain():undefined,[active]);
 const rate=(base:string,target:DisplayCurrency)=>{if(base===target)return '1';const a=base==='USD'?'1':rates[base as DisplayCurrency]?.rate,b=target==='USD'?'1':rates[target]?.rate;if(!a||!b)return undefined;return quotient(b,a,false,8)};
 return {rates,error,rate};
}
