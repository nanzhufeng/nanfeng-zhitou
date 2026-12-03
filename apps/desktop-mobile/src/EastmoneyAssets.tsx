import {useWorkspaceSourceReading,workspaceSourceIsVisible} from './useWorkspaceSourceReading';
import {EastmoneyAccountAnalysis} from './AccountAnalysisWorkspace';
import {holdingProfitTotal} from './holdingProfitTotal';
import {HoldingsCurrencySummary} from './HoldingsCurrencySummary';
import {WorkspaceEntryMenu,WorkspaceMenuEntry,WorkspaceMenuAction} from './WorkspaceEntryMenu';
import {eastmoneyMarketAccount,marketUpdateLabel} from './accountMarketValuation';
import {eastmoneyQuotePositions} from './snapshotQuoteValuation';
import {useSnapshotQuotes} from './useSnapshotQuotes';
import {AssetLiveContext} from './AssetSourceContext';
import {writeAssetDisplay} from './assetDisplayUpdates';
import {BrokerQuickActions} from './BrokerQuickActions';
import {BrokerAssetSummary} from './BrokerAssetSummary';
import {BrokerHoldingsTable} from './BrokerHoldingsTable';
import {convertAmount,convertAmountExact,quotient} from './brokerDisplayNumbers';
import {WorkspaceIcon} from './WorkspaceIcon';
import './broker-assets-confirmed.css';
import './broker-holdings-grid.css';
import {AssetDisplaySession} from './AssetDisplaySession';
import {useContext,useEffect,useMemo,useRef,useState} from 'react';
import type {LedgerResponse} from './Ledger';
import {PrivateDraftContext} from './PrivateCandidateCheckpoint';
import {useAssetMore} from './AssetMoreContext';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {useMobileBack} from './mobileBack';
import {chooseEastmoneyFile,eastmoneyFileReady,takeEastmoneyFile} from './eastmoneyFileSelection';
import {sameEastmoney,validateEastmoney,eastmoneyMoney as money,eastmoneySigned as signed,type EastmoneyRecord,type EastmoneySnapshot} from './eastmoneySnapshot';
import './eastmoney-assets.css';
type Read=(o:Record<string,unknown>)=>Promise<LedgerResponse>;
const tone=(v:string)=>Number(v)>0?'em-positive':Number(v)<0?'em-negative':'';
export function EastmoneyAssets({owner,request,onOpenLedger,onRecordTrade}:{owner?:string;request?:Read;onOpenLedger:()=>void;onRecordTrade?:()=>void}){
 const session=useContext(PrivateDraftContext),scope=session?.scope??owner??'',more=useAssetMore();
 const cache=useContext(AssetDisplaySession),cacheKey='eastmoney:'+scope;
 const [state,setState]=useState<{scope:string;record:EastmoneyRecord}|null>(()=>cache?.get(cacheKey) as {scope:string;record:EastmoneyRecord}|null??null),[draft,setDraft]=useState<{scope:string;value:EastmoneySnapshot}|null>(null),[error,setError]=useState(''),[busy,setBusy]=useState(false),[loaded,setLoaded]=useState(false),[revision,setRevision]=useState(0),[masked,setMasked]=useState(false),[localMore,setLocalMore]=useState(false);
 const ref=useRef(request);ref.current=request;const epoch=useRef(0);const visible=!!request&&state?.scope===scope?state.record.snapshot:null,candidate=!!request&&draft?.scope===scope?draft.value:null;
 const panelPage=useWorkspaceSourceReading<'analysis'|'changes',HTMLDivElement>({active:!!request,scope:JSON.stringify([scope,state?.record.id]),backPriority:40,resumeCache:cache,readerId:'eastmoney'});
 const panel=panelPage.reading;
 function setPanel(next:'analysis'|'changes'|null){
  if(next===null){panelPage.close();return}
  const trigger=Array.from(panelPage.root.current?.querySelectorAll<HTMLButtonElement>(`[data-action="${next}"]`)??[]).find(workspaceSourceIsVisible);
  if(trigger)panelPage.open(next,trigger);
 }
 const showMore=more?.reading??localMore,closeMore=()=>more?more.close():setLocalMore(false);
 const [sort,setSort]=useState<{key:'market_value'|'daily'|'profit';direction:0|1|2}>({key:'market_value',direction:0});
 useMobileBack(!more&&localMore,()=>setLocalMore(false),30);
 useEffect(()=>{const ticket=++epoch.current;setState(s=>request&&s?.scope===scope?s:null);setDraft(null);setError('');setBusy(false);if(request)void request({action:'broker_asset_snapshot_read'}).then(reply=>{if(ticket!==epoch.current)return;const r=(reply as LedgerResponse&{broker_asset_snapshot?:EastmoneyRecord}).broker_asset_snapshot;if(r){validateEastmoney(r.snapshot);writeAssetDisplay(cache,cacheKey,{scope,record:r});setState({scope,record:r})}setLoaded(true)}).catch(()=>{if(ticket===epoch.current)setError('东方财富资料读取失败，请在更多中重试。')});return()=>{epoch.current++}},[scope,!!request,revision]);
 useEffect(()=>{const consume=async()=>{if(!owner||!request)return;const f=takeEastmoneyFile(owner);if(!f)return;const ticket=epoch.current;try{if(f.size>131072)throw Error('资料文件过大');const value=validateEastmoney(JSON.parse(await f.text()));if(ticket!==epoch.current)return;setDraft({scope,value});setError('');closeMore()}catch(e){if(ticket===epoch.current)setError(e instanceof Error?e.message:'资料读取失败')}};void consume();window.addEventListener(eastmoneyFileReady,consume);return()=>window.removeEventListener(eastmoneyFileReady,consume)},[scope,owner,!!request]);
 async function save(){if(!candidate||!ref.current||busy)return;const ticket=epoch.current;setBusy(true);setError('');try{const reply=await ref.current({action:'broker_asset_snapshot_save',snapshot:candidate,confirmed:true});const r=(reply as LedgerResponse&{broker_asset_snapshot?:EastmoneyRecord}).broker_asset_snapshot;if(!r||!sameEastmoney(validateEastmoney(r.snapshot),candidate))throw Error('保存结果未能核对，请重新读取后查看');if(ticket===epoch.current){writeAssetDisplay(cache,cacheKey,{scope,record:r});setState({scope,record:r});setDraft(null);setLoaded(true)}}catch(e){if(ticket===epoch.current)setError(e instanceof Error?e.message:'保存结果未核实，请重新读取')}finally{if(ticket===epoch.current)setBusy(false)}}
 const liveActive=useContext(AssetLiveContext);
 const quotePositions=useMemo(()=>eastmoneyQuotePositions(visible),[visible]);
 const market=useSnapshotQuotes(quotePositions,liveActive&&!!request&&!candidate);
 const data=candidate??visible,projected=data?eastmoneyMarketAccount(data,candidate?undefined:market,market.fx):undefined,amount=(v:string)=>masked?'••••':money(v),profit=(v:string)=>masked?'••••':signed(v);
 const date=(ms:number)=>new Intl.DateTimeFormat('zh-CN',{timeZone:'Asia/Shanghai',year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hour12:false}).format(ms);
 function cycle(key:typeof sort.key){setSort(s=>({key,direction:s.key===key?((s.direction+1)%3) as 0|1|2:1}))}
 return <WorkspaceEntryMenu enabled={!more} active={showMore} scope={scope} title="更多" onBack={closeMore} backLabel="返回东方财富资产"><div ref={panelPage.root} className="eastmoney-assets">
 <WorkspaceMenuEntry label="导入持仓资料" icon="file" order={10} disabled={!owner||!request}>
 <button disabled={!owner||!request||busy} onClick={()=>{try{chooseEastmoneyFile(owner!)}catch(e){setError(String(e))}}}>选择资产资料</button>
 {showMore&&error&&<p role="alert">{error}</p>}
 </WorkspaceMenuEntry>
 <WorkspaceMenuEntry label="资料来源" icon="file" order={20}>
{visible&&<div className="asset-source-description"><p>东方财富截图 · {date(visible.captured_ms)}。总资产、证券市值保留原图“万”的精度；可用金额不代替现金余额。</p><p>逐笔收益截至 {date(visible.positions.length?Math.min(...visible.positions.map(p=>p.performance_ms)):visible.captured_ms)}；持仓金额与数量截至 {date(visible.captured_ms)}。港股持仓保留原币，账户估值按公开汇率换算人民币；基准汇率取截图前最近已完成日线，可能与券商结算汇率不同。买入均价不能直接代替持仓收益成本。</p><p>这份资料不会自动感知后续成交、转账与分红；更新后可再次导入校准。</p></div>}
 <button disabled={!request||busy} onClick={()=>setRevision(v=>v+1)}>重新读取资料</button>
 </WorkspaceMenuEntry>
 <WorkspaceMenuAction label="本地账本" icon="book" order={30} onOpen={()=>{closeMore();onOpenLedger()}}/>

 {panel==='analysis'&&visible&&state&&request&&!candidate&&<EastmoneyAccountAnalysis scope={scope} account="eastmoney" eastmoneyRecord={state.record} request={request} resumeReading={panelPage.restored} masked={masked} onBack={()=>setPanel(null)} onOpenLedger={onOpenLedger}/>}
 {panel==='changes'&&data&&<section className="broker-detail-panel workspace-form-layout"><WorkspaceSectionHeading title="资产变动" onBack={()=>setPanel(null)} backLabel="返回东方财富资产"/><p>{date(data.captured_ms)}</p>{(data.withdrawal_reported||data.withdrawal_cny!==undefined)&&<div className="broker-allocation-row"><span>银证转出（人民币）</span><strong>{data.withdrawal_cny===undefined?'金额待补充':amount(data.withdrawal_cny)}</strong></div>}<div className="broker-allocation-row"><span>当日盈亏</span><strong className={masked?'':tone(data.daily_cny)}>{profit(data.daily_cny)}</strong></div>{data.positions.map(p=><div className="broker-allocation-row" key={p.symbol}><span>{p.name}</span><strong className={masked?'':tone(p.daily)}>{profit(p.daily)} {p.currency}</strong></div>)}</section>}
 <div hidden={showMore||!!panel}>{candidate&&<section className="em-import"><WorkspaceSectionHeading title="核对东方财富持仓" onBack={()=>setDraft(null)} backLabel="取消导入"/><p>{candidate.positions.filter(p=>Number(p.quantity)>0).length} 笔持仓 · {candidate.positions.filter(p=>Number(p.quantity)===0).length} 笔当日清仓 · {date(candidate.captured_ms)}</p><button disabled={busy} onClick={()=>void save()}>保存资产资料</button></section>}
 {data?<div className="confirmed-broker-page"><BrokerAssetSummary totalLabel="东方财富资产" total={projected?.total} currency="CNY" today={projected?.estimated?projected.today:data.daily_cny} todayLabel={projected?.estimated?"持仓今日盈亏":"今日盈亏"} holdings={projected?.securities} cash={data.available_cny} profit={projected?.floating} cashLabel="可用金额" scopeLabel={projected?marketUpdateLabel(projected,'更新 '+date(data.captured_ms)):''} masked={masked} onMask={()=>setMasked(v=>!v)} actions={<BrokerQuickActions onAnalysis={()=>{if(candidate){setError('请先核对并保存当前资料，再打开账户分析。');return}setPanel('analysis')}} onChanges={()=>setPanel('changes')} onTrade={onRecordTrade} refreshLabel="刷新行情" onRefresh={()=>{setRevision(v=>v+1);market.refresh()}} refreshing={busy||market.loading} onMore={e=>more?more.open(e.currentTarget):setLocalMore(true)}/>}/>
 {data.positions.every(p=>Number(p.quantity)===0)&&<section className="confirmed-asset-holdings"><header><h2>证券持仓(0)</h2></header><p>当前无持仓</p></section>}
 {([false,true] as const).flatMap(closed=>(['CNY','HKD'] as const).map(currency=>{const positions=data.positions.filter(p=>p.currency===currency&&(Number(p.quantity)===0)===closed);const rows=positions.map(p=>{const q=!candidate&&!closed?market.rows.find(r=>r.symbol===p.symbol):undefined,live=q?.state==='priced'?q:undefined,weightRate=currency==='CNY'?'1':market.fx?.rate(currency,'CNY'),weightValue=live?.marketValue&&weightRate?convertAmountExact(live.marketValue,weightRate):undefined;return ({id:p.symbol,name:p.name,symbol:p.symbol,venue:currency==='HKD'?'HK':'CN',currency,quantity:p.quantity,marketValue:live?.marketValue??p.market_value,price:live?.quote?.price??p.price??quotient(p.market_value,p.quantity)??'—',priceDetail:live?.quote?live.quote.source+' · '+live.quote.time:'资料价格',averageCost:p.buy_price,cost:'—',profit:live?.unrealized??p.profit,profitPercent:live?.profitPercent??p.profit_rate,today:live?(live.priceMovement??'—'):p.daily,todayPercent:live?live.todayPercent:p.daily_rate,todayDetail:live?.quote?'按已确认持仓与昨收估算 · '+live.quote.time:undefined,weight:projected?.estimated&&weightValue&&Number(projected.total)>0?(quotient(weightValue,projected.total,true)??'—'):p.weight})});return positions.length?<BrokerHoldingsTable key={currency+closed} title={(closed?'当日清仓股 · ':'')+(currency==='CNY'?'A股与ETF':'港股通')} summary={!closed?<HoldingsCurrencySummary currency={currency} value={market.totals[currency]} showProfit profit={holdingProfitTotal(rows,currency)} masked={masked}/>:undefined} masked={masked} rows={rows}/>:null}))}</div>:loaded?<section className="em-empty"><h2>东方财富资产</h2><p>从更多导入资产资料即可显示持仓。</p><button onClick={e=>more?more.open(e.currentTarget):setLocalMore(true)}>更多</button></section>:null}</div>{!panel&&!showMore&&!candidate&&projected?.reason&&<p role="status">{projected.reason}</p>}{!panel&&!showMore&&market.error&&<p role="status">行情暂不可用，已保留有时间记录的报价。</p>}{!showMore&&error&&<p role="alert">{error}</p>}</div></WorkspaceEntryMenu>
}
