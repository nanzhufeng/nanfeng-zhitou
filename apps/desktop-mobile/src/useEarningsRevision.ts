import {readOrdinaryOverview} from './ordinaryOverviewTransport';
import {useEffect,useMemo,useRef,useState} from 'react';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import type {EstimateSeries,OrdinaryEstimateView} from './ordinaryOverviewRead';
import {checkedEarningsBundle,earningsSeriesKey,makeEarningsQuery,type EarningsBundle} from './earningsRevisionRead';
import {utcInputMillis,utcInputValue} from './reportingUtc';
const reasons:Record<string,string>={current_missing:'当前来源不足',history_insufficient:'历史不足',missing_value:'数值缺失',stale:'来源过期',conflict:'来源冲突',unavailable_source:'来源不可用'};
const kindNames:Record<string,string>={near_zero_base:'近零基期，按绝对变化核对',negative_to_positive:'由亏转盈',positive_to_negative:'由盈转亏',negative_narrowed:'亏损收窄',negative_expanded:'亏损扩大',negative_to_zero:'亏损归零',zero_to_positive:'由零转正',zero_to_negative:'由零转负',unchanged:'未变化'};
export function useEarningsRevision({namespace,entry,view,active,metric,year}:{namespace:string;entry:OrdinarySecurity;view:OrdinaryEstimateView|null;active:boolean;metric:string;year:string}){
 const candidates=useMemo(()=>{const found=new Map<string,EstimateSeries>();for(const p of view?.snapshots??[])if(p.series.metric===(metric==='EPS'?'eps':'revenue'))found.set(earningsSeriesKey(p.series),p.series);return [...found.values()]},[view,metric]);
 const years=[...new Set([...candidates].sort((a,b)=>b.fiscal_end.localeCompare(a.fiscal_end)).map(s=>s.fiscal_year))],selectedYear=years.includes(year)?year:years[0]??'',options=candidates.filter(s=>s.fiscal_year===selectedYear);
 const baseKey=JSON.stringify([namespace,ordinarySecurityDeclaration(entry),view?.checked_ms,selectedYear,metric]);
 const initial={key:baseKey,series:'',nearZero:'',asof:view?utcInputValue(String(view.checked_ms)):'',known:view?utcInputValue(String(view.checked_ms)):''};
 const [editing,setEditing]=useState(initial),values=editing.key===baseKey?editing:initial;
 const setValues=(patch:Partial<Omit<typeof initial,'key'>>)=>setEditing(old=>({...initial,...(old.key===baseKey?old:{}),...patch,key:baseKey}));
 const selected=options.find(s=>earningsSeriesKey(s)===values.series)??(options.length===1?options[0]:null);
 const key=JSON.stringify([baseKey,selected?earningsSeriesKey(selected):null,values.nearZero,values.asof,values.known]);
 const [saved,setSaved]=useState<{key:string;bundle:EarningsBundle}|null>(null),[reading,setReading]=useState(''),[failure,setFailure]=useState<{key:string;message:string}|null>(null);
 const sequence=useRef(0),gate=useRef(false),scope=useRef(key),live=useRef(true),enabled=useRef(active);scope.current=key;enabled.current=active;
 useEffect(()=>{live.current=true;return()=>{live.current=false;sequence.current++}},[]);
 useEffect(()=>{sequence.current++;gate.current=false;setReading('');setFailure(null);},[key]);
 useEffect(()=>{if(!active){sequence.current++;gate.current=false;setReading('')}},[active]);
 const bundle=saved?.key===key?saved.bundle:null,busy=reading===key;
 let query:ReturnType<typeof makeEarningsQuery>|null=null,validation='';
 try{if(!view||!selected)throw Error(options.length>1?'请选择明确的供应商与会计口径。':'当前没有可读取的财年口径。');if(!values.nearZero.trim())throw Error('请按原单位填写近零阈值。');query=makeEarningsQuery(view,selected,Number(utcInputMillis(values.asof)),Number(utcInputMillis(values.known)),values.nearZero,{version:'erm-initial-thresholds-v1',mild_percent:'0.5',significant_percent:'2'});}catch(e){validation=e instanceof Error?e.message:'请核对读取口径。'}
 async function read(){if(!active||!view||!query||gate.current)return;const ticket=++sequence.current,issued=key,frozen=query;gate.current=true;setReading(key);setFailure(null);try{
  const response=await readOrdinaryOverview({request:{namespace,security:ordinarySecurityDeclaration(entry),estimate_query:frozen}});
  if(!live.current||!enabled.current||ticket!==sequence.current||scope.current!==issued)return;
  const result=checkedEarningsBundle(response,frozen,view);setSaved({key:issued,bundle:result});
 }catch{if(live.current&&ticket===sequence.current&&scope.current===issued)setFailure({key:issued,message:'预期修正读取未完成，请核对当前来源和读取口径后重试。'});}finally{if(live.current&&ticket===sequence.current&&scope.current===issued){gate.current=false;setReading('')}}}
 const unit=selected?.unit.replace('/share','/股')??(metric==='EPS'?`${entry.currency}/股`:entry.currency);
 const current=bundle?.current.status==='available'?{value:bundle.current.detail.snapshot.value!,date:bundle.current.detail.date+(bundle.current.detail.gap_days?` · 回退${bundle.current.detail.gap_days}日`:'')}:undefined;
 const changes=([7,30,90] as const).map(days=>{const outcome=bundle?.changes.find(row=>row.query.window_days===days)?.outcome;if(!outcome)return {days,note:busy?'核对中':'读取口径待确认',history:'尚未读取修正'};if(outcome.status==='unavailable')return {days,note:reasons[outcome.detail],history:'未计算修正'};const d=outcome.detail;return {days,percent:d.percent_change===null?undefined:d.percent_change+'%',tone:d.percent_change?.startsWith('-')?'down' as const:d.percent_change==='0'?'neutral' as const:'up' as const,amount:`${d.absolute_change} ${unit}`,history:`${kindNames[d.change_kind]?kindNames[d.change_kind]+' · ':''}${d.baseline_date} → ${d.current_date} · 实际${d.actual_interval_days}日`}});
 const plot=useMemo(()=>{
  if(!bundle||bundle.current.status!=='available'||!view)return null;
  const currentPoint=bundle.current.detail.snapshot;
  const points=view.snapshots.filter(p=>earningsSeriesKey(p.series)===earningsSeriesKey(bundle.query.series)&&p.observed_ms<=currentPoint.observed_ms&&p.recorded_ms<=bundle.query.known_ms).sort((a,b)=>a.observed_ms-b.observed_ms||a.recorded_ms-b.recorded_ms);
  if(points.length<2||points.some(p=>p.quality!=='available'||p.value===null)||new Set(points.map(p=>p.observed_ms)).size!==points.length)return null;
  const start=points[0].observed_ms,end=points.at(-1)!.observed_ms;if(end<=start)return null;
  const numbers=points.map(p=>Number(p.value));if(numbers.some(n=>!Number.isFinite(n)))return null;
  let min=Math.min(...numbers),max=Math.max(...numbers);if(min===max){const padding=Math.max(Math.abs(min)*.05,.01);min-=padding;max+=padding;}
  const date=new Intl.DateTimeFormat('zh-CN',{timeZone:bundle.query.series.timezone,year:'numeric',month:'2-digit',day:'2-digit'});
  return {range:{min,max},series:points.map((p,index)=>({x:(p.observed_ms-start)/(end-start),value:numbers[index],label:p.value!,date:date.format(new Date(p.observed_ms))}))};
 },[bundle,view]);
 return {currentNote:bundle?.current.status==='unavailable'?reasons[bundle.current.detail]:view?'读取口径待确认':'来源待读取',chartMessage:bundle?(bundle.current.status==='unavailable'?reasons[bundle.current.detail]:plot?undefined:'暂无足够、可连续核对的历史快照'):view?'先确认读取口径，再查看历史趋势':'一致预期历史待读取',years,year:selectedYear,options,selected,values,setValues,busy,ready:active&&!!query&&!busy,validation,error:failure?.key===key?failure.message:'',bundle,read,unit,current,changes,plot,asOf:bundle?new Intl.DateTimeFormat('zh-CN',{timeZone:bundle.query.series.timezone,year:'numeric',month:'2-digit',day:'2-digit'}).format(new Date(bundle.query.as_of_ms)):undefined};
}
