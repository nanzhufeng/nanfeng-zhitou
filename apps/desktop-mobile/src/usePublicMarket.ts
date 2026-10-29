import {useEffect,useMemo,useState} from 'react';
import {publicSnapshotKey,readPublicSnapshot,savePublicSnapshot} from './publicDisplaySnapshot';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {publicMarketRequest,parseChart,parseQuotes,quoteKey,tencentSymbol,marketEpoch,type PublicChart,type PublicQuote} from './publicMarket';
import {marketRefresh,chartRefreshMs,startMarketPolling} from './marketRefresh';
function message(e:unknown){return typeof e==='string'?e:e instanceof Error?e.message:'行情连接失败，请检查网络后重试。'}
function useQuoteKeys(keys:string[],active:boolean){
 const key=JSON.stringify([...new Set(keys.filter(Boolean))].sort()),[revision,setRevision]=useState(0);
 const saved=useMemo(()=>{const result:Record<string,PublicQuote>={};for(const symbol of JSON.parse(key) as string[]){const value=readPublicSnapshot(publicSnapshotKey('quotes',[symbol]),r=>parseQuotes(r.body,[symbol],r.fetchedMs));Object.assign(result,value);}return result;},[key]);
 const [state,set]=useState<{key:string;quotes:Record<string,PublicQuote>;error:string;loading:boolean}>(()=>({key,quotes:saved,error:'',loading:false}));
 useEffect(()=>{
  if(!active||key==='[]')return;let current=true;
  const stop=startMarketPolling(async()=>{
   set(s=>({key,quotes:s.key===key?s.quotes:saved,error:s.key===key?s.error:'',loading:true}));
   try{const requested=JSON.parse(key) as string[],quotes:Record<string,PublicQuote>={},failures:string[]=[];
    const batches:string[][]=[];for(let i=0;i<requested.length;i+=50)batches.push(requested.slice(i,i+50));
    await Promise.all(batches.map(async symbols=>{try{const r=await publicMarketRequest({action:'quotes',symbols}),parsed=parseQuotes(r.body,symbols,r.fetchedMs);Object.assign(quotes,parsed);for(const symbol of Object.keys(parsed))savePublicSnapshot(publicSnapshotKey('quotes',[symbol]),r);}catch(e){failures.push(message(e))}}));
    const error=failures[0]??(Object.keys(quotes).length<requested.length?'部分证券暂无报价；已取得的报价保留。':'');
    if(current)set(s=>({key,quotes:{...(s.key===key?s.quotes:{}),...quotes},error,loading:false}));return !error;
   }catch(e){if(current)set(s=>({key,quotes:s.key===key?s.quotes:{},error:message(e),loading:false}));return false}
  },marketRefresh.quotes);
  return()=>{current=false;stop()};
 },[key,active,revision]);
 return {...(state.key===key?state:{key,quotes:saved,error:'',loading:active&&key!=='[]'}),refresh:()=>setRevision(v=>v+1)};
}
export function usePublicQuotes(entries:Pick<OrdinarySecurity,'symbol'|'venue'>[],active=true){return useQuoteKeys(entries.map(quoteKey),active)}
export function usePublicCharts(symbols:string[],range='1mo',active=true){
 const key=JSON.stringify([...new Set(symbols)]),[revision,setRevision]=useState(0);
 const latest=useQuoteKeys(symbols.map(tencentSymbol),active);
 const saved=useMemo(()=>{const result:Record<string,PublicChart>={};for(const symbol of JSON.parse(key) as string[]){const value=readPublicSnapshot(publicSnapshotKey('chart',[symbol],range),r=>parseChart(r.body,symbol,r.fetchedMs,range));if(value)result[symbol]=value;}return result;},[key,range]);
 const [state,set]=useState<{key:string;values:Record<string,PublicChart>;errors:Record<string,string>;loading:boolean}>(()=>({key:key+range,values:saved,errors:{},loading:false}));
 useEffect(()=>{
  if(!active||key==='[]')return;let current=true;
  const stop=startMarketPolling(async()=>{
   set(s=>({key:key+range,values:s.key===key+range?s.values:saved,errors:s.key===key+range?s.errors:{},loading:true}));
   const values:Record<string,PublicChart>={},errors:Record<string,string>={};
   await Promise.all((JSON.parse(key) as string[]).map(async symbol=>{
    try{const r=await publicMarketRequest({action:'chart',symbol,range},revision>0);values[symbol]=parseChart(r.body,symbol,r.fetchedMs,range);savePublicSnapshot(publicSnapshotKey('chart',[symbol],range),r);
     if(current)set(s=>({key:key+range,values:{...(s.key===key+range?s.values:saved),[symbol]:values[symbol]},errors:s.key===key+range?s.errors:{},loading:true}));
    }catch(e){errors[symbol]=message(e)}
   }));
   if(current)set(s=>({key:key+range,values:{...(s.key===key+range?s.values:{}),...values},errors,loading:false}));
   return !Object.keys(errors).length;
  },chartRefreshMs(JSON.parse(key),range));
  return()=>{current=false;stop()};
 },[key,range,active,revision]);
 const display=state.key===key+range?state:{key:key+range,values:saved,errors:{},loading:active};
 const values={...display.values};
 // The live header refreshes independently of historical candles. Never invent intraday points.
 for(const symbol of symbols){
  const quote=latest.quotes[tencentSymbol(symbol)],history=values[symbol];if(!quote)continue;
  const stamp=quote.time.replace(/\D/g,''),time=marketEpoch(stamp.slice(0,8),stamp.slice(8),tencentSymbol(symbol).startsWith('us'));
  if(!Number.isFinite(time)||history&&time<history.time||time*1000>Date.now()+300_000)continue;
  values[symbol]={...(history??{symbol,currency:tencentSymbol(symbol).startsWith('us')?'USD':tencentSymbol(symbol).startsWith('hk')?'HKD':'CNY',source:quote.source,series:[],range:{min:Number(quote.price)*.99,max:Number(quote.price)*1.01}}),fetchedMs:quote.fetchedMs??history?.fetchedMs??0,price:quote.price,change:quote.change,time,changeAmount:quote.previousClose?(Number(quote.price)-Number(quote.previousClose)).toFixed(2):undefined};
 }
 const errors={...display.errors};if(latest.error)for(const symbol of symbols)if(tencentSymbol(symbol)&&!errors[symbol])errors[symbol]=latest.error;
 return {...display,values,errors,refresh:()=>{setRevision(v=>v+1);latest.refresh()}};
}
