import {useLayoutEffect,useRef,type ReactNode,type RefObject} from 'react';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './workspace-preview.css';
export function WorkspacePreviewPanel({label,title,children,confirmation,actions}:{label:string;title:string;children:ReactNode;confirmation:ReactNode;actions:ReactNode}){return <section aria-label={label} className="workspace-preview-panel workspace-form-layout"><header><h3 tabIndex={-1}>{title}</h3></header><div className="workspace-preview-content">{children}</div><footer>{confirmation}<WorkspaceFormActions>{actions}</WorkspaceFormActions></footer></section>}
/** Restore only a completed UI transition; receipt validity stays with the original writer. */
export function useWorkspacePreviewReturn(open:boolean,active:boolean,root:RefObject<HTMLElement|null>,blocked=false,restoreOnClose=true,position:'top'|'panel'='top'){
 const origin=useRef<{main:HTMLElement|null;scroll:number;focus:HTMLElement|null}|null>(null),wasOpen=useRef(false);
 const remember=()=>{if(!active)return;const main=root.current?.closest<HTMLElement>('.investment-main')??null;origin.current={main,scroll:main?.scrollTop??0,focus:document.activeElement instanceof HTMLElement?document.activeElement:null}};
 useLayoutEffect(()=>{if(!active||root.current?.closest('[hidden]'))return;if(open&&!wasOpen.current){const main=root.current?.closest<HTMLElement>('.investment-main');const panel=root.current?.querySelector<HTMLElement>('.workspace-preview-panel');if(main){if(position==='panel'&&panel){const bar=main.querySelector('.investment-topbar')?.getBoundingClientRect();main.scrollTop+=panel.getBoundingClientRect().top-(bar?.bottom??main.getBoundingClientRect().top)-16}else main.scrollTop=0;}panel?.querySelector<HTMLElement>('h3')?.focus({preventScroll:true});wasOpen.current=true;}else if(!open&&wasOpen.current&&!blocked){const previous=origin.current;origin.current=null;if(restoreOnClose){if(previous?.main?.isConnected)previous.main.scrollTop=previous.scroll;if(previous?.focus?.isConnected)previous.focus.focus({preventScroll:true});}wasOpen.current=false;}},[open,active,blocked,restoreOnClose,position]);
 return remember;
}
