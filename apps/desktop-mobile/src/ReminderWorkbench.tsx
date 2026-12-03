import type {ReactNode} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import './reminder-workbench.css';

export function ReminderWorkbench({title,label=title,description,refreshLabel,busy,error,onRefresh,children}:{title:string;label?:string;description:string;refreshLabel:string;busy:boolean;error:string;onRefresh:()=>void;children:ReactNode}){
 const uncertain=error.includes('尚未确定')||error.includes('未确定');
 const message=uncertain?'本次处理结果待核对，请先重新读取。':error.startsWith('Error:')?'提醒暂时无法读取，请重新读取。':error;
 return <section aria-label={label} className="workspace-panel workspace-form-layout reminder-workbench">
  <header className="reminder-heading"><span aria-hidden="true"/><h2>{title}</h2><button type="button" className="reminder-refresh" aria-label={refreshLabel} title={refreshLabel} disabled={busy} onClick={onRefresh}><WorkspaceIcon name="sync"/><span className="reminder-sr-only">{busy?'正在读取…':refreshLabel}</span></button></header>
  <p className="reminder-caption">处理提醒不会修改原事项。</p>
  {error&&<div role="alert" className="reminder-feedback"><p>{message}</p>{message!==error&&<details><WorkspaceDisclosureSummary>查看详情</WorkspaceDisclosureSummary><p>{error}</p></details>}</div>}
  {children}
  <details className="reminder-help"><WorkspaceDisclosureSummary>关于这些提醒</WorkspaceDisclosureSummary><p>{description}</p></details>
 </section>;
}
