import {WorkspaceIcon} from './WorkspaceIcon';
import './asset-access-notice.css';

/** An entry to the existing authorization flow, never an authorization itself. */
export function AssetAccessNotice({onRequireAccess}:{onRequireAccess:()=>void}){
 return <div className="guest-asset-notice" role="status"><span><WorkspaceIcon name="shield"/>私人资料未解锁，金额保持未知。</span><button type="button" onClick={onRequireAccess}>验证私人资料</button></div>;
}
