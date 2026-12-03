import {AlibabaQuarterImport} from './AlibabaQuarterImport';
import {NasdaqForecastPreview} from './NasdaqForecastPreview';
import {supportsSecFinancials} from './secFinancialCapture';
import {usePublicCharts,usePublicQuotes} from './usePublicMarket';
import {quoteSessionLabel} from './publicQuoteSelection';
import {chartSymbol,quoteKey} from './publicMarket';
import {PublicMarketStatus} from './PublicMarketStatus';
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
import {useMobileBack} from './mobileBack';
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
import {SecurityPageLayout} from './SecurityPageLayout';
import {StockOverviewView} from './StockOverviewView';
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
 const [quoteSession,setQuoteSession]=useState<'regular'|'pre'|'post'>('regular');
 const [quotePeriod,setQuotePeriod]=useState('1日'),[sourcesOpen,setSourcesOpen]=useState(false);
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
 useLayoutEffect(()=>{setSourcesOpen(false);setMetricSource(null);sourceReturn.current=null},[key,page]);

 useLayoutEffect(()=>{if(active){const scroller=heading.current?.closest('.investment-main');if(scroller)scroller.scrollTop=0;else heading.current?.scrollIntoView({block:'start'})}},[active,key,page]);
 const [revision,setRevision]=useState(0);
 const marketSymbol=chartSymbol(entry),quoteRange=({'1日':'1d','1月':'1mo','6月':'6mo','1年':'1y','全部':'5y','5年':'5y','日K':'kday','周K':'kweek','月K':'kmonth','5分K':'m5','15分K':'m15','30分K':'m30','60分K':'m60'} as Record<string,string>)[quotePeriod]??'1mo';
 const live=usePublicCharts([marketSymbol],quoteRange,active&&page==='概览'),quote=live.values[marketSymbol];
 const sessionFeed=usePublicCharts([marketSymbol],'1d',active&&page==='概览'&&entry.venue==='US');
 const sessionQuotes=(quoteRange==='1d'?quote:sessionFeed.values[marketSymbol])?.sessions;
 const sessionQuote=quoteSession==='regular'?undefined:sessionQuotes?.[quoteSession];
 const reference=usePublicQuotes([entry],active),currentQuote=reference.quotes[quoteKey(entry)];
 const quoteDigits=currentQuote?.time.replace(/\D/g,'')??'';
 const quoteStamp=quoteDigits.length===14?`${quoteDigits.slice(0,4)}-${quoteDigits.slice(4,6)}-${quoteDigits.slice(6,8)} ${quoteDigits.slice(8,10)}:${quoteDigits.slice(10,12)}`:currentQuote?.time;
 const currentSource=quoteSession!=='regular'?(sessionQuote?sessionQuote.source+' · '+new Date(sessionQuote.time*1000).toLocaleString('zh-CN',{timeZone:'America/New_York',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hour12:false})+' 美东':(quoteSession==='pre'?'盘前':'盘后')+'报价待更新'):currentQuote?`${currentQuote.source} · ${quoteSessionLabel(currentQuote.session)} · ${quoteStamp}${entry.venue==='US'?' 美东':''}`:quote?.source;
 const quoteLabel=(time:number)=>quotePeriod.endsWith('分K')?new Date(time*1000).toLocaleString('zh-CN',{timeZone:'Asia/Shanghai',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hour12:false}):quotePeriod==='1日'?new Date(time*1000).toLocaleTimeString('zh-CN',{timeZone:entry.venue==='US'?'America/New_York':'Asia/Shanghai',hour:'2-digit',minute:'2-digit',hour12:false}):new Date(time*1000).toLocaleDateString('zh-CN');
 const marketFacts=[['今开',currentQuote?.open??'—'],['昨收',currentQuote?.previousClose??'—'],['最高',currentQuote?.high??'—'],['最低',currentQuote?.low??'—']].map(([label,value])=>({label,value}));
 if(quote?.facts?.week52High&&quote.facts.week52Low)marketFacts.push({label:'52周区间',value:`${quote.facts.week52Low} – ${quote.facts.week52High}`});
 const current=useOrdinaryOverview(namespace,entry,active,revision);
 const capture=useEarningsCapture(namespace,entry,current,active&&page==='盈利预期'&&sourcesOpen,()=>setRevision(value=>value+1));
 const earnings=useEarningsRevision({namespace,entry,view:current.estimates,active:active&&page==='盈利预期',metric,year:earningsYear});
 const cash=useCashQuality(namespace,entry,current,active&&page==='每股现金质量',period);
 const metricCash=useCashQuality(namespace,entry,current,active&&page==='财务指标'&&sourcesOpen&&metricSource?.key===key,period,metricSource?.key===key?metricSource.selection:{query:null,kind:'annual'});
 const sourceCash=page==='财务指标'?metricCash:cash;
 const cashCapture=useCashCapture(namespace,entry,current,active&&['每股现金质量','财务报表','财务指标'].includes(page)&&sourcesOpen,()=>setRevision(value=>value+1));
 const financialPage=securityFinancialTabs.some(label=>label===page);
 const index=buildResearchStudyIndex(current.research?.facts??[]);
 const facts=current.research?.facts??[],publications=facts.filter(f=>f.kind==='publication');
 const sources=facts.filter(f=>f.kind==='original'||f.kind==='evidence');
 const valuations=current.valuation?.facts.filter(f=>f.kind==='publication')??[];
 return <SecurityPageLayout onSearch={onSearch} rootRef={heading} quoteNote={<PublicMarketStatus compact timeZone={entry.venue==='US'?'America/New_York':'Asia/Shanghai'} loading={live.loading||reference.loading} error={reference.error||live.errors[marketSymbol]} time={currentQuote?undefined:quote?.time} source={currentSource} onRefresh={()=>{live.refresh();reference.refresh()}}/>} backLabel={backLabel} name={entry.name} symbol={entry.symbol} price={quoteSession==='regular'?currentQuote?.price??quote?.price:sessionQuote?.price??'—'} change={quoteSession==='regular'?currentQuote?.change??quote?.change:sessionQuote?.change} description={`${({US:'美股',HK:'港股',CN:'A股'} as Record<string,string>)[entry.venue]??entry.venue} · ${entry.currency}`} primary={page==='AI分析'?'AI分析':financialPage?'财务':'概览'} onBack={onBack} onPrimary={label=>{if(label==='估值')onOpenModule?.('valuation',entry);else if(label==='机会')onOpenModule?.('opportunities',entry);else if(label==='研究')onResearch(entry);else if(label==='AI分析')setPage('AI分析');else setPage(label==='财务'?'盈利预期':'概览')}}>
  {page==='AI分析'&&(current.loading||!current.research)&&<p role={current.loading?'status':'alert'}>{current.loading?'正在核对当前证券的分析资料。':current.researchError}<button type="button" disabled={current.loading} onClick={()=>setRevision(value=>value+1)}>重新读取</button></p>}
  {financialPage&&<SecurityFinancialTabs page={page} onPage={setPage}/>}
  <RetainedFinancialPage key={key+':reports'} visible={page==='财务报表'}><CompanyFinancialReports namespace={namespace} entry={entry} data={current} active={active&&page==='财务报表'} onSources={openSources} onReload={()=>setRevision(value=>value+1)}/></RetainedFinancialPage>
  <RetainedFinancialPage key={key+':metrics'} visible={page==='财务指标'}><CompanyFinancialMetrics cash={cash} onSources={openSources} data={current} namespace={namespace} entry={entry} active={active&&page==='财务指标'&&!sourcesOpen}/></RetainedFinancialPage>
  {page==='AI分析'?<AiTaskRecords key={key} scope={key} ordinaryNamespace={namespace} expectedScope={current.research?.scope} active={active&&!current.loading&&!!current.research} backPriority={securityBackLayers.source} request={operation=>invoke('ordinary_research_action',{request:{namespace,security:ordinarySecurityDeclaration(entry),operation}})}/>:page==='财务报表'||page==='财务指标'?null:page==='行情'?<section className="security-indicator" aria-label="证券行情"><h2>证券行情</h2><div className="indicator-summary-grid"><div><small>最新价格</small><strong>{currentQuote?.price??'—'}</strong></div><div><small>日涨跌</small><strong>{currentQuote?.change??'—'}</strong></div><div><small>报价时间</small><strong>{quoteStamp??'未提供'}</strong></div></div>{currentQuote?<p>{currentQuote.source} · {quoteSessionLabel(currentQuote.session)}</p>:<p>当前证券尚无可核对的行情来源，请检查网络后重试。</p>}<button type="button" onClick={()=>setPage('概览')}>返回概览</button></section>:page==='盈利预期'?<EarningsExpectationsView metric={metric} onMetric={setMetric} year={earnings.year} onYear={setEarningsYear} years={earnings.years} unit={earnings.unit} asOf={earnings.asOf} currentNote={earnings.currentNote} chartMessage={earnings.chartMessage} current={earnings.current} changes={earnings.changes} series={earnings.plot?.series} range={earnings.plot?.range} historyGap={earnings.bundle?.changes.some(row=>row.outcome.status==='unavailable'&&row.outcome.detail==='history_insufficient')} onDetails={openSources} onResearch={()=>onResearch(entry)} onReminders={onReminders?trigger=>onReminders(entry,trigger):undefined}/>:page==='每股现金质量'?<CashQualityView trend={<CashHistoryView epsHistory={cash.epsHistory} epsHistoryError={cash.epsHistoryError} history={cash.history} years={cashTrendYears} metric={cashTrendMetric} error={cash.historyError}/>} values={cash.display} note={cashCapture.stage==='unknown'||cashCapture.stage==='restoring'?'有待核对的财报记录，请在数据详情继续。':cash.note} period={period} onPeriod={setPeriod} trendYears={cashTrendYears} onTrendYears={setCashTrendYears} trendMetric={cashTrendMetric} onTrendMetric={setCashTrendMetric} onDetails={openSources} onResearch={()=>onResearch(entry)} onReminders={onReminders?trigger=>onReminders(entry,trigger):undefined}/>:page==='综合复核'?null:<><StockOverviewView usMarket={entry.venue==='US'} minuteSupported={entry.venue==='CN'} session={quoteSession} onSession={setQuoteSession} sessionAvailability={{pre:!!sessionQuotes?.pre,post:!!sessionQuotes?.post}} emptyTitle={quoteSession==='regular'?'暂无价格历史':quoteSession==='pre'?'暂无盘前分时明细':'暂无盘后分时明细'} emptyDescription={quoteSession==='regular'?'正在自动读取行情，请稍后查看。':'当前来源提供报价，暂未提供对应分时明细。'} metrics={quoteSession==='regular'?marketFacts:[]} series={quoteSession==='regular'?quote?.series:undefined} range={quote?.range} labels={quote?.series.length?[{label:quoteLabel(quote.series[0].time),x:0},{label:quoteLabel(quote.series.at(-1)!.time),x:1}]:undefined} period={quotePeriod} onPeriod={value=>{setQuotePeriod(value);setQuoteSession('regular')}} onSources={openSources}/>
 </>}
 <SecuritySourceSection rootRef={sourceSection} open={sourcesOpen||page==='综合复核'} onBack={page==='综合复核'?()=>setPage('盈利预期'):closeSources} title={page==='综合复核'?'综合复核':page==='财务报表'?'财报来源与记录':page==='财务指标'?'指标口径与来源':'资料来源'} label={page==='综合复核'?'综合复核资料':page==='财务报表'?'财报来源与记录':page==='财务指标'?'财务指标口径与来源':'证券资料来源'} backLabel={page==='综合复核'?'返回财务':'返回原位置'}>
 {page==='盈利预期'&&<EarningsReadControls value={earnings}/>}
 {['每股现金质量','财务指标'].includes(page)&&<><CashSourceControls value={sourceCash} data={current} period={period} onPeriod={setPeriod} onReload={()=>setRevision(v=>v+1)}/>{page==='每股现金质量'&&<CashHistoryComparisons epsHistory={cash.epsHistory} epsHistoryError={cash.epsHistoryError} growth={cash.growth} growthError={cash.growthError} history={cash.history} years={cashTrendYears} onYears={setCashTrendYears} error={cash.historyError}/>}<CashCapturePanel sourceImport={<AlibabaQuarterImport namespace={namespace} entry={entry} data={current} active={active&&sourcesOpen} onSaved={()=>setRevision(v=>v+1)}/>} value={cashCapture} data={current} active={active&&sourcesOpen}/><CashSnapshotSources data={current}/></>}
 {page==='财务报表'&&<><CashCapturePanel sourceImport={<AlibabaQuarterImport namespace={namespace} entry={entry} data={current} active={active&&sourcesOpen} onSaved={()=>setRevision(v=>v+1)}/>} value={cashCapture} data={current} active={active&&sourcesOpen}/><CashSnapshotSources data={current}/></>}
  {page==='盈利预期'&&<EarningsCapturePanel value={capture} data={current} active={active&&sourcesOpen}/>}
 {page==='盈利预期'&&<NasdaqForecastPreview namespace={namespace} entry={entry} active={active&&sourcesOpen} allowed={!current.loading&&current.estimateCaptureAllowed}/>}
 {page==='盈利预期'&&<EarningsSnapshotSources view={current.estimates} error={current.estimateError} loading={current.loading}/>}
  {!['财务报表','财务指标'].includes(page)&&<div className="security-overview-grid">
   <section className="security-overview-card"><h3>基本资料</h3><WorkspaceRecordFields rows={[['市场 / 币种',`${entry.venue} / ${entry.currency}`],['行情',quote?`${quote.source} · ${new Date(quote.time*1000).toLocaleString('zh-CN')}`:'尚未取得报价'],['财报','未知 · 暂无正式财报来源'],['个人仓位','未知 · 暂无已授权持仓来源']]}/><details><summary>证券身份与资料边界</summary><p>资料来自本机自选声明；不是交易所认证、持仓或行情。</p><p>声明 {entry.id}</p>{current.security&&<p>本机研究映射 {current.security.catalog} / {current.security.instrument}</p>}<p>公开资料无需资产解锁；私人资产继续使用独立保护。</p></details></section>
   <section className="security-overview-card"><h3>公开研究</h3>{current.loading&&<p role="status">正在核对本机资料…</p>}{current.researchError&&<p role="alert">{current.researchError}</p>}{current.research&&<><p>{index.studies.length} 项研究与分支 · {publications.length} 个正式版本</p>{!index.studies.length&&<p>尚无已保存研究；已有原文和证据仍可从研究入口查看。</p>}<ul>{index.studies.map(study=><li key={`${study.thesisId}:${study.branch}`}><strong>{study.title}</strong><small>{researchBranch(study.branch)} · {study.sourceKeys.length?'有已记录来源':'来源未提供'} · {publications.some(p=>p.fact.frozen_candidate?.thesis_id===study.thesisId&&p.fact.frozen_candidate?.branch===study.branch)?'有正式版本':'仅候选'}</small></li>)}</ul></>}<button type="button" className="security-overview-primary" onClick={()=>onResearch(entry)}>进入同证券研究</button><small>有未提交内容时先确认。</small></section>
   <section className="security-overview-card"><h3>估值与机会</h3>{current.valuationError&&<p role="alert">{current.valuationError}</p>}{current.valuation&&<><p>{valuations.length?`${valuations.length} 个已归档正式估值；适用性需审阅。`:'尚无正式估值，合理价格与空间未知。'}</p><p>{current.valuation.reports.length?`${current.valuation.reports.length} 份已保存机会观察，不是当前买卖信号。`:'尚无已保存机会观察；条件保持未知。'}</p>{current.valuation.reports.map((report,i)=><p key={report.observation?.id??i}>{names[report.status]??'状态未知'}<small>历史观察 · {utc(report.observation?.observed_ms)}</small></p>)}</>}{onOpenModule&&<div className="security-overview-actions"><button type="button" onClick={()=>onOpenModule('valuation',entry)}>查看同证券估值</button><button type="button" onClick={()=>onOpenModule('opportunities',entry)}>查看同证券机会</button></div>}<small>价格、现金或仓位资料不足时，结果保持未知。</small></section>
   <section className="security-overview-card"><h3>风险资料</h3>{publications.length?publications.map(p=><details key={p.fact.id}><summary>{p.fact.frozen_candidate?.title||'正式研究'} · 版本 {p.fact.version}</summary><p>该冻结版本的风险与失效条件；不代表当前已核验。</p>{(['risks','invalidation_conditions'] as const).map(field=><section key={field}><h4>{field==='risks'?'风险':'失效条件'}</h4>{p.fact.frozen_candidate?.[field]?.length?<ul>{p.fact.frozen_candidate[field].map((text:string,i:number)=><li key={i}>{text}</li>)}</ul>:<p>未提供</p>}</section>)}</details>):<p>{current.research?'尚无正式研究风险资料；风险状态未知。':'风险资料待读取；不能判断为低风险。'}</p>}<p>候选与反证请进入同证券研究查阅；私人资产条件独立核对。</p></section>
   <section className="security-overview-card security-overview-sources"><h3>已知来源与缺口</h3><p>以下只表示本机归档，不证明真实性、完整性或时效。</p>{current.research&&!sources.length&&<p>当前证券没有已保存原文或证据来源。</p>}{sources.map(source=><details key={source.fact.id}><summary>{source.kind==='original'?'原文':'证据'} · {source.fact.title||(source.kind==='original'?'未命名原文':'未命名证据')}</summary><p>{source.fact.source?.url||source.fact.source?.archive||source.fact.canonical_source?.url||source.fact.canonical_source?.archive||'来源未提供'}</p><p>归档时间 {utc(source.fact.collected_ms)} · 来源时间 {utc(source.fact.published_ms)}</p><p>记录 {source.fact.id} · 哈希 {source.fact.document_sha256||'未提供'}</p></details>)}<p>行情、正式财报、个人现金及仓位来源缺失时，保留未知。</p><button type="button" disabled={!active||current.loading} onClick={()=>setRevision(value=>value+1)}>重新核对本机资料</button></section>
  </div>}</SecuritySourceSection>
 </SecurityPageLayout>;
}
