import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceIcon} from './WorkspaceIcon';
import './notification-settings-confirmed.css';
export type NotificationPermissionState='unknown'|'allowed'|'denied'|'unavailable';
const permissionLabels:Record<NotificationPermissionState,string>={unknown:'尚未读取',allowed:'已允许',denied:'未允许',unavailable:'当前环境不可用'};
export function NotificationSettingsView({permission='unknown',busy=false,error,permissionNote,onReadPermission,onSystemSettings,onAlerts,onTasks}:{permission?:NotificationPermissionState;busy?:boolean;error?:string;permissionNote?:string;onReadPermission?:()=>void;onSystemSettings?:()=>void;onAlerts:()=>void;onTasks:()=>void}){
 return <div className="notification-settings-view">
  <section className="notification-settings-surface"><WorkspaceContentHeading title="系统通知" icon="bell"/><WorkspaceRecordFields className="notification-permission-row" rows={[["通知权限",busy?'正在读取…':permissionLabels[permission]]]}/>{permission==='unknown'&&<p className="notification-settings-note">系统权限尚未核对，应用内提醒可直接查看。</p>}{permissionNote&&<p className="notification-settings-note">{permissionNote}</p>}{(onReadPermission||onSystemSettings)&&<WorkspaceFormActions className="notification-permission-actions">{onReadPermission&&<button type="button" disabled={busy} onClick={onReadPermission}>读取权限状态</button>}{onSystemSettings&&<button type="button" disabled={busy} onClick={onSystemSettings}>管理系统通知权限</button>}</WorkspaceFormActions>}{error&&<p role="alert" className="notification-settings-error">{error}</p>}</section>
  <section className="notification-settings-surface notification-settings-entries"><WorkspaceContentHeading title="应用内提醒" icon="note"/><button type="button" onClick={onAlerts}><WorkspaceIcon name="bell"/><span><strong>提醒中心</strong><small>查看待处理提醒与处理记录</small></span><WorkspaceIcon name="arrow"/></button><button type="button" onClick={onTasks}><WorkspaceIcon name="clock"/><span><strong>后台任务</strong><small>查看观察任务与运行记录</small></span><WorkspaceIcon name="arrow"/></button></section>
  <p className="notification-settings-footer">提醒是否触发，以任务条件和运行记录为准。</p>
 </div>;
}
