import type {ReactNode} from 'react';
import {useTreasuryRates} from './useTreasuryRates';
import {usePublicMacro} from './usePublicMacro';
import {IndexQuote,indexQuote} from './IndexQuote';
import {MarketRankingLists} from './MarketRankingLists';
import {marketIndices,type PublicChart} from './publicMarket';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceIcon} from './WorkspaceIcon';
import {marketSourceById,type MarketSourceId} from './marketSourceCatalog';
import './market-overview.css';
const regionIndices={美股:['sp500','nasdaq','dow'],港股:['hsi','hscei','hstech'],A股:['csi300','sse','szse'],基金:[]} as const;
export type MarketRegion=keyof typeof regionIndices;
export function MarketOverviewView({region,onRegion,fundType,onFundType,onSource,onWatchlist,onSearch,active=true,values={},status}:{status?:ReactNode;active?:boolean;values?:Record<string,PublicChart>;region:MarketRegion;onRegion:(region:MarketRegion)=>void;fundType:string;onFundType:(type:string)=>void;onSource:(id:MarketSourceId)=>void;onWatchlist?:()=>void;onSearch?:(query:string)=>void}){
 return <div className="market-overview-view">
  <WorkspaceSectionTabs secondary className="market-region-tabs" label="市场范围" items={Object.keys(regionIndices)} value={region} onChange={name=>onRegion(name as MarketRegion)}/>
  {region!=='基金'?<div className="market-index-grid">{regionIndices[region].map(id=><button key={id} type="button" className="market-index-card" onClick={()=>onSource(id)}><IndexQuote quote={indexQuote(marketSourceById(id).name,values[marketIndices[id]])}/></button>)}</div>:<div className="market-fund-index"><WorkspaceSectionTabs secondary className="market-region-tabs" label="基金类型" items={['ETF','公募基金']} value={fundType} onChange={onFundType}/><p>{fundType}行情暂无可核对记录。</p><small>市场行情与个人基金资产分别呈现。</small></div>}
  {status}
  <MarketRankingLists active={active} region={region} onSearch={onSearch}/>
  {onWatchlist&&<div className="market-overview-actions"><button type="button" className="market-source-action" onClick={onWatchlist}><WorkspaceIcon name="star"/>查看自选<WorkspaceIcon name="arrow"/></button></div>}
 </div>;
}
export function MarketRiskView({active=true,onSource,onVolatility,onSources,onRules}:{active?:boolean;onSource:(id:MarketSourceId)=>void;onVolatility:()=>void;onSources:()=>void;onRules?:(trigger:HTMLButtonElement)=>void}){
 const treasury=useTreasuryRates(active),macro=usePublicMacro(active);
 const groups:[string,MarketSourceId[]][]=[['利率与债券',['ust2y','ust10y','move']],['信用与汇率',['credit','dxy']],['市场结构',['breadth','put-call']]];
 return <div className="market-risk-view"><header className="market-risk-summary"><div><h2>市场风险</h2><p>{treasury.values.ust2y||treasury.values.ust10y?'美债、美国高收益债利差与期权成交比率按公布日期更新。':'尚无可核对的指标与规则结果。'}</p></div><span>{treasury.values.ust2y||treasury.values.ust10y?'部分已接入':'待核对'}</span></header>{treasury.error&&<p role="status">{treasury.error}{treasury.fetchedMs?' 已保留上次数据。':''}</p>}
  <div className="market-risk-groups">{groups.map(([name,ids])=><section key={name}><h2>{name}</h2>{ids.map(id=>{const metric=marketSourceById(id),rate=treasury.values[id as keyof typeof treasury.values],metricValue=macro.values[id as keyof typeof macro.values];return <button className="market-risk-row" type="button" key={id} onClick={()=>onSource(id)}><span><strong>{metric.name}</strong><small>{metric.description}</small></span><span className="market-risk-value" data-metric={id}>{rate?<><strong>{rate.value.toFixed(2)}%</strong><small>{rate.changeBp===null?'前值暂无':`${rate.changeBp>0?'+':''}${rate.changeBp.toFixed(1)} bp`}</small><small>{rate.date}</small></>:metricValue?<><strong>{metricValue.value.toFixed(2)}{metricValue.unit}</strong><small>{metricValue.change}</small><small>{metricValue.date}{macro.errors[id]?' · 更新失败':''}</small></>:<>—<small>{macro.errors[id]??((treasury.loading&&['ust2y','ust10y'].includes(id)||macro.loading&&['credit','put-call'].includes(id))?'正在读取…':'尚未接入可靠数据源')}</small></>}</span><WorkspaceIcon name="arrow"/></button>})}</section>)}</div>
  <div className="market-risk-volatility"><h2>波动环境</h2><button className="market-source-link" type="button" onClick={onVolatility}><WorkspaceIcon name="trend"/><span><strong>VIX / VXN</strong><small>指数变化与日度历史</small></span><WorkspaceIcon name="arrow"/></button></div>
  <div className="market-overview-actions"><button className="market-source-action" type="button" onClick={onSources}><WorkspaceIcon name="file"/>原始数据与口径<WorkspaceIcon name="arrow"/></button>{onRules&&<button className="market-source-action" type="button" onClick={event=>onRules?.(event.currentTarget)}><WorkspaceIcon name="sliders"/>监测规则<WorkspaceIcon name="arrow"/></button>}</div>
 </div>;
}
