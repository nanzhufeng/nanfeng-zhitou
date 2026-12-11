import {AlibabaQuarterImport} from './AlibabaQuarterImport';
import {NasdaqForecastPreview} from './NasdaqForecastPreview';
import {supportsSecFinancials} from './secFinancialCapture';
import {usePublicCharts,usePublicQuotes} from './usePublicMarket';
import {quoteSessionLabel} from './publicQuoteSelection';
import {chartSymbol,quoteKey} from './publicMarket';
import type {FinancialSourceSelection} from './useReportedFinancials';
import {CompanyFinancialReports,CompanyFinancialMetrics} from './CompanyFinancials';
import {AiTaskRecords} from './AiTaskRecords';
import {invoke} from '@tauri-apps/api/core';
import {useCashQuality} from './useCashQuality';
import {useCashCapture} from './useCashCapture';
import {CashSourceControls,CashSnapshotSources} from './CashSourceControls';
import {CashCapturePanel} from './CashCapturePanel';
import {EarningsCapturePanel} from './EarningsCapturePanel';
import {useEarningsCapture} from './useEarningsCapture';
import {EarningsReadControls} from "./EarningsReadControls";
import {useEarningsRevision} from "./useEarningsRevision";
import {EarningsSnapshotSources} from "./EarningsSnapshotSources";
import {closeMobileBackLayer,useMobileBack} from './mobileBack';
import {securityBackLayers} from './securityBackLayers';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {researchBranch} from './researchPresentation';
import {SecuritySourceSection} from './SecuritySourceSection';
import {useEffect,useLayoutEffect,useRef,useState,type MouseEvent} from 'react';
import {useOrdinaryOverview} from './useOrdinaryOverview';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {buildResearchStudyIndex} from './researchStudyIndex';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import './security-overview.css';
import {SecurityPageLayout,type SecurityPrimaryTab} from './SecurityPageLayout';
import {SecurityArchiveSection} from './SecurityArchiveSection';
import {StockOverviewView} from './StockOverviewView';
import {formatSecurityPrice,formatSecurityQuoteTime,isStockAdjustmentPeriod,stockPointChange,stockPriceBasisLabels,type StockPriceBasis} from './stockChartPresentation';
import {stockMinuteCandles,stockSessionLabels,type StockTradingSession} from './stockIntradaySeries';
import {regularStockSession} from './watchlistIntraday';
import {SecurityFinancialTabs,securityFinancialTabs} from './SecurityFinancialTabs';
import {EarningsExpectationsView} from './EarningsExpectationsView';
import {CashQualityView} from './CashQualityView';
import {CashHistoryView} from './CashHistoryView';
import {CashHistoryComparisons} from './CashHistoryComparisons';

const utc=(value:unknown)=>typeof value==='number'&&Number.isFinite(value)&&value>=0&&value<=253402300799999?new Date(value).toISOString():'未提供';
const names:Record<string,string>={unknown:'未知 · 信息不足',risk:'风险条件未通过',review:'需要重新审阅',watching:'继续观察',ready_for_review:'仅供人工审阅'};
function RetainedFinancialPage({visible,children}:{visible:boolean;children:import('react').ReactNode}){
 const [visited,setVisited]=useState(visible);
 useEffect(()=>{if(visible)setVisited(true)},[visible]);
 return visible||visited?<div hidden={!visible} inert={!visible}>{children}</div>:null;
}
export type SecurityOverviewPage='概览'|'盈利预期'|'每股现金质量'|'综合复核'|'财务报表'|'财务指标';
export function SecurityOverview({namespace,entry,active=true,readBlocked=false,initialPage='概览',onBack,onResearch,onReminders,onOpenModule,backLabel,onSearch}:{namespace:string;entry:OrdinarySecurity;active?:boolean;initialPage?:SecurityOverviewPage;readBlocked?:boolean;onBack:()=>void;backLabel?:string;onSearch?:()=>void;onResearch:(security:OrdinarySecurity)=>void;onReminders?:(security:OrdinarySecurity,trigger:HTMLButtonElement)=>void;onOpenModule?:(mode:'valuation'|'opportunities',security:OrdinarySecurity)=>void}){
 const [page,setPage]=useState<string>(initialPage),[period,setPeriod]=useState(supportsSecFinancials(entry)?'年度':'TTM'),[metric,setMetric]=useState('EPS'),[earningsYear,setEarningsYear]=useState('');
 const [quoteSelection,setQuoteSelection]=useState<{security:string;session:StockTradingSession;date?:string}>();
 const quoteSession=quoteSelection?.security===entry.id?quoteSelection.session:'regular';
 const requestedDate=quoteSelection?.security===entry.id?quoteSelection.date:undefined;
 const [quotePeriod,setQuotePeriod]=useState('日K'),[sourcesOpen,setSourcesOpen]=useState(false);
 const [basisByMarket,setBasisByMarket]=useState<{key:string;basis:StockPriceBasis}|null>(null);
 const marketBasis=basisByMarket?.key===entry.id?basisByMarket.basis:entry.venue==='HK'?'raw':'adjusted';
 const adjustable=isStockAdjustmentPeriod(quotePeriod);
 const [cashTrendYears,setCashTrendYears]=useState('3年'),[cashTrendMetric,setCashTrendMetric]=useState('每股自由现金流');
 const key=JSON.stringify([namespace,ordinarySecurityDeclaration(entry)]);
 const [metricSource,setMetricSource]=useState<{key:string;selection:FinancialSourceSelection}|null>(null);
 const heading=useRef<HTMLElement>(null);
 const sourceSection=useRef<HTMLElement>(null),sourceReturn=useRef<{key:string;page:string;scroll:number;top:number|null;focus:HTMLElement|null}|null>(null);
 function openSources(event?:MouseEvent<HTMLElement>,selection?:FinancialSourceSelection){
  setMetricSource(selection?{key,selection}:null);
  const scroller=heading.current?.closest<HTMLElement>('.investment-main');
  const focus=event?.currentTarget instanceof HTMLElement?event.currentTarget:document.activeElement instanceof HTMLElement?document.activeElement:null;
  sourceReturn.current={key,page,scroll:scroller?.scrollTop??0,top:focus?.getBoundingClientRect().top??null,focus};
  setSourcesOpen(true);
  const visit=sourceReturn.current;
  requestAnimationFrame(()=>{const section=sourceSection.current;if(!section||section.hidden||sourceReturn.current!==visit)return;const main=section.closest<HTMLElement>('.investment-main');if(main){const bar=main.querySelector('.investment-topbar')?.getBoundingClientRect().height??0;main.scrollTop+=section.getBoundingClientRect().top-main.getBoundingClientRect().top-bar-12;}else section.scrollIntoView({block:'start'});section.querySelector<HTMLElement>('h2')?.focus({preventScroll:true});});
 }
 function closeSources(){const previous=sourceReturn.current;setSourcesOpen(false);setMetricSource(null);requestAnimationFrame(()=>{if(!previous||sourceReturn.current!==previous||previous.key!==key||previous.page!==page)return;const scroller=heading.current?.closest<HTMLElement>('.investment-main');if(scroller){scroller.scrollTop=previous.scroll;if(previous.top!==null&&previous.focus?.isConnected)scroller.scrollTop+=previous.focus.getBoundingClientRect().top-previous.top;}if(previous.focus?.isConnected)previous.focus.focus({preventScroll:true});});}
 useMobileBack(active&&(sourcesOpen||page==='综合复核'),()=>{if(page==='综合复核')setPage('盈利预期');else closeSources()},securityBackLayers.source);
 const backWithinSecurity=active&& (sourcesOpen||page==='综合复核'||page==='AI分析');
 function backFromPage(){if(!backWithinSecurity||!closeMobileBackLayer(securityBackLayers.source))onBack();}
 useLayoutEffect(()=>{setSourcesOpen(false);setMetricSource(null);sourceReturn.current=null},[key,page]);

 useLayoutEffect(()=>{if(active){const scroller=heading.current?.closest('.investment-main');if(scroller)scroller.scrollTop=0;else heading.current?.scrollIntoView({block:'start'})}},[active,key,page]);
 const [revision,setRevision]=useState(0);
 const marketSymbol=chartSymbol(entry),quoteRange=({'1日':'1d','1分':'1d','5日':'5d','1月':'1mo','6月':'6mo','1年':'1y','全部':'5y','5年':'5y','日K':'kday','周K':'kweek','月K':'kmonth','季K':'kquarter','年K':'kyear','5分K':'m5','15分K':'m15','30分K':'m30','60分K':'m60'} as Record<string,string>)[quotePeriod]??'1mo';
 const minutePeriod=quotePeriod==='1分'||quotePeriod.endsWith('分K');
 const intradayPeriod=quotePeriod==='1日'||minutePeriod;
 const chartActive=active&&page==='概览';
 const recent=usePublicCharts([marketSymbol],'intraday',chartActive&&intradayPeriod);
 const live=usePublicCharts([marketSymbol],quoteRange,chartActive&&(!minutePeriod||entry.venue==='CN'&&quotePeriod!=='1分'&&quoteSession==='regular'),false,adjustable?marketBasis:undefined);
 const quote=live.values[marketSymbol],history=live.chartValues[marketSymbol];
 const recentChart=recent.chartValues[marketSymbol];
 const fallback=quotePeriod==='1日'&&quoteSession==='regular'&&!requestedDate&&history?regularStockSession(history,entry.venue):undefined;
 const sessionDays=recentChart?.intraday?.filter(day=>day.session===quoteSession)??[];
 const availableDates=sessionDays.map(day=>day.date).reverse();
 const selectedSession=(requestedDate?sessionDays.find(day=>day.date===requestedDate):sessionDays.at(-1))??fallback;
 const visibleSeries=intradayPeriod
  ? selectedSession?(quotePeriod.endsWith('分K')?stockMinuteCandles(selectedSession,Number(quotePeriod.slice(0,-2))):selectedSession.series)
   :minutePeriod&&quotePeriod.endsWith('分K')&&entry.venue==='CN'&&quoteSession==='regular'&&!requestedDate?history?.series:undefined
  :history?.series;
 const chartError=live.errors[marketSymbol];
 const chartEmpty=chartError==='来源未返回所选复权口径的数据。'&&adjustable
  ?`腾讯财经暂未提供本证券此周期的${stockPriceBasisLabels[marketBasis]}数据，可切换口径或核对来源。`
  :chartError??'正在读取行情，请稍后查看。';
 const latestBar=intradayPeriod?selectedSession?.series.at(-1):undefined;
 const sessionMove=latestBar?stockPointChange(latestBar,selectedSession?.baseline):null;
 const sessionQuote=intradayPeriod&&quoteSession!=='regular'&&latestBar?{price:latestBar.value,time:latestBar.time,
  change:sessionMove?`${sessionMove.percent>0?'+':''}${sessionMove.percent.toFixed(2)}%`:undefined,source:recentChart?.source}:undefined;
 const reference=usePublicQuotes([entry],active),currentQuote=reference.quotes[quoteKey(entry)];
 const quoteDigits=currentQuote?.time.replace(/\D/g,'')??'';
 const quoteStamp=quoteDigits.length===14?`${quoteDigits.slice(0,4)}-${quoteDigits.slice(4,6)}-${quoteDigits.slice(6,8)} ${quoteDigits.slice(8,10)}:${quoteDigits.slice(10,12)}`:currentQuote?.time;
 const usMarket=entry.venue==='US',timeZone=usMarket?'America/New_York':'Asia/Shanghai';
 const quoteDisplayTime=formatSecurityQuoteTime(sessionQuote?.time??(currentQuote?quoteStamp:quote?.time),timeZone);
 const quotePhase=sessionQuote?quoteSession:currentQuote?.session??quote?.session;
 const quoteNote=quoteDisplayTime?[quoteSessionLabel(quotePhase),quoteDisplayTime+(usMarket?' 美东':'')].filter(Boolean).join(' · '):undefined;
 const rawQuote=currentQuote?.regular??currentQuote;
 const quoteFacts:[string,string|number|undefined][]=[['今开',rawQuote?.open],['昨收',rawQuote?.previousClose??history?.previousClose],['最高',rawQuote?.high],['最低',rawQuote?.low]];
 const marketFacts=quoteFacts.map(([label,value])=>({label,value:formatSecurityPrice(value,entry.venue)}));
 if(history?.facts?.week52High&&history.facts.week52Low)marketFacts.push({label:'52周区间',value:`${formatSecurityPrice(history.facts.week52Low,entry.venue)} – ${formatSecurityPrice(history.facts.week52High,entry.venue)}`});
 const current=useOrdinaryOverview(namespace,entry,active,revision);
 const capture=useEarningsCapture(namespace,entry,current,active&&page==='盈利预期'&&sourcesOpen,()=>setRevision(value=>value+1));
 const earnings=useEarningsRevision({namespace,entry,view:current.estimates,active:active&&page==='盈利预期',metric,year:earningsYear});
 const cash=useCashQuality(namespace,entry,current,active&&page==='每股现金质量',period);
 const metricCash=useCashQuality(namespace,entry,current,active&&page==='财务指标'&&sourcesOpen&&metricSource?.key===key,period,metricSource?.key===key?metricSource.selection:{query:null,kind:'annual'});
 const sourceCash=page==='财务指标'?metricCash:cash;
 const cashCapture=useCashCapture(namespace,entry,current,active&&['每股现金质量','财务报表','财务指标'].includes(page)&&sourcesOpen,()=>setRevision(value=>value+1));
 const financialPage=page==='综合复核'||securityFinancialTabs.some(label=>label===page);
 const archivePage=page==='研究'||page==='估值'||page==='机会'?page:null;
 const primary:SecurityPrimaryTab=archivePage??(page==='AI分析'?page:financialPage?'财务':'概览');
 function selectPrimary(tab:SecurityPrimaryTab){
  if(tab!==primary)setPage(tab==='财务'?'盈利预期':tab);
 }
 const openArchive=archivePage==='研究'?()=>onResearch(entry):archivePage&&onOpenModule?()=>onOpenModule(archivePage==='估值'?'valuation':'opportunities',entry):undefined;
 const index=buildResearchStudyIndex(current.research?.facts??[]);
 const facts=current.research?.facts??[],publications=facts.filter(f=>f.kind==='publication');
 const sources=facts.filter(f=>f.kind==='original'||f.kind==='evidence');
 const valuations=current.valuation?.facts.filter(f=>f.kind==='publication')??[];
 return <SecurityPageLayout onSearch={onSearch} rootRef={heading} quoteNote={quoteNote} name={entry.name} symbol={entry.symbol} price={formatSecurityPrice(sessionQuote?.price??currentQuote?.price??quote?.price,entry.venue)} change={sessionQuote?sessionQuote.change:currentQuote?.change??quote?.change} description={`${({US:'美股',HK:'港股',CN:'A股'} as Record<string,string>)[entry.venue]??entry.venue} · ${entry.currency}`} primary={primary} onBack={backFromPage} backLabel={sourcesOpen?'返回原位置':page==='综合复核'?'返回财务':backLabel} onPrimary={selectPrimary}>
  {page==='AI分析'&&(current.loading||!current.research)&&<p role={current.loading?'status':'alert'}>{current.loading?'正在核对当前证券的分析资料。':current.researchError}<button type="button" disabled={current.loading} onClick={()=>setRevision(value=>value+1)}>重新读取</button></p>}
  {financialPage&&<SecurityFinancialTabs page={page} onPage={setPage}/>}
  <RetainedFinancialPage key={key+':reports'} visible={page==='财务报表'}><CompanyFinancialReports namespace={namespace} entry={entry} data={current} active={active&&page==='财务报表'} onSources={openSources} onReload={()=>setRevision(value=>value+1)}/></RetainedFinancialPage>
  <RetainedFinancialPage key={key+':metrics'} visible={page==='财务指标'}><CompanyFinancialMetrics cash={cash} onSources={openSources} data={current} namespace={namespace} entry={entry} active={active&&page==='财务指标'&&!sourcesOpen}/></RetainedFinancialPage>
  {archivePage?<SecurityArchiveSection page={archivePage} data={current} onOpen={openArchive} onReload={()=>setRevision(value=>value+1)}/>:page==='AI分析'?<AiTaskRecords key={key} scope={key} ordinaryNamespace={namespace} expectedScope={current.research?.scope} active={active&&!current.loading&&!!current.research} backPriority={securityBackLayers.source} request={operation=>invoke('ordinary_research_action',{request:{namespace,security:ordinarySecurityDeclaration(entry),operation}})}/>:page==='财务报表'||page==='财务指标'?null:page==='行情'?<section className="security-indicator" aria-label="证券行情"><h2>证券行情</h2><div className="indicator-summary-grid"><div><small>最新价格</small><strong>{currentQuote?.price??'—'}</strong></div><div><small>日涨跌</small><strong>{currentQuote?.change??'—'}</strong></div><div><small>报价时间</small><strong>{quoteStamp??'未提供'}</strong></div></div>{currentQuote?<p>{currentQuote.source} · {quoteSessionLabel(currentQuote.session)}</p>:<p>当前证券尚无可核对的行情来源，请检查网络后重试。</p>}<button type="button" onClick={()=>setPage('概览')}>返回概览</button></section>:page==='盈利预期'?<EarningsExpectationsView metric={metric} onMetric={setMetric} year={earnings.year} onYear={setEarningsYear} years={earnings.years} unit={earnings.unit} asOf={earnings.asOf} currentNote={earnings.currentNote} chartMessage={earnings.chartMessage} current={earnings.current} changes={earnings.changes} series={earnings.plot?.series} range={earnings.plot?.range} historyGap={earnings.bundle?.changes.some(row=>row.outcome.status==='unavailable'&&row.outcome.detail==='history_insufficient')} onDetails={openSources} onResearch={()=>setPage('研究')} onReminders={onReminders?trigger=>onReminders(entry,trigger):undefined}/>:page==='每股现金质量'?<CashQualityView trend={<CashHistoryView epsHistory={cash.epsHistory} epsHistoryError={cash.epsHistoryError} history={cash.history} years={cashTrendYears} metric={cashTrendMetric} error={cash.historyError}/>} values={cash.display} note={cashCapture.stage==='unknown'||cashCapture.stage==='restoring'?'有待核对的财报记录，请在数据详情继续。':cash.note} period={period} onPeriod={setPeriod} trendYears={cashTrendYears} onTrendYears={setCashTrendYears} trendMetric={cashTrendMetric} onTrendMetric={setCashTrendMetric} onDetails={openSources} onResearch={()=>setPage('研究')} onReminders={onReminders?trigger=>onReminders(entry,trigger):undefined}/>:page==='综合复核'?null:<><StockOverviewView
  usMarket={usMarket} session={quoteSession} sessionDates={availableDates} sessionDate={requestedDate}
  onSession={(session,date)=>setQuoteSelection({security:entry.id,session,date})}
  intraday={intradayPeriod?selectedSession:undefined}
  emptyTitle={intradayPeriod?`${stockSessionLabels[quoteSession]}走势`:'暂无价格历史'}
  emptyDescription={intradayPeriod?(recent.loading?'正在读取分钟走势…':requestedDate?'所选日期暂未取得该时段的样本，可切换日期或核对来源。':'行情源暂未返回该时段的分钟走势，可切换时段或稍后重试。'):chartEmpty}
  metrics={quoteSession==='regular'||!intradayPeriod?marketFacts:[]} series={visibleSeries}
  basis={intradayPeriod?'raw':history?.basis} adjustment={marketBasis}
  onAdjustment={basis=>setBasisByMarket({key:entry.id,basis})}
  baseline={intradayPeriod?selectedSession?.baseline:history?.seriesBaseline}
  timeZone={entry.venue==='HK'?'Asia/Hong_Kong':timeZone}
  period={quotePeriod} onPeriod={setQuotePeriod} onSources={openSources}/>
 </>}
 <SecuritySourceSection rootRef={sourceSection} open={sourcesOpen||page==='综合复核'} onBack={page==='综合复核'?()=>setPage('盈利预期'):closeSources} title={page==='综合复核'?'综合复核':page==='财务报表'?'财报来源与记录':page==='财务指标'?'指标口径与来源':'资料来源'} label={page==='综合复核'?'综合复核资料':page==='财务报表'?'财报来源与记录':page==='财务指标'?'财务指标口径与来源':'证券资料来源'} backLabel={page==='综合复核'?'返回财务':'返回原位置'}>
 {page==='盈利预期'&&<EarningsReadControls value={earnings}/>}
 {['每股现金质量','财务指标'].includes(page)&&<><CashSourceControls value={sourceCash} data={current} period={period} onPeriod={setPeriod} onReload={()=>setRevision(v=>v+1)}/>{page==='每股现金质量'&&<CashHistoryComparisons epsHistory={cash.epsHistory} epsHistoryError={cash.epsHistoryError} growth={cash.growth} growthError={cash.growthError} history={cash.history} years={cashTrendYears} onYears={setCashTrendYears} error={cash.historyError}/>}<CashCapturePanel sourceImport={<AlibabaQuarterImport namespace={namespace} entry={entry} data={current} active={active&&sourcesOpen} onSaved={()=>setRevision(v=>v+1)}/>} value={cashCapture} data={current} active={active&&sourcesOpen}/><CashSnapshotSources data={current}/></>}
 {page==='财务报表'&&<><CashCapturePanel sourceImport={<AlibabaQuarterImport namespace={namespace} entry={entry} data={current} active={active&&sourcesOpen} onSaved={()=>setRevision(v=>v+1)}/>} value={cashCapture} data={current} active={active&&sourcesOpen}/><CashSnapshotSources data={current}/></>}
  {page==='盈利预期'&&<EarningsCapturePanel value={capture} data={current} active={active&&sourcesOpen}/>}
 {page==='盈利预期'&&<NasdaqForecastPreview namespace={namespace} entry={entry} active={active&&sourcesOpen} allowed={!current.loading&&current.estimateCaptureAllowed}/>}
 {page==='盈利预期'&&<EarningsSnapshotSources view={current.estimates} error={current.estimateError} loading={current.loading}/>}
  {!['财务报表','财务指标'].includes(page)&&<div className="security-overview-grid">
   <section className="security-overview-card"><h3>基本资料</h3><WorkspaceRecordFields rows={[['市场 / 币种',`${entry.venue} / ${entry.currency}`],['报价来源',sessionQuote?.source??currentQuote?.source??quote?.source??'尚未取得报价'],['走势来源',(intradayPeriod&&selectedSession?(selectedSession===fallback?history?.source:recentChart?.source):history?.source)??'尚未取得价格历史'],['财报','未知 · 暂无正式财报来源'],['个人仓位','未知 · 暂无已授权持仓来源']]}/><details><summary>证券身份与资料边界</summary><p>资料来自本机自选声明；不是交易所认证、持仓或行情。</p><p>声明 {entry.id}</p>{current.security&&<p>本机研究映射 {current.security.catalog} / {current.security.instrument}</p>}<p>公开资料无需资产解锁；私人资产继续使用独立保护。</p></details></section>
   <section className="security-overview-card"><h3>公开研究</h3>{current.loading&&<p role="status">正在核对本机资料…</p>}{current.researchError&&<p role="alert">{current.researchError}</p>}{current.research&&<><p>{index.studies.length} 项研究与分支 · {publications.length} 个正式版本</p>{!index.studies.length&&<p>尚无已保存研究；已有原文和证据仍可从研究入口查看。</p>}<ul>{index.studies.map(study=><li key={`${study.thesisId}:${study.branch}`}><strong>{study.title}</strong><small>{researchBranch(study.branch)} · {study.sourceKeys.length?'有已记录来源':'来源未提供'} · {publications.some(p=>p.fact.frozen_candidate?.thesis_id===study.thesisId&&p.fact.frozen_candidate?.branch===study.branch)?'有正式版本':'仅候选'}</small></li>)}</ul></>}<button type="button" className="security-overview-primary" onClick={()=>onResearch(entry)}>进入同证券研究</button><small>有未提交内容时先确认。</small></section>
   <section className="security-overview-card"><h3>估值与机会</h3>{current.valuationError&&<p role="alert">{current.valuationError}</p>}{current.valuation&&<><p>{valuations.length?`${valuations.length} 个已归档正式估值；适用性需审阅。`:'尚无正式估值，合理价格与空间未知。'}</p><p>{current.valuation.reports.length?`${current.valuation.reports.length} 份已保存机会观察，不是当前买卖信号。`:'尚无已保存机会观察；条件保持未知。'}</p>{current.valuation.reports.map((report,i)=><p key={report.observation?.id??i}>{names[report.status]??'状态未知'}<small>历史观察 · {utc(report.observation?.observed_ms)}</small></p>)}</>}{onOpenModule&&<div className="security-overview-actions"><button type="button" onClick={()=>onOpenModule('valuation',entry)}>查看同证券估值</button><button type="button" onClick={()=>onOpenModule('opportunities',entry)}>查看同证券机会</button></div>}<small>价格、现金或仓位资料不足时，结果保持未知。</small></section>
   <section className="security-overview-card"><h3>风险资料</h3>{publications.length?publications.map(p=><details key={p.fact.id}><summary>{p.fact.frozen_candidate?.title||'正式研究'} · 版本 {p.fact.version}</summary><p>该冻结版本的风险与失效条件；不代表当前已核验。</p>{(['risks','invalidation_conditions'] as const).map(field=><section key={field}><h4>{field==='risks'?'风险':'失效条件'}</h4>{p.fact.frozen_candidate?.[field]?.length?<ul>{p.fact.frozen_candidate[field].map((text:string,i:number)=><li key={i}>{text}</li>)}</ul>:<p>未提供</p>}</section>)}</details>):<p>{current.research?'尚无正式研究风险资料；风险状态未知。':'风险资料待读取；不能判断为低风险。'}</p>}<p>候选与反证请进入同证券研究查阅；私人资产条件独立核对。</p></section>
   <section className="security-overview-card security-overview-sources"><h3>已知来源与缺口</h3><p>以下只表示本机归档，不证明真实性、完整性或时效。</p>{current.research&&!sources.length&&<p>当前证券没有已保存原文或证据来源。</p>}{sources.map(source=><details key={source.fact.id}><summary>{source.kind==='original'?'原文':'证据'} · {source.fact.title||(source.kind==='original'?'未命名原文':'未命名证据')}</summary><p>{source.fact.source?.url||source.fact.source?.archive||source.fact.canonical_source?.url||source.fact.canonical_source?.archive||'来源未提供'}</p><p>归档时间 {utc(source.fact.collected_ms)} · 来源时间 {utc(source.fact.published_ms)}</p><p>记录 {source.fact.id} · 哈希 {source.fact.document_sha256||'未提供'}</p></details>)}<p>行情、正式财报、个人现金及仓位来源缺失时，保留未知。</p><button type="button" disabled={!active||current.loading} onClick={()=>setRevision(value=>value+1)}>重新核对本机资料</button></section>
  </div>}</SecuritySourceSection>
 </SecurityPageLayout>;
}
