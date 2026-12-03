import {sumMoney} from './fundSnapshot';
import {FundHoldingNavDetails} from './FundHoldingNavDetails';
import {FundValuationSources} from './FundValuationSources';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import {fundChannelName,type FundInstitution} from './fundInstitutions';
import {FundHoldingFields} from './FundHoldingFields';
import {formatWorkspaceTime} from './workspaceTime';
import {FundHoldingPerformance} from './FundHoldingPerformance';
import {FundProfitOrdersView} from './FundProfitOrdersView';
import {useContext,useEffect,useLayoutEffect,useRef,useState} from "react";
import type {LedgerResponse} from "./Ledger";
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {FundHoldingsView} from './FundAssetPageView';
import {useMobileBack} from './mobileBack';
import {FundWorkspaceContext} from './FundAssetWorkspace';
import {fundHoldingProfit,fundHoldingValue,fundHoldingSourceReport} from './fundSummaryRead';
type Projection={state:string;reason?:string;version?:string;projection?:{confirmed_shares:string;book_cost:string;realized_pnl:string;cash_dividend_entitlement?:string;confirmed_nav:string;nav_date_ms:number;input_fingerprint:string;version:string}};
export type FundHolding={owner:string;account:string;account_label:string;platform:string;catalog:string;fund:string;fund_code:string;fund_name:string|null;currency:string;orders:string[];pending_orders:number;projection:Projection};
type View={at_ms:number;holdings:FundHolding[];institutions:FundInstitution[]};
const reasons:Record<string,string>={no_confirmed_order:"尚无独立确认订单",missing_confirmed_value:"独立确认缺少金额",missing_confirmed_nav:"独立确认缺少净值",conflicting_confirmed_nav:"独立确认净值冲突",invalid_input:"投影输入无效",conflicting_source:"来源冲突",reversal_chain:"冲正链不完整",insufficient_shares:"确认份额不足",numeric:"数值计算被阻断"};
const platforms:Record<string,string>={southern:"南方基金",ccb:"建信基金",huaan:"华安基金",invesco_great_wall:"景顺长城基金",gf:"广发基金"};
export function FundHoldingsPanel({request,active:requestedActive,revision,embedded=false}:{request:(operation:Record<string,unknown>)=>Promise<LedgerResponse|undefined>;active:boolean;revision:number;embedded?:boolean}){
 const workspace=useContext(FundWorkspaceContext);
 const active=requestedActive&&(!workspace||workspace.activeSection===undefined||workspace.activeSection==='holdings');
 const [open,setOpen]=useState(embedded),[view,setView]=useState<View|null>(null),[error,setError]=useState(""),[busy,setBusy]=useState(false);
 const [platform,setPlatform]=useState(''),[selected,setSelected]=useState(''),[orders,setOrders]=useState<string|null>(null);
 const [filterMinimum,setFilterMinimum]=useState<number>();
 const listRoot=useRef<HTMLDivElement>(null),detailRoot=useRef<HTMLDetailsElement>(null);
 function changePlatform(value:string){
  const list=listRoot.current,main=list?.closest<HTMLElement>('.investment-main');
  // A shorter result must not clamp the current scroll and move the filter.
  // Keep only the runway needed by this viewport, not the full previous list.
  setFilterMinimum(value&&list&&main?Math.max(0,list.getBoundingClientRect().height-Math.max(0,main.scrollHeight-main.scrollTop-main.clientHeight)):undefined);
  setPlatform(value);
 }
 useEffect(()=>{if(!active||!platform)setFilterMinimum(undefined)},[active,platform]);
 useEffect(()=>{const resized=()=>setFilterMinimum(undefined);window.addEventListener('resize',resized);return()=>window.removeEventListener('resize',resized)},[]);
 const origin=useRef<{main:HTMLElement|null;scroll:number;label:string;key:string;focus:HTMLElement|null}|null>(null);
 function openHolding(h:FundHolding,trigger:HTMLButtonElement){
  const main=listRoot.current?.closest<HTMLElement>('.investment-main')??null;
  origin.current={main,scroll:main?.scrollTop??0,label:trigger.getAttribute("aria-label")??"",key:holdingKey(h),focus:trigger};
  setSelected(holdingKey(h));
 }
 useLayoutEffect(()=>{
  if(!active){origin.current=null;if(selected)setSelected('');setOrders(null);return;}
  if(selected){const element=detailRoot.current,main=element?.closest<HTMLElement>('.investment-main');if(element&&main){const top=main.querySelector('.investment-topbar')?.getBoundingClientRect().bottom??main.getBoundingClientRect().top;main.scrollTop+=element.getBoundingClientRect().top-top-16;}element?.querySelector<HTMLElement>('h2')?.focus({preventScroll:true});return;}
  const previous=origin.current;if(!previous)return;origin.current=null;
  if(previous.main?.isConnected)previous.main.scrollTop=previous.scroll;
  const target=previous.focus?.isConnected&&!previous.focus.closest('[hidden]')?previous.focus:[...listRoot.current?.querySelectorAll<HTMLButtonElement>('button')??[]].find(button=>button.dataset.fundHoldingKey===previous.key&&button.getAttribute('aria-label')===previous.label);
  target?.focus({preventScroll:true});
 },[selected,active]);

 const amount=(value:string|undefined)=>embedded&&workspace?.masked?'••••':value??'未知';
 useMobileBack(active&&embedded&&!!selected,()=>setSelected(''),40);
 const holdingKey=(h:FundHolding)=>JSON.stringify([h.owner,h.account,h.catalog,h.fund]);
 useEffect(()=>{if(view)setPlatform(previous=>view.holdings.some(row=>row.platform===previous)?previous:'')},[view]);
 const requestRef=useRef(request);requestRef.current=request;
 useEffect(()=>{
  setError("");
  if(!open||!active){setView(null);setBusy(false);return}
  let current=true;setBusy(true);
  void Promise.resolve().then(()=>requestRef.current({action:"fund_orders_view"})).then(result=>{
   if(!current)return;
   const value=result?.fund_orders_view;
   if(!value||!Array.isArray(value.holdings))throw new Error("未取得完整基金持仓读取结果");
   setView({at_ms:value.at_ms,holdings:value.holdings,institutions:result?.fund_institutions??[]});
  }).catch(e=>{if(current)setError(String(e))}).finally(()=>{if(current)setBusy(false)});
  return()=>{current=false};
 },[open,active,revision]);
 const filtered=view?.holdings.filter(row=>!platform||row.platform===platform)??[];
 const shown=selected?view?.holdings.filter(row=>holdingKey(row)===selected)??[]:embedded?[]:filtered;
 const source=embedded&&selected&&shown.length===1?fundHoldingSourceReport(workspace?.valuation,shown[0]):null;
 const sourceKey=source?JSON.stringify([selected,source.groupId,source.summary.fingerprint,source.summary.query.at_ms,source.summary.query.known_ms,source.summary.query.currency]):'';
 const navReading=useWorkspaceSourceReading<NonNullable<ReturnType<typeof fundHoldingSourceReport>>,HTMLDivElement>({active:active&&embedded&&!!selected,scope:JSON.stringify([revision,sourceKey])});
 const currentNavReading=source&&navReading.reading?.groupId===source.groupId&&navReading.reading.summary===source.summary?navReading.reading:null;
 useEffect(()=>setOrders(null),[active,revision,selected,sourceKey]);
 useEffect(()=>{if(selected&&view&&!view.holdings.some(row=>holdingKey(row)===selected)){origin.current=null;setSelected('');setOrders(null)}},[selected,view]);
 // The reader's estimated field aliases the official value for profit-basis matching; it is not an independent estimate.
 const holdingMarketColumns=(holding:FundHolding)=>{const value=fundHoldingValue(workspace?.valuation,holding);return {...value,estimated:value.confirmed??value.estimated}};
 const allAmounts=(view?.holdings??[]).map(h=>holdingMarketColumns(h).estimated);
 const holdingTotal=allAmounts.length&&allAmounts.every(v=>v!==undefined)&&new Set(view?.holdings.map(h=>h.currency)).size===1?sumMoney(allAmounts as string[]):null;
 const list=embedded?<div className="fund-holdings-list-layer" hidden={!!selected}><FundHoldingsView portfolioTotal={holdingTotal} rootRef={listRoot} masked={workspace?.masked} currencyLabel={[...new Set(filtered.map(row=>row.currency))].join(' / ')||'币种待读取'} platform={platform} onPlatform={changePlatform} minimumHeight={filterMinimum} platforms={[...new Set(view?.holdings.map(row=>row.platform)??[])].map(id=>({id,label:fundChannelName(id,view?.holdings.find(row=>row.platform===id)?.owner,view?.institutions)}))} rows={filtered.map(h=>({id:holdingKey(h),name:h.fund_name??'基金名称未提供',channel:`${fundChannelName(h.platform,h.owner,view?.institutions)} · ${h.account_label}`,currency:h.currency,...holdingMarketColumns(h),...fundHoldingProfit(workspace?.valuation,h,workspace?.performance),onOpen:event=>openHolding(h,event.currentTarget)}))}>{busy&&<p role="status">{view?'正在重读基金持仓；保留上次读取结果。':'正在读取基金持仓…'}</p>}{error&&<p role="alert">基金持仓读取失败：{error}。{view?'展示上次读取结果，当前状态待核对。':'保持未知。'}</p>}{!busy&&!error&&!filtered.length&&<p role="status">{view?'当前筛选没有基金确认持仓记录。':'尚未读取基金持仓。'}</p>}</FundHoldingsView></div>:null;
 return <div ref={navReading.root} style={{minWidth:0}}>{list}<details hidden={embedded&&(!selected||!!currentNavReading)} ref={detailRoot} className={embedded?'fund-holdings-embedded':undefined} aria-label="基金确认持仓清单" open={embedded||open} onToggle={e=>{if(!embedded)setOpen(e.currentTarget.open)}}>
  <summary hidden={embedded}>按精确账户审阅基金确认持仓</summary>{embedded&&<WorkspaceSectionHeading className="fund-holding-detail-heading" title="持仓详情" onBack={()=>setSelected('')} backLabel="返回基金持仓"/>}
  <details className="fund-holding-sources"><summary>持仓口径</summary>
  <p>同一账户、目录与基金的订单只展示一份持仓；不同账户分别保留。读取现有确认订单投影，不按来源声明或待确认申请增加份额，不据此推定范围总额。</p>
  <p>净值是独立订单确认中最后有效的净值及日期，不代表最新官方净值或实时估算。未确认订单数是待核对申请，不代表在途现金已结算。</p>
  </details>
  {view&&<><p>读取截至 {new Date(view.at_ms).toLocaleString('zh-CN')}</p>
   {embedded&&shown.map(h=><FundHoldingPerformance key={holdingKey(h)} holding={h} report={workspace?.valuation} performance={workspace?.performance} masked={workspace?.masked??false} onOrders={source?()=>setOrders(sourceKey):undefined}/>)}
   {embedded&&shown.map(h=><FundHoldingNavDetails key={holdingKey(h)} holding={h} report={workspace?.valuation} masked={workspace?.masked??false} onSource={source?button=>navReading.open(source,button):undefined}/>)}
   {embedded?shown.map(h=><FundHoldingFields key={holdingKey(h)} holding={h} channel={fundChannelName(h.platform,h.owner,view?.institutions)} masked={workspace?.masked??false} issue={h.projection.state==='ready'?null:`${h.projection.state==='blocked'?'持仓阻断':'持仓未知'}：${reasons[h.projection.reason??'']??'状态原因未识别，须复核'}`}/>):shown.length===0?<p role="status">当前筛选没有基金确认持仓记录；不代表平台基金余额为零或覆盖完整。</p>:
    <div className="table-scroll fund-holdings-scroll"><table className="fund-holdings-table" aria-label="精确账户基金持仓"><thead><tr><th>账户与基金</th><th>确认份额</th><th>账面成本</th><th>已实现盈亏</th><th>订单确认净值</th><th>未确认申请</th></tr></thead><tbody>{shown.map(h=>{
     const p=h.projection.state==="ready"?h.projection.projection:undefined;
     return <tr key={JSON.stringify([h.owner,h.account,h.catalog,h.fund])}><td><div className="asset-security-name"><strong>{h.fund_name??"基金名称未提供"}</strong><small>{h.fund_code} · {platforms[h.platform]??"平台未识别"} · {h.account_label}</small></div><details><summary>订单与投影来源</summary><p>精确账户 {h.account} · 目录 {h.catalog} · 基金身份 {h.fund}</p><p>精确订单 {h.orders.join("、")}</p><p>算法 {p?.version??h.projection.version??"未知"} · 指纹 {p?.input_fingerprint??"未知"}</p></details>{!p&&<p role="status">{h.projection.state==="blocked"?"持仓阻断":"持仓未知"}：{reasons[h.projection.reason??""]??"状态原因未识别，须复核"}</p>}</td><td>{amount(p?.confirmed_shares)}</td><td>{amount(p?.book_cost)} {h.currency}</td><td>{amount(p?.realized_pnl)} {h.currency}</td><td>{amount(p?.confirmed_nav)} {h.currency}<br/>{p?formatWorkspaceTime(p.nav_date_ms):"未知"}<br/>历史确认，外部未验证</td><td>{h.pending_orders} 笔<br/>不增加确认份额</td></tr>;
    })}</tbody></table></div>}
  </>}
 {busy&&<p role="status">{view?'正在重读基金持仓；保留上次读取结果。':'正在读取基金持仓…'}</p>}
 {error&&<p role="alert">基金持仓读取失败：{error}。{view?'展示上次读取结果，当前状态待核对。':'保持未知，关闭后重新展开可重读。'}</p>}
 {!busy&&!error&&!view&&<p role="status">尚未读取基金持仓，不能按零处理。</p>}
 {embedded&&selected&&!source&&<p role="status">本次估值来源尚未核实，计算订单暂不可读取。</p>}
 {active&&source&&orders===sourceKey&&<FundProfitOrdersView key={sourceKey} summary={source.summary} groupId={source.groupId} masked={workspace?.masked??false} request={operation=>requestRef.current(operation)} onBack={()=>setOrders(null)} backLabel="返回持仓详情"/>}
 </details>{currentNavReading&&<section ref={navReading.reader} className="fund-holding-nav-reader" aria-label="持仓净值与汇率来源"><WorkspaceSectionHeading title="净值与汇率来源" backLabel="返回持仓详情" onBack={navReading.close}/><FundValuationSources value={currentNavReading.summary.fund_portfolio!} groupId={currentNavReading.groupId} currency={currentNavReading.summary.query.currency} masked={workspace?.masked??false}/></section>}</div>;
}
