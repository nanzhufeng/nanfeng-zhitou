import type {ReactNode} from 'react';
import {WorkspaceEntryMenu,WorkspaceMenuEntry,WorkspaceMenuAction} from './WorkspaceEntryMenu';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import {CompanyName} from './ResearchIndexView';
import {ResearchIndexHeader,ResearchWorkspaceTools,useResearchWorkspaceTools} from './ResearchWorkspaceTools';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import './valuation-confirmed.css';
export type ValuationPageData={currency?:string;year?:string;forecastPeriod?:string;price?:string;priceDate?:string;scenarios?:[string,string,string];scenarioNotes?:[string,string,string];fair?:[string,string];ideal?:string;idealCaption?:string;attractive?:string;eps?:string;safety?:string;upside?:string;drawdown?:string;basisNote?:string;basisLabel?:string;basisValue?:string;axis?:{min:number;max:number;ticks:number[]}};
export type ValuationPageModel='PE'|'FCF'|'DCF';
/** Values come from the existing calculation; numeric conversion is confined to ruler geometry. */
export function ValuationPageView({heading,name,symbol,confirmedSummary,marketPrice,loading,onRead,model,onModel,onSwitch,state,data,onAction,versionControls,onChooseSecurity,companyPicker,companyError,canEdit=true,canRead=true,onAttribution}:{heading:ReactNode;companyPicker?:ReactNode;companyError?:ReactNode;name?:string;symbol?:string;confirmedSummary?:{fair:[string,string];currency:string;date:string};marketPrice?:{value:string;date:string};loading?:boolean;onRead?:()=>void;model:ValuationPageModel;onModel:(model:ValuationPageModel)=>void;onSwitch:()=>void;state:string;data?:ValuationPageData;onAction:(action:'edit'|'sensitivity'|'versions'|'confirm'|'sources')=>void;versionControls?:ReactNode;onChooseSecurity?:()=>void;onAttribution?:()=>void;canEdit?:boolean;canRead?:boolean}){
 const tools=useResearchWorkspaceTools();
 const scope=JSON.stringify([name,symbol]);
 const morePage=useWorkspaceSourceReading<'more',HTMLDivElement>({active:true,scope,backPriority:30});
 const act=(action:'edit'|'sensitivity'|'versions'|'confirm'|'sources')=>{morePage.close();onAction(action);};
 const values=[data?.attractive,data?.ideal,...(data?.fair??[]),data?.price].filter((x):x is string=>typeof x==='string').map(Number).filter(x=>Number.isFinite(x)&&x>0);
 const min=data?.axis?.min??(values.length?Math.min(...values)*.9:0),max=data?.axis?.max??(values.length?Math.max(...values)*1.07:1);
 const geometryKnown=values.length>0&&Number.isFinite(min)&&Number.isFinite(max)&&max>min;
 const position=(value?:string)=>{if(!geometryKnown||value===undefined)return null;const n=Number(value);return Number.isFinite(n)&&n>=min&&n<=max?100*(n-min)/(max-min):null;};
 const low=position(data?.fair?.[0]),high=position(data?.fair?.[1]),current=position(data?.price),ideal=position(data?.ideal),attractive=position(data?.attractive);
 const ticks=data?.axis?.ticks??(geometryKnown?Array.from({length:6},(_,i)=>min+(max-min)*i/5):[]);
 const hasCompany=Boolean(symbol);
 const modelControls=<WorkspaceSectionTabs className="financial-control-tabs" label="估值模型" items={['PE','FCF','DCF']} value={model} onChange={value=>onModel(value as ValuationPageModel)}/>;
 const valueDetails=<section className="valuation-confirmed-range"><header><h2>价值区间</h2><span>价格日期 {data?.priceDate??'—'}</span></header>
  <div className={`valuation-ruler ${geometryKnown?'':'is-empty'}`} aria-label="价格与价值区间线性标尺"><div className="valuation-ruler-track"/>{low!==null&&high!==null&&high>=low&&<div className="valuation-fair-band" style={{left:`${low}%`,width:`${high-low}%`}}><span>合理区间 {data!.fair![0]}–{data!.fair![1]}</span></div>}{current!==null&&<div className="valuation-price-mark" style={{left:`${current}%`}}><span>当前 {data?.price}</span><i/></div>}{ticks.map(t=><div className="valuation-ruler-tick" key={t} style={{left:`${100*(t-min)/(max-min)}%`}}><i/><small>{Number(t.toPrecision(4))}</small></div>)}{attractive!==null&&<div className="valuation-threshold attractive" style={{left:`${attractive}%`}}><i/><strong>{data?.attractive}</strong><small>极具吸引力</small></div>}{ideal!==null&&<div className="valuation-threshold ideal" style={{left:`${ideal}%`}}><i/><strong>{data?.ideal}</strong><small>{data?.idealCaption??'理想建仓'}</small></div>}{high!==null&&<small className="valuation-expensive-zone" style={{left:`${high+(100-high)/2}%`}}>偏贵区间</small>}{!geometryKnown&&<p className="valuation-ruler-unknown">暂无可核对的价值区间</p>}</div>
  <div className="valuation-return-metrics">{[['安全边际',data?.safety,'相对基准价值'],['潜在上涨',data?.upside,'至基准价值'],['潜在回撤',data?.drawdown,'至悲观价值']].map(([label,value,note],index)=><div key={label}><small>{label}</small><div><strong className={value&&index>0?(Number(value)>0?'up':Number(value)<0?'down':undefined):undefined}>{value?`${value}%`:'—'}</strong><span>{note}</span></div></div>)}</div>
  <h3>估值依据</h3><div className="valuation-basis"><div><small>{data?.basisLabel??(model==='PE'?'调整后EPS':'模型输入')}</small><span>{data?.basisValue??(data?.eps?`${data.eps} ${data.currency??''}/股`:'—')}</span></div><div><small>{data?.year&&!data?.forecastPeriod?'目标财年':'预测期间'}</small><span>{data?.forecastPeriod??data?.year??'未提供'}</span></div><div><small>价格与财务来源</small><button type="button" onClick={()=>act('sources')}>来源与口径<span aria-hidden="true">›</span></button></div></div>{data?.basisNote&&<p className="valuation-basis-note">{data.basisNote}</p>}
 </section>;
 if(tools){
  const open=(action:'sensitivity'|'versions'|'confirm'|'sources')=>{tools.close();onAction(action);};
  return <section className="confirmed-research-page research-index-redesigned" aria-label="估值工作台">{heading}
   <ResearchIndexHeader title="估值" action={hasCompany&&canEdit&&<button className="research-index-primary" type="button" onClick={()=>onAction('edit')}><WorkspaceIcon name="sliders"/>编辑假设</button>}>
    <div className="valuation-company-picker">{companyPicker??<button type="button" onClick={onSwitch}>选择估值公司</button>}</div>
   </ResearchIndexHeader>
   {companyError}
   {!hasCompany?<p className="research-index-message">选择公司后查看正式估值。</p>:<section className="research-index-list valuation-overview-summary" aria-label="正式估值摘要" aria-busy={loading}>
    <div><small>最新正式价值区间</small>{confirmedSummary?<><strong>{confirmedSummary.fair.join('–')} <span>{confirmedSummary.currency}/股</span></strong><small>确认日期 · {confirmedSummary.date}</small></>:<p>{loading?'正在读取估值…':'暂无可展示的正式估值区间。'}</p>}</div>
    {marketPrice&&<div><small>最新行情</small><strong>{marketPrice.value}</strong><small>{marketPrice.date}</small></div>}
   </section>}
   {hasCompany&&data&&<details className="valuation-index-details"><summary>估值详情与依据</summary>
    <div className="valuation-model-toolbar">{modelControls}<span>{data.forecastPeriod??data.year}</span><small>{state}</small></div>
    {data.scenarios&&<div className="valuation-scenarios">{['悲观','基准','乐观'].map((label,index)=><div key={label}><small>{label}</small><div><strong>{data.scenarios?.[index]}</strong>{data.scenarioNotes?.[index]&&<span>{data.scenarioNotes[index]}</span>}</div></div>)}</div>}
    {valueDetails}
   </details>}
   <ResearchWorkspaceTools view="valuation">
    {hasCompany&&<>{modelControls}{versionControls}
     <button type="button" disabled={!canRead} onClick={()=>open('sensitivity')}>敏感性</button>
     <button type="button" onClick={()=>open('versions')}>版本对比</button>
     <button type="button" disabled={!canEdit} onClick={()=>open('confirm')}>确认版本</button>
     <button type="button" onClick={()=>open('sources')}>估值来源</button>
     {onAttribution&&<button type="button" onClick={()=>{tools.close();onAttribution()}}>估值归因</button>}
     {onRead&&<button type="button" disabled={loading} onClick={()=>{tools.close();onRead()}}>重新读取估值</button>}
    </>}
    {!hasCompany&&onChooseSecurity&&<button type="button" onClick={()=>{tools.close();onChooseSecurity()}}>打开自选</button>}
   </ResearchWorkspaceTools>
  </section>;
 }
 return <WorkspaceEntryMenu active={!!morePage.reading} scope={scope} title="更多" onBack={morePage.close} backLabel="返回估值"><WorkspaceMenuEntry label="版本管理" icon="clock" order={10}>{versionControls}</WorkspaceMenuEntry>{onAttribution&&<WorkspaceMenuAction label="估值归因" icon="trend" onOpen={()=>{morePage.close();onAttribution()}}/>}<WorkspaceMenuAction label="估值来源" icon="provenance" order={20} onOpen={()=>act('sources')}/><div ref={morePage.root} className="valuation-confirmed-page"><section className="valuation-confirmed-summary">
  <div className="valuation-research-heading">{heading}</div>
  <div className="valuation-security-heading"><div className="valuation-company-picker">{companyPicker??<button type="button" onClick={onSwitch}>{name&&symbol?<CompanyName name={name} symbol={symbol}/>:<span>未选择公司</span>}</button>}</div><div><small>当前价格</small><strong>{data?.price??'—'}</strong></div></div>{companyError}

  <div className="valuation-model-toolbar"><WorkspaceSectionTabs className="financial-control-tabs" label="估值模型" items={['PE','FCF','DCF']} value={model} onChange={value=>onModel(value as ValuationPageModel)}/><span>{data?.forecastPeriod??data?.year??'预测期间未提供'} · {data?.currency?`${data.currency}/股`:'币种与每股口径待核对'}</span><small>{state}</small></div>
  <div className="valuation-scenarios">{['悲观','基准','乐观'].map((label,index)=><div key={label}><small>{label}</small><div><strong>{data?.scenarios?.[index]??'—'}</strong><span>{data?.scenarioNotes?.[index]??'假设待核对'}</span></div></div>)}</div>
  <div className="valuation-main-actions">{([['edit','编辑假设','sliders'],['sensitivity','敏感性','trend'],['versions','版本对比','clock'],['confirm','确认版本','shield']] as const).map(([action,label,icon])=><button type="button" key={action} disabled={(!canEdit&&(action==='edit'||action==='confirm'))||(!canRead&&action==='sensitivity')} onClick={()=>act(action)}><WorkspaceIcon name={icon}/><span>{label}</span></button>)}<button type="button" data-action="more" onClick={event=>morePage.open('more',event.currentTarget)}><WorkspaceIcon name="more"/><span>更多</span></button></div>
 </section>{valueDetails}</div></WorkspaceEntryMenu>;
}
