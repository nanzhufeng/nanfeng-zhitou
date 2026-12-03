import type {ReactNode} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import './workspace-section-heading.css';
/** A heading inside a workspace; keeps page navigation outside the content step. */
export function WorkspaceSectionHeading({title,onBack,backLabel='返回上一页',disabled=false,className='',actions}:{title:string;onBack?:()=>void;backLabel?:string;disabled?:boolean;className?:string;actions?:ReactNode}){
 return <header data-navigation-depth={onBack?'detail':undefined} className={`workspace-section-heading ${className}`}>{onBack?<button type="button" aria-label={backLabel} disabled={disabled} onClick={onBack}><WorkspaceIcon name="arrow"/></button>:<span aria-hidden="true"/>}<h2 tabIndex={-1}>{title}</h2>{actions&&<div className="workspace-section-heading-actions">{actions}</div>}</header>;
}
