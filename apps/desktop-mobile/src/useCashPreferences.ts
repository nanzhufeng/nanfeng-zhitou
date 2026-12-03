import {useCallback,useSyncExternalStore} from 'react';
import {cashSeriesKey,type CashApplicability,type CashSeries} from './cashQualityRead';

type Choices={nearZero:string;applicability:CashApplicability};
const empty:Choices={nearZero:'',applicability:'unknown'};
const listeners=new Set<()=>void>();
// Only failed writes live here. Successful writes always read the durable owner.
const unsaved=new Map<string,string>();
const unavailable='!unavailable';
function subscribe(listener:()=>void){listeners.add(listener);window.addEventListener('storage',listener);return()=>{listeners.delete(listener);window.removeEventListener('storage',listener)}}
function decode(raw:string):Choices|null{
 if(!raw)return empty;
 try{const v=JSON.parse(raw);if(v?.version!==1||typeof v.nearZero!=='string'||v.nearZero.length>96||!['unknown','applicable','financial','reit','other_unsupported'].includes(v.applicability))return null;return {nearZero:v.nearZero,applicability:v.applicability}}catch{return null}
}
/** Explicit presentation choices only: never persist query times or financial results. */
export function useCashPreferences(owner:string,series:CashSeries|null){
 const key=series?`nanfeng.cash-preferences.v1:${JSON.stringify([owner,cashSeriesKey(series)])}`:'';
 const snapshot=useCallback(()=>{if(!key)return '';if(unsaved.has(key))return unsaved.get(key)!;try{return window.localStorage.getItem(key)??''}catch{return unavailable}},[key]);
 const raw=useSyncExternalStore(subscribe,snapshot,()=>''),decoded=decode(raw),values=decoded??empty;
 const error=unsaved.has(key)?'现金读取设置尚未保存，请重新选择或填写后重试。':raw===unavailable?'现金读取设置无法保存，请检查本机存储后重试。':decoded? '':'现金读取设置无法读取，请重新选择行业并填写阈值。';
 function setValues(patch:Partial<Choices>){
  if(!key)return;
  const next={...values,...patch},encoded=JSON.stringify({version:1,...next});
  if(!decode(encoded))return;
  try{window.localStorage.setItem(key,encoded);if(window.localStorage.getItem(key)!==encoded)throw Error();unsaved.delete(key)}catch{unsaved.set(key,encoded)}
  for(const listener of listeners)listener();
 }
 return {values,error,setValues};
}
