import {createContext,useContext,useEffect,useRef,useState} from 'react';
import {buildResearchStudyIndex} from './researchStudyIndex';
import type {LedgerResponse} from './Ledger';
import type {ResearchView} from './ResearchPanel';
import {OrdinaryResearchDraftContext} from './OrdinaryResearchDraft';
import type {DraftRef} from './PrivateCandidateCheckpoint';

export const OrdinaryResearchNavigationContext=createContext<string|undefined>(undefined);
export type ReadingPosition={version:1;catalog:string;entity:string;thesisId:string;branch:string;query:string;source:string};
const key=(scope:string)=>`nanfeng.ordinary-research-position.v1:${encodeURIComponent(scope)}`;
const id=(value:unknown):value is string=>typeof value==='string'&&/^[0-9a-f]{32}$/.test(value);
function read(scope:string):ReadingPosition|null{
 const raw=window.localStorage.getItem(key(scope));if(raw===null)return null;
 if(raw.length>4096)throw Error('阅读位置过大。');
 const v=JSON.parse(raw);
 if(!v||typeof v!=='object'||Array.isArray(v)||Object.keys(v).sort().join(',')!=='branch,catalog,entity,query,source,thesisId,version'||v.version!==1||!id(v.catalog)||!id(v.entity)||!(v.thesisId===''||id(v.thesisId))||typeof v.branch!=='string'||!v.branch.trim()||v.branch!==v.branch.trim()||new TextEncoder().encode(v.branch).length>64||v.branch.includes('\0')||typeof v.query!=='string'||v.query.length>256||typeof v.source!=='string'||v.source.length>1024)throw Error('阅读位置格式无法核实。');
 return v;
}

// Ordinary display metadata only. Never persist drafts, bodies, grants, preview
// tokens, confirmation flags, or private research through this context.
export function useOrdinaryResearchResume({active,untouched,directoryKey,knownScope,request,onResume,position}:{active:boolean;untouched:boolean;directoryKey:string;knownScope:(s:ReadingPosition)=>boolean;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;onResume:(s:ReadingPosition,v:ResearchView)=>void;position:ReadingPosition|null}){
 const namespace=useContext(OrdinaryResearchNavigationContext),draftClient=useContext(OrdinaryResearchDraftContext),scope=active?namespace:undefined;
 const [state,setState]=useState<{scope?:string;ready:boolean;notice:string}>({ready:false,notice:''});
 const [draftRefs,setDraftRefs]=useState<{scope?:string;refs:DraftRef[]}>({refs:[]});
 const latest=useRef({scope,untouched,knownScope,request,onResume});latest.current={scope,untouched,knownScope,request,onResume};
 useEffect(()=>{
  let alive=true;setState({scope,ready:false,notice:''});setDraftRefs({scope,refs:[]});
  if(!scope)return;
  void(async()=>{
   try{
    if(!latest.current.untouched)return;
    const drafts=await draftClient?.list?.()??[];
    if(alive&&latest.current.scope===scope)setDraftRefs({scope,refs:drafts});
    const draft=drafts.at(-1);
    const saved=read(scope)??(draft?{version:1 as const,catalog:draft.scope.catalog,entity:draft.scope.entity,thesisId:draft.scope.thesis_id,branch:draft.scope.branch,query:'',source:''}:null);if(!saved)return;
    if(!latest.current.knownScope(saved))throw Error('原证券身份不在当前普通资料范围。');
    const response=await latest.current.request({action:'research_view',selection:{catalog:saved.catalog,entity:saved.entity,thesis_id:saved.thesisId||'0'.repeat(32),branch:saved.branch}});
    if(!alive||latest.current.scope!==scope||!latest.current.untouched)return;
    const view=response.research_view;
    if(!view||view.scope.catalog!==saved.catalog||view.scope.entity!==saved.entity)throw Error('原研究读回范围不一致。');
    const index=buildResearchStudyIndex(view.facts);
    if(saved.thesisId&&!index.studies.some(s=>s.thesisId===saved.thesisId&&s.branch===saved.branch)&&!drafts.some(d=>d.scope.owner===view.scope.owner&&d.scope.catalog===saved.catalog&&d.scope.entity===saved.entity&&d.scope.thesis_id===saved.thesisId&&d.scope.branch===saved.branch))throw Error('原研究分支已无法核对。');
    const source=saved.source&&index.sources.some(s=>s.key===saved.source)?saved.source:'';
    latest.current.onResume({...saved,source},view);
    setState({scope,ready:true,notice:source!==saved.source?'原来源筛选已无法核对，现显示全部来源。':''});
   }catch(error){if(alive&&latest.current.scope===scope&&latest.current.untouched)setState({scope,ready:true,notice:`普通研究阅读位置未恢复：${String(error)} 原资料保留，请手动选择。`});}
   finally{if(alive&&latest.current.scope===scope)setState(s=>s.ready?s:{scope,ready:true,notice:''});}
  })();
  return()=>{alive=false};
 },[scope,directoryKey]);
 // New drafts are created after the initial resume read. Refresh their local
 // directory when navigating so a preserved unpublished study can be selected
 // without rebuilding the page. Never resume or execute a business operation here.
 useEffect(()=>{
  let alive=true;
  if(!scope)return;
  void draftClient?.list?.().then(refs=>{
   if(alive&&latest.current.scope===scope)setDraftRefs({scope,refs});
  }).catch(()=>{if(alive&&latest.current.scope===scope)setState(s=>({...s,notice:'普通草稿目录未能更新，请保留当前输入后重读。'}));});
  return()=>{alive=false};
 },[scope,draftClient,position?.catalog,position?.entity,position?.thesisId,position?.branch]);
 useEffect(()=>{
  if(!scope||state.scope!==scope||!state.ready||!position)return;
  if(position.query.length>256||position.source.length>1024)return;
  try{window.localStorage.setItem(key(scope),JSON.stringify(position));}
  catch{setState(s=>({...s,notice:'当前研究可继续阅读；本机阅读位置保存失败，重建后请手动选择。'}));}
 },[scope,state.scope,state.ready,position?.catalog,position?.entity,position?.thesisId,position?.branch,position?.query,position?.source]);
 return {notice:state.scope===scope?state.notice:'',refs:draftRefs.scope===scope?draftRefs.refs:[]};
}
