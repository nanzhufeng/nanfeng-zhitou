import type {ReactNode} from 'react';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceIcon} from './WorkspaceIcon';
import './workspace-list-layout.css';
/** Shared list geometry; callers retain their original domain handlers and state. */
export function WorkspaceListToolbar({className,children}:{className:string;children:ReactNode}){return <div className={`workspace-list-toolbar ${className}`}>{children}</div>;}
export function WorkspaceListQuery({className='',label,placeholder,value,onChange}:{className?:string;label:string;placeholder:string;value:string;onChange:(value:string)=>void}){return <label className={`workspace-list-query ${className}`}><WorkspaceIcon name="search"/><input type="search" aria-label={label} placeholder={placeholder} value={value} onChange={event=>onChange(event.target.value)}/></label>;}
export function WorkspaceListEmpty({className,icon,children}:{className:string;icon:'search'|'note';children:ReactNode}){return <div className={`workspace-list-empty ${className}`} role="status"><WorkspaceIcon name={icon}/>{children}</div>;}

/** Keyed filters use the same stable selected-width geometry as section tabs. */
export function WorkspaceListFilters<T extends string>({label,items,value,onChange}:{label:string;items:readonly (readonly [T,string])[];value:T;onChange:(value:T)=>void}){
 return <WorkspaceSectionTabs secondary label={label} items={items.map(([,text])=>text)} value={items.find(([key])=>key===value)?.[1]??''} onChange={text=>{const item=items.find(([,label])=>label===text);if(item)onChange(item[0]);}}/>;
}
