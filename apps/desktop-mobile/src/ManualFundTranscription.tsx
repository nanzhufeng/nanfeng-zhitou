import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {useContext,useEffect,useRef,useState} from "react";
import {useJournalDraft} from "./JournalDraftState";
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceArchivedSourceReading} from './WorkspaceArchivedSourceReading';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import {FundWorkspaceContext} from './FundAssetWorkspace';
import './fund-manual-layout.css';
export type FundOriginalChoice={id:string;sha256:string;label:string;published_ms:number;collected_ms:number;format:string};
export type FundOriginalPage={rows:FundOriginalChoice[];next_offset:number|null};

function utcDay(value:string):number|null {
  if(!/^\d{4}-\d{2}-\d{2}$/.test(value))return null;
  const ms=Date.parse(`${value}T00:00:00.000Z`);
  return Number.isFinite(ms)&&new Date(ms).toISOString().slice(0,10)===value?ms:null;
}
const decimal=/^(?:0|[1-9]\d*)(?:\.\d+)?$/;

export function ManualFundTranscription({profileId,accountReference,enabled,busy,onArchive,onDirtyChange,onOriginals,onReadOriginal}:{profileId:string|null;accountReference?:string;enabled:boolean;busy:boolean;onArchive:(name:string,raw:number[])=>Promise<void|boolean>;onDirtyChange?:(dirty:boolean)=>void;onOriginals?:(offset:number)=>Promise<FundOriginalPage>;onReadOriginal?:(id:string)=>Promise<Record<string,unknown>>}){
  const [code,setCode]=useState(""),[currency,setCurrency]=useState("CNY"),[shares,setShares]=useState(""),[nav,setNav]=useState("");
  const [bookCost,setBookCost]=useState("");
  const [asOf,setAsOf]=useState(""),[navDate,setNavDate]=useState(""),[disclosure,setDisclosure]=useState("");
  const [source,setSource]=useState(""),[status,setStatus]=useState<"confirmed"|"estimated">("estimated");
  const [permission,setPermission]=useState(false),[reviewed,setReviewed]=useState(false),[error,setError]=useState("");
  const [linkOriginal,setLinkOriginal]=useState(false),[originalId,setOriginalId]=useState(""),[originalSha,setOriginalSha]=useState("");
  const [originals,setOriginals]=useState<FundOriginalChoice[]|null>(null),[original,setOriginal]=useState<Record<string,unknown>|null>(null),[reading,setReading]=useState(false);
  const [nextOffset,setNextOffset]=useState<number|null>(null);
  const workspace=useContext(FundWorkspaceContext);
  const sourceReading=useWorkspaceSourceReading<Record<string,unknown>>({active:!workspace||workspace.activeSection==='reconciliation',scope:JSON.stringify([profileId,accountReference])});
  const generation=useRef(0);
  useEffect(()=>{generation.current++;setOriginals(null);setNextOffset(null);setOriginal(null);setOriginalId('');setOriginalSha('');setReading(false);return()=>{generation.current++}},[profileId,accountReference]);
  async function readOriginals(offset=0){const ticket=++generation.current;setReading(true);setError('');if(offset===0){setReviewed(false);setOriginal(null);setOriginalId('');setOriginalSha('');setOriginals(null);setNextOffset(null)}try{if(!onOriginals)throw Error('当前入口缺少原件读取能力');const page=await onOriginals(offset);if(ticket===generation.current){setOriginals(old=>[...(offset===0?[]:old??[]),...page.rows.filter(row=>offset===0||!old?.some(o=>o.id===row.id))]);setNextOffset(page.next_offset)}}catch(e){if(ticket===generation.current)setError(String(e))}finally{if(ticket===generation.current)setReading(false)}}
  async function chooseOriginal(id:string){const ticket=++generation.current;setOriginalId('');setOriginalSha('');setOriginal(null);setReviewed(false);setError('');if(!id)return;setReading(true);try{const row=originals?.find(o=>o.id===id);if(!row||!onReadOriginal)throw Error('请重新读取原件清单');const o=await onReadOriginal(id);if(ticket!==generation.current)return;if(o.id!==row.id||o.document_sha256!==row.sha256)throw Error('原件回读与所选来源不一致');setOriginalId(row.id);setOriginalSha(row.sha256);setOriginal(o)}catch(e){if(ticket===generation.current)setError(String(e))}finally{if(ticket===generation.current)setReading(false)}}
  const dirty=Boolean(code||shares||nav||bookCost||asOf||navDate||disclosure||source||currency!=="CNY"||status!=="estimated"||permission||reviewed||linkOriginal||originalId||originalSha);
  useEffect(()=>setReviewed(false),[code,currency,shares,nav,bookCost,asOf,navDate,disclosure,source,status,linkOriginal,originalId,originalSha,profileId,accountReference]);
  useJournalDraft(dirty);
  useEffect(()=>{onDirtyChange?.(dirty);return()=>onDirtyChange?.(false)},[dirty,onDirtyChange]);
  async function archive(){
    setError("");
    const at=utcDay(asOf),navAt=utcDay(navDate),published=utcDay(disclosure);
    if(!profileId||!enabled||!permission||!reviewed){setError("请先选择并启用已授权的基金账户，核对原件并确认本地使用权限。");return}
    if(!/^[A-Za-z0-9_-]{1,32}$/.test(code.trim())||!/^[A-Z]{3}$/.test(currency)||!decimal.test(shares.trim())||!decimal.test(nav.trim())||!source.trim()||source.trim().length>200){setError("请核对基金标识、币种、非负数值和不超过200字的原件来源描述。");return}
    if(at===null||navAt===null||published===null||navAt>at||at>published||published>Date.now()){setError("净值日期、份额截止和披露日期必须是有效 UTC 日期，且依次不晚于今天。");return}
    if(linkOriginal&&(!accountReference||!original||!originalId.trim()||!/^[a-f0-9]{64}$/.test(originalSha.trim()))){setError("请读取并查阅已归档原件，并使用当前独立基金账户。");return}
    if(bookCost.trim()&&!decimal.test(bookCost.trim())){setError("剩余账面成本须为原币非负十进制；口径不明确请留空。");return}
    const wire={version:bookCost.trim()?4:linkOriginal?3:2,source_method:"manual_transcription",fund_code:code.trim(),currency,scope:"single_fund_position",shares:shares.trim(),nav:nav.trim(),as_of_ms:at,nav_date_ms:navAt,disclosure_date_ms:published,status,source:`本人抄录：${source.trim()}`,...(bookCost.trim()?{book_cost:bookCost.trim(),cost_basis:"remaining_book_cost"}:{}),...(linkOriginal?{original_reference:{original_id:originalId.trim(),original_sha256:originalSha.trim(),account_reference:accountReference,locator:source.trim(),reviewed:true}}:{})};
    const raw=Array.from(new TextEncoder().encode(JSON.stringify(wire)));
    if(raw.length>16384){setError("抄录资料超过16KiB，无法归档。");return}
    const saved=await onArchive(`manual-${wire.fund_code}-${asOf}.json`,raw);
    if(saved===true){setCode("");setCurrency("CNY");setShares("");setNav("");setBookCost("");setAsOf("");setNavDate("");setDisclosure("");setSource("");setStatus("estimated");setPermission(false);setReviewed(false);setLinkOriginal(false);setOriginalId("");setOriginalSha("");setOriginal(null)}
  }
  return <details ref={sourceReading.root} className="fund-manual-workspace workspace-form-layout" onToggle={e=>{if(e.target===e.currentTarget&&!e.currentTarget.open)sourceReading.drop()}} aria-label="手工抄录基金对账单"><summary>从对账单手工抄录基金份额与净值</summary><div className="fund-manual-controller" hidden={sourceReading.reading!==null}>
    <p>保存本人抄录，可关联资产中的基金账户原件或旧研究入口已归档的本地对账单。未关联时请保留原件；关联核验字节、身份与精确账户，不证明官方真实性或抄录准确。归档后仍须单独确认，不能自动生成申购、赎回或现金。</p>
    {!enabled&&<p role="status">当前账户未启用手工抄录。请先选择独立基金账户并重新确认本地配置；历史资料不自动改归属。</p>}
    <WorkspaceFormSection title="基金与数值"><label>基金代码或本地标识<input aria-label="抄录基金标识" value={code} disabled={busy} onChange={e=>setCode(e.target.value.toUpperCase())}/></label>
    <label>币种<input aria-label="抄录基金币种" value={currency} disabled={busy} onChange={e=>setCurrency(e.target.value.toUpperCase())}/></label>
    <label>已确认份额<input aria-label="抄录基金份额" value={shares} disabled={busy} inputMode="decimal" onChange={e=>setShares(e.target.value)}/></label>
    <label>每份净值<input aria-label="抄录基金净值" value={nav} disabled={busy} inputMode="decimal" onChange={e=>setNav(e.target.value)}/></label>
    <label>可选剩余账面成本（同币种）<input aria-label="抄录基金剩余账面成本" value={bookCost} disabled={busy} inputMode="decimal" onChange={e=>setBookCost(e.target.value)}/></label>
        <label>净值来源状态<select aria-label="抄录净值状态" value={status} disabled={busy} onChange={e=>setStatus(e.target.value as "confirmed"|"estimated")}><option value="estimated">估算值，不能当确认净值</option><option value="confirmed">原件声明为确认值，外部未验证</option></select></label>
    <p>只填该截止持仓的剩余账面成本；累计投入、市值、持仓盈亏不是这个字段。无此口径留空，不能当零。保存来源后仍由本人另行审阅期初补录或成本更正。</p>
    </WorkspaceFormSection><WorkspaceFormSection title="日期与定位"><label>份额业务截止（UTC日期）<WorkspaceDateTimeField aria-label="抄录份额截止" type="date" value={asOf} disabled={busy} onChange={e=>setAsOf(e.target.value)}/></label>
    <label>净值日期（UTC日期）<WorkspaceDateTimeField aria-label="抄录净值日期" type="date" value={navDate} disabled={busy} onChange={e=>setNavDate(e.target.value)}/></label>
    <label>原件披露日期（UTC日期）<WorkspaceDateTimeField aria-label="抄录披露日期" type="date" value={disclosure} disabled={busy} onChange={e=>setDisclosure(e.target.value)}/></label>

    <label>原件名称／页码或可定位描述<input aria-label="抄录原件来源" value={source} disabled={busy} onChange={e=>setSource(e.target.value)}/></label>
    </WorkspaceFormSection><WorkspaceFormSection title="归档原件关联"><label><input type="checkbox" aria-label="关联已归档基金原件" checked={linkOriginal} disabled={busy} onChange={e=>setLinkOriginal(e.target.checked)}/>关联本人已加密归档的本地原件</label>
    {linkOriginal&&<><p>先在当前资产中的基金“归档本人原件 → 准备当前账户首份原件”保存，再回此处读取；旧公司研究原件也可选择。选择绑定当前账户与本人定位，不推断官方身份。</p><WorkspaceFormActions><button type="button" disabled={busy||reading||!enabled} onClick={()=>void readOriginals()}>读取本人已归档原件</button></WorkspaceFormActions>{originals&&<label>选择本地对账单<select aria-label="抄录已归档原件" value={originalId} disabled={busy||reading} onChange={e=>void chooseOriginal(e.target.value)}><option value="">请选择本人核对过的原件</option>{originals.map(o=><option key={o.id} value={o.id}>{o.label} · {({text:"文本",pdf:"PDF文档",html:"网页归档",markdown:"Markdown文档"} as Record<string,string>)[o.format]??"其他文档"} · 披露 {new Date(o.published_ms).toISOString().slice(0,10)}</option>)}</select></label>}{nextOffset!==null&&<WorkspaceFormActions><button type="button" disabled={busy||reading} onClick={()=>void readOriginals(nextOffset)}>读取更多已归档原件</button></WorkspaceFormActions>}{nextOffset!==null&&<p role="status">清单尚有后续记录，当前只显示已读取的本地原件。</p>}{originals?.length===0&&nextOffset===null&&<p role="status">尚无本人已归档的本地原件；未关联抄录仍明确标记原件未归档。</p>}{reading&&<p role="status">正在读取原件…</p>}{original&&<><WorkspaceFormActions><button type="button" disabled={busy||reading} onClick={e=>sourceReading.open(original,e.currentTarget)}>查看抄录关联原件</button></WorkspaceFormActions><details className="fund-manual-source-identifiers"><summary>原件关联详情</summary><WorkspaceRecordFields rows={[["原件",originalId],["SHA-256",originalSha],["精确账户",accountReference??"未选择"]]}/></details></>}</>}
    </WorkspaceFormSection><WorkspaceFormSection title="保存审阅"><label><input type="checkbox" checked={permission} disabled={busy} onChange={e=>setPermission(e.target.checked)}/>确认有权在本地保存和展示抄录内容</label>
    <label><input type="checkbox" checked={reviewed} disabled={busy} onChange={e=>setReviewed(e.target.checked)}/>已对照原件核对份额、净值及三个日期</label>
    </WorkspaceFormSection><WorkspaceFormActions><button type="button" disabled={busy||reading||!enabled||!profileId||!permission||!reviewed||(linkOriginal&&!original)} onClick={()=>void archive()}>归档并预览手工抄录</button></WorkspaceFormActions>
    {error&&<p role="alert">{error}</p>}
  </div>{sourceReading.reading&&<WorkspaceArchivedSourceReading source={sourceReading.reading} title="抄录关联原件阅读" backLabel="返回基金手工抄录" onBack={sourceReading.close} reader={sourceReading.reader}/>}</details>;
}
