import {checkedCashGrowth,type CashGrowth} from './cashGrowthRead';
import {useEffect,useMemo,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {ordinaryOverviewKey,checkedOrdinaryOverview,type OrdinaryOverviewData} from './ordinaryOverviewRead';
import {cashSeriesKey,cashQueryKey,makeCashQuery,checkedCashOutcome,checkedCashHistory,cashStatusNames,cashMetricText,type CashHistory,type CashApplicability,type CashOutcome,type CashQuery} from './cashQualityRead';
import {utcInputMillis,utcInputValue} from './reportingUtc';
export function useCashQuality(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,active:boolean,period:string){
 const owner=ordinaryOverviewKey(namespace,entry),view=data.cash,window:CashQuery['window']=period==='年度'?'annual':period==='季度'?'quarter':'ttm';
 const candidates=useMemo(()=>{const series=new Map();for(const p of view?.snapshots??[])if(p.period.kind===(window==='annual'?'annual':'independent_quarter'))series.set(cashSeriesKey(p.series),p.series);return [...series.values()] as import('./cashQualityRead').CashSeries[]},[view,window]);
 const [editing,setEditing]=useState({owner,series:'',end:'',nearZero:'',applicability:'unknown' as CashApplicability,asof:'',known:''});
 const initial={owner,series:'',end:'',nearZero:'',applicability:'unknown' as CashApplicability,asof:'',known:''},values=editing.owner===owner?editing:initial;
 const selected=candidates.find(s=>cashSeriesKey(s)===values.series)??(candidates.length===1?candidates[0]:null);
 const ends=[...new Set((view?.snapshots??[]).filter(p=>selected&&cashSeriesKey(p.series)===cashSeriesKey(selected)&&p.period.kind===(window==='annual'?'annual':'independent_quarter')).map(p=>p.period.end))].sort().reverse();
 const end=ends.includes(values.end)?values.end:ends[0]??'',asof=values.asof||(view?utcInputValue(String(view.checked_ms)):''),known=values.known||(view?utcInputValue(String(view.checked_ms)):'');
 let query:CashQuery|null=null,validation=view?(candidates.length?'请选择期间与行业适用性，并填写近零阈值。':'所选期间暂无对应财报口径，可切换期间或记录原始财报。TTM需要四个连续独立季度。'):data.cashError||'现金财报来源待读取。';
 if(view&&selected&&end)try{query=makeCashQuery(view,selected,window,end,Number(utcInputMillis(asof)),Number(utcInputMillis(known)),values.nearZero,values.applicability);validation='';}catch(e){validation=e instanceof Error?e.message:validation;}
 const key=JSON.stringify([owner,view?.checked_ms,query?cashQueryKey(query):[window,values.series,end,values.nearZero,values.applicability,asof,known]]);
 const [saved,setSaved]=useState<{key:string;outcome:CashOutcome;history:CashHistory|null;historyError:string;growth:CashGrowth|null;growthError:string}|null>(null),[failure,setFailure]=useState<{key:string;message:string}|null>(null),[working,setWorking]=useState('');
 const current=useRef({key,active}),alive=useRef(true),epoch=useRef(0),pending=useRef<{key:string;epoch:number}|null>(null);current.current={key,active};
 useEffect(()=>{alive.current=true;return()=>{alive.current=false;epoch.current++}},[]);
 useEffect(()=>{epoch.current++;pending.current=null;setWorking('')},[key,active]);
 const busy=working===key,outcome=saved?.key===key?saved.outcome:null;
 async function read(){
  if(!query||!active||data.loading||pending.current?.key===key)return;
  const issued={key,epoch:++epoch.current};pending.current=issued;setWorking(key);setFailure(null);
  try{const reply=await invoke('ordinary_security_overview',{request:{namespace,security:ordinarySecurityDeclaration(entry),cash_query:query}}),checked=checkedOrdinaryOverview(namespace,entry,reply);if(!checked.cash)throw Error();const result=checkedCashOutcome(reply,query,checked.cash);
   let history:CashHistory|null=null,historyError='';try{history=checkedCashHistory(reply,query,checked.cash)}catch{historyError='历史财报口径未能核对，当前期间结果保留。'}
   let growth:CashGrowth|null=null,growthError='';try{growth=checkedCashGrowth(reply,query,checked.cash,result)}catch{growthError='增长口径未能核对，当前期间及历史结果保留。'}
   if(alive.current&&current.current.key===key&&current.current.active&&epoch.current===issued.epoch)setSaved({key,outcome:result,history,historyError,growth,growthError});
  }catch{if(alive.current&&current.current.key===key&&current.current.active&&epoch.current===issued.epoch)setFailure({key,message:'本次读取未能核对，原有同口径结果保留。'});}
  finally{if(pending.current===issued){pending.current=null;if(alive.current)setWorking('');}}
 }
 const v=outcome?.values,unit=outcome?.series.currency;
 return {growth:saved?.key===key?saved.growth:null,growthError:saved?.key===key?saved.growthError:'',history:saved?.key===key?saved.history:null,historyError:saved?.key===key?saved.historyError:'',view,candidates,selected,ends,values:{...values,end,asof,known},setValues:(patch:Partial<Omit<typeof initial,'owner'>>)=>setEditing(old=>({...initial,...(old.owner===owner?old:{}),...patch})),busy,ready:active&&!data.loading&&!!query&&!busy,validation,error:failure?.key===key?failure.message:'',read,outcome,note:outcome?cashStatusNames[outcome.status]:data.cashError||'请在数据详情核对读取口径。',display:v?{asOf:outcome!.period_end,currency:unit,amountUnit:unit,shareUnit:'股',perShareUnit:`${unit}/股`,perShare:cashMetricText(v.per_share),operating:v.operating??undefined,capex:v.cash_capex??undefined,freeCash:v.free_cash??undefined,dilutedShares:v.diluted_shares??undefined,shareCompensation:v.share_compensation??undefined,netIncome:v.net_income??undefined,sbcToFcf:cashMetricText(v.sbc_to_fcf_percent),cfoToIncome:cashMetricText(v.cfo_to_income),fcfToIncome:cashMetricText(v.fcf_to_income)}:undefined};
}
