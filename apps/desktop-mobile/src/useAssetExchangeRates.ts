import {useEffect,useState} from 'react';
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
export function useAssetExchangeRates(active=true){
 const [rates,setRates]=useState(saved),[error,setError]=useState('');
 useEffect(()=>{if(!active)return;let live=true;const stop=startMarketPolling(async()=>{
  let failed=false;for(const currency of ['HKD','CNY'] as const){try{const r=await publicMarketRequest({action:'chart',symbol:currency+'=X',range:'1d'},true),next=parseAssetExchangeRate(r.body,currency,r.fetchedMs);if(live)setRates(old=>{if(old[currency]&&old[currency]!.time>next.time)return old;savePublicSnapshot(key(currency),r);return {...old,[currency]:next}})}catch{failed=true}}
  if(live)setError(failed?'汇率更新暂未完成，保留上次汇率':'');return !failed;
 },60000);return()=>{live=false;stop()};},[active]);
 const rate=(base:string,target:DisplayCurrency)=>{if(base===target)return '1';const a=base==='USD'?'1':rates[base as DisplayCurrency]?.rate,b=target==='USD'?'1':rates[target]?.rate;if(!a||!b)return undefined;return quotient(b,a,false,8)};
 return {rates,error,rate};
}
