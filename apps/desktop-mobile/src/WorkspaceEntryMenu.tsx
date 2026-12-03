import {workspaceMenuPresentation,workspaceMenuGroups} from './workspaceMenuPresentation';
import {createContext,useCallback,useContext,useId,useLayoutEffect,useMemo,useRef,useState,type ReactNode} from 'react';
import {createPortal} from 'react-dom';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspacePageHeading} from './WorkspacePageHeading';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import './workspace-entry-menu.css';

type Icon=Parameters<typeof WorkspaceIcon>[0]['name'];
type Entry={id:string;label:string;icon:Icon;order:number;disabled?:boolean;action?:(trigger:HTMLButtonElement)=>void};
type Menu={active:boolean;selected:string|null;outlet:HTMLDivElement|null;notices:HTMLDivElement|null;register:(entry:Entry)=>()=>void;close:()=>void;title:string};
const MenuContext=createContext<Menu|null>(null);

/** One entry list and one reading surface. Portals retain the original forms and contexts. */
export function WorkspaceEntryMenu({children,enabled=true,active=true,scope,title='更多',onBack,backLabel='返回上一页'}:{children:ReactNode;enabled?:boolean;active?:boolean;scope:string;title?:string;onBack?:()=>void;backLabel?:string}){
 const parentMenu=useContext(MenuContext);
 const reading=useWorkspaceSourceReading<string,HTMLDivElement>({active:enabled&&active,scope,backPriority:85});
 const [entries,setEntries]=useState<Entry[]>([]),[outlet,setOutlet]=useState<HTMLDivElement|null>(null),[notices,setNotices]=useState<HTMLDivElement|null>(null);
 const register=useCallback((entry:Entry)=>{setEntries(old=>[...old.filter(item=>item.id!==entry.id),entry]);return()=>setEntries(old=>old.filter(item=>item!==entry));},[]);
 const selected=entries.find(entry=>entry.id===reading.reading);
 const groups=workspaceMenuGroups.map(name=>({name,entries:[...entries].sort((a,b)=>a.order-b.order||a.label.localeCompare(b.label,'zh-CN')).map(entry=>({...entry,presentation:workspaceMenuPresentation(entry.label,entry.icon)})).filter(entry=>entry.presentation.group===name)})).filter(group=>group.entries.length);
 const menu=useMemo(()=>({active,selected:reading.reading,outlet,notices,register,close:reading.close,title}),[active,reading.reading,outlet,notices,register,title]);
 const previousActive=useRef(false);
 useLayoutEffect(()=>{if(enabled&&active&&(reading.reading||!previousActive.current))reading.root.current?.querySelector<HTMLElement>(reading.reading?'.workspace-entry-page:not([hidden]) .workspace-page-heading>button':'.workspace-menu-tiles>button')?.focus({preventScroll:true});previousActive.current=enabled&&active;},[enabled,active,reading.reading]);
 // A disappearing permission-gated entry must not leave its old reader visible.
 useLayoutEffect(()=>{if(reading.reading&&!selected)reading.drop();},[reading.reading,!!selected]);
 return <MenuContext.Provider value={enabled?menu:parentMenu}><div ref={reading.root} className="workspace-entry-menu" data-menu-active={enabled&&active||undefined} data-navigation-depth={enabled&&active?"detail":undefined}>
  <div hidden={!enabled||!active||!!selected} className="workspace-entry-index"><div className="workspace-entry-menu-heading">{onBack&&<WorkspacePageHeading title={title} onBack={onBack} backLabel={backLabel}/>}</div><nav className="workspace-entry-list workspace-entry-grid" aria-label={title}>{groups.map(group=><section className="workspace-menu-group" key={group.name} aria-label={group.name}><h2>{group.name}</h2><div className="workspace-menu-tiles">{group.entries.map(entry=><button type="button" key={entry.id} aria-label={entry.label} disabled={entry.disabled} onClick={event=>entry.action?entry.action(event.currentTarget):reading.open(entry.id,event.currentTarget)}><WorkspaceIcon name={entry.presentation.icon}/><span>{entry.presentation.name}</span></button>)}</div></section>)}</nav></div>
  <section ref={reading.reader} hidden={!enabled||!active||!selected} className="workspace-entry-reading"><div ref={setOutlet}/></section>
  <div ref={setNotices} hidden={!enabled||!active} className="workspace-entry-notices"/>
  <div className="workspace-entry-origins" hidden={enabled&&active}>{children}</div>
 </div></MenuContext.Provider>;
}

/** Keep a parent's operation failure visible while its form is in a secondary page. */
export function WorkspaceMenuNotice({children}:{children:ReactNode}){
 const menu=useContext(MenuContext);
 return menu?.active?menu.notices?createPortal(children,menu.notices):null:<>{children}</>;
}

export function WorkspaceMenuEntry({label,icon='file',order=100,disabled=false,children,inline=false,hidden=false,fallback}:{label:string;icon?:Icon;order?:number;disabled?:boolean;children:ReactNode;inline?:boolean;hidden?:boolean;fallback?:{open?:boolean;summaryHidden?:boolean;className?:string;ariaLabel?:string}}){
 const context=useContext(MenuContext),menu=inline?null:context,id=useId(),anchor=useRef<HTMLDivElement>(null);
 // Move one portal host instead of changing portal targets: local form state survives
 // entry navigation AND moving between the asset page and account/settings modules.
 const [host]=useState(()=>document.createElement('div'));
 useLayoutEffect(()=>{const parent=menu?.outlet??anchor.current;if(parent)parent.appendChild(host);return()=>host.remove();},[host,menu?.outlet]);
 useLayoutEffect(()=>!hidden?menu?.register({id,label,icon,order,disabled}):undefined,[menu?.register,id,label,icon,order,disabled,hidden]);
 return <><div ref={anchor} hidden={!!menu||hidden}/>{createPortal(<section hidden={hidden||!!menu&&(!menu.active||menu.selected!==id)} className={menu?'workspace-entry-page workspace-form-layout':undefined} data-navigation-depth={menu?'detail':undefined} aria-label={label}>
 {menu&&<WorkspacePageHeading title={label} onBack={menu.close} backLabel={'返回'+menu.title}/>}
 <details key="content" open={menu?true:fallback?!!fallback.open:true} className={menu?'workspace-entry-body':fallback?.className} aria-label={fallback?.ariaLabel}><summary hidden={!!menu||fallback?.summaryHidden||!fallback}>{label}</summary>{children}</details>
 </section>,host)}</>;
}

/** Existing navigation is kept with its original owner; entry clicks never duplicate writes. */
export function WorkspaceMenuAction({label,icon='file',order=100,disabled=false,onOpen}:{label:string;icon?:Icon;order?:number;disabled?:boolean;onOpen:(trigger:HTMLButtonElement)=>void}){
 const menu=useContext(MenuContext),id=useId(),action=useRef(onOpen);action.current=onOpen;
 useLayoutEffect(()=>menu?.register({id,label,icon,order,disabled,action:trigger=>action.current(trigger)}),[menu?.register,id,label,icon,order,disabled]);
 return menu?null:<button type="button" disabled={disabled} onClick={event=>onOpen(event.currentTarget)}><WorkspaceIcon name={icon}/><span>{label}</span></button>;
}
