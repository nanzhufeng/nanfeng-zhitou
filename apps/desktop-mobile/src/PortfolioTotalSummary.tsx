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
import './portfolio-total-summary.css';
export function PortfolioTotalSummary(){
 const cache=useContext(AssetDisplaySession),scope=useContext(AssetDisplayScope),more=useAssetMore();
 const subscribe=useCallback((listener:()=>void)=>subscribeAssetDisplay(cache,listener),[cache]);
 const revision=useCallback(()=>assetDisplayRevision(cache),[cache]);
 useSyncExternalStore(subscribe,revision,revision);
 const [currency,setCurrency]=useState<DisplayCurrency>('USD'),[masked,setMasked]=useState(false);
 const fx=useAssetExchangeRates(!!cache&&!more?.reading);
 const sources=portfolioSources(cache,scope?.scope??'',scope?.brokerScope);
 const total=portfolioTotal(sources,currency,(base,target)=>fx.rate(base,target as DisplayCurrency));
 if(!scope||!cache||more?.reading)return null;
 return <section className="portfolio-total-summary" aria-label="全部平台总资产">
  <header><ResearchSelect popupOnly label="全部平台总资产币种" value={currency} onValueChange={v=>setCurrency(v as DisplayCurrency)} triggerContent={<span>总资产（{currency}）<DropdownChevron/></span>}>
   {(['USD','HKD','CNY'] as const).map(c=><option key={c} value={c}><span className="asset-option-label"><AssetOptionIcon kind={c}/>{({USD:'美元',HKD:'港币',CNY:'人民币'})[c]}</span></option>)}
  </ResearchSelect><button type="button" aria-label={masked?'显示总资产':'隐藏总资产'} aria-pressed={masked} onClick={()=>setMasked(v=>!v)}><WorkspaceIcon name={masked?'eye-off':'eye'}/></button></header>
  <strong className="portfolio-total-number">{masked?'••••':total.amount===undefined?'—':assetMoney(total.amount)}</strong>
 </section>;
}
