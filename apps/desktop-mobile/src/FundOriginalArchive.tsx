import {useEffect,useRef,useState} from 'react';
import {ResearchOriginalForm} from './ResearchOriginalForm';
import {ResearchDocumentReaders} from './ResearchPanel';
import {ResearchDocumentPreview} from './ResearchDocumentPreview';
import {sameFundDraft} from './fundDraftReceipt';
import {useJournalDraft} from './JournalDraftState';
import type {DocumentScope as OriginalScope} from './researchOriginalDraft';
import type {LedgerResponse} from './Ledger';
import type {FundView} from './FundPanel';
import {fundOriginalResult} from './fundOriginalResult';
import {FundDistributionReview} from './FundDistributionReview';

export function FundOriginalArchive({profileId,accountReference,disabled,request,onDirtyChange,onLockedChange}:{profileId:string;accountReference:string;disabled:boolean;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;onDirtyChange:(v:boolean)=>void;onLockedChange:(v:boolean)=>void}){
 const [choices,setChoices]=useState<FundView['files']>([]),[source,setSource]=useState(''),[scope,setScope]=useState<OriginalScope|null>(null);
 const [prepared,setPrepared]=useState<Record<string,unknown>|null>(null),[saved,setSaved]=useState<Record<string,unknown>|null>(null);
 const [formDirty,setFormDirty]=useState(false),[allowed,setAllowed]=useState(false),[busy,setBusy]=useState(false),[pending,setPending]=useState(false),[message,setMessage]=useState(''),[revision,setRevision]=useState(0);
 const [documentBusy,setDocumentBusy]=useState(false),[distributionDirty,setDistributionDirty]=useState(false),[distributionLocked,setDistributionLocked]=useState(false);
 const generation=useRef(0);
 const dirty=formDirty||Boolean(prepared)||pending||distributionDirty;
 useJournalDraft(dirty,pending);
 useEffect(()=>{onDirtyChange(dirty)},[dirty,onDirtyChange]);
 useEffect(()=>{onLockedChange(pending||busy||documentBusy||distributionLocked)},[pending,busy,documentBusy,distributionLocked,onLockedChange]);
 useEffect(()=>()=>{generation.current++;onDirtyChange(false);onLockedChange(false)},[onDirtyChange,onLockedChange]);
 async function documentRequest(operation:Record<string,unknown>){
  if(disabled||busy||pending||distributionDirty||distributionLocked)throw Error('当前基金原件操作尚未结束');
  setBusy(true);try{return await request(operation)}finally{setBusy(false)}
 }
 async function readChoices(){const ticket=++generation.current;setBusy(true);setMessage('');try{
  const r=await request({action:'fund_view'});if(ticket!==generation.current)return;if(!r.fund_view)throw Error('基金来源未返回');
  setChoices(r.fund_view.files.filter(row=>row.account_reference===accountReference&&!row.account_legacy_unverified&&row.receipt&&row.file.parsed));
 }catch(e){if(ticket===generation.current)setMessage(String(e))}finally{if(ticket===generation.current)setBusy(false)}}
 async function select(id:string){const ticket=++generation.current;setSource(id);setScope(null);setPrepared(null);setSaved(null);setAllowed(false);setMessage('');if(!id)return;setBusy(true);try{
  const r=await request({action:id==='account'?'fund_account_original_scope':'fund_original_scope',profile_id:profileId,...(id==='account'?{}:{file_id:id})});if(ticket!==generation.current)return;
  const value=(r as LedgerResponse&{fund_original_scope?:OriginalScope;fund_account_original_scope?:OriginalScope})[id==='account'?'fund_account_original_scope':'fund_original_scope'];
  if(!value)throw Error('精确基金归属未返回');setScope(value);
 }catch(e){if(ticket===generation.current)setMessage(String(e))}finally{if(ticket===generation.current)setBusy(false)}}
 async function exactRead(){if(!prepared||typeof prepared.id!=='string')throw Error('待核对原件缺失');
  const r=await request({action:'fund_original_candidate',profile_id:profileId,original_id:prepared.id});
  const original=fundOriginalResult(r);
  if(!original||!sameFundDraft(original,prepared))throw Error('尚未读到唯一且内容完全一致的原件');return original;
 }
 function completed(original:Record<string,unknown>){setSaved(original);setPrepared(null);setPending(false);setAllowed(false);setFormDirty(false);setRevision(v=>v+1);setMessage('已精确重读加密原件。可在手工抄录中重新读取并选择；份额声明仍须另行预览确认。')}
 async function save(){if(!prepared||!allowed||pending)return;setBusy(true);setMessage('');try{
  await request({action:source==='account'?'fund_account_original_archive':'fund_original_archive',profile_id:profileId,...(source==='account'?{}:{file_id:source}),original:prepared,authorized:true});
  completed(await exactRead());
 }catch(e){setPending(true);setMessage(`原件保存结果未确定，输入保留，核对前禁止重新提交：${String(e)}`)}finally{setBusy(false)}}
 async function recover(){setBusy(true);try{
  let offset=0;
  for(;;){const r=await request({action:'fund_originals',profile_id:profileId,offset});const page=r.fund_originals;if(!page)throw Error('原件清单未返回');
   if(page.rows.some(row=>row.id===prepared?.id)){completed(await exactRead());break}
   if(page.next_offset===null){setPending(false);setAllowed(false);setMessage('完整原件清单未发现本次ID，输入保留；请重新核对后授权提交。');break}
   if(!Number.isSafeInteger(page.next_offset)||page.next_offset<=offset)throw Error('原件游标未前进');offset=page.next_offset;
  }
 }catch(e){setMessage(`精确重读失败，继续锁定并保留输入：${String(e)}`)}finally{setBusy(false)}}
 return <details aria-label="基金原件归档"><summary>归档基金原件</summary>
  <p>先选择当前独立账户即可保存首份账户原件，无需已有确认基金身份。也可选择已有基金归属；原件保存不确认份额或证明平台认证。</p>
  <button type="button" disabled={disabled||busy||pending||dirty} onClick={()=>void select('account')}>准备当前账户首份原件</button>
  <button type="button" disabled={disabled||busy||pending||dirty} onClick={()=>void readChoices()}>读取当前账户原件归属</button>
  <label>原件归属基金<select aria-label="原件归属基金" value={source} disabled={disabled||busy||pending||dirty} onChange={e=>void select(e.target.value)}><option value="">请选择归属</option><option value="account">当前独立账户（无需已有基金）</option>{choices.map(row=><option key={row.file.id} value={row.file.id}>{row.file.parsed?.fund_code} · {row.account_label} · {row.file.name}</option>)}</select></label>
  {scope&&<ResearchDocumentReaders readonly={disabled||distributionDirty||distributionLocked} request={documentRequest}><ResearchOriginalForm purpose="fund" key={revision} scope={scope} disabled={disabled||busy||pending||distributionDirty||distributionLocked} onDraftChange={setFormDirty} onWorkingChange={setDocumentBusy} onEdit={()=>{setPrepared(null);setAllowed(false)}} onPrepared={value=>{const original=value.fact as Record<string,unknown>|undefined;if(value.kind!=='original'||!original||typeof original!=='object'||!original.canonical_source||typeof original.canonical_source!=='object'||!('archive' in original.canonical_source)){setMessage('基金原件只接收本人本地档案，请修改来源后重新准备');return}setPrepared(original);setAllowed(false)}}/></ResearchDocumentReaders>}
  {prepared&&<><ResearchDocumentPreview kind="original" fact={prepared}/><label><input type="checkbox" aria-label="确认基金原件本地授权" disabled={disabled||busy||pending} checked={allowed} onChange={e=>setAllowed(e.target.checked)}/>已核对原件、日期和基金归属，并有权在本地保存展示</label><button type="button" disabled={disabled||busy||pending||!allowed} onClick={()=>void save()}>保存基金加密原件</button></>}
  {pending&&<button type="button" disabled={busy} onClick={()=>void recover()}>核对本次基金原件保存</button>}
  {saved&&<ResearchDocumentPreview kind="original" fact={saved}/>}{message&&<p role="status">{message}</p>}
  <FundDistributionReview profileId={profileId} accountReference={accountReference} disabled={disabled||busy||pending||documentBusy||formDirty||Boolean(prepared)} request={request} onDirtyChange={setDistributionDirty} onLockedChange={setDistributionLocked}/>
 </details>;
}
