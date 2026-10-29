import {marketEventSourceUrl} from './marketEventSourceUrl';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {ResearchSelect} from './ResearchSelect';
import './market-insight-form-layout.css';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {useEffect,useRef,useState,type ReactNode} from 'react';
import type {Security} from './Ledger';
import {useJournalDraft} from './JournalDraftState';

type Draft={id:string;title:string;source_url:string;published_ms:number|null;observed_ms:number;viewpoint:string;confidence_pct:number|null;catalog:string|null;instrument:string|null;theme:string|null;supporting:string;opposing:string;potential_impact:string};
export type MarketInsight={owner:string;draft:Draft;recorded_ms:number;status:'observing'|'verifying'|'strengthened'|'weakened'|'invalid'};
export type MarketInsightReview={owner:string;draft:{id:string;insight_id:string;expected_status:MarketInsight['status'];status:MarketInsight['status'];reason:string};recorded_ms:number};
export type OriginalLink={owner:string;draft:{id:string;insight_id:string;original_id:string};linked_ms:number;original_scope?:{owner:string;catalog:string;entity:string};original_fingerprint?:string;security?:{id:string;symbol:string;name:string;venue:string;currency:string;kind:string}};
type InsightResponse={market_insights?:MarketInsight[]|null;market_insight?:MarketInsight|null;market_insight_reviews?:MarketInsightReview[]|null;market_insight_original_links?:OriginalLink[]|null};
const localTime=(ms:number)=>{const d=new Date(ms);return `${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,'0')}-${String(d.getDate()).padStart(2,'0')}T${String(d.getHours()).padStart(2,'0')}:${String(d.getMinutes()).padStart(2,'0')}`};
import { marketInsightStatusNames as statusName } from "./marketInsightStatusNames";

export type MarketInsightPresentation={items:MarketInsight[]|null;reviews:MarketInsightReview[];originalLinks:OriginalLink[];busy:boolean;uncertain:boolean;message:string;dismissMessage:()=>void;createForm:ReactNode;renderReview:(item:MarketInsight)=>ReactNode;refresh:()=>void};
export function MarketInsightPanel({active,readonly,securities,request,onResearchHandoff,render,onDraftChange,onUncertainChange,scopeLabel='当前身份'}:{active:boolean;readonly:boolean;securities:Security[];request:(operation:Record<string,unknown>)=>Promise<unknown>;onResearchHandoff?:(insight:MarketInsight)=>void;render?:(model:MarketInsightPresentation)=>ReactNode;scopeLabel?:string;onDraftChange?:(dirty:boolean)=>void;onUncertainChange?:(uncertain:boolean)=>void}){
 const [items,setItems]=useState<MarketInsight[]|null>(null),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 const [reviews,setReviews]=useState<MarketInsightReview[]>([]),[reviewing,setReviewing]=useState(''),[reviewStatus,setReviewStatus]=useState<MarketInsight['status']>('verifying'),[reviewReason,setReviewReason]=useState('');
 const [originalLinks,setOriginalLinks]=useState<OriginalLink[]>([]);
 const [title,setTitle]=useState(''),[sourceUrl,setSourceUrl]=useState(''),[published,setPublished]=useState(''),[observed,setObserved]=useState(()=>localTime(Date.now()));
 const [viewpoint,setViewpoint]=useState(''),[confidence,setConfidence]=useState(''),[security,setSecurity]=useState(''),[theme,setTheme]=useState('');
 const [supporting,setSupporting]=useState(''),[opposing,setOpposing]=useState(''),[impact,setImpact]=useState('');
 const draftId=useRef<string|null>(null);
 const reviewId=useRef<string|null>(null);
 const reviewFeedbackId=useRef<string|null>(null);
 const errorMessage=(error:unknown)=>error instanceof Error?error.message:String(error);
 const observedDefault=useRef(observed);
 const [uncertain,setUncertain]=useState(false);
 const pending=useRef<{kind:'insight';draft:Draft;owner:string|null}|{kind:'review';draft:MarketInsightReview['draft'];owner:string}|null>(null);
 const dirty=Boolean(title||sourceUrl||published||observed!==observedDefault.current||viewpoint||confidence||security||theme||supporting||opposing||impact||reviewing);
 useJournalDraft(dirty||uncertain,uncertain,'市场线索与状态修订','market');
 useEffect(()=>{onDraftChange?.(dirty);onUncertainChange?.(uncertain)},[dirty,uncertain,onDraftChange,onUncertainChange]);
 useEffect(()=>()=>{onDraftChange?.(false);onUncertainChange?.(false)},[onDraftChange,onUncertainChange]);
 const exactDraft=(actual:Record<string,unknown>,expected:object)=>Object.entries(expected).every(([key,value])=>actual[key]===value);
 function reconcile(response:InsightResponse){const current=pending.current;if(!current)return false;
  const matches=current.kind==='insight'?response.market_insights?.filter(row=>row.draft.id===current.draft.id):response.market_insight_reviews?.filter(row=>row.draft.id===current.draft.id);
  const row=matches?.length===1?matches[0]:null;
  if(!row||!row.owner||current.owner&&row.owner!==current.owner||!exactDraft(row.draft,current.draft)||!Number.isSafeInteger(row.recorded_ms)||row.recorded_ms<0||current.kind==='insight'&&(!('status' in row)||row.status!=='observing'))return false;
  pending.current=null;setUncertain(false);
  if(current.kind==='insight')clearSavedDraft();else{reviewId.current=null;setReviewing('');setReviewReason('')}
  setMessage(`本次市场记录已从${scopeLabel}目录精确读回；未重复提交。`);return true;
 }
 async function read(){
  const response=await request({action:'market_insight_list'}) as InsightResponse;
  if(!Array.isArray(response.market_insights)||!Array.isArray(response.market_insight_reviews)||!Array.isArray(response.market_insight_original_links))throw new Error('本地线索、修订或原文关联读取未返回目录，请重试。');
  setItems(response.market_insights);setReviews(response.market_insight_reviews);setOriginalLinks(response.market_insight_original_links);
  if(pending.current&&!reconcile(response))setMessage('本次市场保存结果仍待核对，原输入保留；当前目录没有吻合回执，勿重复提交。');
  return response;
 }
 useEffect(()=>{if(!active)return;let live=true;void (async()=>{setBusy(true);setMessage('');try{const response=await request({action:'market_insight_list'}) as InsightResponse;if(!live)return;if(!Array.isArray(response.market_insights)||!Array.isArray(response.market_insight_reviews)||!Array.isArray(response.market_insight_original_links))throw new Error('本地线索、修订或原文关联读取未返回目录，请重试。');setItems(response.market_insights);setReviews(response.market_insight_reviews);setOriginalLinks(response.market_insight_original_links)}catch(e){if(live)setMessage(`观察目录读取失败：${errorMessage(e)}。${items===null?'请重新读取。':'保留上次读取的观察与历史。'}`)}finally{if(live)setBusy(false)}})();return()=>{live=false}},[active]);
 function clearSavedDraft(){draftId.current=null;setTitle('');setSourceUrl('');setPublished('');observedDefault.current=localTime(Date.now());setObserved(observedDefault.current);setViewpoint('');setConfidence('');setSecurity('');setTheme('');setSupporting('');setOpposing('');setImpact('')}
 async function save(event:React.FormEvent<HTMLFormElement>){
  event.preventDefault();if(readonly||busy||uncertain)return;reviewFeedbackId.current=null;
   if(!title.trim()||!viewpoint.trim()){setMessage('请填写标题和观察观点。');return}
   if(!marketEventSourceUrl(sourceUrl.trim())){setMessage('请输入可核对的 HTTPS 来源地址。');return}
  const observedMs=new Date(observed).getTime(),publishedMs=published?new Date(published).getTime():null;
  if(!Number.isFinite(observedMs)||publishedMs!==null&&(!Number.isFinite(publishedMs)||publishedMs>observedMs)){setMessage('观察时间或发布时间无效；发布时间不得晚于观察时间。');return}
  if(confidence&&(!/^\d+$/.test(confidence)||Number(confidence)>100)){setMessage('信心度须为 0–100 的整数。');return}
  const linked=securities.find(item=>`${item.catalog}/${item.instrument}`===security);
  const id=draftId.current??crypto.randomUUID().replaceAll('-','');draftId.current=id;
  const draft:Draft={id,title:title.trim(),source_url:sourceUrl.trim(),published_ms:publishedMs,observed_ms:observedMs,viewpoint:viewpoint.trim(),confidence_pct:confidence?Number(confidence):null,catalog:linked?.catalog??null,instrument:linked?.instrument??null,theme:theme.trim()||null,supporting:supporting.trim(),opposing:opposing.trim(),potential_impact:impact.trim()};
  pending.current={kind:'insight',draft,owner:items?.[0]?.owner??null};setUncertain(true);setBusy(true);setMessage('正在保存本地观察候选…');
  try{
   const response=await request({action:'market_insight_create',draft}) as InsightResponse;
   const rows=Array.isArray(response.market_insights)?response.market_insights:(await read()).market_insights!;
   if(!reconcile({...response,market_insights:rows})&&pending.current)throw new Error('保存回执未能在本地目录中精确读回，请先重读核对。');
   setItems(rows);if(Array.isArray(response.market_insight_reviews))setReviews(response.market_insight_reviews);
   setMessage('线索已保存为“观察中”候选；未验证外部来源，也未发布研究。');
  }catch(e){
   try{await read()}
   catch{setMessage(`${errorMessage(e)}；无法核对是否落库，请先重读目录，勿新建同一线索。`)}
  }finally{setBusy(false)}
 }
 async function saveReview(event:React.FormEvent<HTMLFormElement>,item:MarketInsight){
  event.preventDefault();if(readonly||busy||uncertain||!reviewReason.trim()||reviewStatus===item.status)return;
  const id=reviewId.current??crypto.randomUUID().replaceAll('-','');reviewId.current=id;
  const draft={id,insight_id:item.draft.id,expected_status:item.status,status:reviewStatus,reason:reviewReason.trim()};
  pending.current={kind:'review',draft,owner:item.owner};setUncertain(true);setBusy(true);setMessage('正在保存人工状态修订…');
  try{
   const response=await request({action:'market_insight_review',draft}) as InsightResponse;
   const result=Array.isArray(response.market_insights)&&Array.isArray(response.market_insight_reviews)?response:await read();
   if(!reconcile(result)&&pending.current)throw new Error('修订回执未能在本地历史中精确读回。');
   setItems(result.market_insights!);setReviews(result.market_insight_reviews!);
   setMessage('人工状态修订已保存；原始线索与旧判断仍保留，未发布正式研究。');
  }catch(e){
   try{await read()}
   catch{setMessage(`${errorMessage(e)}；无法核对修订是否落库，请先重读历史。`)}
  }finally{setBusy(false)}
 }
 const refresh=()=>{setBusy(true);setMessage('');void read().catch(e=>{setMessage(`观察目录读取失败：${errorMessage(e)}。${items===null?'请重新读取。':'保留上次读取的观察与历史。'}`)}).finally(()=>setBusy(false))};
 const locked=readonly||busy||uncertain;
 const createForm=<form className="market-insight-form workspace-form-layout" aria-busy={busy} noValidate onSubmit={save}>
 <WorkspaceFormSection title="观察与来源"><label>标题<input required maxLength={160} value={title} onChange={e=>setTitle(e.target.value)} disabled={locked}/></label><label>来源 HTTPS 地址<input required type="url" maxLength={2048} placeholder="填写原始来源地址" value={sourceUrl} onChange={e=>setSourceUrl(e.target.value)} disabled={locked}/></label><label>来源发布时间（可空）<WorkspaceDateTimeField aria-label="来源发布时间（可空）" value={published} onChange={e=>setPublished(e.target.value)} disabled={locked}/></label><label>本人观察时间<WorkspaceDateTimeField aria-label="本人观察时间" required value={observed} onChange={e=>setObserved(e.target.value)} disabled={locked}/></label></WorkspaceFormSection>
 <WorkspaceFormSection title="观点与关联"><label className="market-insight-wide">观点<textarea aria-label="观点" required maxLength={4096} value={viewpoint} onChange={e=>setViewpoint(e.target.value)} disabled={locked}/></label><label>信心度 0–100（可空）<input inputMode="numeric" value={confidence} onChange={e=>setConfidence(e.target.value)} disabled={locked}/></label><label>关联证券（可空）<ResearchSelect label="关联证券（可空）" value={security} onValueChange={setSecurity} disabled={locked}><option value="">暂不关联</option>{securities.map(item=><option key={`${item.catalog}/${item.instrument}`} value={`${item.catalog}/${item.instrument}`}>{item.symbol} · {item.name}</option>)}</ResearchSelect></label><label className="market-insight-wide">产业主题（可空）<input maxLength={160} value={theme} onChange={e=>setTheme(e.target.value)} disabled={locked}/></label></WorkspaceFormSection>
 <WorkspaceFormSection title="支持、反对与影响"><label>支持材料（本人摘要，可空）<textarea maxLength={4096} value={supporting} onChange={e=>setSupporting(e.target.value)} disabled={locked}/></label><label>反对材料（本人摘要，可空）<textarea maxLength={4096} value={opposing} onChange={e=>setOpposing(e.target.value)} disabled={locked}/></label><label className="market-insight-wide">可能影响（可空）<textarea maxLength={4096} value={impact} onChange={e=>setImpact(e.target.value)} disabled={locked}/></label></WorkspaceFormSection>
 {render&&message&&<p className="market-insight-feedback" role="status">{message}</p>}
 <WorkspaceFormActions><button type="submit" disabled={locked}>保存观察候选</button>{uncertain&&<button type="button" disabled={busy} onClick={refresh}>重读核对本次保存</button>}</WorkspaceFormActions>
 </form>;
 const renderReview=(item:MarketInsight)=>readonly?null:<div className="market-insight-review-workspace workspace-form-layout">{reviewing===item.draft.id?<form className="market-insight-review workspace-form-layout" aria-busy={busy} onSubmit={e=>saveReview(e,item)}><WorkspaceFormSection title="人工修订">
 <label>修订为<ResearchSelect label="修订为" value={reviewStatus} onValueChange={value=>{setReviewStatus(value as MarketInsight['status']);reviewId.current=null}} disabled={locked}>{(Object.keys(statusName) as MarketInsight['status'][]).filter(value=>value!==item.status).map(value=><option key={value} value={value}>{statusName[value]}</option>)}</ResearchSelect></label>
 <label className="market-insight-wide">人工修订理由<textarea required maxLength={2048} value={reviewReason} onChange={e=>{setReviewReason(e.target.value);reviewId.current=null}} disabled={locked}/></label>
 </WorkspaceFormSection>{render&&message&&<p className="market-insight-feedback" role="status">{message}</p>}<WorkspaceFormActions><button type="submit" disabled={locked||!reviewReason.trim()||reviewStatus===item.status}>保存修订</button><button type="button" disabled={busy||uncertain} onClick={()=>{setReviewing('');reviewId.current=null;reviewFeedbackId.current=null;setMessage('')}}>取消</button>{uncertain&&<button type="button" disabled={busy} onClick={refresh}>重读核对本次保存</button>}</WorkspaceFormActions></form>:<><WorkspaceFormActions><button type="button" disabled={busy||uncertain||Boolean(reviewing)} onClick={()=>{reviewFeedbackId.current=item.draft.id;setMessage('');setReviewing(item.draft.id);setReviewStatus(item.status==='verifying'?'observing':'verifying');setReviewReason('');reviewId.current=null}}>人工修订状态</button></WorkspaceFormActions>{render&&reviewFeedbackId.current===item.draft.id&&message&&<p className="market-insight-feedback" role="status">{message}</p>}</>}</div>;
 if(render)return render({items,reviews,originalLinks,busy,uncertain,message,dismissMessage:()=>setMessage(''),createForm,renderReview,refresh});
 return <section className="market-insight-panel" aria-label="市场线索候选">
  <div className="market-tool-heading"><div><h2>待处理线索</h2><p>本人手动记录 · 与正式研究、行情和账本隔离</p></div><button type="button" disabled={busy} onClick={()=>{setBusy(true);setMessage('');void read().catch(e=>{setMessage(`观察目录读取失败：${errorMessage(e)}。${items===null?'请重新读取。':'保留上次读取的观察与历史。'}`)}).finally(()=>setBusy(false))}}>重读本地线索</button></div>
  <p className="market-tool-boundary">网页内容和个人观点都只是未验证候选。此处不抓取网页，不自动形成正式研究、估值、机会或交易；正式研究需另行保存原文、证据定位并由本人确认。</p>
  {message&&<p role="status">{message}</p>}
  {items===null?<p role="status">{busy?`正在读取${scopeLabel}的本地线索…`:'线索目录不可用，请重读。'}</p>:items.length===0?<p>{scopeLabel}还没有市场线索。</p>:<div className="market-insight-list">{items.map(item=><article key={item.draft.id} className="market-insight-card"><div className="market-tool-heading"><h3>{item.draft.title}</h3><span>{statusName[item.status]??'状态未知'}</span></div><p>{item.draft.viewpoint}</p><small>人工来源：{item.draft.source_url} · 发布时间 {item.draft.published_ms===null?'未提供':new Date(item.draft.published_ms).toLocaleString('zh-CN')} · 观察时间 {new Date(item.draft.observed_ms).toLocaleString('zh-CN')}</small><details><summary>证据、关联与潜在影响</summary><p>信心度：{item.draft.confidence_pct===null?'未评估':`${item.draft.confidence_pct}%`} · 主题：{item.draft.theme??'未关联'} · 证券：{item.draft.instrument??'未关联'}</p><p>支持：{item.draft.supporting||'未提供'}；反对：{item.draft.opposing||'未提供'}</p><p>潜在影响：{item.draft.potential_impact||'未评估'}</p><small>本地 ID：{item.draft.id} · 保存时间 {new Date(item.recorded_ms).toLocaleString('zh-CN')}</small></details><details><summary>人工修订历史（{reviews.filter(r=>r.draft.insight_id===item.draft.id).length}）</summary>{reviews.filter(r=>r.draft.insight_id===item.draft.id).map(r=><p key={r.draft.id}><b>{statusName[r.draft.expected_status]} → {statusName[r.draft.status]}</b> · {new Date(r.recorded_ms).toLocaleString('zh-CN')}<br/>{r.draft.reason}</p>)}</details>{!readonly&&onResearchHandoff&&<button type="button" disabled={busy||uncertain} onClick={()=>onResearchHandoff(item)}>到公司研究核对原文</button>}{!readonly&&renderReview(item)}</article>)}</div>}
  {originalLinks.length>0&&<section aria-label="线索原文关联"><h3>已确认关联的原报告</h3>{originalLinks.map(link=><p key={link.draft.id}>{items?.find(item=>item.draft.id===link.draft.insight_id)?.draft.title??link.draft.insight_id} → 原报告 {link.draft.original_id} · {new Date(link.linked_ms).toLocaleString('zh-CN')}。关联仅供追溯，不表示来源已核实。</p>)}</section>}
  {!readonly&&<details><summary>手动登记线索候选</summary>{createForm}</details>}
 </section>;
}
