import {WorkspaceIcon} from './WorkspaceIcon';
import './asset-entry-gate.css';
/** No asset summary, holdings, account controls or private ledger mounts before authorization. */
export function AssetEntryGate({mode,busy=false,pending=false,deviceSecure=true,error,onUnlock,onLogin,onPrivacy,onResume}:{mode:'unlock'|'login'|'privacy'|'restore';busy?:boolean;pending?:boolean;deviceSecure?:boolean;error?:string;onUnlock:()=>void;onLogin:()=>void;onPrivacy:()=>void;onResume?:()=>void}){
 if((mode==='unlock'||mode==='restore')&&pending&&!busy)return null;
 if(mode==='unlock'&&busy)return <section className="asset-entry-gate asset-entry-pending" aria-label="资产访问入口"><p role="status">正在打开系统验证…</p></section>;
 if(mode==='restore'&&busy)return <section className="asset-entry-gate asset-entry-skeleton" aria-label="资产访问入口" aria-busy="true"><span className="asset-entry-status" role="status">正在打开资产</span><div className="asset-entry-placeholder-summary" aria-hidden="true"><i/><i/></div><div className="asset-entry-placeholder-card" aria-hidden="true"><i/><i/><div><i/><i/><i/></div></div><div className="asset-entry-placeholder-rows" aria-hidden="true">{[0,1,2,3].map(row=><div key={row}><i/><i/><i/></div>)}</div></section>;
 const title=mode==='unlock'?'解锁资产':mode==='login'?'登录后查看资产':mode==='restore'?'资产暂未打开':'资产已隐藏';
 return <section className="asset-entry-gate" aria-label="资产访问入口"><WorkspaceIcon name="shield"/><h1>{title}</h1><p>{mode==='unlock'?(deviceSecure?'使用指纹、面容或手机锁屏密码验证。':'请先设置手机屏幕锁。'):mode==='login'?'登录账号后打开你的资产资料。':mode==='restore'?'账号已登录，请重新打开资产。':'可在隐私设置中恢复显示。'}</p><button type="button" disabled={busy} onClick={mode==='unlock'?onUnlock:mode==='login'?onLogin:mode==='restore'?onResume:onPrivacy}>{busy?'正在验证…':mode==='unlock'?(deviceSecure?'解锁资产':'设置屏幕锁'):mode==='login'?'登录':mode==='restore'?'重新打开资产':'隐私设置'}</button>{error&&<p className="asset-entry-error" role="status">{mode==='restore'?error:'验证未完成，请重试。'}</p>}</section>;
}
