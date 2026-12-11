import {accountBenchmarks} from './accountAnalysis';
import {workspaceSourceIsVisible} from './useWorkspaceSourceReading';
import {FlexSecurityHistory,FlexAccountHistory} from './FlexSecurityHistory';
import {validateFlexDailySources,type FlexDailySources} from './brokerFlexDaily';
import {ActivityInstrumentDetails} from './ActivityInstrumentDetails';
import {ActivitySourceHistory} from './ActivitySourceHistory';
import {brokerChineseName} from './brokerHoldingIdentity';
import {SecurityDisplayName,securityShortName} from './SecurityDisplayName';
import {accountAnalysisShare} from './accountAnalysisShare';
import {AccountShareScreen} from './AccountShareScreen';
import {eastmoneyAnalysis,type EastmoneyAnalysis} from './eastmoneyAnalysis';
import type {EastmoneyRecord} from './eastmoneySnapshot';
import {analysisCurrency,analysisCategory,analysisIdentityDetail} from './analysisLabels';
import {AnalysisDisclosure} from './AnalysisDisclosure';
import {AnalysisMoney} from './AnalysisMoney';
import type {LedgerSecurityReport} from './LedgerSecurityAnalysisPanel';
import {AccountRiskPanel,type RiskReference,type RiskReferenceDraft} from './AccountRiskPanel';
import {AccountAllocationView} from './AccountAllocationView';
import {useContext,useEffect,useLayoutEffect,useMemo,useRef,useState,type ReactNode} from 'react';
import type {LedgerResponse} from './Ledger';
import type {CurrencyReport} from './CurrencySummaryPanel';
import {AssetDisplaySession,ReadonlyAnalysisSelection} from './AssetDisplaySession';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceIcon} from './WorkspaceIcon';
import {assetMoney} from './assetMoney';
import {sumStatementAmounts} from './brokerStatement';
import {useMobileBack} from './mobileBack';
import {profitComparisonCurrency,reportingProfitAmount,compareAnalysisDecimal,analysisDateRange,analysisPeriodChoices,profitRows,type BrokerAnalysis,type FundAnalysis,type ProfitFilter,type SecurityProfit} from './accountAnalysis';
import './account-analysis.css';
import {AccountPerformancePanel} from './AccountPerformancePanel';
import {assetRestoreDeadline} from './assetRestoreDeadline';
import {AccountReturnCalendar,DEFAULT_CALENDAR_GRANULARITY,type CalendarReading} from './AccountReturnCalendar';
import type {CalendarCell,CalendarContribution} from './accountAnalysis';
import {publicMarketRequest} from './publicMarket';
import {validHoldingDays,type HoldingDay} from './brokerHoldingDays';
import {type BenchmarkRaw,type ChartReading} from './accountAnalysis';

type LoadedAnalysis={benchmarkKey:string|null;benchmarkInput:BenchmarkRaw[];archiveContinued:boolean;value:BrokerAnalysis|FundAnalysis|LedgerSecurityReport};
type AnalysisReads={results:Map<string,LoadedAnalysis>;pending:Map<string,Promise<LedgerResponse|undefined>>;brokerTail?:{key:string;date:string|null}};
type Read=(r:Record<string,unknown>)=>Promise<LedgerResponse|undefined>;
type Reading={riskReference?:RiskReference;riskReferenceDraft?:RiskReferenceDraft;tab:string;period:string;from:string;to:string;filter:ProfitFilter;selected:string;scroll:number;scrollByTab?:Record<string,number>;hidden?:boolean;returnMethod?:string;chartMetric?:string;benchmarks?:string[];chartReading?:ChartReading;calendar?:CalendarReading;calendarReturn?:boolean;calendarOrigin?:Pick<Reading,'period'|'from'|'to'|'scroll'|'scrollByTab'|'calendar'>};
const initial=():Reading=>({tab:'收益情况',period:'全部',from:'',to:'',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0});
type ActivityScope={localAccount:string;endDate:string;periods:string[]};
type AnalysisProps={daily?:ActivityScope;activity?:ActivityScope;scope:string;account:string;rawId?:string;source?:string;request?:Read;holdingAccount?:string;holdingRevision?:number;masked:boolean;onBack:()=>void;kind?:'broker'|'fund'|'ledger'|'eastmoney';eastmoneyRecord?:EastmoneyRecord;onOpenLedger?:()=>void;accounts?:{id:string;label:string}[];histories?:Record<string,import('./fundSnapshot').FundNavHistory>;ledgerSummary?:CurrencyReport;initialTab?:string;resumeReading?:boolean;benchmarkRead?:(id:string)=>Promise<BenchmarkRaw>};
export function BrokerAccountAnalysis(props:AnalysisProps){return <AccountAnalysisWorkspace key={props.scope+":"+props.account+(props.activity?":activity:"+props.activity.localAccount:props.daily?":daily:"+props.daily.localAccount:"")} {...props} kind="broker"/>}
export function FundAccountAnalysis(props:AnalysisProps){return <FundChannelAnalysis key={props.scope+":"+props.account} {...props}/>}
function FundChannelAnalysis(props:AnalysisProps){
 const cache=useContext(AssetDisplaySession),base='analysis:fund:'+props.scope+':'+props.account;
 const [entry,setEntry]=useState<{tab?:string;hidden?:boolean;sharing?:boolean}>({});
 const [selectedChannel,setSelectedChannel]=useState(()=>{
  const selected=cache?.get(base+':selectedChannel');
  const legacy=cache?.get(base+':reading') as Reading|undefined;
  return typeof selected==='string'?selected:legacy?.filter.category.startsWith('channel:')?legacy.filter.category.slice(8):'';
 });
 const channel=(props.accounts??[]).some(a=>a.id===selectedChannel)?selectedChannel:'';
 useEffect(()=>{cache?.set(base+':selectedChannel',channel)},[cache,base,channel]);
 return <AccountAnalysisWorkspace key={channel} {...props} initialTab={entry.tab??props.initialTab} initialHidden={entry.hidden} initialSharing={entry.sharing} resumeReading={entry.tab!==undefined||props.resumeReading} kind="fund" fundChannel={channel} onFundChannel={(next,tab,hidden,sharing)=>{setEntry({tab,hidden,sharing});setSelectedChannel(next)}}/>;
}
export function LedgerAccountAnalysis(props:AnalysisProps){return <AccountAnalysisWorkspace key={props.scope+':'+props.account} {...props} kind="ledger"/>}
export function EastmoneyAccountAnalysis(props:AnalysisProps&{eastmoneyRecord:EastmoneyRecord}){return <AccountAnalysisWorkspace key={props.scope+':eastmoney'} {...props} kind="eastmoney"/>}
function AccountAnalysisWorkspace({scope,account,activity,daily,rawId='',source='',request,holdingAccount=account,holdingRevision,masked:parentMasked,onBack,kind='broker',accounts=[],histories={},ledgerSummary,initialTab,benchmarkRead,eastmoneyRecord,onOpenLedger,fundChannel='',onFundChannel,initialHidden,initialSharing=false,resumeReading=false}:AnalysisProps&{fundChannel?:string;initialHidden?:boolean;initialSharing?:boolean;onFundChannel?:(channel:string,tab:string,hidden:boolean,sharing:boolean)=>void}){
 const [classificationDirty,setClassificationDirty]=useState(false);
 const eastmoney=kind==='eastmoney',fund=kind==='fund',ledger=kind==='ledger',profitTab=fund?'基金盈亏':'个股盈亏';
 const cache=useContext(AssetDisplaySession),baseCacheKey='analysis:'+kind+':'+scope+':'+account+(activity?':activity:'+activity.localAccount:daily?':daily:'+daily.localAccount:''),cacheKey=baseCacheKey+(fund?':channel:'+JSON.stringify(fundChannel):'');
 const flexSelectionCache=useContext(ReadonlyAnalysisSelection)??cache;
 const flexKey=JSON.stringify([scope,account,daily?.localAccount,rawId,source]);
 const flexMetadataKey='analysis-flex-sources:'+flexKey;
 const [flexRetry,setFlexRetry]=useState(0);
 const flexLoadKey=JSON.stringify([flexKey,flexRetry]);
 const cachedFlex=()=>{const saved=flexSelectionCache?.get('flex:'+flexKey);return typeof saved==='string'?saved:''};
 const [flexList,setFlexList]=useState<{key:string;value:FlexDailySources|null}|null>(null),[flexChoice,setFlexChoice]=useState<{key:string;id:string}|null>(()=>({key:flexKey,id:cachedFlex()}));
 const flexSources=flexList?.key===flexLoadKey?flexList.value:cache?.get(flexMetadataKey) as FlexDailySources|undefined;
 const flexId=flexChoice?.key===flexKey?flexChoice.id:cachedFlex();
 const flexOptions=flexSources?.records.filter(r=>r.account===daily?.localAccount&&r.broker_account===account)??[];
 const flexSelected=flexOptions.find(r=>r.id===flexId);
 const flexBlocked=!!daily&&!!flexId&&!flexSelected;
 const flexIssue=flexList?.key===flexLoadKey&&!flexSources?'资产来源读取失败，请重试。':flexSources&&flexId&&!flexSelected?'所选资产来源不可用，请重试或重新选择。':'';
 useEffect(()=>{setFlexChoice({key:flexKey,id:cachedFlex()})},[flexKey,flexSelectionCache]);
 const [refreshedSummary,setRefreshedSummary]=useState<{origin:string;value:CurrencyReport}|null>(()=>fund?cache?.get(baseCacheKey+':refreshedSummary') as {origin:string;value:CurrencyReport}??null:null);
 const activeSummary=refreshedSummary&&refreshedSummary.origin===ledgerSummary?.fingerprint?refreshedSummary.value:ledgerSummary;
 const sourceOrigin=useRef(ledgerSummary?.fingerprint);sourceOrigin.current=ledgerSummary?.fingerprint;
 const [reading,setReading]=useState<Reading>(()=>{
  const saved=cache?.get(cacheKey+':reading') as Reading|undefined;
  const legacy=fund?cache?.get(baseCacheKey+':reading') as Reading|undefined:undefined;
  const legacyChannel=legacy?.filter.category.startsWith('channel:')?legacy.filter.category.slice(8):'';
  const defaults=initial();
  const restored=saved??(legacy&&legacyChannel===fundChannel?{...legacy,filter:{...legacy.filter,category:''}}:null);
  const entryTab=initialTab??defaults.tab;
  const calendar=restored?.calendarOrigin?.calendar??restored?.calendar;
  const entryCalendar=calendar?.granularity && calendar.granularity!==DEFAULT_CALENDAR_GRANULARITY
   ?{...calendar,granularity:DEFAULT_CALENDAR_GRANULARITY,selected:undefined}
   :calendar;
  const entry=resumeReading&&restored
   ?restored
   :{...(restored??defaults),...restored?.calendarOrigin,tab:entryTab,calendar:entryCalendar,selected:'',calendarReturn:false,calendarOrigin:undefined};
  return {...entry,...(initialHidden===undefined?{}:{hidden:initialHidden})};
 });
 const resultCacheKey=cacheKey+':result';
 const reads=useMemo(()=>{
  const existing=cache?.get(resultCacheKey) as AnalysisReads|undefined;
  if(existing)return existing;
  const entry:AnalysisReads={results:new Map(),pending:new Map()};
  cache?.set(resultCacheKey,entry);
  return entry;
 },[cache,resultCacheKey]);
 const [,publishResult]=useState(0);
 const [message,setMessage]=useState(''),[revision,setRevision]=useState(0),[localRevision,setLocalRevision]=useState(0);
 useEffect(()=>{
  if(!request||(!daily&&!activity))return;
  let refreshedAt=-Infinity;
  const refresh=()=>{
   if(document.visibilityState==='hidden'||performance.now()-refreshedAt<500)return;
   refreshedAt=performance.now();
   setLocalRevision(value=>value+1);
   if(daily)setFlexRetry(value=>value+1);
  };
  window.addEventListener('focus',refresh);
  window.addEventListener('nanfeng:app-resume',refresh);
  document.addEventListener('visibilitychange',refresh);
  const timer=window.setInterval(refresh,15*60*1000);
  return()=>{
   window.clearInterval(timer);
   window.removeEventListener('focus',refresh);
   window.removeEventListener('nanfeng:app-resume',refresh);
   document.removeEventListener('visibilitychange',refresh);
  };
 },[cacheKey,!!request,!!daily,!!activity]);
 const [holdingRows,setHoldingRows]=useState<{scope:string;account:string;days:HoldingDay[]}>();
 useEffect(()=>{
  if(holdingRevision===undefined||!request)return;
  let active=true;
  void request({action:'broker_holding_days',account:holdingAccount}).then(reply=>{
   if(active&&validHoldingDays(reply?.broker_holding_days,holdingAccount)){
    setHoldingRows({scope,account:holdingAccount,days:reply.broker_holding_days});
   }
  }).catch(()=>{ /* Keep the last confirmed observation for this scope. */ });
  return()=>{active=false};
 },[scope,holdingAccount,!!request,holdingRevision,localRevision]);
 const holdingDays=request&&holdingRows?.scope===scope&&holdingRows.account===holdingAccount?holdingRows.days:undefined;
 const [failure,setFailure]=useState<{key:string;kind:'archive'|'scope'|'read'}>();
 useEffect(()=>{if(!classificationDirty)setMessage(m=>m==='请先完成或清空分类草稿。'?'':m)},[classificationDirty]);
 const [benchmarkRaw,setBenchmarkRaw]=useState<{key:string;values:BenchmarkRaw[];issues:Record<string,string>;receiptRevision:number}>({key:'',values:[],issues:{},receiptRevision:0});
 const selectedBenchmarks=[reading.benchmarks?.find(id=>accountBenchmarks.some(b=>b.id===id))??'sp500'];
 const previousReport=[...reads.results.values()].at(-1);
 const benchmarkCurrency=previousReport?.value&&'performance' in previousReport.value?previousReport.value.performance?.currency:undefined;
 const needsFx=benchmarkCurrency==='USD'&&selectedBenchmarks.some(id=>['csi300','sse'].includes(id))||benchmarkCurrency==='CNY'&&selectedBenchmarks.some(id=>['sp500','ndx'].includes(id));
 const benchmarkKey=JSON.stringify([cacheKey,selectedBenchmarks,needsFx]);
 const currentBenchmarks=benchmarkRaw.key===benchmarkKey?benchmarkRaw.values:[];
 // A failed benchmark fetch leaves the same empty input. Do not restart or
 // cancel the in-flight private read just to publish the benchmark error.
 const benchmarkStamp=benchmarkRaw.key===benchmarkKey&&currentBenchmarks.length>0?benchmarkRaw.receiptRevision:0;
 useEffect(()=>{let active=true;if(eastmoney||!request||parentMasked||reading.hidden||reading.tab!=='收益情况'&&reading.tab!=='资产情况')return;void Promise.all([...selectedBenchmarks,...(needsFx?['fx_usdcny']:[])].map(async id=>{try{const raw=benchmarkRead?await benchmarkRead(id):await publicMarketRequest(id==='fx_usdcny'?{action:'benchmarkFx',symbol:'USDCNY'}:{action:'benchmarkHistory',symbol:id}).then(value=>({id,body:value.body,fetched_ms:value.fetchedMs}));return {raw}}catch{return {id,issue:'指数历史读取失败，请重试。'}}})).then(results=>{if(active){const values=results.flatMap(r=>r.raw?[r.raw]:[]);setBenchmarkRaw(previous=>{const same=previous.key===benchmarkKey&&previous.values.length===values.length&&values.every((v,i)=>v.id===previous.values[i].id&&v.fetched_ms===previous.values[i].fetched_ms&&v.body===previous.values[i].body);return {key:benchmarkKey,values,issues:Object.fromEntries(results.filter(r=>r.issue).map(r=>[r.id!,r.issue!])),receiptRevision:previous.receiptRevision+(same?0:1)}})}});return()=>{active=false}},[benchmarkKey,reading.tab,fund,!!request,parentMasked,reading.hidden,revision]);
 const [sharing,setSharing]=useState(initialSharing);
 const shareScroll=useRef<{node:HTMLElement;top:number}|null>(null);
 const root=useRef<HTMLElement>(null),readRef=useRef(request);readRef.current=request;
 // Match storage/account_analysis/valuation_time.rs: legacy frozen reports retain UTC days.
 const loadedPeriods=previousReport?.value&&'periods' in previousReport.value?previousReport.value.periods:[];
 const end=rawId&&loadedPeriods.find(period=>period.raw_id===rawId)?.nav?.to_date;
 const fundEnd=Object.values(histories).map(h=>h.points.at(-1)?.date??'').sort().at(-1);
 const brokerSourceDate=daily?.endDate??activity?.endDate;
 const brokerKey=JSON.stringify([rawId,source,flexId]);
 const brokerTail=reads.brokerTail;
 const brokerDate=brokerTail?.key===brokerKey&&brokerTail.date&&brokerSourceDate&&brokerTail.date>brokerSourceDate
  ?brokerTail.date:brokerSourceDate;
 const endDate=brokerDate??(activeSummary?new Date(activeSummary.query.at_ms+(['fund_session_instant_v5','trade_session_instant_v6'].includes(activeSummary.query.valuation_policy??'')?(activeSummary.query.market_offset??0)*60000:0)).toISOString().slice(0,10):fund&&fundEnd?fundEnd:end?`${end.slice(0,4)}-${end.slice(4,6)}-${end.slice(6)}`:new Date().toISOString().slice(0,10));
 const periodChoices=analysisPeriodChoices(reading.tab==='收益情况',reading.period);
 const range=reading.period==='自定义'?{from_date:reading.from||null,to_date:reading.to||null}:analysisDateRange(reading.period,endDate);
 const followsBrokerTail=!!brokerSourceDate&&reading.period!=='自定义'&&reading.period!=='上月';
 const queryTo=followsBrokerTail?null:range.to_date;
 const selectedAccounts=fund&&fundChannel?[fundChannel]:accounts.map(a=>a.id).sort();
 const fundScope=activeSummary?.fund_portfolio?.scope;
 // Rust includes securities from the explicitly confirmed cash accounts only
 // when every fund channel in the original scope is selected.
 const includesScopeSecurities=!!fundScope?.groups.length&&fundScope.groups.every(g=>selectedAccounts.includes(g.account));
 const historyStamp=Object.values(histories).map(h=>[h.code,h.fetchedMs,h.points.length,h.points.at(-1)?.date]);
 const readKey=JSON.stringify([scope,account,activity?.localAccount,daily?.localAccount,rawId,source,flexId,flexBlocked,flexSelected?flexSources?.source:undefined,range.from_date,queryTo,fund||ledger?selectedAccounts:null,fund?historyStamp:null,activeSummary?.fingerprint,reading.riskReference]);
 // A result belongs to its exact selected public sources and private scope.
 const exact=reads.results.get(readKey);
 const attemptKey=JSON.stringify([readKey,revision,localRevision]);
 const failureKind=failure?.key===attemptKey?failure.kind:undefined;
 const archiveFailed=failureKind==='archive';
 const archiveIncomplete=!!(exact&&'archive_pending' in exact.value&&exact.value.archive_pending);
 const archivePending=archiveIncomplete&&!archiveFailed;
 const archiveContinued=archivePending||exact?.archiveContinued===true;
 const attachBenchmarks=!!exact&&!archivePending&&benchmarkStamp!==0;
 const resultKey=JSON.stringify(attachBenchmarks?[readKey,archiveContinued,benchmarkKey,benchmarkStamp,archiveFailed]:[readKey,archiveContinued,archiveFailed]);
 const benchmarkInput=attachBenchmarks?currentBenchmarks:[];
 const hasCurrentBenchmarks=exact?.benchmarkKey===benchmarkKey&&(!attachBenchmarks||(
  exact.benchmarkInput.length===benchmarkInput.length&&exact.benchmarkInput.every((raw,i)=>{
   const current=benchmarkInput[i];return raw.id===current.id&&raw.fetched_ms===current.fetched_ms&&raw.body===current.body;
  })
 ));
 const sourceValue=request&&eastmoney&&eastmoneyRecord?eastmoneyAnalysis(eastmoneyRecord):request&&!flexBlocked&&failureKind!=='scope'?exact?.value??null:null;
 const canRead=!!request&&!eastmoney&&!flexBlocked&&(fund||ledger&&!!activeSummary||!ledger&&!!rawId&&!!source);
 const checkingFlex=!!request&&flexBlocked&&!flexIssue;
 const loadingFirstResult=checkingFlex||canRead&&!sourceValue&&!message&&!failureKind;
 const readIssue=archiveFailed?'收益额与本金历史暂未补齐，请重试。'
  :failureKind==='scope'?'账户分析读取失败，资料范围需要重新核对。'
  :failureKind==='read'?(exact?'暂未更新，已保留此范围上次的结果。':'账户分析读取失败，请重试。'):'';
 const readFlexMetadata=!!daily&&(!!flexId||!!sourceValue||!!message);
 useEffect(()=>{
  if(!readFlexMetadata||!request)return;
  let live=true;
  void assetRestoreDeadline(Promise.resolve().then(()=>request({action:'broker_flex_daily_sources'})),Date.now()+12_000).then(reply=>{
   const value=validateFlexDailySources(reply?.broker_flex_daily_sources);
   if(live){cache?.set(flexMetadataKey,value);setFlexList({key:flexLoadKey,value})}
  }).catch(()=>{if(live)setFlexList({key:flexLoadKey,value:null})});
  return()=>{live=false};
 },[flexLoadKey,readFlexMetadata,!!request,cache]);
 // Known publisher names are presentation metadata; IDs and financial results remain source-owned.
 function sourceTickerCollision(row:SecurityProfit){return (row.profit_basis==='reported_mtm'||!!row.flex_history)&&sourceValue?.rows.some(other=>other.symbol===row.symbol&&other.conid!==row.conid)}
 const namedRows=sourceValue?.rows.map(row=>{
  const history=row.category==='FUND'?histories[row.symbol]:undefined;
  const activityInstrument=row.activity_instruments?.at(-1);
  const description=row.flex_history?.contracts.at(-1)?.description??activityInstrument?.description;
  let name=row.name;
  if(sourceTickerCollision(row))name=description??name;
  else if(history?.code===row.symbol&&history.name.trim()&&name===row.symbol)name=history.name;
  else if(row.category==='ETF'&&(!name.trim()||name===row.symbol))name=description?.trim()||row.symbol;
  else if(['STK','ADR','SECURITY'].includes(row.category))name=brokerChineseName({...row,venue:activityInstrument?.listing_exchange??undefined});
  return name!==row.name?{...row,name}:row;
 });
 const channelLabels=new Map([...accounts.map(a=>[a.id,a.label] as const),...(sourceValue?.rows.flatMap(row=>row.account&&row.channel?[[row.account,row.channel] as const]:[])??[])]);
 const knownNames=new Map(namedRows?.filter((row,index)=>row.name!==sourceValue?.rows[index].name).map(row=>[row.conid,row.name]));
 const value=sourceValue&&namedRows?{...sourceValue,rows:namedRows,
  ...(!eastmoney&&!hasCurrentBenchmarks&&(attachBenchmarks||exact?.benchmarkKey!=null)?{...('risk' in sourceValue?{risk:null}:{}),benchmarks:[]}:{}),
  ...('calendar' in sourceValue&&sourceValue.calendar?{calendar:{...sourceValue.calendar,...Object.fromEntries((['days','weeks','months','years','stage'] as const).map(key=>[key,sourceValue.calendar![key].map(cell=>({...cell,contributions:cell.contributions.map(row=>({...row,name:knownNames.get(row.id)??row.name}))}))]))}}:{}),
  ...('allocation' in sourceValue&&sourceValue.allocation?{allocation:{...sourceValue.allocation,dimensions:{...sourceValue.allocation.dimensions,...(sourceValue.allocation.dimensions.channel?{channel:sourceValue.allocation.dimensions.channel.map(row=>({...row,name:channelLabels.get(row.name)??row.name}))}:{})},entries:sourceValue.allocation.entries.map(row=>({...row,name:knownNames.get(row.id)??row.name}))}}:{})}:null;
 const periods=value&&'periods' in value?value.periods:[];
 useEffect(()=>{cache?.set(cacheKey+':reading',reading)},[cacheKey,cache,reading]);
 useLayoutEffect(()=>{const nav=root.current?.querySelector<HTMLElement>('.analysis-time-strip nav'),active=nav?.querySelector<HTMLElement>('[aria-pressed=true]');if(nav&&active)nav.scrollLeft=active.offsetLeft-nav.offsetLeft-(nav.clientWidth-active.offsetWidth)/2},[reading.tab,reading.period]);
 useLayoutEffect(()=>{const scroller=root.current?.closest<HTMLElement>('.asset-visual-page')??root.current?.closest<HTMLElement>('.investment-main');if(!scroller||!value)return;scroller.scrollTop=reading.selected?0:(reading.scrollByTab?.[reading.tab]??reading.scroll);const save=()=>{if(!reading.selected)setReading(s=>({...s,scroll:scroller.scrollTop,scrollByTab:{...s.scrollByTab,[reading.tab]:scroller.scrollTop}}))};scroller.addEventListener('scroll',save,{passive:true});return()=>scroller.removeEventListener('scroll',save)},[cacheKey,reading.tab,reading.selected,!!value]);
 useEffect(()=>{
  let active=true;setMessage('');const read=readRef.current;if(!read||!canRead)return;
  if(failureKind==='scope'||archiveFailed&&!attachBenchmarks)return;
  const deferArchive=!exact||archiveFailed;
  let invalidScope=false;
  let pending=!attachBenchmarks?reads.pending.get(resultKey):undefined;
  if(!pending){
   const common={benchmark_histories:benchmarkInput,risk_reference:reading.riskReference??null,...range,to_date:queryTo};
   const operation=daily&&flexSelected&&flexSources?{action:'broker_flex_daily_analysis',id:flexSelected.id,source:flexSources.source,pa_id:rawId,pa_source:source,...common}
    :daily?{action:'broker_daily_analysis',id:rawId,source,...(deferArchive?{defer_archive:true}:{}),...common}
    :activity?{action:'broker_activity_analysis',id:rawId,source,...(deferArchive?{defer_archive:true}:{}),...common}
    :ledger?{action:'ledger_security_account_analysis',summary:activeSummary,accounts:selectedAccounts,...common}
    :fund?(activeSummary?{action:'fund_ledger_account_analysis',summary:activeSummary,accounts:selectedAccounts,...common}:{action:'fund_account_analysis',accounts:selectedAccounts,histories,...common})
    :{action:'broker_account_analysis',raw_id:rawId,source,...common};
   pending=assetRestoreDeadline(Promise.resolve().then(()=>read(operation)),Date.now()+12_000);
   if(!attachBenchmarks){
    reads.pending.set(resultKey,pending);
    const release=()=>{if(reads.pending.get(resultKey)===pending)reads.pending.delete(resultKey)};
    void pending.then(release,release);
   }
  }
  void pending.then(reply=>{
   if(!active)return;const v=activity||daily?reply?.broker_activity_analysis:ledger?reply?.ledger_security_account_analysis:fund?reply?.fund_account_analysis:reply?.broker_account_analysis;
   invalidScope=true;
   if((activity||daily)&&(!v||!('activity_history' in v)||!Array.isArray(v.activity_history)||!('local_account' in v)||v.local_account!==(daily??activity)!.localAccount))throw Error('活动账单分析范围不一致');
   if(!v||!Array.isArray(v.rows)||(fund||ledger?(!('accounts' in v)||JSON.stringify([...v.accounts].sort())!==JSON.stringify(selectedAccounts)||fund&&v.rows.some(row=>!row.account||!selectedAccounts.includes(row.account)&&(row.category==='FUND'||!includesScopeSecurities||!fundScope?.cash_accounts.includes(row.account)))||ledger&&(v.version!=='ledger-security-analysis-v1'||v.rows.some(row=>!row.account||!selectedAccounts.includes(row.account)))):(v.version!=='broker-account-analysis-v1'||v.account!==account||v.selected_raw_id!==rawId||!Array.isArray(v.periods)||v.periods.some(p=>p.result.account!==account))))throw Error('分析范围不一致');
   if(daily&&flexSelected){
    const original='allocation' in v?v.allocation?.flex_source:null,performance='performance' in v?v.performance:null,history='flex_history' in v?v.flex_history:null,amounts=performance?.reported_daily?.flex_amounts;
    // Explicit empty coverage belongs to the same selected original. It may
    // retain PA rates without borrowing a different asset day or source.
    const emptyCoverage=!v.allocation&&(!('exposure' in v)||!v.exposure)&&history?.version==='ibkr-flex-security-history-v1'&&history.sha256===flexSelected.sha256&&history.dates.length===0&&amounts?.version==='ibkr-flex-account-amounts-v1'&&amounts.sha256===flexSelected.sha256&&amounts.currency===performance?.currency&&amounts.days.length===0&&!!performance?.points.length&&performance.points.every(p=>Number.isFinite(p.at_ms)&&p.profit==null);
    const matched=original&&original.sha256===flexSelected.sha256&&original.date>=flexSelected.from_date&&original.date<=flexSelected.to_date&&(!range.from_date||original.date>=range.from_date)&&(!queryTo||original.date<=queryTo)&&performance?.points.some(p=>Number.isFinite(p.at_ms)&&new Date(p.at_ms).toISOString().slice(0,10)===original.date);
    if(performance?.account!==account||!matched&&!emptyCoverage)throw Error('Flex分析来源不一致');
   }
   if(followsBrokerTail&&(!('archive_pending' in v)||!v.archive_pending)){
    reads.brokerTail={key:brokerKey,date:v.to_date??null};
   }
   const next:LoadedAnalysis={benchmarkKey:attachBenchmarks?benchmarkKey:null,benchmarkInput,archiveContinued,value:v};
   reads.results.delete(readKey);
   reads.results.set(readKey,next);
   if(reads.results.size>4){const oldest=reads.results.keys().next().value;if(oldest!==undefined)reads.results.delete(oldest)}
   publishResult(version=>version+1);
   if(!archiveFailed)setFailure(previous=>previous?.key===attemptKey?undefined:previous);
  }).catch(()=>{
   if(!active||archiveFailed)return;
   if(invalidScope)reads.results.delete(readKey);
   setFailure({key:attemptKey,kind:invalidScope?'scope':archivePending?'archive':'read'});
  });
  return()=>{active=false};
 },[resultKey,revision,localRevision,canRead,reads]);
 const masked=parentMasked||!!reading.hidden;
 const show=(v?:string|null)=>masked?'••••':v==null?'—':assetMoney(v);
 const shownRows=profitRows(value?.rows??[],{...reading.filter,category:fund?'':reading.filter.category},row=>sourceTickerCollision(row)?undefined:securityShortName({...row,venue:row.activity_instruments?.at(-1)?.listing_exchange??undefined})),selected=value?.rows.find(r=>r.conid+':'+r.currency===reading.selected);
 function returnToCalendar(s:Reading):Reading{return {...s,...s.calendarOrigin,tab:'收益情况',selected:'',calendarReturn:false,calendarOrigin:undefined}}
 function closeDetails(){setReading(s=>s.calendarOrigin&&!s.calendarReturn?returnToCalendar(s):{...s,selected:''})}
 function closeCalendar(){setReading(returnToCalendar)}
 function leaveAnalysis(){if(classificationDirty){setMessage('请先完成或清空分类草稿。');return}onBack()}
 useMobileBack(true,leaveAnalysis,43,()=>workspaceSourceIsVisible(root.current));
 useMobileBack(!!selected,closeDetails,45,()=>workspaceSourceIsVisible(root.current));
 useMobileBack(!!(reading.calendarOrigin||reading.calendarReturn)&&!selected,closeCalendar,44,()=>workspaceSourceIsVisible(root.current));
 useMobileBack(sharing,()=>setSharing(false),50,()=>workspaceSourceIsVisible(root.current));
 const canShare=!!value&&!failureKind;
 const showingShare=sharing&&canShare;
 useEffect(()=>{if(failureKind)setSharing(false)},[failureKind]);
 useLayoutEffect(()=>{
  if(showingShare){
   const node=root.current?.closest<HTMLElement>('.asset-visual-page, .investment-main');
   if(node)node.scrollTop=0;
  }else if(shareScroll.current){
   const {node,top}=shareScroll.current;shareScroll.current=null;
   if(node.isConnected)node.scrollTop=top;
  }
 },[showingShare]);
 async function refreshAfterClassification(){
  const read=readRef.current,original=ledgerSummary?.fingerprint,source=activeSummary;
  if(!read||!source){setRevision(v=>v+1);return}
  try{
   const query={...source.query,known_ms:Math.max(Date.now(),source.query.known_ms)};
   const reply=await read({action:'summary_read',query});const next=reply?.summary;
   if(sourceOrigin.current!==original)return;
   if(!next||JSON.stringify(next.query)!==JSON.stringify(query)||JSON.stringify(next.rows.map(r=>r.account).sort())!==JSON.stringify(source.rows.map(r=>r.account).sort()))throw Error('分类确认后的估值来源范围不一致');
   const refreshed={origin:original!,value:next};
   if(fund)cache?.set(baseCacheKey+':refreshedSummary',refreshed);
   setRefreshedSummary(refreshed);setRevision(v=>v+1);
  }catch{if(sourceOrigin.current===original)setMessage('分类已保存；最新估值来源读取失败，请返回资产刷新后再查看。')}
 }
 function update(patch:Partial<Reading>){if(classificationDirty){setMessage('请先完成或清空分类草稿。');return}setReading(s=>({...s,...patch}))}
 function filter(patch:Partial<ProfitFilter>){if(classificationDirty){setMessage('请先完成或清空分类草稿。');return}setReading(s=>({...s,filter:{...s.filter,...patch}}))}
 const comparisonCurrency=profitComparisonCurrency(shownRows),mixedCurrencies=new Set(shownRows.map(r=>r.currency)).size>1;
 const months=[...new Set(activity?.periods??[])].sort();
 const monthlyRange=!selected&&months.length>1?<label className="analysis-month-range"><WorkspaceIcon name="sliders"/><select aria-label="月报范围" value={reading.period==='自定义'&&reading.from.slice(0,7)===reading.to.slice(0,7)?reading.from.slice(0,7):''} onChange={e=>{const period=e.target.value;if(!period){update({period:'全部',from:'',to:'',selected:''});return}const end=new Date(Date.UTC(Number(period.slice(0,4)),Number(period.slice(5)),0)).toISOString().slice(0,10);update({period:'自定义',from:period+'-01',to:end,selected:''})}}><option value="">全部来源月份</option>{months.map(p=><option key={p} value={p}>{p}</option>)}</select></label>:undefined;
 const privacyControl=<button type="button" className="analysis-icon analysis-amount-privacy" aria-label={parentMasked?'金额已随账户隐藏':masked?'显示分析金额':'隐藏分析金额'} aria-pressed={masked} disabled={parentMasked||classificationDirty} onClick={()=>update({hidden:!reading.hidden})}><WorkspaceIcon name={masked?'eye-off':'eye'}/></button>;
 function openShare(){
  const scroller=root.current?.closest<HTMLElement>('.asset-visual-page, .investment-main');
  if(scroller)shareScroll.current={node:scroller,top:scroller.scrollTop};
  setSharing(true);
 }
 if(showingShare&&value)return <section ref={root} className="account-analysis account-share-shell" data-navigation-depth="detail" data-kind={kind} aria-label="账户分析">
  <AccountShareScreen value={value} masked={masked} fund={fund} method={reading.returnMethod??'时间加权'} benchmark={selectedBenchmarks[0]}
   initialView={reading.tab===profitTab?'winners':reading.tab==='资产情况'||reading.chartMetric==='总资产'?'assets':reading.chartMetric==='收益额'?'profit':'rate'}
   text={()=>accountAnalysisShare({value,rows:shownRows,selected,masked,accountLabel:fund?'基金账户':ledger?'正式证券账户':eastmoney?'东方财富资料':'盈透账户',tab:reading.tab,method:reading.returnMethod??'时间加权',metric:reading.chartMetric??'收益率',benchmarks:selectedBenchmarks})}
   onBack={()=>setSharing(false)}/>
 </section>;
 return <section ref={root} className="account-analysis" data-navigation-depth="detail" data-kind={kind} aria-label="账户分析" aria-busy={loadingFirstResult}>
  <div className="analysis-heading">
   <WorkspaceSectionHeading title="账户分析" onBack={selected?closeDetails:reading.calendarOrigin||reading.calendarReturn?closeCalendar:leaveAnalysis} backLabel={selected?(reading.tab==='收益情况'?'返回收益日历':'返回'+profitTab):reading.calendarOrigin||reading.calendarReturn?'返回收益日历':fund?'返回基金账户':ledger?'返回资产':eastmoney?'返回东方财富资产':'返回盈透账户'}/>
   <button type="button" className="analysis-icon analysis-share" aria-label="分享账户分析" disabled={!canShare} onClick={openShare}><WorkspaceIcon name="external"/></button>
  </div>
  <WorkspaceSectionTabs className="analysis-main-tabs" label="账户分析页签" items={['收益情况','资产情况',profitTab]} value={reading.tab} onChange={tab=>update({tab,selected:'',calendarReturn:false,calendarOrigin:undefined})}/>
  {fund&&accounts.length>1&&<label className="analysis-channel"><span>基金渠道</span><select aria-label="基金渠道" value={fundChannel} onChange={e=>{if(classificationDirty){setMessage('请先完成或清空分类草稿。');return}onFundChannel?.(e.target.value,reading.tab,!!reading.hidden,sharing)}}><option value="">全部渠道</option>{accounts.map(a=><option key={a.id} value={a.id}>{a.label}</option>)}</select></label>}
  {eastmoney?<p className="analysis-source-date">资料日期 {value?.to_date}</p>:!selected&&reading.tab==='收益情况'?<div className="analysis-time-strip"><WorkspaceSectionTabs label="分析时间" secondary items={periodChoices.items} value={periodChoices.label} onChange={period=>update({period,selected:''})}/>{reading.period==='自定义'&&<div className="analysis-dates"><label>开始<input type="date" value={reading.from} onChange={e=>update({from:e.target.value})}/></label><label>结束<input type="date" value={reading.to} onChange={e=>update({to:e.target.value})}/></label></div>}</div>:!selected&&<details className="analysis-range">
   <summary><span><WorkspaceIcon name="clock"/><strong>{reading.period}</strong></span><span>{range.from_date??value?.from_date??'已有来源起点'}<span className="analysis-date-dash">—</span>{range.to_date??value?.to_date??'最新来源'}</span><WorkspaceIcon name="sliders"/></summary>
   {monthlyRange}
   <WorkspaceSectionTabs label="分析时间" secondary items={periodChoices.items} value={periodChoices.label} onChange={period=>update({period,selected:''})}/>
   {reading.period==='自定义'&&<div className="analysis-dates"><label>开始<input type="date" value={reading.from} onChange={e=>update({from:e.target.value})}/></label><label>结束<input type="date" value={reading.to} onChange={e=>update({to:e.target.value})}/></label></div>}
  </details>}
  {daily&&!selected&&(flexOptions.length>0||!!flexId)&&<details className="analysis-secondary"><AnalysisDisclosure>资产来源</AnalysisDisclosure><label className="analysis-channel"><span>日报资产版本</span><select aria-label="日报资产来源" value={flexId} onChange={e=>{if(classificationDirty){setMessage('请先完成或清空分类草稿。');return}const id=e.target.value;flexSelectionCache?.set('flex:'+flexKey,id);setFlexChoice({key:flexKey,id})}}><option value="">保留原资产来源</option>{flexId&&!flexSelected&&<option value={flexId}>所选版本暂不可用</option>}{flexOptions.map(r=><option key={r.id} value={r.id}>{r.from_date} — {r.to_date} · v{r.version} · {r.name}</option>)}</select></label></details>}
  {!selected&&value&&'flex_history' in value&&value.flex_history&&<FlexAccountHistory value={value.flex_history} masked={masked}/>}
  {(flexIssue||readIssue||message)&&<div className="analysis-notice" role="alert"><WorkspaceIcon name="info"/><p>{flexIssue||readIssue||message}</p><button type="button" onClick={()=>{setFlexRetry(v=>v+1);setRevision(v=>v+1)}}>重试</button></div>}
  {!request&&<p className="analysis-notice">请先解锁当前账户。</p>}
  {loadingFirstResult?<div className="analysis-initial-loading" role="status">{checkingFlex?'正在读取所选资产来源':'正在读取'+reading.tab}</div>:!value&&(canRead||flexBlocked)?null:selected?<SecurityProfitDetails privacyControl={privacyControl} row={selected} show={show} masked={masked}/>:reading.tab===profitTab?<>
   <AnalysisProfitSummary observed={eastmoney} privacyControl={privacyControl} rows={shownRows} show={show} masked={masked}/>
   <section className="analysis-card analysis-list-card" aria-label={profitTab}>
    <div className="analysis-section-title"><h3>{profitTab}</h3><span>{shownRows.length} 项</span></div>
    <details className="analysis-secondary analysis-filter-disclosure"><AnalysisDisclosure><span>筛选与排序</span>{(reading.filter.sign!=='all'||reading.filter.category||reading.filter.sort!=='profit_desc')&&<small>已筛选</small>}</AnalysisDisclosure><div className="analysis-filters">
     <select aria-label="盈亏筛选" value={reading.filter.sign} onChange={e=>filter({sign:e.target.value})}><option value="all">全部盈亏</option><option value="gain">盈利</option><option value="loss">亏损</option><option value="zero">持平</option></select>
     {!fund&&<select aria-label="资产类别" value={reading.filter.category} onChange={e=>filter({category:e.target.value})}><option value="">全部类别</option>{[...new Set(value?.rows.map(r=>r.category))].map(c=><option key={c} value={c}>{analysisCategory(c)}</option>)}</select>}
     <select aria-label="盈亏排序" value={reading.filter.sort} onChange={e=>filter({sort:e.target.value as ProfitFilter['sort']})}><option value="profit_desc">收益从高到低</option><option value="profit_asc">收益从低到高</option><option value="rate_desc">收益率从高到低</option><option value="rate_asc">收益率从低到高</option></select>
    </div></details>
    <label className="analysis-search"><WorkspaceIcon name="search"/><input aria-label="搜索名称或代码" placeholder="搜索名称或代码" value={reading.filter.search} onChange={e=>filter({search:e.target.value})}/></label>
    <div className="analysis-list-heading"><span>持仓</span><span className="analysis-wide-cell">{activity?'期间口径':'已实现 / 未实现变化'}</span><span>盈亏</span></div>
    {mixedCurrencies&&<details className="analysis-secondary analysis-ranking-basis"><summary>{comparisonCurrency?`按${analysisCurrency(comparisonCurrency)}比较 · 原币列示`:'按原币分组'}</summary><p>{comparisonCurrency?'比较额按同源期末汇率折算，账户汇率变动另列。':'缺少完整折算来源，在各币种内排序。'}</p></details>}
    <div className="analysis-profit-list">{shownRows.map(row=><button type="button" className="analysis-profit-row" key={row.conid+':'+row.currency} onClick={()=>update({selected:row.conid+':'+row.currency})}>
     <span className="analysis-security-name"><SecurityDisplayName name={row.name} symbol={sourceTickerCollision(row)?undefined:row.symbol} venue={row.activity_instruments?.at(-1)?.listing_exchange??undefined}/><small><span className="analysis-symbol">{analysisIdentityDetail(row.name,row.symbol,row.channel)}</span>{sourceTickerCollision(row)&&(row.flex_history?.contracts.length||row.activity_instruments?.length)?<span>合约 {row.flex_history?.contracts.at(-1)?.conid??row.activity_instruments?.at(-1)?.conid}</span>:null}{row.closed?<span className="analysis-closed">{row.category==='FUND'?'已赎回':'已清仓'}</span>:null}</small></span>
     <span className="analysis-wide-cell">{activity?<><span>源报月度MTM</span><small>非逐笔已实现</small></>:<><span><AnalysisMoney change={masked?undefined:row.realized} amount={show(row.realized)} currency={row.currency}/></span><small><AnalysisMoney change={masked?undefined:row.unrealized_change} amount={show(row.unrealized_change)} currency={row.currency}/></small></>}</span>
     <span className={profitTone(row.profit,masked)}>{row.profit!=null&&<strong><AnalysisMoney change={masked?undefined:row.profit} amount={show(row.profit)} currency={row.currency}/></strong>}{mixedCurrencies&&comparisonCurrency&&row.currency!==comparisonCurrency&&<small>期末折算 {show(reportingProfitAmount(row,comparisonCurrency))} {analysisCurrency(comparisonCurrency)}</small>}{(row.reported_rate_percent!=null||row.rate!=null)&&<small>{masked?'••••':row.reported_rate_percent!=null?row.reported_rate_percent+'%':row.rate!=null?formatRate(row.rate):null}</small>}</span>
    </button>)}</div>

    {value&&!shownRows.length&&<div className="analysis-empty"><WorkspaceIcon name="search"/><strong>所选范围没有匹配{fund?'基金':'证券'}</strong><p>{value.rows.length?'调整筛选或搜索条件。':'请从原账户导入相应期间记录。'}</p></div>}
   </section>
   <details className="analysis-info"><summary><WorkspaceIcon name="provenance"/>盈亏口径与来源</summary><div><p>{activity?'月报证券盈亏为源报按市值计价（MTM）期间值；不是逐笔已实现盈亏，不能推算日收益。':eastmoney?'逐笔盈亏和比例沿用资料原值，归属日期见详情；截图不包含完整期间成交、分红和费用。':fund?'累计与区间收益分别读取当前账户来源，同基金跨渠道保留独立明细。':'期间盈亏包含持仓价值变化、成交净额、分红与独立税费。列表收益率采用期间盈亏÷（期初市值＋期间买入额），与账户时间加权、资金加权收益率分开。'}</p><p>已清仓或赎回仍保留。缺少的历史来源不补零，持仓浮盈不代替全部累计收益。</p>{periods.map(p=><p key={p.raw_id}>{p.result.period} · 来源 {p.raw_sha256}</p>)}</div></details>
  </>:reading.tab==='收益情况'&&eastmoney&&eastmoneyRecord?<EastmoneyObservedPerformance record={eastmoneyRecord} masked={masked} show={show} privacyControl={privacyControl} onOpenLedger={onOpenLedger}/>:reading.tab==='收益情况'?<AnalysisPerformance holdingDays={holdingDays} archivePending={archivePending} onShare={canShare?openShare:undefined} privacyControl={privacyControl} value={value} show={show} masked={masked} method={reading.returnMethod??'时间加权'} metric={reading.chartMetric??'收益率'} calendarReading={reading.calendar??{}} onCalendarReading={calendar=>update({calendar})} stageRange={{from:range.from_date??'',to:range.to_date??''}} onStageRange={({from,to})=>update({period:'自定义',from,to,selected:'',calendar:{...reading.calendar,selected:''}})} onCalendarDetails={(cell,row)=>setReading(s=>({...s,calendarOrigin:{period:s.period,from:s.from,to:s.to,scroll:s.scroll,scrollByTab:s.scrollByTab,calendar:s.calendar},period:'自定义',from:new Date(cell.from_ms).toISOString().slice(0,10),to:new Date(cell.to_ms).toISOString().slice(0,10),tab:row?'收益情况':profitTab,selected:row?row.id+':'+row.currency:'',calendarReturn:!row}))} chartReading={reading.chartReading} onChartReading={chartReading=>update({chartReading:{...reading.chartReading,...chartReading}})} benchmarkChoices={selectedBenchmarks} benchmarkIssues={benchmarkRaw.key===benchmarkKey?benchmarkRaw.issues:{}} onBenchmarks={benchmarks=>update({benchmarks})} onBenchmarkRetry={()=>setRevision(v=>v+1)} onMethod={returnMethod=>update({returnMethod})} onMetric={chartMetric=>update({chartMetric})}/>:<AnalysisAssets benchmarkIssues={benchmarkRaw.key===benchmarkKey?benchmarkRaw.issues:{}} onBenchmarkRetry={()=>setRevision(v=>v+1)} onClassificationDraft={setClassificationDirty} request={request} onClassificationSaved={()=>void refreshAfterClassification()} riskReference={reading.riskReference} riskReferenceDraft={reading.riskReferenceDraft} onRiskReferenceDraft={riskReferenceDraft=>update({riskReferenceDraft})} onRiskReference={riskReference=>setReading(s=>({...s,riskReference,riskReferenceDraft:{per_interval:riskReference?.per_interval??'',source:riskReference?.source??''}}))} privacyControl={privacyControl} value={value} rows={value?.rows??[]} show={show} masked={masked} fund={fund}/>}
 </section>;
}
function profitTone(value:string|null|undefined,masked:boolean){return masked||value==null?'':compareAnalysisDecimal(value,'0')>0?'is-gain':compareAnalysisDecimal(value,'0')<0?'is-loss':'is-flat'}
function EastmoneyObservedPerformance({record,masked,show,privacyControl,onOpenLedger}:{record:EastmoneyRecord;masked:boolean;show:(v?:string|null)=>string;privacyControl:ReactNode;onOpenLedger?:()=>void}){
 const s=record.snapshot;
 return <div className="analysis-content-grid"><section className="analysis-card analysis-hero"><div className="analysis-hero-caption"><span>资料持仓盈亏</span>{privacyControl}</div><div className="analysis-total-values"><strong className={profitTone(s.profit_cny,masked)}><AnalysisMoney change={masked?undefined:s.profit_cny} amount={show(s.profit_cny)} currency="CNY"/></strong></div><dl className="analysis-metrics"><div><dt>资料当日盈亏</dt><dd className={profitTone(s.daily_cny,masked)}><AnalysisMoney change={masked?undefined:s.daily_cny} amount={show(s.daily_cny)} currency="CNY"/></dd></div></dl></section><section className="analysis-card"><div className="analysis-section-title"><h3>账户历史收益</h3></div><p>尚缺期初资产、完整成交、出入金、分红及费用记录。</p><p>补齐后才能核对账户收益曲线、收益日历和本金收益率。</p>{onOpenLedger&&<button type="button" className="analysis-action" onClick={onOpenLedger}>打开本地账本</button>}</section><details className="analysis-info"><summary><WorkspaceIcon name="provenance"/>盈亏口径与来源</summary><p>账户和逐笔盈亏分别保留截图原值及各自日期，不用两次截图的资产差额推算投资收益。</p>{!masked&&s.source_hashes.map(hash=><p key={hash}>资料指纹 {hash}</p>)}</details></div>;
}
function formatRate(value:string){return new Intl.NumberFormat('zh-CN',{style:'percent',maximumFractionDigits:2}).format(Number(value))}
function profitTotals(rows: SecurityProfit[]) {
 return [...new Set(rows.map(row => row.currency))].map(currency => {
  const group = rows.filter(row => row.currency === currency);
  const known = group.flatMap(row => row.profit == null ? [] : [row.profit]);
  return {currency, complete:known.length === group.length, amount:known.length ? sumStatementAmounts(known) : null};
 });
}
function AnalysisProfitSummary({rows,show,masked,privacyControl,observed=false}:{observed?:boolean;privacyControl?:ReactNode;rows:SecurityProfit[];show:(v?:string|null)=>string;masked:boolean}){
 const totals=profitTotals(rows).filter(t=>t.complete&&t.amount!=null),count=(sign:number)=>rows.filter(r=>r.profit!=null&&compareAnalysisDecimal(r.profit,'0')===sign).length;
 return <section className="analysis-card analysis-hero" aria-label="区间收益摘要">
  <div className="analysis-hero-caption"><span>{observed?'来源盈亏':'区间盈亏'}</span>{privacyControl}</div>
  <div className="analysis-total-values">{observed?<strong>{rows.length} 项证券</strong>:totals.map(t=><div key={t.currency}><strong className={profitTone(t.amount,masked)}><AnalysisMoney change={masked?undefined:t.amount} amount={show(t.amount)} currency={t.currency}/></strong></div>)}</div>
  {rows.some(r=>r.profit!=null)&&<div className="analysis-outcomes" aria-label="盈亏分布">{[['盈利',count(1),'gain'],['亏损',count(-1),'loss'],['持平',count(0),'flat']].map(([label,n,tone])=><div key={label}><span className={'analysis-dot '+tone}/><span>{label}</span><strong>{n}</strong></div>)}</div>}
 </section>
}
function AnalysisPerformance({holdingDays,archivePending,value,show,masked,method,metric,privacyControl,onMethod,onMetric,calendarReading,onCalendarReading,onCalendarDetails,stageRange,onStageRange,...chartProps}:{holdingDays?:HoldingDay[];archivePending:boolean;onShare?:()=>void;privacyControl?:ReactNode;value:BrokerAnalysis|FundAnalysis|LedgerSecurityReport|EastmoneyAnalysis|null;show:(v?:string|null)=>string;masked:boolean;method:string;metric:string;onMethod:(v:string)=>void;onMetric:(v:string)=>void;chartReading?:ChartReading;onChartReading?:(v:ChartReading)=>void;benchmarkChoices?:string[];benchmarkIssues?:Record<string,string>;onBenchmarks?:(v:string[])=>void;onBenchmarkRetry?:()=>void;calendarReading:CalendarReading;onCalendarReading:(v:CalendarReading)=>void;stageRange:{from:string;to:string};onStageRange:(range:{from:string;to:string})=>void;onCalendarDetails:(cell:CalendarCell,row?:CalendarContribution)=>void}){
 const principalSource=value&&'principal_source' in value?value.principal_source:null;
 const p=value?.principal_return,periods=value&&'periods' in value?value.periods:[];
 const [month]=value&&'activity_history' in value&&value.activity_history?.length===1?value.activity_history:[];
 const report=month?.report;
 const monthEnd=report?new Date(Date.UTC(Number(report.period.slice(0,4)),Number(report.period.slice(5)),0)).toISOString().slice(0,10):null;
 const reportedMonth=report&&month.raw_sha256===report.source_sha256&&
  value?.from_date===report.period+'-01'&&value?.to_date===monthEnd&&
  (!stageRange.from||stageRange.from===report.period+'-01')&&(!stageRange.to||stageRange.to===monthEnd)
  ?{period:report.period,percent:report.reported_twr_percent,display:report.reported_twr_percent_text}:undefined;
 return <div className="analysis-content-grid">
  <AccountPerformancePanel archivePending={archivePending} reportedMonth={reportedMonth} exposure={value&&'exposure' in value?value.exposure:undefined} principalDates={value?.principal_dates} privacyControl={privacyControl} calendar={value?.calendar??undefined} {...chartProps} benchmarks={value&&'benchmarks' in value?value.benchmarks??[]:[]} performance={value&&'performance' in value?value.performance??undefined:undefined} principal={p} masked={masked} method={method} metric={metric} onMethod={onMethod} onMetric={onMetric}/>
  {value&&'calendar' in value&&value.calendar&&<AccountReturnCalendar holdingDays={holdingDays} value={value.calendar} reading={calendarReading} onReading={onCalendarReading} onDetails={onCalendarDetails} stageRange={stageRange} onStageRange={onStageRange} method={method} masked={masked}/>}
  <details className="analysis-card analysis-secondary analysis-return-summary"><AnalysisDisclosure><span>本金收益</span>{p?.rate&&<strong className={profitTone(p.net_profit,masked)}>{masked?'••••':formatRate(p.rate.lower)}</strong>}</AnalysisDisclosure><dl className="analysis-metrics"><div><dt>累计净收益</dt><dd className={profitTone(p?.net_profit,masked)}><AnalysisMoney change={masked?undefined:p?.net_profit} amount={show(p?.net_profit)} currency={value?.performance?.currency}/></dd></div><div><dt>已确认本金</dt><dd><AnalysisMoney amount={show(p?.principal)} currency={value?.performance?.currency}/></dd></div></dl>{!!value?.principal_dates?.length&&<p className="analysis-source-date">{value.principal_dates.join('、')}</p>}{principalSource&&<details className="analysis-secondary" aria-label="本次使用的本金来源"><AnalysisDisclosure><span>本金来源明细</span></AnalysisDisclosure><dl className="analysis-metrics"><div><dt>起点本金</dt><dd><AnalysisMoney amount={show(principalSource.history.opening)} currency={principalSource.currency}/></dd></div><div><dt>本金起点</dt><dd>{principalSource.history.start_date}</dd></div></dl>{principalSource.history.flows.map((f,i)=><p key={i}>{f.date} · <AnalysisMoney amount={show(f.amount)} currency={principalSource.currency}/></p>)}<p>核对至 {principalSource.history.through_date}</p>{!masked&&<p>{principalSource.evidence}</p>}</details>}</details>
  <details className="analysis-card analysis-secondary" aria-label="账户资产记录"><AnalysisDisclosure><span>资产记录</span></AnalysisDisclosure><div className="analysis-asset-history">{periods.filter(p=>p.nav).map(p=><article key={p.raw_id}><span className="analysis-history-dot"/><div><span>{p.result.period}</span><strong><AnalysisMoney amount={show(p.nav?.ending.amount)} currency={p.nav?.base_currency}/></strong></div></article>)}</div>{!periods.length&&value?.performance?.points.map(p=><article key={p.source}><span className="analysis-history-dot"/><div><span>{new Date(p.at_ms).toISOString().slice(0,10)}</span><strong><AnalysisMoney amount={show(p.net_assets)} currency={value.performance?.currency}/></strong></div></article>)}{!periods.length&&!value?.performance?.points.length&&<p className="analysis-empty-copy">暂无该账户的历史资产记录。</p>}</details>
  <details className="analysis-info"><summary><WorkspaceIcon name="info"/>收益口径</summary><div><p>曲线与盈亏明细按各自显示的日期统计。</p><p>本金收益率 = 累计净收益 ÷ 已确认本金。</p></div></details>
 </div>
}
function AnalysisAssets({benchmarkIssues,onBenchmarkRetry,onClassificationDraft,value,rows,show,masked,fund,privacyControl,riskReference,riskReferenceDraft,onRiskReferenceDraft,onRiskReference,request,onClassificationSaved}:{benchmarkIssues:Record<string,string>;onBenchmarkRetry:()=>void;onClassificationDraft:(dirty:boolean)=>void;request?:Read;onClassificationSaved:()=>void;riskReference?:RiskReference;riskReferenceDraft?:RiskReferenceDraft;onRiskReferenceDraft:(draft:RiskReferenceDraft)=>void;onRiskReference:(v:RiskReference|undefined)=>void;privacyControl?:ReactNode;value:BrokerAnalysis|FundAnalysis|LedgerSecurityReport|EastmoneyAnalysis|null;rows:SecurityProfit[];show:(v?:string|null)=>string;masked:boolean;fund:boolean}){
 const snapshot=value&&'snapshot' in value?value.snapshot?.snapshot:null,summary=snapshot?.account_summary;
 const activity=value&&'activity_history' in value?value.activity_history?.at(-1):undefined;
 const statementNav = value && 'periods' in value && value.allocation?.net_assets == null
  ? value.periods.find(period => period.raw_id === value.selected_raw_id && period.result.account === value.account)?.nav
  : undefined;
 const holdings=activity?activity.report.positions.map(p=>({conid:p.symbol,name:brokerChineseName({symbol:p.symbol,name:p.symbol}),symbol:p.symbol,currency:p.currency,value:p.value,closed:false,channel:undefined})):rows.filter(r=>!r.closed&&r.value!=null).sort((a,b)=>compareAnalysisDecimal(b.value!,a.value!));
 const maxima=new Map([...new Set(holdings.map(r=>r.currency))].map(currency=>[currency,Math.max(0,...holdings.filter(r=>r.currency===currency).map(r=>Math.abs(Number(r.value))))]));
 const observed=value&&'observation' in value?value.observation.snapshot:null;
 return <div className="analysis-content-grid">
  {activity&&!(value&&'allocation' in value&&value.allocation)&&<section className="analysis-card analysis-hero"><div className="analysis-hero-caption"><span>月末净资产</span>{privacyControl}</div><div className="analysis-total-values"><strong><AnalysisMoney amount={show(activity.report.nav.Total.closing)} currency={activity.report.currency}/></strong></div><p className="analysis-source-date">{activity.report.period} 月末</p><dl className="analysis-metrics">{Object.entries(activity.report.nav).filter(([key])=>key!=='Total').map(([key,nav])=><div key={key}><dt>{({Cash:'现金',Stock:'股票资产','Interest Accruals':'应计利息','Dividend Accruals':'应计股息'} as Record<string,string>)[key]??key}</dt><dd><AnalysisMoney amount={show(nav.closing)} currency={activity.report.currency}/></dd></div>)}</dl></section>}
  {observed&&<section className="analysis-card analysis-hero"><div className="analysis-hero-caption"><span>资料总资产</span>{privacyControl}</div><div className="analysis-total-values"><strong>{masked?'••••':observed.total_wan}<small> 万元</small></strong></div><dl className="analysis-metrics"><div><dt>证券市值</dt><dd>{masked?'••••':observed.securities_wan} 万元</dd></div><div><dt>可用金额</dt><dd><AnalysisMoney amount={show(observed.available_cny)} currency="CNY"/></dd></div><div><dt>现金余额</dt><dd>未提供</dd></div><div><dt>融资余额</dt><dd>未提供</dd></div></dl><details className="analysis-secondary"><AnalysisDisclosure>资料精度与范围</AnalysisDisclosure><p>总资产与证券市值保留原图“万”的精度，可用金额不代替现金余额。</p></details></section>}
  {value&&'allocation' in value&&value.allocation&&<AccountAllocationView onDraftChange={onClassificationDraft} request={request} onSaved={onClassificationSaved} targets={activity?[]:value.allocation.entries.filter(e=>e.kind!=='cash').flatMap(e=>{const account='snapshot' in value?value.account:rows.find(r=>r.conid===e.id)?.account;return account?[{account,target:e.id,kind:(value.version==='ledger-security-analysis-v1'?'security':'snapshot' in value?'broker':rows.find(r=>r.conid===e.id)?.category==='FUND'?'fund':'security') as 'broker'|'fund'|'security',label:e.name+' · '+e.channel}]:[]})} value={value.allocation} masked={masked} show={show} privacyControl={privacyControl}/>}
  {statementNav&&<section className="analysis-card" aria-label="月报净资产">
   <div className="analysis-section-title"><h3>月报净资产</h3><span>{statementNav.to_date.replace(/^(\d{4})(\d{2})(\d{2})$/, '$1-$2-$3')}</span></div>
   <dl className="analysis-metrics">
    <div><dt>月初净资产</dt><dd><AnalysisMoney amount={show(statementNav.starting.amount)} currency={statementNav.base_currency}/></dd></div>
    <div><dt>月末净资产</dt><dd><AnalysisMoney amount={show(statementNav.ending.amount)} currency={statementNav.base_currency}/></dd></div>
   </dl>
  </section>}
  {summary&&!(value&&'allocation' in value&&value.allocation)&&<section className="analysis-card analysis-hero"><div className="analysis-hero-caption"><span>账户净资产</span>{privacyControl}</div><div className="analysis-total-values"><div><strong><AnalysisMoney amount={show(summary.net_asset)} currency={snapshot?.currency}/></strong></div></div><dl className="analysis-metrics"><div><dt>现金余额</dt><dd><AnalysisMoney amount={show(summary.cash_balance)} currency={snapshot?.currency}/></dd></div><div><dt>融资</dt><dd><AnalysisMoney amount={show(summary.financing)} currency={snapshot?.currency}/></dd></div><div><dt>证券市值</dt><dd><AnalysisMoney amount={show(summary.securities_value??snapshot?.securities_value)} currency={snapshot?.currency}/></dd></div><div><dt>杠杆</dt><dd>{masked?'••••':summary.leverage??'—'}</dd></div></dl><p className="analysis-source-date">{summary.source_date??snapshot?.source_date??''}</p></section>}
  {!(value&&'allocation' in value&&value.allocation)&&<section className="analysis-card analysis-allocation"><div className="analysis-section-title"><h3>{fund?'基金配置':'证券配置'}</h3><span>{holdings.length} 项持仓</span>{!summary&&privacyControl}</div><div className="analysis-allocation-legend"><span className="analysis-dot brand"/>持仓金额<span>按原币分别列示</span></div>{holdings.map((r,i)=><div className="analysis-allocation-row" key={r.conid+':'+r.currency}><div><SecurityDisplayName name={r.name} symbol={r.symbol}/><span><AnalysisMoney amount={show(r.value)} currency={r.currency}/></span></div>{analysisIdentityDetail(r.name,r.symbol,r.channel)&&<small>{analysisIdentityDetail(r.name,r.symbol,r.channel)}</small>}<div className="analysis-value-track" aria-hidden="true"><span data-series={i%6} style={{width:masked?'0%':`${maxima.get(r.currency)?Math.abs(Number(r.value))/maxima.get(r.currency)!*100:0}%`}}/></div></div>)}{!holdings.length&&<p className="analysis-empty-copy">所选来源没有当前持仓。</p>}</section>}
  {activity&&<details className="analysis-card analysis-secondary" aria-label="报表持仓明细"><AnalysisDisclosure>报表持仓明细</AnalysisDisclosure>{activity.report.positions.map(p=><section key={p.symbol+':'+p.currency}><h4>{brokerChineseName({symbol:p.symbol,name:p.symbol})}</h4><dl className="analysis-record-fields">{[['数量',masked?'••••':p.quantity],['合约乘数',masked?'••••':p.multiplier],['单位成本',<AnalysisMoney amount={show(p.cost_price)} currency={p.currency}/>],['持仓成本',<AnalysisMoney amount={show(p.cost_basis)} currency={p.currency}/>],['月末价格',<AnalysisMoney amount={show(p.close_price)} currency={p.currency}/>],['持仓浮动盈亏',<AnalysisMoney amount={show(p.unrealized_profit)} change={masked?undefined:p.unrealized_profit} currency={p.currency}/>],['原件行',String(p.source.line)]].map(([label,v])=><div key={String(label)}><dt>{label}</dt><dd>{v}</dd></div>)}</dl></section>)}</details>}
  {observed&&<section className="analysis-card"><div className="analysis-section-title"><h3>账户风险</h3></div><p>现金、融资和完整历史收益尚未提供，杠杆、集中度与历史风险待核对。</p></section>}
  {value&&'risk' in value&&value.risk!==undefined&&<AccountRiskPanel benchmarks={value&&'benchmarks' in value?value.benchmarks:[]} benchmarkIssues={benchmarkIssues} onBenchmarkRetry={onBenchmarkRetry} value={value.risk} masked={masked} reference={riskReference} draft={riskReferenceDraft} onDraft={onRiskReferenceDraft} onReference={onRiskReference}/>}
 </div>
}
function SecurityProfitDetails({row,show,masked,privacyControl}:{privacyControl?:ReactNode;row:SecurityProfit;show:(v?:string|null)=>string;masked:boolean}){
 const labels:Record<string,string>={period:'报表月份',source_line:'原件行',source_sha256:'原件指纹',position_profit:'持仓变动',transaction_profit:'交易变动',other:'其他',date_time_text:'发生时间',report_date:'归属日',description:'摘要',side:'方向',quantity:'数量',price:row.category==='FUND'?'确认净值':'成交价',disclosure_date:'披露日',collected_date:'采集日',money:'金额',commission:'佣金',taxes:'税款',fee:'费用',tax:'税款'};
 function recordValue(key:string,value:unknown){
  if(masked&&!['date_time_text','report_date','disclosure_date','description','side'].includes(key))return '••••';
  if(value==null)return '—';
  if(['price','money','commission','taxes','fee','tax','position_profit','transaction_profit','other'].includes(key)){
   if(typeof value==='string'&&/^-?\d+(?:\.\d+)?$/.test(value))return <AnalysisMoney amount={value} currency={row.currency}/>;
   if(typeof value==='object'&&'amount' in value&&typeof value.amount==='string')return <AnalysisMoney amount={value.amount} currency={'currency' in value&&typeof value.currency==='string'?value.currency:row.currency}/>;
  }
  if(typeof value==='object')return Object.values(value).join(' ');
  if(key==='side')return ({BUY:'买入',SELL:'卖出',confirmed:'已确认',pending:'待确认',terminated:'已结束'} as Record<string,string>)[String(value)]??String(value);
  if(key==='date_time_text'&&/^\d{8};\d{6}$/.test(String(value)))return String(value).replace(/^(\d{4})(\d{2})(\d{2});(\d{2})(\d{2})(\d{2})$/,'$1-$2-$3 $4:$5:$6');
  return String(value);
 }
 const recordDate=(record:Record<string,unknown>)=>String(record.report_date??record.date_time_text??'').replace(/^(\d{4})(\d{2})(\d{2});.*$/,'$1-$2-$3').slice(0,10);
 return <div className="analysis-detail-layout" aria-label={row.category==='FUND'?'基金盈亏详情':'证券盈亏详情'}>
  <section className="analysis-card analysis-hero analysis-detail-summary"><div className="analysis-security-identity"><span className="analysis-identity-icon"><WorkspaceIcon name={row.category==='FUND'?'savings':'holdings'}/></span><div><h3>{row.name}</h3><p>{analysisIdentityDetail(row.name,row.symbol,row.channel??analysisCurrency(row.currency))}{row.closed?(row.category==='FUND'?' · 已赎回':' · 已清仓'):''}</p></div></div><div className="analysis-hero-caption"><span>{row.profit_basis==='reported_execution'?'证券收益待核对':row.profit_basis==='reported_mtm'?'月度MTM期间盈亏':row.profit_basis==='reported_holding'?'来源盈亏':'期间盈亏'}</span>{privacyControl}</div>{row.profit_date&&<p className="analysis-source-date">收益归属 {row.profit_date}</p>}<div className="analysis-total-values"><strong className={profitTone(row.profit,masked)}><AnalysisMoney change={masked?undefined:row.profit} amount={show(row.profit)} currency={row.currency}/></strong><span className={profitTone(row.profit,masked)}>{masked?'••••':row.reported_rate_percent!=null?row.reported_rate_percent+'%':row.rate==null?'收益率 —':formatRate(row.rate)}</span></div></section>
  <section className="analysis-card"><div className="analysis-section-title"><h3>收益组成</h3><WorkspaceIcon name="coins"/></div><dl className="analysis-metrics">{(row.profit_basis==='reported_mtm'?[['市值变动盈亏',row.profit],['期末市值（同币种）',row.value]]:[['已实现收益',row.realized],['未实现盈亏变化',row.unrealized_change],['分红',row.dividends],['期末市值',row.value]]).map(([k,v])=><div key={k}><dt>{k}</dt><dd><AnalysisMoney change={!masked&&['已实现收益','未实现盈亏变化','分红'].includes(k??'')?v:undefined} amount={show(v)} currency={row.currency}/></dd></div>)}</dl><details className="analysis-secondary analysis-detail-costs"><AnalysisDisclosure><span>费用与税款</span>{(row.fees==null||row.taxes==null)&&<small>资料待补全</small>}</AnalysisDisclosure><dl className="analysis-record-fields">{[['费用',row.fees],['税款',row.taxes]].map(([label,value])=><div key={label}><dt>{label}</dt><dd><AnalysisMoney amount={show(value)} currency={row.currency}/></dd></div>)}</dl></details>{row.issues.length>0&&<details className="analysis-secondary"><AnalysisDisclosure>数据待核对</AnalysisDisclosure>{row.issues.map(i=><p role="status" key={i}>{i}</p>)}</details>}</section>
  {row.profit_basis!=='reported_execution'&&<section className="analysis-card analysis-activity"><div className="analysis-section-title"><h3>{row.profit_basis==='reported_mtm'?'月报记录':'交易与现金记录'}</h3><span>{row.records.length} {row.profit_basis==='reported_mtm'?'份':'笔'}</span></div>{row.records.map((r,i)=><details className="analysis-activity-record" key={i}><summary><span className="analysis-activity-icon"><WorkspaceIcon name={r.kind==='trade'?'exchange':r.kind==='dividend'?'coins':r.kind==='fund_observation'?'file':'changes'}/></span><span><strong>{({broker_monthly_mtm:'月度按市值计价',fund_order:'基金确认订单',trade:'买卖成交',dividend:'分红',dividend_net:'净分红现金',dividend_adjustment:'原已付分红现金更正',interest:'利息',payment_in_lieu:'股息替代款',cash:'现金记录',fee:'独立费用',tax:'税款',fund_observation:'截图与净值来源',broker_observation:'持仓资料来源'} as Record<string,string>)[r.kind]??r.kind}</strong><small>{recordDate(r.source)}</small></span></summary><dl className="analysis-record-fields">{Object.entries(r.source).filter(([k])=>k in labels).map(([k,v])=><div key={k}><dt>{labels[k]}</dt><dd>{recordValue(k,v)}</dd></div>)}</dl></details>)}{!row.records.length&&<p className="analysis-empty-copy">所选期间没有活动记录。</p>}</section>}
  {row.flex_history&&<FlexSecurityHistory value={row.flex_history} masked={masked}/>}
  {!!row.activity_instruments?.length&&<section className="analysis-card" aria-label="证券合约来源">{row.activity_instruments.map((value,index)=><ActivityInstrumentDetails key={value.source.sha256+":"+value.source.page+":"+value.source.line+":"+index} value={value} masked={masked}/>)}</section>}
  {row.profit_basis==='reported_mtm'&&!!row.activity_trade_sources?.length&&<section className="analysis-card" aria-label="证券月报交易来源"><ActivitySourceHistory tradesOnly history={{version:'ibkr-activity-history-evidence-v1',trades:row.activity_trade_sources,cash:[],unreadable:[]}} masked={masked} show={show}/></section>}
 </div>
}
