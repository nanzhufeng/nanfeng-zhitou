import {safeViewportBounds} from './safeViewport';
import {Children,isValidElement,useEffect,useId,useLayoutEffect,useRef,useState,type ReactNode} from 'react';
import {createPortal} from 'react-dom';
import {useMobileBack} from './mobileBack';
import './research-select.css';

type Option={value:string;label:ReactNode;group?:string;disabled:boolean};
type PopupAction={position?:'start'|'end';label:string;icon?:ReactNode;onClick:()=>void};
type Props={popupAction?:PopupAction;popupOnly?:boolean;triggerContent?:ReactNode;label:string;value:string;disabled?:boolean;onValueChange:(value:string)=>void;children:ReactNode};
function optionsOf(children:ReactNode,group?:string):Option[]{
 const options:Option[]=[];
 Children.forEach(children,child=>{
  if(!isValidElement<{value?:string;children?:ReactNode;label?:string;disabled?:boolean}>(child))return;
  if(child.type==='optgroup')options.push(...optionsOf(child.props.children,child.props.label));
  else if(child.type==='option')options.push({value:String(child.props.value??''),label:child.props.children,group,disabled:Boolean(child.props.disabled)});
 });return options;
}
export function ResearchSelect({label,value,disabled=false,onValueChange,children,popupOnly=false,triggerContent,popupAction}:Props){
 const queries=['(max-width: 900px)','(pointer: coarse)'];
 const [touch,setTouch]=useState(()=>typeof window!=='undefined'&&queries.some(query=>window.matchMedia(query).matches)),[open,setOpen]=useState(false);
 const trigger=useRef<HTMLButtonElement>(null),dialog=useRef<HTMLDialogElement>(null);const id=useId();
 const options=optionsOf(children);const selected=options.find(option=>option.value===value);
 const close=()=>setOpen(false);
 useMobileBack(open,close,1100);
 useEffect(()=>{const media=queries.map(query=>window.matchMedia(query));const update=()=>{setTouch(media.some(item=>item.matches));close()};media.forEach(item=>item.addEventListener('change',update));return()=>media.forEach(item=>item.removeEventListener('change',update))},[]);
 useEffect(()=>{if(disabled)close()},[disabled]);
 useLayoutEffect(()=>{
  if(!open||(!touch&&!popupOnly&&!popupAction))return;
  const element=dialog.current,anchor=trigger.current;if(!element||!anchor)return;
  element.showModal();
  const position=()=>{
   const rect=anchor.getBoundingClientRect(),viewport=window.visualViewport;
   const {left,top,width,height}=safeViewportBounds();
   element.style.maxHeight=Math.max(0,height-32)+'px';element.style.width=Math.min(Math.max(240,rect.width),width-32)+'px';
   const size=element.getBoundingClientRect();
   element.style.left=Math.max(left+16,Math.min(rect.left,left+width-size.width-16))+'px';
   const y=rect.bottom+8+size.height<=top+height-16?rect.bottom+8:rect.top-size.height-8;
   element.style.top=Math.max(top+16,Math.min(y,top+height-size.height-16))+'px';
  };
  position();
  // Source options can arrive after opening. Refit the same popup rather than
  // keeping the short list's origin when its content grows beyond the viewport.
  const resize=typeof window.ResizeObserver==='function'?new window.ResizeObserver(position):null;
  resize?.observe(element);
  const rows=Array.from(element.querySelectorAll<HTMLButtonElement>('[role="option"]:not(:disabled),.research-choice-action-button:not(:disabled)'));
  (rows.find(row=>row.getAttribute('aria-selected')==='true')??rows[0])?.focus({preventScroll:true});
  window.addEventListener('resize',position);window.addEventListener('nanfeng-viewport-insets',position);window.addEventListener('scroll',position,true);window.visualViewport?.addEventListener('resize',position);window.visualViewport?.addEventListener('scroll',position);
  return()=>{resize?.disconnect();window.removeEventListener('resize',position);window.removeEventListener('nanfeng-viewport-insets',position);window.removeEventListener('scroll',position,true);window.visualViewport?.removeEventListener('resize',position);window.visualViewport?.removeEventListener('scroll',position);element.close();if(anchor.isConnected&&!anchor.disabled&&document.hasFocus())anchor.focus({preventScroll:true})};
 },[open,touch,popupOnly]);
 const action=popupAction&&<div className={`research-choice-action${popupAction.position==='start'?' is-start':''}`}><button type="button" className="research-choice-action-button" disabled={disabled} onClick={()=>{if(disabled)return;close();popupAction.onClick()}}>{popupAction.icon}<span>{popupAction.label}</span></button></div>;
 if(!touch&&!popupOnly&&!popupAction)return <select aria-label={label} value={value} disabled={disabled} onChange={event=>onValueChange(event.target.value)}>{children}</select>;
 return <><button ref={trigger} type="button" className="research-choice-trigger" aria-label={label} aria-haspopup="dialog" aria-controls={open?id:undefined} aria-expanded={open} disabled={disabled} onClick={()=>setOpen(true)}>{triggerContent??selected?.label??options[0]?.label}</button>{open&&createPortal(
  <dialog ref={dialog} id={id} className="research-choice-popup" aria-label={`${label}选项`} onCancel={event=>{event.preventDefault();close()}} onClick={event=>{
   if(event.target!==event.currentTarget)return;const rect=event.currentTarget.getBoundingClientRect();
   if(event.clientX<rect.left||event.clientX>rect.right||event.clientY<rect.top||event.clientY>rect.bottom)close();
  }} onKeyDown={event=>{
   const rows=Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>('[role="option"]:not(:disabled),.research-choice-action-button:not(:disabled)'));
   const index=rows.indexOf(document.activeElement as HTMLButtonElement);
   if(event.key==='Escape'){event.preventDefault();close();return}
   if(['ArrowDown','ArrowUp','Home','End'].includes(event.key)&&rows.length){event.preventDefault();const next=event.key==='Home'?0:event.key==='End'?rows.length-1:event.key==='ArrowDown'?(index+1)%rows.length:(index-1+rows.length)%rows.length;rows[next].focus()}
   if(event.key==='Tab'){
    const controls=Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>('button:not(:disabled)'));const first=controls[0],last=controls.at(-1);
    if(event.shiftKey&&document.activeElement===first){event.preventDefault();last?.focus()}else if(!event.shiftKey&&document.activeElement===last){event.preventDefault();first?.focus()}
   }
  }}>{popupAction?.position==='start'&&action}<div role="listbox" aria-label={label}>{options.map((option,index)=><div key={option.value}>{option.group&&option.group!==options[index-1]?.group&&<p className="research-choice-group">{option.group}</p>}<button type="button" role="option" value={option.value} aria-selected={option.value===value} disabled={disabled||option.disabled} onClick={()=>{if(disabled||option.disabled)return;close();if(option.value!==value)onValueChange(option.value)}}><input aria-hidden="true" type="radio" tabIndex={-1} checked={option.value===value} readOnly/><span>{option.label}</span></button></div>)}</div>{popupAction?.position!=='start'&&action}</dialog>,trigger.current?.closest('.workspace-product')??document.body)}</>;
}
