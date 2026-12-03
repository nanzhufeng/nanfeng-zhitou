import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {SavedFoundationRecord} from './FoundationHistory';
import {returnRatePresentation} from './returnRatePresentation';
import './returns-layout.css';
import {useEffect,useRef,useState} from "react";
import {FrozenContribution} from "./FrozenContribution";
import {coverageSourceRefs,type PeriodCoverage} from "./mixedFactorsRead";
import type {LedgerResponse} from "./Ledger";
import type {CurrencyReport} from "./CurrencySummaryPanel";
import {feeTaxComplete,feeTaxInputCurrency,serializePairForPreview,updatePairCounterparty} from "./portfolioReturnsTransferDraft";
import {utcInputMillis,utcInputValue} from "./reportingUtc";
type Query=CurrencyReport["query"];
type Flow={id:string;account:string;currency:string;amount:string;converted:string|null;at_ms:number;source:string;fixed_external:boolean|null;proof:string|null};
export type ActivityCashSourceTarget={fileId:string;rawSha256:string;sourceLine:number};
export type ReturnSources={opening:CurrencyReport;closing:CurrencyReport;flows:Flow[];issues:string[];fingerprint:string;income_classifications?:Record<string,"payment_in_lieu">};
type FeeTax={currency:string;principal:string;fee:string;tax:string;evidence:string};
type Kind={kind:"external"|"unknown"|"settlement"}|{kind:"within";category:"interest"|"dividend"|"fee"|"tax";source_ref:string;not_transfer_confirmed:boolean}|{kind:"pair";other:string;zero_fees_confirmed:boolean;fee_tax?:FeeTax|null;fee_tax_draft?:FeeTax|null};
type Choice={id:string;kind:Kind;reason:string};
type Point={flow_id:string;before:string;after:string;evidence:string};
type Status={status:string;reason?:string;rate?:string;numerator?:string;denominator?:string;interval?:{lower:string;upper:string};root?:{lower:string;upper:string};roots?:{lower:string;upper:string}[];rates?:string[]};
export type ReturnReport={draft:{query:{summary:Query;from_ms:number};choices:Choice[];points:Point[];reviewed:boolean;approximate_requested:boolean;reason:string};sources:ReturnSources;result:{version:string;money_pnl:string|null;external_total:string|null;twr:Status;xirr:{status:Status;algorithm:string;day_basis:string};approximate:{status:Status;algorithm:string;absolute_rate_error_budget:string}|null;issues:string[]};fee_tax_proofs?:{debit_id:string;credit_id:string;fee_tax_legs:{currency:string;debit_principal:string;credit_principal:string;debit_fee:string;debit_tax:string;debit_fee_tax:string};fee_tax_reporting_fx:{amount:string|null;rate:string|null;status:string;observation_ids:string[];context_ids:string[];request:{base:string;quote:string;at_ms:number}}}[];fingerprint:string};
export type ReturnPreview={id:string;owner?:string;prepared_ms:number;report:ReturnReport;period_source_refs?:string[]};
function previewSourceRefs(preview:ReturnPreview):string[]{
 if(!['fund_entitlements_v4','fund_session_instant_v5'].includes(preview.report.draft.query.summary.valuation_policy??''))return coverageSourceRefs(preview.report.sources);
 const refs=preview.period_source_refs;
 if(!Array.isArray(refs)||!refs.length||refs.some(v=>typeof v!=='string'||!v)||new Set(refs).size!==refs.length||JSON.stringify([...refs].sort())!==JSON.stringify(refs))throw Error('独立权益预览缺少同源完整来源声明，请重新预览');
 return refs;
}
export type ReturnFrozen={id:string;owner?:string;created_ms:number;report:ReturnReport;period_coverage?:PeriodCoverage};
function issue(reason:string){const [code,...refs]=reason.split(":");const labels:Record<string,string>={flow_valuation_missing:"缺少外部资金流前后完整范围估值",irregular_date_polynomial_degree_limit:"日期分布超出严格求解器当前支持范围",integer_capacity_limit:"严格求解超出当前数值容量",evaluation_limit:"严格求解达到计算预算上限",isolation_iteration_limit:"严格求解未在限定步数内收敛",rate_or_boundary_iteration_limit:"严格求解未能确认利率区间",boundary_valuation_missing:"缺少完整期初或期末估值",opening_scope_value_incomplete:"期初范围估值不完整",closing_scope_value_incomplete:"期末范围估值不完整",term_deposit_cash_or_history_invalid:"定期存款引用的现金凭证已失效或存款记录不一致；本期收益不完整，请核对定存与现金冲正",source_incomplete:"来源仍有缺口",flow_boundary_incomplete:"存在未确定的现金流边界",external_flow_fx_missing:"外部现金流缺少所需汇率",transfer_pair_incomplete:"转账两腿尚未完整匹配",fee_tax_pair_unknown:"非零费税转账两腿未知，收益关闭",fee_tax_pair_incomplete:"非零费税转账两腿未互选或原币分解不一致，收益关闭",fee_tax_legs_invalid:"非零费税的借方原币本金、费用或税费无效，收益关闭",fee_tax_pair_invalid:"非零费税与既有借贷现金事实冲突，收益关闭",fee_tax_reporting_fx_unavailable:"非零费税缺少可冻结的报告币 FX 证明，收益关闭",fee_tax_fx_inputs_unavailable:"报告币 FX 来源不可读取，非零费税收益关闭",settlement_scope_boundary_mismatch:"现金流分类与结算范围证据矛盾",income_expense_source_unconfirmed:"收入或费税类型、来源及非转账声明未确认",nonpositive_start_or_negative_capital:"非正期初或负资本不在当前收益率支持范围",flow_valuation_mismatch:"流前后估值未满足资金流守恒",non_simple_root:"存在无法确认的重复根",decimal_amount_limit:"金额超出可精确计算范围",simultaneous_external_flow_order_unavailable:"同时发生的外部现金流顺序未完整确定"};return (labels[code]??"输入证据或数值条件尚不满足计算要求")+(refs.length?`（关联 ${refs.join(":")}）`:"")}
function status(s:Status){if(s.status==="certified")return `精确累计比率 ${s.numerator}/${s.denominator}，显示区间 [${s.interval?.lower}, ${s.interval?.upper}]`;if(s.status==="unique")return s.root?`认证年化区间 [${s.root.lower}, ${s.root.upper}]`:`近似年化比率 ${s.rate}`;if(s.status==="multiple_roots")return `多个根，不能选择单值：${JSON.stringify(s.roots??s.rates)}`;const names:Record<string,string>={not_available:"暂不可用",no_root_in_range:"指定利率范围内无根",undefined:"现金流无法定义收益率",numerically_uncertain:"数值结果不确定",limits_exceeded:"超过求解范围或预算"};return `${names[s.status]??"暂不可用"}${s.reason?`：${issue(s.reason)}`:""}`;}
export function FrozenReturnHome({frozen}:{frozen:ReturnFrozen}){const query=frozen.report.draft.query;return <section aria-label="首页历史冻结收益"><h3>历史冻结收益 · 不是当前收益</h3><p>资产范围 {query.summary.fund_scope?.id} · {query.summary.currency} · {new Date(query.from_ms).toISOString()} 至 {new Date(query.summary.at_ms).toISOString()} · 冻结 {new Date(frozen.created_ms).toISOString()}</p><p>TWR（累计）：{status(frozen.report.result.twr)}</p><p>XIRR（年化）：{status(frozen.report.result.xirr.status)}</p><small>仅回看当时确认的范围和来源；当前账本、行情或汇率变化后，须进入资产重新审阅与冻结。</small></section>}
function draftChoices(choices:Choice[]){return choices.map(c=>c.kind.kind!=="pair"?c:{...c,kind:serializePairForPreview(c.kind)})}
function incompleteFeeTax(choices:Choice[]){return choices.some(c=>c.kind.kind==="pair"&&c.kind.fee_tax_draft&&!feeTaxComplete(c.kind.fee_tax_draft))}
function flowProofLabel(proof:string){const deposit=/^term-deposit:([0-9a-f]{32}):(funding|settlement)$/.exec(proof);if(deposit)return `定期存款${deposit[2]==="funding"?"开户扣款":"结清回款"} · 存款 ID ${deposit[1]}`;const activity=/^activity-cash:([^:]+):([0-9a-f]{64}):([1-9][0-9]*)$/.exec(proof);if(activity)return `IBKR 活动报表存取款 · 归档 ${activity[1]} · 原文行 ${activity[3]} · SHA-256 ${activity[2]}`;return `关联凭证 ${proof}`}
function activityCashSourceTarget(proof:string|null):ActivityCashSourceTarget|null{const match=/^activity-cash:([^:]+):([0-9a-f]{64}):([1-9][0-9]*)$/.exec(proof??"");return match?{fileId:match[1],rawSha256:match[2],sourceLine:Number(match[3])}:null}
function scopeChoiceLabel(flow:Flow){return flow.proof?.startsWith("term-deposit:")?"确认定存凭证对应的范围判断":"确认结算对应的范围判断"}
function ReturnIncomeClassifications({sources}:{sources:ReturnSources}){
 const rows=sources.flows.filter(flow=>flow.proof?.startsWith("broker-economic:")||sources.income_classifications?.[flow.id]==="payment_in_lieu");
 if(!rows.length)return null;
 return <section aria-label="券商收入分类边界"><h4>券商收入分类边界</h4>{rows.map(flow=><p key={flow.id}>{flow.amount} {flow.currency} · {sources.income_classifications?.[flow.id]==="payment_in_lieu"?"PIL 补偿 · 非发行人普通分红；不认定税务或公司权益，不把负额自动关联为旧分红冲销。":"来源未提供可信收入分类；不按金额、描述或凭证文本猜测收入类别。"}</p>)}<small>分类由原来源读取层核验；金额沿原现金事实，收入及范围内现金流仍按原收益口径审阅。</small></section>;
}
const YEAR_MS=365*86400000;
function defaultFrom(at:number){return String(Math.max(0,at-YEAR_MS))}
function validFrom(value:string,to:number){const ms=Number(value);return value!==""&&Number.isSafeInteger(ms)&&ms>=0&&ms<to}
function sameSummaryQuery(expected:Query,actual:Query|undefined,atMs:number,knownMs:number){return !!actual&&actual.currency===expected.currency&&actual.at_ms===atMs&&actual.known_ms===knownMs&&actual.market_offset===expected.market_offset&&actual.market_max_age===expected.market_max_age&&actual.fx_max_age===expected.fx_max_age&&actual.valuation_policy===expected.valuation_policy&&actual.fund_scope?.id===expected.fund_scope?.id&&actual.fund_scope?.nav_max_age_ms===expected.fund_scope?.nav_max_age_ms}
function matchesReturnSources(sources:ReturnSources,requested:{summary:Query;from_ms:number}){const knownMs=sources.closing?.query?.known_ms;return typeof knownMs==="number"&&Number.isSafeInteger(knownMs)&&knownMs>0&&(requested.summary.known_ms===0||knownMs===requested.summary.known_ms)&&sameSummaryQuery(requested.summary,sources.closing?.query,requested.summary.at_ms,knownMs)&&sameSummaryQuery(requested.summary,sources.opening?.query,requested.from_ms,knownMs)}
function sameDecimalInput(left:string,right:string){const normalize=(value:string)=>{const match=/^([+-]?)(\d+)(?:\.(\d+))?$/.exec(value);if(!match)return value;const whole=match[2].replace(/^0+(?=\d)/,"");const fraction=(match[3]??"").replace(/0+$/,"");return `${match[1]==="-"&&!(whole==="0"&&!fraction)?"-":""}${whole}${fraction?`.${fraction}`:""}`};return normalize(left)===normalize(right)}
function sameReviewChoice(expected:Choice,actual:Choice|undefined){if(!actual||expected.id!==actual.id||expected.reason!==actual.reason||expected.kind.kind!==actual.kind.kind)return false;const a=actual.kind,b=expected.kind;if(a.kind==="within"&&b.kind==="within")return a.category===b.category&&a.source_ref===b.source_ref&&a.not_transfer_confirmed===b.not_transfer_confirmed;if(a.kind==="pair"&&b.kind==="pair"){const af=a.fee_tax,bf=b.fee_tax;if(a.other!==b.other||a.zero_fees_confirmed!==b.zero_fees_confirmed||!!af!==!!bf)return false;return !af||!!bf&&af.currency===bf.currency&&sameDecimalInput(af.principal,bf.principal)&&sameDecimalInput(af.fee,bf.fee)&&sameDecimalInput(af.tax,bf.tax)&&af.evidence===bf.evidence}return true}
function matchesReturnDraft(actual:ReturnReport["draft"]|undefined,expected:ReturnReport["draft"]){return !!actual&&actual.query.from_ms===expected.query.from_ms&&sameSummaryQuery(expected.query.summary,actual.query.summary,expected.query.summary.at_ms,expected.query.summary.known_ms)&&actual.reviewed===expected.reviewed&&actual.approximate_requested===expected.approximate_requested&&actual.reason===expected.reason&&Array.isArray(actual.choices)&&actual.choices.length===expected.choices.length&&expected.choices.every((choice,index)=>sameReviewChoice(choice,actual.choices[index]))&&Array.isArray(actual.points)&&actual.points.length===expected.points.length&&expected.points.every((point,index)=>{const other=actual.points[index];return !!other&&point.flow_id===other.flow_id&&sameDecimalInput(point.before,other.before)&&sameDecimalInput(point.after,other.after)&&point.evidence===other.evidence})}
function PairInputs({flow,index,flows,kind,onChange}:{flow:Flow;index:number;flows:Flow[];kind:Extract<Kind,{kind:"pair"}>;onChange:(kind:Extract<Kind,{kind:"pair"}>)=>void}){const feeTax=kind.fee_tax_draft??null;const feeTaxCurrency=feeTaxInputCurrency(flow,flows,kind.other);const setFeeTax=(patch:Partial<FeeTax>)=>onChange({...kind,fee_tax_draft:{...feeTax!,...patch}});return <WorkspaceFormSection title="双边转账核对"><label>另一腿<select aria-label={`转账另一腿 ${index+1}`} value={kind.other} onChange={e=>onChange(updatePairCounterparty(kind,flow,flows,e.target.value))}><option value="">选择另一事件</option>{flows.filter(v=>v.id!==flow.id).map(v=><option key={v.id} value={v.id}>现金流 {flows.findIndex(item=>item.id===v.id)+1} · {v.amount} {v.currency}</option>)}</select></label><label><input type="checkbox" checked={kind.zero_fees_confirmed&&!feeTax} disabled={!!feeTax} onChange={e=>onChange({...kind,zero_fees_confirmed:e.target.checked})}/>确认同币种、同一业务点（含相同顺序）已结算且零费税；两腿均须互选</label><label><input aria-label={`填写非零转账费税 ${index+1}`} type="checkbox" checked={!!feeTax} onChange={e=>onChange({...kind,zero_fees_confirmed:false,fee_tax_draft:e.target.checked?{currency:feeTaxCurrency,principal:"",fee:"",tax:"",evidence:""}:null})}/>本次有非零费用或税费；仅同日已结算，跨币两腿须有业务点直接 FX，并填写相同借方原币事实</label>{feeTax&&<section aria-label={`非零转账费税 ${index+1}`}><p>只填写借方原币分解与直接 FX 来源；报告币成本、汇率、观察和上下文 ID 均由既有 FX 所有者在预览时冻结，不能手填。跨日、在途、缺/冲突 FX 或金额不符保持关闭。</p><WorkspaceFormSection title="借方原币分解">{([['currency',`借方原币种（当前 ${feeTaxCurrency}）`],['principal','借方原币本金'],['fee','借方费用'],['tax','借方税费'],['evidence','原币分解与直接 FX 来源']] as [keyof FeeTax,string][]).map(([key,label])=><label key={key}>{label}<input aria-label={`${label} ${index+1}`} value={feeTax[key]} onChange={e=>setFeeTax({[key]:e.target.value})}/></label>)}</WorkspaceFormSection>{!feeTaxComplete(feeTax)&&<p role="status">非零费用税费字段尚未完整；预览保持关闭。</p>}</section>}</WorkspaceFormSection>}
export function ReturnResult({report,frozen}:{report:ReturnReport;frozen?:boolean}){
 const r=report.result,q=report.draft.query;
 return <section className="return-result-read workspace-form-layout" aria-label={frozen?"冻结范围收益":"预览范围收益"}><h3>{frozen?"历史冻结":"本次预览"} · 区间金额盈亏：{r.money_pnl??"未完整"} {q.summary.currency}</h3>
  <WorkspaceRecordFields rows={[["期初",report.sources.opening.total??"未知"],["期末",report.sources.closing.total??"未知"],["外部净入金",r.external_total??"未知"],["时间加权收益率（累计）",returnRatePresentation(r.twr)],["资金加权收益率（年化）",returnRatePresentation(r.xirr.status)],["收益期间",`${new Date(q.from_ms).toISOString()} 至 ${new Date(q.summary.at_ms).toISOString()}`],["知识截止",new Date(q.summary.known_ms).toISOString()]]}/>
  <p>金额盈亏扣除外部净入金，不等于已实现/未实现盈亏拆分。价值与收入类别为本人审阅的来源声明，未获外部认证，不代表完整个人资产。</p><ReturnIncomeClassifications sources={report.sources}/>
  {report.fee_tax_proofs?.map(p=><article className="return-fee-read" key={p.debit_id}><h4>内部转账费用与税费</h4><WorkspaceRecordFields rows={[["原币本金",`${p.fee_tax_legs.credit_principal} ${p.fee_tax_legs.currency}`],["费用",p.fee_tax_legs.debit_fee],["税费",p.fee_tax_legs.debit_tax],["费税合计",`${p.fee_tax_legs.debit_fee_tax} ${p.fee_tax_legs.currency}`],["报告币成本",`${p.fee_tax_reporting_fx.amount??"未知"} ${q.summary.currency}`],["冻结汇率",p.fee_tax_reporting_fx.rate??"未知"]]}/><details><summary>转账费税与汇率来源</summary><WorkspaceRecordFields rows={[["借方事实",p.debit_id],["贷方事实",p.credit_id],["币种方向",`${p.fee_tax_reporting_fx.request.base} → ${p.fee_tax_reporting_fx.request.quote}`],["原始汇率状态",p.fee_tax_reporting_fx.status],["来源观测",p.fee_tax_reporting_fx.observation_ids.join("、")||"同币"],["来源上下文",p.fee_tax_reporting_fx.context_ids.join("、")||"同币"]]}/></details></article>)}
  {r.approximate&&<p>另列受控近似年化收益率：{returnRatePresentation(r.approximate.status)}。非数学认证。</p>}
  {r.issues.length>0&&<p role="status">{r.issues.map(issue).join(" / ")}</p>}
  <details><summary>收益算法与严格诊断</summary><p>TWR（累计）：{status(r.twr)}</p><p>XIRR（年化）：{status(r.xirr.status)}</p>{r.approximate&&<p>另列受控近似 XIRR：{status(r.approximate.status)} · 工程绝对误差预算 {r.approximate.absolute_rate_error_budget}，非数学认证。</p>}<small>收益率原始值为小数比率，0.1代表10%。ACT/365按UTC日期；严格诊断保留。</small></details>
  <SavedFoundationRecord label="完整收益范围与来源记录" record={report}/>
 </section>;
}

export function PortfolioReturnsPanel({query,readonly,revision,request,context,onFrozen,autoRead=false,onOpenActivityCashSource}:{query:Query;readonly:boolean;revision:number;request:(r:Record<string,unknown>)=>Promise<LedgerResponse>;context?:{from_ms:number;label:string};onFrozen?:(f:ReturnFrozen)=>void;autoRead?:boolean;onOpenActivityCashSource?:(target:ActivityCashSourceTarget)=>void}){
 const [from,setFrom]=useState(String(context?.from_ms??defaultFrom(query.at_ms))),[sources,setSources]=useState<ReturnSources|null>(null),[choices,setChoices]=useState<Choice[]>([]),[points,setPoints]=useState<Record<string,{before:string;after:string;evidence:string}>>({}),[reviewed,setReviewed]=useState(false),[approx,setApprox]=useState(false),[reason,setReason]=useState(""),[preview,setPreview]=useState<ReturnPreview|null>(null),[history,setHistory]=useState<ReturnFrozen[]>([]),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[message,setMessage]=useState("");
   const [historyLoaded,setHistoryLoaded]=useState(false),[historyNextOffset,setHistoryNextOffset]=useState<number|null>(null),[freezeUncertain,setFreezeUncertain]=useState<{fingerprint:string;preparedMs:number}|null>(null);
  const queue=useRef<Promise<unknown>>(Promise.resolve()),pending=useRef(0),generation=useRef(0);
 const queryKey=JSON.stringify(query);
 const [coverageDeclared,setCoverageDeclared]=useState(false),[coverageReason,setCoverageReason]=useState("");
 async function cancel(){const p=preview;setPreview(null);setConfirmed(false);setCoverageDeclared(false);setCoverageReason("");if(p)await run({action:"portfolio_return_finish",token:p.id,publish:false,confirmed:false})}
  useEffect(()=>{generation.current++;void cancel();setSources(null);setChoices([]);setPoints({});setReviewed(false);setReason("");setFrom(String(context?.from_ms??defaultFrom(query.at_ms)))},[queryKey,revision,readonly,context?.from_ms]);
  useEffect(()=>{if(autoRead){setHistory([]);setHistoryLoaded(false);setHistoryNextOffset(null);void run({action:"portfolio_return_history_page",offset:0})}},[autoRead,revision]);
  async function run(op:Record<string,unknown>){
    if(op.action==="portfolio_return_finish"&&op.publish===true&&coverageDeclared){
      const scope=preview?.report.sources.closing.fund_portfolio?.scope,q=preview?.report.draft.query;
      if(!preview||!scope||!q||preview.owner!==scope.owner||!coverageReason.trim()||new TextEncoder().encode(coverageReason).length>2048){setMessage("完整期间声明缺少本人身份、范围或理由，请核对。");return;}
      let sourceRefs:string[];try{sourceRefs=previewSourceRefs(preview)}catch(e){setMessage(String(e));return;}
      op={...op,period_coverage:{owner:preview.owner,scope_id:scope.id,source_fingerprint:preview.report.sources.fingerprint,from_ms:q.from_ms,to_ms:q.summary.at_ms,known_ms:q.summary.known_ms,declared_ms:Date.now(),complete_period_declared:true,source_refs:sourceRefs,evidence:coverageReason} satisfies PeriodCoverage};
    }
    const issuedGeneration=generation.current;
    pending.current++;
    setBusy(true);
    const task=queue.current.then(async()=>{
      const stale=()=>issuedGeneration!==generation.current;
      try{
        if(stale()&&!(op.action==="portfolio_return_finish"&&op.publish===false))return;
        if(!stale())setMessage("");
        const r=await request(op);
        if(stale()){
          if(r.portfolio_return_preview)await request({action:"portfolio_return_finish",token:r.portfolio_return_preview.id,publish:false,confirmed:false});
          if(r.portfolio_return_frozen&&op.action==="portfolio_return_finish"&&op.publish===true&&r.portfolio_return_frozen.report?.fingerprint===preview?.report?.fingerprint)onFrozen?.(r.portfolio_return_frozen);
          return r;
        }
        if(r.portfolio_return_sources){
          const s=r.portfolio_return_sources;
          if(op.action!=="portfolio_return_sources"||!matchesReturnSources(s,op.query as {summary:Query;from_ms:number})){
            throw new Error("收益来源回执与所选范围或期间不匹配，请重新读取。");
          }
          setSources(s);
          setChoices(s.flows.map(f=>({id:f.id,kind:{kind:"unknown"},reason:""})));
          setPoints({});
          setReviewed(false);
          setReason("");
          setPreview(null);
          setConfirmed(false);
        }
        else if(op.action==="portfolio_return_sources")throw new Error("收益来源未返回有效结果，请重新读取。");
        if(r.portfolio_return_preview){
          const p=r.portfolio_return_preview;
          const requested=op.draft as ReturnReport["draft"]|undefined;
          if(op.action!=="portfolio_return_prepare"||!requested||!sources||
            !matchesReturnDraft(p.report?.draft,requested)||
            p.report?.sources?.fingerprint!==sources.fingerprint){
            await request({action:"portfolio_return_finish",token:p.id,publish:false,confirmed:false}).catch(()=>undefined);
            throw new Error("收益预览回执与已审阅来源或范围不匹配，未开放冻结。");
          }
          setPreview(p);
          setConfirmed(false);
          setCoverageDeclared(false);setCoverageReason("");
        }
        else if(op.action==="portfolio_return_prepare")throw new Error("收益预览未返回有效结果，请重新审阅。");
        if(op.action==="portfolio_return_finish"&&op.publish===true&&(!r.portfolio_return_frozen||!preview||r.portfolio_return_frozen.report?.fingerprint!==preview.report?.fingerprint))throw new Error("收益冻结回执缺失或与本次预览不匹配");
        if(Array.isArray(r.portfolio_return_history)){const page=r.portfolio_return_history;const offset=op.action==="portfolio_return_history_page"?Number(op.offset):0;setHistory(offset===0?page:h=>[...h,...page]);setHistoryLoaded(true);setHistoryNextOffset(page.length===20?offset+20:null);if(op.action==="portfolio_return_history_page"&&freezeUncertain){const found=page.find(f=>f.report?.fingerprint===freezeUncertain.fingerprint&&f.created_ms>=freezeUncertain.preparedMs);if(found){setMessage(`已在当前身份收益历史核对到本次冻结 ${found.id}，请展开核对范围和来源。`);setFreezeUncertain(null)}else setMessage(page.length===20?"冻结结果尚不确定：本页未找到本次精确指纹；请读取更多历史，暂不重复提交。":"冻结结果尚不确定：已读完当前身份历史，未找到本次精确指纹；仍不能据此认定未写入，请稍后重读，暂不重复提交。")}}
        else if(op.action==="portfolio_return_history_page")throw new Error("收益历史未返回有效结果，请重新读取。");
        if(r.portfolio_return_frozen){
          setPreview(null);
          setConfirmed(false);
          setHistory(h=>[r.portfolio_return_frozen!,...h.filter(x=>x.id!==r.portfolio_return_frozen!.id)]);
          setMessage("已冻结范围、现金流审阅及各指标状态。");
          setFreezeUncertain(null);
          onFrozen?.(r.portfolio_return_frozen);
        }
        return r;
      }catch(e){
        if(!stale()){
          if(op.action==="portfolio_return_finish"&&op.publish===true){setFreezeUncertain({fingerprint:preview?.report?.fingerprint??"",preparedMs:preview?.prepared_ms??0});setMessage(`冻结结果尚不确定：${String(e)}。请先读取收益冻结历史并核对本次范围，勿直接重复提交。`)}
          else if(op.action==="portfolio_return_history_page"&&freezeUncertain)setMessage(`冻结结果尚不确定：历史读取失败（${String(e)}），请稍后重试，暂不重复提交。`);
          else setMessage(String(e));
          if(op.action==="portfolio_return_history_page"&&op.offset===0){setHistory([]);setHistoryLoaded(false);setHistoryNextOffset(null)}
          if(op.action==="portfolio_return_sources"){setSources(null);setChoices([]);setPoints({});setReviewed(false);setReason("")}
          setPreview(null);
          setConfirmed(false);
        }
      }finally{
        pending.current--;
        setBusy(pending.current>0);
      }
    });
    queue.current=task.then(()=>undefined,()=>undefined);
    return task;
  }
 function edit(n:number,patch:Partial<Choice>){void cancel();setChoices(v=>v.map((c,i)=>i===n?{...c,...patch}:c));setReviewed(false)}
 return <details className="returns-workspace workspace-form-layout" aria-label="范围收益分析" open={context||autoRead?true:undefined}><summary>范围收益与历史复盘</summary><p>{context?`${context.label}：范围、报告币和期间已由会议携带。`:"使用上方明确范围、报告币和期末时点。"}先核对完整现金流边界，再计算区间盈亏与TWR/XIRR；缺少流前后估值只影响TWR。</p>{historyLoaded&&<p role="status">已读取 {history.length} 条冻结收益历史（所有范围）。{history[0]&&`最近一次：TWR ${status(history[0].report.result.twr)}；XIRR ${status(history[0].report.result.xirr.status)}。`}</p>}
  {context?<p>会议期初（UTC）：{new Date(context.from_ms).toISOString()}，由会议期间锁定。</p>:<WorkspaceFormSection title="收益期间"><label>收益期初（UTC日期时间）<WorkspaceDateTimeField type="datetime-local" step="0.001" aria-label="收益期初 UTC 日期时间" value={utcInputValue(from)} disabled={busy} onChange={e=>{setFrom(utcInputMillis(e.target.value));setSources(null);setChoices([]);setPoints({});setReviewed(false);setReason("");void cancel()}}/></label></WorkspaceFormSection>}
 {!validFrom(from,query.at_ms)&&<p role="status">请选择早于期末的有效 UTC 期初日期时间。</p>}
 {sources&&<ReturnIncomeClassifications sources={sources}/>}
   <WorkspaceFormActions><button disabled={busy||!query.fund_scope||!validFrom(from,query.at_ms)} onClick={()=>void (async()=>{await cancel();await run({action:"portfolio_return_sources",query:{summary:query,from_ms:Number(from)}})})()}>读取范围收益来源</button></WorkspaceFormActions>{(!context||freezeUncertain)&&<WorkspaceFormActions><button disabled={busy} onClick={()=>void run({action:"portfolio_return_history_page",offset:0})}>读取收益冻结历史</button></WorkspaceFormActions>}{historyNextOffset!==null&&<WorkspaceFormActions><button type="button" disabled={busy} onClick={()=>void run({action:"portfolio_return_history_page",offset:historyNextOffset})}>读取更多收益冻结历史</button></WorkspaceFormActions>}
 {sources&&<><p>期初 {sources.opening.total??"未知"}，期末 {sources.closing.total??"未知"} {sources.closing.query.currency}；需审阅 {sources.flows.length} 笔现金流。未分类不会默认计为外部流。</p>{sources.issues.length>0&&<p role="status">{sources.issues.map(issue).join(" / ")}</p>}{sources.flows.map((f,n)=>{const c=choices[n];if(!c)return null;const selected=c.kind.kind==="within"?c.kind.category:c.kind.kind;return <fieldset className="return-flow-review" key={f.id} disabled={busy||readonly}><legend>现金流 {n+1} · {f.amount} {f.currency}</legend><p>{new Date(f.at_ms).toISOString()}</p>{f.proof&&<p>范围判断 {f.fixed_external===null?"待本人分类":f.fixed_external?"外部流":"内部流"}</p>}{onOpenActivityCashSource&&activityCashSourceTarget(f.proof)&&<WorkspaceFormActions><button type="button" onClick={()=>{const target=activityCashSourceTarget(f.proof);if(target)onOpenActivityCashSource(target)}}>打开此原归档行</button></WorkspaceFormActions>}<WorkspaceFormSection title="现金流分类与依据"><label>现金流类别<select aria-label={`现金流类别 ${n+1}`} value={selected} onChange={e=>{const v=e.target.value;edit(n,{kind:["interest","dividend","fee","tax"].includes(v)?{kind:"within",category:v as "interest",source_ref:"",not_transfer_confirmed:false}:v==="pair"?{kind:"pair",other:"",zero_fees_confirmed:false}:{kind:v as "unknown"}})}}><option value="unknown">未确定</option>{f.fixed_external!==null?<option value="settlement">{scopeChoiceLabel(f)}</option>:<><option value="external">范围外入金/出金</option><option value="pair">范围内双边转账</option><option value="interest">利息收入声明</option><option value="dividend">分红收入声明</option><option value="fee">费用声明</option><option value="tax">税款声明</option></>}</select></label><label>审阅依据<input aria-label={`现金流依据 ${n+1}`} value={c.reason} onChange={e=>edit(n,{reason:e.target.value})}/></label></WorkspaceFormSection>{c.kind.kind==="within"&&<><WorkspaceFormSection title="收入与费税来源"><label>收入/费税来源定位<input aria-label={`收入费税来源 ${n+1}`} value={c.kind.source_ref} onChange={e=>edit(n,{kind:{...(c.kind as Extract<Kind,{kind:"within"}>),source_ref:e.target.value}})}/></label><label><input type="checkbox" checked={c.kind.not_transfer_confirmed} onChange={e=>edit(n,{kind:{...(c.kind as Extract<Kind,{kind:"within"}>),not_transfer_confirmed:e.target.checked}})}/>我确认这是所选收入或费税，非账户转账；此为本人声明</label></WorkspaceFormSection></>}{c.kind.kind==="pair"&&<PairInputs flow={f} index={n} flows={sources.flows} kind={c.kind} onChange={kind=>edit(n,{kind})}/>}{(c.kind.kind==="external"||c.kind.kind==="settlement"&&f.fixed_external)&&<details><summary>可选：该外部流前后完整范围估值</summary><p>不是账户现金余额；须提供整个所选范围的独立来源值，不能用流后减入金猜流前。</p><WorkspaceFormSection title="完整范围估值来源">{(["before","after","evidence"] as const).map(k=><label key={k}>{{before:"流前总值",after:"流后总值",evidence:"估值来源定位"}[k]}<input aria-label={`${{before:"流前总值",after:"流后总值",evidence:"估值来源定位"}[k]} ${n+1}`} value={points[f.id]?.[k]??""} onChange={e=>{void cancel();setReviewed(false);setPoints(p=>({...p,[f.id]:{...(p[f.id]??{before:"",after:"",evidence:""}),[k]:e.target.value}}))}}/></label>)}</WorkspaceFormSection></details>}<details><summary>只读原始现金依据</summary><WorkspaceRecordFields rows={[["账户",f.account],["事件",f.id],["关联凭证",f.proof?flowProofLabel(f.proof):"未提供"]]}/><pre>{f.source}</pre></details></fieldset>})}
  {!readonly&&<><WorkspaceFormSection title="收益审阅"><label>收益审阅说明<input aria-label="收益审阅说明" disabled={busy} value={reason} onChange={e=>{void cancel();setReason(e.target.value);setReviewed(false)}}/></label></WorkspaceFormSection><label className="review-check"><input aria-label="确认收益口径" type="checkbox" disabled={busy} checked={reviewed} onChange={e=>{void cancel();setReviewed(e.target.checked)}}/>确认范围、起止与节点估值、现金流类别和费税口径；本人确认不代表外部认证</label><label><input type="checkbox" disabled={busy} checked={approx} onChange={e=>{void cancel();setApprox(e.target.checked)}}/>严格XIRR因容量限制不可用时，另查看有界近似结果（非认证）</label>{incompleteFeeTax(choices)&&<p role="status">非零转账费用税费尚未完整，或两腿尚未分别填写；预览保持关闭。</p>}<WorkspaceFormActions><button disabled={busy||!!freezeUncertain||!reviewed||!reason.trim()||incompleteFeeTax(choices)} onClick={()=>void run({action:"portfolio_return_prepare",draft:{query:{summary:sources.closing.query,from_ms:Number(from)},choices:draftChoices(choices),points:Object.entries(points).filter(([,p])=>p.before||p.after||p.evidence).map(([flow_id,p])=>({flow_id,...p})),reviewed,approximate_requested:approx,reason}})}>预览范围收益</button></WorkspaceFormActions></>}
 </>}{preview&&<><ReturnResult report={preview.report}/>{preview.report.sources.closing.fund_portfolio&&<section className="return-coverage-review" aria-label="本人完整期间覆盖审阅"><h4>完整期间覆盖 · 本人声明</h4><details><summary>声明绑定的范围与来源</summary><p>声明绑定本人 {preview.owner??"未知"}、范围 {preview.report.sources.closing.fund_portfolio.scope.id}、知识截止 {new Date(preview.report.draft.query.summary.known_ms).toISOString()}；实际来源 {(preview.period_source_refs??coverageSourceRefs(preview.report.sources)).join("、")}</p></details>{['fund_entitlements_v4','fund_session_instant_v5'].includes(preview.report.draft.query.summary.valuation_policy??'')&&!preview.period_source_refs&&<p role="status">独立权益完整来源未返回，请重新预览后声明。</p>}<label><input aria-label="声明完整期间覆盖" type="checkbox" disabled={busy||readonly||!preview.owner} checked={coverageDeclared} onChange={e=>setCoverageDeclared(e.target.checked)}/>本人已核对所选现金与基金的整个期间，没有遗漏申赎、再投、转移、费用税款及其他经济流</label><WorkspaceFormSection title="覆盖审阅理由"><label>覆盖审阅理由<textarea aria-label="完整期间覆盖理由" disabled={busy||readonly||!coverageDeclared} value={coverageReason} onChange={e=>setCoverageReason(e.target.value)}/></label></WorkspaceFormSection><small>可不声明并保存原收益冻结，因子保持 未知。声明是本人的完整性判断，不是外部机构认证；不能绕过已记录经济流、缺 NAV 或 FX。旧冻结不补声明。</small></section>}<label><input type="checkbox" aria-label="确认冻结收益" disabled={busy||readonly} checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>明确冻结本次收益、原币费用税费及系统冻结的报告币 FX 证明和不完整状态</label><WorkspaceFormActions><button disabled={busy||readonly||!confirmed||(coverageDeclared&&(!coverageReason.trim()||new TextEncoder().encode(coverageReason).length>2048))} onClick={()=>void run({action:"portfolio_return_finish",token:preview.id,publish:true,confirmed})}>冻结范围收益</button><button disabled={busy||readonly} onClick={()=>void cancel()}>取消收益预览</button></WorkspaceFormActions></>}{history.map(f=><details className="return-frozen-record" key={f.id}><summary>{new Date(f.created_ms).toISOString()} · {f.report.draft.query.summary.currency} · 已冻结收益</summary><details><summary>冻结标识</summary><p>{f.id}</p></details><ReturnResult report={f.report} frozen/><FrozenContribution key={f.id} source={f} request={request}/></details>)}<div className="return-feedback" aria-live="polite">{message&&<p role="status">{message.replace(/^Error:\s*/,"")}</p>}</div></details>
}

// Shared read-only presentation; no recomputation of frozen returns.
export {status as returnStatusText};
