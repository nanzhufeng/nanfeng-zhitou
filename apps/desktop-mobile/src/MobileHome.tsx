import {indexQuote} from './IndexQuote';
import {usePublicCharts} from './usePublicMarket';
import {marketIndices} from './publicMarket';
import {HomeReminderRecords} from './HomeReminderRecords';
import type {WatchNotificationTarget} from './WatchPanel';
import {useState} from "react";
import {isTauri} from "@tauri-apps/api/core";
import {MARKET_TOOLS,openRegisteredMarketTool} from "./MarketToolRegistry";
import type {HomeResearchSource} from './HomeResearchRecords';
import {HomePageView} from "./HomePageView";
import type { WorkspaceView } from './workspaceNavigation';
import type { ReactNode } from 'react';

export type HomePresentation = { locked: boolean; marketSignals?: ReactNode; aiSignals?: ReactNode; reminders?: ReactNode };
export type HomeRenderer = (sources: HomePresentation) => ReactNode;

/** Honest unopened/private-data state; never embeds design-example prices. */
export function MobileHome({active=true,onNavigate,marketSignals,reminders,researchSource,onReminderOpen}:{active?:boolean;onNavigate?:(view:WorkspaceView)=>void;researchSource?:HomeResearchSource;onReminderOpen?:(target:WatchNotificationTarget)=>void;locked?:boolean;marketSignals?:ReactNode;aiSignals?:ReactNode;reminders?:ReactNode}){
 const [toolError,setToolError]=useState('');
 const indices=[['恒生指数',marketIndices.hsi],['标普500',marketIndices.sp500],['沪深300',marketIndices.csi300]],market=usePublicCharts(indices.map(([,symbol])=>symbol),'1d',active);
 async function openTool(url:string){try{if(isTauri())await openRegisteredMarketTool(url);else window.open(url,'_blank','noopener,noreferrer');setToolError('')}catch{setToolError('网站未能打开，请检查系统浏览器与网络后重试。')}}
 return <HomePageView metrics={indices.map(([name,symbol])=>indexQuote(name,market.values[symbol]))}
  tools={MARKET_TOOLS.map(tool=>({...tool,onOpen:()=>void openTool(tool.url)}))}
  reminderSlot={researchSource?<HomeReminderRecords source={researchSource} onOpen={target=>onReminderOpen?onReminderOpen(target):onNavigate?.('alerts')}/>:reminders}
  marketRetry={Object.keys(market.errors).length?market.refresh:undefined}
  marketSlot={marketSignals} error={toolError}/>;
}
