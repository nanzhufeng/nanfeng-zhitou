import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {useContext,useRef,useState} from "react";
import {FundWorkspaceContext} from './FundAssetWorkspace';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import './fund-overlap-layout.css';
import {useJournalDraft} from "./JournalDraftState";
import {useFundReplacement} from "./FundDraftReplacement";
import {sameFundDraft,uniqueFundReceipt} from "./fundDraftReceipt";
import type {Account, LedgerResponse, Security} from "./Ledger";

type Coverage = "complete" | "partial" | "unknown";
type Quality = "confirmed" | "estimated" | "unknown";
type Evidence = {source:string;record_key:string;fingerprint:string;recorded_ms:number};
type Component = {instrument:string;nav_weight:string|null;nested_fund?:{catalog:string;fund:string}};
type Position = {instrument:string;shares:string|null;basket_weight:string|null};
type Disclosure = {id:string;catalog:string;fund_catalog?:string;fund:string;as_of_ms:number;published_ms:number;evidence:Evidence;coverage:Coverage;quality:Quality;components:Component[]};
type Direct = {id:string;owner:string;account:string;catalog:string;as_of_ms:number;evidence:Evidence;coverage:Coverage;quality:Quality;positions:Position[]};
type Issue = {kind:string;fund:string|null};
type Match = {instrument:string;fund_nav_weight:string|null;direct_shares:string|null;direct_basket_weight:string|null};
type Report = {version:string;request:{direct_snapshot_id:string;fund_catalog?:string;funds:string[];known_at_ms:number};direct_as_of_ms:number;common_disclosure_ms:number|null;status:"comparable"|"limited"|"unknown";issues:Issue[];funds:{fund:string;disclosure_ids:string[];as_of_ms:number;coverage:Coverage;quality:Quality;disclosed_known_weight:string;matched_known_weight:string;matches:Match[]}[];input_fingerprint:string};
type SummaryReference = {id:string;currency:string;at_ms:number;known_ms:number;fingerprint:string};
type FundReference = {catalog:string;fund:string;label:string;fund_code:string};
type ExposureValue = {version:string;overlap_input_fingerprint:string;currency:string;status:"comparable_estimate"|"limited_estimate"|"unknown";issues:{kind:string;instrument:string|null;fund:string|null}[];rows:{instrument:string;direct_value:string|null;funds:{fund:string;value:string|null}[];combined_value:string|null}[];input_fingerprint:string};
export type FundOverlapView = {disclosures:Disclosure[];directs:Direct[];reports:Report[];summaries:SummaryReference[];funds:FundReference[]};
type Prepared = {kind:"fact";value:{kind:"disclosure";fact:Disclosure}|{kind:"direct";fact:Direct}} | {kind:"report";value:Report};
export type FundOverlapPreview = {token:string;prepared_ms:number;prepared:Prepared};

// datetime-local is parsed as local wall time; do not seed it with UTC text.
const nowText = () => {const now=new Date();return new Date(now.getTime()-now.getTimezoneOffset()*60000).toISOString().slice(0,16);};
const lines = (text:string) => text.split(/\r?\n/).map(row=>row.trim()).filter(Boolean);
const statusName = (value:Report["status"]) => value === "comparable" ? "可比较" : value === "limited" ? "有限" : "未知";
const coverageName=(value:Coverage)=>value==="complete"?"完整":value==="partial"?"部分":"未知";
const qualityName=(value:Quality)=>value==="confirmed"?"本人确认来源":value==="estimated"?"估算来源":"来源质量未知";
const overlapIssueNames:Record<string,string>={missing_disclosure:"缺少基金披露",no_common_disclosure_date:"没有共同披露日期",direct_date_mismatch:"直接持仓截止日期不匹配",incomplete_components:"基金成分披露不完整",estimated_input:"包含估算来源",unknown_input:"包含未知来源",missing_component_weight:"缺少基金成分权重",nested_fund_component:"子基金成分尚未有可用披露",conflicting_disclosures:"基金披露相互冲突",incomplete_direct_holdings:"直接持仓快照不完整",conflicting_direct_holdings:"直接持仓快照相互冲突"};
const exposureIssueNames:Record<string,string>={unknown_overlap_inputs:"重叠输入未知，不能换算金额",limited_overlap_inputs:"重叠输入有限，金额仅为有限估算",missing_direct_basket_weight:"缺少直接持仓篮子权重",missing_fund_weight:"缺少基金成分权重"};
const overlapIssueName=(kind:string)=>overlapIssueNames[kind]??"限制原因未识别，须复核";
const exposureIssueName=(kind:string)=>exposureIssueNames[kind]??"金额限制原因未识别，须复核";

function ReportView({report,name,masked=false}:{report:Report;name:(id:string)=>string;masked?:boolean}) {
 const number=(value:string|null)=>masked?'••••':value??'未知';
 return <section className="fund-overlap-report" aria-label="披露重叠结果">
  <WorkspaceRecordFields rows={[
   ['比较状态',statusName(report.status)],['直接持仓截止',new Date(report.direct_as_of_ms).toLocaleString('zh-CN')],
   ['共同披露截止',report.common_disclosure_ms?new Date(report.common_disclosure_ms).toLocaleString('zh-CN'):'不可用'],
  ]}/>
  {report.issues.map((issue,index)=><p role="status" key={index}>限制：{overlapIssueName(issue.kind)}{issue.fund?` · ${name(issue.fund)}`:''}。请补齐或核对冻结来源后重新读取；有限或未知结果不代表没有重叠。</p>)}
  {report.funds.map(fund=><section className="fund-overlap-result-group" key={fund.fund}>
   <WorkspaceContentHeading level={3} title={name(fund.fund)}/>
   <WorkspaceRecordFields rows={[
    ['已披露已知权重',number(fund.disclosed_known_weight)],['匹配的已知基金权重',number(fund.matched_known_weight)],
    ['披露覆盖',coverageName(fund.coverage)],['来源质量',qualityName(fund.quality)],
   ]}/><p>未知权重不计入该数，不能当作完整资产重叠率。</p>
   {fund.matches.map(match=><section className="fund-overlap-match" key={match.instrument}><h4>{name(match.instrument)}</h4><WorkspaceRecordFields rows={[
    ['基金权重',number(match.fund_nav_weight)],['直接份额',number(match.direct_shares)],['直接篮子权重',number(match.direct_basket_weight)],
   ]}/></section>)}
   <details><WorkspaceDisclosureSummary>披露来源定位</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[
    ['基金标识',fund.fund],['披露记录',fund.disclosure_ids.join('、')||'未提供'],['披露截至',new Date(fund.as_of_ms).toLocaleString('zh-CN')],
   ]}/></details>
  </section>)}
  <details><WorkspaceDisclosureSummary>范围与计算口径</WorkspaceDisclosureSummary><p>只沿每层同日、完整、确认且无冲突的显式子基金映射有限递归，最多八层；循环、超深或资料不足保持有限/未知。不按当前价格换算金额，不代表实时总暴露。</p><WorkspaceRecordFields rows={[
   ['算法版本',report.version],['输入指纹',report.input_fingerprint],['直接快照',report.request.direct_snapshot_id],['知识截至',new Date(report.request.known_at_ms).toLocaleString('zh-CN')],
  ]}/></details>
 </section>;
}

function ExposureValueView({report,name,masked=false}:{report:ExposureValue;name:(id:string)=>string;masked?:boolean}) {
 const status=report.status==='comparable_estimate'?'可比较估算':report.status==='limited_estimate'?'有限估算':'金额未知';
 const amount=(value:string|null)=>`${masked?'••••':value??'未知'} ${report.currency}`;
 return <section className="fund-overlap-value" aria-label="本人基金重叠金额">
  <WorkspaceContentHeading title="重叠金额" description={`${status} · ${report.currency}`}/>
  {report.issues.map((issue,index)=><p role="status" key={index}>限制：{exposureIssueName(issue.kind)}{issue.instrument?` · ${name(issue.instrument)}`:''}{issue.fund?` · ${name(issue.fund)}`:''}。缺失金额不按零处理；请核对对应冻结总览、直接持仓或基金披露后重新读取。</p>)}
  {report.rows.map(row=><section className="fund-overlap-result-group" key={row.instrument}><WorkspaceContentHeading level={3} title={name(row.instrument)}/><WorkspaceRecordFields rows={[
   ['直接持仓金额',amount(row.direct_value)],...row.funds.map((fund,index)=>[`基金间接金额 ${index+1} · ${name(fund.fund)}`,amount(fund.value)] as const),['合计',amount(row.combined_value)],
  ]}/></section>)}
  <p>金额只来自所选冻结总览；直接持仓只计一次。金额复用已保存报告的有限深度显式穿透结果，不是实时或完整个人资产暴露。</p>
 </section>;
}

export function FundOverlapPanel({readonly,accounts,securities,request}:{readonly:boolean;accounts:Account[];securities:Security[];request:(operation:Record<string,unknown>)=>Promise<LedgerResponse>}) {
  const [view,setView] = useState<FundOverlapView|null>(null);
  const [preview,setPreview] = useState<FundOverlapPreview|null>(null);
  const [busy,setBusy] = useState(false), [confirmed,setConfirmed] = useState(false), [message,setMessage] = useState("");
  const [mode,setMode] = useState<"disclosure"|"direct">("disclosure"), [catalog,setCatalog] = useState(""), [fund,setFund] = useState(""), [fundCatalog,setFundCatalog] = useState(""), [account,setAccount] = useState("");
  const [asOf,setAsOf] = useState(nowText()), [published,setPublished] = useState(nowText()), [source,setSource] = useState(""), [recordKey,setRecordKey] = useState(""), [evidence,setEvidence] = useState("");
  const [coverage,setCoverage] = useState<Coverage>("complete"), [quality,setQuality] = useState<Quality>("confirmed"), [rows,setRows] = useState("");
  const [reportDirect,setReportDirect] = useState(""), [reportFundCatalog,setReportFundCatalog] = useState(""), [reportFunds,setReportFunds] = useState<string[]>([]);
  const [valueOverlap,setValueOverlap] = useState(""), [valueSummary,setValueSummary] = useState(""), [valueReport,setValueReport] = useState<ExposureValue|null>(null);
  const [uncertain,setUncertain]=useState(false);
  const initialDates=useRef({asOf,published});
  useJournalDraft(Boolean(uncertain||preview||confirmed||catalog||fund||fundCatalog||account||source||recordKey||evidence||rows||reportDirect||reportFundCatalog||reportFunds.length||mode!=="disclosure"||coverage!=="complete"||quality!=="confirmed"||asOf!==initialDates.current.asOf||published!==initialDates.current.published),uncertain);
  const replacement=useFundReplacement(Boolean(source||recordKey||evidence||rows||preview),uncertain);
  const catalogs = [...new Set(securities.map(item=>item.catalog))];
  const selectedCatalog = catalog || catalogs[0] || "";
  const name = (id:string) => securities.find(item=>item.instrument===id)?.name ?? view?.funds.find(item=>item.fund===id)?.label ?? id;
  const fundChoices = [
    ...(view?.funds ?? []),
    ...securities.filter(item=>item.kind==="etf").map(item=>({catalog:item.catalog,fund:item.instrument,label:item.name,fund_code:item.symbol})),
  ].filter((item,index,all)=>all.findIndex(candidate=>candidate.catalog===item.catalog&&candidate.fund===item.fund)===index);

  async function run(operation:Record<string,unknown>) {
    if(uncertain&&operation.action!=="fund_overlap_view"){setMessage("保存结果未确定，请先核对原预览。");return null}
    setBusy(true); setMessage("");
    try {
      const result = await request(operation);
      const overlap = result as LedgerResponse & {fund_overlap_view?:FundOverlapView;fund_overlap_preview?:FundOverlapPreview;fund_overlap_value?:ExposureValue};
      if(operation.action==='fund_overlap_view'&&!overlap.fund_overlap_view)throw new Error('未取得披露与历史报告，保留上次读取结果；请重新读取。');
      if(operation.action==='fund_overlap_value'&&!overlap.fund_overlap_value)throw new Error('未取得重叠金额，保留上次读取结果；请重新读取。');
      if((operation.action==='fund_overlap_fact_prepare'||operation.action==='fund_overlap_report_prepare')&&!overlap.fund_overlap_preview)throw new Error('未取得保存前预览，未确认保存；请重新预览。');
      if (overlap.fund_overlap_view) setView(overlap.fund_overlap_view);
      if (overlap.fund_overlap_preview) { setPreview(overlap.fund_overlap_preview); setConfirmed(false); }
      if (overlap.fund_overlap_value) setValueReport(overlap.fund_overlap_value);
      if (operation.action === "fund_overlap_finish") {
       if(operation.publish){const read=await request({action:"fund_overlap_view"}) as LedgerResponse&{fund_overlap_view?:FundOverlapView};if(!preview||!read.fund_overlap_view||!saved(read.fund_overlap_view,preview))throw new Error("正常重读未确认唯一且内容一致的原预览");setView(read.fund_overlap_view);clearSaved(preview)}
       setPreview(null);setConfirmed(false);setMessage(operation.publish?"基金披露或重叠报告已保存并核对；未改变现金、成交或基金份额。":"已取消，未保存。")
      }
      return overlap;
    } catch (error) { if(operation.action==="fund_overlap_finish"&&operation.publish)setUncertain(true);setMessage(error instanceof Error?error.message:String(error));return null; }
    finally { setBusy(false); }
  }

  function saved(history:FundOverlapView,p:FundOverlapPreview){
   if(p.prepared.kind==="report"){const value=p.prepared.value;const row=uniqueFundReceipt(history.reports,r=>r.input_fingerprint===value.input_fingerprint);return Boolean(row&&sameFundDraft(row,value))}
   const value=p.prepared.value;const rows=value.kind==="disclosure"?history.disclosures:history.directs;
   const row=uniqueFundReceipt(rows as (Disclosure|Direct)[],r=>r.id===value.fact.id);return Boolean(row&&sameFundDraft(row,value.fact));
  }
  function clearSaved(p:FundOverlapPreview){
   if(p.prepared.kind==="report"){setReportDirect("");setReportFundCatalog("");setReportFunds([])}
   else {setCatalog("");setFund("");setFundCatalog("");setAccount("");setSource("");setRecordKey("");setEvidence("");setRows("");setCoverage("complete");setQuality("confirmed");setMode("disclosure");setAsOf(initialDates.current.asOf);setPublished(initialDates.current.published)}
  }
  async function recover(){if(!preview)return;const r=await run({action:"fund_overlap_view"});if(!r?.fund_overlap_view)return;
   if(saved(r.fund_overlap_view,preview)){clearSaved(preview);setPreview(null);setConfirmed(false);setUncertain(false);setMessage("正常重读已核实原预览，未重复保存。")}
   else {const p=preview.prepared;const exists=p.kind==="report"?r.fund_overlap_view.reports.some(x=>x.input_fingerprint===p.value.input_fingerprint):[...r.fund_overlap_view.disclosures,...r.fund_overlap_view.directs].some(x=>x.id===p.value.fact.id);
    if(exists)setMessage("同一来源标识内容或唯一性不一致，仍保持锁定。");else {setUncertain(false);setPreview(null);setConfirmed(false);setMessage("正常重读未找到原预览，输入保留，请重新预览并审阅。")}
   }
  }

  function prepareFact() {
    const at = Date.parse(asOf), publishedAt = Date.parse(published);
    const base = {catalog:selectedCatalog,as_of_ms:at,source,record_key:recordKey,evidence,coverage,quality};
    if (mode === "disclosure") {
      const components = lines(rows).map(line=>{const [instrument,weight,nestedCatalog,nestedFund] = line.split(",").map(value=>value.trim()); const nested_fund=nestedCatalog||nestedFund?{catalog:nestedCatalog||"",fund:nestedFund||""}:undefined; return {instrument,nav_weight:weight||null,...(nested_fund?{nested_fund}:{})};}).sort((a,b)=>a.instrument.localeCompare(b.instrument));
      const fundIdentity = fundCatalog && fundCatalog !== selectedCatalog ? {fund_catalog:fundCatalog} : {};
      void run({action:"fund_overlap_fact_prepare",draft:{kind:"disclosure",draft:{...base,...fundIdentity,fund,published_ms:publishedAt,components}}});
    } else {
      const positions = lines(rows).map(line=>{const [instrument,shares,weight] = line.split(",").map(value=>value.trim()); return {instrument,shares:shares||null,basket_weight:weight||null};}).sort((a,b)=>a.instrument.localeCompare(b.instrument));
      void run({action:"fund_overlap_fact_prepare",draft:{kind:"direct",draft:{...base,account,positions}}});
    }
  }

  const preparedReport = preview?.prepared.kind === "report" ? preview.prepared.value : null;
  const selectedOverlap = view?.reports.find(report=>report.input_fingerprint===valueOverlap);
  const eligibleSummaries = (view?.summaries ?? []).filter(summary=>selectedOverlap&&summary.at_ms===selectedOverlap.direct_as_of_ms&&summary.known_ms>=selectedOverlap.request.known_at_ms);
  const workspace=useContext(FundWorkspaceContext),masked=workspace?.masked??false;
  const reading=useWorkspaceSourceReading<Report>({active:workspace?workspace.activeSection==='exposure':true,scope:JSON.stringify([accounts.map(a=>a.id),securities.map(s=>[s.catalog,s.instrument]),view?.reports.map(report=>report.input_fingerprint)])});
  return <details ref={reading.root} className="fund-overlap-workspace workspace-form-layout" aria-label="基金披露与直接持仓重叠">
    <WorkspaceDisclosureSummary>基金披露与直接持仓重叠</WorkspaceDisclosureSummary><div className="fund-overlap-controller" aria-busy={busy} hidden={Boolean(reading.reading)}>{replacement.notice}
    {uncertain&&<section className="fund-overlap-uncertain" role="alert"><p>原重叠预览保存结果未确定，核对前禁止再次提交。</p><WorkspaceFormActions><button type="button" disabled={busy} onClick={()=>void recover()}>核对原基金重叠预览</button></WorkspaceFormActions></section>}
    <details className="fund-overlap-basis"><WorkspaceDisclosureSummary>范围与计算口径</WorkspaceDisclosureSummary><p>基金身份绑定本人基金账本，成分与直接持仓只比较同一本地证券目录中的精确证券ID；不按名称、代码、发行人、ADR或A/H股猜测合并。基金/ETF 成分只有显式映射到同日、完整确认且无冲突的子基金披露时才沿每层继续读取，最多八层；循环、超深或资料不足保持有限/未知，也不表示实时完整资产暴露。</p></details>
    <WorkspaceFormActions><button disabled={busy} onClick={()=>void run({action:"fund_overlap_view"})}>读取披露、直接持仓与历史报告</button></WorkspaceFormActions>
    {busy&&<p role="status">正在读取或核对，请稍候。</p>}
    {message&&<p role="status">{message}</p>}
    {readonly && <p>只读工作区：可读取已有披露与报告，不能新增来源或保存报告。</p>}
    {!readonly && <>
      <fieldset className="fund-overlap-fieldset" disabled={busy||uncertain||Boolean(preview)}><legend>记录披露或持仓</legend><WorkspaceFormSection title="记录披露或持仓">
        <label>事实类型<select aria-label="基金重叠事实类型" value={mode} onChange={event=>{const value=event.target.value;replacement.replace(()=>{setSource("");setRecordKey("");setEvidence("");setRows("");setMode(value as typeof mode);setPreview(null);})}}><option value="disclosure">基金成分披露</option><option value="direct">本人直接持仓快照</option></select></label>
        <label>成分证券目录<select aria-label="基金重叠证券目录" value={selectedCatalog} onChange={event=>{const value=event.target.value;replacement.replace(()=>{setSource("");setRecordKey("");setEvidence("");setRows("");setCatalog(value);setPreview(null);})}}>{catalogs.map(value=><option key={value} value={value}>{value}</option>)}</select></label>
        {mode === "disclosure" ? <label>本人基金身份<select aria-label="基金重叠基金身份" value={fundCatalog&&fund?`${fundCatalog}|${fund}`:""} onChange={event=>{const selected=fundChoices.find(item=>`${item.catalog}|${item.fund}`===event.target.value);setFund(selected?.fund??"");setFundCatalog(selected?.catalog??"");setPreview(null);}}><option value="">请先读取并选择本人基金账本身份</option>{fundChoices.map(item=><option key={`${item.catalog}|${item.fund}`} value={`${item.catalog}|${item.fund}`}>{item.label} · {item.fund_code} · {item.fund}</option>)}</select></label> : <label>直接持仓账户<select aria-label="基金重叠直接持仓账户" value={account} onChange={event=>{const value=event.target.value;replacement.replace(()=>{setSource("");setRecordKey("");setEvidence("");setRows("");setAccount(value);setPreview(null);})}}><option value="">请选择本人账户</option>{accounts.map(item=><option key={item.id} value={item.id}>{item.label} · {item.id}</option>)}</select></label>}
        <label>持仓截止<WorkspaceDateTimeField type="datetime-local" aria-label="基金重叠持仓截止" value={asOf} onChange={event=>{setAsOf(event.target.value);setPreview(null);}}/></label>
        {mode === "disclosure" && <label>公开披露时间<WorkspaceDateTimeField type="datetime-local" aria-label="基金重叠公开披露时间" value={published} onChange={event=>{setPublished(event.target.value);setPreview(null);}}/></label>}
        <label>覆盖范围<select aria-label="基金重叠覆盖范围" value={coverage} onChange={event=>{setCoverage(event.target.value as Coverage);setPreview(null);}}><option value="complete">完整</option><option value="partial">部分</option><option value="unknown">未知</option></select></label>
        <label>来源质量<select aria-label="基金重叠来源质量" value={quality} onChange={event=>{setQuality(event.target.value as Quality);setPreview(null);}}><option value="confirmed">本人确认来源</option><option value="estimated">估算</option><option value="unknown">未知</option></select></label>
        <label>来源名称<input aria-label="基金重叠来源名称" value={source} onChange={event=>{setSource(event.target.value);setPreview(null);}}/></label>
        <label>来源记录编号<input aria-label="基金重叠来源记录编号" value={recordKey} onChange={event=>{setRecordKey(event.target.value);setPreview(null);}}/></label>
        <label className="fund-overlap-wide-field">证据摘要<textarea aria-label="基金重叠证据摘要" value={evidence} onChange={event=>{setEvidence(event.target.value);setPreview(null);}}/></label>
        <details><WorkspaceDisclosureSummary>证券身份参考</WorkspaceDisclosureSummary>{securities.filter(item=>item.catalog===selectedCatalog).map(item=><p key={item.instrument}>{item.name} · {item.symbol}<br/><small>{item.instrument}</small></p>)}</details>
        <label className="fund-overlap-wide-field">{mode === "disclosure" ? "成分行：证券ID,净资产权重[,子基金目录,子基金ID]" : "直接持仓行：证券ID,份额,篮子权重"}<textarea aria-label="基金重叠成分或持仓行" value={rows} onChange={event=>{setRows(event.target.value);setPreview(null);}} placeholder={mode==="disclosure"?"证券ID,0.4[,子基金目录,子基金ID]":"证券ID,10,0.5"}/></label>
        <small className="fund-overlap-input-help">每行一个精确证券ID；权重使用0至1的小数。基金/ETF 成分可选附加子基金目录和子基金ID，两个字段必须同时填写；每层仅在同日完整确认且无冲突时继续读取，最多八层。完整覆盖且全部权重已知时必须精确合计1，不自动补差。</small>
        <WorkspaceFormActions><button disabled={!selectedCatalog||!source.trim()||!recordKey.trim()||!evidence.trim()||!rows.trim()||(mode==="disclosure"?!fund||!Number.isFinite(Date.parse(published)):!account)} onClick={prepareFact}>预览来源事实</button></WorkspaceFormActions>
      </WorkspaceFormSection></fieldset>
      {view && <fieldset className="fund-overlap-fieldset" disabled={busy||uncertain||Boolean(preview)}><legend>生成重叠报告</legend><WorkspaceFormSection title="生成重叠报告">
        <label>本人直接持仓快照<select aria-label="基金重叠直接快照" value={reportDirect} onChange={event=>{setReportDirect(event.target.value);setReportFundCatalog("");setReportFunds([]);setPreview(null);}}><option value="">请选择已确认快照</option>{view.directs.map(item=><option key={item.id} value={item.id}>{new Date(item.as_of_ms).toLocaleDateString("zh-CN")} · {item.id}</option>)}</select></label>
        {[...new Map(view.disclosures.filter(item=>(!reportDirect||item.catalog===view.directs.find(direct=>direct.id===reportDirect)?.catalog)&&(!reportFundCatalog||(item.fund_catalog??item.catalog)===reportFundCatalog)).map(item=>[`${item.fund_catalog??item.catalog}|${item.fund}`,item])).values()].map(item=>{const identityCatalog=item.fund_catalog??item.catalog;return <label key={`${identityCatalog}|${item.fund}`}><input type="checkbox" aria-label={`选择重叠基金 ${item.fund}`} checked={reportFunds.includes(item.fund)} onChange={event=>{if(event.target.checked){setReportFundCatalog(identityCatalog);setReportFunds([...reportFunds,item.fund].sort());}else{const remaining=reportFunds.filter(id=>id!==item.fund);setReportFunds(remaining);if(!remaining.length)setReportFundCatalog("");}}}/>{name(item.fund)} · {item.fund}</label>;})}
        <WorkspaceFormActions><button disabled={!reportDirect||!reportFunds.length} onClick={()=>{const fundIdentity=reportFundCatalog&&reportFundCatalog!==view.directs.find(item=>item.id===reportDirect)?.catalog?{fund_catalog:reportFundCatalog}:{};void run({action:"fund_overlap_report_prepare",request:{direct_snapshot_id:reportDirect,...fundIdentity,funds:reportFunds,known_at_ms:Date.now()}});}}>预览重叠报告</button></WorkspaceFormActions>
      </WorkspaceFormSection></fieldset>}
    </>}
    {view && view.reports.length>0 && <fieldset className="fund-overlap-fieldset" disabled={busy||uncertain||Boolean(preview)}><legend>读取重叠金额</legend><WorkspaceFormSection title="读取重叠金额"><label>已保存重叠报告<select aria-label="基金重叠金额报告" value={valueOverlap} onChange={event=>{setValueOverlap(event.target.value);setValueSummary("");setValueReport(null);}}><option value="">请选择报告</option>{view.reports.map(report=><option key={report.input_fingerprint} value={report.input_fingerprint}>{statusName(report.status)} · {report.common_disclosure_ms?new Date(report.common_disclosure_ms).toLocaleDateString("zh-CN"):"无共同日期"}</option>)}</select></label><label>同业务日冻结总览<select aria-label="基金重叠金额冻结总览" value={valueSummary} onChange={event=>{setValueSummary(event.target.value);setValueReport(null);}}><option value="">请选择已保存的冻结总览</option>{eligibleSummaries.map(summary=><option key={summary.id} value={summary.id}>{new Date(summary.at_ms).toLocaleString("zh-CN")} · {summary.currency} · {summary.id}</option>)}</select></label><WorkspaceFormActions><button disabled={!valueOverlap||!valueSummary} onClick={()=>void run({action:"fund_overlap_value",report_fingerprint:valueOverlap,summary_id:valueSummary})}>读取本人重叠金额</button></WorkspaceFormActions><small>只接受本人已冻结且同业务日、知识截止足够的基金资产总览；账户证券范围或基金换算金额不完整时拒绝。</small></WorkspaceFormSection></fieldset>}
    {valueReport && <ExposureValueView report={valueReport} name={name} masked={masked}/>}
    {preview && !readonly && <section className="fund-overlap-preview" aria-label="基金重叠预览"><WorkspaceContentHeading title="保存前复核"/>{preview.prepared.kind === "fact" ? <><WorkspaceRecordFields rows={[
 ['来源类型',preview.prepared.value.kind==='disclosure'?'基金成分披露':'本人直接持仓快照'],
 ['持仓截止',new Date(preview.prepared.value.fact.as_of_ms).toLocaleString('zh-CN')],
 ['披露覆盖',coverageName(preview.prepared.value.fact.coverage)],['来源质量',qualityName(preview.prepared.value.fact.quality)],
 ]}/><details><WorkspaceDisclosureSummary>来源定位与指纹</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[
 ['来源记录',preview.prepared.value.fact.id],['来源指纹',preview.prepared.value.fact.evidence.fingerprint],
 ]}/></details></> : preparedReport && <ReportView report={preparedReport} name={name} masked={masked}/>}<label><input type="checkbox" aria-label="确认基金重叠预览" checked={confirmed} onChange={event=>setConfirmed(event.target.checked)}/>我已核对证券身份、截止日期、覆盖质量和原始来源</label><WorkspaceFormActions><button disabled={busy||!confirmed} onClick={()=>void run({action:"fund_overlap_finish",token:preview.token,publish:true,confirmed})}>确认追加保存</button><button disabled={busy} onClick={()=>void run({action:"fund_overlap_finish",token:preview.token,publish:false,confirmed:false})}>取消预览</button></WorkspaceFormActions></section>}
    {view && <section className="fund-overlap-history" aria-label="基金重叠历史"><WorkspaceContentHeading title="历史报告" description={`基金披露 ${view.disclosures.length} · 直接持仓快照 ${view.directs.length} · 报告 ${view.reports.length}`}/><div className="fund-overlap-report-list">
     {!view.reports.length&&<p role="status">当前没有已保存的重叠报告。</p>}
     {view.reports.map(report=><button type="button" key={report.input_fingerprint} className="research-reading-record" onClick={event=>reading.open(report,event.currentTarget)}><WorkspaceIcon name="file"/><span><strong>{statusName(report.status)}</strong><small>披露截止 {report.common_disclosure_ms?new Date(report.common_disclosure_ms).toLocaleDateString('zh-CN'):'无共同日期'}</small></span><WorkspaceIcon name="arrow"/></button>)}
    </div></section>}


  </div>{reading.reading&&<section ref={reading.reader} className="fund-overlap-reader" aria-label="基金重叠报告阅读"><WorkspaceSectionHeading title="历史重叠报告" backLabel="返回底层暴露" onBack={reading.close}/><ReportView report={reading.reading} name={name} masked={masked}/></section>}</details>;
}
