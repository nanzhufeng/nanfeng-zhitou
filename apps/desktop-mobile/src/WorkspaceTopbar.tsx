import {useLayoutEffect,useRef} from 'react';
import {AssetPlatformSelect} from './AssetPlatformSelect';
import {AccountAvatar} from './AccountAvatar';
import {WorkspaceIcon} from './WorkspaceIcon';
import type {BrokerAssetSource} from './AssetSourceContext';
import './workspace-topbar.css';
import './workspace-chrome.css';
export function WorkspaceTopbar({label,assetSource,onSource,onPersonal,onSearch,onAlerts,onResearchTools,researchToolsOpen,personalOpen=false,accountName='',accountAvatar,accountOwner='guest',assetPage=!!assetSource}:{label:string;accountName?:string;accountAvatar?:string|null;accountOwner?:string;assetSource?:BrokerAssetSource|'funds';onSource?:(source:BrokerAssetSource|'funds')=>void;onPersonal?:()=>void;onSearch?:()=>void;onAlerts?:()=>void;onResearchTools?:()=>void;researchToolsOpen?:boolean;personalOpen?:boolean;assetPage?:boolean}){
 const headerRef=useRef<HTMLElement>(null);
 useLayoutEffect(()=>{
  const header=headerRef.current;
  const main=header?.parentElement;
  if(!header||!main||typeof ResizeObserver==='undefined')return;
  const property='--chrome-rendered-height';
  const measure=()=>{
   const height=header.getBoundingClientRect().height;
   if(height<=0){main.style.removeProperty(property);return;}
   const value=height+'px';
   if(main.style.getPropertyValue(property)!==value)main.style.setProperty(property,value);
  };
  const observer=new ResizeObserver(measure);
  observer.observe(header,{box:'border-box'});
  measure();
  return()=>{observer.disconnect();main.style.removeProperty(property);};
 },[]);
 const title=label==='市场观察台'?'市场':label==='公司研究'?'研究':label;
 return <header ref={headerRef} className="investment-topbar" data-topbar-kind={assetSource?'account':'section'}>{assetPage&&<button type="button" className="mobile-avatar" aria-label="打开个人中心" aria-expanded={personalOpen} onClick={onPersonal}><AccountAvatar name={accountName} source={accountAvatar} owner={accountOwner}/></button>}{onResearchTools&&<button type="button" className="research-topbar-more" aria-label="研究更多" aria-haspopup="dialog" aria-expanded={researchToolsOpen} onClick={onResearchTools}><WorkspaceIcon name="more"/></button>}<div className="mobile-brand">{assetSource?<AssetPlatformSelect key={accountOwner} source={assetSource} onSource={onSource}/>:<strong>{title}</strong>}</div><button type="button" className="mobile-search-toggle" aria-label="打开证券搜索" onClick={onSearch}><WorkspaceIcon name="search"/></button><div className="topbar-meta"><button type="button" aria-label="打开提醒中心" onClick={onAlerts}><WorkspaceIcon name="bell"/></button></div></header>;
}
