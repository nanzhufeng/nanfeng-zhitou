import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import type {ReactNode} from 'react';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {cashOriginals,type CashCaptureFields,type CashCaptureDraft} from './cashCapture';
import {cashPeriodNames,cashQualityNames,cashScaleNames,cashShareScaleNames} from './CashSourceControls';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import type {useCashCapture} from './useCashCapture';
import './earnings-capture.css';
export function CashCapturePanel({value:c,data,active,sourceImport}:{sourceImport?:ReactNode;value:ReturnType<typeof useCashCapture>;data:OrdinaryOverviewData;active:boolean}){
 if(!data.cashCaptureAllowed&&c.stage==='edit'&&!data.loading)return null;
 const disabled=!active||c.busy||data.loading||!data.cashCaptureAllowed||c.stage!=='edit';
 const field=(label:string,key:Exclude<keyof CashCaptureFields,'incomeComparable'>,type='text')=><label key={key}>{label}<WorkspaceDateTimeField aria-label={label} type={type} step={type==='datetime-local'?'0.001':undefined} inputMode={['operating','cashCapex','dilutedShares','shareCompensation','netIncome','revenue'].includes(key)?'decimal':undefined} value={c.fields[key]} disabled={disabled} onChange={e=>c.setFields({[key]:e.target.value})}/></label>;
 const select=<K extends keyof CashCaptureFields>(label:string,key:K,options:Record<string,string>)=><label>{label}<select aria-label={label} value={String(c.fields[key])} disabled={disabled} onChange={e=>c.setFields({[key]:e.target.value})}>{Object.entries(options).map(([value,label])=><option key={value} value={value}>{label}</option>)}</select></label>;
 return <details className="financial-capture-panel earnings-capture-panel cash-capture-panel workspace-form-layout"><WorkspaceDisclosureSummary>记录财报快照</WorkspaceDisclosureSummary><section aria-label="财报快照录入">
  {sourceImport}<div className="financial-capture-fields" hidden={c.stage!=='edit'}><WorkspaceFormSection title="原文与时间"><label>归档原文<select aria-label="财报归档原文" value={c.fields.source} disabled={disabled} onChange={e=>c.setFields({source:e.target.value})}><option value="">选择已归档的同证券原文</option>{cashOriginals(data).map((o,i)=><option key={o.id} value={o.id}>{o.title||o.canonical_source?.archive||o.canonical_source?.url||`原文 ${i+1}`}</option>)}</select></label>{field('财报来源标注时间（UTC）','observed','datetime-local')}{field('财报发布时间（UTC，可留空）','published','datetime-local')}</WorkspaceFormSection>
  <WorkspaceFormSection title="期间与口径">{select('财报期间类型','kind',cashPeriodNames)}{field('原文财年标签','year')}{field('财报起始日','start','date')}{field('财报结束日','end','date')}{field('财年定义','definition')}{field('财报报告币种','currency')}{field('财报会计口径','accounting')}{field('同期股份与拆股口径','shares')}{field('财报供应商名称','provider')}{select('财报金额单位','amountScale',cashScaleNames)}{select('财报股数单位','shareScale',cashShareScaleNames)}<label className="earnings-capture-confirm"><input type="checkbox" aria-label="净利润与现金流合并范围可比" checked={c.fields.incomeComparable} disabled={disabled} onChange={e=>c.setFields({incomeComparable:e.target.checked})}/>已核对净利润与现金流合并范围可比</label></WorkspaceFormSection>
  <WorkspaceFormSection title="原始财报数值">{select('财报来源状态','quality',cashQualityNames)}{field('经营现金流原值','operating')}{field('现金资本支出原值（支出正数）','cashCapex')}{field('同期稀释加权平均股数原值','dilutedShares')}{field('股权激励原值','shareCompensation')}{field('净利润原值','netIncome')}{field('收入原值','revenue')}</WorkspaceFormSection>
  <p>按所选金额和股数单位逐项填写。缺失留空，不能用期末股数替代同期加权股数，也不把公司调整后自由现金流填入经营现金流。</p></div>
  {c.draft&&<CashCaptureReview draft={c.draft}/>}
  {['preview','unknown'].includes(c.stage)&&<label className="earnings-capture-confirm"><input type="checkbox" aria-label="已核对财报原文与全部口径" checked={c.confirmed} disabled={c.busy||!active} onChange={e=>c.setConfirmed(e.target.checked)}/>已核对财报原文、时间、期间及以上全部口径</label>}
  <WorkspaceFormActions>{c.stage==='edit'&&<button type="button" disabled={disabled} onClick={()=>void c.prepare()}>核对待保存财报</button>}{c.stage==='preview'&&<><button type="button" disabled={c.busy||!active||!data.cashCaptureAllowed||data.loading||!c.confirmed} onClick={()=>void c.save()}>确认记录财报快照</button><button type="button" disabled={c.busy} onClick={c.cancel}>返回修改财报</button></>}{c.stage==='unknown'&&<><button type="button" disabled={c.busy||!active} onClick={()=>void c.lookup()}>核对财报保存结果</button><button type="button" disabled={c.busy||!active||!data.cashCaptureAllowed||data.loading||!c.confirmed} onClick={()=>void c.save()}>重试同一财报记录</button></>}{c.stage==='saved'&&<button type="button" disabled={c.busy||!active||!data.cashCaptureAllowed} onClick={c.next}>继续记录财报</button>}{c.stage==='restoring'&&<button type="button" disabled={c.busy||!active||data.loading} onClick={()=>void c.restore()}>重新核对恢复内容</button>}</WorkspaceFormActions>
  <p className="earnings-capture-feedback" aria-live="polite" role={c.stage==='unknown'||c.stage==='restoring'?'alert':'status'}>{c.message||'先归档原文，再保存人工核对的实际财报字段；不补造历史。'}</p>
 </section></details>;
}

function CashCaptureReview({draft:d}:{draft:CashCaptureDraft}){
 return <section className="earnings-capture-review" aria-label="待保存财报快照"><h4>核对记录 · {cashQualityNames[d.quality]}</h4>
  <WorkspaceRecordFields rows={[["期间",`${cashPeriodNames[d.period.kind]} · ${d.period.start} 至 ${d.period.end}`],["报告币与金额单位",`${d.series.currency} · ${cashScaleNames[d.amount_scale]}`],["股数单位",cashShareScaleNames[d.share_scale]],["利润与现金流范围",d.series.income_comparable?'已声明可比':'未声明可比，相关比值不计算']]}/>
  <WorkspaceRecordFields metrics rows={[["经营现金流",d.operating??'未知'],["现金资本支出",d.cash_capex??'未知'],["同期稀释加权平均股数",d.diluted_shares??'未知'],["股权激励",d.share_compensation??'未知'],["净利润",d.net_income??'未知'],["收入",d.revenue??'未知']]}/>
  <details><WorkspaceDisclosureSummary>原文口径、时间与记录标识</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["财年定义",d.series.fiscal_definition],["会计口径",d.series.accounting_basis],["股份口径",d.series.share_basis],["供应商",d.series.provider],["来源标注（UTC）",new Date(d.observed_ms).toISOString()],["来源发布（UTC）",d.published_ms===null?'未提供':new Date(d.published_ms).toISOString()],["本机取得时间","保存时记录；重试保留首次时间"],["原件记录",d.source_record],["原件摘要",d.document_sha256],["快照记录",d.id]]}/></details>
 </section>;
}
