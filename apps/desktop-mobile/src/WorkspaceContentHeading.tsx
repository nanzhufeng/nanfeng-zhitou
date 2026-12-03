import type {ReactNode} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import './workspace-content-heading.css';
export function WorkspaceContentHeading({title,description,icon,actions,level=2,hidden=false,className=''}:{title:string;description?:string;icon?:Parameters<typeof WorkspaceIcon>[0]['name'];actions?:ReactNode;level?:2|3;hidden?:boolean;className?:string}){
 const Heading=level===3?'h3':'h2';
 return <header hidden={hidden} data-with-icon={icon?true:undefined} className={`workspace-content-heading ${className}`}>{icon&&<WorkspaceIcon name={icon}/>}<div className="workspace-content-heading-content"><Heading tabIndex={-1}>{title}</Heading>{description&&<p className="workspace-content-heading-description">{description}</p>}</div>{actions&&<div className="workspace-content-heading-actions">{actions}</div>}</header>;
}
