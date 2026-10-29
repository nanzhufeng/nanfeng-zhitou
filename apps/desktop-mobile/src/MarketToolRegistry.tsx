import {useEffect,useRef,useState} from 'react';
import {isTauri} from '@tauri-apps/api/core';
import {openUrl} from '@tauri-apps/plugin-opener';
import {useJournalDraft} from './JournalDraftState';

// The first six tool identities and URLs are the product Bible's bundled registry.
// This is a link-level directory, not a live connector or a health-check result.
export const MARKET_TOOLS=[
 {id:'multi-asset',name:'房价与多资产对比',url:'https://multi-asset-comparison.pages.dev/',purpose:'房价 · 股票 · 黄金',category:'市场与估值',icon:'home',preview:'assets',tags:['城市比较','跨资产'],action:'进入分析'},
 {id:'tech-analysis',name:'公司基本面',url:'https://tech-analysis.pages.dev/',purpose:'营收与利润趋势',category:'企业与机构',icon:'building',preview:'fundamentals',tags:['季度 / 年度','公司对比'],action:'查看财务'},
 {id:'earnings-image',name:'财报可视化',url:'https://earnings-image.pages.dev/',purpose:'营收与利润拆解',category:'企业与机构',icon:'file',preview:'earnings',tags:['桑基图','PNG / SVG'],action:'打开工作台'},
 {id:'dca-lab',name:'定投策略回测',url:'https://dca-lab1.pages.dev/web/',purpose:'本金与资产对比',category:'策略回测',icon:'calculator',preview:'dca',tags:['四大指数','最大回撤'],action:'开始回测'},
 {id:'us-valuation',name:'美股估值监测',url:'https://us-valuation-monitor.pages.dev/apps/web/',purpose:'指数与公司估值',category:'市场与估值',icon:'review',preview:'valuation',tags:['PE / PB','10年分位'],action:'判断估值'},
 {id:'institutional-13f',name:'13F 机构持仓跟踪',url:'https://13f-632.pages.dev/',purpose:'机构持仓与增减持',category:'企业与机构',icon:'building',preview:'holdings',tags:['SEC 13F','持仓变化'],action:'追踪机构'},
] as const;

type ToolStatus='unknown'|'user_reported_available'|'user_reported_unavailable';
type ToolNote={tool_id:string;owner:string;revision:number;version:string|null;status:ToolStatus;association:string;permission:string;note:string;updated_ms:number;last_health_check_ms:number|null};
type ToolDraft={tool_id:string;expected_revision:number;version:string|null;status:ToolStatus;association:string;permission:string;note:string};
type RegistryResponse={market_tool_notes?:ToolNote[]|null};
const statusLabel:Record<ToolStatus,string>={unknown:'本人尚未标记',user_reported_available:'本人标记可打开 · 未在线核验',user_reported_unavailable:'本人标记不可用 · 未在线核验'};
const blank=(id:string):ToolDraft=>({tool_id:id,expected_revision:0,version:null,status:'unknown',association:'',permission:'',note:''});
const fromNote=(note:ToolNote):ToolDraft=>({tool_id:note.tool_id,expected_revision:note.revision,version:note.version,status:note.status,association:note.association,permission:note.permission,note:note.note});
const confirmsSave=(note:ToolNote,draft:ToolDraft,prior?:ToolNote)=>
 note.tool_id===draft.tool_id&&Number.isSafeInteger(note.revision)&&note.revision===draft.expected_revision+1&&
 typeof note.owner==='string'&&note.owner.length>0&&(!prior||note.owner===prior.owner)&&
 note.version===draft.version&&note.status===draft.status&&note.association===draft.association&&
 note.permission===draft.permission&&note.note===draft.note&&
 Number.isSafeInteger(note.updated_ms)&&note.updated_ms>=0&&note.last_health_check_ms===null;

export async function openRegisteredMarketTool(url:string, open:(url:string)=>Promise<void>=openUrl){
 if(!MARKET_TOOLS.some(tool=>tool.url===url))throw new Error('未登记的网站地址，拒绝打开。');
 await open(url);
}

export function MarketToolRegistry({active=true,readonly=false,request}:{active?:boolean;readonly?:boolean;request?:(operation:Record<string,unknown>)=>Promise<unknown>}={}){
 const [openError,setOpenError]=useState('');
 const [notes,setNotes]=useState<ToolNote[]|null>(request?null:[]),[busy,setBusy]=useState(false),[uncertain,setUncertain]=useState(false),[message,setMessage]=useState('');
 const [draft,setDraft]=useState<ToolDraft|null>(null);
 const pendingSave=useRef<{draft:ToolDraft;prior?:ToolNote}|null>(null);
 const baseline=draft?(notes?.find(note=>note.tool_id===draft.tool_id)):undefined;
 const dirty=Boolean(draft&&JSON.stringify(draft)!==JSON.stringify(baseline?fromNote(baseline):blank(draft.tool_id)));
 useJournalDraft(dirty||uncertain,uncertain,'市场工具备注','market');
 useEffect(()=>{if(!active||!request)return;let live=true;setBusy(true);void request({action:'market_tool_notes'}).then(value=>{const result=value as RegistryResponse;
  if(!live)return;if(!Array.isArray(result.market_tool_notes))throw new Error('本地工具登记未返回，请重试读取。');setNotes(result.market_tool_notes);
 }).catch(error=>{if(live){setNotes(null);setMessage(`读取工具登记失败：${String(error)}`)}}).finally(()=>{if(live)setBusy(false)});return()=>{live=false}},[active]);
 async function reload(){if(!request||busy)return;setBusy(true);try{const result=await request({action:'market_tool_notes'}) as RegistryResponse;if(!Array.isArray(result.market_tool_notes))throw new Error('本地工具登记未返回');setNotes(result.market_tool_notes);const pending=pendingSave.current;if(pending){const matches=result.market_tool_notes.filter(note=>note.tool_id===pending.draft.tool_id);if(matches.length===1&&confirmsSave(matches[0],pending.draft,pending.prior)){pendingSave.current=null;setDraft(null);setUncertain(false);setMessage('本次工具登记已精确读回；未重复保存。')}else setMessage('本次保存结果仍待核对，原输入保留；当前目录不含吻合回执，勿重复提交。')}else setMessage('已从当前身份资料库重新读取；未保存输入保留。')}catch(error){setNotes(null);setMessage(`读取失败：${String(error)}`)}finally{setBusy(false)}}
 async function save(event:React.FormEvent<HTMLFormElement>){event.preventDefault();if(!request||readonly||busy||uncertain||!notes||!draft)return;pendingSave.current={draft:{...draft},prior:notes.find(note=>note.tool_id===draft.tool_id)};setUncertain(true);setBusy(true);setMessage('');try{
  const result=await request({action:'market_tool_save',draft}) as RegistryResponse;const next=result.market_tool_notes;
  if(!Array.isArray(next)||next.filter(item=>item?.tool_id===draft.tool_id).length!==1||
   !confirmsSave(next.find(item=>item.tool_id===draft.tool_id)!,draft,notes.find(item=>item.tool_id===draft.tool_id)))throw new Error('保存回执与本次登记不一致');
  pendingSave.current=null;setUncertain(false);setNotes(next);setDraft(null);setMessage('工具说明已保存到当前身份的本地加密资料库；网站本身仍未在线核验。');
 }catch(error){setUncertain(true);setMessage(`保存结果待核对：${String(error)}。请重新读取，勿盲目重复提交。`)}finally{setBusy(false)}}
 return <section className="market-tool-registry" aria-label="市场工具登记">
  <div className="market-tool-heading"><div><h2>我的工具</h2><p>6 个外部研究工具</p></div><span>外部网站</span></div>
  <p className="market-tool-boundary">在系统浏览器打开；不会自动读取网页内容或写入研究、账本。使用情况仅为本人备注，网站当前可用性尚未核验；不要填写账号或密码。</p>
  {openError&&<p role="alert">{openError}</p>}
  {request&&<div className="market-tool-feedback"><button type="button" disabled={busy} onClick={()=>void reload()}>重新读取本地登记</button>{message&&<p role="status">{message}</p>}{notes===null&&<p>本地登记尚未读到；请重试。不会用空记录覆盖原资料。</p>}</div>}
  <div className="market-tool-grid">{MARKET_TOOLS.map(tool=><article className="market-tool-card" key={tool.id}>
   <div><h3>{tool.name}</h3><p>{tool.purpose}</p></div>
   {(()=>{const note=notes?.find(item=>item.tool_id===tool.id);return <details className="market-tool-note"><summary>使用情况与备注</summary><dl><div><dt>来源</dt><dd>外部网站</dd></div><div><dt>版本／权限</dt><dd>{note?.version||'未知'}／{note?.permission||'未说明'}</dd></div><div><dt>本人状态</dt><dd>{note?statusLabel[note.status]:'本人尚未标记'}</dd></div><div><dt>关联模块</dt><dd>{note?.association||'未说明'}</dd></div><div><dt>健康状态</dt><dd>未验证 · 从未检查</dd></div>{note?.note&&<div><dt>备注</dt><dd>{note.note}</dd></div>}</dl></details>})()}
   <a href={tool.url} target="_blank" rel="noopener noreferrer" aria-label={`在系统浏览器打开外部工具：${tool.name}`} onClick={event=>{if(!isTauri())return;event.preventDefault();setOpenError('');void openRegisteredMarketTool(tool.url).catch(()=>setOpenError(`无法打开${tool.name}，请检查系统浏览器或网络；网站数据未写入本地资料。`))}}>打开网站 <span aria-hidden="true">↗</span></a>
   {request&&!readonly&&<button type="button" disabled={busy||uncertain||dirty||notes===null} onClick={()=>{const note=notes?.find(item=>item.tool_id===tool.id);setDraft(note?fromNote(note):blank(tool.id));setMessage('')}}>登记本人使用情况</button>}
  </article>)}</div>
  {draft&&request&&!readonly&&<form className="market-tool-editor" onSubmit={event=>void save(event)} aria-label="工具使用登记"><h3>登记 {MARKET_TOOLS.find(tool=>tool.id===draft.tool_id)?.name}</h3><p>仅保存本人说明，不验证网站、不申请权限，也不接入外部数据。</p>
   <label>网站版本（不清楚可留空）<input disabled={busy||uncertain} maxLength={60} value={draft.version??''} onChange={event=>setDraft({...draft,version:event.target.value||null})}/></label>
   <label>本人使用状态<select disabled={busy||uncertain} value={draft.status} onChange={event=>setDraft({...draft,status:event.target.value as ToolStatus})}><option value="unknown">尚未核对</option><option value="user_reported_available">本人可打开</option><option value="user_reported_unavailable">本人不可用</option></select></label>
   <label>关联公司或模块<input disabled={busy||uncertain} maxLength={120} value={draft.association} onChange={event=>setDraft({...draft,association:event.target.value})}/></label>
   <label>本人所需权限说明<input disabled={busy||uncertain} maxLength={120} value={draft.permission} onChange={event=>setDraft({...draft,permission:event.target.value})}/></label>
   <label>备注（不要填写凭据）<textarea disabled={busy||uncertain} maxLength={500} value={draft.note} onChange={event=>setDraft({...draft,note:event.target.value})}/></label>
   <div><button type="submit" disabled={busy||uncertain||notes===null}>保存本人登记</button><button type="button" disabled={busy||uncertain} onClick={()=>setDraft(null)}>取消</button></div>
  </form>}
 </section>;
}
