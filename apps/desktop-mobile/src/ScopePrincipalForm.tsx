import {useEffect,useRef,useState} from 'react';
import {PrincipalHistoryFields} from './PrincipalHistoryFields';
import type {PrincipalHistory} from './principalHistory';
import {useJournalDraft} from './JournalDraftState';
import {assetMoney} from './assetMoney';
import {exact,exactText} from './mixedFactorsRead';

export type PrincipalRecord={id:string;owner:string;scope:{id:string};currency:string;history:PrincipalHistory;evidence:string;recorded_ms:number};
export type PrincipalHistoryRead={scope_id:string;currency:string;records:PrincipalRecord[]};
type Pending={id:string;scope_id:string;currency:string;history:PrincipalHistory;evidence:string};
const same=(r:PrincipalRecord,p:Pending)=>r.id===p.id&&r.scope.id===p.scope_id&&r.currency===p.currency&&r.evidence===p.evidence&&r.history.start_date===p.history.start_date&&r.history.through_date===p.history.through_date&&exactText(exact(r.history.opening))===exactText(exact(p.history.opening))&&r.history.flows.length===p.history.flows.length&&r.history.flows.every((f,i)=>f.date===p.history.flows[i].date&&exactText(exact(f.amount))===exactText(exact(p.history.flows[i].amount)));
export function ScopePrincipalForm({scopeId,request,onSaved,onDraftChange}:{scopeId:string;onSaved:()=>void;onDraftChange?:(dirty:boolean)=>void;request:(r:Record<string,unknown>)=>Promise<unknown>}){
 const [history,setHistory]=useState<PrincipalHistory>(),[currency,setCurrency]=useState('CNY'),[evidence,setEvidence]=useState(''),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[error,setError]=useState('');
 const [records,setRecords]=useState<PrincipalRecord[]|null>(null),[pending,setPending]=useState<Pending|null>(null);
 const draftId=useRef(crypto.randomUUID().replaceAll('-',''));
 const mounted=useRef(true),generation=useRef(0),drafts=useRef<Record<string,{history?:PrincipalHistory;evidence:string}>>({});
 useEffect(()=>{mounted.current=true;return()=>{mounted.current=false;generation.current++}},[]);
 const dirty=!!history||!!evidence||!!pending||Object.values(drafts.current).some(d=>d.history||d.evidence);
 useJournalDraft(dirty,!!pending,'本金来源');
 useEffect(()=>{onDraftChange?.(dirty||busy)},[dirty,busy,onDraftChange]);
 useEffect(()=>()=>onDraftChange?.(false),[onDraftChange]);
 const valid=(g:number)=>mounted.current&&g===generation.current;
 function clear(){draftId.current=crypto.randomUUID().replaceAll('-','');delete drafts.current[currency];setHistory(undefined);setEvidence('');setConfirmed(false);setPending(null);setError('')}
 async function readHistory(){
  const g=++generation.current;setBusy(true);setError('');
  try{
   const reply=await request({action:'account_principal_history',scope_id:scopeId,currency}) as {account_principal_history?:PrincipalHistoryRead}|undefined;
   if(!valid(g))return;
   const value=reply?.account_principal_history;
   if(!value||value.scope_id!==scopeId||value.currency!==currency||!Array.isArray(value.records)||value.records.some(r=>r.scope.id!==scopeId||r.currency!==currency)||new Set(value.records.map(r=>r.id)).size!==value.records.length)throw Error('本金历史范围不一致，请重试。');
   setRecords(value.records);
   if(pending){const found=value.records.find(r=>r.id===pending.id);
    if(found){if(!same(found,pending))throw Error('本次本金记录内容不一致，请保留草稿核对原资料。');clear();onSaved()}
    else{setPending(null);setConfirmed(false);setError('未找到本次本金记录，草稿已保留；请重新核对后确认。')}
   }
  }catch(e){if(valid(g))setError(String(e))}finally{if(valid(g))setBusy(false)}
 }
 async function save(){
  if(!history||pending||busy||!confirmed)return;
  const p:Pending={id:draftId.current,scope_id:scopeId,currency,history:structuredClone(history),evidence};
  const g=++generation.current;setPending(p);setBusy(true);setError('');
  try{const reply=await request({action:'account_principal_record',...p,confirmed:true}) as {account_principal_record?:PrincipalRecord}|undefined;
   if(!valid(g))return;const r=reply?.account_principal_record;if(!r||!same(r,p))throw Error('尚未取得内容一致的本金回执，请核对本次记录。');
   setRecords(old=>[r,...(old??[]).filter(v=>v.id!==r.id)]);clear();onSaved();
  }catch(e){if(valid(g))setError(String(e))}finally{if(valid(g))setBusy(false)}
 }
 function useRecord(r:PrincipalRecord){setHistory(structuredClone(r.history));setEvidence(r.evidence);setConfirmed(false);setError('')}
 return <details className="scope-principal-form"><summary>当前完整范围的本金来源</summary>
  <p>本金涵盖当前范围的全部渠道和现金。每次确认保留原记录，修订后形成新版本。</p>
  {pending&&<div className="scope-recovery"><p>本金保存结果待核对，当前草稿已保留。</p><button type="button" disabled={busy} onClick={()=>void readHistory()}>核对本次本金记录</button></div>}
  <fieldset disabled={busy||!!pending}>
   <label>本金币种<select aria-label="本金币种" value={currency} onChange={e=>{generation.current++;drafts.current[currency]={history,evidence};const next=drafts.current[e.target.value];setCurrency(e.target.value);setConfirmed(false);setRecords(null);setHistory(next?.history);setEvidence(next?.evidence??'');setError('')}}><option>CNY</option><option>USD</option><option>HKD</option></select></label>
   <button type="button" onClick={()=>void readHistory()}>读取本金历史</button>
   {records&&<section aria-label="已确认本金历史" className="scope-principal-history">{records.length===0?<p>当前范围与币种尚无已确认本金。</p>:records.map((r,i)=><details key={r.id}><summary>{i===0?'最新记录':'历史记录'} · {r.history.through_date}</summary><dl><div><dt>起点日期</dt><dd>{r.history.start_date}</dd></div><div><dt>起点本金</dt><dd>{assetMoney(r.history.opening)} {r.currency}</dd></div></dl>{r.history.flows.map((f,n)=><p key={n}>{f.date} · {assetMoney(f.amount)} {r.currency}</p>)}<p>{r.evidence}</p><p>确认时间：{new Date(r.recorded_ms).toLocaleString('zh-CN')}</p><button type="button" onClick={()=>useRecord(r)}>以此记录填写</button></details>)}</section>}
   <button type="button" disabled={!dirty} onClick={()=>{drafts.current={};clear()}}>清空本金草稿</button>
   <PrincipalHistoryFields required value={history} onChange={v=>{setHistory(v);setConfirmed(false)}}/>
   <label>本金资料与核对依据<input aria-label="本金资料与核对依据" value={evidence} maxLength={2000} onChange={e=>{setEvidence(e.target.value);setConfirmed(false)}}/></label>
   <label><input aria-label="确认本金范围与日期" type="checkbox" checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>我已核对全部渠道、现金、本金起点及每笔投入日期</label>
   <button type="button" disabled={busy||!history?.through_date||!evidence.trim()||!confirmed} onClick={()=>void save()}>确认本金来源</button>
  </fieldset>{error&&<p role="alert">{error}</p>}
 </details>
}
