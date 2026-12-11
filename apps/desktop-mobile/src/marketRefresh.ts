// Fetch intervals do not describe exchange feed latency.
export const marketRefresh = {quotes:5_000,intraday:15_000,overnight:60_000,minutes:30_000,history:300_000,rankings:30_000,sectors:300_000,daily:900_000,search:300_000} as const;
export function chartRefreshMs(symbols:string[],range:string){
 if(symbols.length&&symbols.every(s=>s==='^VIX'||s==='^VXN'))return marketRefresh.daily;
 return range==='1d'||range==='intraday'?marketRefresh.intraday:/^m\d+$/.test(range)?marketRefresh.minutes:marketRefresh.history;
}
/** Completion-based scheduling prevents overlapping requests. Resume and reconnect fetch immediately. */
export type MarketPollReason='initial'|'interval'|'resume';
export function startMarketPolling(run:(reason:MarketPollReason)=>Promise<boolean|void>,interval:number){
 let stopped=false,busy=false,resumePending=false,failures=0,timer:ReturnType<typeof setTimeout>|undefined;
 const available=()=>document.visibilityState!=='hidden'&&navigator.onLine!==false;
 const tick=async(reason:MarketPollReason='interval')=>{
  if(stopped)return;
  if(busy){if(reason==='resume')resumePending=true;return;}
  clearTimeout(timer);
  if(!available())return;
  if(reason==='resume')resumePending=false;
  busy=true;
  try{failures=await run(reason)===false?failures+1:0}catch{failures++}
  finally{busy=false;if(!stopped&&available()){if(resumePending){resumePending=false;void tick('resume')}else timer=setTimeout(()=>void tick(),failures?Math.min(300_000,Math.max(15_000,interval)*2**Math.min(failures-1,4)):interval)}}
 };
 const resume=()=>{if(!available())clearTimeout(timer);else void tick('resume')};
 document.addEventListener('visibilitychange',resume);window.addEventListener('online',resume);window.addEventListener('offline',resume);
 window.addEventListener('focus',resume);window.addEventListener('nanfeng:app-resume',resume);
 void tick('initial');
 return()=>{stopped=true;clearTimeout(timer);document.removeEventListener('visibilitychange',resume);window.removeEventListener('online',resume);window.removeEventListener('offline',resume);window.removeEventListener('focus',resume);window.removeEventListener('nanfeng:app-resume',resume)};
}
