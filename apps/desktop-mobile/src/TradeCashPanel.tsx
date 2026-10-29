import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {CashPairingSummary,CashPairingComparison} from './CashPairingSummary';
import './cash-pairing-layout.css';
import {useEffect,useState} from "react";
import type {Account,LedgerResponse} from "./Ledger";
import {makeTradeCashFxPairDraft,makeTradeCashPairDraft,makeTradeCashRevokeDraft} from "./tradeCashRead";

type FxProof={observation_ids:string[];context_ids:string[];currency_path:string[];issue:string|null};
type CashItem={trade_event:string;expected_trade_cash:string;trade_currency:string;cash_currency:string;expected_cash:string|null;settlement_ms:string;binding_event:string|null;cash_root:string|null;cash_event:string|null;actual_cash:string|null;fx:FxProof|null;fx_issue:string|null;status:"exact"|"missing"|"cash_revised_or_reversed"|"amount_mismatch"|"settlement_time_mismatch"|"fx_selection_required"|"fx_unavailable"};
type CashReport={items:CashItem[];exact:number;unpaired:number;review_required:number;orphaned_bindings:string[]};
type BindingEvent={id:string;action:{kind:"pair";trade_event:string;cash_root:string}|{kind:"pair_fx";trade_event:string;cash_root:string;max_age_ms:string;currency_path:string[]}|{kind:"revoke";target:string;reason:string}};
export type TradeCashView={report:CashReport;binding_events:BindingEvent[];cash_candidates:{root:string;event_id:string;amount:string;effective_ms:number;revision:number;evidence:{raw:number[]}}[]};
type TradeCashPreview={token:string;event:BindingEvent;before:CashReport;after:CashReport};
type TradeCashConfirmation={already_confirmed:boolean;view:TradeCashView};
type Response=LedgerResponse&{trade_cash_view?:TradeCashView|null;trade_cash_preview?:TradeCashPreview|null;trade_cash_confirmation?:TradeCashConfirmation|null};
const time=(value:string|number)=>new Date(Number(value)).toLocaleString("zh-CN",{hour12:false});
const statusText:Record<CashItem["status"],string>={exact:"精确",missing:"未配对",cash_revised_or_reversed:"现金已修订或冲正，需复核",amount_mismatch:"金额不一致",settlement_time_mismatch:"交收时点不一致",fx_selection_required:"须选择汇率证据",fx_unavailable:"汇率证据不可用，需复核"};

export function TradeCashPanel({account,readonly,request}:{account:Account;readonly:boolean;request:(value:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const[view,setView]=useState<TradeCashView|null>(null),[preview,setPreview]=useState<TradeCashPreview|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState(""),[confirmed,setConfirmed]=useState(false);
 const[trade,setTrade]=useState(""),[cash,setCash]=useState(""),[evidence,setEvidence]=useState(""),[revoke,setRevoke]=useState(""),[reason,setReason]=useState(""),[fxAge,setFxAge]=useState("86400"),[fxPath,setFxPath]=useState("");
 useEffect(()=>{setView(null);setPreview(null);setConfirmed(false);setError("")},[account.id]);
 async function call(value:Record<string,unknown>):Promise<Response|null>{if(busy)return null;setBusy(true);setError("");try{return await request(value)as Response}catch(cause){setError(String(cause));return null}finally{setBusy(false)}}
 async function load(){const result=await call({action:"trade_cash_read",account:account.id});if(result?.trade_cash_view)setView(result.trade_cash_view)}
 async function preparePair(){try{const item=view?.report.items.find(value=>value.trade_event===trade);if(!item)throw new Error("请选择已交收成交");const cross=item.trade_currency!==item.cash_currency;const draft=cross?makeTradeCashFxPairDraft(trade,cash,fxAge,fxPath,evidence):makeTradeCashPairDraft(trade,cash,evidence);const result=await call({action:cross?"trade_cash_fx_pair_preview":"trade_cash_pair_preview",account:account.id,...draft});if(result?.trade_cash_preview){setPreview(result.trade_cash_preview);setConfirmed(false)}}catch(cause){setError(String(cause))}}
 async function prepareRevoke(){try{const draft=makeTradeCashRevokeDraft(revoke,reason);const result=await call({action:"trade_cash_revoke_preview",account:account.id,...draft});if(result?.trade_cash_preview){setPreview(result.trade_cash_preview);setConfirmed(false)}}catch(cause){setError(String(cause))}}
 async function finish(){if(!preview)return;const result=await call({action:"trade_cash_confirm",token:preview.token});if(result?.trade_cash_confirmation){setView(result.trade_cash_confirmation.view);setPreview(null);setConfirmed(false);setTrade("");setCash("");setEvidence("");setRevoke("");setReason("");setFxPath("")}}
 async function cancel(){if(preview)await call({action:"trade_cash_cancel",token:preview.token});setPreview(null);setConfirmed(false)}
 const revoked=new Set(view?.binding_events.flatMap(event=>event.action.kind==="revoke"?[event.action.target]:[])??[]);
 const active=view?.binding_events.filter(event=>(event.action.kind==="pair"||event.action.kind==="pair_fx")&&!revoked.has(event.id))??[];
 const pairedCashRoots=new Set(active.flatMap(event=>event.action.kind==="pair"||event.action.kind==="pair_fx"?[event.action.cash_root]:[]));
 const selected=view?.report.items.find(item=>item.trade_event===trade),cross=!!selected&&selected.trade_currency!==selected.cash_currency;
 return <details className="cash-pairing-workspace workspace-form-layout" aria-label="成交现金配对"><summary>成交现金配对</summary>
  <details className="cash-pairing-basis"><summary>配对规则与汇率证据</summary><p>把已到交收时点的成交现金影响与已经存在的现金事实人工关联；金额包含成交价款、费用和税金。跨币成交必须使用已确认的官方汇率观察与市场日证据，明确直接或多跳路径和时效。这里不创建、修改或冲正现金，也不提前配对未交收成交。</p></details>
  <WorkspaceFormActions><button className="secondary" disabled={busy||!!preview} onClick={()=>void load()}>读取成交现金配对</button></WorkspaceFormActions>
  {view&&<><CashPairingSummary report={view.report}/>
   <div className="cash-pairing-records">{view.report.items.map(item=><article className="cash-pairing-record" key={item.trade_event}>
    <h4>{item.trade_currency} → {item.cash_currency} · {statusText[item.status]}</h4>
    <WorkspaceRecordFields rows={[["成交原币现金",`${item.expected_trade_cash} ${item.trade_currency}`],["账户应有现金",item.expected_cash===null?"未知":`${item.expected_cash} ${item.cash_currency}`],["当前现金",item.actual_cash===null?"未知":`${item.actual_cash} ${item.cash_currency}`],["交收时点",time(item.settlement_ms)]]}/>
    {item.fx_issue&&<p role="status">{item.fx_issue}</p>}
    <details><summary>成交、现金与汇率来源</summary><WorkspaceRecordFields rows={[["成交事实",item.trade_event],["配对记录",item.binding_event??"未配对"],["现金来源",item.cash_root??"未提供"],["现金事实",item.cash_event??"未提供"]]}/>{item.fx&&<WorkspaceRecordFields rows={[["汇率观察",item.fx.observation_ids.join("、")],["确认记录",item.fx.context_ids.join("、")],["币种路径",item.fx.currency_path.join(" → ")],["来源问题",item.fx.issue??"未报告"]]}/>}</details>
   </article>)}</div>
   {view.report.orphaned_bindings.length>0&&<details><summary>待复核关联 · {view.report.orphaned_bindings.length} 条</summary><p>{view.report.orphaned_bindings.join("、")}</p></details>}
   {!readonly&&<fieldset disabled={busy||!!preview}>
    <WorkspaceFormSection title="配对现有现金事实">
     <label>未配对成交现金影响<select aria-label="未配对成交现金影响" value={trade} onChange={event=>{const next=view.report.items.find(item=>item.trade_event===event.target.value);setTrade(event.target.value);setFxPath(next&&next.trade_currency!==next.cash_currency?`${next.trade_currency},${next.cash_currency}`:"")}}><option value="">请选择</option>{view.report.items.filter(item=>item.status==="missing"||item.status==="fx_selection_required").map(item=><option key={item.trade_event} value={item.trade_event}>{item.expected_trade_cash} {item.trade_currency} · {time(item.settlement_ms)}</option>)}</select></label>
     <label>当前有效现金事实<select aria-label="当前有效现金事实" value={cash} onChange={event=>setCash(event.target.value)}><option value="">请选择</option>{view.cash_candidates.filter(item=>!pairedCashRoots.has(item.root)).map(item=><option key={item.root} value={item.root}>{item.amount} {account.currency} · {time(item.effective_ms)} · 修订 {item.revision}</option>)}</select></label>
     <label className="wide">单行配对依据<input value={evidence} onChange={event=>setEvidence(event.target.value)}/></label>
    </WorkspaceFormSection>
    {cross&&<WorkspaceFormSection title="汇率证据范围"><label>汇率最长时效（秒）<input aria-label="成交现金 FX 最长时效" value={fxAge} onChange={event=>setFxAge(event.target.value)}/></label><label>汇率明确路径（逗号分隔）<input aria-label="成交现金 FX 明确路径" value={fxPath} onChange={event=>setFxPath(event.target.value)}/></label><p>两币种表示直接汇率；三至四币种表示明确多跳。只从已确认汇率事实重放，不搜索或反推路径。</p></WorkspaceFormSection>}
    <p className="hint">金额必须包含费税；金额或交收时点不一致会留在“需复核”。跨币只接受已经保存并人工确认的汇率来源，不允许在此手填汇率。</p>
    <WorkspaceFormActions><button disabled={!trade||!cash||!evidence.trim()||(cross&&!fxPath.trim())} onClick={()=>void preparePair()}>生成成交现金配对预览</button></WorkspaceFormActions>
    {active.length>0&&<><WorkspaceFormSection title="撤回现有配对"><label>现有配对<select aria-label="现有配对" value={revoke} onChange={event=>setRevoke(event.target.value)}><option value="">请选择待撤回配对</option>{active.map(event=>(event.action.kind==="pair"||event.action.kind==="pair_fx")&&<option key={event.id} value={event.id}>{event.action.trade_event} ↔ {event.action.cash_root}</option>)}</select></label><label>单行撤回理由<input value={reason} onChange={event=>setReason(event.target.value)}/></label></WorkspaceFormSection><WorkspaceFormActions><button className="secondary" disabled={!revoke||!reason.trim()} onClick={()=>void prepareRevoke()}>生成配对撤回预览</button></WorkspaceFormActions></>}
   </fieldset>}
  </>}
  {preview&&<section className="cash-pairing-preview" aria-label="成交现金配对确认预览"><h3>成交现金配对待确认 · 尚未写入</h3><CashPairingComparison before={preview.before} after={preview.after}/><label className="review-check"><input type="checkbox" checked={confirmed} onChange={event=>setConfirmed(event.target.checked)}/>我已核对成交、费税、现有现金事实、交收时点、汇率观察/确认/路径和依据，确认只追加配对或撤回记录，不改成交、现金或汇率事实。</label><WorkspaceFormActions><button disabled={busy||!confirmed} onClick={()=>void finish()}>确认写入成交现金配对</button><button className="secondary" disabled={busy} onClick={()=>void cancel()}>取消成交现金配对预览</button></WorkspaceFormActions></section>}
  <div className="cash-pairing-feedback" aria-live="polite">{busy&&<p>正在核验成交现金配对…</p>}{error&&<p role="alert">{error.replace(/^Error:\s*/,"")}</p>}</div>
 </details>;
}
