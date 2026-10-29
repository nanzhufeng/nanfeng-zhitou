import {useEffect,useRef,useState} from 'react';
import {ordinaryWatchlistKey,type OrdinaryWatchlist} from './ordinaryWatchlistStore';
import {readWatchlistManagement,watchlistManagementKey,writeWatchlistManagement,type WatchlistManagement,type WatchlistManagementAction} from './watchlistManagementStore';
export function useWatchlistManagement(scope:string,view:OrdinaryWatchlist|null,blocked:boolean){
 const [state,set]=useState<{scope:string;layout:WatchlistManagement|null;error:string;busy:boolean}>({scope,layout:null,error:'',busy:false});
 const current=useRef(scope);current.current=scope;const generation=useRef(0),pending=useRef(false);
 const refresh=()=>{try{const layout=readWatchlistManagement(window.localStorage,scope);set({scope,layout,error:'',busy:false});}catch{set({scope,layout:null,error:'自选管理资料无法读取，请重试。',busy:false});}};
 useEffect(()=>{generation.current++;pending.current=false;refresh();const receive=(e:StorageEvent)=>{if(e.storageArea===window.localStorage&&(e.key===watchlistManagementKey(scope)||e.key===null))refresh()};window.addEventListener('storage',receive);return()=>{generation.current++;window.removeEventListener('storage',receive)};},[scope]);
 async function save(action:WatchlistManagementAction){
  if(blocked||pending.current||!view||state.scope!==scope||!state.layout||state.error)return false;
  const issued=generation.current;pending.current=true;set(s=>({...s,busy:true}));
  try{
   if(!navigator.locks)throw Error('当前环境无法安全保存，请更新应用。');
   const layout=await navigator.locks.request(ordinaryWatchlistKey(scope),()=>{if(current.current!==scope||issued!==generation.current)throw Error('账号已切换。');return writeWatchlistManagement(window.localStorage,scope,view.revision,state.layout!.revision,action)});
   if(current.current!==scope||issued!==generation.current)return false;set({scope,layout,busy:false,error:''});return true;
  }catch(e){if(current.current===scope&&issued===generation.current)set(s=>({...s,busy:false,error:e instanceof Error?e.message:'保存失败，请重试。'}));return false;}
  finally{if(current.current===scope&&issued===generation.current)pending.current=false;}
 }
 return {...(state.scope===scope?state:{scope,layout:null,error:'',busy:false}),save,refresh};
}
