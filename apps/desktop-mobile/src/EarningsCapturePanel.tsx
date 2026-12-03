import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {estimateOriginals,type EstimateCaptureFields} from './earningsCapture';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
import type {useEarningsCapture} from './useEarningsCapture';
import {earningsAccountingLabel,earningsFiscalLabel,earningsUnitLabel} from './earningsSourceLabels';
import './earnings-capture.css';
const qualityNames={available:'可读',missing:'缺失',stale:'过期',conflict:'冲突',unavailable:'不可用'};
export function EarningsCapturePanel({value:c,data,active}:{value:ReturnType<typeof useEarningsCapture>;data:OrdinaryOverviewData;active:boolean}){
 if(!data.estimateCaptureAllowed&&c.stage==='edit'&&!data.loading)return null;
 const disabled=c.busy||!active||data.loading||!data.estimateCaptureAllowed||c.stage!=='edit';
 const field=(label:string,key:keyof EstimateCaptureFields,type='text')=><label key={key}>{label}<WorkspaceDateTimeField aria-label={label} type={type} step={type==='datetime-local'?'0.001':undefined} inputMode={key==='value'?'decimal':key==='analysts'?'numeric':undefined} value={c.fields[key]} disabled={disabled} onChange={e=>c.setFields({[key]:e.target.value})}/></label>;
 return <details className="financial-capture-panel earnings-capture-panel workspace-form-layout"><WorkspaceDisclosureSummary>记录预期快照</WorkspaceDisclosureSummary><section aria-label="预期快照录入">
  <div className="financial-capture-fields" hidden={c.stage!=='edit'}><WorkspaceFormSection title="原文与时间">
   <label>归档原文<select aria-label="快照归档原文" value={c.fields.source} disabled={disabled} onChange={e=>c.setFields({source:e.target.value})}><option value="">选择已归档的同证券原文</option>{estimateOriginals(data).map((source,index)=><option key={source.id} value={source.id}>{source.title||source.canonical_source?.archive||source.canonical_source?.url||`原文 ${index+1}`}</option>)}</select></label>
   {field('来源标注时间（UTC）','observed','datetime-local')}{field('来源发布时间（UTC，可留空）','published','datetime-local')}{field('来源日期时区（IANA）','timezone')}
  </WorkspaceFormSection>
  <WorkspaceFormSection title="财年与报告口径"><label>预期指标<select aria-label="快照预期指标" value={c.fields.metric} disabled={disabled} onChange={e=>c.setFields({metric:e.target.value as 'eps'|'revenue'})}><option value="eps">每股盈利</option><option value="revenue">收入</option></select></label>{field('原文财年标签','year')}{field('财年结束日','end','date')}{field('供应商财年定义','definition')}{field('原文报告币种','currency')}{field('原文数值单位','unit')}{field('会计口径','accounting')}{field('股份与拆股口径','shares')}{field('供应商名称','provider')}</WorkspaceFormSection>
  <WorkspaceFormSection title="原始观测"><label>来源状态<select aria-label="快照来源状态" value={c.fields.quality} disabled={disabled} onChange={e=>c.setFields({quality:e.target.value as EstimateCaptureFields['quality']})}>{Object.entries(qualityNames).map(([value,name])=><option key={value} value={value}>{name}</option>)}</select></label>{field('原始预期值','value')}{field('分析师人数（可留空）','analysts')}</WorkspaceFormSection></div>
  {c.draft&&<section className="earnings-capture-review" aria-label="待保存快照"><h4>核对记录</h4><WorkspaceRecordFields rows={[["指标与财年",`${c.draft.series.metric==='eps'?'每股盈利':'收入'} · ${earningsFiscalLabel(c.draft.series.fiscal_year)}`],["原始数值",`${c.draft.value??'未知'} · ${earningsUnitLabel(c.draft.series.unit)}`],["报告币种",c.draft.series.currency],["财年结束",c.draft.series.fiscal_end],["来源状态",qualityNames[c.draft.quality]],["会计口径",earningsAccountingLabel(c.draft.series.accounting_basis)],["供应商",c.draft.series.provider],["来源标注（UTC）",new Date(c.draft.observed_ms).toISOString()],["来源发布（UTC）",c.draft.published_ms===null?'未提供':new Date(c.draft.published_ms).toISOString()],["分析师人数",c.draft.analyst_count===null?'未提供':String(c.draft.analyst_count)],["本机取得时间","保存时记录；重复核对保留首次时间"]]}/><details><WorkspaceDisclosureSummary>原文口径与记录标识</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["财年定义",c.draft.series.fiscal_definition],["原会计口径",c.draft.series.accounting_basis],["股份与拆股口径",c.draft.series.share_basis],["来源日期时区",c.draft.series.timezone],["原文单位",c.draft.series.unit],["原件记录",c.draft.source_record],["原件摘要",c.draft.document_sha256],["快照记录",c.draft.id]]}/></details></section>}
  {['preview','unknown'].includes(c.stage)&&<label className="earnings-capture-confirm"><input type="checkbox" checked={c.confirmed} disabled={c.busy||!active} onChange={e=>c.setConfirmed(e.target.checked)}/>已核对原文、时间与以上全部口径</label>}
  <WorkspaceFormActions>
   {c.stage==='edit'&&<button type="button" disabled={disabled} onClick={()=>void c.prepare()}>核对待保存内容</button>}
   {c.stage==='preview'&&<><button type="button" disabled={c.busy||!active||data.loading||!data.estimateCaptureAllowed||!c.confirmed} onClick={()=>void c.save()}>确认记录快照</button><button type="button" disabled={c.busy} onClick={c.cancel}>返回修改</button></>}
   {c.stage==='unknown'&&<><button type="button" disabled={c.busy||!active} onClick={()=>void c.lookup()}>核对保存结果</button><button type="button" disabled={c.busy||!active||data.loading||!data.estimateCaptureAllowed||!c.confirmed} onClick={()=>void c.save()}>重试同一记录</button></>}
   {c.stage==='saved'&&<button type="button" disabled={c.busy||!active||data.loading||!data.estimateCaptureAllowed} onClick={c.next}>继续记录</button>}
  </WorkspaceFormActions>
  <p className="earnings-capture-feedback" role={c.stage==='unknown'?'alert':'status'} aria-live="polite">{c.message||'原文需先归档。记录仅保存原始观测，不补造历史或替代原文核对。'}</p>
 </section></details>;
}
