import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {alibabaQuarterSource,buildAlibabaQuarter,saveAlibabaQuarter,supportsAlibabaQuarter,type AlibabaQuarterPlan} from './alibabaQuarterDisclosure';
import {financialFieldNames,type FinancialField} from './companyFinancialSupplement';
import {ordinaryOverviewKey,type OrdinaryOverviewData} from './ordinaryOverviewRead';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';

export function AlibabaQuarterImport({namespace,entry,data,active,onSaved}:{namespace:string;entry:OrdinarySecurity;data:OrdinaryOverviewData;active:boolean;onSaved:()=>void}){
 const key='nanfeng.alibaba-quarter.v1:'+ordinaryOverviewKey(namespace,entry);
 const [plan,setPlan]=useState<AlibabaQuarterPlan|null>(null),[confirmed,setConfirmed]=useState(false),[uncertain,setUncertain]=useState(false),[busy,setBusy]=useState(false),[error,setError]=useState('');
 const [recoveryRevision,setRecoveryRevision]=useState(0);
 const current=useRef({key,active,data});current.current={key,active,data};
 const alive=useRef(true),pending=useRef(false),restored=useRef(''),fileInput=useRef<HTMLInputElement>(null);
 useEffect(()=>{alive.current=true;return()=>{alive.current=false}},[]);
 const applies=()=>alive.current&&current.current.key===key;
 const writable=()=>applies()&&current.current.active&&!current.current.data.loading&&current.current.data.cashCaptureAllowed&&Boolean(current.current.data.financialCaptureAllowed);
 useEffect(()=>{setPlan(null);setConfirmed(false);setUncertain(false);setBusy(false);setError('');restored.current='';},[key]);
 // Public PDF only. The byte-exact original and first observation survive page
 // changes/restart, so uncertain retries cannot create a different snapshot.
 function checkpoint(p:AlibabaQuarterPlan,unknown:boolean){
  const raw=p.original.fact.document as number[];let binary='';for(let i=0;i<raw.length;i+=8192)binary+=String.fromCharCode(...raw.slice(i,i+8192));
  localStorage.setItem(key,JSON.stringify({version:1,pdf:btoa(binary),collected:p.original.fact.collected_ms,cashId:p.cash.id,supplementId:p.supplement.id,unknown}));
 }
 useEffect(()=>{
  if(!active||data.loading||!data.cash||!data.financial||!data.research||restored.current===key||pending.current)return;
  restored.current=key;let cancelled=false;
  void(async()=>{const raw=localStorage.getItem(key);if(!raw)return;pending.current=true;setBusy(true);if(raw.length>700000)throw Error('季度恢复点超出范围。');const r=JSON.parse(raw);
   if(r.version!==1||typeof r.pdf!=='string'||typeof r.unknown!=='boolean'||!Number.isSafeInteger(r.collected))throw Error('季度恢复点无法核对。');
   const p=await buildAlibabaQuarter(data,Uint8Array.from(atob(r.pdf),c=>c.charCodeAt(0)),r.collected);
   if(p.cash.id!==r.cashId||p.supplement.id!==r.supplementId)throw Error('原季度候选与当前更正链不同，请重新选择原件核对。');
   if(!cancelled&&applies()){setPlan(p);setUncertain(r.unknown);setConfirmed(false);}
  })().catch(e=>{if(!cancelled&&applies())setError(e instanceof Error?e.message:String(e))}).finally(()=>{pending.current=false;if(applies())setBusy(false);if(cancelled&&alive.current)setRecoveryRevision(v=>v+1)});return()=>{cancelled=true;restored.current=''};
 },[key,active,data.loading,recoveryRevision]);
 async function select(file:File|undefined){
  if(!file||pending.current||!writable())return;pending.current=true;setBusy(true);setError('');
  try{if(file.size!==alibabaQuarterSource.bytes)throw Error('文件与已核对的阿里季度官方PDF不一致。');
   const p=await buildAlibabaQuarter(data,new Uint8Array(await file.arrayBuffer()),Date.now());if(!writable())return;
   checkpoint(p,false);setPlan(p);setConfirmed(false);setUncertain(false);
  }catch(e){if(applies())setError(e instanceof Error?e.message:String(e))}finally{pending.current=false;if(applies())setBusy(false)}
 }
 async function save(){
  if(!plan||!confirmed||pending.current||!writable())return;pending.current=true;setBusy(true);setError('');
  try{checkpoint(plan,true);setUncertain(true);await saveAlibabaQuarter(namespace,entry,data,plan,invoke,writable,true);
   // Remove recovery only after every original/cash/supplement is read back.
   localStorage.removeItem(key);if(applies()){setPlan(null);setConfirmed(false);setUncertain(false);onSaved();}
  }catch(e){if(applies())setError(e instanceof Error?e.message:String(e))}finally{pending.current=false;if(applies())setBusy(false)}
 }
 if(!supportsAlibabaQuarter(entry))return null;
 return <details className="workspace-form-layout"><WorkspaceDisclosureSummary>导入阿里季度原件</WorkspaceDisclosureSummary>
  {!plan&&<><p>2026年6月季度官方PDF</p><input ref={fileInput} hidden type="file" aria-label="阿里季度官方PDF" accept="application/pdf,.pdf" disabled={!writable()||busy} onChange={e=>void select(e.target.files?.[0])}/><WorkspaceFormActions><button type="button" disabled={!writable()||busy} onClick={()=>fileInput.current?.click()}>选择官方PDF</button></WorkspaceFormActions></>}
  {plan&&<section aria-label="阿里季度待确认财报">
   <WorkspaceRecordFields rows={[["期间","2026-04-01 至 2026-06-30 · 独立季度"],["原件发布日期","2026-08-20 · 香港，仅披露日期"],["可用时间边界","2026-08-21 00:00 香港时间（保守取次日零时，非精确发布时刻）"],["报告口径","人民币 · 合并US GAAP · 普通股"],["经营现金流（CNY）",plan.cash.operating!],["完整现金资本支出（CNY）",plan.cash.cash_capex!],["同期稀释股数（股）",plan.cash.diluted_shares!],["稀释每股盈利（CNY/普通股）",plan.supplement.values.diluted_eps??'当前更正未保留该字段'],...(['total_assets','total_liabilities','total_equity','current_assets','current_liabilities','cash_equivalents'] as FinancialField[]).map(field=>[`${field==='total_equity'?'股东权益合计':financialFieldNames[field]}（CNY）`,plan.supplement.values[field]??'当前更正未保留该字段'] as [string,string])]}/>
   <p>资本支出采用原件第14页完整口径。发行人调整后自由现金流另有调整，未代入标准计算；股份未换算为ADS。此单季度不足以组成TTM。</p>
   <p>资产负债取自第19—20页2026年6月30日人民币列。股东权益不含非控股权益和夹层权益；已有手工更正与主动移除项保留。</p>
   <label className="earnings-capture-confirm"><input type="checkbox" aria-label="已核对阿里季度原件及口径" disabled={busy||!active} checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>已核对原件、期间、金额与股份口径</label>
   <WorkspaceFormActions><button type="button" disabled={!confirmed||busy||!writable()} onClick={()=>void save()}>{uncertain?'核对并继续同一季度记录':'确认保存季度财报'}</button>{!uncertain&&<button type="button" disabled={busy} onClick={()=>{localStorage.removeItem(key);setPlan(null);setConfirmed(false);setError('')}}>取消本次导入</button>}</WorkspaceFormActions>
  </section>}
  {error&&<p role="alert">{error}</p>}
 </details>;
}
