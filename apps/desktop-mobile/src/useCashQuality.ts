import {checkedCashRead} from './checkedCashRead';
import {readOrdinaryOverview} from './ordinaryOverviewTransport';
import type {FinancialSourceSelection} from './useReportedFinancials';
import {cashAmountPresentation} from './cashAmountPresentation';
import {type CashGrowth} from './cashGrowthRead';
import {useEffect,useMemo,useRef,useState} from 'react';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {ordinaryOverviewKey,checkedOrdinaryOverview,type OrdinaryOverviewData} from './ordinaryOverviewRead';
import {cashSeriesKey,cashQueryKey,makeCashQuery,cashStatusNames,cashMetricText,type CashHistory,type CashApplicability,type CashOutcome,type CashQuery} from './cashQualityRead';
import {utcInputMillis,utcInputValue} from './reportingUtc';
import {useCashPreferences} from './useCashPreferences';
export function useCashQuality(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,active:boolean,period:string,alignment?:FinancialSourceSelection){
 const owner=ordinaryOverviewKey(namespace,entry),view=data.cash,window:CashQuery['window']=alignment?(alignment.query?.kind==='independent_quarter'?'quarter':'annual'):period==='年度'?'annual':period==='季度'?'quarter':'ttm';
 const kind=alignment?alignment.kind:window==='annual'?'annual':'independent_quarter';
 const candidates=useMemo(()=>{const series=new Map();for(const p of view?.snapshots??[])if(p.period.kind===kind)series.set(cashSeriesKey(p.series),p.series);return [...series.values()] as import('./cashQualityRead').CashSeries[]},[view,kind]);
 const selectionOwner=JSON.stringify([owner,window]),initial={owner:selectionOwner,series:'',end:'',asof:'',known:''};
 const [editing,setEditing]=useState(initial),values=editing.owner===selectionOwner?editing:initial;
 const selected=alignment?(candidates.find(s=>alignment.query&&cashSeriesKey(s)===cashSeriesKey(alignment.query.series))??null):candidates.find(s=>cashSeriesKey(s)===values.series)??(candidates.length===1?candidates[0]:null);
 const preferences=useCashPreferences(owner,selected);
 const nearZero=preferences.values.nearZero,applicability=preferences.values.applicability;
 const ends=[...new Set((view?.snapshots??[]).filter(p=>selected&&cashSeriesKey(p.series)===cashSeriesKey(selected)&&p.period.kind===kind).map(p=>p.period.end))].sort().reverse();
 const end=alignment?alignment.query?.period_end??'':ends.includes(values.end)?values.end:ends[0]??'',asof=alignment?(alignment.query?utcInputValue(String(alignment.query.as_of_ms)):''):values.asof||(view?utcInputValue(String(view.checked_ms)):''),known=alignment?(alignment.query?utcInputValue(String(alignment.query.known_ms)):''):values.known||(view?utcInputValue(String(view.checked_ms)):'');
 let query:CashQuery|null=null,validation=view?(candidates.length?'请选择期间与行业适用性，并填写近零阈值。':'所选期间暂无对应财报口径，可切换期间或记录原始财报。TTM需要四个连续独立季度。'):data.cashError||'现金财报来源待读取。';
 if(alignment&&(!alignment.query||alignment.kind==='year_to_date'))validation=alignment.kind==='year_to_date'?'累计期间现金指标暂不支持；未沿用年度或季度结果。':'请先选择并读取同期间财报。';
 else if(view&&selected&&end)try{query=makeCashQuery(alignment?{...view,checked_ms:Date.now()}:view,selected,window,end,Number(utcInputMillis(asof)),Number(utcInputMillis(known)),nearZero,applicability);validation='';}catch(e){validation=e instanceof Error?e.message:validation;}
 const key=JSON.stringify([owner,view?.checked_ms,alignment??null,query?cashQueryKey(query):[window,values.series,end,nearZero,applicability,asof,known]]);
 const [saved,setSaved]=useState<({key:string}&ReturnType<typeof checkedCashRead>)|null>(null),[failure,setFailure]=useState<{key:string;message:string}|null>(null),[working,setWorking]=useState('');
 const current=useRef({key,active}),alive=useRef(true),epoch=useRef(0),pending=useRef<{key:string;epoch:number}|null>(null);current.current={key,active};
 useEffect(()=>{alive.current=true;return()=>{alive.current=false;epoch.current++}},[]);
 useEffect(()=>{epoch.current++;pending.current=null;setWorking('')},[key,active]);
 const busy=working===key,outcome=saved?.key===key?saved.outcome:null;
 async function read(){
  if(!query||!active||data.loading||pending.current?.key===key)return;
  const issued={key,epoch:++epoch.current};pending.current=issued;setWorking(key);setFailure(null);
  try{const reply=await readOrdinaryOverview({request:{namespace,security:ordinarySecurityDeclaration(entry),cash_query:query}}),checked=checkedOrdinaryOverview(namespace,entry,reply);if(!checked.cash)throw Error();const result=checkedCashRead(reply,query,checked.cash,checked);
   if(alive.current&&current.current.key===key&&current.current.active&&epoch.current===issued.epoch)setSaved({key,...result});
  }catch{if(alive.current&&current.current.key===key&&current.current.active&&epoch.current===issued.epoch)setFailure({key,message:'本次读取未能核对，原有同口径结果保留。'});}
  finally{if(pending.current===issued){pending.current=null;if(alive.current)setWorking('');}}
 }
 useEffect(()=>{if(active&&!data.loading&&query&&saved?.key!==key&&failure?.key!==key)void read()},[key,active,data.loading]);
 const v=outcome?.values,unit=outcome?.series.currency;
 return {selectionLocked:!!alignment,selectionKind:kind,epsHistory:saved?.key===key?saved.epsHistory:null,epsHistoryError:saved?.key===key?saved.epsHistoryError:'',growth:saved?.key===key?saved.growth:null,growthError:saved?.key===key?saved.growthError:'',history:saved?.key===key?saved.history:null,historyError:saved?.key===key?saved.historyError:'',view,candidates,selected,ends,values:{...values,nearZero,applicability,end,asof,known},setValues:(patch:Partial<Omit<typeof initial,'owner'>>&Partial<{nearZero:string;applicability:CashApplicability}>)=>{const {nearZero:threshold,applicability:industry,...selection}=patch;if(threshold!==undefined||industry!==undefined)preferences.setValues({...threshold!==undefined?{nearZero:threshold}:{},...industry!==undefined?{applicability:industry}:{}});setEditing(old=>({...initial,...(old.owner===selectionOwner?old:{}),...(selection.series!==undefined&&selection.series!==values.series?{end:'',asof:'',known:''}:{}),...selection}))},busy,ready:active&&!data.loading&&!!query&&!busy,validation,error:preferences.error||(failure?.key===key?failure.message:''),read,outcome,note:outcome?(outcome.status==='ready'?'':cashStatusNames[outcome.status]):data.cashError||'请在数据详情核对读取口径。',display:v?{asOf:outcome!.period_end,currency:unit,...cashAmountPresentation(v,unit!),perShareUnit:`${unit}/股`,perShare:cashMetricText(v.per_share),sbcToFcf:cashMetricText(v.sbc_to_fcf_percent),cfoToIncome:cashMetricText(v.cfo_to_income),fcfToIncome:cashMetricText(v.fcf_to_income)}:undefined};
}
