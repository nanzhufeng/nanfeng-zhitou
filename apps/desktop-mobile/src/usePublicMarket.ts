import {useVolatilityQuotes} from './useVolatilityQuotes';
import {useEffect,useMemo,useState} from 'react';
import {publicSnapshotKey,readPublicSnapshot,savePublicSnapshot} from './publicDisplaySnapshot';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {publicMarketRequest,createPublicSessionReader,createPublicChartReader,parseQuotes,mergePublicQuotes,mergePublicSessionReceipts,mergePublicCharts,quoteKey,tencentSymbol,marketEpoch,type PublicChart,type PublicQuote} from './publicMarket';
import {marketRefresh,chartRefreshMs,startMarketPolling} from './marketRefresh';
import {selectPublicQuote} from './publicQuoteSelection';
function message(e:unknown){return typeof e==='string'?e:e instanceof Error?e.message:'行情连接失败，请检查网络后重试。'}
function useQuoteKeys(keys:string[],active:boolean){
 const key=JSON.stringify([...new Set(keys.filter(Boolean))].sort()),[revision,setRevision]=useState(0);
 const saved=useMemo(()=>{const result:Record<string,PublicQuote>={};for(const symbol of JSON.parse(key) as string[]){const value=readPublicSnapshot(publicSnapshotKey('quotes',[symbol]),r=>parseQuotes(r.body,[symbol],r.fetchedMs));Object.assign(result,value);}return result;},[key]);
 const [state,set]=useState<{key:string;quotes:Record<string,PublicQuote>;error:string;loading:boolean}>(()=>({key,quotes:saved,error:'',loading:false}));
 useEffect(()=>{
  if(!active||key==='[]')return;let current=true;
  const stop=startMarketPolling(async reason=>{
   set(s=>({key,quotes:s.key===key?s.quotes:saved,error:s.key===key?s.error:'',loading:true}));
   try{const requested=JSON.parse(key) as string[],quotes:Record<string,PublicQuote>={},failures:string[]=[];
    const batches:string[][]=[];for(let i=0;i<requested.length;i+=50)batches.push(requested.slice(i,i+50));
    await Promise.all(batches.map(async symbols=>{try{const r=await publicMarketRequest({action:'quotes',symbols},revision>0||reason==='resume'),parsed=parseQuotes(r.body,symbols,r.fetchedMs);Object.assign(quotes,parsed);for(const symbol of Object.keys(parsed)){const cacheKey=publicSnapshotKey('quotes',[symbol]),prior=readPublicSnapshot(cacheKey,v=>parseQuotes(v.body,[symbol],v.fetchedMs))??{};if(mergePublicQuotes(prior,{[symbol]:parsed[symbol]})[symbol]===parsed[symbol])savePublicSnapshot(cacheKey,r);}}catch(e){failures.push(message(e))}}));
    const error=failures[0]??(Object.keys(quotes).length<requested.length?'部分证券暂无报价；已取得的报价保留。':'');
    if(current)set(s=>({key,quotes:mergePublicQuotes(s.key===key?s.quotes:{},quotes),error,loading:false}));return !error;
   }catch(e){if(current)set(s=>({key,quotes:s.key===key?s.quotes:{},error:message(e),loading:false}));return false}
  },marketRefresh.quotes);
  return()=>{current=false;stop()};
 },[key,active,revision]);
 return {...(state.key===key?state:{key,quotes:saved,error:'',loading:active&&key!=='[]'}),refresh:()=>setRevision(v=>v+1)};
}
function useCombinedQuoteKeys(keys:string[],active:boolean){
 const regular=useQuoteKeys(keys,active),readSession=useMemo(()=>createPublicSessionReader(),[]);
 const key=JSON.stringify([...new Set(keys.filter(k=>/^us[A-Z]/.test(k)&&!['usINX','usIXIC','usDJI'].includes(k)))].sort());
 const saved=useMemo(()=>{const values:Record<string,ReturnType<typeof readSession>>={};for(const k of JSON.parse(key) as string[]){const symbol=k.slice(2),value=readPublicSnapshot(publicSnapshotKey('chart',[symbol],'1d'),r=>readSession(r.body,symbol,r.fetchedMs));if(value)values[k]=value;}return values;},[key,readSession]);
 const [revision,setRevision]=useState(0),[state,setState]=useState<{key:string;values:typeof saved;errors:Record<string,string>}>({key,values:saved,errors:{}});
 useEffect(()=>{
  if(!active||key==='[]')return;let current=true;
  const stop=startMarketPolling(async reason=>{
   const requested=JSON.parse(key) as string[],values:typeof saved={},errors:Record<string,string>={};let next=0;
   await Promise.all(Array.from({length:Math.min(3,requested.length)},async()=>{while(next<requested.length){const k=requested[next++],symbol=k.slice(2);try{
    let reply=await publicMarketRequest({action:'chart',symbol,range:'1d'},revision>0||reason==='resume').catch(()=>null),receipt:ReturnType<typeof readSession>|undefined;
    if(reply)try{receipt=readSession(reply.body,symbol,reply.fetchedMs)}catch{/* Validate the independent public fallback below. */}
    if(!receipt||!Object.keys(receipt.sessions).length){try{const fallback=await publicMarketRequest({action:'sessions',symbol,range:'1d'},revision>0||reason==='resume'),parsed=readSession(fallback.body,symbol,fallback.fetchedMs);if(!receipt||Object.keys(parsed.sessions).length){reply=fallback;receipt=parsed;}}catch(e){if(!receipt)throw e}}
    if(!receipt||!reply)throw Error('盘外报价暂不可用。');values[k]=receipt;
    const snapshotKey=publicSnapshotKey('chart',[symbol],'1d'),prior=readPublicSnapshot(snapshotKey,r=>readSession(r.body,symbol,r.fetchedMs)),merged=mergePublicSessionReceipts(prior,receipt);
    if(merged.regular===receipt.regular&&Object.entries(merged.sessions).every(([stage,value])=>value===receipt.sessions[stage as keyof typeof receipt.sessions]))savePublicSnapshot(snapshotKey,reply);
   }catch(e){errors[k]=message(e)}}}));
   if(current)setState(prior=>{const merged={...(prior.key===key?prior.values:saved)};for(const [k,value] of Object.entries(values))merged[k]=mergePublicSessionReceipts(merged[k],value);return {key,values:merged,errors}});return !Object.keys(errors).length;
  },marketRefresh.intraday);
  return()=>{current=false;stop()};
 },[key,active,revision,readSession,saved]);
 const values=state.key===key?state.values:saved;
 const quotes=useMemo(()=>{const result={...regular.quotes};for(const [k,receipt] of Object.entries(values)){
  const base=mergePublicQuotes({[k]:receipt.regular},result)[k];result[k]=selectPublicQuote(base,receipt.sessions);
 }return result;},[regular.quotes,values]);
 return {...regular,quotes,sessionErrors:state.key===key?state.errors:{},refresh:()=>{regular.refresh();setRevision(v=>v+1)}};
}
export function usePublicQuotes(entries:Pick<OrdinarySecurity,'symbol'|'venue'>[],active=true){return useCombinedQuoteKeys(entries.map(quoteKey),active)}
export function usePublicCharts(symbols:string[],range='1mo',active=true){
 const readChart=useMemo(()=>createPublicChartReader(),[]);
 const key=JSON.stringify([...new Set(symbols)]),[revision,setRevision]=useState(0);
 const latest=useCombinedQuoteKeys(symbols.map(tencentSymbol),active),volatility=useVolatilityQuotes(symbols,active);
 const saved=useMemo(()=>{const result:Record<string,PublicChart>={};for(const symbol of JSON.parse(key) as string[]){const value=readPublicSnapshot(publicSnapshotKey('chart',[symbol],range),r=>readChart(r.body,symbol,r.fetchedMs,range));if(value)result[symbol]=value;}return result;},[key,range,readChart]);
 const [state,set]=useState<{key:string;values:Record<string,PublicChart>;errors:Record<string,string>;loading:boolean}>(()=>({key:key+range,values:saved,errors:{},loading:false}));
 useEffect(()=>{
  if(!active||key==='[]')return;let current=true;
  const stop=startMarketPolling(async reason=>{
   set(s=>({key:key+range,values:s.key===key+range?s.values:saved,errors:s.key===key+range?s.errors:{},loading:true}));
   const values:Record<string,PublicChart>={},errors:Record<string,string>={};
   await Promise.all((JSON.parse(key) as string[]).map(async symbol=>{
    try{const r=await publicMarketRequest({action:'chart',symbol,range},revision>0||reason==='resume');values[symbol]=readChart(r.body,symbol,r.fetchedMs,range);const snapshotKey=publicSnapshotKey('chart',[symbol],range),prior=readPublicSnapshot(snapshotKey,r=>readChart(r.body,symbol,r.fetchedMs,range));if(mergePublicCharts(prior?{[symbol]:prior}:{},{[symbol]:values[symbol]})[symbol]===values[symbol])savePublicSnapshot(snapshotKey,r);
     if(current)set(s=>({key:key+range,values:mergePublicCharts(s.key===key+range?s.values:saved,{[symbol]:values[symbol]}),errors:s.key===key+range?s.errors:{},loading:true}));
    }catch(e){errors[symbol]=message(e)}
   }));
   if(current)set(s=>({key:key+range,values:mergePublicCharts(s.key===key+range?s.values:{},values),errors,loading:false}));
   return !Object.keys(errors).length;
  },chartRefreshMs(JSON.parse(key),range));
  return()=>{current=false;stop()};
 },[key,range,active,revision,readChart]);
 const display=state.key===key+range?state:{key:key+range,values:saved,errors:{},loading:active};
 const values={...display.values};
 // The live header refreshes independently of historical candles. Never invent intraday points.
 for(const symbol of symbols){
  const quote=latest.quotes[tencentSymbol(symbol)],history=values[symbol];if(!quote)continue;
  const stamp=quote.time.replace(/\D/g,''),time=marketEpoch(stamp.slice(0,8),stamp.slice(8),tencentSymbol(symbol).startsWith('us'));
  if(!Number.isFinite(time)||history&&time<history.time||time*1000>Date.now()+300_000)continue;
  values[symbol]={...(history??{symbol,currency:tencentSymbol(symbol).startsWith('us')?'USD':tencentSymbol(symbol).startsWith('hk')?'HKD':'CNY',source:quote.source,series:[],range:{min:Number(quote.price)*.99,max:Number(quote.price)*1.01}}),source:quote.source,sessions:quote.sessions??history?.sessions,session:quote.session,sessionChange:quote.sessionChange,regular:quote.regular,fetchedMs:quote.fetchedMs??history?.fetchedMs??0,price:quote.price,change:quote.change,time,changeAmount:quote.previousClose?(Number(quote.price)-Number(quote.previousClose)).toFixed(2):undefined};
 }
 for(const symbol of symbols){
  const currentQuote=volatility.values[symbol],history=values[symbol];
  if(currentQuote||(history&&volatility.errors[symbol]))values[symbol]={...(history??{symbol,currency:'指数点',price:'',change:'',time:0,fetchedMs:0,source:'',series:[],range:{min:0,max:1}}),currentQuote,currentQuoteError:volatility.errors[symbol]};
 }
 const errors={...display.errors};for(const [symbol,error] of Object.entries(volatility.errors))if(!values[symbol]&&!errors[symbol])errors[symbol]=error;if(latest.error)for(const symbol of symbols)if(tencentSymbol(symbol)&&!errors[symbol])errors[symbol]=latest.error;
 return {...display,values,errors,refresh:()=>{setRevision(v=>v+1);latest.refresh();volatility.refresh()}};
}
