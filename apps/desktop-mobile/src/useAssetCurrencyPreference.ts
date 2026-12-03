import {useCallback,useContext,useSyncExternalStore} from 'react';
import {AssetDisplayScope} from './AssetDisplaySession';
import type {DisplayCurrency} from './useAssetExchangeRates';
const eventName='nanfeng:asset-currency-preference';
const session=new Map<string,DisplayCurrency>();
const valid=(value:unknown):value is DisplayCurrency=>value==='CNY'||value==='USD'||value==='HKD';
/** Only a display currency code is persisted; never amounts or financial records. */
export function useAssetCurrencyPreference(surface:string,fallback:DisplayCurrency){
 const scope=useContext(AssetDisplayScope);
 const owner=scope?.preferenceOwner??scope?.scope??'guest';
 const key='nanfeng.asset-currency.v1:'+JSON.stringify([owner,surface]);
 const read=useCallback(()=>{try{const value=localStorage.getItem(key);return valid(value)?value:session.get(key)??fallback;}catch{return session.get(key)??fallback;}},[key,fallback]);
 const subscribe=useCallback((notify:()=>void)=>{const storage=(event:StorageEvent)=>{if(event.key===key||event.key===null){session.delete(key);notify();}};window.addEventListener(eventName,notify);window.addEventListener('storage',storage);return()=>{window.removeEventListener(eventName,notify);window.removeEventListener('storage',storage);};},[key]);
 const value=useSyncExternalStore(subscribe,read,()=>fallback);
 const choose=useCallback((next:DisplayCurrency)=>{if(!valid(next))return;try{localStorage.setItem(key,next);session.delete(key);}catch{session.set(key,next);}window.dispatchEvent(new Event(eventName));},[key]);
 return [value,choose] as const;
}
