import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import type {ResearchComparison,ResearchPreview,ResearchView} from './ResearchPanel';
import {ResearchFactReview} from './ResearchFactReview';
import {researchTime,researchBranch} from './researchPresentation';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './research-editing-review.css';
export function ResearchBranchComparison({comparison}:{comparison:ResearchComparison}){
 const d=comparison.differences;
 return <section aria-label="研究分支比较结果" className="research-branch-result">
  <p className="research-editing-meta">{comparison.left.frozen_candidate.branch} · v{comparison.left.version} ↔ {comparison.right.frozen_candidate.branch} · v{comparison.right.version}</p>
  <div className="research-comparison-columns">{([['左侧版本',comparison.left],['右侧版本',comparison.right]] as const).map(([label,side])=><article key={label}><h4>{label}</h4><p>{side.frozen_candidate.title}</p><small>版本 {side.version} · {researchBranch(side.frozen_candidate.branch)}</small></article>)}</div>
  <p>标题{d.title_changed?'不同':'相同'} · 正文{d.body_changed?'不同':'相同'} · 期限{d.horizon_changed?'不同':'相同'} · 证据集{d.evidence_set_changed?'不同':'相同'}</p>
  <div className="research-comparison-columns"><p>仅左侧假设：{d.left_only_assumptions.join('；')||'无'}</p><p>仅右侧假设：{d.right_only_assumptions.join('；')||'无'}</p></div>
  <p className="research-editing-meta">核对时点：{researchTime(comparison.as_of_ms)}。这是两个已冻结分支的只读差异；不会合并、发布、选择结论或改写历史。</p>
  <details className="research-editing-technical"><WorkspaceDisclosureSummary>完整对照记录</WorkspaceDisclosureSummary><pre>{JSON.stringify(comparison,null,2)}</pre></details>
 </section>;
}
export function ResearchPublicationReview({preview,view}:{preview:ResearchPreview;view:ResearchView}){
 return <div className="research-publication-review">
  <p role="status">尚未发布。请核对候选内容、引用证据和发布理由，再明确确认。</p>
  <WorkspaceRecordFields rows={[["拟发布版本",String(preview.publication.version)],["分支",researchBranch(preview.publication.frozen_candidate.branch)],["发布理由",preview.publication.reason],["预览时间",researchTime(preview.prepared_ms)]]}/>
  <ResearchFactReview title="拟发布内容" raw={JSON.stringify({kind:'candidate',fact:preview.publication.frozen_candidate})} view={view}/>
  <details className="research-editing-technical"><WorkspaceDisclosureSummary>完整预览与校验记录</WorkspaceDisclosureSummary><pre>{JSON.stringify(preview,null,2)}</pre></details>
 </div>;
}
