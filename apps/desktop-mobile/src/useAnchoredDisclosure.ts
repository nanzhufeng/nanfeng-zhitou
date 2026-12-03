import {safeViewportBounds} from './safeViewport';
import {useLayoutEffect,useRef,type RefObject} from 'react';
import './workspace-action-menu.css';

/** Shared placement and keyboard ownership for the existing details menus. */
export function useAnchoredDisclosure(ref:RefObject<HTMLDetailsElement|null>,open:boolean,close:()=>void,enabled=true,selector=':scope > nav'){
 const closeRef=useRef(close);closeRef.current=close;
 useLayoutEffect(()=>{
  if(!enabled)return;
  const root=ref.current,anchor=root?.querySelector<HTMLElement>(':scope > summary'),menu=root?.querySelector<HTMLElement>(selector);
  if(!root||!anchor||!menu)return;
  const originalStyle=menu.getAttribute('style');
  const position=()=>{
   if(!root.open||!anchor.getClientRects().length)return;
   const {left,top,width,height}=safeViewportBounds();
   menu.style.position='fixed';menu.style.right='auto';menu.style.bottom='auto';menu.style.maxWidth=Math.max(0,width-32)+'px';menu.style.maxHeight=Math.max(0,height-32)+'px';menu.style.overflow='auto';
   const trigger=anchor.getBoundingClientRect(),size=menu.getBoundingClientRect();
   menu.style.left=Math.max(left+16,Math.min(trigger.right-size.width,left+width-size.width-16))+'px';
   const y=trigger.bottom+8+size.height<=top+height-16?trigger.bottom+8:trigger.top-size.height-8;
   menu.style.top=Math.max(top+16,Math.min(y,top+height-size.height-16))+'px';
  };
  const outside=(event:PointerEvent)=>{
   // A portalled selector belongs to this menu only when one of its actual
   // controls owns that exact dialog. Other overlays remain outside clicks.
   const popup=event.target instanceof window.Element?event.target.closest('dialog.research-choice-popup'):null;
   if(popup&&[...root.querySelectorAll('[aria-controls]')].some(control=>control.getAttribute('aria-controls')===popup.id))return;
   if(root.open&&!root.contains(event.target as Node))closeRef.current();
  };
  const key=(event:KeyboardEvent)=>{
   if(!root.open||event.defaultPrevented)return;
   if(event.key==='Escape'){event.preventDefault();event.stopPropagation();closeRef.current();anchor.focus({preventScroll:true});return;}
   if((event.target as HTMLElement).matches('input,select,textarea'))return;
   if(!['ArrowDown','ArrowUp','Home','End'].includes(event.key))return;
   const rows=Array.from(menu.querySelectorAll<HTMLElement>('button:not(:disabled),summary'));
   if(!rows.length)return;event.preventDefault();const i=rows.indexOf(document.activeElement as HTMLElement);
   const next=event.key==='Home'?0:event.key==='End'?rows.length-1:event.key==='ArrowDown'?(i+1)%rows.length:i<0?rows.length-1:(i-1+rows.length)%rows.length;
   rows[next].focus();
  };
  const changes=new MutationObserver(position);changes.observe(root,{attributes:true,attributeFilter:['open']});
  position();const observer=typeof window.ResizeObserver==='function'?new window.ResizeObserver(position):null;observer?.observe(menu);
  document.addEventListener('pointerdown',outside,true);root.addEventListener('keydown',key);root.addEventListener('toggle',position);
  window.addEventListener('resize',position);window.addEventListener('nanfeng-viewport-insets',position);window.addEventListener('scroll',position,true);window.visualViewport?.addEventListener('resize',position);window.visualViewport?.addEventListener('scroll',position);
  return()=>{changes.disconnect();observer?.disconnect();document.removeEventListener('pointerdown',outside,true);root.removeEventListener('keydown',key);root.removeEventListener('toggle',position);window.removeEventListener('resize',position);window.removeEventListener('nanfeng-viewport-insets',position);window.removeEventListener('scroll',position,true);window.visualViewport?.removeEventListener('resize',position);window.visualViewport?.removeEventListener('scroll',position);if(originalStyle===null)menu.removeAttribute('style');else menu.setAttribute('style',originalStyle);};
 },[ref,open,enabled,selector]);
}
