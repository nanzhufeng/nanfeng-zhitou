import type {StockPriceBasis} from './stockChartPresentation';
import {useVolatilityQuotes} from './useVolatilityQuotes';
import {useEffect,useMemo,useRef,useState} from 'react';
import {publicSnapshotKey,readPublicSnapshot,savePublicSnapshot} from './publicDisplaySnapshot';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {publicMarketRequest,loadPublicChart,createPublicSessionReader,createPublicChartReader,parseQuotes,parsePublicOvernightQuote,mergePublicQuotes,mergePublicSessionReceipts,mergePublicCharts,quoteKey,tencentSymbol,marketEpoch,type PublicChart,type PublicQuote,type PublicSessionQuote} from './publicMarket';
import {marketRefresh,chartRefreshMs,startMarketPolling} from './marketRefresh';
import {selectPublicQuote} from './publicQuoteSelection';
import {currentWatchlistSession,selectWatchlistSession,type WatchlistSession} from './watchlistSessions';
import {decodeFedVolatilityEvents,parseFedVolatilityEvents,volatilityEvents as bundledEvents,type VolatilityEvent} from './volatilityEvents';
import {cachedVolatilityAutoEvents,refreshVolatilityAutoEvents} from './volatilityAutoEvents';
import {alignVolatility} from './volatilityHistory';
const volatilityEventKey=publicSnapshotKey('events',['fed-monetary']);
function cachedVolatilityEvents(){
 return readPublicSnapshot(volatilityEventKey,receipt=>decodeFedVolatilityEvents(receipt.body))??[];
}
async function readVolatilityEvents(force:boolean):Promise<VolatilityEvent[]>{
 const receipt=await publicMarketRequest({action:'volatilityEvents'},force);
 const events=parseFedVolatilityEvents(receipt.body,receipt.fetchedMs);
 const links=[...new Set([...cachedVolatilityEvents(),...events].map(event=>event.url))].sort().slice(-192);
 savePublicSnapshot(volatilityEventKey,{body:JSON.stringify(links),fetchedMs:receipt.fetchedMs});
 return decodeFedVolatilityEvents(JSON.stringify(links));
}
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
const supportsExtendedQuote=(key:string)=>/^us[A-Z]/.test(key)&&!['usINX','usIXIC','usDJI'].includes(key);
function useCombinedQuoteKeys(keys:string[],active:boolean,watchlistPhase?:WatchlistSession|'none'){
 const regular=useQuoteKeys(keys,active),readSession=useMemo(()=>createPublicSessionReader(),[]);
 const key=JSON.stringify([...new Set(keys.filter(supportsExtendedQuote))].sort());
 const saved=useMemo(()=>{const values:Record<string,ReturnType<typeof readSession>>={};for(const k of JSON.parse(key) as string[]){const symbol=k.slice(2),value=readPublicSnapshot(publicSnapshotKey('chart',[symbol],'1d'),r=>readSession(r.body,symbol,r.fetchedMs));if(value)values[k]=value;}return values;},[key,readSession]);
 const [revision,setRevision]=useState(0),[state,setState]=useState<{key:string;values:typeof saved;errors:Record<string,string>}>({key,values:saved,errors:{}});
 useEffect(()=>{
  if(!active||key==='[]')return;let current=true;
  const stop=startMarketPolling(async reason=>{
   const requested=JSON.parse(key) as string[],values:typeof saved={},errors:Record<string,string>={};let next=0;
   const extendedPhase=watchlistPhase==='pre'||watchlistPhase==='post';
   // A receipt fetched just before this phase began may still be in the transport cache.
   const force=revision>0||reason==='resume'||extendedPhase&&reason==='initial';
   await Promise.all(Array.from({length:Math.min(3,requested.length)},async()=>{while(current&&next<requested.length){const k=requested[next++],symbol=k.slice(2);try{
    let reply=await publicMarketRequest({action:'chart',symbol,range:'1d'},force).catch(()=>null),receipt:ReturnType<typeof readSession>|undefined;
    if(reply)try{receipt=readSession(reply.body,symbol,reply.fetchedMs)}catch{/* Validate the independent public fallback below. */}
    const missingSession=extendedPhase ? !selectWatchlistSession(receipt?.sessions)
     : watchlistPhase===undefined&&!Object.keys(receipt?.sessions??{}).length;
    if(current&&(!receipt||missingSession)){try{
     const fallback=await publicMarketRequest({action:'sessions',symbol,range:'1d'},force),parsed=readSession(fallback.body,symbol,fallback.fetchedMs);
     if(!receipt){reply=fallback;receipt=parsed;}
     else if(watchlistPhase){
      if(selectWatchlistSession(parsed.sessions)){values[k]=mergePublicSessionReceipts(receipt,parsed);continue;}
     }else if(Object.keys(parsed.sessions).length){reply=fallback;receipt=parsed;}
    }catch(e){if(!receipt)throw e}}
    if(!receipt||!reply)throw Error('盘外报价暂不可用。');values[k]=receipt;
    const snapshotKey=publicSnapshotKey('chart',[symbol],'1d'),prior=readPublicSnapshot(snapshotKey,r=>readSession(r.body,symbol,r.fetchedMs)),merged=mergePublicSessionReceipts(prior,receipt);
    if(merged.regular===receipt.regular&&Object.entries(merged.sessions).every(([stage,value])=>value===receipt.sessions[stage as keyof typeof receipt.sessions]))savePublicSnapshot(snapshotKey,reply);
   }catch(e){errors[k]=message(e)}}}));
   if(current)setState(prior=>{const merged={...(prior.key===key?prior.values:saved)};for(const [k,value] of Object.entries(values))merged[k]=mergePublicSessionReceipts(merged[k],value);return {key,values:merged,errors}});return !Object.keys(errors).length;
  },marketRefresh.intraday);
  return()=>{current=false;stop()};
 },[key,active,revision,readSession,saved,watchlistPhase]);
 const values=state.key===key?state.values:saved;
 const quotes=useMemo(()=>{const result={...regular.quotes};for(const [k,receipt] of Object.entries(values)){
  const base=mergePublicQuotes({[k]:receipt.regular},result)[k];result[k]=selectPublicQuote(base,receipt.sessions);
 }return result;},[regular.quotes,values]);
 return {...regular,quotes,sessionErrors:state.key===key?state.errors:{},refresh:()=>{regular.refresh();setRevision(v=>v+1)}};
}
export function usePublicQuotes(entries:Pick<OrdinarySecurity,'symbol'|'venue'>[],active=true){return useCombinedQuoteKeys(entries.map(quoteKey),active)}
export function useWatchlistQuotes(entries:Pick<OrdinarySecurity,'symbol'|'venue'>[],active:boolean){
 const keys=entries.map(quoteKey);
 const [,setClock]=useState(0);
 useEffect(()=>{
  if(!active)return;
  let timer:ReturnType<typeof setTimeout>;
  const tick=()=>{
   clearTimeout(timer);
   if(document.visibilityState==='hidden')return;
   const now=Date.now();
   setClock(now);
   timer=setTimeout(tick,60_000-now%60_000);
  };
  tick();
  document.addEventListener('visibilitychange',tick);
  window.addEventListener('focus',tick);
  window.addEventListener('nanfeng:app-resume',tick);
  return ()=>{
   clearTimeout(timer);
   document.removeEventListener('visibilitychange',tick);
   window.removeEventListener('focus',tick);
   window.removeEventListener('nanfeng:app-resume',tick);
  };
 },[active]);
 const sessionNow=Date.now(),phase=currentWatchlistSession(sessionNow);
 const regular=useCombinedQuoteKeys(keys,active,phase??'none');
 const key=JSON.stringify([...new Set(keys.filter(supportsExtendedQuote))]);
 const attempts=useRef(new Map<string,number>());
 const [overnight,setOvernight]=useState<Record<string,PublicSessionQuote>>({});
 useEffect(()=>{
  if(!active||phase!=='overnight'||key==='[]')return;
  let current=true;
  const requested=JSON.parse(key) as string[];
  const stop=startMarketPolling(async()=>{
   const now=Date.now(),last=attempts.current;
   if(currentWatchlistSession(now)!=='overnight')return;
   const batch=requested.filter(k=>now<(last.get(k)??0)||now-(last.get(k)??0)>=marketRefresh.overnight)
    .sort((a,b)=>(last.get(a)??0)-(last.get(b)??0)).slice(0,6);
   for(const k of batch){
    last.delete(k);
    last.set(k,now);
    if(last.size>128)last.delete(last.keys().next().value!);
   }
   await Promise.all(batch.map(async k=>{
    const symbol=k.slice(2);
    try{
     const reply=await publicMarketRequest({action:'overnightQuote',symbol});
     const quote=parsePublicOvernightQuote(reply.body,symbol,reply.fetchedMs);
     if(!current||!selectWatchlistSession({overnight:quote}))return;
     setOvernight(prior=>{
      const old=prior[k];
      if(old&&(old.time>quote.time||old.time===quote.time&&(old.fetchedMs??0)>(quote.fetchedMs??0)))return prior;
      return {...Object.fromEntries(Object.entries(prior).filter(([id])=>last.has(id))),[k]:quote};
     });
    }catch{/* The row keeps its last valid in-session quote or shows the missing state. */}
   }));
  },marketRefresh.overnight);
  return ()=>{current=false;stop();};
 },[active,key,phase]);
 return {...regular,overnight,sessionNow,phase};
}
export function usePublicCharts(symbols:string[],range='1mo',active=true,includeVolatilityEvents=false,adjustment?:StockPriceBasis){
 const readChart=useMemo(()=>createPublicChartReader(),[]);
 const key=JSON.stringify([...new Set(symbols)]),[revision,setRevision]=useState(0);
 const latest=useCombinedQuoteKeys(symbols.map(tencentSymbol),active),volatility=useVolatilityQuotes(symbols,active);
 const selectionKey=JSON.stringify([key,range,adjustment]);
 const snapshotRange=adjustment?`${range}:${adjustment}`:range;
 const saved=useMemo(()=>{const result:Record<string,PublicChart>={};for(const symbol of JSON.parse(key) as string[]){const value=readPublicSnapshot(publicSnapshotKey('chart',[symbol],snapshotRange),r=>readChart(r.body,symbol,r.fetchedMs,range,adjustment));if(value)result[symbol]=value;}return result;},[key,range,readChart,snapshotRange,adjustment]);
 const savedEvents=useMemo(()=>includeVolatilityEvents?[...cachedVolatilityEvents(),...cachedVolatilityAutoEvents()]:[],[includeVolatilityEvents]);
 const [state,set]=useState<{key:string;values:Record<string,PublicChart>;errors:Record<string,string>;loading:boolean;volatilityEvents:VolatilityEvent[]}>(()=>({key:selectionKey,values:saved,errors:{},loading:false,volatilityEvents:savedEvents}));
 useEffect(()=>{
  if(!active||key==='[]')return;let current=true;
  const stop=startMarketPolling(async reason=>{
   set(s=>({key:selectionKey,values:s.key===selectionKey?s.values:saved,errors:s.key===selectionKey?s.errors:{},loading:true,volatilityEvents:s.volatilityEvents}));
   const force=revision>0||reason==='resume';
   const pendingEvents=includeVolatilityEvents?readVolatilityEvents(force).catch(()=>undefined):undefined;
   const values:Record<string,PublicChart>={},errors:Record<string,string>={};
   await Promise.all((JSON.parse(key) as string[]).map(async symbol=>{
    try{
     const {receipt,chart}=await loadPublicChart(symbol,range,adjustment,force,readChart);
     values[symbol]=chart;
     const snapshotKey=publicSnapshotKey('chart',[symbol],snapshotRange);
     const prior=readPublicSnapshot(snapshotKey,r=>readChart(r.body,symbol,r.fetchedMs,range,adjustment));
     if(mergePublicCharts(prior?{[symbol]:prior}:{},{[symbol]:chart})[symbol]===chart)savePublicSnapshot(snapshotKey,receipt);
     if(current&&!includeVolatilityEvents)set(s=>({...s,key:selectionKey,values:mergePublicCharts(s.key===selectionKey?s.values:saved,{[symbol]:values[symbol]}),errors:s.key===selectionKey?s.errors:{},loading:true}));
    }catch(e){errors[symbol]=message(e)}
   }));
   const fedEvents=await pendingEvents;
   if(current)set(s=>({key:selectionKey,values:mergePublicCharts(s.key===selectionKey?s.values:{},values),errors,loading:false,
    volatilityEvents:fedEvents?[...fedEvents,...cachedVolatilityAutoEvents()]:s.volatilityEvents}));
   if(current&&document.visibilityState!=='hidden'&&includeVolatilityEvents&&(values['^VIX']||values['^VXN'])){
    const officialCloses=alignVolatility(values['^VIX']?.dailyHistory,values['^VXN']?.dailyHistory);
    const covered=new Set(bundledEvents.filter(event=>!event.id.startsWith('fed-')).map(event=>event.marketDate??event.date));
    void refreshVolatilityAutoEvents(officialCloses,Date.now(),covered,publicMarketRequest).then(events=>{
     if(current)set(s=>({...s,volatilityEvents:[...cachedVolatilityEvents(),...events]}));
    });
   }
   return !Object.keys(errors).length;
  },chartRefreshMs(JSON.parse(key),range));
  return()=>{current=false;stop()};
 },[key,range,active,revision,readChart,includeVolatilityEvents,adjustment,selectionKey,snapshotRange]);
 const display=state.key===selectionKey?state:{key:selectionKey,values:saved,errors:{},loading:active,volatilityEvents:savedEvents};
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
 return {...display,chartValues:display.values,values,errors,refresh:()=>{setRevision(v=>v+1);latest.refresh();volatility.refresh()}};
}
