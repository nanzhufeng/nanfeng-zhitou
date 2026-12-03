import {useEffect,useMemo,useState} from 'react';
import {publicMarketRequest} from './publicMarket';
import {publicSnapshotKey,readPublicSnapshot,savePublicSnapshot} from './publicDisplaySnapshot';
import {marketRefresh,startMarketPolling} from './marketRefresh';
import {isVolatilitySymbol,newerVolatilityQuote,parseVolatilityQuote,type VolatilityQuote} from './volatilityQuote';

export function useVolatilityQuotes(symbols:string[],active:boolean){
 const key=JSON.stringify([...new Set(symbols.filter(isVolatilitySymbol))].sort());
 const saved=useMemo(()=>{const values:Record<string,VolatilityQuote>={};for(const symbol of JSON.parse(key) as string[]){const value=readPublicSnapshot(publicSnapshotKey('chart',[symbol],'volatilityQuote'),r=>parseVolatilityQuote(r.body,symbol,r.fetchedMs));if(value)values[symbol]=value;}return values;},[key]);
 const [revision,setRevision]=useState(0),[state,setState]=useState({key,values:saved,errors:{} as Record<string,string>});
 useEffect(()=>{
  if(!active||key==='[]')return;let current=true;
  const stop=startMarketPolling(async reason=>{
   const values:Record<string,VolatilityQuote>={},errors:Record<string,string>={};
   await Promise.all((JSON.parse(key) as string[]).map(async symbol=>{try{
    const receipt=await publicMarketRequest({action:'volatilityQuote',symbol},revision>0||reason==='resume'),quote=parseVolatilityQuote(receipt.body,symbol,receipt.fetchedMs);
    values[symbol]=quote;
    const snapshot=publicSnapshotKey('chart',[symbol],'volatilityQuote'),prior=readPublicSnapshot(snapshot,r=>parseVolatilityQuote(r.body,symbol,r.fetchedMs));
    if(newerVolatilityQuote(prior,quote)===quote)savePublicSnapshot(snapshot,receipt);
   }catch(e){errors[symbol]=typeof e==='string'?e:e instanceof Error?e.message:'盘中报价读取失败。';}}));
   if(current)setState(prior=>{const merged={...(prior.key===key?prior.values:saved)};for(const [symbol,quote] of Object.entries(values))merged[symbol]=newerVolatilityQuote(merged[symbol],quote);return {key,values:merged,errors};});
   return Object.keys(errors).length===0;
  },marketRefresh.intraday);
  return()=>{current=false;stop();};
 },[key,active,revision,saved]);
 return {...(state.key===key?state:{key,values:saved,errors:{}}),refresh:()=>setRevision(v=>v+1)};
}
