export type ResearchRecoverySummary = {
  research_originals?: number;
  research_evidence?: number;
  research_candidates?: number;
  research_publications?: number;
  research_decisions?: number;
  research_report_caches?: number;
};

export function researchRecoverySummaryText(value?: ResearchRecoverySummary): string {
  const count = (n: number | undefined) => Number.isSafeInteger(n) && n! >= 0 ? String(n) : "未提供";
  return `研究原件 ${count(value?.research_originals)} · 研究证据 ${count(value?.research_evidence)} · 研究候选 ${count(value?.research_candidates)} · 正式研究版本 ${count(value?.research_publications)} · 研究决策 ${count(value?.research_decisions)} · 研究报告缓存 ${count(value?.research_report_caches)}`;
}
