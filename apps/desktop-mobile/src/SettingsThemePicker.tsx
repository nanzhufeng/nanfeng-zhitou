import {useLayoutEffect,useRef,useState} from 'react';
import {createPortal} from 'react-dom';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useMobileBack} from './mobileBack';
import './settings-theme-picker.css';

const themeLabels:Record<string,string>={orange:'橙色',green:'绿色',purple:'紫色',black:'黑色',blue:'蓝色',pink:'粉色',yellow:'黄色'};
export function SettingsThemePicker({value,colors,onChange}:{value:string;colors:Record<string,string>;onChange:(value:string)=>void}){
 const [open,setOpen]=useState(false);
 return <><button type="button" className="settings-theme-entry" aria-haspopup="dialog" aria-label={`主题色：${themeLabels[value]}`} onClick={()=>setOpen(true)}><WorkspaceIcon name="palette"/><span>主题色</span><span className="settings-theme-current"><i style={{background:colors[value]}} aria-hidden="true"/>{themeLabels[value]}</span></button>{open&&<ThemeDialog value={value} colors={colors} onChange={onChange} onClose={()=>setOpen(false)}/>}</>;
}
function ThemeDialog({value,colors,onChange,onClose}:{value:string;colors:Record<string,string>;onChange:(value:string)=>void;onClose:()=>void}){
 const dialog=useRef<HTMLDialogElement>(null);
 useMobileBack(true,onClose,1100);
 useLayoutEffect(()=>{
  const el=dialog.current!,origin=document.activeElement as HTMLElement|null;
  el.showModal();el.querySelector<HTMLButtonElement>('[aria-pressed=true]')?.focus({preventScroll:true});
  return()=>{el.close();if(origin?.isConnected)origin.focus({preventScroll:true})};
 },[]);
 return createPortal(<dialog ref={dialog} className="settings-theme-dialog" aria-label="主题色" onCancel={event=>{event.preventDefault();onClose()}} onClick={event=>{if(event.target!==event.currentTarget)return;const r=event.currentTarget.getBoundingClientRect();if(event.clientX<r.left||event.clientX>r.right||event.clientY<r.top||event.clientY>r.bottom)onClose()}}>
  <h2>主题色</h2>
  {Object.entries(themeLabels).map(([id,label])=><button type="button" key={id} aria-pressed={id===value} onClick={()=>{if(id!==value)onChange(id);onClose()}}><i style={{background:colors[id]}} aria-hidden="true"/><span>{label}</span><span className="settings-theme-check">{id===value&&<WorkspaceIcon name="check"/>}</span></button>)}
 </dialog>,document.body);
}
