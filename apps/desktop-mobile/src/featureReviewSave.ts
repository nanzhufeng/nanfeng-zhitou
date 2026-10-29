import type { WorkspacePreferences } from './featureReviewCatalog';

function decisions(value: unknown): [string, string][] | null {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return null;
  const prototype = Object.getPrototypeOf(value);
  if (prototype !== Object.prototype && prototype !== null) return null;
  const entries = Object.entries(value);
  if (entries.some(([, choice]) => choice !== 'keep' && choice !== 'adjust_entry' && choice !== 'defer')) return null;
  return entries.sort(([left], [right]) => left < right ? -1 : left > right ? 1 : 0) as [string, string][];
}

export function validateFeatureReviewReceipt(
  saved: WorkspacePreferences | null | undefined,
  previousRevision: number,
  requested: unknown,
): WorkspacePreferences {
  const expected = decisions(requested);
  const actual = decisions(saved?.feature_review);
  if (!saved || !Number.isSafeInteger(previousRevision) || previousRevision < 0
    || !Number.isSafeInteger(saved.revision) || saved.revision <= previousRevision
    || !Object.prototype.hasOwnProperty.call(saved, 'feature_review')
    || !expected || !actual || expected.length !== actual.length
    || expected.some(([key, choice], index) => key !== actual[index][0] || choice !== actual[index][1]))
    throw new Error('功能审阅回执与本次选择不一致，保存结果未确认；请重读当前身份设置');
  return saved;
}
