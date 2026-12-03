import {useEffect,useState} from 'react';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinaryOverviewKey} from './ordinaryOverviewRead';
import {publicMarketRequest} from './publicMarket';
import {readNasdaqForecast,type NasdaqForecast} from './nasdaqForecast';
type Read=(request:{action:'earningsForecast';symbol:string})=>Promise<{body:string;fetchedMs:number}>;
type State={key:string;report:NasdaqForecast|null;loading:boolean;error:string};
/** Public transport only. A restore view, owner change or late response cannot
 * add live facts to the selected ordinary/identity Store. */
export function useNasdaqForecast(namespace:string,entry:OrdinarySecurity,active:boolean,allowed:boolean,read:Read=publicMarketRequest){
 const key=ordinaryOverviewKey(namespace,entry),supported=entry.symbol==='MSFT'&&entry.venue==='US'&&entry.kind==='stock'&&entry.currency==='USD';
 const [state,setState]=useState<State>({key,report:null,loading:false,error:''});
 useEffect(()=>{if(!active||!allowed||!supported)return;let cancelled=false;
  setState(previous=>({key,report:previous.key===key?previous.report:null,loading:true,error:''}));
  void read({action:'earningsForecast',symbol:'MSFT'}).then(receipt=>{
   if(receipt.fetchedMs>Date.now()+60000)throw Error('来源取得时间晚于本机时间。');const report=readNasdaqForecast(receipt.body,'MSFT',receipt.fetchedMs);
   if(!cancelled)setState(previous=>({key,report:previous.key===key&&previous.report&&previous.report.fetchedMs>report.fetchedMs?previous.report:report,loading:false,error:''}));
  }).catch(()=>{if(!cancelled)setState(previous=>({key,report:previous.key===key?previous.report:null,loading:false,error:'Nasdaq预期来源暂不可读取，请检查网络后重新打开数据详情。'}));});
  return()=>{cancelled=true};
 },[key,active,allowed,supported,read]);
 return active&&allowed&&supported&&state.key===key?state:{key,report:null,loading:false,error:''};
}
