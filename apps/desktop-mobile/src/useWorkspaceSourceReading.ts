import {useLayoutEffect,useRef,useState} from 'react';
import {useMobileBack} from './mobileBack';
export function workspaceSourceIsVisible(node:HTMLElement|null){if(!node||!node.isConnected||node.closest('details:not([open]),[hidden]'))return false;return typeof node.checkVisibility==='function'?node.checkVisibility({visibilityProperty:true}):true;}
/** Local reading/return only; source validation and business state stay with the caller. */
export function useWorkspaceSourceReading<T,R extends HTMLElement=HTMLDetailsElement>({active,scope,retainWhenInactive=false,backPriority=90}:{active:boolean;scope:string;retainWhenInactive?:boolean;backPriority?:number}){
 const root=useRef<R>(null),reader=useRef<HTMLElement>(null),[reading,setReading]=useState<T|null>(null);
 const origin=useRef<{scroll:number;main:HTMLElement|null;focus:HTMLElement;scope:string}|null>(null),returning=useRef(false),previous=useRef(scope);
 function drop(){origin.current=null;returning.current=false;setReading(null)}
 function close(){returning.current=true;setReading(null)}
 const context=useRef({active,scope}),wasActive=useRef(active);context.current={active,scope};
 function capture(focus:HTMLElement){if(!context.current.active)return;const main=root.current?.closest<HTMLElement>('.investment-main')??null;origin.current={scroll:main?.scrollTop??0,main,focus,scope:context.current.scope};returning.current=false;}
 function show(value:T){if(!context.current.active||!origin.current||origin.current.scope!==context.current.scope)return;returning.current=false;setReading(value)}
 function open(value:T,focus:HTMLElement){capture(focus);show(value)}

 useMobileBack(active&&reading!==null,close,backPriority,()=>active&&reading!==null&&workspaceSourceIsVisible(root.current));
 useLayoutEffect(()=>{
  const resumed=!wasActive.current&&active;wasActive.current=active;
  if(previous.current!==scope||!active&&!retainWhenInactive){previous.current=scope;drop();return;}
  // A retained reader stays inert while hidden; its parent restores module scroll.
  if(!active||resumed&&retainWhenInactive)return;
  if(reading){const node=reader.current,main=root.current?.closest<HTMLElement>('.investment-main');if(main&&node){const bar=main.querySelector('.investment-topbar')?.getBoundingClientRect();main.scrollTop+=node.getBoundingClientRect().top-(bar?.bottom??main.getBoundingClientRect().top)-16;}node?.querySelector<HTMLElement>('h2')?.focus({preventScroll:true});return;}
  if(returning.current){returning.current=false;const saved=origin.current;origin.current=null;if(saved?.main?.isConnected)saved.main.scrollTop=saved.scroll;if(saved?.focus?.isConnected)saved.focus.focus({preventScroll:true});}
 },[active,scope,reading,retainWhenInactive]);
 return {root,reader,reading,open,capture,show,close,drop};
}
