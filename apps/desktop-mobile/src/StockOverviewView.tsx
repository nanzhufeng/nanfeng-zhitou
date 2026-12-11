import {useId,useLayoutEffect,useMemo,useRef,useState} from 'react';
import {useChartViewport} from './useChartViewport';
import {averagePeriods,formatStockChartPrice,stockChartIndicators,stockFiveDayLayout,stockPriceBounds,stockPriceGaps,nearestStockPoint,stockChartPeriods,stockMinuteChartPeriods,isStockAdjustmentPeriod,stockInspectionTime,stockPointChange,type StockChartPoint,type StockPriceBasis} from './stockChartPresentation';
import {WorkspaceSeriesEmpty} from './WorkspaceSeriesEmpty';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceConfirmDialog} from './WorkspaceConfirmDialog';
import {useMobileBack} from './mobileBack';
import {stockSessionLabels,type StockIntradaySeries,type StockTradingSession} from './stockIntradaySeries';
import {StockAdjustmentSelect,StockChartSettings,readStockChartOptions,saveStockChartOptions,type StockChartOptions} from './StockChartSettings';
import './stock-chart-viewport.css';

export type {StockChartPoint} from './stockChartPresentation';
type InspectionField={label:string;value:string;direction?:'up'|'down'|'flat';title?:string};
type StockOverviewProps={
 period:string;onPeriod:(period:string)=>void;onSources:()=>void;series?:StockChartPoint[];
 range?:{min:number;max:number};labels?:{label:string;x:number}[];metrics?:{label:string;value:string}[];
 session?:StockTradingSession;onSession?:(session:StockTradingSession,date?:string)=>void;sessionDates?:string[];sessionDate?:string;intraday?:StockIntradaySeries;
 usMarket?:boolean;basis?:StockPriceBasis;adjustment?:StockPriceBasis;onAdjustment?:(basis:StockPriceBasis)=>void;baseline?:number;timeZone?:string;emptyTitle?:string;emptyDescription?:string;
};
const averageColors=['#a65d10','#296c9f','#8c578f'];
const widthUnits=1000;
const priceHeight=280;
const compactNumber=new Intl.NumberFormat('zh-CN',{notation:'compact',maximumFractionDigits:2});
const signedNumber=new Intl.NumberFormat('zh-CN',{maximumFractionDigits:2,signDisplay:'exceptZero',useGrouping:false});
const signedPriceChange=new Intl.NumberFormat('zh-CN',{maximumFractionDigits:4,signDisplay:'exceptZero',useGrouping:false});

function ChartLegendValue({color,label,value}:{color:string;label:string;value:string}){
 return <span style={{color}}>{label} {value}</span>;
}

export function StockOverviewView({period,onPeriod,onSources,series,labels,metrics,session='regular',onSession,sessionDates=[],sessionDate,intraday,usMarket=false,basis,adjustment=basis??'adjusted',onAdjustment,baseline,timeZone=usMarket?'America/New_York':'Asia/Shanghai',emptyTitle='暂无价格历史',emptyDescription='可在公司资料与数据来源中核对。'}:StockOverviewProps){
 const candle=period.endsWith('K'),rawOnly=!isStockAdjustmentPeriod(period),intradayView=period==='1日';
 const fiveDayView=period==='5日';
 const filledPriceView=intradayView||fiveDayView;
 const priceFillId=useId();
 const [options,setOptions]=useState(readStockChartOptions),[settingsOpen,setSettingsOpen]=useState(false);
 const [sessionPicker,setSessionPicker]=useState(false);
 useMobileBack(sessionPicker,()=>setSessionPicker(false),1100);
 function updateOptions(next:StockChartOptions){setOptions(next);saveStockChartOptions(next);}
 const wrapper=useRef<HTMLDivElement>(null);
 const settingsOrigin=useRef<{main:HTMLElement|null;scroll:number;focus:HTMLButtonElement}|null>(null);
 useLayoutEffect(()=>{
  const origin=settingsOrigin.current;
  if(settingsOpen||!origin)return;
  settingsOrigin.current=null;
  if(origin.main)origin.main.scrollTop=origin.scroll;
  origin.focus.focus({preventScroll:true});
 },[settingsOpen]);
 const [chartWidth,setChartWidth]=useState(0);
 useLayoutEffect(()=>{
  const element=wrapper.current;
  if(!element)return;
  const measure=()=>setChartWidth(element.clientWidth);
  measure();
  const observer=new ResizeObserver(measure);
  observer.observe(element);
  return ()=>observer.disconnect();
 },[]);
 const signedPrices=candle&&basis==='adjusted';
 const {data,days}=useMemo(()=>{
  const valid=(series??[]).filter(point=>Number.isFinite(point.x)&&point.x>=0&&point.x<=1&&Number.isFinite(point.value)&&(signedPrices||point.value>0));
  if(fiveDayView){
   const layout=stockFiveDayLayout(valid,timeZone);
   return {data:stockChartIndicators(layout.points),days:layout.days};
  }
  if(!candle)return {data:stockChartIndicators(valid),days:[]};
  const bars=valid.filter(point=>point.open!==undefined&&point.high!==undefined&&point.low!==undefined&&
   Number.isFinite(point.open)&&Number.isFinite(point.high)&&Number.isFinite(point.low)&&(signedPrices||point.low>0)&&
   point.high>=Math.max(point.open,point.value)&&point.low<=Math.min(point.open,point.value));
  return {data:stockChartIndicators(bars.map((point,i)=>({...point,x:(i+.5)/bars.length}))),days:[]};
 },[series,candle,fiveDayView,signedPrices,timeZone]);
 const defaultBars=Math.max(28,Math.floor(((chartWidth||390)-54)/5));
 const viewport=useChartViewport(`${session}:${period}:${intraday?.date??sessionDate}:${rawOnly?'raw':adjustment}:${basis}`,data.length,{
  start:candle&&data.length>defaultBars?1-defaultBars/data.length:0,end:1
 });
 const {start,end}=viewport.range;
 const visible=useMemo(()=>data.filter(point=>point.x>=start&&point.x<=end),[data,start,end]);
 const last=visible.at(-1);
 const rangePoints=candle&&options.boll?visible.map(point=>point.boll?{...point,high:Math.max(point.high!,point.boll.upper),low:Math.min(point.low!,point.boll.lower)}:point):visible;
 const rangeWithReference=intradayView&&baseline!==undefined?[...rangePoints,{x:0,value:baseline}]:rangePoints;
 const bounds=last?stockPriceBounds(rangeWithReference):null;
 const coordinate=viewport.inspection;
 const inspected=coordinate?nearestStockPoint(visible,start+(end-start)*coordinate.x):undefined;
 const inspectedIndex=inspected?data.indexOf(inspected):-1;
 const inspectedPrice=bounds&&coordinate?bounds.max-(bounds.max-bounds.min)*coordinate.y:undefined;
 const selectionTime=inspected?stockInspectionTime(inspected,period,timeZone):undefined;
 const selectedX=inspected?(inspected.x-start)/(end-start):0;
 const chartX=(x:number)=>(x-start)/(end-start)*widthUnits;
 const chartY=(value:number)=>bounds?priceHeight*(bounds.max-value)/(bounds.max-bounds.min):0;
 const timeWindow=intradayView?intraday:undefined;
 const slot=widthUnits/(Math.max(1,timeWindow?(timeWindow.end-timeWindow.start)/60:data.length)*(end-start));
 const referenceAt=intradayView&&baseline!==undefined&&bounds?(bounds.max-baseline)/(bounds.max-bounds.min):undefined;
 const tickPositions=intradayView?[0,.5,1].filter(at=>referenceAt===undefined||Math.abs(at-referenceAt)>.14):[0,.25,.5,.75,1];
 if(referenceAt!==undefined)tickPositions.push(referenceAt);
 const yTicks=bounds?tickPositions.sort((a,b)=>a-b).map(at=>{
  const value=bounds.max-(bounds.max-bounds.min)*at;
  return {at,label:formatStockChartPrice(value,usMarket?'US':undefined),percent:at===referenceAt?0:baseline&&intradayView?(value/baseline-1)*100:undefined};
 }):[];
 const dateFormat=new Intl.DateTimeFormat('zh-CN',period==='1日'||period==='1分'||period.endsWith('分K')?{hour:'2-digit',minute:'2-digit',hourCycle:'h23',timeZone}:{month:'2-digit',day:'2-digit',timeZone});
 const dateSlots=timeWindow?[0,.5,1]:visible.length>1?[0,.33,.67,1]:[.5];
 const timePoints=fiveDayView?days.flatMap(day=>{
  const left=Math.max(start,day.start),right=Math.min(end,day.end);
  return right>left?[{x:chartX((left+right)/2)/widthUnits,label:day.label}]:[];
 }):dateSlots.map((slot,index)=>{
  if(timeWindow)return {x:slot,label:dateFormat.format((timeWindow.start+(start+slot*(end-start))*(timeWindow.end-timeWindow.start))*1000)};
  const point=nearestStockPoint(visible,start+slot*(end-start));
  const x=point?(point.x-start)/(end-start):slot;
  const label=point?.time?period==='季K'||period==='年K'?stockInspectionTime(point,period,timeZone):dateFormat.format(point.time*1000):labels?.[index]?.label;
  return {x,label};
 });
 const edgeBand=42/(chartWidth||390);
 const datedLabels=timePoints.filter((tick,index)=>tick.label&&timePoints.findIndex(other=>other.label===tick.label)===index);
 const verticalGrid=intradayView?[]:fiveDayView
  ?[0,...days.map(day=>day.end)].filter(x=>x>=start&&x<=end).map(chartX)
  :datedLabels.map(tick=>tick.x*widthUnits);
 const pricePoints=candle?'':visible.map(point=>`${chartX(point.x)},${chartY(point.value)}`).join(' ');
 const volumeRows=(candle&&options.volume||intradayView)?visible.filter(point=>point.volume!==undefined&&Number.isFinite(point.volume)&&point.volume>=0):[];
 const volumeMax=Math.max(0,...volumeRows.map(point=>point.volume!));
 const momentum=candle&&options.macd?visible.flatMap(point=>point.macd?[{x:point.x,...point.macd}]:[]):[];
 const momentumMax=Math.max(.001,...momentum.flatMap(point=>[Math.abs(point.diff),Math.abs(point.signal),Math.abs(point.histogram)]));
 const momentumY=(value:number)=>40-(value/momentumMax)*35;
 const panelOrder=intradayView?(volumeRows.length?['volume']:[]):[...(volumeRows.length?['volume']:[]),...(momentum.length?['macd']:[])].slice(0,options.panels);
 const direction=(value:number)=>value>0?'up':value<0?'down':'flat';
 const color=(value:number)=>`var(--stock-chart-${direction(value)})`;
 const reference=candle?data[inspectedIndex-1]?.value:baseline;
 const change=inspected?stockPointChange(inspected,reference):null;
 const comparison=candle?'较前周期':'较昨收';
 const lineColor=filledPriceView?'var(--stock-price-trend)':color(last?last.value-(baseline??visible[0]?.value??last.value):0);
 const currentSample=data.at(-1);
 const currentMove=intradayView&&currentSample?stockPointChange(currentSample,baseline):null;
 const minuteAverages=useMemo(()=>{
  if(!intradayView)return [];
  let volume=0,weighted=0;
  return data.flatMap(point=>{
   if(point.volume===undefined||point.volume<=0)return [];
   volume+=point.volume;weighted+=point.value*point.volume;
   return [{x:point.x,value:weighted/volume}];
  });
 },[data,intradayView]);
 const observedVolume=intradayView?data.reduce((sum,point)=>sum+(point.volume??0),0):undefined;
 const minuteDetails=useMemo(()=>intradayView?data.slice().reverse():[],[data,intradayView]);
 const gaps=useMemo(()=>candle&&options.gaps?stockPriceGaps(data):[],[candle,options.gaps,data]);
 function inspectionPrice(label:string,price?:number):InspectionField {
  const value=formatStockChartPrice(price,usMarket?'US':undefined);
  return {label,value,direction:change&&reference!==undefined&&price!==undefined&&value!=='—'?direction(price-reference):'flat'};
 }
 const inspectionFields:InspectionField[]=[];
 if(inspected){
  const changeDirection=direction(change?.amount??0);
  const percent:InspectionField={label:'幅',title:`${comparison}涨跌幅`,value:change?`${signedNumber.format(change.percent)}%`:'—',direction:changeDirection};
  const difference:InspectionField={label:'涨跌',title:`${comparison}涨跌额`,value:change?signedPriceChange.format(change.amount):'—',direction:changeDirection};
  const volume=inspected.volume;
  const tradedVolume={label:'量',title:'成交量',value:volume!==undefined&&Number.isFinite(volume)&&volume>=0?compactNumber.format(volume):'—'};
  if(candle){
   inspectionFields.push(
    inspectionPrice('高',inspected.high),inspectionPrice('开',inspected.open),percent,
    {label:'额',title:'来源未提供该周期成交额',value:'—'},
    inspectionPrice('低',inspected.low),inspectionPrice('收',inspected.value),difference,tradedVolume,
   );
  }else{
   inspectionFields.push(inspectionPrice('价',inspected.value),percent,difference,tradedVolume);
  }
 }
 const minute=stockMinuteChartPeriods.find(([,value])=>value===period)?.[0]??'';
 return <div className="stock-overview-confirmed" ref={wrapper}>
  <div className="stock-chart-main" hidden={settingsOpen} inert={settingsOpen}>
  {!!metrics?.length&&<dl className="stock-overview-metrics">{metrics.map(({label,value})=>
   <div key={label}><dt>{label}</dt><dd>{value}</dd></div>
  )}</dl>}
  <section className={`stock-chart-workbench${intradayView?' is-intraday':''}`} aria-label="行情走势">
   <header className="stock-chart-controls" aria-label="走势图时段与周期">
    <button type="button" className="stock-session-control" aria-pressed={intradayView}
     aria-haspopup={intradayView?'dialog':undefined} aria-expanded={intradayView?sessionPicker:undefined}
     onClick={()=>intradayView?setSessionPicker(true):onPeriod('1日')}>
     {stockSessionLabels[session]}<span aria-hidden="true"/>
    </button>
    <WorkspaceSectionTabs secondary label="K线周期" items={stockChartPeriods.map(([,label])=>label)} value={stockChartPeriods.find(([id])=>id===period)?.[1]??''} onChange={label=>{
     const next=stockChartPeriods.find(([,text])=>text===label);
     if(next)onPeriod(next[0]);
    }}/>
    <select className="stock-minute-control" aria-label="分钟周期" value={minute} onChange={event=>{
     const next=stockMinuteChartPeriods.find(([minutes])=>minutes===event.target.value);
     if(next)onPeriod(next[1]);
    }}>
     <option value="" disabled>分钟</option>
     {stockMinuteChartPeriods.map(([minutes])=><option key={minutes} value={minutes}>{minutes}分</option>)}
    </select>
   </header>
   <div className={`stock-chart-readout${inspected?' has-inspection':''}`}>
    {inspected?<div className="stock-chart-inspection" role="group" aria-label="选中行情明细">
     <strong><span>{selectionTime}</span>{' '}<small>{period==='1日'?'分时':period==='5日'?'五日':period}{usMarket?' · 美东':''}</small></strong>
     <dl>
      {inspectionFields.map(({label,value,direction,title})=><div key={label} title={title} data-direction={direction}>
       <dt>{label}</dt><dd title={value!=='—'?value:undefined}>{value}</dd>
      </div>)}
     </dl>
    </div>:<div className="stock-chart-legend" aria-label={candle?'主图指标':'走势'}>
     {intradayView&&currentSample&&<>
      {minuteAverages.length>0&&<span className="stock-intraday-average" title="按已回报的分钟收盘价及成交量估算">均价估算 {formatStockChartPrice(minuteAverages.at(-1)?.value,usMarket?'US':undefined)}</span>}
      <span style={{color:currentMove?color(currentMove.amount):undefined}}>最新 {formatStockChartPrice(currentSample.value,usMarket?'US':undefined)}
       {currentMove&&` ${signedPriceChange.format(currentMove.amount)} ${signedNumber.format(currentMove.percent)}%`}</span>
      {timeWindow&&<span className="stock-intraday-date">{timeWindow.date}</span>}
     </>}
     {candle&&options.averages&&last&&averagePeriods.map((days,i)=>last.averages[i]!==undefined&&
      <ChartLegendValue key={days} color={averageColors[i]} label={`MA${days}`} value={formatStockChartPrice(last.averages[i],usMarket?'US':undefined)}/>)}
     {candle&&options.boll&&last?.boll&&<span>BOLL (20,2)</span>}
    </div>}
    <div className="stock-chart-actions">
     <button type="button" className="stock-chart-reset" aria-label="恢复默认走势图" title="重置走势" hidden={!viewport.changed&&!inspected} onClick={viewport.reset}><WorkspaceIcon name="sync"/></button>
     <button type="button" className="stock-chart-settings-button" aria-label="K 线指标设置" title="K 线指标设置" onClick={event=>{
      const main=wrapper.current?.closest<HTMLElement>('.investment-main')??null;
      settingsOrigin.current={main,scroll:main?.scrollTop??0,focus:event.currentTarget};
      setSettingsOpen(true);
     }}><WorkspaceIcon name="settings"/></button>
     {!intradayView&&<StockAdjustmentSelect value={adjustment} onChange={onAdjustment} rawOnly={rawOnly}/>}
    </div>
   </div>
   {last&&bounds?<div className="stock-price-chart" role="group" aria-label="价格走势">
    <div ref={viewport.plotRef} className="stock-price-plot" tabIndex={0} aria-label="价格走势图，长按查看明细，双指缩放、横拖平移，加减键缩放，0键重置"
     {...viewport.handlers} data-chart-start={start} data-chart-end={end}>
     <div className="stock-plot-price" ref={viewport.priceRef}>
      <div className="stock-plot-axis" aria-hidden="true">{yTicks.map(tick=><span key={tick.at} style={{top:`${tick.at*100}%`,visibility:coordinate&&Math.abs(coordinate.y-tick.at)<.1?'hidden':undefined}}>
       {tick.label}
      </span>)}</div>
      {intradayView&&baseline!==undefined&&<div className="stock-plot-axis stock-plot-percent-axis" aria-hidden="true">
       {yTicks.map(tick=>tick.percent!==undefined&&<span key={tick.at} className="stock-intraday-axis-percent"
        data-direction={direction(tick.percent)} style={{top:`${tick.at*100}%`}}>{signedNumber.format(tick.percent)}%</span>)}
      </div>}
      <svg className="stock-plot-svg" viewBox={`0 0 ${widthUnits} ${priceHeight}`} preserveAspectRatio="none" aria-hidden="true">
       {filledPriceView&&<defs><linearGradient id={priceFillId} x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stopColor="var(--stock-price-trend)" stopOpacity=".22"/>
        <stop offset="1" stopColor="var(--stock-price-trend)" stopOpacity=".02"/>
       </linearGradient></defs>}
       {yTicks.map(tick=><line className="stock-plot-grid" key={tick.at} x1="0" x2={widthUnits} y1={tick.at*priceHeight} y2={tick.at*priceHeight} vectorEffect="non-scaling-stroke"/>)}
       {verticalGrid.map(x=><line className="stock-plot-grid" key={x} x1={x} x2={x} y1="0" y2={priceHeight} vectorEffect="non-scaling-stroke"/>)}
       {intradayView&&baseline!==undefined&&<line className="stock-intraday-reference" x1="0" x2={widthUnits} y1={chartY(baseline)} y2={chartY(baseline)} vectorEffect="non-scaling-stroke"/>}
       {gaps.filter(gap=>gap.previous>=start&&gap.formed<=end&&gap.start<end&&gap.end>start).map(gap=>{
        const left=chartX(Math.max(start,gap.start)),right=chartX(Math.min(end,gap.end));
        const top=chartY(Math.min(bounds.max,gap.top)),bottom=chartY(Math.max(bounds.min,gap.bottom));
        if(right<=left||bottom<=top)return null;
        return <rect className="stock-price-gap" data-direction={gap.direction} key={`${gap.formed}:${gap.start}`} x={left} y={top} width={right-left} height={bottom-top}/>;
       })}
       {candle?<>
        {visible.map(point=>{
         const x=chartX(point.x),open=chartY(point.open!),close=chartY(point.value);
         const bodyWidth=Math.min(50,slot*.66);
         const difference=point.value-point.open!,stroke=color(difference);
         return <g key={point.x} stroke={stroke}>
          <line x1={x} x2={x} y1={chartY(point.high!)} y2={chartY(point.low!)} vectorEffect="non-scaling-stroke"/>
          <rect data-candle="" x={x-bodyWidth/2} y={Math.min(open,close)} width={bodyWidth} height={Math.max(1.5,Math.abs(open-close))}
           fill={difference>0&&options.style==='hollow'?'var(--stock-chart-surface)':stroke} data-direction={direction(difference)} vectorEffect="non-scaling-stroke"/>
         </g>;
        })}
        {options.averages&&averagePeriods.map((days,index)=><polyline key={days} points={visible.flatMap(point=>point.averages[index]===undefined?[]:[`${chartX(point.x)},${chartY(point.averages[index]!)}`]).join(' ')}
         stroke={averageColors[index]} strokeWidth="1.2" fill="none" vectorEffect="non-scaling-stroke"/>)}
        {options.boll&&(['upper','middle','lower'] as const).map((band,index)=><polyline key={band} points={visible.flatMap(point=>point.boll?[`${chartX(point.x)},${chartY(point.boll[band])}`]:[]).join(' ')} stroke={averageColors[index]} strokeWidth="1.2" fill="none" vectorEffect="non-scaling-stroke"/>)}
       </>:<>
        {filledPriceView&&visible.length>1&&<polygon className="stock-price-trend-area"
         points={`${pricePoints} ${chartX(last.x)},${priceHeight} ${chartX(visible[0].x)},${priceHeight}`}
         fill={`url(#${priceFillId})`}/>}
        <polyline className={intradayView?'stock-intraday-line':undefined} points={pricePoints} stroke={lineColor}
         strokeWidth={filledPriceView ? 0.85 : 1.7} fill="none" vectorEffect="non-scaling-stroke"/>
        {minuteAverages.length>0&&<polyline points={minuteAverages.filter(point=>point.x>=start&&point.x<=end).map(point=>`${chartX(point.x)},${chartY(point.value)}`).join(' ')} stroke="var(--stock-intraday-average)" strokeWidth="0.55" fill="none" vectorEffect="non-scaling-stroke"/>}
        <circle cx={Math.max(4,Math.min(widthUnits-4,chartX(last.x)))} cy={chartY(last.value)} r="3" fill={lineColor} strokeWidth="1.2" vectorEffect="non-scaling-stroke"/>
       </>}
      </svg>
      {inspected&&coordinate&&<div className="stock-crosshair" aria-hidden="true">
       <div className="stock-crosshair-x" style={{left:`${selectedX*100}%`}}/>
       <div className="stock-crosshair-y" style={{top:`${coordinate.y*100}%`}}/>
       <span className="stock-crosshair-price" style={{top:`clamp(9px, ${coordinate.y*100}%, calc(100% - 9px))`}}>{formatStockChartPrice(inspectedPrice,usMarket?'US':undefined)}</span>
      </div>}
     </div>
     <div className="stock-plot-dates" aria-hidden="true">{datedLabels.map(tick=><span key={tick.x} data-edge={fiveDayView?undefined:tick.x<edgeBand?'start':tick.x>1-edgeBand?'end':undefined} style={{left:`${tick.x*100}%`,visibility:inspected?'hidden':undefined}}>{tick.label}</span>)}{inspected&&<span className="stock-crosshair-date" style={{left:`clamp(68px, ${selectedX*100}%, calc(100% - 68px))`}}>{selectionTime}</span>}</div>
     {panelOrder.includes('volume')&&<div className="stock-plot-panel" aria-label="成交量">
      <div className="stock-chart-legend">成交量 {(intradayView?observedVolume:last.volume)!==undefined&&<strong>{compactNumber.format((intradayView?observedVolume:last.volume)!)}</strong>}</div>
      <div className="stock-plot-axis" aria-hidden="true"><span>{compactNumber.format(volumeMax)}</span></div>
      <svg className="stock-plot-svg" viewBox="0 0 1000 64" preserveAspectRatio="none" aria-hidden="true">
       {volumeRows.map(point=>{
        const height=volumeMax?point.volume!/volumeMax*60:0;
        return <rect key={point.x} x={chartX(point.x)-slot*.3} y={64-height} width={Math.max(1.5,slot*.6)} height={height} fill={color(point.value-(point.open??baseline??point.value))} opacity=".86"/>;
       })}
      </svg>
     </div>}
     {panelOrder.includes('macd')&&<div className="stock-plot-panel" aria-label="MACD">
      <div className="stock-chart-legend">MACD (12,26,9) {last.macd&&<>
       <ChartLegendValue color={averageColors[0]} label="DIF" value={signedNumber.format(last.macd.diff)}/>
       <ChartLegendValue color={averageColors[1]} label="DEA" value={signedNumber.format(last.macd.signal)}/>
      </>}</div>
      <div className="stock-plot-axis stock-macd-axis" aria-hidden="true"><span>0</span></div>
      <svg className="stock-plot-svg" viewBox="0 0 1000 80" preserveAspectRatio="none" aria-hidden="true">
       <line className="stock-plot-grid" x1="0" x2="1000" y1="40" y2="40" vectorEffect="non-scaling-stroke"/>
       {momentum.map(point=><rect key={point.x} x={chartX(point.x)-slot*.26} y={Math.min(40,momentumY(point.histogram))}
        width={slot*.52} height={Math.abs(40-momentumY(point.histogram))} fill={color(point.histogram)} opacity=".82"/>)}
       {(['diff','signal'] as const).map((key,index)=><polyline key={key} points={momentum.map(point=>`${chartX(point.x)},${momentumY(point[key])}`).join(' ')}
        stroke={averageColors[index]} strokeWidth="1.2" fill="none" vectorEffect="non-scaling-stroke"/>)}
      </svg>
     </div>}
    </div>
    {intradayView&&<aside className="stock-intraday-details" aria-label="分钟明细">
     <div className="stock-intraday-detail-head"><span>时间</span><span>价格</span><span>量</span></div>
     <div className="stock-intraday-detail-list">
      {minuteDetails.map(point=>{
       const distance=stockPointChange(point,baseline)?.amount??0;
       const volume=point.volume===undefined?'—':compactNumber.format(point.volume);
       return <div key={point.time??point.x} className="stock-intraday-detail-row">
        <span>{point.time?dateFormat.format(point.time*1000):'—'}</span>
        <span style={{color:color(distance)}}>{formatStockChartPrice(point.value,usMarket?'US':undefined)}</span>
        <span title={volume}>{volume}</span>
       </div>;
      })}
     </div>
     <span className="stock-intraday-detail-caption">分钟明细</span>
    </aside>}
   </div>:<div className="stock-price-chart is-empty" role="status" aria-label="价格走势尚未读取"><WorkspaceSeriesEmpty title={emptyTitle} description={emptyDescription}/></div>}
  </section>
  <button type="button" className="stock-sources-entry" onClick={onSources}><WorkspaceIcon name="file"/>公司资料与数据来源<WorkspaceIcon name="arrow"/></button>
  </div>
  {sessionPicker&&<WorkspaceConfirmDialog label="分时时段与日期" title="分时时段" onCancel={()=>setSessionPicker(false)} dismissOnBackdrop className="stock-session-picker">
   <div className="stock-session-choices">
    {(['regular',...(usMarket?['pre','post']:[])] as StockTradingSession[]).map(option=><button type="button" key={option}
     aria-pressed={session===option} onClick={()=>{onSession?.(option,option===session?sessionDate:undefined);setSessionPicker(false);}}>
     {stockSessionLabels[option]}
    </button>)}
   </div>
   {(sessionDates.length>0||sessionDate)&&<label className="stock-session-date">交易日期
    <select value={sessionDate??''} onChange={event=>{onSession?.(session,event.target.value||undefined);setSessionPicker(false);}}>
     <option value="">{sessionDates[0]?`最近一日 · ${sessionDates[0]}`:'最近一日'}</option>
     {sessionDate&&!sessionDates.includes(sessionDate)&&<option value={sessionDate}>{sessionDate}</option>}
     {sessionDates.map(date=><option key={date} value={date}>{date}</option>)}
    </select>
   </label>}
  </WorkspaceConfirmDialog>}
  {settingsOpen&&<StockChartSettings options={options} onChange={updateOptions} adjustment={adjustment} onAdjustment={onAdjustment} rawOnly={rawOnly} onClose={()=>setSettingsOpen(false)}/>}
 </div>;
}
