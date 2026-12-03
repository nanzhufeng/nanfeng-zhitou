import {WorkspaceIcon} from './WorkspaceIcon';
import {useLayoutEffect,useRef,useState} from 'react';
import {createPortal} from 'react-dom';
import {appSkin,appSkins,skinStyle,skinSelectionTick,type AppSkinId} from './appSkins';
import {useMobileBack} from './mobileBack';
import './app-skins.css';

export function AppSkinSetting({value,onChange}:{value?:AppSkinId;onChange:(id:AppSkinId)=>void}){
 const [open,setOpen]=useState(false),skin=appSkin(value);
 return <><button type="button" className="app-skin-entry" style={skinStyle(skin.id)} aria-label={`皮肤：${skin.name}`} aria-haspopup="dialog" onClick={()=>setOpen(true)}><span><small>皮肤</small><strong>{skin.name}</strong></span><span className="app-skin-thumbnail" aria-hidden="true"/><WorkspaceIcon name="arrow"/></button>{open&&<AppSkinPicker value={skin.id} onChange={onChange} onClose={()=>setOpen(false)}/>}</>;
}
function AppSkinPicker({value,onChange,onClose}:{value:AppSkinId;onChange:(id:AppSkinId)=>void;onClose:()=>void}){
 const root=useRef<HTMLDialogElement>(null),track=useRef<HTMLDivElement>(null),current=useRef(appSkins.findIndex(s=>s.id===value)),frame=useRef(0);
 const [selected,setSelected]=useState(current.current);
 useMobileBack(true,onClose,1100);
 useLayoutEffect(()=>{
  const dialog=root.current!,origin=document.activeElement as HTMLElement|null;
  dialog.showModal();const scroller=track.current!,row=scroller.children[current.current] as HTMLElement;
  scroller.scrollTop=scroller.scrollTop+row.getBoundingClientRect().top-scroller.getBoundingClientRect().top-(scroller.clientHeight-row.offsetHeight)/2;
  scroller.focus({preventScroll:true});
  return()=>{cancelAnimationFrame(frame.current);dialog.close();if(origin?.isConnected)origin.focus({preventScroll:true})};
 },[]);
 function choose(index:number){
  if(index===current.current)return;
  current.current=index;setSelected(index);skinSelectionTick();onChange(appSkins[index].id);
 }
 function inspectScroll(){cancelAnimationFrame(frame.current);frame.current=requestAnimationFrame(()=>{
  const el=track.current;if(!el)return;
  const center=el.getBoundingClientRect().top+el.clientHeight/2;
  let best=0,distance=Infinity;[...el.children].forEach((row,i)=>{const r=row.getBoundingClientRect(),d=Math.abs(r.top+r.height/2-center);if(d<distance){distance=d;best=i}});choose(best);
 })}
 function move(index:number){const row=track.current?.children[index] as HTMLElement|undefined;if(!row)return;const el=track.current!;el.scrollTo({top:el.scrollTop+row.getBoundingClientRect().top-el.getBoundingClientRect().top-(el.clientHeight-row.offsetHeight)/2,behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'instant':'smooth'})}
 return createPortal(<dialog ref={root} className="app-skin-dialog" aria-label="选择皮肤" onCancel={e=>{e.preventDefault();onClose()}} onClick={e=>{if(e.target!==e.currentTarget)return;const r=e.currentTarget.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)onClose()}}>
  <h2>选择皮肤</h2><p>上下滑动，居中选中即应用</p>
  <div ref={track} className="app-skin-wheel" role="listbox" aria-label="皮肤滚轮" tabIndex={0} aria-activedescendant={`skin-${appSkins[selected].id}`} onScroll={inspectScroll} onKeyDown={e=>{let next=selected;if(e.key==='ArrowDown')next=Math.min(appSkins.length-1,selected+1);else if(e.key==='ArrowUp')next=Math.max(0,selected-1);else if(e.key==='Home')next=0;else if(e.key==='End')next=appSkins.length-1;else return;e.preventDefault();move(next)}}>
   {appSkins.map((skin,i)=><div id={`skin-${skin.id}`} key={skin.id} role="option" aria-selected={i===selected} className="app-skin-option" style={skinStyle(skin.id)} onClick={()=>move(i)}><span><strong>{skin.name}</strong><small>{skin.description}</small></span>{i===selected&&<span className="app-skin-check" aria-hidden="true">✓</span>}</div>)}
  </div><div className="app-skin-footer"><span aria-live="polite">{appSkins[selected].name}</span><button type="button" onClick={onClose}>完成</button></div>
 </dialog>,document.body);
}
