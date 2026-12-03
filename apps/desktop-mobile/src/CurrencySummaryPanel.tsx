import {AssetMoreContent} from './AssetMoreContext';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {FinancialConversionRead} from './FinancialConversionRead';
import './financial-report-read.css';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './currency-maintenance-layout.css';
import {FrozenReturnHome,PortfolioReturnsPanel,type ReturnFrozen,type ActivityCashSourceTarget} from "./PortfolioReturnsPanel";
import {FundPortfolioScopePanel,FundPortfolioRows,statusText as fundIssueText,type FundEvaluation,type ScopeInventory} from "./FundPortfolioScopePanel";
import {useEffect,useRef,useState} from "react";
import {FoundationHistory,SavedFoundationRecord} from "./FoundationHistory";
import {LiabilityOverview,type NetWorthReport} from "./LiabilityOverview";
import type {LedgerResponse} from "./Ledger";
import {useJournalDraft} from "./JournalDraftState";
import {utcInputMillis,utcInputValue} from "./reportingUtc";
import {AssetOverview} from "./AssetOverview";
type Query={currency:string;at_ms:number;known_ms:number;market_offset:number;market_max_age:number;fx_max_age:number;valuation_policy?:"legacy_v1"|"trade_date_v2"|"fund_assets_v3"|"fund_entitlements_v4"|"fund_session_instant_v5"|"trade_session_instant_v6";fund_scope?:{id:string;nav_max_age_ms:number}};
type Conversion={amount:string|null;rate:string|null;status:string;observation_ids:string[];context_ids:string[];issue:string|null};
export type FxSourceDetail={observation_id:string;context_id:string;base:string;quote:string;rate:string|null;effective_ms:number;recorded_ms:number;source:string;status:string;market_date:string;timezone:string;session:string;raw_sha256:string;local_use_declared:boolean;reason:string};
export type FxArchiveReceipt={command_id:string|null;terminal:boolean;context_id:string|null;observation_id:string|null;raw_sha256:string;reason:string;absent:boolean};
export type CurrencyReport={fund_portfolio?:FundEvaluation;query:Query;fingerprint:string;total:string|null;status:string;rows:{account:string;label:string;currency:string;cash:string|null;holdings:string|null;term_deposit_principal?:string|null;settlement?:{pending_cash:string;valuation_cash:string;pending:{trade_id:string;settlement_ms:number;amount:string;effective_by_cutoff:boolean}[];zero_positions:string[]};converted_cash:Conversion|null;converted_holdings:Conversion|null;converted_term_deposit_principal?:Conversion|null;issues:string[]}[]};
export type FrozenNetWorth={version:string;fingerprint:string;prefix:{events:number;history:number;canonical_sha256:string};report:NetWorthReport};
export type CurrencyFrozen={id:string;created_ms:number;report:CurrencyReport;net_worth?:FrozenNetWorth};
const issueText=(issue:string)=>issue.endsWith(": market_context_invalid")?`${issue.split(":")[0]}：行情上下文无法核实，该持仓估值及总值保持未知。`:({term_deposit_cash_or_history_invalid:"定期存款的现金凭证或历史前缀无法核实，总值保持未知。",term_deposit_decimal_limit:"定期存款本金超出可精确计算范围，总值保持未知。"} as Record<string,string>)[issue]??(/[\u4e00-\u9fff]/.test(issue)?issue:"来源条件尚未满足，请展开完整记录核对。");
function Result({report,sources=[],stale=false,frozen=false,onOpenAccount,onOpenMarket,openableAccountIds=[]}:{report:CurrencyReport;sources?:FxSourceDetail[];stale?:boolean;frozen?:boolean;onOpenAccount?:(id:string)=>void;onOpenMarket?:(id:string)=>void;openableAccountIds?:string[]}){
 const legacy=!report.query.valuation_policy||report.query.valuation_policy==="legacy_v1";
 return <section className="financial-report-read workspace-form-layout" aria-label={frozen?"冻结资产报表":stale?"过期资产报表":"当前资产报表"}>
  <h3>{stale?"上次查询（已过期）":frozen?"历史冻结":"本次查询"} · 账本范围估算总值：{report.status==="complete_estimate"&&report.total!==null?report.total:"未知"} {report.query.currency}</h3>
  <WorkspaceRecordFields rows={[["本地账本账户",`${report.rows.length} 个`],["业务时点",new Date(report.query.at_ms).toISOString()],["知识截止",new Date(report.query.known_ms).toISOString()],["市场固定时差",`UTC ${report.query.market_offset} 分钟`]]}/>
  <p>范围含所选账户的现金、证券和已核实的定期存款本金{report.fund_portfolio?"，以及明确选择的基金持仓":"；不含独立基金份额"}。不含未选择的账本外资产负债，不是完整个人总资产。</p>
  {report.fund_portfolio&&<FundPortfolioRows value={report.fund_portfolio} currency={report.query.currency}/>}
  {stale&&<p role="status">账本或来源可能已变化，此结果不是当前查询；请重读后再冻结。</p>}
  {legacy&&<p role="status">旧结算口径未调整未交收交易现金，仅保留历史，不作为当前完整总值。</p>}
  <p>{report.status==="complete_estimate"?"该次口径内全部分项可换算（估算）":"部分可知 / 未知：存在缺口，不提供完整总值"} · 官方值：未知 · 外部源：未验证</p>
  <div className="financial-report-accounts">{report.rows.map(r=><article className="financial-account-read" key={r.account}>
   <h4>{r.label} · {r.currency}</h4><WorkspaceRecordFields rows={[["现金（按交收时点推算）",r.cash??"未知"],["成交口径持仓估算",r.holdings??"未知"],...(r.term_deposit_principal!=null?[["定期存款未收回本金",r.term_deposit_principal] as const]:[])]}/>
   {!stale&&!frozen&&openableAccountIds.includes(r.account)&&<WorkspaceFormActions>{onOpenAccount&&<button type="button" className="secondary" aria-label={`查看${r.label}原币账本`} onClick={()=>onOpenAccount(r.account)}>查看该账户原币账本</button>}{r.holdings===null&&onOpenMarket&&<button type="button" className="secondary" aria-label={`核对${r.label}行情证据`} onClick={()=>onOpenMarket(r.account)}>核对行情证据</button>}</WorkspaceFormActions>}
   {r.settlement&&<><WorkspaceRecordFields rows={[["未交收交易现金影响",r.settlement.pending_cash],["用于估值的现金",`${r.settlement.valuation_cash} ${r.currency}`]]}/><details><summary>交收与估值口径</summary><p>估值现金 = 交收时点派生现金 + 未交收交易现金影响；不新增现金记录，也不是券商余额确认。</p>{r.settlement.pending.map((v,index)=><WorkspaceRecordFields key={v.trade_id} rows={[[`未交收来源 ${index+1}`,v.trade_id],["金额",`${v.amount} ${r.currency}`],["交收时点",new Date(v.settlement_ms).toISOString()]]}/>)}{r.settlement.zero_positions.length>0&&<p>{r.settlement.zero_positions.length} 项历史证券的当前净数量为零，无需报价；原记录保留。</p>}</details></>}
   <div className="financial-conversions"><FinancialConversionRead label={r.settlement?"估值现金":"现金"} value={r.converted_cash} from={r.currency} to={report.query.currency}/><FinancialConversionRead label="持仓" value={r.converted_holdings} from={r.currency} to={report.query.currency}/>{r.term_deposit_principal!=null&&<FinancialConversionRead label="定期存款本金" value={r.converted_term_deposit_principal} from={r.currency} to={report.query.currency}/>}</div>
   {r.issues.length>0&&<p role="status">缺口：{r.issues.map(issueText).join(" / ")}</p>}
  </article>)}</div>
  {!stale&&!frozen&&sources.length>0&&<details aria-label="本次换算的FX原始来源"><summary>核对本次换算的汇率原始来源（{sources.length}）</summary><p>仅展示与本次汇总来源前缀匹配的本地授权摘要；来源中的官方状态是本人声明，不代表外部机构已核验。</p>{sources.map(s=><article className="financial-source-read" key={s.context_id}><h4>{s.base} → {s.quote} · {s.source}</h4><WorkspaceRecordFields rows={[["汇率",s.rate??"未知"],["业务日期",s.market_date],["交易时区",s.timezone],["观测时点",new Date(s.effective_ms).toISOString()],["记录时点",new Date(s.recorded_ms).toISOString()],["本地授权",s.local_use_declared?"已声明":"未声明"],["归档理由",s.reason]]}/><details><summary>原文指纹与标识</summary><WorkspaceRecordFields rows={[["来源状态",s.status],["来源观测",s.observation_id],["来源上下文",s.context_id],["原始文件 SHA-256",s.raw_sha256]]}/></details></article>)}</details>}
  <SavedFoundationRecord label="完整资产报表记录" record={report}/>
 </section>;
}

function HomeDataQuality({report,netWorth,onOpenAccount,onOpenMarket,onOpenPortfolio,onOpenFunds}:{report:CurrencyReport;netWorth:NetWorthReport|null;onOpenAccount?:(id:string)=>void;onOpenMarket?:(id:string)=>void;onOpenPortfolio?:(id?:string)=>void;onOpenFunds?:()=>void}){
 const sameNetWorth=netWorth?.asset_fingerprint===report.fingerprint?netWorth:null;
 const gaps=report.rows.map(row=>{
  const liability=sameNetWorth?.rows.find(item=>item.account===row.account);
  const reasons=[...row.issues.map(issueText)];
  if(row.cash===null&&!reasons.some(item=>item.includes('现金')))reasons.push('现金金额缺少可核对结果。');
  if(row.holdings===null&&!reasons.some(item=>item.includes('持仓')))reasons.push('持仓估值缺少可核对结果。');
  for(const [name,conversion] of [['现金',row.converted_cash],['持仓',row.converted_holdings],['定期存款本金',row.converted_term_deposit_principal]] as const){
   if(conversion?.amount===null)reasons.push(`${name}换算 未知：${conversion.issue??conversion.status}。`);
  }
  if(sameNetWorth&&!liability)reasons.push('负债：本次同源报告缺少该账户负债行。');
  else if(liability?.issue)reasons.push(`负债：${liability.issue}。`);
  else if(liability?.liability_balance===null)reasons.push('负债余额 未知；请核对零负债历史或负债事实。');
  else if(liability?.converted_liability?.amount===null)reasons.push(`负债换算 未知：${liability.converted_liability.issue??liability.converted_liability.status}。`);
  return {row,reasons};
 }).filter(item=>item.reasons.length>0);
 const fundGaps=report.fund_portfolio?.rows.map(row=>{
  const reasons=row.issues.map(issue=>fundIssueText(issue.code));
  if(row.confirmed_shares===null)reasons.push('确认份额 未知。');
  if(row.value===null)reasons.push(`基金估值 未知：${row.nav.reason?fundIssueText(row.nav.reason):'请核对净值与来源。'}`);
  if(row.converted?.amount===null)reasons.push(`基金换算 未知：${row.converted.issue?fundIssueText(row.converted.issue):'请核对汇率来源。'}`);
  return {row,reasons:[...new Set(reasons)]};
 }).filter(item=>item.reasons.length>0)??[];
 const incomplete=report.status!=="complete_estimate"||report.total===null||!sameNetWorth||sameNetWorth.status!=="book_estimate"||sameNetWorth.net_assets===null;
 return <section aria-label="首页数据质量" className="ledger-section"><h2>数据质量与待核对来源</h2>
  <p>{incomplete?'本次范围尚有未核实来源，净资产或总值保持 未知。':'本次范围所需金额可计算为账本估算；外部来源仍未验证。'} 依据当前组合报告与同指纹负债读模型，不代表券商或基金官方确认。</p>
  {!sameNetWorth&&<p role="status">未取得同一资产来源指纹的负债结果；负债与净资产不能按零处理。<button type="button" onClick={()=>onOpenPortfolio?.()}>核对组合与负债来源</button></p>}
  {!report.fund_portfolio&&<p>本次汇总未选择已确认基金范围，独立基金份额不在本次总值中。{onOpenPortfolio&&<button type="button" className="secondary" onClick={()=>onOpenPortfolio()}>核对基金组合范围</button>}</p>}
  {report.fund_portfolio&&<p>基金范围 {report.fund_portfolio.scope.label}：纳入 {report.fund_portfolio.rows.length} 项；未纳入 {report.fund_portfolio.excluded_groups.length} 项。未纳入项不表示资产为零。{report.fund_portfolio.excluded_groups.length>0&&onOpenPortfolio&&<button type="button" className="secondary" onClick={()=>onOpenPortfolio()}>核对基金组合范围</button>}</p>}
  {fundGaps.map(({row,reasons})=><article key={row.group.id}><h3>基金：{row.group.label} · {row.group.fund_code}</h3><p role="status">{reasons.join(' / ')}</p><div className="settings-actions">{onOpenFunds&&<button type="button" className="secondary" onClick={onOpenFunds}>前往资产中的基金核对来源</button>}{onOpenPortfolio&&<button type="button" className="secondary" onClick={()=>onOpenPortfolio()}>核对当前基金组合范围</button>}</div></article>)}
  {gaps.length===0?<p>{incomplete?'当前账户行未给出可定位缺口；请到组合页核对基金范围、来源及完整报告。':'当前账户行没有报告缺口；仍须核对外部来源与时效。'}</p>:gaps.map(({row,reasons})=><article key={row.account}><h3>{row.label} · {row.currency}</h3><p role="status">{reasons.join(' / ')}</p><div className="settings-actions">
   {onOpenAccount&&<button type="button" className="secondary" onClick={()=>onOpenAccount(row.account)}>查看{row.label}原币账本</button>}
   {row.holdings===null&&onOpenMarket&&<button type="button" className="secondary" onClick={()=>onOpenMarket(row.account)}>核对{row.label}行情证据</button>}
   {onOpenPortfolio&&<button type="button" className="secondary" onClick={()=>onOpenPortfolio(row.account)}>核对{row.label}组合与负债</button>}
  </div></article>)}
 </section>;
}
export function CurrencySummaryPanel({onScopeProtectionChange,owner,accounts,reportCurrency,readonly,request,revision,autoRead=false,home=false,receiptAccounts,onOpenPortfolio,onOpenAccount,onOpenTerminal,onOpenMarket,onOpenFunds,onOpenActivityCashSource}:{onScopeProtectionChange?:(value:boolean)=>void;owner?:string;accounts:{id:string;currency:string}[];reportCurrency?:string|null;readonly:boolean;revision:number;autoRead?:boolean;home?:boolean;receiptAccounts?:{ids:string[];revision:number}|null;onOpenPortfolio?:(accountId?:string)=>void;onOpenAccount?:(accountId:string)=>void;onOpenTerminal?:(accountId:string)=>void;onOpenMarket?:(accountId:string)=>void;onOpenFunds?:()=>void;onOpenActivityCashSource?:(target:ActivityCashSourceTarget)=>void;request:(r:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const [scopeId,setScopeId]=useState(""),[fundAge,setFundAge]=useState("7");
 const [scopeSelectionExplicit,setScopeSelectionExplicit]=useState(false);
 const [homeReturn,setHomeReturn]=useState<ReturnFrozen|null>(null),[homeReturnStatus,setHomeReturnStatus]=useState("");
 const [scopeInventory,setScopeInventory]=useState<ScopeInventory|null>(null);
 const [currencyChoice,setCurrency]=useState(""),[at,setAt]=useState(String(Date.now())),[offset,setOffset]=useState("480"),[age,setAge]=useState("300"),[fxAge,setFxAge]=useState("300"),[report,setReport]=useState<CurrencyReport|null>(null),[sources,setSources]=useState<FxSourceDetail[]>([]),[netWorth,setNetWorth]=useState<NetWorthReport|null>(null),[history,setHistory]=useState<CurrencyFrozen[]>([]),[confirmed,setConfirmed]=useState(false),[file,setFile]=useState<File|null>(null),[reason,setReason]=useState(""),[permission,setPermission]=useState(false),[manualBusy,setBusy]=useState(false),[message,setMessage]=useState("");
 const [autoReading,setAutoReading]=useState(false);
 const [netWorthPreview,setNetWorthPreview]=useState<FrozenNetWorth|null>(null);
 const busy=manualBusy||autoReading;
 const [currencyBase,setCurrencyBase]=useState(reportCurrency??"");
 const [pendingFx,setPendingFx]=useState<{command_id:string;raw:number[];reason:string;since_ms:number;hash:string}|null>(null);
 const requestRunning=useRef(false);
 const fileInput=useRef<HTMLInputElement>(null);
 useJournalDraft(Boolean(file||reason||permission||confirmed||pendingFx),manualBusy||Boolean(pendingFx),"汇率与资产草稿","portfolio");
 function acceptFx(receipt:FxArchiveReceipt|undefined,p:NonNullable<typeof pendingFx>){
  if(!receipt||receipt.terminal!==true||receipt.command_id!==p.command_id||receipt.raw_sha256!==p.hash||receipt.reason!==p.reason||typeof receipt.absent!=="boolean"||receipt.absent&&(receipt.context_id!==null||receipt.observation_id!==null)||!receipt.absent&&(!/^[a-f0-9]{32}$/.test(receipt.context_id??"")||!/^[a-f0-9]{32}$/.test(receipt.observation_id??"")))throw Error("汇率归档回执缺失、原操作未结束或与本次文件不一致，继续锁定并保留输入");
  setPendingFx(null);invalidate();
  if(receipt.absent){setPermission(false);setMessage("已核实本次时段没有该归档；输入保留，请重新审阅并明确授权后再提交。")}else{setFile(null);if(fileInput.current)fileInput.current.value="";setReason("");setPermission(false);setMessage("已核实本次汇率原文件与理由，输入已清除；请重新读取当前汇总，历史冻结仍保留。")}
 }
 const accountCurrencyKey=accounts.map(account=>account.currency).join("|");
 const currency=(currencyBase===(reportCurrency??"")&&currencyChoice)||reportCurrency||(accounts.length>0&&accounts.every(account=>account.currency===accounts[0].currency)?accounts[0].currency:"USD");
 const [readRevision,setReadRevision]=useState<number|null>(null);
 const stale=!!report&&readRevision!==revision;
 const matchingHomeReturn=homeReturn&&report&&homeReturn.report.draft.query.summary.fund_scope?.id===report.query.fund_scope?.id&&homeReturn.report.draft.query.summary.currency===report.query.currency&&homeReturn.report.draft.query.summary.at_ms<=report.query.at_ms?homeReturn:null;
 function invalidate(){setReport(null);setSources([]);setNetWorth(null);setConfirmed(false)}
 async function run(operation:Record<string,unknown>){
   if(operation.action==='summary_read'){const query=operation.query as Query|undefined;if(query?.fund_scope)operation={...operation,query:{...query,valuation_policy:'fund_session_instant_v5'}};}
  if(requestRunning.current)return;
  if(pendingFx&&operation.action!=="fx_archive_receipt"){setMessage("本次汇率归档结果尚未核实，请先核对原文件回执。");return}
  requestRunning.current=true;const startedRevision=revision;setBusy(true);setMessage("");
  try{
   let attempt=pendingFx;
   if(operation.action==="fx_file"){
    const raw=operation.raw as number[];
    const hash=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",new Uint8Array(raw)))).map(value=>value.toString(16).padStart(2,"0")).join("");
    attempt={command_id:crypto.randomUUID().replaceAll("-",""),raw,reason:String(operation.reason),since_ms:Date.now(),hash};setPendingFx(attempt);
    operation={...operation,command_id:attempt.command_id};
   }else if(attempt&&operation.action==="fx_archive_receipt")operation={...operation,command_id:attempt.command_id};
   if(operation.action==="summary_freeze"){
    if(!report||!netWorthPreview||netWorthPreview.report.asset_fingerprint!==report.fingerprint||netWorthPreview.report.known_ms!==report.query.known_ms)throw new Error("缺少同源净资产冻结预览，请重新读取并审阅。");
    operation={...operation,expected_net_worth:netWorthPreview.fingerprint};
   }
   const r=await request(operation) as LedgerResponse&{net_worth?:NetWorthReport|null;summary_net_worth_preview?:FrozenNetWorth;summary_fx_sources?:FxSourceDetail[]};
   if(r.summary)setNetWorthPreview(r.summary_net_worth_preview??null);
   if(attempt&&operation.action==="fx_file"){
    const read=await request({action:"fx_archive_receipt",command_id:attempt.command_id,raw:attempt.raw,reason:attempt.reason,since_ms:attempt.since_ms}) as LedgerResponse&{fx_archive_receipt?:FxArchiveReceipt};
    acceptFx(read.fx_archive_receipt,attempt);return r;
   }
   if(attempt&&operation.action==="fx_archive_receipt"){acceptFx((r as LedgerResponse&{fx_archive_receipt?:FxArchiveReceipt}).fx_archive_receipt,attempt);return r}
   if(r.summary_scope_inventory)setScopeInventory(r.summary_scope_inventory);
   if(r.summary){setReport(r.summary);setSources(r.summary_fx_sources??[]);setNetWorth(r.net_worth?.asset_fingerprint===r.summary.fingerprint?r.net_worth:null);setReadRevision(startedRevision);setConfirmed(false);if(home)setHomeReturnStatus("手动汇总已更新；历史收益仅在范围和报告币精确匹配时显示。")}
   if(r.summary_history)setHistory(r.summary_history);
   if(r.summary_frozen){setHistory(h=>[r.summary_frozen!,...h.filter(x=>x.id!==r.summary_frozen!.id)]);setConfirmed(false);setMessage("已明确冻结本次范围、参数和来源前缀。")}
   if(r.fx_context){invalidate();setMessage("汇率证据已归档，请重新读取当前汇总；历史冻结不变。")}
   return r;
  }catch(e){invalidate();setMessage(String(e))}finally{requestRunning.current=false;setBusy(false)}
 }
 useEffect(()=>{
  if(!autoRead)return;
  let active=true;
 void (async()=>{
   setAutoReading(true);setMessage("");setReport(null);setSources([]);setNetWorth(null);setConfirmed(false);setHomeReturn(null);setHomeReturnStatus("");
   let selected=scopeId,inventoryError=false,scopeCount=0;
   try{
    const response=await request({action:"summary_scope_view"});
    if(!active)return;
    const available=response.summary_scope_inventory;
    if(!available)throw new Error("未取得组合范围目录");
    setScopeInventory(available);scopeCount=available.scopes.length;
    if(selected&&!available.scopes.some(scope=>scope.id===selected))selected="";
    if(!selected&&scopeCount===1&&!scopeSelectionExplicit)selected=available.scopes[0].id;
    setScopeId(selected);
    }catch{inventoryError=true;selected="";if(active){setScopeInventory(null);setScopeId("")}}
    if(!active||selected!==scopeId)return;
    if(accounts.length===0&&!selected){
     setMessage(inventoryError?"组合范围目录读取失败；无法确认当前资产范围，请重试。":scopeCount>1?"有多个已确认组合范围，但没有账本账户；请先明确选择范围，再读取估算。":"尚未建立账户或确认组合范围；先建立账户，或确认已有基金持仓范围。");
     setAutoReading(false);
     return;
    }
    const atMs=Date.now();setAt(String(atMs));
   try{
    const response=await request({action:"summary_read",query:{valuation_policy:selected?"fund_session_instant_v5":"trade_session_instant_v6",fund_scope:selected?{id:selected,nav_max_age_ms:Number(fundAge)*86400000}:null,currency,at_ms:atMs,known_ms:0,market_offset:Number(offset),market_max_age:Number(age)*1000,fx_max_age:Number(fxAge)*1000}}) as LedgerResponse&{net_worth?:NetWorthReport|null;summary_net_worth_preview?:FrozenNetWorth;summary_fx_sources?:FxSourceDetail[]};
    if(!active)return;
    if(response.summary)setNetWorthPreview(response.summary_net_worth_preview??null);
    if(response.summary){setReport(response.summary);setSources(response.summary_fx_sources??[]);setNetWorth(response.net_worth?.asset_fingerprint===response.summary.fingerprint?response.net_worth:null);setReadRevision(revision);setConfirmed(false);
     if(home&&response.summary.query.fund_scope?.id){
      try{
       const history=await request({action:"portfolio_return_history"});
       if(!active)return;
       if(!history.portfolio_return_history)throw new Error("未返回收益冻结历史");
       const exact=history.portfolio_return_history.filter(item=>item.report.draft.query.summary.fund_scope?.id===response.summary!.query.fund_scope?.id&&item.report.draft.query.summary.currency===response.summary!.query.currency&&["fund_assets_v3","fund_entitlements_v4","fund_session_instant_v5"].includes(item.report.draft.query.summary.valuation_policy??'')&&item.report.draft.query.summary.at_ms<=response.summary!.query.at_ms).sort((a,b)=>b.created_ms-a.created_ms)[0]??null;
       setHomeReturn(exact);setHomeReturnStatus(exact?"":"当前范围和报告币尚无已冻结收益；不推算当前 TWR/XIRR。");
      }catch(error){if(active){setHomeReturn(null);setHomeReturnStatus(`收益冻结历史读取失败：${String(error)}`)}}
     }else if(home)setHomeReturnStatus("收益须先确认明确组合范围；不从全部账户推断 TWR/XIRR。");
    }
    else {invalidate();setMessage("汇总读取未返回有效结果，请重新读取。")}
    if(inventoryError)setMessage("组合范围目录读取失败；当前仅显示不含基金的汇总，请重试读取范围。")
    else if(scopeCount>1&&!selected)setMessage("有多个已确认组合范围；当前汇总不含基金，请明确选择范围后重读。")
   }catch(e){if(active){invalidate();setMessage(String(e))}}
   finally{if(active)setAutoReading(false)}
  })();
  return()=>{active=false;setAutoReading(false)};
  },[autoRead,revision,home,accountCurrencyKey,scopeId,scopeSelectionExplicit,reportCurrency]);
 const validAt=at!==""&&Number.isSafeInteger(Number(at))&&Number(at)>0;
 const homeNetWorthKnown=!!report&&!stale&&report.status==="complete_estimate"&&report.total!==null&&!!netWorth&&netWorth.asset_fingerprint===report.fingerprint&&netWorth.status==="book_estimate"&&netWorth.net_assets!==null&&netWorth.liability_total!==null;
 return <>{home&&<section aria-label="首页资产汇总"><h2>资产与净资产</h2>{report&&!stale?<><p className="ledger-home-net-worth"><span>范围净资产估算</span> <strong>{homeNetWorthKnown?netWorth!.net_assets:"未知"} {report.query.currency}</strong></p><p>资产 {report.status==="complete_estimate"?report.total??"未知":"未知"} · 负债 {homeNetWorthKnown?netWorth!.liability_total:"未知"} {report.query.currency}；仅限所选范围，缺负债证据不按零处理。</p><p>账本范围估算总值：{report.status==="complete_estimate"&&report.total!==null?report.total:"未知"} {report.query.currency}</p><p>{report.status==="complete_estimate"&&report.total!==null?"所选范围内估算完整":"来源有缺口，总值保持 未知"} · {report.fund_portfolio?`基金范围 ${report.query.fund_scope?.id}`:"当前不含独立基金份额"} · {report.rows.length} 个账本账户</p><div className="ledger-home-accounts" aria-label="首页账户原币摘要">{report.rows.map(row=><p key={row.account}><strong>{row.label} · {row.currency}</strong><br/>现金（按交收时点推算） {row.cash??"未知"} {row.currency}<br/>持仓估值 {row.holdings??"未知"} {row.currency}</p>)}</div><p>业务时点 {new Date(report.query.at_ms).toISOString()}；不是完整个人总资产。</p>{matchingHomeReturn?<FrozenReturnHome frozen={matchingHomeReturn}/>:homeReturnStatus&&<p role="status">{homeReturnStatus}</p>}{message&&<p role="status">{message}</p>}</>:<p role="status">{busy?"正在读取当前身份的资产来源…":message||"尚无当前资产汇总；账户余额不能代替总资产。"}</p>}<button type="button" onClick={()=>onOpenPortfolio?.()}>查看资产来源与收益</button></section>}
 {!home&&autoRead&&<AssetOverview accounts={accounts} onOpenTerminal={!busy?onOpenTerminal:undefined} onOpenAccount={!busy&&onOpenAccount?accountId=>{if(accounts.some(account=>account.id===accountId))onOpenAccount(accountId)}:undefined} owner={owner} revision={revision} current={report&&!stale&&!busy&&!autoReading?report:null} request={request} currency={report?.query.currency} assets={report&&!stale&&report.status==="complete_estimate"?report.total:null} netAssets={homeNetWorthKnown?netWorth!.net_assets:null} liabilities={homeNetWorthKnown?netWorth!.liability_total:null} sourceStatus={busy||autoReading?"正在读取资产来源":report&&!stale?report.status==="complete_estimate"?"所选范围内估算完整":"来源有缺口":"尚无当前有效资产汇总"}/>}
 {home&&report&&!stale&&<HomeDataQuality report={report} netWorth={netWorth} onOpenAccount={onOpenAccount} onOpenMarket={onOpenMarket} onOpenPortfolio={onOpenPortfolio} onOpenFunds={onOpenFunds}/>}
 <AssetMoreContent><details className="asset-maintenance" aria-label="净资产与负债来源"><summary>净资产与负债来源</summary>{report&&!stale&&(netWorth?<LiabilityOverview report={netWorth} onOpenPortfolio={accountId=>onOpenPortfolio?.(accountId)}/>:<section aria-label="范围净资产与负债来源" className="ledger-section"><h2>范围净资产估算 未知</h2><p role="status">本次汇总未返回同源负债读模型；资产估算不能冒充净资产，请重新读取。</p></section>)}</details>
 <details className="asset-maintenance currency-summary-maintenance workspace-form-layout" aria-label="身份多币种汇总"><summary>身份多币种汇总与历史审阅</summary><p>可选择已确认的资产范围，计入基金份额、已发布的在途净额及未交收证券交易现金影响；未选择范围时按全部现金与证券读取。仅使用有证据的直接汇率。基金未结算、证据冲突、缺行情或必要现金与汇率缺失时，总值保持未知。读取不写入金融事实。</p><FundPortfolioScopePanel onProtectionChange={onScopeProtectionChange} active={autoRead&&!home} readonly={readonly} scopeId={scopeId} initialInventory={scopeInventory} receiptAccounts={receiptAccounts} onSelect={id=>{setScopeSelectionExplicit(true);setScopeId(id);invalidate()}} request={run}/><WorkspaceFormSection title="跨币汇总参数">{scopeId&&<label>基金净值最长天数<input aria-label="基金净值最长天数" value={fundAge} disabled={busy} onChange={e=>{setFundAge(e.target.value);invalidate()}}/></label>}<label>报告币<input aria-label="报告币" value={currency} disabled={busy} onChange={e=>{setCurrencyBase(reportCurrency??"");setCurrency(e.target.value.toUpperCase());invalidate()}}/></label><label>业务时点（UTC日期时间）<WorkspaceDateTimeField type="datetime-local" step="0.001" aria-label="汇总业务时点" value={utcInputValue(at)} disabled={busy} onChange={e=>{setAt(utcInputMillis(e.target.value));invalidate()}}/></label><label>市场UTC偏移（分钟）<input aria-label="汇总UTC偏移" value={offset} disabled={busy} onChange={e=>{setOffset(e.target.value);invalidate()}}/></label><label>行情最长秒数<input aria-label="汇总行情时效" value={age} disabled={busy} onChange={e=>{setAge(e.target.value);invalidate()}}/></label><label>汇率最长秒数<input aria-label="汇总FX时效" value={fxAge} disabled={busy} onChange={e=>{setFxAge(e.target.value);invalidate()}}/></label></WorkspaceFormSection><WorkspaceFormActions><button disabled={busy||!validAt} onClick={()=>void run({action:"summary_read",query:{valuation_policy:scopeId?"fund_session_instant_v5":"trade_session_instant_v6",fund_scope:scopeId?{id:scopeId,nav_max_age_ms:Number(fundAge)*86400000}:null,currency,at_ms:Number(at),known_ms:0,market_offset:Number(offset),market_max_age:Number(age)*1000,fx_max_age:Number(fxAge)*1000}})}>读取跨币汇总</button></WorkspaceFormActions>{report&&<div aria-label={stale?"过期跨币汇总":"当前跨币汇总"}><Result report={report} sources={sources} stale={stale} openableAccountIds={accounts.map(account=>account.id)} onOpenAccount={!busy&&onOpenAccount?accountId=>{if(accounts.some(account=>account.id===accountId))onOpenAccount(accountId)}:undefined} onOpenMarket={!busy&&onOpenMarket?accountId=>{if(accounts.some(account=>account.id===accountId))onOpenMarket(accountId)}:undefined}/>{!readonly&&<><label><input type="checkbox" disabled={busy||stale} checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>确认冻结上述参数、账户范围与来源证据</label><WorkspaceFormActions><button disabled={busy||!confirmed||stale} onClick={()=>void run({action:"summary_freeze",query:report.query,expected:report.fingerprint,confirmed})}>确认冻结汇总</button></WorkspaceFormActions></>}</div>}<WorkspaceFormActions><button disabled={busy} onClick={()=>void run({action:"summary_history"})}>读取冻结汇总历史</button></WorkspaceFormActions>
 <PortfolioReturnsPanel readonly={readonly} revision={revision} autoRead={autoRead&&!home} request={request} onOpenActivityCashSource={onOpenActivityCashSource} query={{valuation_policy:scopeId?"fund_session_instant_v5":"trade_session_instant_v6",fund_scope:scopeId?{id:scopeId,nav_max_age_ms:Number(fundAge)*86400000}:undefined,currency,at_ms:Number(at),known_ms:0,market_offset:Number(offset),market_max_age:Number(age)*1000,fx_max_age:Number(fxAge)*1000}}/>
 {report&&!readonly&&<p>上述冻结操作同时保存同源资产、负债本金与应计利息、FX和知识时间；缺证据的净资产仍为 未知。</p>}
 {history.length>0&&<section className="financial-frozen-history" aria-label="冻结净资产历史"><h3>已保存的冻结报表</h3>{history.map(item=><details key={item.id}><summary>{new Date(item.created_ms).toISOString()} · {item.report.query.currency} · {item.net_worth&&item.net_worth.report.asset_fingerprint===item.report.fingerprint?"资产与净资产":"仅资产"}</summary><details><summary>冻结标识与来源前缀</summary><WorkspaceRecordFields rows={[["冻结记录",item.id],["资产来源指纹",item.report.fingerprint],...(item.net_worth?[["净资产版本",item.net_worth.version] as const,["负债来源前缀",`${item.net_worth.prefix.events}/${item.net_worth.prefix.history}`] as const,["来源前缀指纹",item.net_worth.prefix.canonical_sha256] as const]:[])]}/></details><Result report={item.report} frozen/>{item.net_worth&&item.net_worth.report.asset_fingerprint===item.report.fingerprint?<LiabilityOverview report={item.net_worth.report}/>:<p>此历史冻结仅含资产，没有冻结净资产。</p>}</details>)}</section>}
 {pendingFx&&<section className="fx-archive-recovery" role="alert" aria-label="FX归档保存结果核对"><p>本次汇率原文件归档结果尚未核实，请先核对原文件回执，输入保留；禁止重复归档。</p><WorkspaceFormActions><button disabled={busy} onClick={()=>void run({action:"fx_archive_receipt",raw:pendingFx.raw,reason:pendingFx.reason,since_ms:pendingFx.since_ms})}>核对本次汇率归档保存结果</button></WorkspaceFormActions></section>}
 {!readonly&&<details className="fx-archive-workspace" aria-label="本地汇率证据归档"><summary>归档本地汇率证据</summary><p>来源状态由本人声明；归档不表示外部验证或自动成交。</p><details><summary>文件字段格式</summary><p>JSON至多1KiB。基础币种 base、报价币种 quote、汇率字符串 rate、生效时间 effective_ms、来源 source、状态 status、时区 timezone、固定时差 offset、市场日期 market_date、交易日声明 session 均须明确。</p></details><WorkspaceFormSection title="原文件与归档依据"><label>本地汇率文件<button className="fx-file-picker" aria-label="选择汇率文件" type="button" disabled={busy||Boolean(pendingFx)} onClick={()=>fileInput.current?.click()}>选择汇率文件</button><span className="fx-selected-file">{file?.name??"未选择文件"}</span><input hidden ref={fileInput} aria-label="本地FX文件" type="file" accept=".json" disabled={busy||Boolean(pendingFx)} onChange={e=>setFile(e.target.files?.[0]??null)}/></label><label>汇率证据归档理由<input aria-label="FX归档理由" value={reason} disabled={busy||Boolean(pendingFx)} onChange={e=>setReason(e.target.value)}/></label></WorkspaceFormSection><label className="review-check"><input type="checkbox" aria-label="确认汇率文件权限" checked={permission} disabled={busy||Boolean(pendingFx)} onChange={e=>setPermission(e.target.checked)}/>确认具有本地存储和展示该汇率文件的权限</label><WorkspaceFormActions><button disabled={busy||Boolean(pendingFx)||!permission||!file||!reason.trim()} onClick={async()=>{if(!file)return;if(file.size>1024){setMessage("汇率文件上限1KiB");return}await run({action:"fx_file",raw:Array.from(new Uint8Array(await file.arrayBuffer())),reason,authorized_local:permission})}}>归档汇率原始证据</button></WorkspaceFormActions></details>}<FoundationHistory owner={owner} kind="fx" request={request}/>{message&&<p role="status">{message}</p>}</details></AssetMoreContent></>
}
