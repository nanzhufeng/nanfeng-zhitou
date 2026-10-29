import type { BuildInfo } from './AboutPanel';

// Explicit allowlist: never serialize profiles, errors, preferences or log objects.
export function diagnosticPreview(buildInfo?: BuildInfo | null): string {
  const version = /^[0-9]+\.[0-9]+\.[0-9]+(?:[-+][a-z0-9.-]{1,40})?$/i.test(buildInfo?.appVersion ?? '')
    ? buildInfo!.appVersion : '不可用';
  const commit = /^[0-9a-f]{40}$/i.test(buildInfo?.gitCommit ?? '')
    ? buildInfo!.gitCommit : '未嵌入';
  const epoch = buildInfo?.buildEpochSeconds ?? '';
  const date = /^\d{10}$/.test(epoch)
    ? new Date(Number(epoch) * 1000).toISOString().slice(0, 10) : '未嵌入';
  return [
    '南枫智投 · 本地诊断预览 v1',
    `应用版本：${version}`,
    `Git Commit：${commit}`,
    `源码状态：${buildInfo?.sourceState === 'dirty' ? '含未提交改动；不能仅凭该提交重建本构建。' : buildInfo?.sourceState === 'clean' ? '构建时工作区干净' : '未嵌入／不可用'}`,
    `构建日期（UTC）：${date}`,
    '范围：仅构建信息与能力边界；未执行账户或服务健康检查。',
    'AI：本地合成路径；真实 provider 调用未验收。',
    '同步：本地双副本批注；完整金融云同步未验收。',
    '后台观察：当前会话本地调度有限定隔离验收；系统通知与持久授权未验收。',
    '隐私：不含身份、账户、金额、资料库路径、日志、来源正文或凭据。',
  ].join('\n');
}
