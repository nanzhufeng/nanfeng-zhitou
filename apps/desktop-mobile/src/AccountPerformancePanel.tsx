import {AccountPerformancePlot, nearestChartDate} from './AccountPerformancePlot';
import {AccountBenchmarkIssues} from './AccountBenchmarkIssues';
import {isBenchmarkMarketClosed} from './accountBenchmarkMarketCalendar';
import {analysisCurrency} from './analysisLabels';
import {AnalysisMoney} from './AnalysisMoney';
import {useState,useRef,useEffect,useId,type ReactNode} from 'react';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceIcon} from './WorkspaceIcon';
import {assetMoney} from './assetMoney';
import {accountBenchmarks,benchmarkReading,type AccountPerformance,type PerformancePoint,type PrincipalReturn,type BenchmarkComparison,type ChartReading,type AccountCalendar,type AccountExposure} from './accountAnalysis';
type Props={archivePending?:boolean;onShare?:()=>void;exposure?:AccountExposure|null;privacyControl?:ReactNode;performance?:AccountPerformance;calendar?:AccountCalendar;principalDates?:string[];principal?:PrincipalReturn;masked:boolean;method:string;metric:string;onMethod:(v:string)=>void;onMetric:(v:string)=>void;benchmarks?:BenchmarkComparison[];benchmarkChoices?:string[];benchmarkIssues?:Record<string,string>;onBenchmarks?:(v:string[])=>void;onBenchmarkRetry?:()=>void;chartReading?:ChartReading;onChartReading?:(v:ChartReading)=>void};
const percentFormat=new Intl.NumberFormat('zh-CN',{style:'percent',maximumFractionDigits:2});
const percent=(v:string)=>percentFormat.format(Number(v));
const date=(v:number)=>new Date(v).toISOString().slice(0,10);
export function AccountPerformancePanel({archivePending,onShare,performance,calendar,exposure,principal,principalDates=[],privacyControl,masked,method,metric,onMethod,onMetric,benchmarks=[],benchmarkChoices,benchmarkIssues={},onBenchmarks,onBenchmarkRetry,chartReading,onChartReading,reportedMonth}:Props&{reportedMonth?:{period:string;percent:string;display?:string}}){
 const methodPicker=useRef<HTMLDetailsElement>(null);
 const amountPicker=useRef<HTMLDetailsElement>(null);
 const indexPicker=useRef<HTMLDetailsElement>(null);
 const chartIndexPicker=useRef<HTMLDetailsElement>(null);
 const infoPicker=useRef<HTMLDetailsElement>(null);
 useEffect(()=>{
  const pickers=[methodPicker,amountPicker,indexPicker,chartIndexPicker,infoPicker];
  const closeOutside=(event:Event)=>{
   const path=event.composedPath();
   for(const {current:picker} of pickers)if(picker?.open&&!path.includes(picker))picker.open=false;
  };
  const closeEscape=(event:KeyboardEvent)=>{
   if(event.key!=='Escape')return;
   for(const {current:picker} of pickers)if(picker?.open){picker.open=false;picker.querySelector<HTMLElement>('summary')?.focus()}
  };
  document.addEventListener('pointerdown',closeOutside,true);document.addEventListener('keydown',closeEscape);
  document.addEventListener('click',closeOutside,true);
  return()=>{document.removeEventListener('pointerdown',closeOutside,true);document.removeEventListener('click',closeOutside,true);document.removeEventListener('keydown',closeEscape)};
 },[]);
 const [localReading,setLocalReading]=useState<ChartReading>({});
 const saved=chartReading??localReading,expanded=saved.expanded??true;
 const tool=saved.position?'position':saved.extremes?'extremes':saved.drawdown?'drawdown':null;
 const patch=(value:ChartReading)=>onChartReading?onChartReading(value):setLocalReading(old=>({...old,...value}));
 const setTool=(next:typeof tool)=>patch({position:next==='position',extremes:next==='extremes',drawdown:next==='drawdown'});
 const fillId=useId();
 const points=performance?.points??[],last=points.at(-1);
 const readings=new Map(points.map((point,i)=>[point.at_ms,i]));
 const principalMode=method==='本金收益率';
 const principalDate=principalDates.length===1?Date.parse(principalDates[0]+'T00:00:00Z'):NaN;
 const latestPrincipal=principalMode?points.filter(point=>point.principal_return?.rate!=null).at(-1):undefined;
 const principalAnchor=principalMode&&!latestPrincipal&&Number.isFinite(principalDate)&&principal?.rate&&
  principalDate>=(performance?.from_ms??points[0]?.at_ms??principalDate)&&principalDate<=(last?.at_ms??principalDate)?principalDate:undefined;
 const visibleBenchmarks=benchmarks.filter(b=>benchmarkChoices?.includes(b.id));
 const benchmarkSeries=visibleBenchmarks.map(b=>{
  const aligned=principalMode?b.principal_points?.filter(point=>readings.has(point.at_ms)):undefined;
  if(aligned?.some(point=>point.rate!=null)){
   return {b,priceReference:false,values:aligned.map(point=>({at:point.at_ms,value:point.rate?.lower}))};
  }
  const reported=b.reported_daily;
  const priceReference=!!reported?.price_reference&&(method!=='时间加权'||!reported.points.some(point=>point.rate!=null));
  if(reported){
   const values:{at:number;value?:string}[]=[];
   if(method==='时间加权'||priceReference){
    for(const point of reported.points){
     const value=(priceReference?point.price_reference_rate:point.rate)?.lower;
     // A confirmed closure contributes no vertex. A quote or FX gap on an open session breaks the path.
     if(value==null&&point.quote_ms==null&&isBenchmarkMarketClosed(b.id,point.at_ms))continue;
     values.push({at:point.at_ms,value});
    }
   }
   return {b,values,priceReference};
  }
  if(method==='本金收益率'){
   const historical=b.daily_points?.some(point=>point.rate!=null)?b.daily_points
    :b.points.filter(point=>point.quote_ms===point.at_ms).map(point=>({at_ms:point.at_ms,rate:point.twr}));
   return {b,priceReference:true,values:historical.map(point=>({at:point.at_ms,value:point.rate?.lower}))};
  }
  const values=method==='时间加权'&&b.daily_points?.length
     ? b.daily_points.map(point=>({at:point.at_ms,value:point.rate?.lower}))
     : b.points.map(point=>({at:point.at_ms,value:method==='资金加权'?point.mwr_period?.lower:point.twr.lower}));
  return {b,values,priceReference};
 });
 const series=metric==='收益率'?benchmarkSeries:[];
 const accountDates=metric==='收益率'&&principalAnchor!=null&&!points.some(point=>point.at_ms===principalAnchor)
  ? [...points.map(point=>point.at_ms),principalAnchor].sort((a,b)=>a-b):points.map(point=>point.at_ms);
 const dates=[...new Set([...accountDates,...points.flatMap(p=>p.external_flows.map(f=>f.at_ms)),...series.flatMap(s=>s.values.map(p=>p.at))])].sort((a,b)=>a-b);
 const selectedAt=saved.cursor_ms==null?dates.at(-1):dates[nearestChartDate(dates,saved.cursor_ms)];
 const chartReadings=new Map(accountDates.map((at,i)=>[at,i]));
 const selected=selectedAt==null?undefined:points[readings.get(selectedAt)??-1];
 const reportedByDate=new Map(performance?.reported_daily?.points.map(point=>[point.at_ms,point]));
 const originalMwr=method==='资金加权'&&!!performance?.reported_daily?.points.some(point=>point.original_mwr_cumulative)
  &&!performance.reported_daily.points.some(point=>point.mwr);
 const rate=(point:PerformancePoint|undefined)=>{
  const reported=point&&reportedByDate.get(point.at_ms);
  if(reported&&method!=='本金收益率')return method==='时间加权'?reported.twr?.lower:reported.mwr?.lower;
  return method==='时间加权'?point?.twr.interval?.lower:method==='资金加权'?point?.mwr_period?.lower:point?.principal_return?.rate?.lower;
 };
 const amount=(v:string|null|undefined)=>masked?'••••':v==null?'—':assetMoney(v);
 const summary=principalMode?(latestPrincipal?.principal_return?.rate?.lower??principal?.rate?.lower):originalMwr&&last
  ?reportedByDate.get(last.at_ms)?.original_mwr_cumulative?.lower:rate(last);
 const originalMonthly=method==='时间加权'&&summary==null?reportedMonth:undefined;
 const summaryText=summary!=null?percent(summary):originalMonthly?.display??(originalMonthly?originalMonthly.percent+'%':undefined);
 const values=accountDates.map(at=>{
  const point=points[readings.get(at)??-1];
  if(metric==='总资产')return point?.net_assets;
  if(metric==='收益额')return point?.profit??point?.source_profit_display;
  if(originalMwr)return reportedByDate.get(at)?.original_mwr_cumulative?.lower;
  return rate(point)??(at===principalAnchor?principal?.rate?.lower:undefined);
 });
 const numeric=values.map(v=>v==null?null:Number(v)),valid=numeric.filter((v):v is number=>v!=null&&Number.isFinite(v));
 const plotValues=[...valid,...series.flatMap(s=>s.values.flatMap(p=>p.value==null?[]:[Number(p.value)]))].filter(Number.isFinite);
 const min=Math.min(...plotValues),max=Math.max(...plotValues);
 const padding=(max-min||Math.max(Math.abs(max)*.02,1))*.12;
 const low=metric==='总资产'&&min>0?min-padding:Math.min(0,min-padding);
 const high=metric==='总资产'&&min>0?max+padding:Math.max(0,max+padding);
 const span=high-low||1;
 const start=performance?.from_ms??points[0]?.at_ms??dates[0]??0,end=last?.at_ms??dates.at(-1)??start+1;
 const x=(at:number)=>62+(at-start)/(end-start||1)*516,y=(v:number)=>218-(v-low)/span*190;
 const paths:string[]=[];
 let path='';
 numeric.forEach((value,index)=>{
  if(value==null||!Number.isFinite(value)){if(path)paths.push(path);path='';return}
  path+=(path?' L':'M')+x(accountDates[index])+' '+y(value);
 });
 if(path)paths.push(path);
 const cleanArea=paths.length===1&&valid.length===numeric.length&&valid.length>1
  ? paths[0]+' L'+x(accountDates.at(-1)!)+' 218 L'+x(accountDates[0])+' 218 Z'
  : null;
 const format=(v:string|null|undefined)=>masked?'••••':v==null?'—':metric==='收益率'?percent(v):amount(v);
 const flows=points.flatMap(p=>p.external_flows).filter(f=>f.at_ms>=start&&f.at_ms<=end);
 const pointY=(at:number)=>{
  const value=numeric[chartReadings.get(at)??-1];
  return value!=null&&Number.isFinite(value)?y(value):undefined;
 };
 const onlyPoint=valid.length===1?accountDates[numeric.indexOf(valid[0])]:undefined;
 const isolatedPoints=valid.length>1?numeric.flatMap((value,index)=>{
  const hasValue=(i:number)=>numeric[i]!=null&&Number.isFinite(numeric[i]);
  return value!=null&&Number.isFinite(value)&&!hasValue(index-1)&&!hasValue(index+1)
   ?[{at:accountDates[index],value}]:[];
 }):[];
 const annual=last?.mwr_annualized.status.root?.lower,dd=performance?.observed_drawdown;
 const activeBenchmark=visibleBenchmarks[0],activeMeta=accountBenchmarks.find(b=>b.id===activeBenchmark?.id)??accountBenchmarks.find(b=>benchmarkChoices?.includes(b.id));
 const indexPointY=new Map<number,number>();
 const benchmarkPaths=series.flatMap(({b,values})=>{
  const segments:string[]=[];
  let segment='';
  for(const {at,value} of values){
   const numericValue=value==null?NaN:Number(value);
   if(!Number.isFinite(numericValue)){
    if(segment)segments.push(segment);
    segment='';
    continue;
   }
   const height=y(numericValue);
   segment+=(segment?' L':'M')+x(at)+' '+height;
   if(b===activeBenchmark)indexPointY.set(at,height);
  }
  if(segment)segments.push(segment);
  return segments.map((path,i)=><path key={b.id+i} data-benchmark={b.id} d={path} fill="none" stroke="var(--aa-plot-index)" strokeWidth="2"/>);
 });
 const benchmarkValue=(b:BenchmarkComparison,at:number|undefined)=>benchmarkReading(b,at,method);
 const activeSeries=benchmarkSeries[0];
 const independent=!!activeSeries?.priceReference;
 const benchmarkAt=principalMode?(latestPrincipal?.at_ms??principalAnchor):last?.at_ms;
 const latestBenchmark=activeBenchmark?benchmarkValue(activeBenchmark,benchmarkAt):null;
 const reference=latestBenchmark?.value?undefined:activeBenchmark?.reported_daily?.price_reference;
 const ownIndexDates=independent?activeSeries?.values.filter(point=>point.value!=null):undefined;
 const indexRate=independent?(reference?.rate.lower??ownIndexDates?.at(-1)?.value):latestBenchmark?.value?.lower;
 const referenceLead=independent&&method==='时间加权'&&reference&&reference.to_ms===last?.at_ms?reference.lead_pp:undefined;
 const lead=independent?referenceLead:latestBenchmark?.lead;
 const leadValue=lead?Number(lead.lower):undefined;
 const selectIndex=(id:string)=>{
  onBenchmarks?.([id]);
  for(const {current:picker} of [indexPicker,chartIndexPicker])if(picker)picker.open=false;
 };
 const indexOptions=(label:string)=>benchmarkChoices&&<div className="analysis-index-options" aria-label={label}>
  {accountBenchmarks.map(b=><button type="button" key={b.id} aria-label={b.name} aria-pressed={benchmarkChoices.includes(b.id)}
   onClick={()=>selectIndex(b.id)}><span className="analysis-index-name">{b.name}</span><span>{benchmarkChoices.includes(b.id)&&<WorkspaceIcon name="check"/>}</span></button>)}
 </div>;
 const tone=(v:string|null|undefined)=>v==null||masked?'':Number(v)>0?'is-gain':Number(v)<0?'is-loss':'is-flat';
 const summaryTone=tone(summary??originalMonthly?.percent);
 const cellsByDate=new Map([...(calendar?.months??[]),...(calendar?.days??[])].map(cell=>[cell.to_ms,cell]));
 const reading=(at:number)=>{
  const cell=cellsByDate.get(at);
  const isPeriod=cell!=null&&cell.from_ms!==cell.to_ms;
  const periodValue=metric==='收益额'?(cell?.profit??cell?.source_profit_display):metric==='总资产'?null:method==='时间加权'?cell?.twr?.lower:method==='资金加权'?cell?.mwr?.lower:cell?.principal?.lower;
  const selectedValue=values[chartReadings.get(at)??-1];
  const selectedFlows=flows.filter(flow=>flow.at_ms===at);
  return <div className="analysis-chart-tooltip" role="status" aria-label="收益同日读数">
   <strong>{date(at)}</strong>
   <div className="analysis-tooltip-row"><span></span><span>{metric==='总资产'?null:isPeriod?'当期':'当日'}</span><span>{metric==='总资产'?'总资产':originalMwr?'原报累计':'累计'}</span></div>
   <div className="analysis-tooltip-row"><span><i className="analysis-series-dot account"/>我的账户</span><strong className={tone(periodValue)}>{periodValue==null?null:format(periodValue)}</strong><strong className={metric==='总资产'?'':tone(selectedValue)}>{selectedValue==null?null:format(selectedValue)}</strong></div>
   {metric==='收益率'&&activeMeta&&<div className="analysis-tooltip-index">{series.length===0&&<div className="analysis-tooltip-row"><span><i className="analysis-series-dot index"/>{activeMeta.name}</span><span className="analysis-tooltip-missing">暂无数据</span></div>}{series.map(({b,priceReference})=>{
    const meta=accountBenchmarks.find(m=>m.id===b.id);
    const value=benchmarkValue(b,at);
    const independentValue=priceReference&&!b.reported_daily?series.find(item=>item.b===b)?.values.find(point=>point.at===at)?.value:undefined;
    const samePeriod=cell&&value.p?.from_ms!=null&&value.p.from_ms+86400000===cell.from_ms;
    let period=b.daily_points?.find(point=>point.at_ms===at)?.period_rate;
    if(b.reported_daily)period=(method==='时间加权'||priceReference)&&!isPeriod?value.reported?.period_rate:null;
    else if(method==='本金收益率'&&!priceReference)period=null;
    else if(method==='资金加权')period=samePeriod?value.p?.period_mwr:null;
    else if(isPeriod)period=samePeriod?value.p?.period_twr:null;
    const cumulative=priceReference?(b.reported_daily?value.reported?.price_reference_rate:independentValue==null?null:{lower:independentValue}):value.value;
    const missing=isBenchmarkMarketClosed(b.id,at)&&value.reported?.quote_ms==null?'休市'
     :value.reported?.issue?.includes('汇率')||value.reported?.period_issue?.includes('汇率')?'缺汇率'
     :value.reported&&value.reported.quote_ms==null?'缺报价':'暂无数据';
    return <div className="analysis-tooltip-row" key={b.id}>
     <span><i className="analysis-series-dot index"/>{meta?.name}</span>
     {period||cumulative?<><strong className={tone(period?.lower)}>{period?percent(period.lower):null}</strong><strong className={tone(cumulative?.lower)}>{cumulative?percent(cumulative.lower):null}</strong></>
       :<span className="analysis-tooltip-missing">{missing}</span>}
    </div>;
   })}</div>}
   {!readings.has(at)&&selectedValue==null&&<small>此日期没有账户估值</small>}
   {isPeriod&&<small>{date(cell.from_ms)} — {date(cell.to_ms)}</small>}
   {selectedFlows.map(flow=><small key={flow.id}>出入金 <AnalysisMoney amount={amount(flow.amount)} currency={performance?.currency}/></small>)}
  </div>;
 };
 const showAssets=metric==='总资产';
 const periodProfit=last?.profit??last?.source_profit_display;
 const usesPrincipalAmount=!showAssets&&periodProfit==null&&principal?.net_profit!=null;
 const headline=showAssets?last?.net_assets:periodProfit??principal?.net_profit;
 const amountSource=usesPrincipalAmount
  ?principalDates.length===1?'本金资料 · '+principalDates[0]:principalDates.length>1?'本金资料 · 多个来源日期':'本金资料'
  :null;
 const periodLabel=originalMonthly?originalMonthly.period+' 月度原报':principalMode?(latestPrincipal?date(latestPrincipal.at_ms):principalDates.join('、')||'尚无本金来源日期')
  :(performance?.from_ms!=null?date(performance.from_ms):'已有来源起点')+' 至 '+(last?date(last.at_ms):'最新来源');
 return <>
  <section className="analysis-card analysis-return-summary-card" aria-label="区间收益摘要">
   <div className="analysis-performance-total analysis-summary-grid">
    <div className="analysis-summary-amount-label">
     <details ref={amountPicker} className="analysis-method-picker analysis-summary-amount-picker">
      <summary aria-label="选择金额指标">{showAssets?'净资产':'累计收益额'}{performance?.currency&&'('+performance.currency+')'}<WorkspaceIcon name="arrow"/></summary>
      <div className="analysis-method-options" role="group" aria-label="金额指标">
       {['累计收益额','净资产'].map(label=><button key={label} type="button" aria-pressed={label===(showAssets?'净资产':'累计收益额')}
        onClick={()=>{onMetric(label==='净资产'?'总资产':'收益额');if(amountPicker.current)amountPicker.current.open=false}}>{label}</button>)}
      </div>
     </details>
     {privacyControl}
    </div>
    <div className="analysis-summary-rate-label">
     <details ref={methodPicker} className="analysis-method-picker">
      <summary aria-label="选择收益率方法">{method}<WorkspaceIcon name="arrow"/></summary>
      <div className="analysis-method-options" role="group" aria-label="收益率方法">
       {['时间加权','资金加权','本金收益率'].map(label=><button key={label} type="button" aria-pressed={label===method}
        onClick={()=>{onMethod(label);if(methodPicker.current)methodPicker.current.open=false}}>{label}</button>)}
      </div>
     </details>
     <details ref={infoPicker} className="analysis-summary-info"><summary aria-label="查看收益说明"><WorkspaceIcon name="info"/></summary><div><p>{periodLabel}</p>{method==='资金加权'&&annual!=null&&!originalMwr&&<p>年化 {masked?'••••':percent(annual)}</p>}{referenceLead&&reference?<p>指数对比 {date(reference.from_ms)} 至 {date(reference.to_ms)}</p>:independent&&<p>指数采用实际收盘序列。</p>}</div></details>
    </div>
    {headline!=null?<strong className={showAssets?'':tone(headline)}>{amount(headline)}</strong>:<small className="analysis-summary-amount-missing">{masked?'••••':'—'}</small>}
    {summaryText!=null?<span className={summaryTone}>{masked?'••••':summaryText}</span>:<small className="analysis-summary-rate-missing">{masked?'••••':'—'}</small>}
    {amountSource&&<small className="analysis-summary-amount-source">{amountSource}</small>}
   </div>
   <div className="analysis-summary-benchmark">
    <details ref={indexPicker} className="analysis-index-picker"><summary aria-label="选择对比指数"><i className={activeMeta?'analysis-series-dot index':'analysis-series-dot'}/>{!independent&&latestBenchmark?.value&&<small>同期</small>}{activeMeta?.name??'对比指数'}{indexRate!=null&&!masked&&<strong className={tone(indexRate)}>{percent(indexRate)}</strong>}<WorkspaceIcon name="arrow"/></summary>{indexOptions('对比指数')}</details>
    {onShare&&<button type="button" className="analysis-summary-share" onClick={onShare}>晒一晒</button>}
   </div>
  </section>
  <section className="analysis-card analysis-performance" aria-label="账户收益曲线">
   <div className="analysis-metric-switch"><WorkspaceSectionTabs secondary label="收益曲线指标" items={['收益率','收益额','总资产']} value={metric} onChange={onMetric}/></div>
   {metric==='收益率'&&<div className="analysis-curve-legend" data-comparison={!!activeMeta}>
    <div><span><i className="analysis-series-dot account"/>我的账户</span>{summaryText!=null&&<strong className={summaryTone}>{masked?'••••':summaryText}</strong>}{originalMwr&&<small>原报累计</small>}{originalMonthly&&<small>{originalMonthly.period} 原报</small>}</div>
    {activeMeta&&<div className="analysis-chart-index">
     <details ref={chartIndexPicker} className="analysis-index-picker">
      <summary aria-label="选择图表对比指数"><i className="analysis-series-dot index"/><span>{activeMeta.name}</span><WorkspaceIcon name="arrow"/></summary>
      {indexOptions('图表对比指数')}
     </details>
     {indexRate!=null&&!masked&&<strong className={tone(indexRate)}>{percent(indexRate)}</strong>}
    </div>}
    {lead&&leadValue!==undefined&&Number.isFinite(leadValue)&&<div className="analysis-lead">
     <span>{masked?'与指数对比':leadValue>0?'跑赢指数':leadValue<0?'跑输指数':'与指数持平'}</span>
     <strong className={tone(lead.lower)}>{masked?'••••':percentFormat.format(Math.abs(leadValue)/100)}</strong>
    </div>}
   </div>}
  {masked?<p className="analysis-empty-copy">金额与曲线已隐藏。</p>:plotValues.length?<>
   {expanded&&<AccountPerformancePlot dates={dates} start={start} end={end} metric={metric} cursorDate={saved.cursor_ms}
    onCursorDate={at=>patch({cursor_ms:at})} performance={performance} method={method}
    index={benchmarkChoices?.[0]} x={x} pointY={pointY} indexPointY={indexPointY} reading={reading} onlyPoint={onlyPoint}>
     {[0,1,2,3,4].map(i=>{const v=low+span*i/4;return <g key={i}><line x1="62" x2="578" y1={y(v)} y2={y(v)} className="analysis-chart-grid"/><text x="52" y={y(v)+4} textAnchor="end">{format(String(v))}</text></g>})}
     {low<=0&&high>=0&&<line x1="62" x2="578" y1={y(0)} y2={y(0)} className="analysis-chart-zero"/>}
     {cleanArea&&<><defs><linearGradient id={fillId} x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stopColor="var(--aa-plot-account)" stopOpacity=".15"/><stop offset="100%" stopColor="var(--aa-plot-account)" stopOpacity="0"/></linearGradient></defs><path d={cleanArea} fill={`url(#${fillId})`} className="analysis-chart-area"/></>}
     {paths.map((p,i)=><path key={i} d={p} fill="none" className="analysis-chart-line"/>)}
     {isolatedPoints.map(({at,value})=><circle key={at} cx={x(at)} cy={y(value)} r="3" fill="var(--aa-plot-account)" data-account-observation={at}/>)}
     {benchmarkPaths}
     {flows.map(f=><g key={f.id} transform={'translate('+(x(f.at_ms)-7)+' 222)'}><title>{f.amount==null?'出入金待核对':Number(f.amount)>=0?'入金':'出金'} {amount(f.amount)}</title><svg width="14" height="14" viewBox="0 0 24 24" style={{color:'var(--aa-action)'}}><WorkspaceIcon name="coins"/></svg></g>)}
     {tool==='extremes'&&valid.length>1&&[Math.max(...valid),Math.min(...valid)].map((v,i)=>{const index=numeric.indexOf(v);return <g className="analysis-chart-extreme" key={i}><line x1="62" x2="578" y1={y(v)} y2={y(v)}/><text x={Math.min(510,x(accountDates[index]))} y={y(v)+(i?18:-10)}>{i?'最低 ':'最高 '}<tspan className={metric==='总资产'?'':tone(values[index])}>{format(values[index])}</tspan></text></g>})}
     {tool==='drawdown'&&dd&&method==='时间加权'&&metric==='收益率'&&dd.peak_ms>=start&&dd.trough_ms<=end&&
      <g className="analysis-chart-drawdown">
       <rect className="analysis-chart-drawdown-window" x={x(dd.peak_ms)} y="14" width={Math.max(0,x(dd.trough_ms)-x(dd.peak_ms))} height="204"/>
       <text x={Math.max(125,Math.min(520,x(dd.trough_ms)))} y="208" textAnchor="middle">最大回撤 {percent(dd.rate.lower)}</text>
      </g>}
   </AccountPerformancePlot>}
   {expanded&&<>
    <div className="analysis-curve-tools" role="group" aria-label="辅助功能">
     <span aria-hidden="true">辅助功能</span>
     {([['position','仓位分析'],['extremes','区间极值'],['drawdown','最大回撤']] as const).map(([value,label])=>
      <label key={value}><input type="radio" name={fillId} checked={tool===value}
       onChange={()=>setTool(value)} onClick={()=>{if(tool===value)setTool(null)}}/><i aria-hidden="true"/><span>{label}</span></label>)}
    </div>
   {tool==='position'&&<div className="analysis-position-reading" aria-label="仓位分析结果">{exposure?<><div><span>证券仓位</span><strong>{exposure.rate?percent(exposure.rate.lower):'—'}</strong></div><span>{exposure.source_date} · {analysisCurrency(exposure.currency)}</span><dl className="analysis-metrics"><div><dt>证券市值</dt><dd><AnalysisMoney amount={amount(exposure.securities_value)} currency={exposure.currency}/></dd></div><div><dt>净资产</dt><dd><AnalysisMoney amount={amount(exposure.net_assets)} currency={exposure.currency}/></dd></div><div><dt>现金余额</dt><dd><AnalysisMoney amount={amount(exposure.cash)} currency={exposure.currency}/></dd></div><div><dt>融资</dt><dd><AnalysisMoney amount={amount(exposure.financing)} currency={exposure.currency}/></dd></div></dl>{exposure.issue&&<p>{exposure.issue}</p>}</>:<span>尚无同日证券市值与净资产，无法计算该来源日期的仓位。</span>}</div>}
   </>}
   <button type="button" className="analysis-curve-collapse" aria-expanded={expanded} onClick={()=>patch({expanded:!expanded})}>{expanded?'收起曲线':'展开曲线'}<WorkspaceIcon name="arrow"/></button>
  </>:metric==='收益额'?<p className="analysis-empty-copy">{archivePending?'正在补齐该区间的收益额。':'暂无可绘制的收益额记录。'}</p>:null}
  <AccountBenchmarkIssues issues={benchmarkIssues} onRetry={onBenchmarkRetry}/>
 </section>
 </>
}
