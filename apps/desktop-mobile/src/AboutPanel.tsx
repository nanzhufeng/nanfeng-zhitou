import { diagnosticPreview } from './diagnosticPreview';
import { LocalDiagnosticsPanel } from './LocalDiagnosticsPanel';
import {WorkspacePageHeading} from './WorkspacePageHeading';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import './about-confirmed.css';

export type BuildInfo = { appVersion: string; gitCommit: string; platform?: string; sourceState?: string; buildEpochSeconds?: string };

export function AboutPanel({ buildInfo, onBack,backLabel='返回设置' }: { buildInfo?: BuildInfo | null; onBack: () => void;backLabel?:string }) {
  const commit = buildInfo?.gitCommit ?? "";
  const sourceCommit = /^[0-9a-f]{40}$/i.test(commit) ? commit : null;
  const buildDate = /^\d{10}$/.test(buildInfo?.buildEpochSeconds ?? "")
    ? new Date(Number(buildInfo?.buildEpochSeconds) * 1000).toISOString().slice(0, 10)
    : "未嵌入";
  return <section className="workspace-about secondary-workspace-page" aria-label="关于南枫智投">
    <WorkspacePageHeading title="关于" onBack={onBack} backLabel={backLabel}/>
    <div className="secondary-workspace-content">
    <div className="workspace-about-card">
      <section><WorkspaceContentHeading title="产品信息"/><p><strong>南枫智投</strong></p><p>本地优先的个人投资决策工作区。</p><WorkspaceRecordFields rows={[["项目仓库","尚未配置"]]}/></section>
      <section><WorkspaceContentHeading title="版本信息"/><WorkspaceRecordFields rows={[["平台",buildInfo?.platform === "android" ? "Android" : buildInfo?.platform === "windows" ? "Windows" : "未嵌入"],["版本",buildInfo?.appVersion || "不可用"],["构建日期（UTC）",buildDate]]}/><details className="about-build-details"><WorkspaceDisclosureSummary>构建详情</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["源码提交",sourceCommit ? <code title={sourceCommit}>{sourceCommit}</code> : "未嵌入"],["源码状态",buildInfo?.sourceState === 'dirty' ? '含未提交改动；不能仅凭该提交重建本构建。' : buildInfo?.sourceState === 'clean' ? '构建时工作区干净' : '未嵌入／不可用']]}/></details></section>
      <section><WorkspaceContentHeading title="开发者信息"/><WorkspaceRecordFields rows={[["开发者","席瑞"],["联系邮箱","nanzhufeng.studio@gmail.com"],["版权","© 2026 席瑞"]]}/></section>
    </div>
    <details className="settings-card" aria-label="本地诊断预览">
      <WorkspaceDisclosureSummary>诊断预览</WorkspaceDisclosureSummary>
      <p>仅列出构建信息与尚未验收的能力边界，不读取日志或个人资料，也不执行联网检查。可审阅后自行选择文本复制。</p>
      <label className="diagnostic-text-field">可复制的诊断文本<textarea aria-label="可复制的诊断文本" readOnly rows={11} value={diagnosticPreview(buildInfo)} /></label>
      <small>版本字段格式异常时显示不可用；源码提交未嵌入时保持未嵌入。没有服务检查结果不表示服务健康。</small>
      <LocalDiagnosticsPanel />
    </details>
    </div>
  </section>;
}
