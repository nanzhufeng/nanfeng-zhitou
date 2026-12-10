import {WorkspaceIcon,type WorkspaceIconName} from './WorkspaceIcon';
import './settings-management.css';

export function SettingsManagementRow({icon,title,description}:{icon:WorkspaceIconName;title:string;description?:string}){
 return <span className="settings-management-row-content">
  <span className="settings-management-icon"><WorkspaceIcon name={icon}/></span>
  <span className="settings-management-row-copy"><strong>{title}</strong>{description&&<small>{description}</small>}</span>
 </span>;
}
