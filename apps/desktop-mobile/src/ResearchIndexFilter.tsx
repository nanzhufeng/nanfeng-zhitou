import {safeViewportBounds} from './safeViewport';
import {useId,useLayoutEffect,useRef} from 'react';
import {createPortal} from 'react-dom';
import {useMobileBack} from './mobileBack';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceListQuery} from './WorkspaceListLayout';
import './research-index-filter.css';

/** A transient query changes the existing directory, never its layout or records. */
export function ResearchIndexFilter({open,query,onChange,onToggle}:{open:boolean;query:string;onChange:(query:string)=>void;onToggle:()=>void}){
 const trigger=useRef<HTMLButtonElement>(null),dialog=useRef<HTMLDialogElement>(null),toggle=useRef(onToggle),id=useId();
 toggle.current=onToggle;
 const close=()=>{if(open)toggle.current()};
 useMobileBack(open,close,1100,()=>!!trigger.current?.checkVisibility({visibilityProperty:true}));
 useLayoutEffect(()=>{
  const popup=dialog.current,anchor=trigger.current;if(!open||!popup||!anchor)return;
  popup.showModal();
  const position=()=>{
   const {left,top,width,height}=safeViewportBounds();
   const rect=anchor.getBoundingClientRect();popup.style.width=Math.min(360,width-32)+'px';popup.style.maxHeight=Math.max(0,height-32)+'px';
   const size=popup.getBoundingClientRect(),below=rect.bottom+8;
   popup.style.left=Math.max(left+16,Math.min(rect.right-size.width,left+width-size.width-16))+'px';
   popup.style.top=Math.max(top+16,Math.min(below+size.height<=top+height-16?below:rect.top-size.height-8,top+height-size.height-16))+'px';
  };
  position();popup.querySelector<HTMLInputElement>('input')?.focus({preventScroll:true});
  const resize=new ResizeObserver(position);resize.observe(popup);
  window.addEventListener('resize',position);window.addEventListener('nanfeng-viewport-insets',position);window.addEventListener('scroll',position,true);window.visualViewport?.addEventListener('resize',position);window.visualViewport?.addEventListener('scroll',position);
  return()=>{resize.disconnect();window.removeEventListener('resize',position);window.removeEventListener('nanfeng-viewport-insets',position);window.removeEventListener('scroll',position,true);window.visualViewport?.removeEventListener('resize',position);window.visualViewport?.removeEventListener('scroll',position);popup.close();if(anchor.isConnected&&anchor.checkVisibility({visibilityProperty:true}))anchor.focus({preventScroll:true});};
 },[open]);
 return <><button ref={trigger} type="button" aria-label="筛选" aria-haspopup="dialog" aria-expanded={open} aria-controls={open?id:undefined} data-active={Boolean(query.trim())} title={query.trim()?`当前筛选：${query}`:undefined} onClick={onToggle}><WorkspaceIcon name="filter"/><span>筛选{query.trim()&&<span className="research-filter-indicator" aria-label="已启用筛选"/>}</span><WorkspaceIcon name="arrow"/></button>{open&&createPortal(<dialog ref={dialog} id={id} className="research-index-filter-popup" aria-label="筛选研究" onCancel={event=>{event.preventDefault();close()}} onClick={event=>{if(event.target!==event.currentTarget)return;const r=event.currentTarget.getBoundingClientRect();if(event.clientX<r.left||event.clientX>r.right||event.clientY<r.top||event.clientY>r.bottom)close()}}>
  <form onKeyDown={event=>{if(event.key==='Escape'){event.preventDefault();event.stopPropagation();close()}}} onSubmit={event=>{event.preventDefault();close()}}><h2><WorkspaceIcon name="filter"/>筛选研究</h2><WorkspaceListQuery label="筛选研究" value={query} onChange={onChange} placeholder="公司、代码或研究主题"/><div className="research-filter-actions"><button type="button" disabled={!query} onClick={()=>{onChange('');dialog.current?.querySelector<HTMLInputElement>('input')?.focus({preventScroll:true})}}>清除筛选</button><button type="submit">完成</button></div></form>
 </dialog>,document.body)}</>;
}
