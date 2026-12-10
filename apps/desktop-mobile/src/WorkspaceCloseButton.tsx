import {WorkspaceIcon} from './WorkspaceIcon';
import './workspace-close-button.css';

export function WorkspaceCloseButton({label,onClose,disabled,className=''}:{
 label:string;onClose:()=>void;disabled?:boolean;className?:string;
}){
 return <button type="button" className={`workspace-close-button ${className}`} aria-label={label} title={label} disabled={disabled} onClick={onClose}>
  <WorkspaceIcon name="close"/>
 </button>;
}
