import {useEffect,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import type {LedgerResponse} from './Ledger';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {checkedOrdinarySecurity,ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {buildResearchStudyIndex} from './researchStudyIndex';
import {HomeResearchRows,type HomeResearch} from './HomePageView';

export type HomeResearchSource={namespace:string;sourceId:string;known:boolean;entries:OrdinarySecurity[];active?:boolean};
type RecordItem={id:string;name:string;symbol:string;topic:string;modifiedMs:number};

/** The same read-only overview and study index used by the ordinary directory. */
export function HomeResearchRecords({source,entries,onOpen,onResearch}:{source:HomeResearchSource;entries:OrdinarySecurity[];onOpen:(id:string)=>void;onResearch:()=>void}){
 const key=JSON.stringify([source.namespace,source.sourceId,source.known,entries.map(ordinarySecurityDeclaration)]);
 const [state,setState]=useState<{key:string;rows:RecordItem[];loading:boolean;failed:boolean}>({key,rows:[],loading:true,failed:false});
 useEffect(()=>{
  if(source.active===false)return;
  let current=true;
  setState(previous=>({key,rows:previous.key===key?previous.rows:[],loading:true,failed:false}));
  void(async()=>{
   const rows:RecordItem[]=[],failedIds=new Set<string>();let failed=false;
   if(!source.known){if(current)setState({key,rows:[],loading:false,failed:true});return;}
   for(const entry of entries){
    if(!current)return;
    try{
     if(!isTauri())throw Error('Native overview unavailable');
     const result=await invoke<LedgerResponse>('ordinary_security_overview',{request:{namespace:source.namespace,security:ordinarySecurityDeclaration(entry)}});
     if(!current)return;
     const security=checkedOrdinarySecurity(entry,result.securities),view=result.research_view;
     if(!view?.scope.owner||view.scope.catalog!==security.catalog||view.scope.entity!==security.instrument)throw Error('Research scope mismatch');
     const study=buildResearchStudyIndex(view.facts).studies[0];
     if(study)rows.push({id:entry.id,name:security.name,symbol:security.symbol,topic:study.title,modifiedMs:study.modifiedMs});
    }catch{failed=true;failedIds.add(entry.id);}
   }
   if(current)setState(previous=>({key,rows:[...rows,...(previous.key===key?previous.rows.filter(row=>failedIds.has(row.id)):[])],loading:false,failed}));
  })();
  return()=>{current=false};
 },[key,source.active]);
 const visible=state.key===key?state.rows:[],loading=state.key!==key||state.loading;
 const rows:HomeResearch[]=[...visible].sort((a,b)=>b.modifiedMs-a.modifiedMs||a.id.localeCompare(b.id)).slice(0,2).map(row=>({...row,onOpen:()=>onOpen(row.id)}));
 return <div className="home-research-records" aria-busy={loading}>
  <HomeResearchRows items={rows}/>
  {loading&&!rows.length?<p className="home-unavailable" role="status">正在读取研究记录…</p>:state.key===key&&state.failed?<p className="home-unavailable" role="status">部分研究未能读取{rows.length?'，显示已读取记录。':'。'}</p>:!rows.length?<p className="home-unavailable">尚无已保存的研究记录。</p>:null}
 </div>;
}
