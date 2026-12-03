import {useEffect,useRef,useState} from 'react';
import type {FundGroup} from './FundPortfolioScopePanel';
import {useJournalDraft} from './JournalDraftState';
import './fund-calendar-evidence.css';
type Observation={id:string;account:string;group_id:string;date_ms:number;status:string;source:string;evidence_fingerprint:string;published_ms:number;collected_ms:number};
type Receipt={id:string;account:string;group_id:string;observation:Observation|null};
const same=(a:Observation,b:Observation)=>Object.keys(b).every(k=>a[k as keyof Observation]===b[k as keyof Observation]);
export function FundCalendarEvidenceForm({groups,request,onSaved,onDraftChange}:{groups:FundGroup[];request:(r:Record<string,unknown>)=>Promise<unknown>;onSaved:()=>void;onDraftChange?:(dirty:boolean)=>void}){
 const [group,setGroup]=useState(groups[0]?.id??''),[date,setDate]=useState(''),[status,setStatus]=useState('closed'),[source,setSource]=useState(''),[fingerprint,setFingerprint]=useState(''),[published,setPublished]=useState(''),[collected,setCollected]=useState(''),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[error,setError]=useState(''),[id,setId]=useState(()=>crypto.randomUUID().replaceAll('-',''));
 const current=groups.find(g=>g.id===group);
 const [pending,setPending]=useState<Observation|null>(null),mounted=useRef(true),working=useRef(false);
 useEffect(()=>{mounted.current=true;return()=>{mounted.current=false}},[]);
 const dirty=!!(date||source||fingerprint||published||collected||confirmed||pending);
 useJournalDraft(dirty||busy,!!pending,'基金日期证据');
 useEffect(()=>{onDraftChange?.(dirty||busy)},[dirty,busy,onDraftChange]);
 useEffect(()=>()=>onDraftChange?.(false),[onDraftChange]);
 function clear(){setDate('');setSource('');setFingerprint('');setPublished('');setCollected('');setConfirmed(false);setPending(null);setId(crypto.randomUUID().replaceAll('-',''));setError('')}
 async function readReceipt(){
  if(!pending||working.current)return;const p=pending;working.current=true;setBusy(true);setError('');
  try{const response=await request({action:'fund_calendar_observation_receipt',id:p.id,account:p.account,group_id:p.group_id}) as {fund_calendar_observation_receipt?:Receipt}|undefined;
   if(!mounted.current)return;const r=response?.fund_calendar_observation_receipt;
   if(!r||r.id!==p.id||r.account!==p.account||r.group_id!==p.group_id||r.observation===undefined)throw Error('日期证据回执范围未核对，请保留草稿重试。');
   if(r.observation){if(!same(r.observation,p))throw Error('日期证据回执内容不一致，请保留草稿核对原资料。');clear();onSaved()}
   else{setPending(null);setConfirmed(false);setError('尚未找到本次记录，草稿已保留；请核对后重新确认。')}
  }catch(e){if(mounted.current)setError(String(e))}finally{working.current=false;if(mounted.current)setBusy(false)}
 }
 async function save(){if(!current||!confirmed||pending||working.current)return;working.current=true;setBusy(true);setError('');
 const observation={id,account:current.account,group_id:current.id,date_ms:Date.parse(date+'T00:00:00Z'),status,source,evidence_fingerprint:fingerprint,published_ms:new Date(published).getTime(),collected_ms:new Date(collected).getTime()};setPending(observation);
 try{
  const response=await request({action:'fund_calendar_observation_record',confirmed,observation}) as {fund_calendar_observation_id?:string}|undefined;
  if(!mounted.current)return;
  if(response?.fund_calendar_observation_id!==id)throw Error('未取得日期证据回执，请保留当前编号核对。');
  clear();onSaved();
 }catch(e){if(mounted.current)setError(String(e))}finally{working.current=false;if(mounted.current)setBusy(false)}}
 return <details className="scope-calendar-form"><summary>基金日期公告与缺口来源</summary><p>仅按对应基金公告或来源记录填写；周末、节假日和 QDII 身份不能代替证据。日期来源不补零收益，历史记录保留。</p><fieldset disabled={busy||!!pending} onChange={()=>setConfirmed(false)}>
 <label>基金渠道<select aria-label="日期证据基金渠道" value={group} onChange={e=>setGroup(e.target.value)}>{groups.map(g=><option key={g.id} value={g.id}>{g.label} · {g.fund_code}</option>)}</select></label>
 <label>来源日期<input type="date" aria-label="日期证据来源日期" value={date} onChange={e=>setDate(e.target.value)}/></label>
 <label>日期状态<select aria-label="日期证据状态" value={status} onChange={e=>setStatus(e.target.value)}><option value="closed">休市</option><option value="not_disclosed">未披露</option><option value="missing">来源缺口</option></select></label>
 <label>公告或缺口依据<input aria-label="日期证据依据" value={source} onChange={e=>setSource(e.target.value)}/></label>
 <label>原始资料 SHA-256<input aria-label="日期证据指纹" value={fingerprint} onChange={e=>setFingerprint(e.target.value.trim())}/></label>
 <label>公告时间（本机时区）<input type="datetime-local" aria-label="日期证据公告时间" value={published} onChange={e=>setPublished(e.target.value)}/></label>
 <label>采集时间（本机时区）<input type="datetime-local" aria-label="日期证据采集时间" value={collected} onChange={e=>setCollected(e.target.value)}/></label>
 </fieldset><label><input type="checkbox" disabled={busy||!!pending} checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>我已核对该基金、日期及原始来源</label><button type="button" disabled={busy||!!pending||!confirmed||!current||!date||!source.trim()||!/^[0-9a-f]{64}$/.test(fingerprint)||!published||!collected} onClick={()=>void save()}>确认日期证据</button>{pending?<button type="button" disabled={busy} onClick={()=>void readReceipt()}>核对本次日期证据</button>:dirty&&<button type="button" disabled={busy} onClick={clear}>清空日期草稿</button>}{error&&<p role="alert">{error.replace(/^Error:\s*/,'')}</p>}</details>
}
