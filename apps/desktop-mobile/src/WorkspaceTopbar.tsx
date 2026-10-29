import {AssetOptionIcon} from './AssetOptionIcon';
import {ResearchSelect} from './ResearchSelect';
import {DropdownChevron} from './DropdownChevron';
import {AccountAvatar} from './AccountAvatar';
import {WorkspaceIcon} from './WorkspaceIcon';
import type {BrokerAssetSource} from './AssetSourceContext';
import './workspace-topbar.css';
export function WorkspaceTopbar({label,assetSource,onSource,onPersonal,onSearch,onAlerts,personalOpen=false,accountName='',accountAvatar,accountOwner='guest',assetPage=!!assetSource}:{label:string;accountName?:string;accountAvatar?:string|null;accountOwner?:string;assetSource?:BrokerAssetSource|'funds';onSource?:(source:BrokerAssetSource|'funds')=>void;onPersonal?:()=>void;onSearch?:()=>void;onAlerts?:()=>void;personalOpen?:boolean;assetPage?:boolean}){
 const title=label==='市场观察台'?'市场':label==='公司研究'?'研究':label;
 return <header className="investment-topbar">{assetPage&&<button type="button" className="mobile-avatar" aria-label="打开个人中心" aria-expanded={personalOpen} onClick={onPersonal}><AccountAvatar name={accountName} source={accountAvatar} owner={accountOwner}/></button>}<div className="mobile-brand">{assetSource?<ResearchSelect popupOnly label="资产平台" value={assetSource} onValueChange={v=>{if(v==='ibkr'||v==='eastmoney'||v==='funds')onSource?.(v)}} triggerContent={<span className="asset-platform-title">{{ibkr:'盈透',eastmoney:'东方财富',funds:'基金'}[assetSource]}<DropdownChevron/></span>}><option value="ibkr"><span className="asset-option-label"><AssetOptionIcon kind="ibkr"/>盈透</span></option><option value="funds"><span className="asset-option-label"><AssetOptionIcon kind="funds"/>基金</span></option><option value="eastmoney"><span className="asset-option-label"><AssetOptionIcon kind="eastmoney"/>东方财富</span></option></ResearchSelect>:<strong>{title}</strong>}</div><button type="button" className="mobile-search-toggle" aria-label="打开证券搜索" onClick={onSearch}><WorkspaceIcon name="search"/></button><div className="topbar-meta"><button type="button" aria-label="打开提醒中心" onClick={onAlerts}><WorkspaceIcon name="bell"/></button></div></header>;
}
