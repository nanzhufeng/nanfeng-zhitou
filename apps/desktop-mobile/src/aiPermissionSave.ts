import type { WorkspacePreferences } from "./featureReviewCatalog";

export function validateAiPermissionReceipt(
  saved: WorkspacePreferences | null | undefined,
  previousRevision: number,
  requested: unknown,
): WorkspacePreferences {
  if (!saved || !Number.isSafeInteger(previousRevision) || !Number.isSafeInteger(saved.revision)
    || saved.revision <= previousRevision || typeof requested !== "boolean"
    || !Object.prototype.hasOwnProperty.call(saved, "ai_execution_enabled")
    || saved.ai_execution_enabled !== requested)
    throw new Error("AI 设置回执与本次选择不一致，保存结果未确认；请重读当前身份设置");
  return saved;
}

export async function saveAiPermissionPreference(
  request: () => Promise<WorkspacePreferences>,
  previous: WorkspacePreferences,
  requested: boolean,
): Promise<WorkspacePreferences> {
  return validateAiPermissionReceipt(await request(), previous.revision, requested);
}
