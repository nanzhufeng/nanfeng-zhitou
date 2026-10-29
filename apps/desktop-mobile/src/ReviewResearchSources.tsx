import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import type { FrozenResearchTarget } from './TypedDecisionPanel';

type Source = { kind: string; fact: Record<string, any> };

export function ReviewResearchSources({ sources, periodEndMs, knowledgeMs, onOpenResearch }: {
  sources: Source[];
  periodEndMs: number;
  knowledgeMs: number;
  onOpenResearch?: (target: FrozenResearchTarget) => void;
}) {
  return <section aria-label="复盘冻结研究来源">
    {!sources.length && <p>未引用正式研究或决定，原判断资料未覆盖。</p>}
    {sources.map(source => {
      const fact = source.fact;
      const candidate = fact.frozen_candidate;
      const target: FrozenResearchTarget | null = source.kind === 'publication'
        && typeof fact.id === 'string' && fact.id.length > 0
        && typeof candidate?.scope?.catalog === 'string' && candidate.scope.catalog.length > 0
        && typeof candidate?.scope?.entity === 'string' && candidate.scope.entity.length > 0
        && typeof candidate?.thesis_id === 'string' && /^[0-9a-f]{32}$/.test(candidate.thesis_id)
        && typeof candidate?.branch === 'string' && candidate.branch.trim().length > 0
        ? { catalog: candidate.scope.catalog, entity: candidate.scope.entity,
          thesisId: candidate.thesis_id, branch: candidate.branch, publicationId: fact.id }
        : null;
      const at = Number(fact.confirmed_ms ?? fact.recorded_ms);
      const timing = !Number.isFinite(at) ? '资料时间未知'
        : at > periodEndMs ? '期后取得，仅作后续解释'
        : at > knowledgeMs ? '超出收益知识截止，仅作后续解释'
        : '期内已记录，仍须核对具体决策时点';
      return <details key={`${source.kind}:${String(fact.id)}`}>
        <WorkspaceDisclosureSummary>{source.kind === 'publication' ? '正式研究' : '计划/决定'} · {String(fact.id)} · {Number.isFinite(at) ? new Date(at).toISOString() : '时间未知'} · {timing}</WorkspaceDisclosureSummary>
        <p>这是复盘保存时冻结的原版本；当前研究只供另行核对，不会改写复盘快照。</p>
        {target && onOpenResearch && <button type="button" aria-label={`打开冻结研究版本 ${fact.id}`}
          onClick={() => onOpenResearch(target)}>在公司研究核对此正式版本</button>}
        {source.kind === 'publication' && !target && <p>冻结来源缺少精确研究范围，不能用当前版本替代。</p>}
      </details>;
    })}
  </section>;
}
