import {useEffect,useRef,useState} from 'react';
import {useJournalDraft} from './JournalDraftState';
export type ClassificationTarget={account:string;target:string;kind:'broker'|'fund'|'security';label:string};
type Observation={id:string;account:string;target:string;kind:string;effective_ms:number;market:string;industry:string;source:string;evidence_fingerprint:string;published_ms:number;collected_ms:number};
const targetKey=(t:ClassificationTarget)=>JSON.stringify([t.account,t.kind,t.target]);
export function AssetClassificationForm({targets,request,onSaved,onDraftChange}:{onDraftChange?:(dirty:boolean)=>void;targets:ClassificationTarget[];request:(r:Record<string,unknown>)=>Promise<unknown>;onSaved:()=>void}){
 const [target,setTarget]=useState(targets[0]?targetKey(targets[0]):''),[date,setDate]=useState(''),[market,setMarket]=useState(''),[industry,setIndustry]=useState(''),[source,setSource]=useState(''),[fingerprint,setFingerprint]=useState(''),[published,setPublished]=useState(''),[collected,setCollected]=useState(''),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[error,setError]=useState(''),[id,setId]=useState(()=>crypto.randomUUID().replaceAll('-',''));
 const selected=targets.find(t=>targetKey(t)===target);
 const [pending,setPending]=useState<Observation|null>(null),working=useRef(false),mounted=useRef(true);
 useEffect(()=>{mounted.current=true;return()=>{mounted.current=false}},[]);
 const dirty=!!(date||market||industry||source||fingerprint||published||collected||confirmed||pending);
 useJournalDraft(dirty||busy,!!pending,'资产分类来源');
 useEffect(()=>{onDraftChange?.(dirty||busy)},[dirty,busy,onDraftChange]);
 useEffect(()=>()=>onDraftChange?.(false),[onDraftChange]);
 function clear(){setDate('');setMarket('');setIndustry('');setSource('');setFingerprint('');setPublished('');setCollected('');setConfirmed(false);setPending(null);setId(crypto.randomUUID().replaceAll('-',''));setError('')}
 async function readReceipt(){
  if(!pending||working.current)return;const p=pending;working.current=true;setBusy(true);setError('');
  try{const response=await request({action:'asset_classification_receipt',id:p.id,account:p.account,target:p.target,kind:p.kind}) as {asset_classification_receipt?:{id:string;account:string;target:string;kind:string;observation:Observation|null}}|undefined;
   if(!mounted.current)return;const r=response?.asset_classification_receipt;
   if(!r||r.id!==p.id||r.account!==p.account||r.target!==p.target||r.kind!==p.kind||r.observation===undefined)throw Error('分类回执范围未核对，请保留草稿重试。');
   if(r.observation){if(!Object.keys(p).every(k=>r.observation![k as keyof Observation]===p[k as keyof Observation]))throw Error('分类回执内容不一致，请保留草稿核对原资料。');clear();onSaved()}
   else{setPending(null);setConfirmed(false);setError('尚未找到本次分类记录，草稿已保留；请核对后重新确认。')}
  }catch(e){if(mounted.current)setError(String(e))}finally{working.current=false;if(mounted.current)setBusy(false)}
 }
 async function save(){if(!selected||!confirmed||pending||working.current)return;working.current=true;setBusy(true);setError('');
 const observation={id,account:selected.account,target:selected.target,kind:selected.kind,effective_ms:Date.parse(date+'T00:00:00Z'),market,industry,source,evidence_fingerprint:fingerprint,published_ms:new Date(published).getTime(),collected_ms:new Date(collected).getTime()};setPending(observation);
 try{const r=await request({action:'asset_classification_record',confirmed,observation}) as {asset_classification_id?:string}|undefined;
 if(!mounted.current)return;if(r?.asset_classification_id!==id)throw Error('未取得分类确认回执，请保留当前编号核对。');clear();onSaved();
 }catch(e){if(mounted.current)setError(String(e))}finally{working.current=false;if(mounted.current)setBusy(false)}}
 return <details className="analysis-classification-form analysis-source-form"><summary>补充市场与行业分类来源</summary><p>填写该资产在来源日期的明确分类；基金本身分类与底层披露分别呈现。未知分类保留未披露，同日冲突不替换原记录。</p><fieldset disabled={busy||!!pending} onChange={()=>setConfirmed(false)}>
 <label>账户资产<select aria-label="分类来源资产" value={target} onChange={e=>setTarget(e.target.value)}>{targets.map(t=><option key={targetKey(t)} value={targetKey(t)}>{t.label}</option>)}</select></label>
 <label>分类日期<input type="date" aria-label="分类日期" value={date} onChange={e=>setDate(e.target.value)}/></label>
 <label>市场<input aria-label="分类市场" value={market} onChange={e=>setMarket(e.target.value)}/></label><label>行业<input aria-label="分类行业" value={industry} onChange={e=>setIndustry(e.target.value)}/></label>
 <label>分类资料与依据<input aria-label="分类资料与依据" value={source} onChange={e=>setSource(e.target.value)}/></label><label>原始资料 SHA-256<input aria-label="分类来源指纹" value={fingerprint} onChange={e=>setFingerprint(e.target.value.trim())}/></label>
 <label>公告时间（本机时区）<input type="datetime-local" aria-label="分类公告时间" value={published} onChange={e=>setPublished(e.target.value)}/></label><label>采集时间（本机时区）<input type="datetime-local" aria-label="分类采集时间" value={collected} onChange={e=>setCollected(e.target.value)}/></label>
 </fieldset><label><input type="checkbox" checked={confirmed} disabled={busy||!!pending} onChange={e=>setConfirmed(e.target.checked)}/>我已核对账户资产、市场、行业和原始资料</label><div className="analysis-source-actions"><button type="button" disabled={busy||!!pending||!confirmed||!selected||!date||!market.trim()||!industry.trim()||!source.trim()||!/^[a-f0-9]{64}$/.test(fingerprint)||!published||!collected} onClick={()=>void save()}>确认分类来源</button>{pending?<button type="button" disabled={busy} onClick={()=>void readReceipt()}>核对本次分类记录</button>:dirty&&<button type="button" disabled={busy} onClick={clear}>清空分类草稿</button>}</div>{error&&<p role="alert">{error.replace(/^Error:\s*/,'')}</p>}</details>
}
