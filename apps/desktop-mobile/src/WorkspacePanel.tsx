import {memo,useState,type ReactNode} from 'react';
/** Visit on demand and retain drafts. The parent supplies a refresh token for
 * identity, authorization and source changes before opting into retention. */
export const WorkspacePanel=memo(function WorkspacePanel({active,children,preload=false}:{active:boolean;children:ReactNode;preload?:boolean;retainWhileHidden?:boolean;refreshToken?:unknown}){
 const [visited,setVisited]=useState(active||preload);
 if(active&&!visited)setVisited(true);
 if(!active&&!visited)return null;
 return <div className="workspace-domain-panel" hidden={!active}>{children}</div>;
},(previous,next)=>!!previous.retainWhileHidden&&!!next.retainWhileHidden&&previous.refreshToken===next.refreshToken&&!previous.active&&!next.active&&previous.preload===next.preload);
