import {WorkspaceSeriesEmpty} from './WorkspaceSeriesEmpty';
import {FinancialSourceActions} from './FinancialSourceActions';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import './earnings-confirmed.css';
export type EarningsSnapshot={x:number;value:number;label:string;date:string};
export type EarningsChange={days:7|30|90;percent?:string;tone?:'up'|'down'|'neutral';amount?:string;history?:string;note?:string};
export function EarningsExpectationsView({metric,onMetric,year,onYear,years=[],unit,asOf,current,changes,series,range,historyGap=false,currentNote,chartMessage,onDetails,onResearch,onReminders}:{metric:string;onMetric:(metric:string)=>void;year:string;onYear:(year:string)=>void;years?:string[];unit:string;asOf?:string;current?:{value:string;date:string};changes?:EarningsChange[];series?:EarningsSnapshot[];range?:{min:number;max:number};historyGap?:boolean;currentNote?:string;chartMessage?:string;onDetails:()=>void;onResearch:()=>void;onReminders?:(trigger:HTMLButtonElement)=>void}){
 const available=series&&series.length>0&&range&&Number.isFinite(range.min)&&Number.isFinite(range.max)&&range.max>range.min&&series.every(p=>Number.isFinite(p.x)&&p.x>=0&&p.x<=1&&Number.isFinite(p.value)&&p.value>=range.min&&p.value<=range.max);
 const sharedNote=!current&&currentNote&&changes?.length===3&&changes.every(change=>!change.percent&&!change.amount&&change.note===currentNote)?currentNote:undefined;
 const sharedHistory=sharedNote&&changes?.every(change=>change.history===changes[0].history)?changes[0].history:undefined;
 const chartY=(value:number)=>range?304-(value-range.min)/(range.max-range.min)*304:0;
 const labelled=series?.filter((_,index)=>series.length<=6||index===0||index===series.length-1||index%Math.ceil((series.length-1)/5)===0)??[];
 const points=available?series.flatMap((p,i)=>i===0?[`${p.x*1040},${chartY(p.value)}`]:[`${p.x*1040},${chartY(series[i-1].value)}`,`${p.x*1040},${chartY(p.value)}`]).join(' '):'';
 return <section className="earnings-confirmed-view" aria-label="盈利预期">
  <h2><WorkspaceIcon name="trend"/>盈利预期</h2>
  <div className="earnings-control-row"><WorkspaceSectionTabs className="financial-control-tabs" label="盈利预期指标" items={['EPS','收入']} value={metric} onChange={onMetric}/><WorkspaceSectionTabs className="financial-control-tabs" label="盈利预期年度" items={years.length?years:['年度待读取']} value={year} onChange={onYear} disabled={!years.length}/><span>截至 {asOf??'—'} · {unit}</span></div>
  <div className="earnings-summary-grid"><div className="earnings-current"><span>当前预期{metric}</span><div><strong>{current?.value??'—'}</strong></div>{!sharedNote&&<small>{current?`${current.date} · ${unit}`:currentNote??'来源待读取'}</small>}</div>
   {([7,30,90] as const).map(days=>{const change=changes?.find(c=>c.days===days);return <div key={days}><span>近{days}日变化</span><div className={`earnings-change-row ${change?.percent?'':'is-unavailable'}`}>{change?.percent?<strong className={`earnings-change-pill is-${change.tone??'neutral'}`}>{change.percent}</strong>:<strong>—</strong>}{!sharedNote&&<span>{change?.amount??change?.note??'尚未读取'}</span>}</div>{!sharedHistory&&<small>{change?.history??'暂无可比较数据'}</small>}</div>})}
  </div>
  {sharedNote&&<p className="earnings-read-note" role="status">{sharedNote}{sharedHistory?` · ${sharedHistory}`:''}</p>}
  <h3 className="earnings-chart-title">{year?`${year} `:''}一致预期趋势{historyGap&&<small className="earnings-history-gap">部分比较窗口历史不足</small>}</h3>
  <div className={`earnings-step-chart ${available?'':'is-empty'}`} role={available?'img':'status'} aria-label={available?'一致预期快照阶梯图':'一致预期历史尚未读取'}>{available?<div className="earnings-chart-plot"><svg viewBox="0 0 1040 304" preserveAspectRatio="none" aria-hidden="true">{[0,1,2,3,4].map(i=><line key={i} x1="0" x2="1040" y1={i*76} y2={i*76} stroke="#e9e9e9" vectorEffect="non-scaling-stroke"/>)}{available&&<g fill="none" stroke="#78539e"><polyline points={points} strokeWidth="1.8" vectorEffect="non-scaling-stroke"/>{labelled.map((p,i)=><circle key={i} cx={p.x*1040} cy={chartY(p.value)} r="3.5" fill="#78539e"/>)}</g>}</svg>
   {available&&<>{[0,1,2,3,4].map(i=><span className="earnings-chart-y" key={i} style={{top:`${i*25}%`}}>{(range.max-(range.max-range.min)*i/4).toFixed(2)}</span>)}{labelled.map((p,i)=><span key={i} className="earnings-snapshot-label" style={{left:`${p.x*100}%`,top:`${chartY(p.value)/304*100}%`}}>{p.label}</span>)}{labelled.map((p,i)=><span key={i} className="earnings-chart-date" style={{left:`${p.x*100}%`}}>{p.date}</span>)}</>}
  </div>:<WorkspaceSeriesEmpty title="暂无一致预期历史" description={chartMessage??'可在数据详情中核对来源和期间。'}/>}</div>
  <FinancialSourceActions className="earnings-source-actions" onDetails={onDetails} onResearch={onResearch} onReminders={onReminders}/>
 </section>;
}
