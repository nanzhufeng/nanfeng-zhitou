import {WorkspaceIcon} from './WorkspaceIcon';
import './account-session-settings.css';
type SessionDevice={id:string;label:string;revoked:number;active:boolean};
/** Presentation only: identity owns the original read and revocation flow. */
export function SessionDeviceList({devices,current,busy,onRevoke}:{devices:SessionDevice[];current:string;busy:boolean;onRevoke:(id:string)=>void}){
 return <ul className="session-device-list" aria-label="已读取登录设备">{devices.map(device=><li key={device.id}><WorkspaceIcon name="phone"/><span><strong>{device.label}</strong><small>{device.revoked?'已撤销':device.id===current?'当前设备':device.active?'会话有效':'会话已结束'}</small></span><button type="button" aria-label={`撤销${device.label}`} disabled={busy||Boolean(device.revoked)} onClick={()=>onRevoke(device.id)}>撤销</button></li>)}</ul>;
}
