import type {IbkrAccountSummary} from './ibkrScreenshot';
import {AssetOptionIcon} from './AssetOptionIcon';
import {DropdownChevron} from './DropdownChevron';
import {useContext,useState,type ReactNode} from 'react';
import {ResearchSelect} from './ResearchSelect';
import {AssetLiveContext} from './AssetSourceContext';
import {useAssetExchangeRates,type DisplayCurrency} from './useAssetExchangeRates';
import {convertAmount} from './brokerDisplayNumbers';
import {assetMoney} from './assetMoney';

export function BrokerAssetSummary({accountSummary,principal,total,totalSourceWan,totalLabel='总资产',profitLabel='持仓盈亏',todayLabel='今日盈亏',currency='USD',today,todayRate,todaySource,holdings,cash,profit,cashLabel='现金',scopeLabel,masked,onMask,actions}:{accountSummary?:IbkrAccountSummary;principal?:string;totalSourceWan?:string;totalLabel?:string;profitLabel?:string;todayLabel?:string;total?:string|null;currency?:string;today?:string|null;todayRate?:string|null;todaySource?:string;holdings?:string|null;cash?:string|null;profit?:string|null;cashLabel?:string;scopeLabel:string;masked:boolean;onMask:()=>void;actions:ReactNode}){
 const active=useContext(AssetLiveContext),fx=useAssetExchangeRates(active),[chosen,setChosen]=useState<DisplayCurrency|null>(null);
 const desired=chosen??currency,selected=fx.rate(currency,desired as DisplayCurrency)?desired:currency,rate=fx.rate(currency,selected as DisplayCurrency);
 const show=(v?:string|null)=>masked?'••••':assetMoney(rate&&selected!==currency?convertAmount(v,rate):v);
 const signed=(v?:string|null)=>{const s=show(v);return !masked&&Number(s)>0?'+'+s:s};
 const tone=(v?:string|null)=>masked?'':Number(v)>0?'is-gain':Number(v)<0?'is-loss':'';
 const percent=todayRate;
 const label:Record<DisplayCurrency,string>={USD:'美元',HKD:'港币',CNY:'人民币'};
 return <section className="confirmed-asset-summary broker-summary-flat" aria-label="券商资产与操作">
  <div className="broker-summary-top"><div><header className="asset-total-heading"><ResearchSelect popupOnly label="总资产币种" value={selected} onValueChange={v=>setChosen(v as DisplayCurrency)} triggerContent={<span className="asset-currency-title"><span>{totalLabel}</span><span>（{selected}）<DropdownChevron/></span></span>}>{(['USD','HKD','CNY'] as const).map(c=>{const r=fx.rate(currency,c),stamp=fx.rates[c]?.time??fx.rates[currency as DisplayCurrency]?.time;return <option key={c} value={c} disabled={!r}><span className="asset-option-label"><AssetOptionIcon kind={c}/><span className="asset-currency-option"><span>{label[c]}</span><small>{currency===c?'账户币种':r?`1 ${currency} = ${Number(r).toFixed(4)} ${c}`:'汇率读取中'}{currency!==c&&stamp?<time>{new Date(stamp).toLocaleString('zh-CN',{month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit'})}</time>:null}</small></span></span></option>})}</ResearchSelect><button type="button" aria-label={masked?'显示金额':'隐藏金额'} aria-pressed={masked} onClick={onMask}><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/>{masked&&<path d="m3 3 18 18"/>}</svg></button></header><strong className="asset-total-value">{totalSourceWan&&!masked?(selected===currency?totalSourceWan+'万':'≈'+show(total)):show(total)}</strong></div>
  <div className={'broker-summary-day '+tone(today)}><small>{todayLabel}</small><strong>{signed(today)}</strong>{percent!=null&&<span>{masked?'••••':(Number(percent)>0?'+':'')+assetMoney(percent)+'%'}</span>}{todaySource&&<time>{todaySource}</time>}</div></div>
  {accountSummary?<><div className="broker-summary-metrics broker-account-metrics">{[
   {label:'证券总价值',value:accountSummary.securities_value},
   {label:cashLabel,value:cash??undefined},
   {label:'浮动盈亏',value:accountSummary.floating_profit,signed:true},
   {label:'本金',value:principal},
   {label:'可用资金',value:accountSummary.available_funds},
   {label:'杠杆倍数',value:accountSummary.leverage,ratio:true},
  ].map(m=><div key={m.label}><small>{m.label}</small><strong className={m.signed?tone(m.value):''}>{masked?'••••':m.ratio?m.value===undefined?'—':assetMoney(m.value)+'×':m.signed?signed(m.value):show(m.value)}</strong></div>)}</div></>:<div className="broker-summary-metrics">{[principal!==undefined?['本金',principal]:['证券市值',holdings], [cashLabel,cash],[profitLabel,profit]].map(([label,v])=><div key={label}><small>{label}</small><strong className={label===profitLabel?tone(v):''}>{label===profitLabel?signed(v):show(v)}</strong></div>)}</div>}

  {scopeLabel&&<time className="asset-total-scope">{scopeLabel}</time>}
  <div className="confirmed-asset-actions">{actions}</div>
  {fx.error&&chosen&&chosen!==currency&&<span className="broker-fx-status" role="status">{fx.error}</span>}
 </section>;
}
