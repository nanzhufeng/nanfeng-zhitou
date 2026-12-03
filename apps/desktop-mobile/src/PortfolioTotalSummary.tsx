import {useAssetPlatformRange} from './AssetPlatformRangeContext';
import {useAssetCurrencyPreference} from './useAssetCurrencyPreference';
import {useCallback,useContext,useState,useSyncExternalStore} from 'react';
import {AssetDisplaySession,AssetDisplayScope} from './AssetDisplaySession';
import {assetDisplayRevision,subscribeAssetDisplay} from './assetDisplayUpdates';
import {portfolioSources,portfolioTotal} from './assetPortfolioTotals';
import {useAssetExchangeRates,type DisplayCurrency} from './useAssetExchangeRates';
import {AssetOptionIcon} from './AssetOptionIcon';
import {ResearchSelect} from './ResearchSelect';
import {DropdownChevron} from './DropdownChevron';
import {WorkspaceIcon} from './WorkspaceIcon';
import {assetMoney} from './assetMoney';
import {useAssetMore} from './AssetMoreContext';
import {AssetMarketContext} from './AssetMarketContext';
import './portfolio-total-summary.css';
export function PortfolioTotalSummary(){
 const range=useAssetPlatformRange();
 const cache=useContext(AssetDisplaySession),scope=useContext(AssetDisplayScope),more=useAssetMore();
 const subscribe=useCallback((listener:()=>void)=>subscribeAssetDisplay(cache,listener),[cache]);
 const revision=useCallback(()=>assetDisplayRevision(cache),[cache]);
 useSyncExternalStore(subscribe,revision,revision);
 const [currency,setCurrency]=useAssetCurrencyPreference('portfolio-total','CNY'),[masked,setMasked]=useState(false);
 const fx=useAssetExchangeRates(!!cache&&!more?.reading);
 const market=useContext(AssetMarketContext);
 const sources=portfolioSources(cache,scope?.scope??'',scope?.brokerScope,market??undefined,range.visible);
 const total=portfolioTotal(sources,currency,(base,target)=>fx.rate(base,target as DisplayCurrency),range.visible);
 if(!scope||!cache||more?.reading&&range.visible.length)return null;
 return <section className="portfolio-total-summary" aria-label="显示平台总资产">
  <header><ResearchSelect popupOnly label="全部平台总资产币种" value={currency} onValueChange={v=>setCurrency(v as DisplayCurrency)} triggerContent={<span>总资产（{currency}）<DropdownChevron/></span>}>
   {(['CNY','USD','HKD'] as const).map(c=><option key={c} value={c}><span className="asset-option-label"><AssetOptionIcon kind={c}/>{({USD:'美元',HKD:'港币',CNY:'人民币'})[c]}</span></option>)}
  </ResearchSelect><button type="button" aria-label={masked?'显示总资产':'隐藏总资产'} aria-pressed={masked} onClick={()=>setMasked(v=>!v)}><WorkspaceIcon name={masked?'eye-off':'eye'}/></button></header>
  <strong className="portfolio-total-number">{masked?'••••':total.amount===undefined?'—':assetMoney(total.amount)}</strong>
  {!range.visible.length&&<p role="status">尚未显示任何平台，请在顶部平台管理中恢复显示。</p>}
 </section>;
}
