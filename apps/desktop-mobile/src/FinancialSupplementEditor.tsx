import {readOrdinaryOverview} from './ordinaryOverviewTransport';
import {cashPeriodNames,cashScaleNames} from './CashSourceControls';
import {useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import {checkedOrdinaryOverview,type OrdinaryOverviewData} from './ordinaryOverviewRead';
import type {CashSnapshot} from './cashQualityRead';
import {cashCanonical} from './cashQualityRead';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {financialFieldNames,financialFieldLabel,financialTip,financialSupplementId,buildFinancialSupplement,checkedFinancialSupplementView,type FinancialField,type FinancialSupplementDraft,type EpsBasis} from './companyFinancialSupplement';

type State={base:string|null;fields:Partial<Record<FinancialField,string>>;eps:EpsBasis;draft:FinancialSupplementDraft|null;stage:'edit'|'preview'|'unknown'|'saved'};
const equal=(a:unknown,b:unknown)=>cashCanonical(a)===cashCanonical(b);
export function FinancialSupplementEditor({parent,data,namespace,entry,active,onSaved}:{parent:CashSnapshot;data:OrdinaryOverviewData;namespace:string;entry:OrdinarySecurity;active:boolean;onSaved:()=>void}){
 const key=`nanfeng.financial-supplement.v1:${data.key}:${parent.id}`;
 const fresh=():State=>{const latest=data.financial?financialTip(data.financial,parent.id):null;return {base:latest?.draft.id??null,fields:latest?.draft.values??{},eps:latest?.draft.eps??{accounting:'reported',unit:'currency_per_share'},draft:null,stage:'edit'};};
 const [state,setState]=useState<State>(()=>{try{const raw=localStorage.getItem(key);if(raw&&raw.length<=16384){const v=JSON.parse(raw);if(v.version===1&&v.state&&(v.state.base===null||typeof v.state.base==='string'&&/^[a-f0-9]{32}$/.test(v.state.base))&&['edit','preview','unknown','saved'].includes(v.state.stage)&&v.state.fields&&typeof v.state.fields==='object'&&Object.entries(v.state.fields).every(([k,v])=>Object.hasOwn(financialFieldNames,k)&&typeof v==='string'&&v.length<=96)&&['reported','adjusted'].includes(v.state.eps?.accounting)&&['currency_per_share','hundredths_currency_per_share'].includes(v.state.eps?.unit)){return {...v.state,stage:v.state.stage==='preview'?'preview':v.state.stage==='edit'?'edit':'unknown'};}}}catch{}return fresh();});
 const [busy,setBusy]=useState(false),[confirmed,setConfirmed]=useState(false),[message,setMessage]=useState(''),[group,setGroup]=useState('资产负债');
 const mounted=useRef(true),current=useRef({active,key});current.current={active,key};
 useEffect(()=>{mounted.current=true;return()=>{mounted.current=false}},[]);
 const allowed=active&&!busy&&!data.loading&&data.financialCaptureAllowed===true&&Boolean(data.financial&&data.cash);
 function commit(next:State){let retained=true;try{localStorage.setItem(key,JSON.stringify({version:1,state:next}));}catch{retained=false;if(mounted.current)setMessage('本机输入恢复点未能保存，请保留当前页面。');}if(mounted.current)setState(next);return retained;}
 function notice(text:string){if(mounted.current)setMessage(text);}
 async function validateDraft(d:FinancialSupplementDraft){
  if(!data.financial||!data.cash||d.cash_snapshot_id!==parent.id||!equal(d.scope,parent.series.scope))throw Error('补充内容与当前财报来源不一致。');
  const {id,...body}=d;if(id!==await financialSupplementId(body))throw Error('待核对记录标识与内容不一致。');
  const existing=data.financial.supplements.find(p=>p.draft.id===d.id);
  if(existing){if(!equal(existing.draft,d))throw Error('保存记录与本次内容不一致。');return;}
  const now=Date.now();
  if(!checkedFinancialSupplementView({...data.financial,checked_ms:now,supplements:[...data.financial.supplements,{draft:d,recorded_ms:now}]},data.cash))throw Error('来源或上一记录已变化，请核对保存结果与最新财报。');
 }
 async function prepare(){if(!allowed||state.stage!=='edit'||!data.financial)return;setBusy(true);setMessage('');try{if((financialTip(data.financial,parent.id)?.draft.id??null)!==state.base)throw Error('原补充记录已更新，当前输入保留；请核对最新内容后继续。');const draft=await buildFinancialSupplement(parent,data.financial,state.fields,state.eps);if(current.current.active&&current.current.key===key){commit({...state,draft,stage:'preview'});setConfirmed(false);}}catch(e){notice(e instanceof Error?e.message:'请核对同份原件。');}finally{if(mounted.current)setBusy(false);}}
 async function save(){if(!allowed||!confirmed||!state.draft||!['preview','unknown'].includes(state.stage))return;setBusy(true);const draft=state.draft;let submitted=false;try{
  await validateDraft(draft);if(!current.current.active||current.current.key!==key)return;
  if(data.financial?.supplements.some(p=>p.draft.id===draft.id)){commit({...state,stage:'saved'});notice('已核对同一补充记录，无需再次保存。');return;}
  if(!commit({...state,stage:'unknown'}))return;submitted=true;
  const response:any=await invoke('ordinary_financial_capture',{request:{namespace,security:ordinarySecurityDeclaration(entry),draft,confirmed:true}});
  const receipt=response?.financial_capture,point=receipt?.supplement;
  if(typeof receipt?.inserted!=='boolean'||!point||!equal(point.draft,draft)||!data.cash||!data.financial||!checkedFinancialSupplementView({...data.financial,checked_ms:Date.now(),supplements:[...data.financial.supplements,point]},data.cash))throw Error('保存回执无法核对。');
  commit({...state,stage:'saved'});notice('补充财报已保存并核对。');if(mounted.current&&current.current.key===key)onSaved();
 }catch(e){notice(submitted?'保存结果尚未核实，请先读取同一记录；重试不会新建另一条。':e instanceof Error?e.message:'请重新核对补充内容。');}finally{if(mounted.current)setBusy(false);}}
 async function lookup(){if(!active||busy||!state.draft)return;setBusy(true);try{const response=await readOrdinaryOverview({request:{namespace,security:ordinarySecurityDeclaration(entry)}}),checked=checkedOrdinaryOverview(namespace,entry,response);if(!checked.financial)throw Error();const point=checked.financial.supplements.find(p=>p.draft.id===state.draft!.id);if(!point){notice('尚未读到同一补充记录，原确认内容保留。');return;}if(!equal(point.draft,state.draft))throw Error();commit({...state,stage:'saved'});notice('已读回并核对同一补充记录。');if(mounted.current&&current.current.key===key)onSaved();}catch{notice('补充记录仍无法核对，原内容保留。');}finally{if(mounted.current)setBusy(false);}}
 const groups:[string,FinancialField[]][]=[['资产负债',['total_assets','total_liabilities','total_equity','current_assets','current_liabilities','cash_equivalents','total_debt']],['利润与现金流',['cost_of_revenue','gross_profit','operating_income','income_tax','investing_cash_flow','financing_cash_flow']],['每股盈利',['basic_eps','diluted_eps']]];
 return <details className="financial-supplement-editor workspace-form-layout"><WorkspaceDisclosureSummary>补充同份财报字段</WorkspaceDisclosureSummary>
  <p>金额沿本份财报的原币及单位；每股盈利使用独立的每股单位。缺失留空，更正会追加保存。</p>
  {state.stage==='edit'?<><WorkspaceSectionTabs label="补充字段分类" items={groups.map(([title])=>title)} value={group} onChange={setGroup} secondary/>{groups.map(([title,fields])=><div key={title} hidden={group!==title}><WorkspaceFormSection title={title}>{fields.map(field=><label key={field}>{financialFieldNames[field]}<input aria-label={financialFieldNames[field]} inputMode="decimal" value={state.fields[field]??''} maxLength={96} disabled={!allowed} onChange={event=>commit({...state,fields:{...state.fields,[field]:event.target.value}})}/></label>)}</WorkspaceFormSection></div>)}
   <div hidden={group!=='每股盈利'}><WorkspaceFormSection title="每股盈利口径"><label>每股盈利会计口径<select aria-label="每股盈利会计口径" disabled={!allowed} value={state.eps.accounting} onChange={e=>commit({...state,eps:{...state.eps,accounting:e.target.value as EpsBasis['accounting']}})}><option value="reported">原件披露口径</option><option value="adjusted">公司调整口径</option></select></label><label>每股盈利单位<select aria-label="每股盈利单位" disabled={!allowed} value={state.eps.unit} onChange={e=>commit({...state,eps:{...state.eps,unit:e.target.value as EpsBasis['unit']}})}><option value="currency_per_share">{parent.series.currency}/股</option><option value="hundredths_currency_per_share">百分之一{parent.series.currency}/股</option></select></label></WorkspaceFormSection></div></>:state.stage!=='saved'&&state.draft&&<><WorkspaceRecordFields rows={[["期间",`${cashPeriodNames[parent.period.kind]} · ${parent.period.start} 至 ${parent.period.end}`],["报告币与金额单位",`${parent.series.currency} · ${cashScaleNames[parent.amount_scale]}`]]}/><WorkspaceRecordFields rows={(Object.keys(financialFieldNames) as FinancialField[]).filter(field=>Object.hasOwn(state.draft!.values,field)).map(field=>[financialFieldLabel(field,parent.series.currency,state.draft!.eps),state.draft!.values[field]??'未提供'])}/>{state.draft.eps&&<p>每股盈利：{state.draft.eps.accounting==='reported'?'原件披露口径':'公司调整口径'}</p>}</>}
  {['preview','unknown'].includes(state.stage)&&<label><input type="checkbox" checked={confirmed} disabled={busy||!active} onChange={e=>setConfirmed(e.target.checked)}/>已核对同份财报原件、期间、单位及全部数值</label>}
  {state.stage==='edit'&&data.financial&&(financialTip(data.financial,parent.id)?.draft.id??null)!==state.base&&<WorkspaceFormActions><button type="button" disabled={!allowed} onClick={()=>{commit(fresh());setMessage('已载入最新补充记录，请重新核对。')}}>放弃当前输入并载入最新记录</button></WorkspaceFormActions>}
  <WorkspaceFormActions>{state.stage==='edit'&&<button type="button" disabled={!allowed} onClick={()=>void prepare()}>核对补充财报</button>}{state.stage==='preview'&&<><button type="button" disabled={!allowed||!confirmed} onClick={()=>void save()}>确认保存补充财报</button><button type="button" disabled={busy} onClick={()=>{commit({...state,stage:'edit',draft:null});setConfirmed(false)}}>返回修改补充内容</button></>}{state.stage==='unknown'&&<><button type="button" disabled={!active||busy} onClick={()=>void lookup()}>核对补充保存结果</button><button type="button" disabled={!allowed||!confirmed} onClick={()=>void save()}>重试同一补充记录</button></>}{state.stage==='saved'&&<button type="button" disabled={!allowed} onClick={()=>{commit(fresh());setConfirmed(false);setMessage('')}}>核对下一次更正</button>}</WorkspaceFormActions>
  {message&&<p role={state.stage==='unknown'?'alert':'status'}>{message}</p>}
 </details>;
}
