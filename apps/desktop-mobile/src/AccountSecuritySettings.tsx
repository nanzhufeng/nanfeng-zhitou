import {AssetAutoLockControl} from './AssetAutoLockControl';
import type {ReactNode} from 'react';
import type {useAssetAccess} from './useAssetAccess';
import {WorkspaceIcon} from './WorkspaceIcon';
import './settings-confirmed.css';
import './account-security-surface.css';

export function AccountSecurityView({guest,onDevices,onRecovery,onUnlock,unlockCaption,autoLockCaption,privacyCaption,unlockAvailable=true,children,autoLockControl}:{guest:boolean;onDevices:()=>void;onRecovery:()=>void;onUnlock:()=>void;unlockCaption:string;autoLockCaption:string;privacyCaption:string;unlockAvailable?:boolean;children?:ReactNode;autoLockControl?:ReactNode}){
 return <div className="confirmed-account-security account-security-surface">
  <section className="security-card"><h2>账号管理</h2><button className="security-row" type="button" onClick={onDevices}><WorkspaceIcon name="phone"/><span className="security-row-copy"><strong>登录设备</strong><small>{guest?'登录后查看设备':'查看与管理已登录的设备'}</small></span><WorkspaceIcon name="arrow"/></button><button className="security-row" type="button" onClick={onRecovery}><WorkspaceIcon name="key"/><span className="security-row-copy"><strong>账号恢复</strong><small>{guest?'登录后管理恢复方式':'管理账号恢复方式'}</small></span><WorkspaceIcon name="arrow"/></button></section>
  <section className="security-card"><h2>资产保护</h2><button className="security-row security-unlock-row" type="button" onClick={onUnlock} disabled={!unlockAvailable}><WorkspaceIcon name="shield"/><span className="security-row-copy"><strong>生物识别与密码</strong><small>{unlockCaption}</small></span><WorkspaceIcon name="arrow"/></button><div className="security-row security-time-row"><WorkspaceIcon name="clock"/><span className="security-row-copy"><strong>自动锁定</strong><small>离开 App 后</small></span>{autoLockControl??<small className="security-row-value">{autoLockCaption}</small>}</div><div className="security-row"><WorkspaceIcon name="eye-off"/><span className="security-row-copy"><strong>后台隐藏金额</strong><small>{privacyCaption}</small></span></div></section>
  <p className="security-public-note">首页、市场、自选与公共研究无需解锁。</p>{children}
 </div>;
}
export function AccountSecuritySettings({guest,access,active,onDevices,onRecovery}:{guest:boolean;access:ReturnType<typeof useAssetAccess>;active:boolean;onDevices:()=>void;onRecovery:()=>void}){
 return <AccountSecurityView guest={guest} onDevices={onDevices} onRecovery={onRecovery} onUnlock={()=>void access.request(access.status?.deviceSecure?(access.blocked?'unlock':'lock'):'configure')} unlockAvailable={access.required&&!access.busy} unlockCaption={access.required?access.busy?'正在解锁…':access.status?.unlocked?'已解锁，点此锁定':access.status?.deviceSecure?'指纹、面容或锁屏密码':'请先设置手机锁屏密码':'此设备无需系统解锁'} autoLockControl={<AssetAutoLockControl access={access}/>} autoLockCaption={`离开后${Math.max(30,access.status?.autoLockMinutes??30)}分钟`} privacyCaption="后台隐藏，锁屏后需重新解锁">{access.error&&<p role="alert">{access.error}</p>}</AccountSecurityView>;
}
