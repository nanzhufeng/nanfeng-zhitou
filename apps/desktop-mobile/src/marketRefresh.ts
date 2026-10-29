// Fetch intervals do not describe exchange feed latency.
export const marketRefresh = {quotes:5_000,intraday:15_000,minutes:30_000,history:300_000,rankings:30_000,sectors:300_000,daily:900_000,search:300_000} as const;
export function chartRefreshMs(symbols:string[],range:string){
 if(symbols.length&&symbols.every(s=>s==='^VIX'||s==='^VXN'))return marketRefresh.daily;
 return range==='1d'?marketRefresh.intraday:/^m\d+$/.test(range)?marketRefresh.minutes:marketRefresh.history;
}
/** Completion-based scheduling prevents overlapping requests. Resume and reconnect fetch immediately. */
export function startMarketPolling(run:()=>Promise<boolean|void>,interval:number){
 let stopped=false,busy=false,failures=0,timer:ReturnType<typeof setTimeout>|undefined;
 const available=()=>document.visibilityState!=='hidden'&&navigator.onLine!==false;
 const tick=async()=>{
  if(stopped||busy)return;
  clearTimeout(timer);
  if(!available())return;
  busy=true;
  try{failures=await run()===false?failures+1:0}catch{failures++}
  finally{busy=false;if(!stopped&&available())timer=setTimeout(()=>void tick(),failures?Math.min(300_000,Math.max(15_000,interval)*2**Math.min(failures-1,4)):interval)}
 };
 const resume=()=>{if(!available())clearTimeout(timer);else void tick()};
 document.addEventListener('visibilitychange',resume);window.addEventListener('online',resume);window.addEventListener('offline',resume);
 void tick();
 return()=>{stopped=true;clearTimeout(timer);document.removeEventListener('visibilitychange',resume);window.removeEventListener('online',resume);window.removeEventListener('offline',resume)};
}
