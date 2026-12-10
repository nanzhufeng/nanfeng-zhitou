import {SettingsManagementRow} from './SettingsManagementRow';

export function NotificationSettingsView({message}:{message:string}){
 return <section className="settings-management-card settings-notification-fallback" aria-label="系统通知">
  <SettingsManagementRow icon="bell" title="系统通知" description={message}/>
 </section>;
}
