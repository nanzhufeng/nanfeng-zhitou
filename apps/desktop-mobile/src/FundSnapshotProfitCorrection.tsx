import {useEffect,useRef,useState} from 'react';
import {validateSnapshot,type FundSnapshot} from './fundSnapshot';
import {currentFundSnapshots,readFundSnapshots,saveFundSnapshots,verifySnapshotEvidence,type SavedFundSnapshot,type SnapshotRequest} from './fundSnapshotStore';
import {WorkspacePageHeading} from './WorkspacePageHeading';
import {useMobileBack} from './mobileBack';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {useJournalDraft} from './JournalDraftState';

/** Revise profit evidence through the existing immutable account-original writer. */
export function FundSnapshotProfitCorrection({saved,existing,request,readonly,onBack,onSaved,active=true}:{saved:SavedFundSnapshot;existing:SavedFundSnapshot[];request:SnapshotRequest;readonly:boolean;onBack:()=>void;onSaved:()=>Promise<void>;active?:boolean}){
 const [draft,setDraft]=useState<FundSnapshot>(()=>structuredClone(saved.snapshot));
 const [preview,setPreview]=useState(false),[confirmed,setConfirmed]=useState(false),[busy,setBusy]=useState(false),[error,setError]=useState('');
 const alive=useRef(true);useEffect(()=>{alive.current=true;return()=>{alive.current=false}},[]);
 useJournalDraft(true,busy);
 function update(change:(old:FundSnapshot)=>FundSnapshot){setDraft(change);setPreview(false);setConfirmed(false);setError('')}
 async function prepare(){setError('');try{validateSnapshot(draft);await verifySnapshotEvidence(draft);if(alive.current){setPreview(true);setConfirmed(false)}}catch(e){if(alive.current)setError(e instanceof Error?e.message:'收益核对失败')}}
 async function save(){
  if(!preview||!confirmed||busy||readonly)return;setBusy(true);setError('');
  try{
   const latest=await readFundSnapshots(request,existing),current=currentFundSnapshots(latest).find(s=>s.account===saved.account);
   if(!current||current.id!==saved.id||current.sha256!==saved.sha256)throw Error('资料已更新，请返回后重新核对当前收益');
   validateSnapshot(draft);await saveFundSnapshots(request,[draft],latest,()=>{});
   if(alive.current)await onSaved();
  }catch(e){if(alive.current)setError(e instanceof Error?e.message:'收益保存未完成')}
  finally{if(alive.current)setBusy(false)}
 }
 function back(){if(busy)return;if(preview){setPreview(false);setConfirmed(false)}else onBack()}
 useMobileBack(active,back,30);
 const summaryFields=[['held','渠道持仓收益'],['cumulative','渠道累计收益'],['cumulativeCapital','累计投入本金']] as const;
 const rowFields=[['held','持仓收益'],['cumulative','累计收益'],['cumulativeCapital','累计投入本金']] as const;
 return <section className="fund-snapshot-import workspace-form-layout" aria-label="补全已存基金收益">
  <WorkspacePageHeading title="补全收益" onBack={back} backLabel={preview?"返回收益编辑":"返回截图校准"}/><p>{draft.channel} · {draft.asOf}</p>
  <fieldset className="fund-snapshot-fields" disabled={busy||readonly}>
   {!preview?<><section className="fund-calibration-row"><h3>渠道收益汇总</h3>{summaryFields.map(([key,label])=><label key={key}>{label}<input aria-label={label} inputMode="decimal" value={draft.profitSummary?.[key]??''} onChange={e=>{const value=e.target.value;update(old=>({...old,profitSummary:{...old.profitSummary,[key]:value||undefined}}))}}/></label>)}</section>
   {draft.rows.map((row,index)=><section key={row.code} className="fund-calibration-row"><h3>{row.name}</h3>{rowFields.map(([key,label])=><label key={key}>{label}<input aria-label={`${index+1} ${label}`} inputMode="decimal" value={row[key]??''} onChange={e=>{const value=e.target.value;update(old=>({...old,rows:old.rows.map((r,i)=>i===index?{...r,[key]:value||undefined}:r)}))}}/></label>)}</section>)}
   <details><summary>原始截图</summary>{draft.sources.map(s=><figure key={s.sha256}>{s.image&&<img className="fund-calibration-image" src={s.image} alt={s.name}/>}<figcaption>{s.name}</figcaption></figure>)}</details>
   <WorkspaceFormActions><button className="form-primary" type="button" onClick={()=>void prepare()}>预览收益修正</button><button type="button" onClick={onBack}>取消</button></WorkspaceFormActions></>:<>
    <section className="fund-calibration-row"><h3>渠道收益汇总</h3><dl>{summaryFields.map(([key,label])=><div key={key}><dt>{label}</dt><dd>{draft.profitSummary?.[key]??'—'}</dd></div>)}</dl></section>
    {draft.rows.map(row=><section className="fund-calibration-row" key={row.code}><h3>{row.name}</h3><dl>{rowFields.map(([key,label])=><div key={key}><dt>{label}</dt><dd>{row[key]??'—'}</dd></div>)}</dl></section>)}
    <label><input type="checkbox" aria-label="确认收益修正" checked={confirmed} onChange={e=>setConfirmed(e.target.checked)}/>已核对原图收益</label>
    <WorkspaceFormActions><button className="form-primary" type="button" disabled={!confirmed} onClick={()=>void save()}>保存收益修正</button><button type="button" onClick={()=>{setPreview(false);setConfirmed(false)}}>继续修改</button></WorkspaceFormActions>
   </>}
  </fieldset>
  {error&&<p role="alert">{error}</p>}
 </section>;
}
