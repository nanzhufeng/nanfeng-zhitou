import {Children,Fragment,isValidElement,cloneElement,createContext,useContext,useEffect,useLayoutEffect,useRef,useState,type ReactNode} from 'react';
import {AssetSourceContext} from './AssetSourceContext';
import {WorkspaceEntryMenu,WorkspaceMenuEntry} from './WorkspaceEntryMenu';
import {WorkspacePanel} from './WorkspacePanel';
import type {WorkspaceIcon} from './WorkspaceIcon';
import {useMobileBack} from './mobileBack';
import './asset-more-page.css';

const AssetMoreContext=createContext<{reading:boolean;open:(focus:HTMLElement)=>void;close:()=>void}|null>(null);
export const useAssetMore=()=>useContext(AssetMoreContext);
export function AssetMoreProvider({active,scope,children}:{active:boolean;scope:string;children:ReactNode}){
 const source=useContext(AssetSourceContext),[reading,setReading]=useState(false),root=useRef<HTMLDivElement>(null);
 const origin=useRef<{main:HTMLElement|null;scroll:number;focus:HTMLElement}|null>(null),returning=useRef(false);
 const close=()=>{returning.current=true;setReading(false)};
 const open=(focus:HTMLElement)=>{const main=root.current?.closest<HTMLElement>('.investment-main')??null;origin.current={main,scroll:main?.scrollTop??0,focus};returning.current=false;setReading(true)};
 useEffect(()=>{setReading(false);origin.current=null;returning.current=false},[scope,source]);
 useMobileBack(active&&reading,close,30);
 useLayoutEffect(()=>{if(!active)return;const main=root.current?.closest<HTMLElement>('.investment-main');if(reading){if(main)main.scrollTop=0;root.current?.querySelector<HTMLElement>('h2')?.focus({preventScroll:true});}else if(returning.current){returning.current=false;const old=origin.current;if(old?.main?.isConnected)old.main.scrollTop=old.scroll;if(old?.focus?.isConnected)old.focus.focus({preventScroll:true});}},[active,reading]);
 return <AssetMoreContext.Provider value={active?{reading,open,close}:null}><div ref={root} className={active&&reading?'asset-more-page asset-tools-page':undefined}><WorkspaceEntryMenu enabled={active} active={reading} scope={scope+':'+source} title="更多" onBack={close} backLabel="返回资产">{children}</WorkspaceEntryMenu></div></AssetMoreContext.Provider>;
}
/** Keep forms mounted so opening More and returning never discards a draft. */
type Icon=Parameters<typeof WorkspaceIcon>[0]['name'];
const maintenanceIcons:Record<string,Icon>={'账户与录入管理':'building','定存与负债管理':'coins','IBKR 数据归档 · Flex 与官方 PDF':'file','净资产与负债来源':'asset','身份多币种汇总与历史审阅':'trend'};
function maintenanceEntries(children:ReactNode,inline:boolean,hidden=false):ReactNode{return Children.map(children,child=>{
 if(!isValidElement<{children?:ReactNode;hidden?:boolean;active?:boolean;open?:boolean;className?:string;'aria-label'?:string}>(child))return child;
 if(child.type===Fragment)return <Fragment key={child.key}>{maintenanceEntries(child.props.children,inline,hidden)}</Fragment>;
 if(child.type===WorkspacePanel)return cloneElement(child,undefined,maintenanceEntries(child.props.children,inline,hidden||!child.props.active));
 if(child.type!=='details')return child;
 const parts=Children.toArray(child.props.children),heading=parts.find(p=>isValidElement(p)&&p.type==='summary');
 if(!isValidElement<{children?:ReactNode;hidden?:boolean}>(heading)||typeof heading.props.children!=='string')return child;
 const label=heading.props.children;
 return <WorkspaceMenuEntry key={child.key??label} label={label} icon={maintenanceIcons[label]??'file'} order={200} inline={inline} hidden={hidden||child.props.hidden} fallback={{open:child.props.open,summaryHidden:heading.props.hidden,className:child.props.className,ariaLabel:child.props['aria-label']}}>{parts.filter(p=>p!==heading)}</WorkspaceMenuEntry>;
});}
export function AssetMoreContent({children}:{children:ReactNode}){const more=useAssetMore();return <>{maintenanceEntries(children,!more)}</>;}
