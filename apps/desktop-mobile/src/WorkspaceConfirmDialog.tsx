import {useId,useLayoutEffect,useRef,type MouseEvent,type ReactNode} from 'react';
import './workspace-confirm-dialog.css';

function hitsBackdrop(event:MouseEvent<HTMLDialogElement>){
 const {currentTarget,target,clientX,clientY}=event;
 if(target!==currentTarget)return false;
 const {left,right,top,bottom}=currentTarget.getBoundingClientRect();
 return clientX<left||clientX>right||clientY<top||clientY>bottom;
}

/** Shared focus and dismissal for a modal dialog. */
export function WorkspaceConfirmDialog({label,title,onCancel,children,actions,headerAction,className='',dismissOnBackdrop=false,focusTitleOnOpen=false}:{label:string;title:string;onCancel:()=>void;children:ReactNode;actions?:ReactNode;headerAction?:ReactNode;className?:string;dismissOnBackdrop?:boolean;focusTitleOnOpen?:boolean}){
 const root=useRef<HTMLDialogElement>(null),heading=useRef<HTMLHeadingElement>(null),contentId=useId();
 const backdropPress=useRef<{x:number;y:number}|null>(null);
 useLayoutEffect(()=>{
  const dialog=root.current;if(!dialog)return;
  const origin=document.activeElement instanceof HTMLElement?document.activeElement:null;
  dialog.showModal();
  heading.current?.focus({preventScroll:true});
  return ()=>{dialog.close();if(origin?.isConnected)origin.focus({preventScroll:true});};
 },[]);
 const titleElement=<h2 ref={focusTitleOnOpen?heading:undefined} tabIndex={focusTitleOnOpen?-1:undefined}>{title}</h2>;
 return <dialog ref={root} className={`workspace-confirm-dialog workspace-close-dialog ${className}`} role="dialog" aria-modal="true" aria-label={label} aria-describedby={contentId} onPointerDown={event=>{
  backdropPress.current=dismissOnBackdrop&&event.isPrimary&&event.button===0&&hitsBackdrop(event)?{x:event.clientX,y:event.clientY}:null;
 }} onPointerCancel={()=>{backdropPress.current=null}} onClick={event=>{
  const press=backdropPress.current;
  backdropPress.current=null;
  // Keep the underlying page inert until the full backdrop click has arrived.
  if(!dismissOnBackdrop||!press||!hitsBackdrop(event)||Math.hypot(event.clientX-press.x,event.clientY-press.y)>10)return;
  event.preventDefault();event.stopPropagation();onCancel();
 }} onCancel={event=>{event.preventDefault();onCancel()}} onKeyDown={event=>{
  if(event.key!=='Tab')return;
  const controls=[...event.currentTarget.querySelectorAll<HTMLElement>('button:not([disabled]),a[href],input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[tabindex]')].filter(element=>element.tabIndex>=0&&element.getClientRects().length>0&&!element.closest('[hidden],[inert]'));
  const target=event.shiftKey?controls.at(-1):controls[0];
  if(target&&(document.activeElement===(event.shiftKey?controls[0]:controls.at(-1))||event.shiftKey&&document.activeElement===heading.current)){event.preventDefault();target.focus({preventScroll:true});}
 }}>
  <>{headerAction?<header className="workspace-confirm-heading"><span aria-hidden="true"/>{titleElement}<div className="workspace-confirm-header-action">{headerAction}</div></header>:titleElement}</>
  <div id={contentId} className="workspace-confirm-content">{children}</div>
  {actions&&<div className="workspace-confirm-actions workspace-close-actions">{actions}</div>}
 </dialog>;
}
