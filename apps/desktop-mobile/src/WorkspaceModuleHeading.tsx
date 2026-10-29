import type {ReactNode} from 'react';
import './workspace-module-heading.css';

/** Primary module titles share geometry; domain pages retain their own categories and content. */
export function WorkspaceModuleHeading({title,children,className='',inline=false}:{title:string;children?:ReactNode;className?:string;inline?:boolean}){
 return <header className={`workspace-module-heading ${children?'has-categories':''} ${inline?'is-inline':''} ${className}`}><h1>{title}</h1>{children}</header>;
}
