import {createContext,useCallback,useContext,useMemo,useSyncExternalStore} from 'react';
import {assetPlatforms,readPlatformRange,savePlatformRange,type AssetPlatform} from './assetPlatformRange';
const eventName='nanfeng:asset-platform-range';
export type PlatformRange={visible:readonly AssetPlatform[];error?:string;setVisible:(next:readonly AssetPlatform[])=>{ok:boolean;error?:string}};
export const AssetPlatformRangeContext=createContext<PlatformRange>({visible:assetPlatforms,setVisible:()=>({ok:false,error:'平台管理尚未就绪。'})});
export const useAssetPlatformRange=()=>useContext(AssetPlatformRangeContext);
export function useOwnedPlatformRange(owner:string):PlatformRange{
 const controller=useMemo(()=>{
  let last:AssetPlatform[]=[...assetPlatforms],failure:string|undefined,loaded=false;
  // Accessing localStorage itself can throw in restricted environments.
  const storage={getItem:(key:string)=>window.localStorage.getItem(key),setItem:(key:string,value:string)=>window.localStorage.setItem(key,value),removeItem:(key:string)=>window.localStorage.removeItem(key)};
  return {read:()=>{if(failure)return JSON.stringify({visible:last,error:failure});const state=readPlatformRange(storage,owner);if(!state.error){last=state.visible;loaded=true;}return JSON.stringify({...state,error:state.error?state.error+(loaded?'已保留当前范围。':'当前按全部平台显示和统计。'):undefined,visible:last})},save:(next:readonly AssetPlatform[])=>{const result=savePlatformRange(storage,owner,next);failure=result.error;window.dispatchEvent(new Event(eventName));return result}};
 },[owner]);
 const subscribe=useCallback((notify:()=>void)=>{window.addEventListener(eventName,notify);window.addEventListener('storage',notify);return()=>{window.removeEventListener(eventName,notify);window.removeEventListener('storage',notify)}},[]);
 const raw=useSyncExternalStore(subscribe,controller.read,()=>JSON.stringify({visible:assetPlatforms}));
 const state=useMemo(()=>JSON.parse(raw) as {visible:AssetPlatform[];error?:string},[raw]);
 return useMemo(()=>({...state,setVisible:controller.save}),[state,controller]);
}
