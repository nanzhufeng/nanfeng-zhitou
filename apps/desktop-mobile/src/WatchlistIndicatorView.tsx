import {useEffect,useRef,useState,type CSSProperties,type ReactNode,type Ref} from 'react';
import {useOrdinaryOverview} from './useOrdinaryOverview';
import {ordinaryReviewSummary,type OrdinaryOverviewData} from './ordinaryOverviewRead';
import type {WatchlistVisualRow} from './WatchlistPageView';
import {CompanyName} from './ResearchIndexView';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './watchlist-indicator.css';
const schemas={
 '盈利预期':{columns:['EPS 7日','EPS 30日','EPS 90日','收入30日','上／下修人数','状态'],details:[['目标财年','未提供'],['当前绝对预期','未提供'],['覆盖人数','未提供'],['实际比较日期','未提供'],['数据质量','来源待核对']]},
 '每股现金':{columns:['FCF同比','股数同比','FCF/share同比','SBC／FCF','提示'],details:[['财务期间','未提供'],['公告日期','未提供'],['数据源','未提供'],['计算口径','自由现金流采用经营现金流减现金资本开支；分母为同期稀释后加权平均股数。']]},
 '综合复核':{columns:['盈利预期','每股现金质量','估值与安全边际','市场波动','投资逻辑复核'],details:[['最近复核时间','未提供'],['数据质量','来源待核对'],['私人资产条件','须沿原授权来源单独核对'],['复核口径','分项核对，不合成买卖评分。']]}
} as const;
type Schema=typeof schemas[keyof typeof schemas];
function IndicatorEntry({metric,row,schema,overview,entryRef}:{metric:string;row:WatchlistVisualRow;schema:Schema;overview?:OrdinaryOverviewData;entryRef?:Ref<HTMLElement>}){
 const archive=overview?ordinaryReviewSummary(overview):null;
 const value=(label:string,index:number)=>row.kind==='etf'&&(metric!=='综合复核'||index<2)?'不适用':metric==='综合复核'&&archive&&label==='投资逻辑复核'?archive.researchLabel:metric==='综合复核'&&archive&&label==='估值与安全边际'?archive.valuationLabel:'待核对';
 const extra:[string,ReactNode][]=overview&&archive?[
  ['研究正式版本',archive.researchVersions===null?'未核对':`${archive.researchVersions} 个`],['估值正式版本',archive.valuationVersions===null?'未核对':`${archive.valuationVersions} 个`],
  ['研究归档读取',overview.loading?'正在读取':overview.research?'已读取归档':overview.researchError||'未核对'],['估值归档读取',overview.loading?'正在读取':overview.valuation?'已读取归档':overview.valuationError||'未核对']]:[];
 return <article ref={entryRef} className="watchlist-indicator-entry" aria-busy={overview?.loading||undefined}>
  <button className="watchlist-indicator-row" type="button" disabled={row.kind==='etf'&&metric!=='综合复核'} data-security-id={row.id} aria-label={`${row.openLabel??`查看 ${row.symbol} · ${row.name}`} · ${metric}`} onClick={row.onOpen}>
   <CompanyName name={row.name} symbol={row.symbol} subtitle={row.subtitle}/>{schema.columns.map((label,index)=><span className="watchlist-indicator-cell" key={label}><small>{label}</small><span>{value(label,index)}</span></span>)}
  </button>
  <details className="watchlist-indicator-more"><WorkspaceDisclosureSummary>{row.name} · 指标口径与来源</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[...schema.details,...extra,['公司指标适用性',row.kind==='etf'?'基金不适用':'行业及会计口径尚未核对']]}/></details>
 </article>;
}
function ReviewEntry({namespace,row,schema,active}:{namespace:string;row:WatchlistVisualRow&{declaration:NonNullable<WatchlistVisualRow['declaration']>};schema:Schema;active:boolean}){
 const root=useRef<HTMLElement>(null),[visible,setVisible]=useState(false);
 useEffect(()=>{if(!active){setVisible(false);return;}const element=root.current;if(!element||typeof IntersectionObserver==='undefined')return;
  let live=true;const observer=new IntersectionObserver(entries=>{if(live)setVisible(entries.some(entry=>entry.isIntersecting));},{root:element.closest('.investment-main'),rootMargin:'80px 0px'});observer.observe(element);
  return()=>{live=false;observer.disconnect();};
 },[active]);
 const data=useOrdinaryOverview(namespace,row.declaration,active&&visible);
 return <IndicatorEntry entryRef={root} metric="综合复核" row={row} schema={schema} overview={visible||!data.loading?data:undefined}/>;
}
/** Archive status uses original readonly records; financial metrics still require their own read model. */
export function WatchlistIndicatorView({metric,rows,namespace,active=true}:{metric:string;rows:WatchlistVisualRow[];namespace?:string;active?:boolean}){
 const schema=schemas[metric as keyof typeof schemas];if(!schema)return <p role="alert">指标视图无法核对，请返回行情。</p>;
 return <div className="watchlist-indicator-view" role="table" aria-label={`自选${metric}`} style={{'--indicator-count':schema.columns.length} as CSSProperties}>
  <div className="watchlist-indicator-columns" role="row"><span role="columnheader">名称 / 代码</span>{schema.columns.map(label=><span role="columnheader" key={label}>{label}</span>)}</div>
  {rows.map(row=>metric==='综合复核'&&namespace&&row.declaration?<ReviewEntry key={row.id} row={{...row,declaration:row.declaration}} namespace={namespace} schema={schema} active={active}/>:<IndicatorEntry key={row.id} row={row} metric={metric} schema={schema}/>)}
  <p className="watchlist-indicator-status">{metric==='综合复核'?'归档状态沿原证券声明核对，指标数值仍待核对。基金不套用公司指标。':'指标来源待核对。缺失保持未知，基金不套用公司指标。'}</p>
 </div>;
}
