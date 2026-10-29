import {AssetAutoLockControl} from './AssetAutoLockControl';
import type { useAssetAccess } from './useAssetAccess';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import './asset-access-panel.css';
export function AssetAccessPanel({ access }: { access: ReturnType<typeof useAssetAccess> }) {
  if (!access.required) return null;
  const status = access.status;
  return <section className="asset-access-panel workspace-form-layout" aria-label="系统资产保护">
    <WorkspaceContentHeading title="资产锁" description={access.blocked?'使用指纹、面容或手机锁屏密码解锁。':'资产已解锁。'}/>
    {status && !status.deviceSecure && <p className="asset-access-feedback" role="alert">设备未设置安全锁，私人资料保持锁定。请在系统安全设置中配置。</p>}
    <WorkspaceFormActions><button type="button" disabled={access.busy} onClick={() => void access.request(access.blocked ? 'unlock' : 'lock')}>{access.busy ? '正在验证…' : access.blocked ? '解锁资产' : '立即锁定'}</button></WorkspaceFormActions>
    <AssetAutoLockControl access={access}/>
    <details className="asset-access-help" open={status?.deviceSecure===false||undefined}><WorkspaceDisclosureSummary>解锁方式</WorkspaceDisclosureSummary>
      <p>{status?.method === 'device_credential' ? '使用手机锁屏密码验证。' : '优先使用指纹或面容，也可使用手机锁屏密码。'}</p>
      <p>离开 App 后，在所选时间内返回无需重复验证；锁屏、切换账号或超时后重新验证。</p>
      <WorkspaceFormActions><button type="button" disabled={access.busy} onClick={() => void access.request('configure')}>打开系统安全设置</button></WorkspaceFormActions>
    </details>
    {status && access.blocked && ['cancelled', 'cancelled_or_failed', 'failed', 'timed_out', 'unavailable'].includes(status.reason) && <p className="asset-access-feedback" role="status">验证未完成，私人资料仍锁定，可再次验证。</p>}
    {access.error && <p className="asset-access-feedback" role="alert">{access.error}</p>}
  </section>;
}
