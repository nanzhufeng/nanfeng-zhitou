import {useAssetPlatformRange} from './AssetPlatformRangeContext';
import type {BrokerAssetSource} from './AssetSourceContext';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
const sources=[['ibkr','盈透'],['funds','基金'],['eastmoney','东方财富']] as const;
export function AssetSourceTabs({source,onSource}:{source:BrokerAssetSource|'funds';onSource:(source:BrokerAssetSource|'funds')=>void}){
 const range=useAssetPlatformRange();
 return <WorkspaceSectionTabs currentPage className="confirmed-asset-source-tabs" label="资产来源" items={sources.filter(([id])=>range.visible.includes(id)).map(([,label])=>label)} value={sources.find(([key])=>key===source)![1]} onChange={label=>{const item=sources.find(([,text])=>text===label);if(item)onSource(item[0])}}/>;
}