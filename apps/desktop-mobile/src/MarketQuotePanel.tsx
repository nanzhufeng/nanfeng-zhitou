import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './market-quote-layout.css';
import {useRef,useState} from "react";
export {QuoteDetails as MarketQuoteDetails};
import type {LedgerResponse} from "./Ledger";
import {useJournalDraft} from "./JournalDraftState";
import {matchesMarketQuoteReceipt} from "./marketQuoteReceipt";
import {foundationRecord,type FoundationQuery} from "./foundationReceipt";
type Query={input_ids?:string[];owner:string;catalog:string;listing:string;listing_revision:number;currency:string;target_ms:number;known_at_ms:number;timezone:string;utc_offset_minutes:number;market_date:string;max_age_ms:number};
type RecordSource={request:{id:string;received_ms:number;source:{name:string;version:string;coverage:string}};raw_sha256:string;observation:{kind:string;value:{effective_ms?:number;recorded_ms?:number}}|null};
type View={unselected_input_ids?:string[];query:Query;value:string|null;quality:string;coverage:string;effective_ms:number|null;selected_ids:string[];records:RecordSource[];issues:string[];blocked:boolean;verified_external_source:boolean;session_status:string|null;session_conflict:boolean};
type QuoteActionBasis="unknown"|"post_corporate_actions";
type Command={id:string;query:Query;confirmed_ms:number;reason:string;expected_fingerprint:string;quote_action_basis:QuoteActionBasis};
export type MarketQuoteInventory={listing:string;known_ms:number;total:number;truncated:boolean;next_after:string|null;items:{id:string;source:string;kind:string;received_ms:number;effective_ms:number|null;offset:number;excluded:boolean;issues:string[]}[]};
export type MarketQuotePreview={token:string;prepared_ms:number;inventory:MarketQuoteInventory;command:Command;view:View};
export type MarketQuoteSnapshot={command:Command;view:View};
type Security={listing:string;symbol:string;currency:string};
const stamp=(n:number)=>new Date(n).toISOString();
const nowText=()=>new Date().toISOString().slice(0,19);
const usable=(v:View)=>!v.blocked&&v.value!==null&&["declared_official_realtime","declared_official_delayed","estimate","last_known"].includes(v.quality);
const names:Record<string,string>={declared_official_realtime:"声明官方实时",declared_official_delayed:"声明官方延迟",estimate:"估算",last_known:"最后已知",stale:"过期",missing:"缺失",market_closed:"非交易",halted:"停牌",unknown:"未知",conflict:"冲突"};
const basisNames:Record<QuoteActionBasis,string>={unknown:"公司行动口径未知",post_corporate_actions:"本人确认已按公司行动处理"};
function utc(value:string){const ms=Date.parse(`${value}Z`);return Number.isFinite(ms)&&new Date(ms).toISOString().startsWith(value)?ms:NaN}
function QuoteDetails({view,basis}:{view:View;basis?:QuoteActionBasis}){
 const q=view.query;
 return <section className="market-quote-details" aria-label="行情快照来源详情">
  <WorkspaceRecordFields rows={[["报价",`${view.value??"未知"} ${q.currency}`],["质量",names[view.quality]??"未知"],["覆盖范围",({complete:"声明完整",partial:"部分",unknown:"未知"} as Record<string,string>)[view.coverage]??"未知"],["实际观测",view.effective_ms===null?"未知":stamp(view.effective_ms)],["报价目标",stamp(q.target_ms)],["知识截止",stamp(q.known_at_ms)],["交易日历",view.session_status==="trading"?"声明交易日（未核验外部日历）":view.session_status==="closed"?"声明休市":"不可验证"],["公司行动口径",basisNames[basis??"unknown"]]]}/>
  <p>{view.verified_external_source?"已有外部来源验证。":"仅本地声明，未核验外部来源。"}{view.session_conflict?"交易日历存在冲突。":""}后来获知的历史报价不代表卖出时已知。</p>
  <p>{q.input_ids?`仅本次勾选的 ${q.input_ids.length} 条来源参与取价；另有 ${view.unselected_input_ids?.length??0} 条合格历史未选。所选来源声明完整不代表全来源一致。`:"本次从全部合格历史来源取价。"}原始未复权价格不能自动当作含分红、拆并股总回报。</p>
  {view.issues.map((x,i)=><p className="quote-issue" key={i}>{x}</p>)}
  <details><summary>取价范围与冻结标识</summary><WorkspaceRecordFields rows={[["规范证券",q.catalog],["上市身份",q.listing],["上市版本",q.listing_revision],["目标本地日",q.market_date],["固定时差",`UTC ${q.utc_offset_minutes} 分钟 · ${q.timezone}（不自动处理夏令时）`],["距目标时长",view.effective_ms===null?"未知":`${q.target_ms-view.effective_ms} 毫秒，约 ${((q.target_ms-view.effective_ms)/86400000).toFixed(4)} 天`],["允许陈旧",`${q.max_age_ms} 毫秒`],["取价输入",view.selected_ids.join("、")||"无可用选择"],["原始质量",view.quality],["原始覆盖范围",view.coverage],["原始日历状态",view.session_status??"未提供"]]}/></details>
  <details><summary>查看冻结来源与原文指纹</summary>{view.records.map(r=><article className="quote-source-record" key={r.request.id}><h4>{r.request.source.name}</h4><WorkspaceRecordFields rows={[["来源版本",r.request.source.version],["输入标识",r.request.id],["资料收到",stamp(r.request.received_ms)],["观察记录",r.observation?.value.recorded_ms==null?"未知":stamp(r.observation.value.recorded_ms)],["观察类型",r.observation?.kind??"无有效观察"],["原文 SHA-256",r.raw_sha256]]}/></article>)}</details>
 </section>;
}

export function MarketQuotePanel({readonly,request}:{readonly:boolean;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const [securities,setSecurities]=useState<Security[]>([]),[listing,setListing]=useState(""),[target,setTarget]=useState(nowText),[known,setKnown]=useState(nowText),[offset,setOffset]=useState("0"),[age,setAge]=useState("86400"),[reason,setReason]=useState(""),[basis,setBasis]=useState<QuoteActionBasis>("unknown"),[id,setId]=useState(""),[preview,setPreview]=useState<MarketQuotePreview|null>(null),[snapshot,setSnapshot]=useState<MarketQuoteSnapshot|null>(null),[confirmed,setConfirmed]=useState(false),[inFlight,setBusy]=useState(false),[message,setMessage]=useState("");
 const [inventory,setInventory]=useState<MarketQuoteInventory|null>(null),[limited,setLimited]=useState(false),[selected,setSelected]=useState<string[]>([]);const queue=useRef<Promise<unknown>>(Promise.resolve()),pending=useRef(0);
 const initialQuery=useRef({target,known,offset,age});
 const [unresolved,setUnresolved]=useState<MarketQuotePreview|null>(null);
 const busy=inFlight||Boolean(unresolved);
 useJournalDraft(Boolean(listing||reason||basis!=="unknown"||limited||selected.length||preview||unresolved||target!==initialQuery.current.target||known!==initialQuery.current.known||offset!==initialQuery.current.offset||age!==initialQuery.current.age),busy||Boolean(unresolved),"行情快照草稿","journal");
 function accept(saved:MarketQuoteSnapshot){setSnapshot(saved);setId(saved.command.id);setUnresolved(null);setPreview(null);setConfirmed(false);setListing("");setReason("");setBasis("unknown");setSelected([]);setLimited(false);initialQuery.current={target,known,offset,age};setMessage("正常重读已核实本次行情快照；只保存报价来源，不生成成交或收益。")}
 async function run(operation:Record<string,unknown>){
  if(pending.current>0)return;
  if(unresolved&&(operation.action!=="market_quote_read"||operation.id!==unresolved.command.id)){setMessage("本次报价保存结果未确定，请先核对原快照ID；禁止重复提交或取消。");return}
  pending.current++;setBusy(true);
  const attempt=operation.action==="market_quote_finish"&&operation.publish?preview:null;
  if(attempt)setUnresolved(attempt);
  const task=queue.current.then(async()=>{
   setMessage("");if(operation.action==="market_quote_read")setSnapshot(null);
   try{
    const r=await request(unresolved?{action:"foundation_recover",query:{kind:"quote",id:unresolved.command.id}}:operation);
    if(attempt){const read=await request({action:"market_quote_read",id:attempt.command.id});if(!matchesMarketQuoteReceipt(read.market_quote_snapshot,attempt))throw Error("正常重读未找到同ID且内容一致的报价快照");accept(read.market_quote_snapshot);return}
    if(unresolved){const query:FoundationQuery={kind:"quote",id:unresolved.command.id};const record=foundationRecord(r,query,unresolved.command.query.owner);if(record===null){setUnresolved(null);setPreview(null);setConfirmed(false);setMessage("原预览已失效，精确回执确认未保存；输入保留，请重新预览并审阅。");return}if(record.kind!=="quote"||!matchesMarketQuoteReceipt(record.snapshot,unresolved))throw Error("原快照ID缺失或内容不一致；输入保留并继续锁定");accept(record.snapshot);return}
    if(r.securities)setSecurities(r.securities);
    if(r.market_quote_inventory){const page=r.market_quote_inventory;setInventory(previous=>operation.after&&previous?{...page,items:[...previous.items,...page.items]}:page)}
    if(r.market_quote_preview){setPreview(r.market_quote_preview);setConfirmed(false)}
    if(r.market_quote_snapshot){setSnapshot(r.market_quote_snapshot);setId(r.market_quote_snapshot.command.id)}
    if(operation.action==="market_quote_finish"){setPreview(null);setConfirmed(false);setMessage("已取消行情快照预览，未保存。")}
   }catch(e){setMessage(String(e)+(attempt||unresolved?"；保存结果未确定，请核对原快照ID，输入与预览保留。":""))}
   finally{pending.current--;setBusy(pending.current>0)}
  });queue.current=task.then(()=>undefined,()=>undefined);return task
 }
 function clear(){if(unresolved)return;if(preview)void run({action:"market_quote_finish",token:preview.token,publish:false,confirmed:false});setPreview(null);setConfirmed(false)}function resetSources(){setInventory(null);setSelected([]);setLimited(false)}
 const targetMs=utc(target)-Number(offset)*60000,knownMs=utc(known),ageMs=Number(age)*1000;const valid=(!limited||(selected.length>0&&selected.length<=256))&&listing&&reason.trim()&&Number.isSafeInteger(targetMs)&&Number.isSafeInteger(knownMs)&&Number.isInteger(Number(offset))&&Math.abs(Number(offset))<=840&&Number.isSafeInteger(ageMs)&&ageMs>=0;
 return <details className="market-quote-workspace workspace-form-layout" aria-label="卖后规范报价来源"><summary>卖后取价：确认行情快照</summary>
 <details className="quote-basis"><summary>行情快照与使用范围</summary><p>沿用行情归档与审阅来源。确认可用报价快照后，可供资产期末和基准起止引用；取价目标、知识截止和实际观测时点分别保留。</p></details>
 <WorkspaceFormActions><button disabled={busy} onClick={()=>void run({action:"accounts"})}>读取取价证券</button></WorkspaceFormActions>
 {unresolved&&<section className="quote-recovery" role="alert" aria-label="报价保存结果核对"><p>本次快照保存结果尚未确定；输入保留，核实前禁止重复提交。</p><details><summary>本次快照标识</summary><WorkspaceRecordFields rows={[["快照",unresolved.command.id]]}/></details><WorkspaceFormActions><button disabled={inFlight} onClick={()=>void run({action:"market_quote_read",id:unresolved.command.id})}>核对本次报价快照保存结果</button></WorkspaceFormActions></section>}
 {!readonly&&<fieldset disabled={busy}>
  <WorkspaceFormSection title="报价目标与本次知识截止">
   <label>规范证券<select aria-label="报价快照证券" value={listing} onChange={e=>{clear();resetSources();setListing(e.target.value)}}><option value="">选择证券与行情币种</option>{securities.map(s=><option key={s.listing} value={s.listing}>{s.symbol} · {s.currency} · {s.listing}</option>)}</select></label>
   <label>报价目标本地时点<WorkspaceDateTimeField aria-label="报价目标本地时点" type="datetime-local" step="0.001" value={target} onChange={e=>{clear();setTarget(e.target.value)}}/></label>
   <label>目标固定UTC时差（分钟）<input aria-label="报价目标固定UTC时差" type="number" min={-840} max={840} value={offset} onChange={e=>{clear();setOffset(e.target.value)}}/></label>
   <label>本次知识截止（UTC）<WorkspaceDateTimeField aria-label="报价知识截止UTC" type="datetime-local" step="0.001" value={known} onChange={e=>{clear();resetSources();setKnown(e.target.value)}}/></label>
   <label>允许陈旧时长（秒）<input aria-label="报价允许陈旧秒数" type="number" min="0" value={age} onChange={e=>{clear();setAge(e.target.value)}}/></label>
   <label>公司行动价格口径<select aria-label="报价公司行动口径" value={basis} onChange={e=>{clear();setBasis(e.target.value as QuoteActionBasis)}}><option value="unknown">未知或无法证实</option><option value="post_corporate_actions">本人确认已按公司行动处理</option></select></label>
   <label className="wide">本人确认理由<textarea aria-label="报价快照确认理由" value={reason} onChange={e=>{clear();setReason(e.target.value)}}/></label>
  </WorkspaceFormSection>
  <WorkspaceFormActions><button onClick={()=>{clear();resetSources();setKnown(nowText())}}>用当前时刻更新知识截止</button></WorkspaceFormActions>
  <details className="quote-basis"><summary>公司行动与时点口径</summary><p>只有原始报价资料明确证明已按分红、拆并股等公司行动处理，才可选择“已按公司行动处理”。这个本人声明会随快照冻结；未知报价仍可用于普通观察，但不能用于总收益。</p><p>使用前一交易日时必须明确选择该日目标，并在比较中保留它距共同截止的差距。缺交易日历、过期或缺价格时不能静默补今天的报价。</p></details>
  <section className="quote-input-selection" aria-label="本次报价来源选择"><WorkspaceFormActions><button disabled={!listing||!Number.isSafeInteger(knownMs)} onClick={()=>{clear();setSelected([]);setLimited(false);void run({action:"market_quote_inputs",listing,known_ms:knownMs})}}>读取全部报价候选来源</button></WorkspaceFormActions>
   {inventory&&<><WorkspaceRecordFields metrics rows={[["候选总数",inventory.total],["已加载",inventory.items.length],["未加载",inventory.total-inventory.items.length],["本次勾选",selected.length],["未勾选",inventory.total-selected.length]]}/>
   <label className="review-check"><input type="checkbox" aria-label="仅使用本次勾选报价来源" checked={limited} onChange={e=>{clear();setLimited(e.target.checked)}}/>仅使用本次勾选来源（最多256条；空集合不可预览）</label>
   <div className="quote-input-records">{inventory.items.map(r=><article className="quote-input-record" key={r.id}>
    <label className="review-check"><input type="checkbox" aria-label={`本次报价来源 ${r.id}`} checked={selected.includes(r.id)} disabled={r.excluded&&!selected.includes(r.id)} onChange={e=>{clear();setLimited(true);setSelected(old=>e.target.checked?[...old,r.id]:old.filter(id=>id!==r.id))}}/>{r.source} · {r.kind==="quote"?"报价":"日历"}</label>
    <WorkspaceRecordFields rows={[["实际观察",r.effective_ms===null?"未知":stamp(r.effective_ms)],["资料收到",stamp(r.received_ms)],["UTC 时差",`${r.offset} 分钟`],["可用状态",r.excluded?"已全局排除":"可供选择"]]}/>
    <p>{r.issues.join("、")||"无解析问题"}</p><details><summary>来源标识</summary><p>{r.id}</p></details>
   </article>)}</div>
   {inventory.next_after&&<WorkspaceFormActions><button onClick={()=>void run({action:"market_quote_inputs",listing,known_ms:knownMs,after:inventory.next_after})}>加载下一页报价来源</button></WorkspaceFormActions>}<p>未勾选原文仍保留并参与历史审计；仅此集合参与取价不等于所有来源一致。</p></>}
  </section>
  <WorkspaceFormActions><button disabled={!valid} onClick={()=>void run({action:"market_quote_prepare",draft:{input_ids:limited?selected:null,listing,target_ms:targetMs,known_ms:knownMs,offset:Number(offset),max_age_ms:ageMs,reason,quote_action_basis:basis}})}>预览规范报价快照</button></WorkspaceFormActions>
 </fieldset>}
 {preview&&!readonly&&<section className="quote-preview" aria-label="规范报价快照预览"><h4>待确认的报价来源</h4><p>理由：{preview.command.reason}</p><QuoteDetails view={preview.view} basis={preview.command.quote_action_basis}/>{!usable(preview.view)&&<p>当前质量不可确认为可用报价快照，请补充或审阅来源。</p>}<label className="review-check"><input type="checkbox" aria-label="确认规范报价快照" checked={confirmed} disabled={busy||!usable(preview.view)} onChange={e=>setConfirmed(e.target.checked)}/>我已核对本地来源声明、目标/知识时点和价格口径</label><WorkspaceFormActions><button disabled={busy||!confirmed||!usable(preview.view)} onClick={()=>void run({action:"market_quote_finish",token:preview.token,publish:true,confirmed})}>确认保存规范报价快照</button><button disabled={busy} onClick={()=>void run({action:"market_quote_finish",token:preview.token,publish:false,confirmed:false})}>取消报价快照预览</button></WorkspaceFormActions></section>}
 <fieldset disabled={busy}><WorkspaceFormSection title="读取已确认快照"><label>精确快照ID<input aria-label="规范报价快照ID" value={id} onChange={e=>setId(e.target.value.trim())}/></label></WorkspaceFormSection><WorkspaceFormActions><button disabled={!id} onClick={()=>{clear();void run({action:"market_quote_read",id})}}>读取规范报价快照</button></WorkspaceFormActions></fieldset>
 {snapshot&&<section className="quote-snapshot" aria-label="已确认规范报价快照"><h4>已确认报价快照</h4><WorkspaceRecordFields rows={[["本人确认于",stamp(snapshot.command.confirmed_ms)],["确认理由",snapshot.command.reason]]}/><details><summary>快照标识</summary><p>{snapshot.command.id}</p></details><QuoteDetails view={snapshot.view} basis={snapshot.command.quote_action_basis}/></section>}
 {readonly&&<p>恢复工作区只读：可读取本工作区快照，不能创建预览或确认。</p>}<div className="quote-feedback" aria-live="polite">{message&&<p role="status">{message.replace(/^Error:\s*/,"")}</p>}</div>
 </details>;
}
