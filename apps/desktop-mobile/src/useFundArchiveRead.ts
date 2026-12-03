import {useEffect,useRef,useState} from 'react';

/** Owns the whole read → submit → authoritative reread interval. */
export function useFundArchiveRead(enabled:boolean,onError:(message:string)=>void){
 const running=useRef(false),mounted=useRef(true),permitted=useRef(enabled),generation=useRef(0);
 const [busy,setBusy]=useState(false);
 permitted.current=enabled;
 useEffect(()=>{mounted.current=true;return()=>{mounted.current=false;generation.current++}},[]);
 useEffect(()=>{generation.current++},[enabled]);
 async function read(file:File|null,submit:(raw:number[])=>Promise<unknown>){
  if(!file||running.current||!permitted.current)return;
  if(file.size>16384){onError('文件上限16KiB');return}
  const started=generation.current;
  running.current=true;setBusy(true);
  try{
   const bytes=await file.arrayBuffer();
   if(!mounted.current||!permitted.current||started!==generation.current)return;
   if(bytes.byteLength>16384)throw new Error('文件上限16KiB');
   await submit(Array.from(new Uint8Array(bytes)));
  }catch(error){if(mounted.current&&permitted.current)onError('文件读取失败，原输入保留：'+String(error))}
  finally{running.current=false;if(mounted.current)setBusy(false)}
 }
 return {busy,running,read};
}
