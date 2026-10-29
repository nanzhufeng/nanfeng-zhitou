import {useEffect,useRef} from 'react';
/** Reconnect only an already-authorized automatic offline session, never a login. */
export function useIdentityReconnect(enabled:boolean,scope:string,reconnect:()=>Promise<boolean>){
 const current=useRef(reconnect);current.current=reconnect;
 useEffect(()=>{
  if(!enabled)return;
  let disposed=false,running=false,foreground=document.visibilityState!=='hidden',attempt=0,last=0,timer:number|undefined;
  const clear=()=>{if(timer!==undefined)clearTimeout(timer);timer=undefined};
  const schedule=(delay:number)=>{clear();if(disposed||running||!foreground||!navigator.onLine)return;timer=window.setTimeout(run,Math.max(delay,5000-(Date.now()-last)))};
  const run=async()=>{timer=undefined;if(disposed||running||!foreground||!navigator.onLine)return;running=true;last=Date.now();let online=false;try{online=await current.current()}catch{/* Native authorization errors remain owned by Identity. */}finally{running=false;if(!disposed&&!online)schedule(Math.min(300000,30000*2**Math.min(attempt++,4)))}};
  const resume=()=>{foreground=document.visibilityState!=='hidden';schedule(0)};
  const hide=()=>{foreground=false;clear()};
  const visibility=()=>document.visibilityState==='hidden'?hide():resume();
  schedule(1000);window.addEventListener('online',resume);window.addEventListener('offline',hide);window.addEventListener('focus',resume);window.addEventListener('blur',hide);document.addEventListener('visibilitychange',visibility);
  return()=>{disposed=true;clear();window.removeEventListener('online',resume);window.removeEventListener('offline',hide);window.removeEventListener('focus',resume);window.removeEventListener('blur',hide);document.removeEventListener('visibilitychange',visibility)};
 },[enabled,scope]);
}
