import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import './financial-source-sections.css';
import {earningsAccountingLabel,earningsUnitLabel} from './earningsSourceLabels';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {earningsSeriesKey} from './earningsRevisionRead';
import type {useEarningsRevision} from './useEarningsRevision';
import './earnings-read-controls.css';
export function EarningsReadControls({value:c}:{value:ReturnType<typeof useEarningsRevision>}){
 return <section className="earnings-read-controls financial-source-block workspace-form-layout" aria-label="预期修正读取口径">
  <WorkspaceFormSection title="修正读取口径">
   <label>供应商与会计口径<select aria-label="预期来源口径" value={c.selected?earningsSeriesKey(c.selected):''} disabled={c.busy||c.options.length<2} onChange={e=>c.setValues({series:e.target.value,nearZero:''})}><option value="">请选择明确口径</option>{c.options.map(s=><option key={earningsSeriesKey(s)} value={earningsSeriesKey(s)}>{s.provider} · {s.currency} · {earningsUnitLabel(s.unit)} · {earningsAccountingLabel(s.accounting_basis)} · {s.fiscal_end}</option>)}</select></label>
   <label>近零阈值 · {c.unit}<input aria-label="预期近零阈值" inputMode="decimal" value={c.values.nearZero} disabled={c.busy||!c.selected} onChange={e=>c.setValues({nearZero:e.target.value})}/></label>
   <label>估计时点（UTC）<WorkspaceDateTimeField aria-label="预期估计时点 UTC" type="datetime-local" step="0.001" value={c.values.asof} disabled={c.busy||!c.selected} onChange={e=>c.setValues({asof:e.target.value})}/></label>
   <label>知识截止（UTC）<WorkspaceDateTimeField aria-label="预期知识截止 UTC" type="datetime-local" step="0.001" value={c.values.known} disabled={c.busy||!c.selected} onChange={e=>c.setValues({known:e.target.value})}/></label>
  </WorkspaceFormSection>
  <p>目标日只向前寻找，最多回退7个自然日。30日每股盈利标签采用初始规则：轻微0.5%，显著2%；其他窗口不套用该标签。</p>
  <WorkspaceFormActions><button type="button" className="form-primary" disabled={!c.ready} onClick={()=>void c.read()}>读取所选口径修正</button></WorkspaceFormActions>
  <div className="earnings-query-feedback" role={c.error?'alert':'status'} aria-live="polite">{c.error?(c.error+(c.bundle?' 已核对的原结果仍保留。':'')):c.busy?'正在核对已保存快照…':c.bundle?'':c.validation}</div>
 </section>;
}
