import {currentVolatilityQuote} from './volatilityQuote';
import {useEffect,useId,useMemo,useRef,useState,type PointerEvent as ReactPointerEvent} from 'react';
import type {PublicChart} from './publicMarket';
import {WorkspaceCloseButton} from './WorkspaceCloseButton';
import {WorkspaceIcon} from './WorkspaceIcon';
import {VolatilityEventAnnotations} from './VolatilityEventAnnotations';
import {VolatilityFill} from './VolatilityFill';
import {buildVolatilityEvents,mergeVolatilityContext,type VolatilityEvent} from './volatilityEvents';
import {useMobileBack} from './mobileBack';
import {alignVolatility,areaSegments,calendarDay,clampRange,clipVolatilityRows,dailySma,dateText,extremaRows,latestDaily,lineSegments,periodRange,rowAtOrBefore,volatilityPeriods,volatilityStatistics,type VolatilityPeriod,type VolatilityRange} from './volatilityHistory';
import './volatility-panel.css';

const keys=['vix','vxn'] as const;
const colors={vix:'#ef6052',vxn:'#1394cf'};
const signed=(n:number|undefined,digits=2)=>n===undefined?'—':`${n>=0?'+':''}${n.toFixed(digits)}`;
const timeText=(ms:number)=>new Intl.DateTimeFormat('zh-CN',{timeZone:'America/New_York',dateStyle:'short',timeStyle:'short'}).format(ms);
type Drag={part:'start'|'end'|'pan'|'inspect'|'pending'|'pinch';x:number;y:number;range:VolatilityRange;width:number;distance?:number};

export function VolatilityPanel({vix,vxn,historyEvents,loading=false,errors={},onRetry,onSources,onRules}:{vix?:PublicChart;vxn?:PublicChart;historyEvents?:VolatilityEvent[];loading?:boolean;errors?:Record<string,string>;onRetry?:()=>void;onSources:()=>void;onRules?:(trigger:HTMLButtonElement)=>void}){
 const [period,setPeriod]=useState<VolatilityPeriod|null>('5Y'),[custom,setCustom]=useState<VolatilityRange|null>(null);
 const [fill,setFill]=useState(true),[events,setEvents]=useState(true),[ma,setMa]=useState(false),[shown,setShown]=useState({vix:true,vxn:true});
 const [pointerY,setPointerY]=useState(.7),[selected,setSelected]=useState<number|null>(null),[help,setHelp]=useState(false),[technical,setTechnical]=useState(false);
 const helpButton=useRef<HTMLButtonElement>(null),technicalButton=useRef<HTMLButtonElement>(null),dialog=useRef<HTMLDivElement>(null),plot=useRef<HTMLDivElement>(null),navigator=useRef<HTMLDivElement>(null);
 const id=useId().replaceAll(':',''),rows=useMemo(()=>alignVolatility(vix?.dailyHistory,vxn?.dailyHistory),[vix?.dailyHistory,vxn?.dailyHistory]);
 const bounds=useMemo(()=>periodRange(rows,'全部'),[rows]);
 const range=bounds?(period?periodRange(rows,period)!:clampRange(custom??bounds,bounds)):null;
 const visible=useMemo(()=>range?rows.filter(r=>r.day>=range.start&&r.day<=range.end):[],[rows,range?.start,range?.end]);
 const drawing=useMemo(()=>range?extremaRows(clipVolatilityRows(rows,range)):[],[rows,range?.start,range?.end]),overview=useMemo(()=>extremaRows(rows,500),[rows]);
 const hasPlotData=drawing.some(row=>row.vix!==null||row.vxn!==null);
 const stats=useMemo(()=>volatilityStatistics(vix,vxn),[vix?.dailyHistory,vxn?.dailyHistory]);
 const averages=useMemo(()=>ma?{vix:dailySma(vix?.dailyHistory??[]),vxn:dailySma(vxn?.dailyHistory??[])}:null,[ma,vix?.dailyHistory,vxn?.dailyHistory]);
 const maRows=useMemo(()=>averages?rows.map(r=>({...r,vix:averages.vix.get(r.date)??null,vxn:averages.vxn.get(r.date)??null})):[],[averages,rows]);
 const averageDrawing=useMemo(()=>maRows.length&&range?extremaRows(clipVolatilityRows(maRows,range)):[],[maRows,range?.start,range?.end]);
 const max=useMemo(()=>Math.max(10,...drawing.flatMap(r=>keys.map(k=>shown[k]?r[k]??0:0)),...averageDrawing.flatMap(r=>keys.map(k=>shown[k]?r[k]??0:0)))*1.03,[drawing,averageDrawing,shown]);
 const tick=max<=30?5:max<=100?10:20*10**Math.max(0,Math.floor(Math.log10(max/100))),ymax=Math.ceil(max/tick)*tick,ticks=Array.from({length:Math.round(ymax/tick)+1},(_,i)=>i);
 // Cursor movement changes inspection only; immutable historical paths stay reusable.
 const mainPaths=useMemo(()=>{
  const window=range??{start:0,end:1};
  return {vix:lineSegments(drawing,'vix',window,ymax),vxn:lineSegments(drawing,'vxn',window,ymax)};
 },[drawing,range?.start,range?.end,ymax]);
 const averagePaths=useMemo(()=>Object.fromEntries(keys.map(key=>[key,lineSegments(averageDrawing,key,range??{start:0,end:1},ymax)])),[averageDrawing,range?.start,range?.end,ymax]);
 const navigatorPaths=useMemo(()=>Object.fromEntries(keys.map(key=>{const max=Math.max(10,...overview.map(r=>r[key]??0))*1.1;return [key,lineSegments(overview,key,bounds??{start:0,end:1},max,44)];})),[overview,bounds]);
 const annotations=useMemo(()=>events?buildVolatilityEvents(rows,mergeVolatilityContext(historyEvents)):[],[events,rows,historyEvents]);
 const inspected=selected!==null&&range&&selected>=range.start&&selected<=range.end?rowAtOrBefore(visible,selected):undefined;
 const cursorX=inspected&&range?(inspected.day-range.start)/Math.max(1,range.end-range.start)*100:0;
 const gestures=useRef<Drag|null>(null),pointers=useRef(new Map<number,{x:number;y:number}>()),hold=useRef<ReturnType<typeof setTimeout>|null>(null),frame=useRef<number|null>(null),queued=useRef<VolatilityRange|null>(null);
 const clearHold=()=>{if(hold.current)clearTimeout(hold.current);hold.current=null;};
 function updateRange(next:VolatilityRange){if(!bounds)return;queued.current=clampRange(next,bounds);if(frame.current===null)frame.current=requestAnimationFrame(()=>{frame.current=null;setCustom(queued.current);setPeriod(null);setSelected(null);});}
 function closeDialog(){setTechnical(false);technicalButton.current?.focus({preventScroll:true});}
 useMobileBack(technical,closeDialog,55);
 useEffect(()=>()=>{clearHold();if(frame.current!==null)cancelAnimationFrame(frame.current);},[]);
 useEffect(()=>{
  const node=plot.current;if(!node)return;
  const prevent=(event:TouchEvent)=>{if(['inspect','pan','pinch'].includes(gestures.current?.part??''))event.preventDefault();};
  node.addEventListener('touchmove',prevent,{passive:false});return()=>node.removeEventListener('touchmove',prevent);
 },[]);
 useEffect(()=>{
  if(!technical)return;dialog.current?.querySelector<HTMLElement>('button')?.focus();
  const keydown=(e:KeyboardEvent)=>{if(e.key==='Escape'){e.preventDefault();closeDialog();}if(e.key==='Tab'){
   const items=dialog.current?.querySelectorAll<HTMLElement>('button,input'),first=items?.[0],last=items?.[items.length-1];
   if(e.shiftKey&&document.activeElement===first){e.preventDefault();last?.focus();}else if(!e.shiftKey&&document.activeElement===last){e.preventDefault();first?.focus();}
  }};document.addEventListener('keydown',keydown);return()=>document.removeEventListener('keydown',keydown);
 },[technical]);
 function inspect(clientX:number,clientY?:number){const rect=plot.current?.getBoundingClientRect();if(rect&&clientY!==undefined)setPointerY((clientY-rect.top)/rect.height);if(rect&&range)setSelected(Math.floor(range.start+Math.max(0,Math.min(1,(clientX-rect.left)/rect.width))*(range.end-range.start)));}
 function startPlot(e:ReactPointerEvent<HTMLDivElement>){
  if(!range||e.button!==0)return;
  pointers.current.set(e.pointerId,{x:e.clientX,y:e.clientY});e.currentTarget.setPointerCapture(e.pointerId);clearHold();
  if(pointers.current.size===2){const [a,b]=[...pointers.current.values()];gestures.current={part:'pinch',x:(a.x+b.x)/2,y:0,distance:Math.abs(a.x-b.x),range,width:e.currentTarget.clientWidth};return;}
  const part=e.pointerType==='mouse'?(e.shiftKey?'pan':'inspect'):'pending';
  gestures.current={part,x:e.clientX,y:e.clientY,range,width:e.currentTarget.clientWidth};
  if(part==='inspect')inspect(e.clientX,e.clientY);
  if(part==='pending')hold.current=setTimeout(()=>{if(gestures.current?.part==='pending'){gestures.current.part='inspect';inspect(e.clientX,e.clientY);}},350);
 }
 function movePlot(e:ReactPointerEvent<HTMLDivElement>){
  const g=gestures.current;if(pointers.current.has(e.pointerId))pointers.current.set(e.pointerId,{x:e.clientX,y:e.clientY});
  if(!g){if(e.pointerType==='mouse')inspect(e.clientX,e.clientY);return;}
  if(g.part==='pinch'&&pointers.current.size===2){
   const [a,b]=[...pointers.current.values()],rect=e.currentTarget.getBoundingClientRect(),anchor=(g.x-rect.left)/rect.width;
   const span=(g.range.end-g.range.start)*(g.distance??1)/Math.max(12,Math.abs(a.x-b.x)),center=g.range.start+anchor*(g.range.end-g.range.start)-(a.x+b.x-2*g.x)/2/g.width*(g.range.end-g.range.start);
   updateRange({start:center-anchor*span,end:center+(1-anchor)*span});return;
  }
  const dx=e.clientX-g.x,dy=e.clientY-g.y;
  if(g.part==='pending'&&Math.hypot(dx,dy)>9){clearHold();if(Math.abs(dx)>Math.abs(dy)*1.3)g.part='pan';else{gestures.current=null;return;}}
  if(g.part==='inspect')inspect(e.clientX,e.clientY);
  if(g.part==='pan'){const offset=-dx/g.width*(g.range.end-g.range.start);updateRange({start:g.range.start+offset,end:g.range.end+offset});}
 }
 function endPlot(e:ReactPointerEvent<HTMLDivElement>){clearHold();pointers.current.delete(e.pointerId);if(pointers.current.size===0)gestures.current=null;else if(gestures.current?.part==='pinch')gestures.current=null;}
 function zoom(factor:number,anchor=.5){if(!range)return;const span=range.end-range.start,at=range.start+span*anchor;updateRange({start:at-span*factor*anchor,end:at+span*factor*(1-anchor)});}
 function adjustHandle(part:'start'|'end',day:number){if(!range||!bounds)return;const minimum=Math.min(7,bounds.end-bounds.start);updateRange(part==='start'?{start:Math.max(bounds.start,Math.min(day,range.end-minimum)),end:range.end}:{start:range.start,end:Math.min(bounds.end,Math.max(day,range.start+minimum))});}
 function startNavigator(e:ReactPointerEvent<HTMLElement>,part:'start'|'end'|'pan'){
  if(!range||e.button!==0)return;e.stopPropagation();e.preventDefault();e.currentTarget.setPointerCapture(e.pointerId);gestures.current={part,x:e.clientX,y:e.clientY,range,width:navigator.current?.clientWidth??1};
 }
 function moveNavigator(e:ReactPointerEvent<HTMLElement>){
  const g=gestures.current;if(!g||!bounds)return;const offset=(e.clientX-g.x)/g.width*(bounds.end-bounds.start);
  if(g.part==='pan')updateRange({start:g.range.start+offset,end:g.range.end+offset});
  else if(g.part==='start'||g.part==='end'){
   const minimum=Math.min(7,bounds.end-bounds.start);
   updateRange(g.part==='start'?{start:Math.max(bounds.start,Math.min(g.range.start+offset,g.range.end-minimum)),end:g.range.end}:{start:g.range.start,end:Math.min(bounds.end,Math.max(g.range.end+offset,g.range.start+minimum))});
  }
 }
 const errorsList=[...new Set(Object.values(errors))],missing=keys.filter(k=>!(k==='vix'?vix:vxn)?.dailyHistory?.some(p=>p.value!==null));
 const cached=errorsList.length>0&&rows.length>0,latest=[latestDaily(vix).last?.date,latestDaily(vxn).last?.date].filter(Boolean).sort(),sync=Math.min(...[vix?.fetchedMs,vxn?.fetchedMs].filter((v):v is number=>!!v));
 const hasCurrent=[vix,vxn].some(chart=>!!currentVolatilityQuote(chart));
 const delayed=latest.length>0&&calendarDay(dateText(Date.now()/86400000))-calendarDay(latest[0]!)>4;
 return <section className="volatility-panel" aria-label="VIX / VXN 隐含波动率" aria-busy={loading}>
  <header className="vol-header"><div><div className="vol-title"><h2>VIX / VXN 隐含波动率</h2><button ref={helpButton} type="button" className="vol-help" aria-label="波动率说明与数据口径" aria-expanded={help} onClick={()=>setHelp(v=>!v)}><WorkspaceIcon name="info"/></button></div><p className="vol-updated">历史收盘截至：{latest.length?`${latest[0]}${latest.at(-1)!==latest[0]?` / ${latest.at(-1)}`:''}（美东交易日）`:'等待行情'}</p></div>{(rows.length>0||hasCurrent)&&<span className="vol-status"><i/>{hasCurrent?'报价 · 延迟15分钟':missing.length?'日收盘 · 单项':'日收盘'}</span>}</header>
  {help&&<div className="vol-help-content" onKeyDown={e=>{if(e.key==='Escape'){setHelp(false);helpButton.current?.focus();}}}>
   <p>VIX 基于标普500指数期权、VXN 基于纳斯达克100指数期权，反映未来约30天的年化预期波动，不预测涨跌方向。</p>
   <p>最新报价：Yahoo Finance 转发 Cboe 指数，延迟15分钟，每15秒检查更新；回到前台立即重读。历史曲线与统计：Cboe 官方日收盘，不混入盘中值。VXN 在休市日衔接前后交易日收盘，交易日缺报时保留断点。报价时间与 App 同步时间分开，均使用美东时区。</p>
   <p>历史事件随收盘曲线检查更新。连续收盘高于 30 的区间标在各指数峰值日，可查看日期、峰值和数据来源。美联储利率决议会同步读取其官方公告。</p>
   <p>最近同步：{Number.isFinite(sync)?`${timeText(sync)}（美东）`:'尚未成功'}。差值单位为指数点；相对差值不是日收益率，也不是可交易价差。</p>
   <p>触屏长按查点、横拖平移、双指缩放；鼠标悬停查点、Shift＋拖动平移、Ctrl＋滚轮缩放。聚焦图表后，方向键查点，＋／−缩放。</p>
   {(errorsList.length>0||delayed)&&<div className="vol-notice" role="status">{errorsList.length?`${errorsList.join('；')}${cached?'，保留上次收盘数据。':''}`:'收盘数据尚未更新，请核对交易日。'}{onRetry&&<button type="button" onClick={onRetry} disabled={loading}>重新读取</button>}</div>}
   <div className="vol-source-actions"><button type="button" onClick={onSources}><WorkspaceIcon name="file"/>原始数据与口径</button>{onRules&&<button type="button" onClick={e=>onRules(e.currentTarget)}><WorkspaceIcon name="sliders"/>监测规则</button>}</div>
  </div>}
  <div className="vol-quotes">{keys.map(key=>{const chart=key==='vix'?vix:vxn,q=latestDaily(chart),current=currentVolatilityQuote(chart),amount=current?(current.changeAmount===undefined?undefined:Number(current.changeAmount)):q.amount,percent=current?(current.change?Number(current.change.replace('%','')):undefined):q.percent,mini=chart?.dailyHistory?.slice(-40)??[],valid=mini.filter(p=>p.value!==null),min=Math.min(...valid.map(p=>p.value!)),max=Math.max(...valid.map(p=>p.value!)),miniRows=mini.map(p=>({date:p.date,day:calendarDay(p.date),vix:key==='vix'?p.value:null,vxn:key==='vxn'?p.value:null})),miniRange={start:miniRows[0]?.day??0,end:miniRows.at(-1)?.day??1},paths=lineSegments(miniRows.map(p=>({...p,[key]:p[key]===null?null:Math.max(0,p[key]!-min)+(max-min||1)*.15})),key,miniRange,(max-min||1)*1.3,60,100);return <article key={key} className={`vol-quote vol-${key}`}>
   <header><span className="vol-symbol-icon" style={{color:colors[key]}}><WorkspaceIcon name="trend"/></span><strong>{key.toUpperCase()}</strong><span>{key==='vix'?'标普500':'纳斯达克100'}隐含波动率</span></header>
   <div className="vol-quote-body"><div><strong className="vol-value">{current?Number(current.price).toFixed(2):q.last?.value.toFixed(2)??'—'}</strong><div className={`vol-change ${amount===undefined?'':amount<0?'is-negative':'is-positive'}`}><span>{signed(amount)}</span><span>{percent===undefined?'—':signed(percent)+'%'}</span></div></div><svg className="vol-spark" viewBox="0 0 100 60" role="img" aria-label={`${key.toUpperCase()}最近40个记录的收盘走势`} preserveAspectRatio="none">{paths.map((path,i)=><path key={i} d={path} fill="none" stroke={colors[key]} strokeWidth="0.75" vectorEffect="non-scaling-stroke"/>)}</svg></div>
   {current&&<p className="vol-quote-time">{timeText(current.time*1000)}（美东）· 延迟15分钟</p>}
   {!current&&q.last&&<p className="vol-quote-time">{q.last.date} · 日收盘</p>}
   {chart?.currentQuoteError&&<p className="vol-quote-time" role="status">盘中报价更新失败，{current?'保留上述时点报价':'暂用日收盘'}。{onRetry&&<button type="button" onClick={onRetry} disabled={loading}>重试</button>}</p>}
   {!q.last&&!current&&<small>{loading?'正在读取收盘数据':'收盘数据暂不可用'}</small>}
  </article>})}</div>
  <nav className="vol-periods" aria-label="波动趋势期间">{volatilityPeriods.map(value=><button type="button" key={value} aria-pressed={value===period} onClick={()=>{if(frame.current!==null)cancelAnimationFrame(frame.current);frame.current=null;setPeriod(value);setCustom(null);setSelected(null);}}>{value}</button>)}</nav>
  <nav className="vol-legend" aria-label="波动序列">{keys.map(key=><button type="button" key={key} aria-pressed={shown[key]} onClick={()=>setShown(s=>s[key]&&!s[key==='vix'?'vxn':'vix']?s:{...s,[key]:!s[key]})}><i style={{background:colors[key]}}/>{key==='vix'?'VIX（标普500）':'VXN（纳斯达克100）'}</button>)}</nav>
  <div className={`vol-chart ${hasPlotData?'':'is-empty'}`}>
   {range&&hasPlotData?<>
    <div ref={plot} className="vol-plot" tabIndex={0} role="application" aria-label="波动率历史图，左右方向键逐日查点，加减键缩放，Shift与方向键平移" onPointerDown={startPlot} onPointerMove={movePlot} onPointerUp={endPlot} onPointerCancel={endPlot} onLostPointerCapture={()=>{clearHold();gestures.current=null;pointers.current.clear();}} onContextMenu={e=>e.preventDefault()} onWheel={e=>{if(e.ctrlKey||e.metaKey){e.preventDefault();const rect=e.currentTarget.getBoundingClientRect();zoom(e.deltaY>0?1.2:.8,(e.clientX-rect.left)/rect.width);}}} onKeyDown={e=>{
     if(e.key==='Escape'){setSelected(null);return;}if(['+','=','-'].includes(e.key)){e.preventDefault();zoom(e.key==='-'?1.3:.7);return;}
     if(['ArrowLeft','ArrowRight','Home','End'].includes(e.key)){e.preventDefault();const delta=e.key==='ArrowLeft'?-1:1;
      if(e.shiftKey){const offset=(range.end-range.start)*.1*delta;updateRange({start:range.start+offset,end:range.end+offset});return;}
      if(!visible.length)return;
      const index=inspected?visible.indexOf(inspected):visible.length-1;setSelected(visible[e.key==='Home'?0:e.key==='End'?visible.length-1:Math.max(0,Math.min(visible.length-1,index+delta))].day);
     }
    }}>
     <svg viewBox="0 0 1000 260" preserveAspectRatio="none" aria-hidden="true"><defs>
       <clipPath id={`vol-clip-${id}`}><rect width="1000" height="260"/></clipPath>
      </defs>
      {ticks.map(i=><line key={`h${i}`} x1="0" x2="1000" y1={i/(ticks.length-1)*260} y2={i/(ticks.length-1)*260} stroke="#e5eaf0" vectorEffect="non-scaling-stroke"/>)}
      {[0,1,2,3,4,5].map(i=><line key={`v${i}`} x1={i*200} x2={i*200} y1="0" y2="260" stroke="#edf0f4" vectorEffect="non-scaling-stroke"/>)}
      <g clipPath={`url(#vol-clip-${id})`}>
       {fill&&<VolatilityFill paths={mainPaths} shown={shown} colors={colors} width={1000} height={260}/>}
       {keys.map(key=>shown[key]&&<g key={key}>
        {mainPaths[key].map((d,i)=><path className={`vol-line vol-line-${key}`} key={i} d={d.includes(' L')?d:`${d} l0,0`} fill="none" stroke={colors[key]} strokeWidth="0.8" strokeLinecap="round" strokeLinejoin="round" vectorEffect="non-scaling-stroke"/>)}
        {ma&&averagePaths[key].map((d,i)=><path className="vol-ma" key={`m${i}`} d={d} fill="none" stroke={colors[key]} strokeDasharray="5 4" strokeWidth="0.6" vectorEffect="non-scaling-stroke"/>)}
       </g>)}
      </g>
      {inspected&&<line x1={cursorX*10} x2={cursorX*10} y1="0" y2="260" stroke="#8893a4" strokeDasharray="3 3" vectorEffect="non-scaling-stroke"/>}
     </svg>
     {inspected&&keys.map(key=>shown[key]&&inspected[key]!==null?<i key={key} className="vol-point-dot" aria-hidden="true" style={{left:`${cursorX}%`,top:`${(1-inspected[key]!/ymax)*100}%`,background:colors[key]}}/>:null)}
     {inspected&&<div className="vol-tooltip" role="status" style={{top:pointerY<.45?'auto':'10px',bottom:pointerY<.45?'10px':'auto',left:`clamp(0px, ${cursorX>55?cursorX:cursorX+3}% - ${cursorX>55?'156px':'0px'}, max(0px, 100% - 156px))`}}><strong>{inspected.date}<small>日收盘</small></strong>{keys.map(key=><div key={key}><i style={{background:colors[key]}}/>{key.toUpperCase()}<b>{inspected[key]?.toFixed(2)??'—'}</b></div>)}</div>}
    </div>
    {events&&<VolatilityEventAnnotations range={range} events={annotations}/>}
    {ticks.map(i=><span className="vol-y" key={i} style={{top:`${i/(ticks.length-1)*100}%`}}>{Number((ymax-i*tick).toFixed(1))}</span>)}
    <div className="vol-axis-dates">{[0,1,2,3,4,5].map(i=>{const date=dateText(range.start+(range.end-range.start)*i/5);return <span key={i} style={{left:`${i*20}%`}}>{range.end-range.start>1460?date.slice(0,4):range.end-range.start>180?date.slice(0,7):date.slice(5)}</span>})}</div>
   </>:<div className="vol-empty" role="status"><strong>{loading?'正在读取波动历史':'当前范围暂无有效数据'}</strong><span>{rows.length?'请返回全部历史查看。':'收盘数据就绪后显示双线历史。'}</span>{rows.length>0&&<button type="button" onClick={()=>setPeriod('全部')}>查看全部历史</button>}</div>}
  </div>
  <div ref={navigator} className="vol-navigator" aria-label="全部历史范围导航器" onPointerMove={moveNavigator} onPointerUp={()=>{gestures.current=null;}} onPointerCancel={()=>{gestures.current=null;}}>
   {bounds&&range?<><svg viewBox="0 0 1000 44" preserveAspectRatio="none" aria-hidden="true">{keys.map(key=>{const paths=navigatorPaths[key];return <g key={key}>{areaSegments(paths,44).map((d,i)=><path key={`a${i}`} d={d} fill={colors[key]} opacity=".08"/>)}{paths.map((d,i)=><path key={i} d={d} fill="none" stroke={colors[key]} strokeOpacity=".72" strokeWidth="0.45" vectorEffect="non-scaling-stroke"/>)}</g>})}</svg>
    <div className="vol-nav-shade" style={{left:0,width:`${(range.start-bounds.start)/(bounds.end-bounds.start)*100}%`}}/><div className="vol-nav-shade" style={{right:0,width:`${(bounds.end-range.end)/(bounds.end-bounds.start)*100}%`}}/>
    <div className="vol-nav-selection" style={{left:`${(range.start-bounds.start)/(bounds.end-bounds.start)*100}%`,width:`${(range.end-range.start)/(bounds.end-bounds.start)*100}%`}} onPointerDown={e=>startNavigator(e,'pan')} role="group" aria-label={`当前范围 ${dateText(range.start)} 至 ${dateText(range.end)}`}/>
    {(['start','end'] as const).map(part=><button key={part} type="button" role="slider" className="vol-nav-handle" aria-label={part==='start'?'历史范围起点':'历史范围终点'} aria-valuemin={bounds.start} aria-valuemax={bounds.end} aria-valuenow={Math.round(range[part])} aria-valuetext={dateText(range[part])} style={{left:`${(range[part]-bounds.start)/(bounds.end-bounds.start)*100}%`}} onPointerDown={e=>startNavigator(e,part)} onKeyDown={e=>{if(['ArrowLeft','ArrowRight','Home','End'].includes(e.key)){e.preventDefault();adjustHandle(part,e.key==='Home'?bounds.start:e.key==='End'?bounds.end:range[part]+(e.key==='ArrowLeft'?-1:1)*(e.shiftKey?30:7));}}}><span/></button>)}
   </>:<span className="vol-nav-empty">{loading?'读取全部历史中':'暂无历史范围'}</span>}
  </div>
  <div className="vol-controls">
   <label><input type="checkbox" checked={fill} onChange={e=>setFill(e.target.checked)}/>显示填充区域</label>
   <label><input type="checkbox" checked={events} onChange={e=>setEvents(e.target.checked)}/>显示事件标注</label>
   <button ref={technicalButton} type="button" onClick={()=>setTechnical(true)}><WorkspaceIcon name="sliders"/>技术指标</button>
  </div>
  <div className="vol-statistics">
   <article><h3>当前差值</h3><span>VXN − VIX</span><strong>{stats.spread?.toFixed(2)??'—'}</strong>{!stats.same&&<small>等待同日收盘</small>}</article>
   <article><h3>差值百分比</h3><span>（VXN / VIX − 1）</span><strong className={stats.relative===null?'':stats.relative<0?'is-negative':'is-positive'}>{stats.relative===null?'—':signed(stats.relative,1)+'%'}</strong></article>
   {(['three','five'] as const).map((window,i)=><article key={window}><h3>历史分位（{i?5:3}年）</h3>{keys.map(key=><div className="vol-rank" key={key}>{key.toUpperCase()}：<b>{stats[window][key].value===null?'—':stats[window][key].value!.toFixed(0)+'%'}</b></div>)}<details><summary>样本口径</summary><p>{stats[window].vix.start??'—'} 至 {stats[window].vix.end??'—'}（最新共同交易日）。≤当前值的有效日收盘数 ÷ 样本数。VIX {stats[window].vix.n} 个，VXN {stats[window].vxn.n} 个；至少{(i?5:3)*200}个样本且覆盖完整窗口，否则不显示分位。</p></details></article>)}
  </div>
  {technical&&<div className="vol-dialog-overlay" onPointerDown={e=>{if(e.target===e.currentTarget)closeDialog();}}><div ref={dialog} className="vol-dialog" role="dialog" aria-modal="true" aria-labelledby={`vol-tech-${id}`}><header><h2 id={`vol-tech-${id}`}>技术指标</h2><WorkspaceCloseButton label="关闭技术指标" onClose={closeDialog}/></header><label><input type="checkbox" checked={ma} onChange={e=>setMa(e.target.checked)}/>显示 SMA20 移动平均线</label><p>分别以 VIX、VXN 最近20个有效交易日收盘值做简单平均。不补齐缺失数据，不足20个样本不绘制；虚线沿用对应指标颜色。</p><button type="button" onClick={closeDialog}>完成</button></div></div>}
 </section>;
}
