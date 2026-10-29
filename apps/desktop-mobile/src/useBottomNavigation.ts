import {useLayoutEffect,useState,type RefObject} from 'react';
import type {WorkspaceView} from './workspaceNavigation';
const roots=new Set<WorkspaceView>(['overview','market','watchlist','research','valuation','opportunities','journal','portfolio','funds']);
/** Retained inactive panels must not contribute their nested navigation depth. */
export function useBottomNavigation(rootRef:RefObject<HTMLElement|null>,view:WorkspaceView){
 const [nested,setNested]=useState({view,nested:false});
 useLayoutEffect(()=>{
  const root=rootRef.current;if(!root)return;
  const update=()=>{const next=[...root.querySelectorAll<HTMLElement>('[data-navigation-depth="detail"]')].some(element=>!element.closest('[hidden]')&&element.getClientRects().length>0&&getComputedStyle(element).visibility!=='hidden');setNested(previous=>previous.view===view&&previous.nested===next?previous:{view,nested:next})};
  const observer=new MutationObserver(update);
  observer.observe(root,{subtree:true,childList:true,attributes:true,attributeFilter:['hidden','data-navigation-depth','class','style','open']});
  window.addEventListener('resize',update);update();
  return()=>{observer.disconnect();window.removeEventListener('resize',update)};
 },[rootRef,view]);
 return roots.has(view)&&!(nested.view===view&&nested.nested);
}
