import {createContext,useContext,type ReactNode} from 'react';
import {createPortal} from 'react-dom';
import type {WorkspaceView} from './workspaceNavigation';

export const ResearchWorkspaceToolsContext=createContext<{
 view:WorkspaceView;
 outlet:HTMLElement|null;
 close:()=>void;
 trigger:()=>HTMLButtonElement|null;
}|null>(null);

export function useResearchWorkspaceTools(){
 return useContext(ResearchWorkspaceToolsContext);
}

export function ResearchWorkspaceTools({view,children}:{view:WorkspaceView;children:ReactNode}){
 const tools=useResearchWorkspaceTools();
 return tools?.view===view&&tools.outlet?createPortal(children,tools.outlet):null;
}

export function ResearchIndexHeader({title,action,children}:{title:string;action?:ReactNode;children?:ReactNode}){
 return <header className="research-index-header">
  <div><h2>{title}</h2>{action}</div>
  {children}
 </header>;
}
