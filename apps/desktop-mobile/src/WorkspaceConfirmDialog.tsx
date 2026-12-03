import {useId,useLayoutEffect,useRef,type ReactNode} from 'react';
import './workspace-confirm-dialog.css';

/** Confirmation owns modal focus; the caller retains all business decisions. */
export function WorkspaceConfirmDialog({label,title,onCancel,children,actions,headerAction,className='',dismissOnBackdrop=false}:{label:string;title:string;onCancel:()=>void;children:ReactNode;actions?:ReactNode;headerAction?:ReactNode;className?:string;dismissOnBackdrop?:boolean}){
 const root=useRef<HTMLDialogElement>(null),contentId=useId();
 useLayoutEffect(()=>{
  const dialog=root.current;if(!dialog)return;
  const origin=document.activeElement instanceof HTMLElement?document.activeElement:null;
  dialog.showModal();
  return ()=>{dialog.close();if(origin?.isConnected)origin.focus({preventScroll:true});};
 },[]);
 return <dialog ref={root} className={`workspace-confirm-dialog workspace-close-dialog ${className}`} role="dialog" aria-modal="true" aria-label={label} aria-describedby={contentId} onPointerDown={event=>{if(!dismissOnBackdrop||event.target!==event.currentTarget)return;const r=event.currentTarget.getBoundingClientRect();if(event.clientX<r.left||event.clientX>r.right||event.clientY<r.top||event.clientY>r.bottom){event.preventDefault();onCancel();}}} onCancel={event=>{event.preventDefault();onCancel()}} onKeyDown={event=>{
  if(event.key!=='Tab')return;
  const controls=[...event.currentTarget.querySelectorAll<HTMLElement>('button:not([disabled]),a[href],input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[tabindex]')].filter(element=>element.tabIndex>=0&&element.getClientRects().length>0&&!element.closest('[hidden],[inert]'));
  const target=event.shiftKey?controls.at(-1):controls[0];
  if(target&&document.activeElement===(event.shiftKey?controls[0]:controls.at(-1))){event.preventDefault();target.focus({preventScroll:true});}
 }}>
  <>{headerAction?<header className="workspace-confirm-heading"><span aria-hidden="true"/><h2>{title}</h2><div className="workspace-confirm-header-action">{headerAction}</div></header>:<h2>{title}</h2>}</>
  <div id={contentId} className="workspace-confirm-content">{children}</div>
  {actions&&<div className="workspace-confirm-actions workspace-close-actions">{actions}</div>}
 </dialog>;
}
