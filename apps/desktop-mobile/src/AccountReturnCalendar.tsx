import {useLayoutEffect,useMemo,useRef,useState,type PointerEvent} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {useMobileBack} from './mobileBack';
import {assetMoney} from './assetMoney';
import {AnalysisMoney} from './AnalysisMoney';
import {AccountCalendarOrders} from './AccountCalendarOrders';
import {selectionTick} from './appHaptics';
import type {HoldingDay} from './brokerHoldingDays';
import {compareAnalysisDecimal,type AccountCalendar,type CalendarCell,type CalendarContribution} from './accountAnalysis';
export const DEFAULT_CALENDAR_GRANULARITY = '日';
export type CalendarReading={granularity?:string;month?:string;year?:number;metric?:string;display?:string;selected?:string;expanded?:boolean;detailsOpen?:boolean};
type StageRange={from:string;to:string};
type Props={value?:AccountCalendar;holdingDays?:HoldingDay[];method:string;masked:boolean;reading:CalendarReading;onReading:(v:CalendarReading)=>void;onDetails:(cell:CalendarCell,row?:CalendarContribution)=>void;stageRange?:StageRange;onStageRange?:(range:StageRange)=>void};
const evidenceLabels:Record<string,string>={closed:'休市',not_disclosed:'未披露',missing:'来源缺口'};
const DAY=86400000,date=(at:number)=>new Date(at).toISOString().slice(0,10),ms=(s:string)=>Date.parse(s+'T00:00:00Z');
const displayRate=new Intl.NumberFormat('zh-CN',{style:'percent',maximumFractionDigits:2});
const percent=(v:string)=>displayRate.format(Number(v));
const axisAmount=new Intl.NumberFormat('zh-CN',{notation:'compact',useGrouping:true,maximumFractionDigits:4});
const axisRate=new Intl.NumberFormat('zh-CN',{style:'percent',maximumFractionDigits:6});
const barLimit=39;
type BarGesture={node:HTMLDivElement;id:number;x:number;y:number;left:number;right:number;
 slots:{key:string;end:number}[];active:boolean;key?:string};
function calendarAxisLimit(maximum:number){
 if(!maximum)return 0;
 const unit=10**Math.floor(Math.log10(maximum));
 const step=[1,2,2.5,5,10].find(value=>maximum<=value*unit);
 return step===undefined?maximum:step*unit;
}
function amount(cell:CalendarCell|undefined,metric:string,method:string){return metric==='收益额'?(cell?.profit??cell?.source_profit_display):method==='时间加权'?cell?.twr?.lower:method==='资金加权'?cell?.mwr?.lower:cell?.principal?.lower}
export function AccountReturnCalendar({value,holdingDays,method,masked,reading,onReading,onDetails,stageRange,onStageRange}:Props){
 const latest=useMemo(()=>[...(holdingDays?.map(day=>day.date.slice(0,7))??[]),...(value?.months.map(c=>c.key)??[]),...(value?.days.map(c=>c.key.slice(0,7))??[]),...(value?.events?.map(e=>date(e.at_ms).slice(0,7))??[]),...(value?.day_evidence?.map(e=>date(e.date_ms).slice(0,7))??[])].sort().at(-1)??new Date().toISOString().slice(0,7),[value,holdingDays]);
 const granularity=reading.granularity??DEFAULT_CALENDAR_GRANULARITY,display=reading.display??'日历',month=reading.month??latest,year=reading.year??Number(month.slice(0,4));
 const [jump,setJump]=useState(false),[jumpValue,setJumpValue]=useState(month);
 const [stageDraft,setStageDraft]=useState<StageRange|null>(null);
 const [previewKey,setPreviewKey]=useState<string>();
 const barGesture=useRef<BarGesture|undefined>(undefined);
 const ignoreBarClick=useRef(false);
 const held=useRef<{timer:ReturnType<typeof setTimeout>|null;x:number;y:number;fired:boolean}>({timer:null,x:0,y:0,fired:false});
 // A hold belongs to the visible source and reading context that started it.
 useLayoutEffect(()=>{stop();held.current.fired=false;return stop},[value,masked,method,granularity,month,year,display,reading.expanded]);
 useMobileBack(jump||stageDraft!=null,()=>{setJump(false);setStageDraft(null)},55);
 const update=(v:CalendarReading)=>onReading({...reading,...v});
 const cells=granularity==='日'?value?.days:granularity==='周'?value?.weeks:granularity==='月'?value?.months:granularity==='年'?value?.years:value?.stage;
 type Item={key:string;label:string;from:number;to:number;cell?:CalendarCell};
 const items:Item[]=[];
 const add=(key:string,label:string,from:number,to:number)=>items.push({key,label,from,to,cell:cells?.find(c=>c.key===key)});
 const monthFrom=ms(month+'-01'),monthTo=Date.UTC(Number(month.slice(0,4)),Number(month.slice(5,7)),0);
 if(granularity==='日'){for(let at=monthFrom;at<=monthTo;at+=DAY)add(date(at),String(new Date(at).getUTCDate()),at,at)}
 else if(granularity==='周'){const first=monthFrom-(new Date(monthFrom).getUTCDay()+6)%7*DAY;for(let at=first;at<=monthTo;at+=7*DAY)add(date(at),date(at).slice(5)+' — '+date(at+6*DAY).slice(5),at,at+6*DAY)}
 else if(granularity==='月'){for(let m=0;m<12;m++)add(`${year}-${String(m+1).padStart(2,'0')}`,`${m+1}月`,Date.UTC(year,m,1),Date.UTC(year,m+1,0))}
 else if(granularity==='年'){for(let y=year-4;y<=year;y++)add(String(y),`${y}年`,Date.UTC(y,0,1),Date.UTC(y,11,31))}
 else for(const cell of cells??[])items.push({key:cell.key,label:date(cell.from_ms)+' — '+date(cell.to_ms),from:cell.from_ms,to:cell.to_ms,cell});
 const compactWeek=granularity==='日';
 const visibleItems=compactWeek?items.filter(item=>![0,6].includes(new Date(item.from).getUTCDay())):items;
 const coverage=(metric:string,basis:string)=>visibleItems.filter(item=>amount(item.cell,metric,basis)!=null).length;
 const amountCount=coverage('收益额',method),rateCount=coverage('收益率',method);
 // The whole visible calendar uses one basis. An unavailable source-specific
 // rate must not make verified time-weighted buckets disappear.
 const twrCount=method==='时间加权'?rateCount:coverage('收益率','时间加权');
 const calendarMethod=twrCount>rateCount?'时间加权':method;
 const availableRates=Math.max(rateCount,twrCount);
 const estimates=useMemo(()=>new Map(holdingDays?.map(day=>[day.date,day])),[holdingDays]);
 const metric=reading.metric??(granularity==='日'&&visibleItems.some(item=>estimates.has(item.key))||!availableRates||amountCount>0&&(granularity==='日'||amountCount>=availableRates)?'收益额':'收益率');
 const estimateFor=(item:Item)=>granularity==='日'&&metric==='收益额'&&amount(item.cell,metric,calendarMethod)==null?estimates.get(item.key):undefined;
 const readingFor=(item:Item)=>amount(item.cell,metric,calendarMethod)??estimateFor(item)?.market_movement;
 const eventsFor=(item:Item)=>(value?.events??[]).filter(e=>e.at_ms>=item.from&&e.at_ms<item.to+DAY);
 const evidenceFor=(item:Item)=>(value?.day_evidence??[]).filter(e=>e.date_ms>=item.from&&e.date_ms<item.to+DAY);
 const leading=compactWeek&&visibleItems.length?(new Date(visibleItems[0].from).getUTCDay()+6)%7:0;
 const evidenceState=(item:Item)=>{const facts=evidenceFor(item);if(facts.some(a=>facts.some(b=>a.group_id===b.group_id&&a.date_ms===b.date_ms&&a.status!==b.status)))return '日期来源冲突';return [...new Set(facts.map(e=>evidenceLabels[e.status]))].join('·')};
 const state=(item:Item)=>item.cell&&metric==='收益率'&&amount(item.cell,metric,calendarMethod)!=null&&item.cell.issues.some(s=>s.startsWith('券商来源收益率'))?'券商来源收益率':!item.cell?(evidenceState(item)||'无当日收益来源'):item.cell.profit==null?'收益来源不完整':item.cell.from_ms!==item.cell.to_ms&&granularity==='日'?'跨日区间收益':item.cell.issues.length?'收益待核对':compareAnalysisDecimal(item.cell.profit,'0')===0?'已核对零收益':'已披露收益';
 const committed=visibleItems.find(i=>reading.selected===granularity+':'+i.key)??visibleItems.filter(i=>i.cell||estimateFor(i)||eventsFor(i).length||evidenceFor(i).length).at(-1);
 const selected=visibleItems.find(i=>i.key===previewKey)??committed,selectedCell=selected?.cell;
 const print=(v:string|null|undefined)=>v==null?'':masked?'••••':metric==='收益额'?assetMoney(v):percent(v);
 const selectedValue=selected?readingFor(selected):undefined;
 const tone=(v:string|null|undefined)=>v==null||masked?'':compareAnalysisDecimal(v,'0')>0?'is-gain':compareAnalysisDecimal(v,'0')<0?'is-loss':'';
 const quantities=visibleItems.flatMap(item=>{
  const value=readingFor(item);
  return value!=null&&Number.isFinite(Number(value))?[Math.abs(Number(value))]:[];
 });
 const axisLimit=calendarAxisLimit(Math.max(0,...quantities));
 const ticks=masked||!quantities.length?[]:axisLimit?[axisLimit,0,-axisLimit]:[0];
 const axisUnit=metric==='收益额'?(value?.currency||'金额'):'%';
 const axisFormat=metric==='收益额'?axisAmount:axisRate;
 useLayoutEffect(()=>{
  setPreviewKey(undefined);
  ignoreBarClick.current=false;
  return releaseBarGesture;
 },[value,masked,calendarMethod,granularity,month,year,metric,display,reading.expanded]);
 const selectedEvents=selected?eventsFor(selected):[];
 const selectedEvidence=selected?evidenceFor(selected):[];
 const summaryCell=granularity==='日'||granularity==='周'?value?.months.find(c=>c.key===month):
  granularity==='月'?value?.years.find(c=>c.key===String(year)):selectedCell;
 const summaryName=granularity==='日'||granularity==='周'?month.slice(0,4)+'年'+Number(month.slice(5))+'月':
  granularity==='月'?year+'年':granularity==='年'&&summaryCell?summaryCell.key+'年':'所选阶段';
 const summaryUsesTwr=metric==='收益率'&&calendarMethod!=='时间加权'&&amount(summaryCell,metric,calendarMethod)==null&&summaryCell?.twr!=null;
 const summaryValue=amount(summaryCell,metric,summaryUsesTwr?'时间加权':calendarMethod);
 function navigate(step:number){if(granularity==='日'||granularity==='周'){const target=new Date(Date.UTC(Number(month.slice(0,4)),Number(month.slice(5,7))-1+step,1));update({month:date(target.getTime()).slice(0,7),selected:''})}else update({year:year+step*(granularity==='年'?5:1),selected:''})}
 function select(item:Item){update({selected:granularity+':'+item.key})}
 function selectBar(key:string){
  if(key===committed?.key)return;
  update({selected:granularity+':'+key});
  selectionTick();
 }
 function releaseBarGesture(){
  const current=barGesture.current;
  barGesture.current=undefined;
  if(current?.node.hasPointerCapture?.(current.id))current.node.releasePointerCapture(current.id);
 }
 function beginBarGesture(e:PointerEvent<HTMLDivElement>){
  if(!e.isPrimary||e.button!==0||barGesture.current||!(e.target instanceof HTMLElement)||!e.target.closest('.analysis-calendar-bar'))return;
  const node=e.currentTarget,{left,right}=node.getBoundingClientRect();
  const slots=Array.from(node.querySelectorAll<HTMLButtonElement>('button[data-date]'),button=>({
   key:button.dataset.date!,end:button.getBoundingClientRect().right-left+node.scrollLeft,
  }));
  if(!slots.length)return;
  ignoreBarClick.current=false;
  barGesture.current={node,id:e.pointerId,x:e.clientX,y:e.clientY,left,right,slots,active:false,key:committed?.key};
 }
 function previewBarAt(e:PointerEvent<HTMLDivElement>,current:BarGesture){
  const {node,left,right,slots}=current;
  if(node.scrollWidth>node.clientWidth){
   const edge=12;
   if(e.clientX<left+edge)node.scrollLeft-=Math.min(16,left+edge-e.clientX);
   if(e.clientX>right-edge)node.scrollLeft+=Math.min(16,e.clientX-right+edge);
  }
  const x=Math.min(right,Math.max(left,e.clientX))-left+node.scrollLeft;
  const key=slots.find(slot=>x<slot.end)?.key??slots.at(-1)!.key;
  if(key===current.key)return;
  current.key=key;
  setPreviewKey(key);
  selectionTick();
 }
 function moveBarGesture(e:PointerEvent<HTMLDivElement>){
  const current=barGesture.current;
  if(!current||current.id!==e.pointerId)return;
  if(!current.active){
   const dx=Math.abs(e.clientX-current.x),dy=Math.abs(e.clientY-current.y);
   if(dy>=8&&dy>=dx){ignoreBarClick.current=true;releaseBarGesture();return;}
   if(dx<6||dx<=dy)return;
   current.active=true;
   ignoreBarClick.current=true;
   current.node.setPointerCapture?.(current.id);
  }
  previewBarAt(e,current);
 }
 function endBarGesture(e:PointerEvent<HTMLDivElement>){
  const current=barGesture.current;
  if(!current||current.id!==e.pointerId)return;
  if(current.active){
   previewBarAt(e,current);
   if(current.key&&current.key!==committed?.key)update({selected:granularity+':'+current.key});
  }
  releaseBarGesture();
  setPreviewKey(undefined);
 }
 function cancelBarGesture(e:PointerEvent<HTMLDivElement>){
  if(barGesture.current?.id!==e.pointerId)return;
  releaseBarGesture();
  setPreviewKey(undefined);
 }
 function stop(){if(held.current.timer)clearTimeout(held.current.timer);held.current.timer=null}
 const stage=selectedCell??value?.stage[0];
 const currentStage={from:stageRange?.from||(stage?date(stage.from_ms):''),to:stageRange?.to||(stage?date(stage.to_ms):'')};
 const stageTitle=currentStage.from&&currentStage.to?`${currentStage.from} — ${currentStage.to}`:'选择阶段';
 const title=granularity==='日'||granularity==='周'?month.replace('-','年')+'月':granularity==='年'?`${year-4} — ${year}年`:granularity==='月'?`${year}年`:stageTitle;
 const canApplyStage=stageDraft!=null&&Number.isFinite(ms(stageDraft.from))&&Number.isFinite(ms(stageDraft.to))&&stageDraft.from<=stageDraft.to;
 return <section className="analysis-card analysis-calendar" aria-label="收益日历">
  <div className="analysis-section-title"><h3>收益日历</h3><button type="button" className="analysis-icon analysis-calendar-collapse" aria-label={reading.expanded===false?'展开收益日历':'折叠收益日历'} aria-expanded={reading.expanded!==false} onClick={()=>update({expanded:reading.expanded===false})}><WorkspaceIcon name="arrow"/></button></div>
  {reading.expanded!==false&&<>
   <div className="analysis-calendar-workbench">
    <nav className="analysis-calendar-visual" aria-label="收益日历视图">{(['日历','柱状图'] as const).map(v=><button type="button" key={v} aria-label={v} aria-pressed={display===v} onClick={()=>update({display:v})}><WorkspaceIcon name={v==='日历'?'grid':'trend'}/></button>)}</nav>
    <WorkspaceSectionTabs secondary label="收益日历周期" items={['日','周','月','年','阶段']} value={granularity} onChange={granularity=>update({granularity,metric:undefined,selected:''})}/>
    <nav className="analysis-calendar-amount" aria-label="日历收益指标">{(['收益额','收益率'] as const).map(v=><button type="button" key={v} aria-label={v} aria-pressed={metric===v} onClick={()=>update({metric:v})}>{v==='收益额'?'金额':'%'}</button>)}</nav>
   </div>
   <div className="analysis-calendar-nav">
    {granularity==='阶段'?<button type="button" className="analysis-calendar-title analysis-calendar-stage-title" aria-label="选择收益日历阶段范围" disabled={!onStageRange} onClick={()=>setStageDraft(currentStage)}>{title}<WorkspaceIcon name="sliders"/></button>:<>
     <button type="button" className="analysis-icon" aria-label="上一日历周期" onClick={()=>navigate(-1)}><WorkspaceIcon name="arrow"/></button>
     <button type="button" className="analysis-calendar-title" aria-label={'跳转收益日期，当前'+title} onClick={()=>{setJumpValue(granularity==='日'||granularity==='周'?month:year+'-01');setJump(true)}}>{title}</button>
     <button type="button" className="analysis-icon analysis-calendar-next" aria-label="下一日历周期" onClick={()=>navigate(1)}><WorkspaceIcon name="arrow"/></button>
    </>}
   </div>
   {calendarMethod!==method&&metric==='收益率'&&<p className="analysis-calendar-basis">时间加权收益率</p>}
   {visibleItems.some(estimateFor)&&<p className="analysis-calendar-basis">估算按已确认持仓和收盘参考价计算，当日成交、资金流与费用未计入。</p>}
   {display==='日历'?<>
    {granularity==='日'&&<div className="analysis-calendar-weekdays" data-week="business">{['一','二','三','四','五'].map(d=><span key={d}>周{d}</span>)}</div>}
    <div className="analysis-calendar-grid" data-grain={granularity} data-week={compactWeek?'business':'full'} role="group" aria-label="收益日期格">
     {Array.from({length:leading},(_,i)=><span aria-hidden="true" key={'blank'+i}/>)}
     {visibleItems.map(item=>{const estimate=estimateFor(item),v=readingFor(item),future=!item.cell&&item.from>ms(new Date().toISOString().slice(0,10));return <button type="button" key={item.key} data-date={item.key} className={'analysis-calendar-tile '+(estimate?'is-estimate ': '')+tone(v)} aria-pressed={selected?.key===item.key} aria-label={future?(granularity==='日'?item.label+'日':item.label):item.label+'，'+(estimate?'持仓估算':state(item))+'，'+(v==null?'暂无可核对收益':masked?'金额隐藏':(metric==='收益额'?assetMoney(v)+' '+(value?.currency??''):percent(v)))} onClick={e=>{if(!held.current.fired||e.detail===0)select(item);held.current.fired=false}} onPointerDown={e=>{stop();held.current={timer:setTimeout(()=>{held.current.fired=true;select(item);if(item.cell)onDetails(item.cell)},450),x:e.clientX,y:e.clientY,fired:false}}} onPointerMove={e=>{if(Math.abs(e.clientX-held.current.x)>8||Math.abs(e.clientY-held.current.y)>8)stop()}} onPointerUp={stop} onPointerCancel={stop}>
      <span>{item.label}</span><strong>{future?'':v==null&&evidenceState(item)?evidenceState(item):print(v)}</strong>{estimate&&<small>估算</small>}
     </button>})}
    </div>
   </>:<>
    <div className="analysis-calendar-chart" data-grain={granularity}>
    <div className="analysis-calendar-axis" aria-label="收益纵轴">
     <span className="analysis-calendar-axis-unit">{axisUnit}</span>
     {ticks.map(tick=><span key={tick} className="analysis-calendar-axis-tick"
      style={{top:`${tick===0?50:50-Math.sign(tick)*barLimit}%`}}>{axisFormat.format(tick)}</span>)}
    </div>
    <div className="analysis-calendar-bars" data-grain={granularity} role="group" aria-label="正负线性收益柱图"
     style={compactWeek&&visibleItems.length?{gridTemplateColumns:`repeat(${visibleItems.length}, minmax(0, 1fr))`}:undefined}
     onPointerDown={beginBarGesture} onPointerMove={moveBarGesture} onPointerUp={endBarGesture}
     onPointerCancel={cancelBarGesture} onLostPointerCapture={e=>{if(e.target===e.currentTarget)cancelBarGesture(e)}}
     onPointerLeave={e=>{if(!barGesture.current?.active)cancelBarGesture(e)}}>
     <div className="analysis-calendar-zero" aria-hidden="true"/>
     {visibleItems.map(item=>{
      const estimate=estimateFor(item),v=readingFor(item),number=v==null?null:Number(v);
      const relative=masked||number==null||!Number.isFinite(number)||axisLimit===0?0:Math.abs(number)/axisLimit;
      const height=`${relative*barLimit}%`;
      const reading=print(v)||evidenceState(item)||'暂无收益数据';
      return <button type="button" key={item.key} data-date={item.key} className={'analysis-calendar-bar '+(estimate?'is-estimate ': '')+tone(v)}
       aria-label={(compactWeek?item.key:item.label)+' '+(estimate?'持仓估算 ':'')+reading} aria-pressed={selected?.key===item.key}
       onClick={e=>{if(!ignoreBarClick.current||e.detail===0)selectBar(item.key);ignoreBarClick.current=false}}>
       <span className="analysis-bar-area" aria-hidden="true">
        <i style={{height,top:number!=null&&number<0?'50%':`calc(50% - ${height})`}}/>
        {number===0&&!masked&&<i className="analysis-bar-true-zero"/>}
       </span>
       <small>{item.label}</small>
       {!compactWeek&&<strong>{!item.cell&&evidenceState(item)?evidenceState(item):print(v)}</strong>}
      </button>;
     })}
    </div>
    </div>
    {selected&&<p className="analysis-calendar-day-reading" role="status" aria-label={compactWeek?'所选日收益':'所选周期收益'}>
     <span>{compactWeek?selected.key:selected.label}{estimateFor(selected)?' · 持仓估算':''}</span>
     <strong className={tone(selectedValue)}><AnalysisMoney amount={print(selectedValue)||evidenceState(selected)||'暂无收益数据'}
      currency={selectedValue!=null&&metric==='收益额'?value?.currency:undefined}
      change={masked?undefined:selectedValue}/></strong>
    </p>}
   </>}
   {summaryValue!=null&&<p className="analysis-calendar-total" aria-live="polite">
    <span>{summaryName}{metric==='收益额'?'总收益额':summaryUsesTwr?'总收益率（时间加权）':'总收益率'}</span>
    <strong className={tone(summaryValue)}><AnalysisMoney change={masked?undefined:summaryValue} amount={(masked||compareAnalysisDecimal(summaryValue,'0')<=0?'':'+')+print(summaryValue)}
     currency={metric==='收益额'?value?.currency:undefined}/></strong>
   </p>}
   {selectedEvidence.length>0&&<details className="analysis-secondary analysis-date-sources" aria-label="所选日期来源证据"><summary><span>日期来源</span><small>{selectedEvidence.length} 条</small></summary><div className="analysis-compact-records">{selectedEvidence.map(e=><details key={e.id}><summary>{evidenceLabels[e.status]} · {date(e.date_ms)}</summary><p>{e.source}</p><dl className="analysis-record-fields"><div><dt>公告日</dt><dd>{date(e.published_ms)}</dd></div><div><dt>采集日</dt><dd>{date(e.collected_ms)}</dd></div></dl><small className="analysis-source-fingerprint">{masked?'••••':e.evidence_fingerprint}</small></details>)}</div></details>}
   <AccountCalendarOrders selected={selectedEvents} all={value?.events??[]} masked={masked}/>
  </>}
  {jump&&<dialog open aria-modal="true" className="analysis-calendar-jump" aria-label="跳转收益日期"><div className="analysis-section-title"><h3>跳转日期</h3><button type="button" className="analysis-icon" aria-label="关闭日期跳转" onClick={()=>setJump(false)}><WorkspaceIcon name="close"/></button></div><label>年月<input type="month" aria-label="收益日历跳转年月" value={jumpValue} onChange={e=>setJumpValue(e.target.value)}/></label><button type="button" className="analysis-action" disabled={!/^\d{4}-\d{2}$/.test(jumpValue)} onClick={()=>{update({month:jumpValue,year:Number(jumpValue.slice(0,4)),selected:''});setJump(false)}}>跳转</button></dialog>}
  {stageDraft&&<dialog open aria-modal="true" className="analysis-calendar-jump" aria-label="收益日历阶段范围">
   <div className="analysis-section-title"><h3>阶段范围</h3><button type="button" className="analysis-icon" aria-label="关闭阶段范围" onClick={()=>setStageDraft(null)}><WorkspaceIcon name="close"/></button></div>
   <form onSubmit={event=>{event.preventDefault();if(canApplyStage){onStageRange?.(stageDraft);setStageDraft(null)}}}>
    <label>开始<input type="date" aria-label="阶段开始日期" required value={stageDraft.from} onChange={event=>setStageDraft({...stageDraft,from:event.target.value})}/></label>
    <label>结束<input type="date" aria-label="阶段结束日期" required min={stageDraft.from||undefined} value={stageDraft.to} onChange={event=>setStageDraft({...stageDraft,to:event.target.value})}/></label>
    <button type="submit" className="analysis-action" disabled={!canApplyStage}>应用</button>
   </form>
  </dialog>}
 </section>
}
