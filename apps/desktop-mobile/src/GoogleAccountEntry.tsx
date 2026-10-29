import {AccountAvatar} from './AccountAvatar';
export function GoogleAccountEntry({busy, available, onLogin}: {busy:boolean;available:boolean;onLogin:()=>void}) {
  return <section className="google-account-entry" aria-label="南枫云 Google 账号">
    <div className="google-account-avatar" aria-hidden="true">G</div>
    <h2>登录南枫云</h2>
    <p>选择手机上的 Google 账号</p>
    <button type="button" className="google-account-button" disabled={busy||!available} onClick={onLogin}>
      <span aria-hidden="true">G</span>{busy?'正在验证账号…':'使用 Google 账号继续'}
    </button>
  </section>;
}

export function GoogleAccountDetails({name,email,busy,onCheck,onLogout,avatar,owner}: {avatar?:string|null;owner:string;name:string;email:string;busy:boolean;onCheck:()=>void;onLogout:()=>void}) {
  return <section className="google-account-entry" aria-label="南枫云 Google 账号">
    <div className="google-account-avatar" aria-hidden="true"><AccountAvatar name={name} source={avatar} owner={owner}/></div>
    <h2>你好，{name}</h2><p>{email}</p>
    <div className="google-account-actions"><button type="button" disabled={busy} onClick={onCheck}>检查连接</button>
      <button type="button" disabled={busy} onClick={onLogout}>退出并切换账号</button></div>
  </section>;
}
