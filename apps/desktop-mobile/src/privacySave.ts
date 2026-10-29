import type { WorkspacePreferences } from './featureReviewCatalog';

export async function savePrivacyPreference(
  request: () => Promise<WorkspacePreferences>,
  previous: WorkspacePreferences,
  hidden: boolean,
): Promise<WorkspacePreferences> {
  const saved = await request();
  if (!saved || !Number.isSafeInteger(saved.revision) || saved.revision <= previous.revision
    || saved.hide_financial_data !== hidden)
    throw new Error('隐私设置回执与本次选择不一致，请重读当前身份设置');
  return saved;
}
