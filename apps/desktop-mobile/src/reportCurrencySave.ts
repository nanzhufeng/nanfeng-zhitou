import type { WorkspacePreferences } from "./featureReviewCatalog";

export function validateReportCurrencyReceipt(
  saved: WorkspacePreferences | null | undefined,
  previousRevision: number,
  requested: unknown,
): WorkspacePreferences {
  if (!saved || !Number.isSafeInteger(previousRevision) || !Number.isSafeInteger(saved.revision)
    || saved.revision <= previousRevision
    || requested !== null && (typeof requested !== "string" || !/^[A-Z]{3}$/.test(requested))
    || !Object.prototype.hasOwnProperty.call(saved, "report_currency")
    || saved.report_currency !== requested)
    throw new Error("报告币设置回执与本次选择不一致，保存结果未确认");
  return saved;
}

export async function saveReportCurrencyPreference(
  request: () => Promise<WorkspacePreferences>,
  previous: WorkspacePreferences,
  requested: string | null,
): Promise<WorkspacePreferences> {
  return validateReportCurrencyReceipt(await request(), previous.revision, requested);
}
