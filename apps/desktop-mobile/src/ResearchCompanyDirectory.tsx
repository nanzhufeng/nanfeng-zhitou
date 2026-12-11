import {useEffect,useMemo,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {LedgerResponse,Security} from './Ledger';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {checkedOrdinarySecurity,ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {buildResearchStudyIndex,type ResearchStudy} from './researchStudyIndex';
import {ResearchIndexView} from './ResearchIndexView';

type Company={security:Security;entry:OrdinarySecurity;studies:ResearchStudy[];published:Set<string>;error:string};
const date=(ms:number)=>Number.isFinite(ms)&&ms>0&&ms<=253402300799999?new Date(ms).toLocaleString('zh-CN',{year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit'}):'未提供时间';

/** Reads the existing ordinary owner only; the original workbench owns every edit. */
export function ResearchCompanyDirectory({namespace,securities,mapping,active,onOpen,onTasks}:{namespace:string;securities:Security[];mapping:Map<string,OrdinarySecurity>;active:boolean;onOpen:(security:Security|null,trigger?:HTMLButtonElement)=>void;onTasks?:(trigger:HTMLButtonElement)=>void}){
 const [query,setQuery]=useState(''),[filterOpen,setFilterOpen]=useState(false),[readRevision,setReadRevision]=useState(0);
 // Keep a refresh in its existing content slot, but never reuse rows across a
 // namespace, Native identity or ordinary declaration change.
 const directoryKey=JSON.stringify([namespace,securities.filter(s=>s.kind==='stock').map(s=>[s.catalog,s.instrument,s.symbol,s.name,s.venue,s.currency,s.kind,mapping.has(s.instrument)?ordinarySecurityDeclaration(mapping.get(s.instrument)!):null])]);
 const [loaded,setLoaded]=useState<{key:string;companies:Company[];loading:boolean}>({key:directoryKey,companies:[],loading:true});
 useEffect(()=>{
  if(!active)return;
  const previous=loaded.key===directoryKey?loaded.companies:[];
  let current=true;setLoaded(value=>({key:directoryKey,companies:value.key===directoryKey?value.companies:[],loading:true}));
  void(async()=>{
   const companies:Company[]=[];
   for(const security of securities.filter(item=>item.kind==='stock')){
    if(!current)return;
    const entry=mapping.get(security.instrument);if(!entry)continue;
    try{
     const result=await invoke<LedgerResponse>('ordinary_security_overview',{request:{namespace,security:ordinarySecurityDeclaration(entry)}});
     if(!current)return;
     const checked=checkedOrdinarySecurity(entry,result.securities),view=result.research_view;
     if(!view?.scope.owner||view.scope.catalog!==checked.catalog||view.scope.entity!==checked.instrument)throw Error('研究范围无法核实');
     const studies=buildResearchStudyIndex(view.facts).studies;
     const published=new Set(view.facts.filter(f=>f.kind==='publication').map(f=>`${f.fact.frozen_candidate?.thesis_id}:${f.fact.frozen_candidate?.branch}`));
     companies.push({security:checked,entry,studies,published,error:''});
    }catch{const saved=previous.find(company=>company.security.catalog===security.catalog&&company.security.instrument===security.instrument);companies.push(saved?{...saved,error:'研究重读失败，显示上次读取内容；请进入详情重试。'}:{security,entry,studies:[],published:new Set(),error:'研究读取失败，请进入详情重读。'});}
   }
   if(current)setLoaded({key:directoryKey,companies,loading:false});
  })();
  return()=>{current=false};
 },[namespace,directoryKey,mapping,active,readRevision]);
 const companies=loaded.key===directoryKey?loaded.companies:[];
 const visible=companies.filter(c=>c.security.kind==='stock'&&`${c.security.name} ${c.security.symbol} ${c.studies.map(s=>s.title).join(' ')}`.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())).sort((a,b)=>(b.studies[0]?.modifiedMs??0)-(a.studies[0]?.modifiedMs??0));
 const shortDate=(ms:number)=>{if(date(ms)==='未提供时间')return '—';const d=new Date(ms),today=new Date();today.setHours(0,0,0,0);const day=new Date(ms);day.setHours(0,0,0,0);const days=Math.floor((today.getTime()-day.getTime())/86400000);return days===0?'今天':days===1?'昨天':days>1&&days<7?`${days}天前`:days>=7&&days<14?'上周':d.toLocaleDateString('zh-CN',{month:'2-digit',day:'2-digit'});};
 return <ResearchIndexView filterOpen={filterOpen} onFilter={()=>setFilterOpen(v=>!v)} query={query} onQuery={setQuery} onRead={()=>setReadRevision(value=>value+1)} onNew={trigger=>onOpen(null,trigger)} onTasks={onTasks} loading={loaded.key!==directoryKey||loaded.loading}
  items={visible.map(company=>{const study=company.studies[0];return {id:company.security.instrument,name:company.security.name,symbol:company.security.symbol,venue:company.entry.venue,empty:!study&&!company.error,title:study?.title??(company.error?'读取失败':'尚无已保存研究'),subtitle:company.error||`${company.studies.length} 项研究`,evidence:study?study.evidenceIds.length:null,status:company.error?'待重读':study?company.published.has(`${study.thesisId}:${study.branch}`)?'已发布':'草稿':'待资料',date:study?shortDate(study.modifiedMs):'—',dateTitle:study?date(study.modifiedMs):undefined,onOpen:trigger=>onOpen(company.security,trigger)};})}
 />
}
