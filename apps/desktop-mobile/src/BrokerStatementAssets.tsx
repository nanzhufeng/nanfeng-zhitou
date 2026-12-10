import {assetRestoreDeadline} from './assetRestoreDeadline';
import {useWorkspaceSourceReading,workspaceSourceIsVisible} from './useWorkspaceSourceReading';
import {DailyBrokerSummary} from './DailyBrokerSummary';
import type {DailyReport} from './brokerDaily';
import {validateActivitySources,type ActivitySources} from './brokerActivity';
import {ActivityBrokerSummary} from './ActivityAccountAnalysis';
import {readCurrentBrokerSource} from './brokerSourceRead';
import {BrokerAccountAnalysis,LedgerAccountAnalysis} from './AccountAnalysisWorkspace';
import {ibkrMarketAccount} from './accountMarketValuation';
import './ibkr-import-review.css';
import {WorkspaceEntryMenu,WorkspaceMenuEntry,WorkspaceMenuAction} from './WorkspaceEntryMenu';
import {ibkrQuotePositions} from './snapshotQuoteValuation';
import {useSnapshotQuotes} from './useSnapshotQuotes';
import {subscribeAssetDisplay,writeAssetDisplay} from './assetDisplayUpdates';
import {useIbkrScreenshot} from './useIbkrScreenshot';
import {IbkrScreenshotView} from './IbkrScreenshotView';
import {BrokerQuickActions} from './BrokerQuickActions';
import {assetMoney} from './assetMoney';
import {AssetDisplaySession,ReadonlyAnalysisSelection} from './AssetDisplaySession';
import {useAssetMore} from './AssetMoreContext';
import {useCallback,useContext,useEffect,useMemo,useRef,useState,useSyncExternalStore} from 'react';
import type {LedgerResponse} from './Ledger';
import {BrokerCredentialsContext} from './BrokerTokenSettings';
import {BrokerMonthSettings,type MonthRaw,type MonthView} from './BrokerMonthSettings';
import {BrokerAssetPageView} from './BrokerAssetPageView';
import {statementArchives,validateStatement,sumStatementAmounts,type StatementDisplay} from './brokerStatement';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {useMobileBack} from './mobileBack';
import {AssetLiveContext} from './AssetSourceContext';
import {useBrokerQuoteValuation} from './useBrokerQuoteValuation';
import {WorkspaceIcon} from './WorkspaceIcon';
import {valuationMoney,valuationWeight,statementQuoteSecurity} from './brokerQuoteValuation';

type Read=(operation:Record<string,unknown>)=>Promise<LedgerResponse>;
export function BrokerStatementAssets({request,onOpenLedger,onRecordTrade,benchmarkRead}:{benchmarkRead?:(id:string)=>Promise<import('./accountAnalysis').BenchmarkRaw>;request?:Read;onOpenLedger?:()=>void;onRecordTrade?:()=>void}){
 const channel=useContext(BrokerCredentialsContext),scope=channel?.scope??'';
 const surfaceActive=useContext(AssetLiveContext),[pricing,setPricing]=useState(true);
 const readRef=useRef(request);readRef.current=request;
 const channelRef=useRef(channel);channelRef.current=channel;
 type Display={scope:string;raw:MonthRaw;data:StatementDisplay};
 const cache=useContext(AssetDisplaySession),cacheKey='ibkr:'+scope;
 const selectionCache=useContext(ReadonlyAnalysisSelection)??cache;
 const remembered=cache?.get(cacheKey) as Display|undefined;
 const [state,setState]=useState<{scope:string;generation:number;view:MonthView;raws:MonthRaw[]}|null>(null),[selected,setSelected]=useState(remembered?.raw.id??''),[value,setValue]=useState<Display|null>(remembered??null),[busy,setBusy]=useState(false),[error,setError]=useState(''),[revision,setRevision]=useState(0),[masked,setMasked]=useState(false),[download,setDownload]=useState(false),[details,setDetails]=useState(false);
 const current=state?.scope===scope?state:null,targetRaw=current?.raws.find(r=>r.id===selected);
 const [dailyState,setDailyState]=useState<{scope:string;id:string;report:DailyReport}|null>(null);
 const activitySelectionKey='ibkr-analysis-source:'+scope,activityCacheKey='broker-activity-sources:'+scope;
 const [activityState,setActivityState]=useState<{scope:string;value:ActivitySources}|null>(()=>cache?.get(activityCacheKey) as {scope:string;value:ActivitySources}|undefined??null),[activitySelected,setActivitySelected]=useState(()=>{
  const saved=selectionCache?.get(activitySelectionKey);return typeof saved==='string'?saved:'';
 }),[activityError,setActivityError]=useState('');
 useEffect(()=>{setActivityError('')},[scope,revision]);
 useEffect(()=>{
  const saved=selectionCache?.get(activitySelectionKey);
  setActivitySelected(typeof saved==='string'?saved:'');
 },[selectionCache,activitySelectionKey]);
 function selectActivitySource(id:string){
  selectionCache?.set(activitySelectionKey,id);
  setActivitySelected(id);
 }
 useEffect(()=>{let live=true;const read=readRef.current;if(!read||!channelRef.current)return;void assetRestoreDeadline(read({action:'broker_activity_sources'}),Date.now()+10_000).then(reply=>{if(!live)return;const value=validateActivitySources(reply.broker_activity_sources!);const next={scope,value};cache?.set(activityCacheKey,next);setActivityState(next);setActivityError('')}).catch(()=>{if(live)setActivityError('活动账单读取失败，请重试；原件档案保留。')});return()=>{live=false}},[scope,revision,!!request,cache]);
 const activitySources=request&&activityState?.scope===scope?activityState.value:undefined;

 const display=request&&value?.scope===scope?value:null,raw=display?.raw,data=display?.data;
 useEffect(()=>{const saved=cache?.get(cacheKey) as Display|undefined;setSelected(saved?.raw.id??'');setValue(saved??null);setState(null);setError('');setDownload(false);setDetails(false)},[scope,cache]);
 useEffect(()=>{let live=true;const c=channelRef.current;if(!c?.month||!request)return;setBusy(true);setError('');
  void assetRestoreDeadline(c.month({action:'status'}),Date.now()+10_000).then(reply=>{if(!live)return;const raws=statementArchives(reply.view);writeAssetDisplay(cache,'ibkr-accounts:'+scope,[...new Set(raws.map(r=>r.account))]);setState({scope,generation:revision,view:reply.view,raws});setSelected(id=>{const old=current?.raws.find(r=>r.id===id);if(old&&current?.raws.find(r=>r.account===old.account)?.id===id)return raws.find(r=>r.account===old.account)?.id??id;return raws.some(r=>r.id===id)?id:raws.length&&new Set(raws.map(r=>r.account)).size===1?raws[0].id:''});}).catch(()=>{if(live)setError('更新暂未完成，已保留上次资产。')}).finally(()=>{if(live)setBusy(false)});return()=>{live=false};
 },[scope,revision,!!request,cache]);
 useEffect(()=>{let live=true;if(!targetRaw||!current||current.generation!==revision||!readRef.current)return;setBusy(true);setError('');
  const read=readRef.current,c=channelRef.current,expected=targetRaw;
  async function obtain(){let source=current!.view.source;
   for(let attempt=0;attempt<2;attempt++){try{const reply=await read({action:'broker_month_statement_read',raw_id:expected.id,source});const v=(reply as LedgerResponse&{broker_statement?:StatementDisplay}).broker_statement;if(!v)throw Error('BROKER_STATEMENT_MISSING');validateStatement(v,expected);return v}catch(e){if(attempt||!c?.month||!/BROKER_MONTH_SOURCE_MISMATCH/.test(String(e)))throw e;const refreshed=await c.month({action:'status'});const raws=statementArchives(refreshed.view);if(!raws.some(r=>r.id===expected.id&&r.sha256===expected.sha256&&r.account===expected.account))throw Error('BROKER_SOURCE_REMOVED');source=refreshed.view.source;}}
   throw Error('BROKER_STATEMENT_MISSING');
  }
  void assetRestoreDeadline(obtain(),Date.now()+12_000).then(v=>{if(!live)return;const next={scope,raw:expected,data:v};writeAssetDisplay(cache,cacheKey,next);setValue(next);}).catch(()=>{if(live)setError(display?'更新暂未完成，已保留上次资产。':'报表读取失败，请重试。')}).finally(()=>{if(live)setBusy(false)});return()=>{live=false};
 },[scope,targetRaw?.id,current?.view.source,current?.generation,revision,!!request,cache]);
 async function analysisRead(operation:Record<string,unknown>){
  const read=readRef.current,c=channelRef.current,expected=raw;
  if(!read)throw Error('请先解锁资产');
  if(operation.action!=='broker_account_analysis'||!expected||!c?.month)return read(operation);
  return readCurrentBrokerSource(operation,read,async()=>{const reply=await c.month!({action:'status'});return reply.view},expected,()=>channelRef.current?.scope===scope&&readRef.current===read);
 }
 function back(){setDownload(false);setRevision(v=>v+1)}
 useMobileBack(download,back,35);
 const verified=useMemo(()=>data&&raw?validateStatement(data,raw):null,[data,raw]);
 const observation=useIbkrScreenshot(scope,channel?.owner??'',raw?.account??'',request);
 const snapshot=observation.snapshot;
 const activityAccount=targetRaw?.account??raw?.account??snapshot?.account;
 const activityChoices=activitySources?.reports.filter(r=>!activityAccount||r.binding.broker_account===activityAccount)??[];
 const activityGroups=new Set(activityChoices.map(r=>JSON.stringify([r.binding.account,r.binding.broker_account,r.report.currency])));
 const dailyChoices=activitySources?.daily_sources?.filter(r=>r.measure==='TWR'&&(!activityAccount||r.broker_account===activityAccount))??[];
 const dailyGroups=new Set(dailyChoices.map(r=>JSON.stringify([r.account,r.broker_account,r.currency])));
 const prefersLocal=activitySelected.startsWith('local:');
 const readOriginal=prefersLocal?activitySelected.slice(6):activitySelected;
 const localChoice='local:'+readOriginal;
 const dailyId=readOriginal.startsWith('daily:')?readOriginal.slice(6):!readOriginal&&!raw&&!activityChoices.length&&dailyGroups.size===1?dailyChoices[0]?.id:'';
 const dailyMeta=dailyChoices.find(r=>r.id===dailyId);
 const dailyReport=dailyState?.scope===scope&&dailyState.id===dailyId?dailyState.report:null;
 useEffect(()=>{let live=true;if(!dailyMeta||!request)return;void request({action:'broker_daily_read',id:dailyMeta.id}).then(reply=>{if(!live)return;const r=reply.broker_daily_report;if(!r||r.sha256!==dailyMeta.sha256||r.account!==dailyMeta.broker_account||r.currency!==dailyMeta.currency||r.measure!=='TWR'||!r.points.length)throw Error('daily source mismatch');setDailyState({scope,id:dailyMeta.id,report:r});setActivityError('')}).catch(()=>{if(live)setActivityError('每日原件读取失败，请重试。')});return()=>{live=false}},[scope,dailyMeta?.id,revision,!!request]);
 const automaticSource=readOriginal==='';
 const activityReport=dailyMeta?undefined:activityChoices.find(r=>r.archive.id===readOriginal)??(automaticSource&&!raw&&activityGroups.size===1?activityChoices[0]:undefined);
 const preferredReports=activityChoices.filter(r=>!verified||r.report.currency===verified.nav.base_currency);
 const preferredDaily=dailyChoices.filter(r=>!verified||r.currency===verified.nav.base_currency);
 const analysisActivity=activityReport??(automaticSource&&activityGroups.size===1
  ? preferredReports.find(r=>r.binding.period===raw?.period)??preferredReports[0]
  : undefined);
 const analysisDaily=dailyMeta??(automaticSource&&!activityChoices.length&&dailyGroups.size===1?preferredDaily[0]:undefined);
 const localBroker=activityAccount??analysisDaily?.broker_account??analysisActivity?.binding.broker_account;
 const localCurrency=analysisDaily?.currency??analysisActivity?.report.currency
  ??(raw?.account===localBroker?verified?.nav.base_currency:undefined)
  ??(snapshot?.account===localBroker?snapshot?.currency:undefined);
 const subscribeHolding=useCallback((listener:()=>void)=>subscribeAssetDisplay(cache,listener),[cache]);
 const holdingAccount=localBroker;
 const readHoldingRevision=useCallback(()=>Number(cache?.get('ibkr-close:'+holdingAccount)??0),[cache,holdingAccount]);
 const holdingRevision=useSyncExternalStore(subscribeHolding,readHoldingRevision,readHoldingRevision);
 const localKey=JSON.stringify([scope,localBroker,localCurrency]);
 const [localRead,setLocalRead]=useState<{key:string;value:LedgerResponse['broker_local_analysis_summary'];error?:boolean}>();
 const localSource=request&&localRead?.key===localKey?localRead.value:undefined;
 const waitingForAnalysisSources=!!request&&!!channel&&!activitySources&&!activityError;
 const useLegacyAnalysis=!!activitySources&&!analysisDaily&&!analysisActivity&&(automaticSource||activitySelected==='flex');
 const waitingForLegacyAnalysis=useLegacyAnalysis&&!!request&&!!channel?.month&&!error&&(!current||!!targetRaw&&!raw);

 const panelPage=useWorkspaceSourceReading<'analysis'|'changes',HTMLDivElement>({active:!!request,scope:JSON.stringify([scope,activitySelected]),backPriority:40,resumeCache:cache,readerId:'ibkr'});
 const panel=panelPage.reading;
 useEffect(()=>{
  const read=readRef.current;
  if(!read||!localBroker||!localCurrency)return;
  let active=true,pending=false;
  const refresh=()=>{
   if(pending||document.visibilityState==='hidden')return;
   pending=true;
   void read({action:'broker_local_analysis_summary',account:localBroker,currency:localCurrency})
    .then(reply=>{
     const value=reply.broker_local_analysis_summary;
     if(value&&(value.broker_account!==localBroker||value.summary.query.currency!==localCurrency||
      value.summary.rows.filter(row=>row.account===value.local_account&&row.currency===localCurrency).length!==1)){
      throw Error('local broker analysis scope mismatch');
     }
     if(active)setLocalRead({key:localKey,value});
    }).catch(()=>{if(active)setLocalRead(previous=>({key:localKey,value:previous?.key===localKey?previous.value:undefined,error:true}))})
    .finally(()=>{pending=false});
  };
  refresh();
  const timer=panel==='analysis'&&prefersLocal?window.setInterval(refresh,15*60*1000):undefined;
  if(timer!==undefined){
   window.addEventListener('focus',refresh);
   window.addEventListener('nanfeng:app-resume',refresh);
   document.addEventListener('visibilitychange',refresh);
  }
  return()=>{
   active=false;
   if(timer!==undefined)window.clearInterval(timer);
   window.removeEventListener('focus',refresh);
   window.removeEventListener('nanfeng:app-resume',refresh);
   document.removeEventListener('visibilitychange',refresh);
  };
 },[localKey,localBroker,localCurrency,!!request,panel,activitySelected,revision,holdingRevision]);

 function setPanel(next:'analysis'|'changes'|null){
  if(next===null){panelPage.close();return}
  const trigger=Array.from(panelPage.root.current?.querySelectorAll<HTMLButtonElement>(`[data-action="${next}"]`)??[]).find(workspaceSourceIsVisible);
  if(trigger)panelPage.open(next,trigger);
 }
 const snapshotPositions=useMemo(()=>ibkrQuotePositions(snapshot),[snapshot]);
 const snapshotQuotes=useSnapshotQuotes(snapshotPositions,surfaceActive&&pricing&&!!snapshot&&!download);
 const nav=verified?.nav,positions=verified?.positions??[];
 const latest=!!raw&&(!current||current.raws.find(r=>r.account===raw.account)?.period===raw.period);
 const quotes=useBrokerQuoteValuation(positions,nav,surfaceActive&&pricing&&latest&&!download&&!snapshot,data?.source.unsupported_positions?.length??0);
 type PriceView={rawId:string;estimate:NonNullable<typeof quotes.estimate>};
 const [lastPrices,setLastPrices]=useState<PriceView|null>(()=>cache?.get(cacheKey+':prices') as PriceView??null);
 useEffect(()=>setLastPrices(cache?.get(cacheKey+':prices') as PriceView??null),[scope,cache]);
 useEffect(()=>{if(raw&&quotes.estimate?.complete){const next={rawId:raw.id,estimate:quotes.estimate};writeAssetDisplay(cache,cacheKey+':prices',next);setLastPrices(next)}},[raw?.id,quotes.estimate,cache]);
 const estimate=pricing&&latest?(quotes.estimate?.complete?quotes.estimate:lastPrices?.rawId===raw?.id?lastPrices?.estimate:quotes.estimate):null;
 const currentEstimate=estimate?.netAsset!=null?valuationMoney(estimate.netAsset):null;

 const shown=(v:string)=>valuationMoney(v);
 const more=useAssetMore(),moreVisible=more?.reading??details;
 const closeMore=()=>more?more.close():setDetails(false);
 useMobileBack(!more&&details,()=>setDetails(false),30);
 if(download&&channel?.month)return <section className="workspace-form-layout broker-report-settings" aria-label="更新盈透报表"><WorkspaceSectionHeading title="更新盈透报表" onBack={back} backLabel="返回盈透资产"/><BrokerMonthSettings scope={scope} owner={channel.owner} request={channel.month} readCredentials={()=>channel.request({action:'status',reference:null})} defaultOpen/></section>;
 const cash=data?.cash_available?(data.cash_balances.find(c=>c.currency==='BASE_SUMMARY')??(data.cash_balances.length===1?data.cash_balances.find(c=>c.currency===nav?.base_currency):undefined)):undefined;
 const holdings=verified&&!(data?.source.unsupported_positions?.length)&&positions.every(p=>p.currency===nav?.base_currency)?sumStatementAmounts(positions.map(p=>p.position_value)):null;
 return <div ref={panelPage.root} className="broker-asset-workspace"><WorkspaceEntryMenu enabled={!more} active={moreVisible} scope={scope} title="更多" onBack={closeMore} backLabel="返回盈透资产">
 <WorkspaceMenuEntry label="导入持仓与本金" icon="file" order={10} disabled={!raw||!request}>
 <button type="button" className="ibkr-import-pick" disabled={!raw||!request||observation.busy} onClick={observation.choose}><WorkspaceIcon name="file"/><span>选择最新持仓资料</span></button>
 {observation.candidate&&<section className="ibkr-import-review" aria-label="核对盈透资产"><h3>核对资产资料</h3><div className="ibkr-import-identity"><span>账户 ••••{observation.candidate.account.slice(-4)}</span><span>{observation.candidate.positions.length} 笔持仓</span><span>USD</span></div><WorkspaceRecordFields rows={[
  ['账户总值',masked?'••••':assetMoney(observation.candidate.account_summary?.net_asset)],
  ['证券总价值',masked?'••••':assetMoney(observation.candidate.account_summary?.securities_value??observation.candidate.securities_value)],
  [observation.candidate.account_summary?.cash_balance===undefined?'净现金':'现金',masked?'••••':assetMoney(ibkrMarketAccount(observation.candidate).summary?.cash_balance)],
  ['融资金额',masked?'••••':assetMoney(observation.candidate.account_summary?.financing)],
  ['本金',masked?'••••':assetMoney(observation.candidate.principal.amount)],
  ['杠杆倍数',masked?'••••':observation.candidate.account_summary?.leverage?assetMoney(observation.candidate.account_summary.leverage)+'×':'—'],
  ...(observation.candidate.account_summary?.day_profit!==undefined?[['今日盈亏',masked?'••••':assetMoney(observation.candidate.account_summary.day_profit)]] as [string,string][]:[]),
  ['摘要时间',[observation.candidate.account_summary?.source_date,observation.candidate.account_summary?.source_time??observation.candidate.source_time].filter(Boolean).join(' ')],
 ]}/><WorkspaceFormActions><button type="button" aria-label="保存资产资料" disabled={observation.busy} onClick={()=>void observation.save()}>保存资料</button><button type="button" className="secondary" disabled={observation.busy} onClick={observation.cancel}>返回</button></WorkspaceFormActions></section>}

 {observation.error&&<p role="alert">{observation.error}</p>}
 </WorkspaceMenuEntry>
 <WorkspaceMenuAction label={pricing?'查看报表':'查看行情'} icon="file" order={20} disabled={!verified||!latest} onOpen={()=>{setPricing(v=>!v);closeMore()}}/>
 <WorkspaceMenuEntry label="导入记录" icon="clock" order={30}>
 {(activityChoices.length>0||dailyChoices.length>0||localSource||prefersLocal)&&<label>账户分析来源<select aria-label="盈透分析来源" value={activitySelected} onChange={e=>selectActivitySource(e.target.value)}><option value="">自动选择</option>{(localSource||prefersLocal)&&<option value={localChoice}>本地账本{!localSource?' · 待核对':''}</option>}{raw&&<option value="flex">Flex报表</option>}{dailyChoices.map(r=><option key={r.id} value={'daily:'+r.id}>{r.to_date} · ••••{r.broker_account.slice(-4)} · 每日TWR v{r.version}</option>)}{activityChoices.map(r=><option key={r.archive.id} value={r.archive.id}>{r.binding.period} · ••••{r.binding.broker_account.slice(-4)} · PDF v{r.archive.version}</option>)}</select></label>}
 <label id="ibkr-import-records">历史月报<select aria-label="盈透报表" disabled={busy} value={selected} onChange={e=>{setValue(null);setSelected(e.target.value)}}><option value="">{current?.raws.length?'选择账户与月份':'暂无可用报表'}</option>{current?.raws.map(r=><option value={r.id} key={r.id}>{r.period} · ••••{r.account.slice(-4)} · v{r.version}</option>)}</select></label>
 {data&&raw&&nav&&<details aria-label="盈透报表来源"><summary>报表来源与明细</summary>{verified&&!data.cash_available&&<p>现金数据缺失，请核对报表。</p>}<WorkspaceRecordFields rows={[["来源",'IBKR Flex XML'],['账户',`••••${raw.account.slice(-4)}`],['期间',`${nav.from_date} — ${nav.to_date}`],['下载时间',new Date(raw.downloaded_ms).toLocaleString('zh-CN')],['期初净值',masked?'••••':`${shown(nav.starting.amount)} ${nav.base_currency}`]]}/><p>持仓与现金截至 {raw.period} 月末；后续交易未计入，行情可能延迟。</p>{!masked&&data.cash_balances.map(c=><p key={c.currency}>{c.currency==='BASE_SUMMARY'?nav.base_currency:c.currency}：现金 {shown(c.ending)}；已交收 {c.settled==null?'未提供':shown(c.settled)}</p>)}</details>}
 </WorkspaceMenuEntry>
 <WorkspaceMenuAction label="月报与自动更新" icon="sync" order={40} disabled={!channel?.month||busy} onOpen={()=>{closeMore();setDownload(true)}}/>
 {onOpenLedger&&<WorkspaceMenuAction label="本地账本" icon="book" order={50} onOpen={()=>{closeMore();onOpenLedger()}}/>}
 {snapshot&&<WorkspaceMenuEntry label="持仓资料来源" icon="file" order={60}>
 {snapshot&&<details><summary>最新持仓与本金来源</summary><p>用户提供的券商截图 · {snapshot.source_date??'日期未提供'} {snapshot.source_time}。本金为用户确认的期初净资产加净流入；统计区间未提供。</p><p>{snapshot.account_summary?'账户总值与持仓分别采用各自截图。':'持仓截图未提供账户总值。'}{snapshot.account_summary?.cash_balance===undefined?'当前现金只采用同日、同账户资料；旧月报余额不会填入。':'现金余额来自账户截图。'}持仓浮动盈亏不代表账户累计收益。</p></details>}
 {snapshot?.performance&&<details><summary>另一张截图的日收益与占比</summary><p>截图 {snapshot.performance.source_time} · 证券市值 {masked?'••••':assetMoney(snapshot.performance.securities_value)} USD · 持仓盈亏 {masked?'••••':assetMoney(snapshot.performance.holding_profit)} USD。与持仓截图分别保留，不合并为同一时点；原图占比的计算分母未提供。</p>{snapshot.performance.positions.map(p=><div key={p.symbol} className="broker-allocation-row"><span>{p.symbol}</span><span>当日 {masked?'••••':assetMoney(p.day_profit)} USD / {masked?'••••':p.day_percent+'%'} · 占比 {masked?'••••':p.reported_weight_percent+'%'}</span></div>)}</details>}
 </WorkspaceMenuEntry>}
{panel==='analysis'&&!prefersLocal&&analysisDaily&&activitySources?.daily_source&&<BrokerAccountAnalysis key={scope+':daily:'+analysisDaily.id} scope={scope} account={analysisDaily.broker_account} rawId={analysisDaily.id} source={activitySources.daily_source} daily={{localAccount:analysisDaily.account,endDate:analysisDaily.to_date,periods:[]}} request={request} holdingRevision={holdingRevision} benchmarkRead={benchmarkRead} resumeReading={panelPage.restored} masked={masked} onBack={()=>setPanel(null)}/>}{panel==='analysis'&&!prefersLocal&&analysisActivity&&activitySources&&<BrokerAccountAnalysis key={scope+':activity:'+analysisActivity.archive.id} scope={scope} account={analysisActivity.binding.broker_account} rawId={analysisActivity.archive.id} source={activitySources.source} activity={{localAccount:analysisActivity.binding.account,endDate:activitySources.daily_sources?.find(r=>r.account===analysisActivity.binding.account&&r.broker_account===analysisActivity.binding.broker_account&&r.currency===analysisActivity.report.currency&&r.measure==='TWR')?.to_date??new Date(Date.UTC(Number(analysisActivity.report.period.slice(0,4)),Number(analysisActivity.report.period.slice(5,7)),0)).toISOString().slice(0,10),periods:activityChoices.filter(r=>r.binding.account===analysisActivity.binding.account&&r.binding.broker_account===analysisActivity.binding.broker_account&&r.binding.period<=analysisActivity.binding.period).map(r=>r.binding.period)}} request={request} holdingRevision={holdingRevision} benchmarkRead={benchmarkRead} resumeReading={panelPage.restored} masked={masked} onBack={()=>setPanel(null)}/>}{panel==='analysis'&&!prefersLocal&&useLegacyAnalysis&&raw&&current&&<BrokerAccountAnalysis key={scope+':'+raw.id} scope={scope} account={raw.account} rawId={raw.id} source={current.view.source} request={request?analysisRead:undefined} holdingRevision={holdingRevision} benchmarkRead={benchmarkRead} resumeReading={panelPage.restored} masked={masked} onBack={()=>setPanel(null)}/>}
 {panel==='analysis'&&prefersLocal&&localSource&&<LedgerAccountAnalysis
  scope={scope+':broker-local:'+localBroker}
  account={localSource.local_account}
  accounts={[{id:localSource.local_account,label:localSource.label}]}
  ledgerSummary={localSource.summary}
  request={request}
  benchmarkRead={benchmarkRead}
  resumeReading={panelPage.restored}
  masked={masked}
  onBack={()=>setPanel(null)} holdingAccount={localSource.broker_account} holdingRevision={holdingRevision}/>}
 {panel==='analysis'&&prefersLocal&&!localSource&&<section className="broker-detail-panel">
  <WorkspaceSectionHeading title="账户分析" onBack={()=>setPanel(null)} backLabel="返回盈透账户"/>
  <p role="status">{localRead?.key!==localKey?'正在核对本地账本':localRead.error?'本地账本读取失败，请重试。':'该盈透账户尚无已核对的本地账本对应记录。'}</p>
  <WorkspaceFormActions>
   {localRead?.error&&<button type="button" onClick={()=>setRevision(value=>value+1)}>重试</button>}
   <button type="button" onClick={()=>selectActivitySource('')}>读取已归档资料</button>
  </WorkspaceFormActions>
 </section>}
{panel==='analysis'&&!prefersLocal&&!analysisDaily&&!analysisActivity&&!(useLegacyAnalysis&&raw&&current)&&<section className="broker-detail-panel" aria-busy={waitingForAnalysisSources||waitingForLegacyAnalysis}><WorkspaceSectionHeading title="账户分析" onBack={()=>setPanel(null)} backLabel="返回盈透账户"/>{waitingForAnalysisSources||waitingForLegacyAnalysis?<p role="status">正在读取分析来源</p>:activityError||error?<div className="analysis-notice" role="alert"><p>分析来源读取失败。</p><button type="button" onClick={()=>setRevision(v=>v+1)}>重试</button></div>:<p>暂无分析来源</p>}</section>}
{panel==='changes'&&<section className="broker-detail-panel workspace-form-layout"><WorkspaceSectionHeading title="资产变动" onBack={()=>setPanel(null)} backLabel="返回盈透资产"/>{activityReport?<><p>{activityReport.binding.period} · 月度账单</p><WorkspaceRecordFields rows={[["期初资产",masked?'••••':assetMoney(activityReport.report.nav.Total.opening)+' '+activityReport.report.currency],["期末资产",masked?'••••':assetMoney(activityReport.report.nav.Total.closing)+' '+activityReport.report.currency],["资产变动",masked?'••••':assetMoney(activityReport.report.nav.Total.change)+' '+activityReport.report.currency]]}/><p>资产变动含资金流，不等于投资收益。</p></>:snapshot&&pricing?<p>当前为截图持仓；请从更多导入交易和现金流水，查看账户收益。</p>:nav&&<><p>{nav.from_date} — {nav.to_date}</p><WorkspaceRecordFields rows={[["期初资产",masked?'••••':assetMoney(nav.starting.amount)+' '+nav.base_currency],["期末资产",masked?'••••':assetMoney(nav.ending.amount)+' '+nav.base_currency],["期间成交",String(data?.source.trades.length??0)],["现金流水",String(data?.source.cash_flows.length??0)]]}/></>}</section>}

<div hidden={moreVisible||!!panel}>{dailyMeta?(dailyReport?<DailyBrokerSummary report={dailyReport} masked={masked} onMask={()=>setMasked(v=>!v)} actions={<BrokerQuickActions onAnalysis={()=>setPanel('analysis')} onChanges={()=>setPanel('changes')} onTrade={onRecordTrade} onRefresh={()=>setRevision(v=>v+1)} refreshing={busy} onMore={event=>more?more.open(event.currentTarget):setDetails(true)}/>}/>:<section aria-busy="true"><p>{activityError||'正在读取每日原件…'}</p><button type="button" onClick={()=>setRevision(v=>v+1)}>重试</button></section>):activityReport&&(!snapshot||!!activitySelected)&&(!data||!!activitySelected)?<ActivityBrokerSummary source={activityReport} masked={masked} onMask={()=>setMasked(v=>!v)} actions={<BrokerQuickActions onAnalysis={()=>setPanel('analysis')} onChanges={()=>setPanel('changes')} onTrade={onRecordTrade} onRefresh={()=>setRevision(v=>v+1)} refreshing={busy} onMore={event=>more?more.open(event.currentTarget):setDetails(true)}/>}/>:snapshot&&pricing?<IbkrScreenshotView market={snapshotQuotes} reportCash={cash&&raw&&nav?{account:raw.account,currency:nav.base_currency,amount:cash.ending,date:nav.to_date.replace(/^(\d{4})(\d{2})(\d{2})$/,'$1-$2-$3')}:undefined} snapshot={snapshot} masked={masked} onMask={()=>setMasked(v=>!v)} actions={<BrokerQuickActions onAnalysis={()=>setPanel('analysis')} onChanges={()=>setPanel('changes')} onTrade={onRecordTrade} refreshLabel="刷新行情" onRefresh={()=>{observation.refresh();snapshotQuotes.refresh()}} refreshing={observation.busy||snapshotQuotes.loading} onMore={event=>more?more.open(event.currentTarget):setDetails(true)}/>}/>:!data?<section className="confirmed-asset-summary workspace-form-layout" aria-busy={busy}>{error||activityError?<p role="alert">{error||activityError}</p>:busy?<p role="status">正在打开盈透资产…</p>:<p>暂无可用月报，请从更多下载。</p>}<WorkspaceFormActions><button type="button" onClick={()=>setRevision(v=>v+1)}>重试</button><button type="button" data-action="more" onClick={event=>more?more.open(event.currentTarget):setDetails(true)}><WorkspaceIcon name="more"/><span>更多</span></button></WorkspaceFormActions></section>:<BrokerAssetPageView name="盈透" totalLabel="盈透账户" accountAssetsLabel="报表净值" holdingsLabel="证券市值" todayLabel="持仓日变动估算" rowTodayLabel="日收益" priceLabel={pricing?"参考价 / 报表成本":"报表价格 / 成本"} profitLabel="持仓浮动盈亏" total={currentEstimate??nav?.ending.amount} totalCurrency={nav?.base_currency} scopeLabel={raw?raw.period:'尚未读取报表'} currency={nav?.base_currency} currencyLabel={undefined} masked={masked} onMask={()=>setMasked(v=>!v)} sourceNavigation={null} accountAssets={nav?.ending.amount} holdings={estimate?.holdings!=null?shown(estimate.holdings):holdings} today={estimate?.priceMovement!=null?shown(estimate.priceMovement):undefined} cash={cash?.ending} cashLabel="报表期末现金"
  actions={<BrokerQuickActions onAnalysis={()=>setPanel('analysis')} onChanges={()=>setPanel('changes')} onTrade={onRecordTrade} onRefresh={()=>{setRevision(v=>v+1);quotes.refresh()}} refreshing={busy} onMore={event=>more?more.open(event.currentTarget):setDetails(true)}/>}


  rows={positions.map((p,i)=>{const e=estimate?.rows[i],priced=e?.state==='priced';return {id:p.stable_id,name:p.description??p.symbol,symbol:p.symbol,venue:statementQuoteSecurity(p)?.venue??p.listing_exchange??undefined,currency:p.currency,quantity:p.quantity,marketValue:`${priced?shown(e.marketValue!):p.position_value} ${p.currency}${pricing&&!priced?'（报表）':''}`,price:`${priced?e.quote!.price:p.mark_price} ${p.currency}`,priceDetail:priced?`${e.quote!.time} · ${e.quote!.source}`:pricing?e?.reason??'报表参考价':undefined,cost:p.cost_basis_money==null?'成本未提供':`成本 ${p.cost_basis_money} ${p.currency}`,profit:priced?(e.unrealized===undefined?'—':shown(e.unrealized)):p.unrealized_pnl??'—',today:priced&&e.priceMovement!==undefined?shown(e.priceMovement):'—',weight:priced&&estimate?.holdings?valuationWeight(e.marketValue!,estimate.holdings):'—'}})}
  status={<>{error&&<p role="alert">{error}</p>}{!busy&&!error&&!current?.raws.length&&<p>暂无月报，请从「更多」下载。</p>}{quotes.error&&<p role="status">{quotes.error}</p>}{estimate&&!estimate.complete&&pricing&&<p role="status">部分持仓缺少报价，合计保留报表值。</p>}</>}/>}</div></WorkspaceEntryMenu></div>;
}
