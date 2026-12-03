import './google-account.css';
import {AccountAvatar} from './AccountAvatar';
import {WorkspaceIcon} from './WorkspaceIcon';
import type {ReactNode} from 'react';
export function AccountProfileCard({name,email,avatar,owner,children}:{name:string;email:string;avatar?:string|null;owner:string;children:ReactNode}){
 return <section className="google-account-entry google-account-profile"><p className="google-account-email">{email}</p><div className="google-account-avatar" aria-hidden="true"><AccountAvatar name={name} source={avatar} owner={owner}/></div><h2>{name}，您好！</h2>{children}</section>;
}
export function GoogleAccountEntry({busy, available, onLogin}: {busy:boolean;available:boolean;onLogin:()=>void}) {
  return <section className="google-account-entry" aria-label="南枫云 Google 账号">
    <div className="google-account-avatar" aria-hidden="true"><WorkspaceIcon name="user"/></div>
    <h2>登录南枫云</h2>
    <p>选择手机上的 Google 账号</p>
    <button type="button" className="google-account-button" disabled={busy||!available} onClick={onLogin}>
      <WorkspaceIcon name="user"/>{busy?'正在验证账号…':'使用 Google 账号继续'}
    </button>
  </section>;
}

export function GoogleAccountDetails({name,email,busy,onCheck,onLogout,avatar,owner}: {avatar?:string|null;owner:string;name:string;email:string;busy:boolean;onCheck:()=>void;onLogout:()=>void}) {
  return <div className="google-account-details" role="region" aria-label="南枫云 Google 账号"><AccountProfileCard name={name} email={email} avatar={avatar} owner={owner}>
    <button type="button" className="google-account-check" disabled={busy} onClick={onCheck}>检查连接</button>
  </AccountProfileCard><section className="google-account-actions" aria-label="账号操作">
    <button type="button" className="google-account-exit" disabled={busy} onClick={onLogout}><WorkspaceIcon name="exchange"/><span>退出并切换账号</span><WorkspaceIcon name="arrow"/></button>
  </section></div>;
}
