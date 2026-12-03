import {writeAssetDisplay} from './assetDisplayUpdates';
import {FundMarketContext} from './AssetMarketContext';
import {AssetDisplaySession} from './AssetDisplaySession';
import {useContext,useCallback,useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {parseFundNav,type FundNavHistory} from './fundSnapshot';
import {readPublicFundNav,savePublicFundNav} from './publicFundNavCache';
import {currentFundSnapshots,readFundSnapshots,type SavedFundSnapshot,type SnapshotRequest} from './fundSnapshotStore';
export function useFundSnapshotAssets(request:SnapshotRequest|undefined,active:boolean,scope='isolated'){
 const shared=useContext(FundMarketContext),useShared=!!request&&shared?.scope===scope;
 const local=useFundSnapshotAssetsLocal(useShared?undefined:request,active&&!useShared,scope);
 return useShared?shared.value:local;
}
export function useFundSnapshotAssetsLocal(request:SnapshotRequest|undefined,active:boolean,scope='isolated',bootstrapKey?:string){
 type Saved={scope:string;all:SavedFundSnapshot[];histories:Record<string,FundNavHistory>;loaded:boolean};
 const sessionCache=useContext(AssetDisplaySession),sessionKey='funds:'+scope;
 const [state,setState]=useState<Saved>(()=>{const cached=sessionCache?.get(sessionKey) as Saved|undefined;return cached?.scope===scope?cached:{scope,all:[],histories:{},loaded:false}});
 const [error,setError]=useState(''),[busy,setBusy]=useState(false),[quoteErrors,setQuoteErrors]=useState<Record<string,string>>({});
 const api=useRef(request);api.current=request;const currentScope=useRef(scope);currentScope.current=scope;
 const originals=useRef<SavedFundSnapshot[]>([]);
 const epoch=useRef(0),reading=useRef(false),refreshing=useRef(false),last=useRef(0),rows=useRef<SavedFundSnapshot[]>([]),cache=useRef<Record<string,FundNavHistory>>({});
 const reload=useCallback(async()=>{if(!api.current||reading.current)return;const ticket=epoch.current,issued=currentScope.current,read=api.current;reading.current=true;setBusy(true);setError('');try{const saved=await readFundSnapshots(read,originals.current);if(ticket===epoch.current&&currentScope.current===issued&&api.current!==undefined){originals.current=saved;rows.current=currentFundSnapshots(saved);const restored={...cache.current};for(const code of new Set(rows.current.flatMap(s=>s.snapshot.rows.map(r=>r.code)))){const cached=readPublicFundNav(code);if(cached&&(!restored[code]||restored[code].points.at(-1)!.date<cached.points.at(-1)!.date))restored[code]=cached;}cache.current=restored;setState({scope:issued,all:saved,histories:restored,loaded:true})}}catch(e){if(ticket===epoch.current&&currentScope.current===issued)setError(e instanceof Error?e.message:'基金资料读取失败')}finally{if(ticket===epoch.current){reading.current=false;setBusy(false)}}},[]);
 const refresh=useCallback(async(force=false)=>{
  if(!api.current||refreshing.current||!rows.current.length||document.visibilityState==='hidden'||!navigator.onLine||!force&&Date.now()-last.current<600000)return;
  const ticket=epoch.current,issued=currentScope.current;refreshing.current=true;last.current=Date.now();setBusy(true);const failures:Record<string,string>={},codes=[...new Set(rows.current.flatMap(r=>r.snapshot.rows.map(p=>p.code)))];let cursor=0;
  const current=()=>ticket===epoch.current&&currentScope.current===issued&&!!api.current;
  try{await Promise.all(Array.from({length:Math.min(3,codes.length)},async()=>{while(cursor<codes.length&&current()&&document.visibilityState!=='hidden'){const code=codes[cursor++];try{const r=await invoke<{body:string;fetchedMs:number}>('public_market_request',{request:{action:'fundNav',symbol:code}});const parsed=parseFundNav(r.body,code,r.fetchedMs);if(current()){const old=cache.current[code];if(old&&old.points.at(-1)!.date>parsed.points.at(-1)!.date)throw Error('净值来源日期倒退，保留上次数据');cache.current={...cache.current,[code]:parsed};savePublicFundNav(code,r);setState(s=>s.scope===issued?{...s,histories:cache.current}:s)}}catch(e){if(current())failures[code]=e instanceof Error?e.message:'净值更新失败，请重试'}}}));}finally{if(current()){setQuoteErrors(failures);refreshing.current=false;setBusy(false)}}
 },[]);
 // Routing is not an authorization change: retain data while moving among pages.
 // Lock, logout, a new grant or owner change invalidates private data and late replies.
 useEffect(()=>{epoch.current++;const cached=request?sessionCache?.get(sessionKey) as Saved|undefined:undefined,prior=cached?.scope===scope?cached:undefined;originals.current=prior?.all??[];rows.current=prior?currentFundSnapshots(prior.all):[];cache.current=prior?.histories??{};reading.current=false;refreshing.current=false;last.current=0;setState(prior??{scope,all:[],histories:{},loaded:false});setQuoteErrors({});setError('');setBusy(false);if(request&&!prior?.loaded)void reload();return()=>{epoch.current++;originals.current=[];rows.current=[];cache.current={}}},[scope,request!==undefined,reload,sessionCache,bootstrapKey]);
 useEffect(()=>{if(request&&state.scope===scope&&state.loaded)writeAssetDisplay(sessionCache,sessionKey,state)},[state,scope,!!request,sessionCache]);
 const visible=!!request&&state.scope===scope,all=visible?state.all:[],histories=visible?state.histories:{};
 const key=all.map(s=>s.id).join(':');
 useEffect(()=>{if(!request||!all.length||!active)return;void refresh(true);const resume=()=>{if(document.visibilityState==='visible')void refresh(true)};const poll=()=>{if(document.visibilityState==='visible')void refresh()};const online=()=>{last.current=0;resume()};const timer=window.setInterval(poll,60000);window.addEventListener('online',online);document.addEventListener('visibilitychange',resume);return()=>{clearInterval(timer);window.removeEventListener('online',online);document.removeEventListener('visibilitychange',resume)}},[active,key,!!request,refresh]);
 return {all,current:currentFundSnapshots(all),histories,error:visible?error:'',quoteErrors:visible?quoteErrors:{},busy:visible&&busy,loaded:visible&&state.loaded,reload,refresh};
}
