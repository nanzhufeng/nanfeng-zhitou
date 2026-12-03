import {useCashPreferences} from './useCashPreferences';
import {checkedFinancialHistory,type FinancialHistory} from './financialHistoryRead';
import {checkedCashRead} from './checkedCashRead';
import {readOrdinaryOverview} from './ordinaryOverviewTransport';
import {useEffect,useMemo,useRef,useState} from 'react';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {ordinaryOverviewKey,checkedOrdinaryOverview,type OrdinaryOverviewData} from './ordinaryOverviewRead';
import {cashCanonical,cashSeriesKey,cashTime,makeCashQuery,type CashApplicability,type CashQuery,type CashPeriod,type CashSeries} from './cashQualityRead';
import {checkedReportedFinancials,type FinancialQuery,type FinancialRead} from './reportedFinancialsRead';
import {utcInputMillis,utcInputValue} from './reportingUtc';
export type FinancialSourceSelection={query:FinancialQuery|null;kind:CashPeriod['kind']};
export function useReportedFinancials(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,active:boolean){
 const owner=ordinaryOverviewKey(namespace,entry),empty={owner,kind:'annual' as CashPeriod['kind'],series:'',end:'',asof:'',known:''};
 const [editing,setEditing]=useState(empty),values=editing.owner===owner?editing:empty,view=data.cash;
 const candidates=useMemo(()=>{const map=new Map<string,CashSeries>();for(const p of view?.snapshots??[])if(p.period.kind===values.kind)map.set(cashSeriesKey(p.series),p.series);return [...map.values()]},[view,values.kind]);
 const series=candidates.find(s=>cashSeriesKey(s)===values.series)??(candidates.length===1?candidates[0]:null),ends=[...new Set((view?.snapshots??[]).filter(p=>series&&cashSeriesKey(p.series)===cashSeriesKey(series)&&p.period.kind===values.kind).map(p=>p.period.end))].sort().reverse();
 const end=ends.includes(values.end)?values.end:ends[0]??'',asof=values.asof||(view?utcInputValue(String(view.checked_ms)):''),known=values.known||(view?utcInputValue(String(view.checked_ms)):'');
 let query:FinancialQuery|null=null,validation='';
 try{if(!view)throw Error(data.cashError||'财报来源尚未核对。');if(!candidates.length)throw Error('这一期间类别暂无财报摘录，可在财务报表中记录或核对原件。');if(!series||!end)throw Error('请选择已归档财报的期间与口径。');const a=utcInputMillis(asof),k=utcInputMillis(known);if(!a||!k)throw Error('请核对UTC资料时点和知识时点。');const as_of_ms=Number(a),known_ms=Number(k);if(!cashTime(as_of_ms)||!cashTime(known_ms))throw Error('请核对UTC资料时点和知识时点。');if(Math.max(as_of_ms,known_ms)>Date.now())throw Error('读取时点不能晚于当前时间。');if(Date.parse(end+'T00:00:00Z')>as_of_ms)throw Error('资料时点不能早于财报期间结束日。');query={series,kind:values.kind,period_end:end,as_of_ms,known_ms};}catch(e){validation=e instanceof Error?e.message:'请核对所选财报口径。';}
 const preferences=useCashPreferences(owner,series),cashOptions=preferences.values;
 let cashQuery:CashQuery|null=null,cashValidation='请先选择并读取同期间财报。';
 if(cashOptions&&query&&view){
  if(query.kind==='year_to_date')cashValidation='累计期间现金指标暂不支持；未沿用年度或季度结果。';
  else try{
   // Both queries reread current sources in the original Native owner. The chosen
   // times were checked against now above; the previous overview is not a new cutoff.
   cashQuery=makeCashQuery({...view,checked_ms:Date.now()},query.series,query.kind==='independent_quarter'?'quarter':'annual',query.period_end,query.as_of_ms,query.known_ms,cashOptions.nearZero,cashOptions.applicability);cashValidation='';
  }catch(e){cashValidation=e instanceof Error?e.message:'请核对现金指标读取口径。'}
 }
 const key=cashCanonical([owner,view?.checked_ms,query??[values.kind,values.series,end,asof,known],cashOptions??null,cashQuery]),current=useRef({key,active}),epoch=useRef(0),pending=useRef<{key:string;epoch:number}|null>(null),alive=useRef(true);current.current={key,active};
 const [working,setWorking]=useState(''),[saved,setSaved]=useState<{key:string;query:FinancialQuery;result:FinancialRead;data:OrdinaryOverviewData;cash:ReturnType<typeof checkedCashRead>|null;cashError:string;history:FinancialHistory|null;historyError:string}|null>(null),[failure,setFailure]=useState<{key:string;message:string}|null>(null);
 useEffect(()=>{alive.current=true;return()=>{alive.current=false;epoch.current++}},[]);
 useEffect(()=>{epoch.current++;pending.current=null;setWorking('')},[key,active]);
 async function read(){if(!active||!query||data.loading||pending.current?.key===key)return;const issued={key,epoch:++epoch.current};pending.current=issued;setWorking(key);setFailure(null);
  try{
   const reply=await readOrdinaryOverview({request:{namespace,security:ordinarySecurityDeclaration(entry),financial_query:query,...(cashQuery?{cash_query:cashQuery}:{})}}),checked=checkedOrdinaryOverview(namespace,entry,reply),result=checkedReportedFinancials(reply,query,checked);
   let history:FinancialHistory|null=null,historyError='';try{history=checkedFinancialHistory(reply,query,checked)}catch{historyError='财报历史未能核对，单期指标保留。'}
   let cash:ReturnType<typeof checkedCashRead>|null=null,cashError='';
   if(cashQuery)try{if(!checked.cash)throw Error();cash=checkedCashRead(reply,cashQuery,checked.cash,checked)}catch{cashError='本次现金指标读取未能核对，原件披露字段保留。'}
   if(alive.current&&current.current.key===key&&current.current.active&&epoch.current===issued.epoch)setSaved({key,query,result,data:checked,cash,cashError,history,historyError});
  }
  catch{if(alive.current&&current.current.key===key&&current.current.active&&epoch.current===issued.epoch)setFailure({key,message:'本次披露财报读取未能核对，原有同口径结果保留。'});}
  finally{if(pending.current===issued){pending.current=null;if(alive.current)setWorking('')}}
 }
 useEffect(()=>{if(active&&!data.loading&&query&&saved?.key!==key&&failure?.key!==key)void read()},[key,active,data.loading]);
 return {sourceSelection:{query,kind:values.kind} satisfies FinancialSourceSelection,alignedCash:{outcome:saved?.key===key?saved.cash?.outcome??null:null,selected:series,busy:working===key,error:failure?.key===key?failure.message:saved?.key===key?saved.cashError:'',validation:preferences.error||cashValidation},values:{...values,end,asof,known},candidates,series,ends,validation,ready:active&&!data.loading&&!!query&&working!==key,busy:working===key,saved:saved?.key===key?saved:null,error:failure?.key===key?failure.message:'',read,setValues:(patch:Partial<Omit<typeof empty,'owner'>>)=>setEditing(old=>({...empty,...(old.owner===owner?old:{}),...patch}))};
}
