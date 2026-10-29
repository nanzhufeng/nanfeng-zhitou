import {watchStateLabel} from './watchPresentation';
import {researchTime} from './researchPresentation';
import type {WatchView} from './WatchPanel';
import {WorkspaceIcon} from './WorkspaceIcon';
export function OrdinaryTaskDirectory({view,selected,blocked,onOpen}:{view:WatchView;selected:string;blocked:boolean;onOpen:(id:string,trigger:HTMLButtonElement)=>void}){
 return <div className="ordinary-task-directory" aria-label="已保存观察任务"><div className="ordinary-task-columns" aria-hidden="true"><span>任务</span><span>状态</span><span>下次检查</span><span/></div>{view.reports.map(report=><button type="button" className="ordinary-task-row" key={report.job.id} disabled={blocked} aria-current={selected===report.job.id?'true':undefined} onClick={event=>onOpen(report.job.id,event.currentTarget)}><strong>{report.job.task_key}</strong><span>{watchStateLabel(report.state)}</span><small>{researchTime(report.next_due_ms)}</small><WorkspaceIcon name="arrow"/></button>)}</div>;
}
