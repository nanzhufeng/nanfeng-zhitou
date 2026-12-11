import {useId,useLayoutEffect,useRef,useState} from 'react';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useMobileBack} from './mobileBack';
import {stockChartPeriods,stockMinuteChartPeriods,stockPriceBasisLabels,type StockPriceBasis} from './stockChartPresentation';

export type StockChartOptions={style:'hollow'|'solid';panels:0|1|2;gaps:boolean;averages:boolean;boll:boolean;volume:boolean;macd:boolean};
const defaults:StockChartOptions={style:'hollow',panels:2,gaps:false,averages:true,boll:false,volume:true,macd:true};
const storageKey='nanfeng-zhitou.stock-chart-options.v1';
export function readStockChartOptions():StockChartOptions{
 try{
  const saved=JSON.parse(window.localStorage.getItem(storageKey)??'null');
  if(!saved)return defaults;
  const flags=['gaps','averages','boll','volume','macd'] as const;
  const options={...defaults};
  if(saved.style==='hollow'||saved.style==='solid')options.style=saved.style;
  if(saved.panels===0||saved.panels===1||saved.panels===2)options.panels=saved.panels;
  for(const key of flags)if(typeof saved[key]==='boolean')options[key]=saved[key];
  return options;
 }catch{return defaults;}
}
export function saveStockChartOptions(options:StockChartOptions){
 try{window.localStorage.setItem(storageKey,JSON.stringify(options));}catch{/* The current session can still use the selected options. */}
}

const periodStorageKey='nanfeng-zhitou.stock-chart-period.v1';
const initialPeriod='日K';
const chartPeriods=new Set<string>(['1日',...stockChartPeriods.map(([period])=>period),...stockMinuteChartPeriods.map(([,period])=>period)]);
let unsavedPeriod:string|undefined;

export function readStockChartPeriod(){
 if(unsavedPeriod)return unsavedPeriod;
 try{
  const period=window.localStorage.getItem(periodStorageKey);
  if(period&&chartPeriods.has(period))return period;
 }catch{/* Storage may be unavailable in this session. */}
 return initialPeriod;
}

export function saveStockChartPeriod(period:string){
 if(!chartPeriods.has(period))return;
 try{
  window.localStorage.setItem(periodStorageKey,period);
  unsavedPeriod=undefined;
 }catch{unsavedPeriod=period;}
}

export function StockAdjustmentSelect({value,onChange,rawOnly=false}:{value:StockPriceBasis;onChange?:(basis:StockPriceBasis)=>void;rawOnly?:boolean}){
 return <select className="stock-adjustment-control" aria-label="复权类型" value={rawOnly?'raw':value} disabled={rawOnly||!onChange} onChange={event=>onChange?.(event.target.value as StockPriceBasis)}>
  {Object.entries(stockPriceBasisLabels).map(([id,label])=><option key={id} value={id} disabled={rawOnly&&id!=='raw'}>{label}</option>)}
 </select>;
}

export function StockChartSettings({options,onChange,adjustment,onAdjustment,rawOnly,onClose}:{options:StockChartOptions;onChange:(next:StockChartOptions)=>void;adjustment:StockPriceBasis;onAdjustment?:(basis:StockPriceBasis)=>void;rawOnly:boolean;onClose:()=>void}){
 const page=useRef<HTMLElement>(null);
 const infoId=useId(),[info,setInfo]=useState<'gaps'|'trades'|null>(null);
 useMobileBack(true,onClose,1100);
 useLayoutEffect(()=>{
  const content=page.current;
  content?.querySelector<HTMLElement>('h2')?.focus({preventScroll:true});
  const main=content?.closest<HTMLElement>('.investment-main');
  if(main)main.scrollTop=0;
 },[]);
 function toggle(name:'averages'|'boll'|'volume'|'macd',label:string){
  return <label className="stock-chart-settings-row"><span>{label}</span><input type="checkbox" role="switch" checked={options[name]} onChange={event=>onChange({...options,[name]:event.target.checked})}/></label>;
 }
 function help(topic:'gaps'|'trades',label:string){
  return <button type="button" className="stock-settings-help" aria-label={label} aria-expanded={info===topic} aria-controls={info===topic?infoId:undefined} onClick={()=>setInfo(info===topic?null:topic)}><WorkspaceIcon name="helpOutline"/></button>;
 }
 return <section className="stock-chart-settings" data-navigation-depth="detail" data-viewport-surface="page" ref={page} aria-label="K 线指标设置" onKeyDown={event=>{
  if(event.key==='Escape'){event.preventDefault();event.stopPropagation();onClose();}
 }}>
  <WorkspaceSectionHeading title="K 线指标设置" onBack={onClose} backLabel="返回走势图"/>
  <div className="stock-chart-settings-card">
   <section className="stock-chart-settings-group">
    <WorkspaceContentHeading title="显示方式" level={3}/>
    <label className="stock-chart-settings-row">
     <span>复权类型</span>
     <span className="stock-setting-value"><StockAdjustmentSelect value={adjustment} onChange={onAdjustment} rawOnly={rawOnly}/></span>
    </label>
    <label className="stock-chart-settings-row">
     <span>K 线样式</span>
     <span className="stock-setting-value"><select value={options.style} onChange={event=>onChange({...options,style:event.target.value as StockChartOptions['style']})}>
      <option value="hollow">空心阳线</option><option value="solid">实心阳线</option>
     </select></span>
    </label>
    <label className="stock-chart-settings-row">
     <span>副图指标个数</span>
     <span className="stock-setting-value"><select value={options.panels} onChange={event=>onChange({...options,panels:Number(event.target.value) as StockChartOptions['panels']})}>
      {[0,1,2].map(count=><option key={count}>{count}</option>)}
     </select></span>
    </label>
   </section>
   <section className="stock-chart-settings-group">
    <WorkspaceContentHeading title="图上标记" level={3}/>
    <div className="stock-chart-settings-row">
     <span>K 线缺口</span>
     <div className="stock-setting-actions">{help('gaps','K 线缺口说明')}<input type="checkbox" role="switch" aria-label="K 线缺口" checked={options.gaps} onChange={event=>onChange({...options,gaps:event.target.checked})}/></div>
    </div>
    {info==='gaps'&&<p id={infoId} className="stock-settings-info">相邻两根 K 线的价格区间没有重叠，且两根都在图内时，才标出缺口。价格回到原区间时，标记随回补缩小。</p>}
    <div className="stock-chart-settings-row">
     <span>历史买卖点<small>当前证券页未接入本人逐笔成交记录</small></span>
     <div className="stock-setting-actions">{help('trades','历史买卖点说明')}<input type="checkbox" role="switch" aria-label="历史买卖点" disabled/></div>
    </div>
    {info==='trades'&&<p id={infoId} className="stock-settings-info">买卖点需要与当前证券、市场和成交时间匹配的本人逐笔成交记录。</p>}
   </section>
   <section className="stock-chart-settings-group">
    <WorkspaceContentHeading title="主图指标" level={3}/>
    {toggle('averages','K 线均线')}
    {toggle('boll','BOLL')}
   </section>
   <section className="stock-chart-settings-group">
    <WorkspaceContentHeading title="副图指标" level={3}/>
    {toggle('volume','成交量')}
    {toggle('macd','MACD')}
   </section>
  </div>
 </section>;
}
