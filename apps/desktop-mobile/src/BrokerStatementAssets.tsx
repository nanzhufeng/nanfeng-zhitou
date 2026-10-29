import {writeAssetDisplay} from './assetDisplayUpdates';
import {useIbkrScreenshot} from './useIbkrScreenshot';
import {IbkrScreenshotView} from './IbkrScreenshotView';
import {BrokerQuickActions} from './BrokerQuickActions';
import {assetMoney} from './assetMoney';
import {AssetDisplaySession} from './AssetDisplaySession';
import {useAssetMore} from './AssetMoreContext';
import {useContext,useEffect,useMemo,useRef,useState} from 'react';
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
export function BrokerStatementAssets({request,onOpenLedger,onRecordTrade}:{request?:Read;onOpenLedger?:()=>void;onRecordTrade?:()=>void}){
 const [panel,setPanel]=useState<'analysis'|'changes'|null>(null);useMobileBack(!!panel,()=>setPanel(null),40);
 const channel=useContext(BrokerCredentialsContext),scope=channel?.scope??'';
 const surfaceActive=useContext(AssetLiveContext),[pricing,setPricing]=useState(true);
 const readRef=useRef(request);readRef.current=request;
 const channelRef=useRef(channel);channelRef.current=channel;
 type Display={scope:string;raw:MonthRaw;data:StatementDisplay};
 const cache=useContext(AssetDisplaySession),cacheKey='ibkr:'+scope;
 const remembered=cache?.get(cacheKey) as Display|undefined;
 const [state,setState]=useState<{scope:string;generation:number;view:MonthView;raws:MonthRaw[]}|null>(null),[selected,setSelected]=useState(remembered?.raw.id??''),[value,setValue]=useState<Display|null>(remembered??null),[busy,setBusy]=useState(false),[error,setError]=useState(''),[revision,setRevision]=useState(0),[masked,setMasked]=useState(false),[download,setDownload]=useState(false),[details,setDetails]=useState(false);
 const current=state?.scope===scope?state:null,targetRaw=current?.raws.find(r=>r.id===selected);
 const display=request&&value?.scope===scope?value:null,raw=display?.raw,data=display?.data;
 useEffect(()=>{const saved=cache?.get(cacheKey) as Display|undefined;setSelected(saved?.raw.id??'');setValue(saved??null);setState(null);setError('');setDownload(false);setDetails(false)},[scope,cache]);
 useEffect(()=>{let live=true;const c=channelRef.current;if(!c?.month||!request)return;setBusy(true);setError('');
  void c.month({action:'status'}).then(reply=>{if(!live)return;const raws=statementArchives(reply.view);writeAssetDisplay(cache,'ibkr-accounts:'+scope,[...new Set(raws.map(r=>r.account))]);setState({scope,generation:revision,view:reply.view,raws});setSelected(id=>{const old=current?.raws.find(r=>r.id===id);if(old&&current?.raws.find(r=>r.account===old.account)?.id===id)return raws.find(r=>r.account===old.account)?.id??id;return raws.some(r=>r.id===id)?id:raws.length&&new Set(raws.map(r=>r.account)).size===1?raws[0].id:''});}).catch(()=>{if(live)setError('更新暂未完成，已保留上次资产。')}).finally(()=>{if(live)setBusy(false)});return()=>{live=false};
 },[scope,revision,!!request,cache]);
 useEffect(()=>{let live=true;if(!targetRaw||!current||current.generation!==revision||!readRef.current)return;setBusy(true);setError('');
  const read=readRef.current,c=channelRef.current,expected=targetRaw;
  async function obtain(){let source=current!.view.source;
   for(let attempt=0;attempt<2;attempt++){try{const reply=await read({action:'broker_month_statement_read',raw_id:expected.id,source});const v=(reply as LedgerResponse&{broker_statement?:StatementDisplay}).broker_statement;if(!v)throw Error('BROKER_STATEMENT_MISSING');validateStatement(v,expected);return v}catch(e){if(attempt||!c?.month||!/BROKER_MONTH_SOURCE_MISMATCH/.test(String(e)))throw e;const refreshed=await c.month({action:'status'});const raws=statementArchives(refreshed.view);if(!raws.some(r=>r.id===expected.id&&r.sha256===expected.sha256&&r.account===expected.account))throw Error('BROKER_SOURCE_REMOVED');source=refreshed.view.source;}}
   throw Error('BROKER_STATEMENT_MISSING');
  }
  void obtain().then(v=>{if(!live)return;const next={scope,raw:expected,data:v};writeAssetDisplay(cache,cacheKey,next);setValue(next);}).catch(()=>{if(live)setError(display?'更新暂未完成，已保留上次资产。':'报表读取失败，请重试。')}).finally(()=>{if(live)setBusy(false)});return()=>{live=false};
 },[scope,targetRaw?.id,current?.view.source,current?.generation,revision,!!request,cache]);
 function back(){setDownload(false);setRevision(v=>v+1)}
 useMobileBack(download,back,35);
 const verified=useMemo(()=>data&&raw?validateStatement(data,raw):null,[data,raw]);
 const observation=useIbkrScreenshot(scope,channel?.owner??'',raw?.account??'',request);
 const snapshot=observation.snapshot;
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
 return <><section hidden={!moreVisible} className="asset-more-page workspace-form-layout" aria-label="盈透更多">{!more&&<WorkspaceSectionHeading title="更多" onBack={closeMore} backLabel="返回盈透资产"/>}<nav aria-label="盈透管理"><button type="button" disabled={!raw||!request||observation.busy} onClick={observation.choose}>导入最新持仓与本金</button><button type="button" data-action="report" aria-pressed={pricing} disabled={!verified||!latest} onClick={()=>{setPricing(v=>!v);closeMore()}}><WorkspaceIcon name="file"/><span>{pricing?'查看报表':'查看行情'}</span></button><button type="button" onClick={()=>document.getElementById('ibkr-import-records')?.scrollIntoView({block:'center'})}><WorkspaceIcon name="file"/><span>导入记录</span></button><button type="button" disabled={!channel?.month||busy} onClick={()=>{closeMore();setDownload(true)}}><WorkspaceIcon name="sync"/><span>更新月报与自动更新</span></button>{onOpenLedger&&<button type="button" onClick={()=>{closeMore();onOpenLedger()}}><WorkspaceIcon name="file"/><span>本地账本</span></button>}</nav>
 {observation.candidate&&<section aria-label="核对盈透资产"><h3>核对持仓与本金</h3><p>账户 ••••{observation.candidate.account.slice(-4)} · {observation.candidate.positions.length} 笔 · USD</p><p>本金 {masked?'••••':assetMoney(observation.candidate.principal.amount)}。确认将这份截图用于当前账户的资产显示。</p>{observation.candidate.account_summary&&<p>账户总值 {masked?'••••':assetMoney(observation.candidate.account_summary.net_asset)} USD · 杠杆 {masked?'••••':observation.candidate.account_summary.leverage??'—'} 倍 · 账户截图 {observation.candidate.account_summary.source_time}</p>}{observation.candidate.account_summary?.cash_balance!==undefined&&<p>现金 {masked?'••••':assetMoney(observation.candidate.account_summary.cash_balance)} USD</p>}{observation.candidate.account_summary?.day_profit!==undefined&&<p>今日盈亏 {masked?'••••':assetMoney(observation.candidate.account_summary.day_profit)} USD</p>}<button disabled={observation.busy} onClick={()=>void observation.save()}>保存资产资料</button><button disabled={observation.busy} onClick={observation.cancel}>返回</button></section>}
 {snapshot&&<details><summary>最新持仓与本金来源</summary><p>用户提供的券商截图 · {snapshot.source_date??'日期未提供'} {snapshot.source_time}。本金为用户确认的期初净资产加净流入；统计区间未提供。</p><p>{snapshot.account_summary?'账户总值与持仓分别采用各自截图。':'持仓截图未提供账户总值。'}{snapshot.account_summary?.cash_balance===undefined?'现金采用同账户报表中标明日期的余额；无来源时保持未知。':'现金余额来自账户截图。'}持仓浮动盈亏不代表账户累计收益。</p></details>}
 {snapshot?.performance&&<details><summary>另一张截图的日收益与占比</summary><p>截图 {snapshot.performance.source_time} · 证券市值 {masked?'••••':assetMoney(snapshot.performance.securities_value)} USD · 持仓盈亏 {masked?'••••':assetMoney(snapshot.performance.holding_profit)} USD。与持仓截图分别保留，不合并为同一时点；原图占比的计算分母未提供。</p>{snapshot.performance.positions.map(p=><div key={p.symbol} className="broker-allocation-row"><span>{p.symbol}</span><span>当日 {masked?'••••':assetMoney(p.day_profit)} USD / {masked?'••••':p.day_percent+'%'} · 占比 {masked?'••••':p.reported_weight_percent+'%'}</span></div>)}</details>}
 {observation.error&&<p role="alert">{observation.error}</p>}
 <label id="ibkr-import-records">历史月报<select aria-label="盈透报表" disabled={busy} value={selected} onChange={e=>{setValue(null);setSelected(e.target.value)}}><option value="">{current?.raws.length?'选择账户与月份':'暂无可用报表'}</option>{current?.raws.map(r=><option value={r.id} key={r.id}>{r.period} · ••••{r.account.slice(-4)} · v{r.version}</option>)}</select></label>
 {data&&raw&&nav&&<details aria-label="盈透报表来源"><summary>报表来源与明细</summary>{verified&&!data.cash_available&&<p>现金数据缺失，请核对报表。</p>}<WorkspaceRecordFields rows={[["来源",'IBKR Flex XML'],['账户',`••••${raw.account.slice(-4)}`],['期间',`${nav.from_date} — ${nav.to_date}`],['下载时间',new Date(raw.downloaded_ms).toLocaleString('zh-CN')],['期初净值',masked?'••••':`${shown(nav.starting.amount)} ${nav.base_currency}`]]}/><p>持仓与现金截至 {raw.period} 月末；后续交易未计入，行情可能延迟。</p>{!masked&&data.cash_balances.map(c=><p key={c.currency}>{c.currency==='BASE_SUMMARY'?nav.base_currency:c.currency}：现金 {shown(c.ending)}；已交收 {c.settled==null?'未提供':shown(c.settled)}</p>)}</details>}</section>
{panel&&<section className="broker-detail-panel workspace-form-layout"><WorkspaceSectionHeading title={panel==='analysis'?'资产分析':'资产变动'} onBack={()=>setPanel(null)} backLabel="返回盈透资产"/>{snapshot&&pricing?<><h3>{panel==='analysis'?'证券配置':'资产来源'}</h3>{panel==='analysis'?snapshot.positions.map(p=><div className="broker-allocation-row" key={p.symbol}><span>{p.name}</span><strong>{masked?'••••':valuationWeight(p.market_value,snapshot.securities_value)}</strong></div>):<p>当前为截图持仓；未提供交易和现金流水，不能据此推算账户累计收益。</p>}</>:panel==='analysis'?<><h3>证券配置</h3>{['USD','HKD','CNY'].map(c=>{const group=positions.filter(p=>p.currency===c),total=sumStatementAmounts(group.map(p=>p.position_value));return group.length?<div key={c}><h4>{c}</h4>{group.map(p=><div className="broker-allocation-row" key={p.stable_id}><span>{p.description??p.symbol}</span><strong>{masked?'••••':valuationWeight(p.position_value,total)}</strong></div>)}</div>:null})}</>:nav&&<><p>{nav.from_date} — {nav.to_date}</p><WorkspaceRecordFields rows={[["期初资产",masked?'••••':assetMoney(nav.starting.amount)+' '+nav.base_currency],["期末资产",masked?'••••':assetMoney(nav.ending.amount)+' '+nav.base_currency],["期间成交",String(data?.source.trades.length??0)],["现金流水",String(data?.source.cash_flows.length??0)]]}/></>}</section>}
<div hidden={moreVisible||!!panel}>{snapshot&&pricing?<IbkrScreenshotView reportCash={cash&&raw&&nav?{account:raw.account,currency:nav.base_currency,amount:cash.ending,date:nav.to_date.replace(/^(\d{4})(\d{2})(\d{2})$/,'$1-$2-$3')}:undefined} snapshot={snapshot} masked={masked} onMask={()=>setMasked(v=>!v)} actions={<BrokerQuickActions onAnalysis={()=>setPanel('analysis')} onChanges={()=>setPanel('changes')} onTrade={onRecordTrade} onRefresh={observation.refresh} refreshing={observation.busy} onMore={event=>more?more.open(event.currentTarget):setDetails(true)}/>}/>:!data?<section className="confirmed-asset-summary workspace-form-layout" aria-busy={busy}>{error?<p role="alert">{error}</p>:busy?<p role="status">正在打开盈透资产…</p>:<p>暂无可用月报，请从更多下载。</p>}<WorkspaceFormActions><button type="button" onClick={()=>setRevision(v=>v+1)}>重试</button><button type="button" data-action="more" onClick={event=>more?more.open(event.currentTarget):setDetails(true)}><WorkspaceIcon name="more"/><span>更多</span></button></WorkspaceFormActions></section>:<BrokerAssetPageView name="盈透" totalLabel={currentEstimate!==null?"资产估算":"报表期末资产"} accountAssetsLabel="报表净值" holdingsLabel="证券市值" todayLabel="持仓日变动估算" rowTodayLabel="日收益" priceLabel={pricing?"参考价 / 报表成本":"报表价格 / 成本"} profitLabel="持仓浮动盈亏" total={currentEstimate??nav?.ending.amount} totalCurrency={nav?.base_currency} scopeLabel={raw?raw.period:'尚未读取报表'} currency={nav?.base_currency} currencyLabel={undefined} masked={masked} onMask={()=>setMasked(v=>!v)} sourceNavigation={null} accountAssets={nav?.ending.amount} holdings={estimate?.holdings!=null?shown(estimate.holdings):holdings} today={estimate?.priceMovement!=null?shown(estimate.priceMovement):undefined} cash={cash?.ending} cashLabel="报表期末现金"
  actions={<BrokerQuickActions onAnalysis={()=>setPanel('analysis')} onChanges={()=>setPanel('changes')} onTrade={onRecordTrade} onRefresh={()=>{setRevision(v=>v+1);quotes.refresh()}} refreshing={busy} onMore={event=>more?more.open(event.currentTarget):setDetails(true)}/>}


  rows={positions.map((p,i)=>{const e=estimate?.rows[i],priced=e?.state==='priced';return {id:p.stable_id,name:p.description??p.symbol,symbol:p.symbol,venue:statementQuoteSecurity(p)?.venue??p.listing_exchange??undefined,currency:p.currency,quantity:p.quantity,marketValue:`${priced?shown(e.marketValue!):p.position_value} ${p.currency}${pricing&&!priced?'（报表）':''}`,price:`${priced?e.quote!.price:p.mark_price} ${p.currency}`,priceDetail:priced?`${e.quote!.time} · ${e.quote!.source}`:pricing?e?.reason??'报表参考价':undefined,cost:p.cost_basis_money==null?'成本未提供':`成本 ${p.cost_basis_money} ${p.currency}`,profit:priced?(e.unrealized===undefined?'—':shown(e.unrealized)):p.unrealized_pnl??'—',today:priced&&e.priceMovement!==undefined?shown(e.priceMovement):'—',weight:priced&&estimate?.holdings?valuationWeight(e.marketValue!,estimate.holdings):'—'}})}
  status={<>{error&&<p role="alert">{error}</p>}{!busy&&!error&&!current?.raws.length&&<p>暂无月报，请从「更多」下载。</p>}{quotes.error&&<p role="status">{quotes.error}</p>}{estimate&&!estimate.complete&&pricing&&<p role="status">部分持仓缺少报价，合计保留报表值。</p>}</>}/>}</div></>;
}
