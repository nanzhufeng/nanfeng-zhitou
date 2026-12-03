import {useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {useJournalDraft} from './JournalDraftState';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import './valuation-attribution.css';

type Snapshot={id:string;observed_ms:number;published_ms:number;recorded_ms:number;price:string;eps:string;currency:string;basis:string;fiscal_target:string;adjustment:string;provider:string;methodology:string;source:string;source_hash:string;correction_of:string|null};
type ResultView={status:string;reason:string;baseline:Snapshot|null;current:Snapshot|null;pe0:string|null;pe1:string|null;price_effect:string|null;earnings_effect:string|null;total_change:string|null;change_percent:string|null;price_share_percent:string|null;earnings_label:string};
type Reply={snapshots:Snapshot[];result:ResultView|null;security:{id:string}};
type Original={id:string;title?:string;document_sha256:string};
type Props={namespace:string;entry:OrdinarySecurity;originals:Original[];readonly?:boolean};
const day=(ms:number)=>new Date(ms).toISOString().slice(0,10);
const empty={observed:'',published:'',price:'',eps:'',basis:'fixed_fy',fiscal_target:'',adjustment:'',provider:'',methodology:'',source:'',correction_of:''};
const names:Record<string,string>={fixed_fy:'固定财年预测 EPS',ttm:'实际 TTM EPS',ntm:'滚动 NTM EPS'};
const format=(value:string|null,suffix='倍')=>value===null?'—':new Intl.NumberFormat('zh-CN',{maximumFractionDigits:4}).format(Number(value))+suffix;

function AttributionContributions({price,earnings}:{price:string;earnings:string}){
 const scale=Math.max(Math.abs(Number(price)),Math.abs(Number(earnings)),1);
 return <div className="attribution-bridge" aria-label="PE倍数点归因图">
  {[['价格驱动',price],['盈利驱动',earnings]].map(([label,value])=>{
   const points=Number(value);
   const direction=points===0?'无变化':points>0?'推升':'压低';
   return <div key={label}><span>{label}</span><strong>{direction} {format(value)}</strong>
    <meter aria-hidden="true" min={0} max={scale} value={Math.abs(points)}/>
   </div>;
  })}
 </div>;
}

export function ValuationAttribution(props:Props){
 const {namespace,entry,originals,readonly}=props;
 const [points,setPoints]=useState<Snapshot[]>([]),[draft,setDraft]=useState(empty);
 const [baseline,setBaseline]=useState(''),[current,setCurrent]=useState(''),[nearZero,setNearZero]=useState('');
 const [result,setResult]=useState<ResultView|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState(''),[confirmed,setConfirmed]=useState(false);
 const pending=useRef(false),alive=useRef(true),snapshotId=useRef(crypto.randomUUID().replaceAll('-',''));
 useEffect(()=>{alive.current=true;return()=>{alive.current=false}},[]);
 useJournalDraft(JSON.stringify(draft)!==JSON.stringify(empty),false);
 const request=async(extra:Record<string,unknown>)=>{
  const reply=await invoke<Reply>('ordinary_valuation_attribution',{request:{namespace,security:ordinarySecurityDeclaration(entry),...extra}});
  if(reply.security.id!==entry.id||!Array.isArray(reply.snapshots))throw Error('归因回包证券不一致');
  return reply;
 };
 async function run(extra:Record<string,unknown>){
  if(pending.current)return null;
  pending.current=true;setBusy(true);setError('');
  try{
   const reply=await request(extra);
   if(!alive.current)return null;
   setPoints(reply.snapshots);setResult(reply.result);return reply;
  }catch(e){if(alive.current)setError(String(e).replace(/^Error:\s*/,''));return null}
  finally{pending.current=false;if(alive.current)setBusy(false)}
 }
 useEffect(()=>{void run({});},[]);
 function edit(key:keyof typeof empty,value:string){setDraft(old=>({...old,[key]:value}));setConfirmed(false);}
 async function save(){
  const original=originals.find(o=>o.id===draft.source);
  if(!original||!confirmed)return;
  const observed=Date.parse(draft.observed+'T00:00:00Z'),published=Date.parse(draft.published+'T00:00:00Z');
  if(!Number.isFinite(observed)||!Number.isFinite(published)){setError('请填写观察日和原始发布日期');return}
  const snapshot:Snapshot={id:snapshotId.current,observed_ms:observed,published_ms:published,recorded_ms:0,price:draft.price,eps:draft.eps,currency:entry.currency,basis:draft.basis,fiscal_target:draft.fiscal_target,adjustment:draft.adjustment,provider:draft.provider,methodology:draft.methodology,source:original.id,source_hash:original.document_sha256,correction_of:draft.correction_of||null};
  if(await run({snapshot,confirmed:true})){setDraft(empty);setConfirmed(false);snapshotId.current=crypto.randomUUID().replaceAll('-','');}
 }
 function selectWindow(days:number){
  const end=points.at(-1);if(!end)return;
  const target=end.observed_ms-days*86400000;
  const start=points.filter(p=>p.observed_ms<=target).at(-1);
  setCurrent(end.id);setBaseline(start?.id??'');setResult(null);
  if(!start)setError('该自然日窗口的历史快照不足');
 }
 return <section className="valuation-attribution workspace-form-layout" aria-label="估值归因">
  <p>比较同一证券、同一盈利期间和复权口径的两个已归档快照。</p>
  <div className="attribution-controls">
   <fieldset disabled={busy}><legend>比较区间</legend><div className="workspace-form-actions">{[7,30,90].map(days=><button type="button" key={days} onClick={()=>selectWindow(days)}>{days} 自然日</button>)}</div>
   <label>开始快照<select aria-label="归因开始快照" value={baseline} onChange={e=>{setBaseline(e.target.value);setResult(null)}}><option value="">选择历史快照</option>{points.map(p=><option key={p.id} value={p.id}>{day(p.observed_ms)} · {names[p.basis]} · {p.fiscal_target} · {p.id.slice(-6)}</option>)}</select></label>
   <label>结束快照<select aria-label="归因结束快照" value={current} onChange={e=>{setCurrent(e.target.value);setResult(null)}}><option value="">选择结束快照</option>{points.map(p=><option key={p.id} value={p.id}>{day(p.observed_ms)} · {names[p.basis]} · {p.fiscal_target} · {p.id.slice(-6)}</option>)}</select></label>
   <label>EPS 近零阈值（{entry.currency}/股）<input aria-label="EPS近零阈值" inputMode="decimal" value={nearZero} onChange={e=>{setNearZero(e.target.value);setResult(null)}}/></label>
   <button type="button" disabled={!baseline||!current||!nearZero} onClick={()=>void run({query:{baseline,current,known_ms:Date.now(),near_zero:nearZero}})}>计算归因</button></fieldset>
   {!points.length&&<p>尚无可比较的历史快照，请先归档原件并记录观察值。</p>}
  </div>
  {result&&<div className="attribution-layout">
   <section className="attribution-result" aria-label="估值变化分解">
    <dl><div><dt>当前 PE</dt><dd>{format(result.pe1)}</dd></div><div><dt>PE 变动</dt><dd>{format(result.total_change)}{result.change_percent!==null&&<small>{format(result.change_percent,'%')}</small>}</dd></div></dl>
    {result.price_effect!==null&&result.earnings_effect!==null&&<AttributionContributions price={result.price_effect} earnings={result.earnings_effect}/>}
    <h3>{result.status==='review'?'异常待核验':result.status==='incomparable'?'历史不可比':result.status==='unavailable'?'数据不足':'数据有限'}</h3><p>{result.reason}</p>
    {result.earnings_label&&<p>{result.earnings_label}</p>}
    {result.baseline&&result.current&&<p>实际区间 {day(result.baseline.observed_ms)} 至 {day(result.current.observed_ms)} · {(result.current.observed_ms-result.baseline.observed_ms)/86400000} 自然日{result.pe0!==null&&<> · 开始 PE {format(result.pe0)}</>}</p>}
   </section>
   <details className="attribution-evidence"><summary>证据和数据口径</summary>{[result.baseline,result.current].map((p,i)=>p&&<section key={p.id}><h4>{i===0?'开始':'结束'} · {day(p.observed_ms)}</h4><p>价格 {p.price} {p.currency} · EPS {p.eps} {p.currency}/股</p><p>{names[p.basis]} {p.fiscal_target} · {p.provider} · {p.methodology} · {p.adjustment}</p><p>发布 {day(p.published_ms)} · 入库 {new Date(p.recorded_ms).toLocaleString('zh-CN')}</p><p>原件 {p.source} · SHA256 {p.source_hash}</p></section>)}</details>
  </div>}
  {!readonly&&<details><summary>记录来源快照</summary><fieldset disabled={busy}><legend>{entry.symbol} · {entry.currency}</legend>
   <label>已归档原件<select value={draft.source} onChange={e=>edit('source',e.target.value)}><option value="">选择原件</option>{originals.map(o=><option key={o.id} value={o.id}>{o.title||o.id}</option>)}</select></label>
   <label>观察日（UTC日期）<input type="date" value={draft.observed} onChange={e=>edit('observed',e.target.value)}/></label>
   <label>原始发布日期（UTC日期）<input type="date" value={draft.published} onChange={e=>edit('published',e.target.value)}/></label>
   <label>收盘价<input inputMode="decimal" value={draft.price} onChange={e=>edit('price',e.target.value)}/></label>
   <label>同口径 EPS<input inputMode="decimal" value={draft.eps} onChange={e=>edit('eps',e.target.value)}/></label>
   <label>盈利口径<select value={draft.basis} onChange={e=>edit('basis',e.target.value)}>{Object.entries(names).map(([value,label])=><option key={value} value={value}>{label}</option>)}</select></label>
   {([['fiscal_target','目标财年或TTM/NTM期间'],['adjustment','复权与股本版本'],['provider','供应商'],['methodology','会计与EPS定义']] as const).map(([key,label])=><label key={key}>{label}<input value={draft[key]} onChange={e=>edit(key,e.target.value)}/></label>)}
   <label>修订原快照<select value={draft.correction_of} onChange={e=>edit('correction_of',e.target.value)}><option value="">新增观察</option>{points.map(p=><option key={p.id} value={p.id}>{day(p.observed_ms)} · {p.id.slice(-6)}</option>)}</select></label>
   <label><input type="checkbox" checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>已核对同一证券的原件、日期、收盘价和 EPS 口径</label><button type="button" disabled={!confirmed||!draft.source} onClick={()=>void save()}>保存来源快照</button></fieldset></details>}
  {error&&<p role="alert">{error}</p>}
 </section>;
}
