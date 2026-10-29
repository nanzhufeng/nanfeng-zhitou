import {useEffect,useRef,useState} from 'react';
import type {MarketInsight,OriginalLink} from './MarketInsightPanel';

type ResearchViewLike={scope:{owner:string;catalog:string;entity:string};facts:{kind:string;fact:Record<string,any>}[]};
type OriginalReceipt={id:string;scope:ResearchViewLike['scope'];fingerprint:string;source_url:string;collected_ms:number};
type BoundLink=OriginalLink&{original_scope?:ResearchViewLike['scope'];original_fingerprint?:string};
type LinkResponse={market_insight_original_links?:BoundLink[]|null;ordinary_originals?:OriginalReceipt[]|null};
const sameScope=(a:ResearchViewLike['scope']|undefined,b:ResearchViewLike['scope'])=>a?.owner===b.owner&&a.catalog===b.catalog&&a.entity===b.entity;

export function MarketInsightOriginalLink({seed,view,readonly,request,ordinary=false}:{ordinary?:boolean;seed:MarketInsight|null|undefined;view:ResearchViewLike|null;readonly:boolean;request:(operation:Record<string,unknown>)=>Promise<unknown>}){
 const [links,setLinks]=useState<BoundLink[]|null>(null),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 const [receipts,setReceipts]=useState<OriginalReceipt[]|null>(null);
 const context=JSON.stringify([seed?.owner,seed?.draft.id,seed?.draft.source_url,view?.scope.owner,view?.scope.catalog,view?.scope.entity,view?.facts.length]);
 const current=useRef(context);current.current=context;
 const ids=useRef<Record<string,string>>({});
 async function read(){
  const result=await request({action:'market_insight_list',...(ordinary?{scope:view!.scope}:{})}) as LinkResponse;
  if(!Array.isArray(result.market_insight_original_links))throw new Error('未能读到当前身份的原文关联，请重读后再操作。');
  if(current.current!==context)throw Error('原文关联范围已变化，旧回包未采用。');
  if(ordinary&&(!Array.isArray(result.ordinary_originals)||result.ordinary_originals.some(r=>!sameScope(r.scope,view!.scope)||!/^[0-9a-f]{64}$/.test(r.fingerprint))))throw Error('当前证券的原文回执无法核对。');
  setReceipts(result.ordinary_originals??null);setLinks(result.market_insight_original_links);
  return result.market_insight_original_links;
 }
 useEffect(()=>{
  if(!seed||!view){setLinks(null);return;}
  let live=true;setLinks(null);setReceipts(null);setMessage('');setBusy(false);
  void (async()=>{try{const result=await request({action:'market_insight_list',...(ordinary?{scope:view!.scope}:{})}) as LinkResponse;if(!live)return;if(!Array.isArray(result.market_insight_original_links))throw new Error('原文关联目录不可用。');if(ordinary&&(!Array.isArray(result.ordinary_originals)||result.ordinary_originals.some(r=>!sameScope(r.scope,view.scope)||!/^[0-9a-f]{64}$/.test(r.fingerprint))))throw Error('当前证券的原文回执无法核对。');setReceipts(result.ordinary_originals??null);setLinks(result.market_insight_original_links)}catch(error){if(live)setMessage(String(error))}})();
  return()=>{live=false};
 },[seed?.draft.id,view?.scope.owner,view?.scope.catalog,view?.scope.entity,view?.facts.length,ordinary,request]);
 if(!seed||!view||seed.owner!==view.scope.owner)return null;
 const originals=view.facts.filter(row=>row.kind==='original'&&row.fact.canonical_source?.url===seed.draft.source_url&&row.fact.scope?.owner===view.scope.owner&&row.fact.scope?.catalog===view.scope.catalog&&row.fact.scope?.entity===view.scope.entity);
 async function link(originalId:string){
  if(readonly||busy||!links)return;
  const key=context+':'+originalId;
  const receipt=receipts?.find(row=>row.id===originalId&&sameScope(row.scope,view!.scope)&&row.source_url===seed!.draft.source_url);
  if(ordinary&&!receipt){setMessage('请先重读并核对当前证券的原文回执。');return;}
  const id=ids.current[key]??crypto.randomUUID().replaceAll('-','');ids.current[key]=id;
  const draft={id,insight_id:seed!.draft.id,original_id:originalId};
  setBusy(true);setMessage('正在保存原文关联…');
  try{
   const result=await request({action:'market_insight_link_original',draft,...(ordinary?{scope:view!.scope,original_fingerprint:receipt!.fingerprint}:{})}) as LinkResponse;
   if(current.current!==context)return;
   const rows=Array.isArray(result.market_insight_original_links)?result.market_insight_original_links:await read();
   if(!rows.some(row=>row.owner===view!.scope.owner&&row.draft.id===id&&row.draft.insight_id===draft.insight_id&&row.draft.original_id===originalId&&(!ordinary||sameScope(row.original_scope,view!.scope)&&row.original_fingerprint===receipt!.fingerprint)))throw new Error('关联回执未能在本地目录读回。');
   setLinks(rows);delete ids.current[key];setMessage('关联已保存；仅表示这份原文与线索由本人匹配，不表示来源已经核实。');
  }catch(error){
   if(current.current!==context)return;
   try{const rows=await read();if(rows.some(row=>row.owner===view!.scope.owner&&row.draft.id===id&&row.draft.insight_id===draft.insight_id&&row.draft.original_id===originalId&&(!ordinary||sameScope(row.original_scope,view!.scope)&&row.original_fingerprint===receipt!.fingerprint))){delete ids.current[key];setMessage('关联已从本地目录读回，未重复写入。')}else setMessage(`${String(error)}；未读回关联，可保留当前选择重试。`)}
   catch{if(current.current===context){setLinks(null);setMessage(`${String(error)}；无法确认是否落库，请先重读关联目录。`)}}
  }finally{if(current.current===context)setBusy(false)}
 }
 return <section className={ordinary?"market-original-links":undefined} aria-label="线索与原文持久关联">
  <h3>{ordinary?'关联产业观察原文':'将线索关联到已归档原文'}</h3>
  <p>{readonly?'当前资料只读，可查看已保存的原文关联。':ordinary?'选择当前公司已归档且来源一致的原文，核对后确认关联。':'只列出当前证券、当前身份且来源 URL 与线索完全一致的原文；关联需要本人点击，不升级为证据或 Thesis。'}</p>
  {links===null?<button type="button" disabled={busy} onClick={()=>void read().catch(error=>setMessage(String(error)))}>重读原文关联目录</button>:originals.length===0?<p>{readonly?"此恢复资料中没有与观察来源匹配的已归档原文。":"尚无与该线索来源匹配的已归档原文。请先在下方保存本人核对过的完整原文。"}</p>:originals.map(row=>{
   const originalId=String(row.fact.id);
   const linked=links.some(link=>link.owner===view.scope.owner&&link.draft.insight_id===seed.draft.id&&link.draft.original_id===originalId&&(!ordinary||sameScope(link.original_scope,view.scope)&&link.original_fingerprint===receipts?.find(r=>r.id===originalId)?.fingerprint));
   return <p key={originalId}>{ordinary?'已归档原文':`原报告 ${originalId}`} · {row.fact.canonical_source.url} {linked?<span>已关联，可追溯</span>:!readonly&&<button type="button" disabled={busy||Boolean(ordinary&&!receipts?.some(r=>r.id===originalId&&sameScope(r.scope,view.scope)&&r.source_url===seed.draft.source_url))} onClick={()=>void link(originalId)}>确认关联此原文</button>}</p>;
  })}
  {message&&<p role="status">{message}</p>}
 </section>;
}
