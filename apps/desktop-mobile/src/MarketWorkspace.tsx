import {usePublicCharts} from './usePublicMarket';
import {marketIndices} from './publicMarket';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import type {MarketInsight} from './MarketInsightPanel';
import {useState,useRef,useLayoutEffect} from 'react';
import {MarketToolRegistry} from './MarketToolRegistry';
import {MarketPageView} from './MarketPageView';
import {MarketSourceDetail,MarketSourcesView,type MarketSourceId} from './MarketSourcesView';
import {useMobileBack} from './mobileBack';
import {OrdinaryMarketEvents} from './OrdinaryMarketEvents';
type ReadingOrigin={scroll:number;focus:HTMLElement|null;label:string};
export function MarketWorkspace({onRules,onWatchlist,onResearch,onResearchHandoff,volatilityEntry,active=true,namespace='guest',readonly=false,sourceKnown=true,sourceId='current',onDraftChange,onUncertainChange}:{onSearch?:(query:string)=>void;volatilityEntry?:number;onRules?:(trigger:HTMLButtonElement)=>void;onWatchlist?:()=>void;onResearch?:()=>void;onResearchHandoff?:(insight:MarketInsight)=>void;active?:boolean;namespace?:string;readonly?:boolean;sourceKnown?:boolean;sourceId?:string;onDraftChange?:(dirty:boolean)=>void;onUncertainChange?:(uncertain:boolean)=>void}){
 const [tab,setTab]=useState('波动环境');
 // Prepare the approved public history before navigation; do not turn the
 // normal market page into a cold request placeholder for a performance shortcut.
 const live=usePublicCharts([marketIndices.vix,marketIndices.vxn],'5y',true,true);
 const vix=live.values[marketIndices.vix],vxn=live.values[marketIndices.vxn];
 const [source,setSource]=useState<MarketSourceId|null>(null),[tools,setTools]=useState(false),[returnTab,setReturnTab]=useState('观察与信息源');
 const [sourceGroup,setSourceGroup]=useState('波动');
 const [sourceOrigin,setSourceOrigin]=useState<string|null>(null);
 const root=useRef<HTMLElement>(null),detailReading=useRef<ReadingOrigin|null>(null),directoryReading=useRef<ReadingOrigin|null>(null);
 const pendingReading=useRef<{origin:ReadingOrigin|null}|null>(null),readingScope=useRef({namespace,sourceId});
 function remember():ReadingOrigin{const focus=document.activeElement instanceof HTMLElement&&root.current?.contains(document.activeElement)?document.activeElement:null;return {scroll:root.current?.closest('.investment-main')?.scrollTop??0,focus,label:focus?.textContent?.trim()??''};}
 function startAtTop(){pendingReading.current={origin:null};}
 useLayoutEffect(()=>{
  if(!active||readingScope.current.namespace!==namespace||readingScope.current.sourceId!==sourceId){detailReading.current=null;directoryReading.current=null;pendingReading.current=null;readingScope.current={namespace,sourceId};return;}
  const pending=pendingReading.current,element=root.current,main=element?.closest('.investment-main');if(!pending||!element||!main)return;
  pendingReading.current=null;main.scrollTop=pending.origin?.scroll??0;
  const available=(node:HTMLElement)=>element.contains(node)&&!node.closest('[hidden]')&&!node.matches(':disabled');
  const origin=pending.origin;
  const matches=origin?.label?[...element.querySelectorAll<HTMLButtonElement>('button')].filter(button=>available(button)&&button.textContent?.trim()===origin.label):[];
  const target=origin?.focus&&available(origin.focus)?origin.focus:matches.length===1?matches[0]:(element.querySelector<HTMLElement>('.market-source-detail h2')??element.querySelector<HTMLElement>('.market-page-heading nav button[aria-pressed=true]'));
  target?.focus({preventScroll:true});
 },[active,namespace,sourceId,tab,source,tools]);

 useLayoutEffect(()=>{
  if(!active||volatilityEntry===undefined)return;
  detailReading.current=null;directoryReading.current=null;pendingReading.current=null;
  setSourceOrigin(null);setSource(null);setTools(false);setTab('波动环境');
  const main=root.current?.closest('.investment-main');if(main)main.scrollTop=0;
 },[volatilityEntry,active]);
 function chooseTab(next:string){if(next===tab&&source===null&&!tools)return;detailReading.current=null;directoryReading.current=null;startAtTop();setSourceOrigin(null);setSource(null);setTools(false);setTab(next);}
 function back(){if(source!==null||tools){pendingReading.current={origin:detailReading.current};detailReading.current=null;setSource(null);setTools(false);setTab(returnTab);}else if(sourceOrigin){pendingReading.current={origin:directoryReading.current};directoryReading.current=null;setTab(sourceOrigin);setSourceOrigin(null);}}
 function openSources(group?:string){directoryReading.current=remember();detailReading.current=null;startAtTop();if(group)setSourceGroup(group);setSourceOrigin(tab);setSource(null);setTools(false);setTab('观察与信息源');}
 function openSource(id:MarketSourceId){detailReading.current=remember();startAtTop();setReturnTab(tab);setSource(id);setTools(false);setTab('观察与信息源');}
 function openTools(){detailReading.current=remember();startAtTop();setReturnTab(tab);setTools(true);}
 useMobileBack(active&&(source!==null||tools||tab==='观察与信息源'&&sourceOrigin!==null),back,30);
 return <MarketPageView rootRef={root} tab={tab} onTab={chooseTab} volatilityCharts={{vix,vxn}} volatilityEvents={live.volatilityEvents} volatilityLoading={live.loading} volatilityErrors={live.errors} onRetry={live.refresh} onSources={()=>openSource('vix')} onRules={onRules}>
  {tab==='观察与信息源'?(source?<MarketSourceDetail active={active} id={source} onBack={back} onVolatility={()=>chooseTab('波动环境')}/>:tools?<section className="market-source-manager" aria-label="工具管理"><WorkspaceSectionHeading title="工具管理" onBack={back} backLabel="返回信息源"/><MarketToolRegistry readonly/></section>:<MarketSourcesView active={active} group={sourceGroup} onGroup={setSourceGroup} onSource={openSource} onTools={openTools} onWatchlist={onWatchlist} onRules={onRules} onBack={sourceOrigin?back:undefined}/>):undefined}
  <div className="market-events-mount" hidden={tab!=='事件'}><OrdinaryMarketEvents readonly={readonly} sourceKnown={sourceKnown} sourceId={sourceId} onResearchHandoff={onResearchHandoff} onDraftChange={onDraftChange} onUncertainChange={onUncertainChange} namespace={namespace} active={active&&tab==='事件'} onSources={()=>openSources()} onResearch={onResearch}/></div>
 </MarketPageView>;
}
