import {VolatilityPanel} from './VolatilityPanel';
import type {VolatilityEvent} from './volatilityEvents';
import type {PublicChart} from './publicMarket';
import type {ReactNode,Ref} from 'react';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceModuleHeading} from './WorkspaceModuleHeading';
import './market-confirmed.css';
export const marketPageTabs=['波动环境','事件','观察与信息源'] as const;
export type VolatilityPoint={x:number;value:number};
export type VolatilityQuote={name:'VIX'|'VXN';description:string;value:string;change?:string};
export function MarketPageView({tab,onTab,onSources,onRules,children,rootRef,volatilityCharts,volatilityEvents,volatilityLoading,volatilityErrors,onRetry}:{tab:string;onTab:(value:string)=>void;period?:string;onPeriod?:(value:string)=>void;session?:string;onSession?:(value:string)=>void;metric?:string;onMetric?:(value:string)=>void;quotes?:VolatilityQuote[];series?:{vix:VolatilityPoint[];vxn:VolatilityPoint[]};dates?:{label:string;x:number}[];spread?:string;percentile?:string;onSources:()=>void;onRules?:(trigger:HTMLButtonElement)=>void;children?:ReactNode;rootRef?:Ref<HTMLElement>;sessionOptions?:string[];volatilityCharts?:{vix?:PublicChart;vxn?:PublicChart};volatilityEvents?:VolatilityEvent[];volatilityLoading?:boolean;volatilityErrors?:Record<string,string>;onRetry?:()=>void}){
 return <section ref={rootRef} className="market-workspace market-confirmed-page" aria-label="市场观察台">
  <WorkspaceModuleHeading title="市场" className="market-page-heading" inline><WorkspaceSectionTabs label="市场分类" items={marketPageTabs} value={tab} onChange={onTab}/></WorkspaceModuleHeading>
  <div className="market-volatility-content" hidden={tab!=='波动环境'}>
   <VolatilityPanel historyEvents={volatilityEvents} vix={volatilityCharts?.vix} vxn={volatilityCharts?.vxn} loading={volatilityLoading} errors={volatilityErrors} onRetry={onRetry} onSources={onSources} onRules={onRules}/>
  </div>
  {children??(tab!=='波动环境'?<p className="market-tab-unavailable">{tab}来源尚未接入，未读取不代表市场正常。</p>:null)}
 </section>;
}
