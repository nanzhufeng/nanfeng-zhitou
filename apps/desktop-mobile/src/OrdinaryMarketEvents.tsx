import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {useCallback,useEffect,useRef} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import {MarketInsightPanel,type MarketInsight,type MarketInsightPresentation} from './MarketInsightPanel';
import {MarketEventsView} from './MarketEventsView';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';

function Events({displayScope,model,active,onSources,onResearch,onResearchHandoff,readonly,sourceKnown}:{displayScope:string;readonly:boolean;sourceKnown:boolean;model:MarketInsightPresentation;active:boolean;onSources:()=>void;onResearch?:()=>void;onResearchHandoff?:(insight:MarketInsight)=>void}){
 const editor=useWorkspaceSourceReading<boolean,HTMLDivElement>({active,scope:displayScope,retainWhenInactive:true,backPriority:40});
 const creating=editor.reading===true;
 const wasCreating=useRef(creating);
 useEffect(()=>{if(wasCreating.current&&!creating&&!model.uncertain)model.dismissMessage();wasCreating.current=creating},[creating,model.uncertain,model.dismissMessage]);
 return <div ref={editor.root} className="ordinary-market-events">
  {(!sourceKnown||readonly)&&<p className="market-events-message" role="status">{sourceKnown?'正在查看只读恢复观察。':'普通资料来源尚未核对。'}</p>}
  <div hidden={creating}><MarketEventsView feedback={model.message?<p className="market-events-message" role="status">{model.message}</p>:undefined} displayScope={displayScope} active={active&&!creating} insights={model.items??undefined} onSources={onSources} onResearch={onResearch} onResearchHandoff={onResearchHandoff} handoffDisabled={model.uncertain} onCreate={trigger=>{model.dismissMessage();editor.open(true,trigger)}} onRefresh={model.refresh} busy={model.busy} createDisabled={model.uncertain||readonly||!sourceKnown} renderReview={readonly?undefined:model.renderReview} reviews={model.reviews} originalLinks={model.originalLinks}/></div>
  <section ref={editor.reader} className="market-observation-editor" hidden={!creating} aria-label="新建产业观察">
   <WorkspaceSectionHeading title="新建产业观察" onBack={editor.close} backLabel="返回观察"/>
   {model.createForm}
   <p className="market-observation-note">保存本人观察及来源，后续可补充人工修订。</p>
  </section>
 </div>;
}
export function OrdinaryMarketEvents({namespace,active,onSources,onResearch,request:provided,onResearchHandoff,onDraftChange,onUncertainChange,readonly=false,sourceKnown=true,sourceId='current'}:{namespace:string;active:boolean;readonly?:boolean;sourceKnown?:boolean;sourceId?:string;onSources:()=>void;onResearch?:()=>void;onResearchHandoff?:(insight:MarketInsight)=>void;request?:(operation:Record<string,unknown>)=>Promise<unknown>;onDraftChange?:(dirty:boolean)=>void;onUncertainChange?:(uncertain:boolean)=>void}){
 const request=useCallback(async(operation:Record<string,unknown>)=>{
  if(!sourceKnown)throw Error('普通资料来源尚未核对。');
  if(readonly&&operation.action!=='market_insight_list')throw Error('恢复观察只读，请返回当前资料后编辑。');
  if(provided)return provided(operation);
  if(!isTauri())throw new Error('普通观察服务当前不可用，请在 App 中重试。');
  return invoke('ordinary_market_action',{request:{namespace,operation:{...operation,...(operation.action==='market_insight_list'?{}:{confirmed:true})}}});
 },[namespace,provided,readonly,sourceKnown,sourceId]);
 return <MarketInsightPanel onDraftChange={onDraftChange} onUncertainChange={onUncertainChange} active={active&&sourceKnown} readonly={readonly||!sourceKnown} securities={[]} request={request} scopeLabel="本地普通观察" render={model=><Events displayScope={JSON.stringify([namespace,sourceId,sourceKnown])} sourceKnown={sourceKnown} readonly={readonly} onResearchHandoff={onResearchHandoff} model={model} active={active} onSources={onSources} onResearch={onResearch}/>}/>;
}
