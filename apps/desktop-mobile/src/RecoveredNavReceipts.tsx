import {useEffect,useRef,useState} from 'react';
import type {LedgerResponse} from './Ledger';
import {gap as navGap} from './BrokerMonthNavSource';
export type RecoveredNavPage={rows:{receipt:any;source_current:boolean;local_basis_current:boolean;coverage_current:boolean}[];next:string|null};
const id=(v:unknown):v is string=>typeof v==='string'&&/^[0-9a-fA-F]{32}$/.test(v);
const protocols:Record<string,string>={'original-confirmed-broker-account-nav-v1':'v1','original-confirmed-broker-account-nav-mode-v2':'v2（原股票策略）','original-confirmed-broker-account-nav-etf-v3':'v3（显式ETF策略）'};
const archiveGap=(code:string)=>{const message=navGap(code);return message==='原资产估值链仍有缺口'?'归档时条件未补齐':message;};
const date=(value:string)=>value.replace(/^(\d{4})-?(\d{2})-?(\d{2})$/,'$1年$2月$3日');
const validRecord=(v:any)=>v&&typeof v.from_date==='string'&&typeof v.to_date==='string'&&typeof v.base_currency==='string'&&[v.starting,v.ending].every(m=>m&&typeof m.amount==='string'&&typeof m.currency==='string');
export function RecoveredNavReceipts({owner,candidate,blocked,request}:{owner:string;candidate:string;blocked:boolean;request:(r:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const scope=JSON.stringify([owner,candidate,blocked]),current=useRef(scope);current.current=scope;
 const epoch=useRef(0),[page,setPage]=useState<RecoveredNavPage|null>(null),[busy,setBusy]=useState(false),[error,setError]=useState(''),[loadedScope,setLoadedScope]=useState('');
 useEffect(()=>{epoch.current++;setPage(null);setError('');setBusy(false);setLoadedScope('');return()=>{epoch.current++}},[scope]);
 async function load(after:string|null){if(blocked||busy)return;const ticket=epoch.current,origin=scope;const active=()=>ticket===epoch.current&&current.current===origin;setBusy(true);setError('');try{
  const response=await request({action:'broker_nav_recovered_list',after});if(!active())return;
  const p=response.broker_nav_recovered;
  if(!response.unlocked||!response.readonly||!response.location||response.location.split(/[\\/]/).pop()!==candidate||!p||!Array.isArray(p.rows)||p.rows.length>100||p.next!==null&&!id(p.next)||p.rows.some((v:any,i:number)=>!v.receipt||v.receipt.owner!==owner||!id(v.receipt.id)||!['matched','difference','unknown'].includes(v.receipt.status)||v.receipt.coverage&&!Object.hasOwn(protocols,v.receipt.coverage.protocol)||typeof v.source_current!=='boolean'||typeof v.local_basis_current!=='boolean'||typeof v.coverage_current!=='boolean'||!validRecord(v.receipt.record)||!Array.isArray(v.receipt.gaps)||v.receipt.gaps.some((g:unknown)=>typeof g!=='string')||i>0&&p.rows[i-1].receipt.id>=v.receipt.id||after!==null&&v.receipt.id<=after)||p.next!==null&&(p.rows.length!==100||p.next!==p.rows[p.rows.length-1].receipt.id))throw Error('scope');
  setPage(p);setLoadedScope(origin);
 }catch{if(active())setError('恢复库NAV回执未核实，请重新读取；未生成或修改任何回执。')}finally{if(active())setBusy(false)}}
 const visible=!blocked&&loadedScope===scope?page:null;
 return <details aria-label="恢复库已归档NAV回执"><summary>已归档NAV历史回执（只读）</summary><p>仅展示归档时的数字核对与历史策略，不认证当前完整账户或Query覆盖。</p><button disabled={blocked||busy} onClick={()=>load(null)}>列出恢复库NAV回执</button>{!blocked&&error&&<p role="alert">{error}</p>}{visible?.rows.map(v=><RecoveredNavReceipt key={v.receipt.id} view={v}/>)}{visible&&visible.rows.length===0&&<p>此恢复库没有已归档NAV回执。</p>}{visible?.next&&<button disabled={blocked||busy} onClick={()=>load(visible.next)}>读取下一页NAV历史</button>}</details>;
}
export function RecoveredNavReceipt({view}:{view:RecoveredNavPage['rows'][number]}){
 const r=view.receipt,n=r.record,protocol=r.coverage?.protocol;
 const money=(v:any)=>v&&typeof v.amount==='string'&&typeof v.currency==='string'?`${v.amount} ${v.currency}`:'未知';
 return <details aria-label={`恢复NAV回执 ${r.id}`}><summary>{date(n.from_date)} 至 {date(n.to_date)} · {n.base_currency} · {{matched:'当时数字一致',difference:'当时数字有差异',unknown:'当时未知'}[r.status as string]}</summary><p>来源期初 {money(n.starting)}；期末 {money(n.ending)}</p><p>本地期初净资产 {money(r.start?.net?.report&&{amount:r.start.net.report.net_assets,currency:r.start.net.report.currency})}；期末净资产 {money(r.end?.net?.report&&{amount:r.end.net.report.net_assets,currency:r.end.net.report.currency})}；原净资产状态：{r.start?.net?.report?.status??'未知'} / {r.end?.net?.report?.status??'未知'}</p><p>历史策略：{protocol===undefined?'无覆盖证明':`覆盖协议 ${protocols[protocol]}`}。原结论保持；不升级旧Unknown。</p>{r.gaps.map((g:string,i:number)=><p key={i}>原归档缺口：{archiveGap(g)}</p>)}<details><summary>原始归档回执</summary><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify(r,null,2)}</pre></details></details>;
}
