import type { CurrencyReport, CurrencyFrozen } from './CurrencySummaryPanel';
import type { ReturnFrozen } from './PortfolioReturnsPanel';

export const analysisPeriods = ['近1月', '近3月', '近6月', '近1年', '今年以来', '全部'] as const;
export type AnalysisPeriod = typeof analysisPeriods[number];

// History remains a set of frozen observations, never a reconstructed NAV series.
export function sameAssetScope(current: CurrencyReport, candidate: CurrencyReport) {
  const a = current.query, b = candidate.query;
  return a.currency === b.currency && a.valuation_policy === b.valuation_policy &&
    (a.fund_scope?.id ?? null) === (b.fund_scope?.id ?? null) &&
    (a.fund_scope?.nav_max_age_ms ?? null) === (b.fund_scope?.nav_max_age_ms ?? null) &&
    a.market_offset === b.market_offset && a.market_max_age === b.market_max_age && a.fx_max_age === b.fx_max_age &&
    new Set(current.rows.map(row => row.account)).size === current.rows.length &&
    new Set(candidate.rows.map(row => row.account)).size === candidate.rows.length &&
    current.rows.length === candidate.rows.length &&
    current.rows.every(row => candidate.rows.some(other => other.account === row.account && other.currency === row.currency));
}

export function analysisStart(period: AnalysisPeriod, end: number) {
  if (period === '全部') return 0;
  const date = new Date(end);
  if (period === '今年以来') return Date.UTC(date.getUTCFullYear(), 0, 1);
  const months = { '近1月': 1, '近3月': 3, '近6月': 6, '近1年': 12 }[period];
  const day = date.getUTCDate();
  date.setUTCDate(1);
  date.setUTCMonth(date.getUTCMonth() - months);
  const last = new Date(Date.UTC(date.getUTCFullYear(), date.getUTCMonth() + 1, 0)).getUTCDate();
  date.setUTCDate(Math.min(day, last));
  return date.getTime();
}

export function assetObservations(current: CurrencyReport, history: CurrencyFrozen[], period: AnalysisPeriod) {
  const start = analysisStart(period, current.query.at_ms);
  return history.filter(item => sameAssetScope(current, item.report) && item.report.query.at_ms >= start &&
    item.report.query.known_ms <= current.query.known_ms &&
    item.report.query.at_ms <= current.query.at_ms).sort((a, b) => a.report.query.at_ms - b.report.query.at_ms || a.created_ms - b.created_ms);
}

export function returnObservations(current: CurrencyReport, history: ReturnFrozen[], period: AnalysisPeriod) {
  const start = analysisStart(period, current.query.at_ms);
  return history.filter(item => sameAssetScope(current, item.report.sources.closing) &&
    item.report.draft.query.summary.known_ms <= current.query.known_ms &&
    item.report.sources.opening.query.known_ms === item.report.draft.query.summary.known_ms &&
    item.report.sources.closing.query.known_ms === item.report.draft.query.summary.known_ms &&
    sameAssetScope(current, item.report.sources.opening) &&
    item.report.draft.query.summary.currency === current.query.currency &&
    item.report.draft.query.summary.valuation_policy === current.query.valuation_policy &&
    (item.report.draft.query.summary.fund_scope?.id ?? null) === (current.query.fund_scope?.id ?? null) &&
    item.report.draft.query.from_ms >= start && item.report.draft.query.from_ms < item.report.draft.query.summary.at_ms &&
    item.report.draft.query.summary.at_ms <= current.query.at_ms &&
    item.report.sources.opening.query.at_ms === item.report.draft.query.from_ms &&
    item.report.sources.closing.query.at_ms === item.report.draft.query.summary.at_ms)
    .sort((a, b) => a.report.draft.query.summary.at_ms - b.report.draft.query.summary.at_ms || a.created_ms - b.created_ms);
}
