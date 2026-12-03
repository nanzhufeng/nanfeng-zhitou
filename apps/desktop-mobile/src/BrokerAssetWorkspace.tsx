import {WorkspaceEntryMenu,WorkspaceMenuEntry,WorkspaceMenuAction} from './WorkspaceEntryMenu';
import {useMobileBack} from './mobileBack';
import {EastmoneyAssets} from './EastmoneyAssets';
import {sumStatementAmounts} from './brokerStatement';
import {useAssetMore} from './AssetMoreContext';
import {assetMoney} from './assetMoney';
import {BrokerStatementAssets} from './BrokerStatementAssets';
import {BrokerCredentialsContext} from './BrokerTokenSettings';
import {useContext,useEffect,useRef,useState,type RefObject} from 'react';
import type {CurrencyReport} from './CurrencySummaryPanel';
import type {LedgerResponse,Snapshot} from './Ledger';
import type {BrokerAssetSource} from './AssetSourceContext';
import {WorkspaceIcon} from './WorkspaceIcon';
import {AssetSourceNavigationContext} from './AssetSourceContext';
import {BrokerAssetPageView} from './BrokerAssetPageView';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {CompanyName} from './ResearchIndexView';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {ResearchSelect} from './ResearchSelect';
import './asset-more-page.css';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';

type DisplayAccounts=Partial<Record<BrokerAssetSource,string>>;
function readAccounts(owner?:string):DisplayAccounts{
 if(!owner)return {};
 try{const v=JSON.parse(localStorage.getItem(`nanfeng.asset-display-accounts.v1:${owner}`)??'null');return v&&typeof v==='object'&&!Array.isArray(v)?Object.fromEntries(['ibkr','eastmoney'].filter(k=>typeof v[k]==='string').map(k=>[k,v[k]])):{};}catch{return {};}
}

function LocalBrokerAssetWorkspace({source,owner,current,request,assets,currency,more,onAnalysis,onOpenAccount,onOpenTerminal}:{accounts?:{id:string;currency:string;label?:string}[];source:BrokerAssetSource;owner?:string;current?:CurrencyReport|null;request?: (o:Record<string,unknown>)=>Promise<LedgerResponse>;assets:string|null;currency?:string;more:RefObject<HTMLDetailsElement|null>;onAnalysis:(section:'收益情况'|'资产情况'|'风险分析')=>void;onOpenAccount?:(id:string)=>void;onOpenTerminal?:(id:string)=>void}){
 const [display,setDisplay]=useState<{owner?:string;accounts:DisplayAccounts}>(()=>({owner,accounts:readAccounts(owner)})),[error,setError]=useState(''),[snapshot,setSnapshot]=useState<{key:string;value:Snapshot}|null>(null),[reading,setReading]=useState(false);
 const [readRevision,setReadRevision]=useState(0),[readFailure,setReadFailure]=useState<{key:string;message:string}|null>(null);
 const requestRef=useRef(request);requestRef.current=request;
 const morePage=useWorkspaceSourceReading<'more',HTMLDivElement>({active:true,scope:JSON.stringify([source,owner]),backPriority:30});
 const [masked,setMasked]=useState(false);
 const onSource=useContext(AssetSourceNavigationContext);
 const accountId=display.owner===owner?display.accounts[source]??'':'';
 const account=current?.rows.find(row=>row.account===accountId);
 const name=source==='ibkr'?'盈透':'东方财富';
 const snapshotKey=JSON.stringify([owner,accountId,current?.fingerprint]);
 const shownSnapshot=snapshot?.key===snapshotKey?snapshot.value:null;
 const readError=readFailure?.key===snapshotKey?readFailure.message:'';
 const holdingReading=useWorkspaceSourceReading<string,HTMLDivElement>({active:!!shownSnapshot,scope:JSON.stringify([source,snapshotKey])});
 const selectedPositions=shownSnapshot?.view.positions.filter(position=>position.instrument===holdingReading.reading)??[];
 const selectedPosition=selectedPositions.length===1?selectedPositions[0]:null;
 const selectedSecurity=shownSnapshot?.securities.find(security=>security.instrument===selectedPosition?.instrument);
 const amount=(value?:string|null)=>masked?'••••':value??'未知';
 useEffect(()=>{setDisplay({owner,accounts:readAccounts(owner)});setError('')},[owner]);
 useEffect(()=>{
  setSnapshot(null);if(!account||!requestRef.current){setReading(false);return;}let active=true;setReading(true);
  void Promise.resolve().then(()=>requestRef.current!({action:'read',account:account.account})).then(r=>{if(!active)return;const s=r.snapshot;if(!s||s.account.id!==account.account||s.account.currency!==account.currency||!Number.isSafeInteger(s.as_of_ms))throw Error('账户读回不一致');setSnapshot({key:snapshotKey,value:s});setReadFailure(null)}).catch(()=>{if(active)setReadFailure({key:snapshotKey,message:'账户持仓读取失败，请重试。'})}).finally(()=>{if(active)setReading(false)});
  return()=>{active=false};
 },[account,current?.fingerprint,owner,readRevision]);
 function choose(value:string){
  if(value&&!current?.rows.some(row=>row.account===value))return;
  const next={...(display.owner===owner?display.accounts:{}),[source]:value};
  try{if(owner)localStorage.setItem(`nanfeng.asset-display-accounts.v1:${owner}`,JSON.stringify(next));setDisplay({owner,accounts:next});setError('')}catch{setError('展示账户未能保存，请检查本机存储。');}
 }
 const sharedMore=useAssetMore(),moreVisible=sharedMore?.reading??!!morePage.reading;
 const accountAssets=account?.cash!=null&&account.holdings!=null?sumStatementAmounts([account.cash,account.holdings]):undefined;
 const selector=<label className="broker-account-selector">展示账户<ResearchSelect label={`${name}展示账户`} value={account?accountId:''} disabled={!current} onValueChange={choose}><option value="">选择本地账户</option>{current?.rows.map(row=><option key={row.account} value={row.account} disabled={Object.entries(display.accounts).some(([key,id])=>key!==source&&id===row.account)}>{row.label} · {row.currency}</option>)}</ResearchSelect></label>;
 return <WorkspaceEntryMenu enabled={!sharedMore} active={moreVisible} scope={JSON.stringify([owner,source])} title="更多" onBack={morePage.close} backLabel="返回资产"><div ref={morePage.root}>
 <WorkspaceMenuAction label="资产变动" icon="trend" order={10} disabled={!account||!onOpenTerminal} onOpen={()=>{sharedMore?.close();morePage.close();if(account)onOpenTerminal?.(account.account)}}/>
 <WorkspaceMenuAction label="结单与归档" icon="file" order={20} disabled={!account||!onOpenAccount} onOpen={()=>{sharedMore?.close();morePage.close();if(account)onOpenAccount?.(account.account)}}/>
 {([['收益情况','收益分析','trend'],['资产情况','配置分析','asset'],['风险分析','风险分析','shield']] as const).map(([id,label,icon],i)=><WorkspaceMenuAction key={id} label={label} icon={icon} order={30+i} onOpen={()=>{sharedMore?.close();morePage.close();onAnalysis(id)}}/>)}
 <WorkspaceMenuEntry label="账户与口径" icon="building" order={40}>
{selector}<p>展示账户仅对应本地账本，未验证券商归属。分析沿已确认统计范围；缺少有效行情时，证券市值保持未知。</p>{account&&<WorkspaceRecordFields rows={[["展示账户",account.label],["币种",account.currency],["汇总时点",current?new Date(current.query.at_ms).toLocaleString('zh-CN'):'—']]}/>}{account?.issues?.length?<p role="status">来源缺口：{account.issues.map(issue=>issue==='missing_quote'?'缺少有效行情':'来源待核对').join('；')}</p>:null}</WorkspaceMenuEntry><div hidden={moreVisible}><div ref={holdingReading.root} className="broker-asset-workspace"><div hidden={!!selectedPosition}><BrokerAssetPageView sourceNavigation={null} name={name} currency={account?.currency} total={accountAssets} totalCurrency={account?.currency} scopeLabel={account?.label??"尚未选择账户"} masked={masked} onMask={()=>setMasked(value=>!value)}  accountAssets={accountAssets} holdings={account?.holdings} cash={account?.cash}
  actions={<><button type="button" onClick={()=>onAnalysis('资产情况')}><WorkspaceIcon name="asset"/><span>资产分析</span></button><button type="button" onClick={event=>sharedMore?sharedMore.open(event.currentTarget):morePage.open('more',event.currentTarget)}><WorkspaceIcon name="more"/><span>更多</span></button></>}
  rows={(shownSnapshot?.view.positions??[]).map(position=>{const security=shownSnapshot?.securities.find(s=>s.instrument===position.instrument);return {id:position.instrument,name:security?.name??'证券标识待核对',symbol:security?.symbol??position.instrument,quantity:position.settled_quantity,quantityDetail:`已交收；未交收 ${position.unsettled_quantity}`,marketValue:'—',price:'—',cost:position.book_cost,profit:'—',profitDetail:`已实现 ${assetMoney(position.realized_pnl)}`,today:'—',weight:'—',onOpen:event=>holdingReading.open(position.instrument,event.currentTarget)}})}
  status={<>{error&&<p role="alert">{error}</p>}{readError&&<section className="broker-read-recovery workspace-form-layout" aria-label="持仓读取恢复" aria-busy={reading}><p role={reading?"status":"alert"}>{reading?"正在重新读取账户持仓…":readError}</p><WorkspaceFormActions><button type="button" disabled={reading||!account} onClick={()=>{if(account&&!reading)setReadRevision(value=>value+1)}}>重试读取持仓</button></WorkspaceFormActions></section>}{reading?(!readError&&<p role="status">正在读取账户持仓…</p>):!account?<>{selector}<p>请先选择此页面展示的本地账户。</p></>:!shownSnapshot?(!readError&&<p>尚未取得当前账户的持仓来源。</p>):!shownSnapshot.view.positions.length?<p>当前账本没有证券持仓记录；不代表券商资产已完整归档。</p>:null}</>}
 /></div>{selectedPosition&&shownSnapshot&&<section ref={holdingReading.reader} className="broker-holding-reading workspace-record-body" aria-label="证券持仓详情">
  <WorkspaceSectionHeading title="证券持仓详情" onBack={holdingReading.close} backLabel="返回证券持仓"/>
  <CompanyName name={selectedSecurity?.name??'证券标识待核对'} symbol={selectedSecurity?.symbol??selectedPosition.instrument}/>
  <WorkspaceRecordFields rows={[
   ['展示账户',shownSnapshot.account.label],['币种',shownSnapshot.account.currency],
   ['已交收数量',amount(selectedPosition.settled_quantity)],['未交收数量',amount(selectedPosition.unsettled_quantity)],
   ['账面均价',amount(selectedPosition.average_cost)],['账面成本',amount(selectedPosition.book_cost)],
   ['已实现盈亏',amount(selectedPosition.realized_pnl)],['证券市值',amount()],
   ['现价',amount()],['累计盈亏',amount()],['今日盈亏',amount()],['持仓占比',amount()]
  ]}/>
  <p>数量、成本与已实现盈亏来自本地账本。尚未取得匹配的行情资料，市值、当日及累计盈亏保持未知。</p>
  <details className="broker-holding-source"><summary>读取来源</summary><WorkspaceRecordFields rows={[
   ['读取时点',new Date(shownSnapshot.as_of_ms).toLocaleString('zh-CN')],['账户标识',shownSnapshot.account.id],['证券标识',selectedPosition.instrument]
  ]}/></details>
  {account&&onOpenAccount&&<WorkspaceFormActions><button type="button" onClick={()=>{holdingReading.close();onOpenAccount(account.account)}}>查看账户与来源</button></WorkspaceFormActions>}
 </section>}</div></div></div></WorkspaceEntryMenu>;
}

export function BrokerAssetWorkspace(props:Parameters<typeof LocalBrokerAssetWorkspace>[0]){
 const channel=useContext(BrokerCredentialsContext);
 const [mode,setMode]=useState('券商报表');
 useEffect(()=>setMode('券商报表'),[channel?.scope,props.source]);
 const closeTrade=()=>setMode('券商报表');useMobileBack(mode==='记录交易',closeTrade,45);
 if(mode==='记录交易')return <section className="workspace-form-layout broker-detail-panel"><WorkspaceSectionHeading title="记录交易" onBack={closeTrade} backLabel="返回资产"/><h3>选择记账账户</h3><nav className="broker-trade-accounts">{props.accounts?.map(a=><button key={a.id} disabled={!props.onOpenTerminal} onClick={()=>props.onOpenTerminal?.(a.id)}>{a.label??props.current?.rows.find(r=>r.account===a.id)?.label??'账户'} · {a.currency}</button>)}</nav>{!props.accounts?.length&&<p>尚未建立记账账户，请在账户管理中添加后记录交易。</p>}</section>;
 if(props.source==='eastmoney'&&mode!=='本地账本')return <EastmoneyAssets owner={props.owner} request={props.request} onRecordTrade={()=>setMode('记录交易')} onOpenLedger={()=>setMode('本地账本')}/>;
 if(props.source==='eastmoney')return <><WorkspaceSectionHeading title="本地账本" onBack={()=>setMode('券商报表')} backLabel="返回东方财富资产"/><LocalBrokerAssetWorkspace {...props}/></>;
 if(props.source!=='ibkr'||!channel?.month)return <LocalBrokerAssetWorkspace {...props}/>;
 return <>{mode==='券商报表'?<BrokerStatementAssets key={channel.scope} request={props.request} onRecordTrade={()=>setMode('记录交易')} onOpenLedger={()=>setMode('本地账本')}/>:<><WorkspaceSectionHeading title="本地账本" onBack={()=>setMode('券商报表')} backLabel="返回盈透资产"/><LocalBrokerAssetWorkspace {...props}/></>}</>;
}
