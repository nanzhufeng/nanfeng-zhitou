import {useLayoutEffect,useState,type RefObject} from 'react';
import {researchNavigation,type WorkspaceView} from './workspaceNavigation';
const roots=new Set<WorkspaceView>(['overview','market','watchlist','research','valuation','opportunities','journal','portfolio','funds']);
const pageSurface='[data-viewport-surface="page"]';
/** Retained inactive panels must not contribute their nested navigation depth. */
export function useBottomNavigation(rootRef:RefObject<HTMLElement|null>,view:WorkspaceView){
 const [nested,setNested]=useState({view,nested:false});
 useLayoutEffect(()=>{
  const root=rootRef.current;if(!root||!roots.has(view))return;
  // Research records and editors stay inside their four-tab workbench.
  // Only a separate full-viewport surface owns its own navigation.
  const selector=researchNavigation.some(item=>item.id===view)?pageSurface:
   '[data-navigation-depth="detail"],'+pageSurface;
  let frame=0,candidates:HTMLElement[]=[];
  const update=()=>{frame=0;candidates=[...root.querySelectorAll<HTMLElement>(selector)];const next=candidates.some(element=>!element.closest('[hidden]')&&element.getClientRects().length>0&&getComputedStyle(element).visibility!=='hidden');setNested(previous=>previous.view===view&&previous.nested===next?previous:{view,nested:next})};
  const schedule=()=>{if(!frame)frame=window.requestAnimationFrame(update)};
  const hasMarker=(node:Node)=>node instanceof HTMLElement&&(node.matches(selector)||!!node.querySelector(selector));
  const observer=new MutationObserver(records=>{
   // Text/quote updates and unrelated controls cannot change navigation depth.
   // Avoid forcing a layout in the mutation microtask after every React commit.
   if(records.some(record=>record.type==='attributes'
    ? record.target instanceof HTMLElement&&(record.target.matches(selector)||candidates.some(element=>record.target===element||(record.target as HTMLElement).contains(element)))
    : [...record.addedNodes,...record.removedNodes].some(hasMarker)))schedule();
  });
  observer.observe(root,{subtree:true,childList:true,attributes:true,attributeFilter:['hidden','data-navigation-depth','data-viewport-surface','class','style','open']});
  window.addEventListener('resize',schedule);window.addEventListener('nanfeng-viewport-insets',schedule);update();
  return()=>{observer.disconnect();window.cancelAnimationFrame(frame);window.removeEventListener('resize',schedule);window.removeEventListener('nanfeng-viewport-insets',schedule)};
 },[rootRef,view]);
 return roots.has(view)&&!(nested.view===view&&nested.nested);
}
