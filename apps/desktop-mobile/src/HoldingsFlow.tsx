import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {NativeCsvSelection,isAndroidFinancialFiles} from "./NativeCsvSelection";
import {useEffect,useRef,useState} from "react";
import type {Account,Security,LedgerResponse} from "./Ledger";
import {sourceCutoffMillis} from "./reportingUtc";
import {sourceFileSha256} from "./sourceFileSha256";
type SourceRow={line:number;account:string;currency:string;asset_class:string;symbol:string;conid:string;report_date:string;quantity:string|null;cost:string|null;issues:string[]};
export type HoldingSource={id:string;name:string;raw_sha256:string;cutoff_ms:number;offset_minutes?:number;document:{version?:string;rows:SourceRow[];issues:string[]}};
export type HoldingSourceSummary={id:string;name:string;raw_sha256:string;cutoff_ms:number;offset_minutes:number;row_count:number;issue_count:number};
type SourcesResponse=LedgerResponse&{holding_sources?:HoldingSourceSummary[]|null};
type Comparison={status:string;derived:string|null;stated:string|null;difference:string|null;reason:string};
type HoldingCompareRequest={file_id:string;scopes:{source_account:string;account:string;complete:boolean}[];mappings:{line:number;listing:string|null}[];basis:string;cost_compatible:boolean;evidence:string};
export type HoldingReport={id:string;file:HoldingSource;request:HoldingCompareRequest;known_ms:number;status:string;issues:string[];rows:{source_line:number|null;source_account:string;account?:string|null;listing?:string|null;symbol:string;currency:string;presence:string;quantity:Comparison;cost:Comparison}[]};
const presence:Record<string,string>={both:"双方都有",source_only:"来源有、本地无",local_only:"本地有、来源无",unrecognized:"未识别或有错误"};
function sameHoldingSource(a:HoldingSource,b:Pick<HoldingSource,"id"|"raw_sha256"|"cutoff_ms">){return a.id===b.id&&a.raw_sha256===b.raw_sha256&&a.cutoff_ms===b.cutoff_ms;}
function sameHoldingCompareRequest(actual:HoldingCompareRequest|undefined,expected:HoldingCompareRequest){return !!actual&&actual.file_id===expected.file_id&&actual.basis===expected.basis&&actual.cost_compatible===expected.cost_compatible&&actual.evidence===expected.evidence&&Array.isArray(actual.scopes)&&actual.scopes.length===expected.scopes.length&&expected.scopes.every((scope,index)=>{const found=actual.scopes[index];return !!found&&found.source_account===scope.source_account&&found.account===scope.account&&found.complete===scope.complete})&&Array.isArray(actual.mappings)&&actual.mappings.length===expected.mappings.length&&expected.mappings.every((mapping,index)=>{const found=actual.mappings[index];return !!found&&found.line===mapping.line&&found.listing===mapping.listing})}
const holdingUtc=(ms:number)=>Number.isFinite(ms)?`${new Date(ms).toISOString().replace(/\.000Z$/," UTC").replace(/Z$/," UTC")}`:"未知";
function Report({report}:{report:HoldingReport}){return <section aria-label="持仓核对结果">
 <h3>持仓核对：{report.status}</h3><p>{report.file.name} · 来源截止 {holdingUtc(report.file.cutoff_ms)}</p>
 {report.issues.map((i,n)=><p key={n}>{i}</p>)}
 <div className="ledger-table"><table><thead><tr><th>来源账户/行</th><th>证券/原币</th><th>覆盖情况</th><th>数量：本地/来源/结果</th><th>成本：本地/来源/结果</th></tr></thead><tbody>{report.rows.map((r,n)=><tr key={n}>
 <td>{r.source_account} / {r.source_line??"缺行"}<small>本地账户：{r.account??"未识别"}</small></td>
 <td>{r.symbol} / {r.currency}<small>本地上市线：{r.listing??"未识别"}</small></td><td>{presence[r.presence]??r.presence}</td>
 <td>{r.quantity.derived??"—"} / {r.quantity.stated??"—"} / {r.quantity.status}<small>数量差额（本地−来源）：{r.quantity.difference??"未知"}</small><small>{r.quantity.reason}</small></td>
 <td>{r.cost.derived??"—"} / {r.cost.stated??"—"} / {r.cost.status}<small>成本差额（本地−来源）：{r.cost.difference??"未知"}</small><small>{r.cost.reason}</small></td>
 </tr>)}</tbody></table></div>
 <details><summary>本次核对范围与来源依据</summary><p>报告 {report.id} · 来源 {report.file.id}</p>
 <p>数量口径：{report.request.basis==="trade_date"?"成交口径（含未交收）":report.request.basis==="settled"?"仅已交收持仓":report.request.basis}</p>
 <p>{report.request.cost_compatible?"本人声明成本口径可比":"未声明成本口径可比"}</p>
 <p>来源截止：{holdingUtc(report.file.cutoff_ms)} · 原 UTC 偏移 {report.file.offset_minutes??"未知"} 分钟</p><p>本地已知时点：{holdingUtc(report.known_ms)}</p>
 {report.request.scopes.map((s,n)=><p key={n}>来源账户 {s.source_account} → 本地账户 {s.account} · {s.complete?"本人确认完整范围":"未确认完整范围"}</p>)}
 {report.request.mappings.map((m,n)=><p key={n}>第{m.line}行 → 本地上市线 {m.listing??"未识别"}</p>)}
 <p>本人依据：{report.request.evidence}</p><p>来源解析版本：{report.file.document.version??"未提供"}</p>
 {report.file.document.rows.map((r,n)=><div key={n}><p>原文第{r.line}行 · {r.account} · {r.symbol} / {r.currency} / {r.asset_class} · Conid {r.conid||"未提供"} · 报表日期 {r.report_date} · 来源数量 {r.quantity??"未知"} · 来源成本 {r.cost??"未知"}</p>{r.issues.map((issue,i)=><small key={i}>{issue}</small>)}</div>)}
 {report.file.document.issues.map((issue,i)=><p key={i}>{issue}</p>)}</details>
 <small>原文 SHA-256 {report.file.raw_sha256}；本次只保存核对报告，不补交易或修改持仓。</small>
 </section>}
export type ActivityHoldingTarget={fileId:string;rawSha256:string;name:string;revision:number};
export function HoldingsFlow({accounts,securities,readonly,request,requestedActivitySource}:{accounts:Account[];securities:Security[];readonly:boolean;request:(r:Record<string,unknown>)=>Promise<LedgerResponse>;requestedActivitySource?:ActivityHoldingTarget|null}){
const alive=useRef(true);useEffect(()=>{alive.current=true;return()=>{alive.current=false}},[]);const [busy,setBusy]=useState(false),[error,setError]=useState("");
const latestActivityTarget=useRef(requestedActivitySource);latestActivityTarget.current=requestedActivitySource;
const [source,setSource]=useState<HoldingSource|null>(null),[report,setReport]=useState<HoldingReport|null>(null),[history,setHistory]=useState<HoldingReport[]>([]),[historyNextOffset,setHistoryNextOffset]=useState<number|null>(null),[cutoff,setCutoff]=useState(""),[offset,setOffset]=useState(""),[basis,setBasis]=useState(""),[cost,setCost]=useState(false),[evidence,setEvidence]=useState("");
const [reportKey,setReportKey]=useState<string|null>(null);
const [uncertain,setUncertain]=useState<{source:HoldingSource;request:HoldingCompareRequest;startedMs:number;key:string}|null>(null);
const [archived,setArchived]=useState<HoldingSourceSummary[]>([]),[nextOffset,setNextOffset]=useState<number|null>(null);
const [pendingArchive,setPendingArchive]=useState<{rawSha256:string;cutoffMs:number;offsetMinutes:number}|null>(null);
const [pendingArchiveChecked,setPendingArchiveChecked]=useState(false);
 const [scopes,setScopes]=useState<Record<string,{account:string;complete:boolean}>>({}),[maps,setMaps]=useState<Record<string,string>>({});
 const [draftDirty,setDraftDirty]=useState(false),[pendingSource,setPendingSource]=useState<{kind:"saved";source:HoldingSourceSummary}|{kind:"upload";file:File;cutoff:string;offset:string}|null>(null);
const [confirmedMappings,setConfirmedMappings]=useState<Record<string,string>>({}),[mappingWarning,setMappingWarning]=useState("");
async function call(r:Record<string,unknown>){if(busy)return;setBusy(true);setError("");try{const result=await request(r);return alive.current?result:undefined}catch(e){if(alive.current)setError(String(e))}finally{if(alive.current)setBusy(false)}}
const groups=source?[...new Map(source.document.rows.map(r=>[r.account+"|"+r.currency,{account:r.account,currency:r.currency}])).entries()]:[];
const activitySource=source?.document.version==="ibkr-chinese-activity-positions-csv-v1";
useEffect(()=>{
 setConfirmedMappings({});setMappingWarning("");
 if(!source||source.document.version!=="ibkr-chinese-activity-positions-csv-v1")return;
 let current=true;
 const pairs=[...new Map(source.document.rows.map(row=>[`${row.account}|${row.currency}`,{source_account:row.account,currency:row.currency}])).values()];
 void Promise.all(pairs.map(async pair=>{
  const response=await request({action:"activity_cash_mapping",...pair}) as LedgerResponse&{activity_cash_mapping?:{source_account:string;currency:string;account:string|null}};
  const mapping=response.activity_cash_mapping;
  if(!mapping||mapping.source_account!==pair.source_account||mapping.currency!==pair.currency)throw Error("来源账户归属回执不匹配");
  return mapping;
 })).then(mappings=>{
  if(!current)return;
  const next:Record<string,string>={};
  for(const mapping of mappings){if(!mapping.account)continue;
   if(!accounts.some(account=>account.id===mapping.account&&account.currency===mapping.currency)){setMappingWarning("已确认的来源账户归属不在当前同币种账户中，请核对账本。");continue}
   next[`${mapping.source_account}|${mapping.currency}`]=mapping.account;
  }
  setConfirmedMappings(next);
  setScopes(previous=>{const updated={...previous};for(const [key,account] of Object.entries(next)){if(!updated[key]?.account)updated[key]={account,complete:updated[key]?.complete??false}}return updated});
 }).catch(()=>{if(current)setMappingWarning("暂未读到已确认的来源账户归属；可手动选择，提交时仍由账本核验。")});
 return()=>{current=false};
},[source?.id,source?.raw_sha256]);
 const comparisonKey=JSON.stringify({source:source&&[source.id,source.raw_sha256,source.cutoff_ms],scopes,maps,basis,cost,evidence});
 useEffect(()=>{setReport(null);setReportKey(null)},[comparisonKey]);
function openSource(next:HoldingSource){setSource(next);setReport(null);setScopes({});setMaps({});setBasis("");setEvidence("");setCost(false);setDraftDirty(false);setPendingSource(null)}
 function samePendingArchive(item:Pick<HoldingSourceSummary,"raw_sha256"|"cutoff_ms"|"offset_minutes">){return !!pendingArchive&&item.raw_sha256.toLowerCase()===pendingArchive.rawSha256&&item.cutoff_ms===pendingArchive.cutoffMs&&item.offset_minutes===pendingArchive.offsetMinutes}
 async function openArchivedSource(item:HoldingSourceSummary){const r=await call({action:"holding_source",id:item.id});if(r?.holding_source){if(!sameHoldingSource(r.holding_source,item)||r.holding_source.offset_minutes!==undefined&&r.holding_source.offset_minutes!==item.offset_minutes){setError("持仓来源回执与所选归档来源不匹配，未切换。");return}openSource(r.holding_source);if(samePendingArchive(item)){setPendingArchive(null);setPendingArchiveChecked(false)}}else if(r)setError("持仓来源缺少回执，未切换；请重新读取归档来源。")}
 function noteArchiveCandidates(items:HoldingSourceSummary[]){if(!pendingArchive)return;setError(items.some(samePendingArchive)?"已找到同一原文和截止时点的归档来源；请打开该来源继续核对，原上传请求是否新增记录仍不确定。":"持仓归档结果尚不确定：最近 20 条已归档来源未找到同一原文和截止时点；可读取更多或稍后重读，暂不重复上传。")}
 async function readArchivedSources(){const r=await call({action:"holding_sources",offset:0}) as SourcesResponse|undefined;if(!r){if(pendingArchive)setError("持仓归档结果尚不确定：来源目录读取失败，请稍后重读，暂不重复上传。");return}if(!Array.isArray(r.holding_sources)){setError("已归档持仓来源缺少有效目录，原来源未改变；请稍后重读。");return}setArchived(r.holding_sources);setNextOffset(r.holding_sources.length===20?20:null);setPendingArchiveChecked(true);noteArchiveCandidates(r.holding_sources)}
 async function readMoreArchivedSources(){if(nextOffset===null)return;const r=await call({action:"holding_sources",offset:nextOffset}) as SourcesResponse|undefined;if(!r){if(pendingArchive)setError("持仓归档结果尚不确定：来源目录读取失败，请稍后重读，暂不重复上传。");return}if(!Array.isArray(r.holding_sources)){setError("已归档持仓来源缺少有效目录；请稍后重读。");return}const values=[...archived,...r.holding_sources];setArchived(values);setNextOffset(r.holding_sources.length===20?nextOffset+20:null);setPendingArchiveChecked(true);noteArchiveCandidates(values)}
 async function archiveHoldingFile(file:File,input?:HTMLInputElement,localCutoff=cutoff,localOffset=offset){
  if(file.size>2*1024*1024){setError("持仓文件超过2MiB，原来源未改变；请选择较小的文件。");if(input)input.value="";return}
  const requestedOffset=Number(localOffset),requestedCutoff=sourceCutoffMillis(localCutoff,requestedOffset);
  if(requestedCutoff===null||localOffset===""){setError("请确认有效的来源当地截止时点与 UTC 偏移；未读取文件。");if(input)input.value="";return}
  setBusy(true);
  try{
  const bytes=await file.arrayBuffer();
  const raw=Array.from(new Uint8Array(bytes));
  const expectedSha256=await sourceFileSha256(bytes);
  if(!alive.current)return;
  const result=await call({action:"holding_archive",name:file.name,raw,cutoff_ms:requestedCutoff,offset_minutes:requestedOffset});
  if(result?.holding_source&&result.holding_source.name===file.name&&result.holding_source.cutoff_ms===requestedCutoff&&result.holding_source.offset_minutes===requestedOffset&&typeof result.holding_source.raw_sha256==="string"&&result.holding_source.raw_sha256.toLowerCase()===expectedSha256){openSource(result.holding_source);setPendingArchive(null);setPendingArchiveChecked(false)}
  else{setPendingArchive({rawSha256:expectedSha256,cutoffMs:requestedCutoff,offsetMinutes:requestedOffset});setPendingArchiveChecked(false);const reason=result?.holding_source&&result.holding_source.raw_sha256?.toLowerCase()!==expectedSha256?"原文哈希不匹配":"回执缺失或文件、截止时点、UTC 偏移不匹配";setError(`持仓归档结果尚不确定：${reason}。请读取已归档持仓来源核对，暂不重复上传。`);}
 }catch{if(alive.current)setError("读取持仓文件失败，原来源未改变；请重新选择该文件重试。")}
  finally{if(input)input.value="";if(alive.current)setBusy(false)}
}
async function archiveActivitySource(){
 if(!requestedActivitySource)return;
 const target=requestedActivitySource,requestedOffset=Number(offset),requestedCutoff=sourceCutoffMillis(cutoff,requestedOffset);
 if(offset===""||requestedCutoff===null){setError("请先确认有效的来源当地截止时点与 UTC 偏移；未归档持仓来源。");return}
 if(Object.keys(scopes).length||Object.keys(maps).length||basis||evidence.trim()){setError("当前持仓来源有未完成的映射草稿；请先完成核对或重新打开工作区，再切换归档来源。");return}
 const result=await call({action:"holding_archive_from_file",file_id:target.fileId,cutoff_ms:requestedCutoff,offset_minutes:requestedOffset});
  if(result?.holding_source){
   const latest=latestActivityTarget.current;
   if(!latest||latest.revision!==target.revision||latest.fileId!==target.fileId||latest.rawSha256!==target.rawSha256)return;
   if(result.holding_source.raw_sha256!==target.rawSha256||result.holding_source.name!==target.name||result.holding_source.cutoff_ms!==requestedCutoff||result.holding_source.offset_minutes!==requestedOffset){setError("持仓来源回执与所选活动报表、截止时点或 UTC 偏移不匹配，原来源未改变。");return}
   openSource(result.holding_source);
 }else if(result)setError("未取得活动报表持仓来源回执，原来源未改变。");
 }
  async function discardDraftAndSwitch(){if(!pendingSource||busy)return;const target=pendingSource;setPendingSource(null);if(target.kind==="saved")await openArchivedSource(target.source);else await archiveHoldingFile(target.file,undefined,target.cutoff,target.offset)}
   async function compareCurrentSource(){if(!source||uncertain)return;const requestedKey=comparisonKey;const comparisonRequest:HoldingCompareRequest={file_id:source.id,scopes:groups.filter(([key])=>scopes[key]?.account).map(([key,g])=>({source_account:g.account,...scopes[key]})),mappings:source.document.rows.map(r=>({line:r.line,listing:maps[r.line]||null})),basis,cost_compatible:!activitySource&&cost,evidence};const startedMs=Date.now();setReport(null);const r=await call({action:"holding_compare",request:comparisonRequest});if(r?.holding_report&&sameHoldingSource(r.holding_report.file,source)&&sameHoldingCompareRequest(r.holding_report.request,comparisonRequest)){setReport(r.holding_report);setReportKey(requestedKey);return}setUncertain({source,request:comparisonRequest,startedMs,key:requestedKey});setError("持仓核对结果尚不确定：回执缺失，或与本次来源、账户映射及口径不匹配。请读取已保存持仓对账，核实前不要重复提交同一草稿。")}
    async function readHistory(offset=0){const r=await call({action:"holding_reports_page",offset});if(!r){if(uncertain)setError("持仓核对结果尚不确定：历史读取失败，请稍后重读，暂不重复提交。");return}if(!Array.isArray(r.holding_reports)){setError("已保存持仓对账未返回有效历史；本次结果仍不确定，请稍后重读。");return}setHistory(offset===0?r.holding_reports:[...history,...r.holding_reports]);setHistoryNextOffset(r.holding_reports.length===20?offset+20:null);if(!uncertain)return;const found=r.holding_reports.find(item=>sameHoldingSource(item.file,uncertain.source)&&sameHoldingCompareRequest(item.request,uncertain.request)&&Number.isFinite(item.known_ms)&&item.known_ms>=uncertain.startedMs);if(found){setReport(found);setReportKey(uncertain.key);setUncertain(null);setError(`已在当前身份历史核对到本次持仓报告 ${found.id}；请展开核对来源与范围。`)}else setError(r.holding_reports.length===20?"持仓核对结果尚不确定：本页未找到本次精确核对；请读取更多历史，暂不重复提交。":"持仓核对结果尚不确定：已读完当前身份历史，未找到本次精确核对；仍不能据此认定未保存，请稍后重读，暂不重复提交。")}
   return <section className="holdings-flow-workspace workspace-form-layout"><h2>来源持仓只读对账</h2><button disabled={busy} onClick={()=>void readHistory()}>读取已保存持仓对账</button>{historyNextOffset!==null&&<button type="button" disabled={busy} onClick={()=>void readHistory(historyNextOffset)}>读取更多已保存持仓对账</button>}{uncertain&&<p role="status">上一次持仓核对结果尚不确定，切换来源或编辑草稿不会解除等待；请先读取已保存持仓对账核实。</p>}{pendingArchive&&<p role="status">上一次持仓 CSV 归档结果尚不确定，切换来源不会解除上传等待；请先核对已归档来源目录。</p>}
{!readonly&&<><p>支持 IBKR Open Positions Flex 汇总 CSV，以及 IBKR 中文活动报表中的未平仓持仓段。逐笔 LOT 和未知证券保留为未知；未声明全量的缺行不当作零。来源成本只有与本地算法/费税口径明确一致时才比较。</p>
  <button type="button" disabled={busy} onClick={()=>void readArchivedSources()}>读取已归档持仓来源</button>
  {archived.map(item=><div className="ledger-receipt" key={item.id}><span>{item.name} · {new Date(item.cutoff_ms).toLocaleString()} · {item.row_count} 行 · 解析问题 {item.issue_count}{samePendingArchive(item)&&" · 与本次上传原文和时点相同"}</span><button type="button" className="secondary" disabled={busy} onClick={()=>{if(source?.id===item.id&&source.raw_sha256===item.raw_sha256){if(samePendingArchive(item)){if(source.cutoff_ms===item.cutoff_ms&&source.offset_minutes===item.offset_minutes){setPendingArchive(null);setPendingArchiveChecked(false);setError("已核对当前打开的持仓来源与本次上传原文和时点相同，可继续审阅。")}else void openArchivedSource(item)}return}if(draftDirty)setPendingSource({kind:"saved",source:item});else void openArchivedSource(item)}}>继续核对 {item.name}</button></div>)}
  {nextOffset!==null&&<button type="button" disabled={busy} onClick={()=>void readMoreArchivedSources()}>读取更多已归档来源</button>}
  {pendingArchive&&pendingArchiveChecked&&nextOffset===null&&!archived.some(samePendingArchive)&&<button type="button" className="secondary" disabled={busy} onClick={()=>{setPendingArchive(null);setPendingArchiveChecked(false);setError("已读完当前身份的持仓来源目录，未找到同一原文和截止时点；已解除上传等待，请本人重新选择文件。")}}>已核对完整来源目录，重新允许上传</button>}
  <div className="ledger-form"><label>持仓来源当地截止时点<WorkspaceDateTimeField type="datetime-local" value={cutoff} onChange={e=>{setCutoff(e.target.value)}}/></label><label>持仓来源 UTC 偏移（分钟）<input type="number" min="-840" max="840" value={offset} onChange={e=>{setOffset(e.target.value)}}/></label>{!isAndroidFinancialFiles()&&<><label>选择持仓 CSV<input aria-label="选择持仓 CSV" type="file" accept=".csv" disabled={busy||!!pendingArchive||sourceCutoffMillis(cutoff,Number(offset))===null||offset===""} onChange={e=>{const file=e.target.files?.[0];if(!file)return;if(draftDirty){setPendingSource({kind:"upload",file,cutoff,offset});e.target.value=""}else void archiveHoldingFile(file,e.target)}}/></label></>}</div><p className="hint">截止时点按所填来源 UTC 偏移解释，不采用电脑所在时区；必须与报表 Period 的结束日期一致。</p>
 {isAndroidFinancialFiles()&&<NativeCsvSelection kind="holding" label="持仓 CSV" disabled={busy||!!pendingArchive||sourceCutoffMillis(cutoff,Number(offset))===null||offset===""} dirty={draftDirty} onSelected={async f=>{if(draftDirty)setPendingSource({kind:"upload",file:f,cutoff,offset});else await archiveHoldingFile(f)}}/>}
 {pendingSource&&<div className="ledger-receipt" role="alert"><p>当前持仓映射草稿尚未保存。切换到 {pendingSource.kind==="saved"?pendingSource.source.name:pendingSource.file.name} 会丢弃账户、证券映射和核对口径；已保存的历史报告仍保留。</p><button type="button" disabled={busy} onClick={()=>setPendingSource(null)}>继续审阅当前来源</button><button type="button" className="secondary" disabled={busy} onClick={()=>void discardDraftAndSwitch()}>丢弃草稿并切换来源</button></div>}
{requestedActivitySource&&<div className="ledger-receipt"><p>待核对已归档活动报表：{requestedActivitySource.name} · SHA-256 {requestedActivitySource.rawSha256}</p><button type="button" className="secondary" disabled={busy||offset===""||sourceCutoffMillis(cutoff,Number(offset))===null} onClick={()=>void archiveActivitySource()}>使用已归档活动报表</button><p className="hint">直接读取该身份内已归档原文，不需再次选择 CSV；只建立持仓来源，后续映射和只读核对仍需本人确认。</p></div>}
{source&&<><h3>{source.name}</h3><p className="hint">已归档来源 SHA-256 {source.raw_sha256} · 截止 {new Date(source.cutoff_ms).toLocaleString()}</p>{activitySource&&<p className="hint">中文活动报表仅比较本人映射后的报表数量与指定截止时点的账本数量；缺逐行合约编号，整体状态保持未知。报表成本口径未核实，不比较成本、不补交易或持仓。</p>}{mappingWarning&&<p role="alert">{mappingWarning}</p>}{source.document.issues.map((i,n)=><p role="alert" key={n}>{i}</p>)}{groups.map(([key,g])=><fieldset key={key}><legend>来源账户 {g.account} · {g.currency}</legend><label>对应本地账户<select aria-label={`持仓账户 ${g.currency}`} value={scopes[key]?.account??""} onChange={e=>{setDraftDirty(true);setScopes({...scopes,[key]:{account:e.target.value,complete:scopes[key]?.complete??false}})}}><option value="">未识别</option>{accounts.filter(a=>a.currency===g.currency).map(a=><option key={a.id} value={a.id}>{a.label}</option>)}</select></label>{confirmedMappings[key]&&<p role="status">已确认券商来源归属：{accounts.find(a=>a.id===confirmedMappings[key])?.label??confirmedMappings[key]}。归属来自已确认成交或现金；改选其他账户将被账本拒绝，完整范围仍须本人核对。</p>}<label><input type="checkbox" checked={scopes[key]?.complete??false} onChange={e=>{setDraftDirty(true);setScopes({...scopes,[key]:{account:scopes[key]?.account??"",complete:e.target.checked}})}}/>已核对该来源账户原币的完整持仓范围</label></fieldset>)}
{source.document.rows.map(r=><div key={r.line}><label>第{r.line}行 {r.symbol} / Conid {r.conid||"未提供"} / {r.currency} / {r.asset_class}<select aria-label={`持仓证券 ${r.line}`} value={maps[r.line]??""} onChange={e=>{setDraftDirty(true);setMaps({...maps,[r.line]:e.target.value})}}><option value="">未识别，保留Unknown</option>{securities.filter(s=>s.symbol===r.symbol&&s.currency===r.currency).map(s=><option value={s.listing} key={s.listing}>{s.name} · {s.venue} · {s.kind}</option>)}</select></label>{r.issues.map((i,n)=><small key={n}>{i}</small>)}</div>)}
  <label>来源数量口径<select aria-label="来源数量口径" value={basis} onChange={e=>{setDraftDirty(true);setBasis(e.target.value);setCost(false)}}><option value="">请确认</option><option value="settled">仅已交收持仓</option><option value="trade_date">成交口径（含未交收）</option></select></label><label><input type="checkbox" disabled={activitySource||basis!=="trade_date"} checked={!activitySource&&cost} onChange={e=>{setDraftDirty(true);setCost(e.target.checked)}}/>已核对来源成本与本地移动平均及费税口径一致</label><label>持仓映射与口径依据<input value={evidence} onChange={e=>{setDraftDirty(true);setEvidence(e.target.value)}}/></label><button disabled={busy||!!uncertain||reportKey===comparisonKey||!basis||!evidence.trim()||!Object.values(scopes).some(s=>s.account)} onClick={()=>void compareCurrentSource()}>只读核对持仓</button></>}
</>}{report&&reportKey===comparisonKey&&<Report report={report}/>}<div>{history.map(r=><details key={r.id}><summary>{r.file.name} · {r.status}</summary><Report report={r}/></details>)}</div>{busy&&<p>正在核对…</p>}{error&&<p role="alert">{error}</p>}</section>;
}
