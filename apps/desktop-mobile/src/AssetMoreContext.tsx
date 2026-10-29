import {createContext,useContext,useEffect,useLayoutEffect,useRef,useState,type ReactNode} from 'react';
import {AssetSourceContext} from './AssetSourceContext';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {useMobileBack} from './mobileBack';
import './asset-more-page.css';

const AssetMoreContext=createContext<{reading:boolean;open:(focus:HTMLElement)=>void;close:()=>void}|null>(null);
export const useAssetMore=()=>useContext(AssetMoreContext);
export function AssetMoreProvider({active,scope,children}:{active:boolean;scope:string;children:ReactNode}){
 const source=useContext(AssetSourceContext),[reading,setReading]=useState(false),root=useRef<HTMLDivElement>(null);
 const origin=useRef<{main:HTMLElement|null;scroll:number;focus:HTMLElement}|null>(null),returning=useRef(false);
 const close=()=>{returning.current=true;setReading(false)};
 const open=(focus:HTMLElement)=>{const main=root.current?.closest<HTMLElement>('.investment-main')??null;origin.current={main,scroll:main?.scrollTop??0,focus};returning.current=false;setReading(true)};
 useEffect(()=>{setReading(false);origin.current=null;returning.current=false},[active,scope,source]);
 useMobileBack(active&&reading,close,30);
 useLayoutEffect(()=>{if(!active)return;const main=root.current?.closest<HTMLElement>('.investment-main');if(reading){if(main)main.scrollTop=0;root.current?.querySelector<HTMLElement>('h2')?.focus({preventScroll:true});}else if(returning.current){returning.current=false;const old=origin.current;if(old?.main?.isConnected)old.main.scrollTop=old.scroll;if(old?.focus?.isConnected)old.focus.focus({preventScroll:true});}},[active,reading]);
 return <AssetMoreContext.Provider value={active?{reading,open,close}:null}><div ref={root} className={active&&reading?'asset-more-page asset-tools-page':undefined}>{active&&reading&&<WorkspaceSectionHeading title="更多" onBack={close} backLabel="返回资产"/>}{children}</div></AssetMoreContext.Provider>;
}
/** Keep forms mounted so opening More and returning never discards a draft. */
export function AssetMoreContent({children}:{children:ReactNode}){const more=useAssetMore();return <div hidden={!!more&&!more.reading}>{children}</div>}
