import {WorkspaceIcon} from './WorkspaceIcon';
import './financial-source-actions.css';
export function FinancialSourceActions({className='',onDetails,onReminders}:{className?:string;onDetails:()=>void;onResearch:()=>void;onReminders?:(trigger:HTMLButtonElement)=>void}){
 return <div className={`financial-source-actions ${className}`}><button type="button" onClick={onDetails}><WorkspaceIcon name="file"/>数据详情<WorkspaceIcon name="arrow"/></button><button type="button" disabled={!onReminders} onClick={event=>onReminders?.(event.currentTarget)}><WorkspaceIcon name="bell"/>提醒设置<WorkspaceIcon name="arrow"/></button></div>;
}
