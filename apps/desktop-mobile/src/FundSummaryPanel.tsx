import {useContext,useEffect,useLayoutEffect,useRef,useState} from 'react';
import type {CurrencyReport} from './CurrencySummaryPanel';
import type {LedgerResponse} from './Ledger';
import {FundPortfolioScopePanel,type ScopeInventory} from './FundPortfolioScopePanel';
import {fundSummaryValue} from './fundSummaryRead';
import {FundSummaryView} from './FundAssetPageView';
import {AssetSourceNavigationContext} from './AssetSourceContext';
import {FundWorkspaceContext} from './FundAssetWorkspace';
import {AssetVisualizations} from './AssetOverview';
import {FundValuationSources} from './FundValuationSources';
import {FundProfitOrdersView} from './FundProfitOrdersView';
import {WorkspacePanel} from './WorkspacePanel';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './workspace-form-sections.css';
import {currentFundProfit,fundProfitDate,type FundProfit} from './fundProfitRead';
import {FundProfitSourcesView} from './FundProfitSourcesView';

export function FundSummaryPanel({request,revision,active,owner,currency,showSources,onBack,scopeRequest,readonly=true}:{request:(o:Record<string,unknown>)=>Promise<LedgerResponse|undefined>;revision:number;active:boolean;owner?:string;currency?:string;showSources:boolean;onBack:()=>void;scopeRequest?:(o:Record<string,unknown>)=>Promise<LedgerResponse|undefined>;readonly?:boolean}){
 const [inventory,setInventory]=useState<ScopeInventory|null>(null),[scope,setScope]=useState(''),[selectedCurrency,setCurrency]=useState(currency??'CNY'),[report,setReport]=useState<CurrencyReport|null>(null),[error,setError]=useState(''),[loading,setLoading]=useState(false);
 const [reportKey,setReportKey]=useState(''),[scopeRevision,setScopeRevision]=useState(0),[manageVisible,setManageVisible]=useState(false),[scopeDirty,setScopeDirty]=useState(false);
 const [profit,setProfit]=useState<FundProfit|null>(null);
 const [orders,setOrders]=useState<{fingerprint:string;groupId:string;at:number;known:number}|null>(null);
 useEffect(()=>setOrders(null),[active,owner,scope,selectedCurrency,revision]);
 const explicitScope=useRef<string|null>(null);
 useEffect(()=>{explicitScope.current=null},[owner]);
 const readingKey=JSON.stringify([owner,revision,scopeRevision,scope,selectedCurrency]);
 const workspace=useContext(FundWorkspaceContext),onSource=useContext(AssetSourceNavigationContext);
 const [localMasked,setLocalMasked]=useState(false);
 const requestRef=useRef(request);requestRef.current=request;
 useEffect(()=>{setCurrency(currency??'CNY')},[currency]);
 useEffect(()=>{
  if(!active)return;let current=true;setInventory(null);setReport(null);setError('');
  void Promise.resolve().then(()=>requestRef.current({action:'summary_scope_view'})).then(r=>{if(!current)return;const value=r?.summary_scope_inventory;if(!value)throw Error('未取得统计范围');if(owner&&value.scopes.some(s=>s.owner!==owner))throw Error('统计范围身份不一致');setInventory(value);const selected=explicitScope.current;if(selected!==null){const exists=value.scopes.some(s=>s.id===selected);setScope(exists?selected:'');if(selected&&!exists)setError('所选统计范围未能核实，请重新选择。')}else setScope(previous=>value.scopes.some(s=>s.id===previous)?previous:value.scopes.length===1?value.scopes[0].id:'')}).catch(()=>{if(current)setError('统计范围读取失败，请重新进入基金页。')});
  return()=>{current=false};
 },[active,revision,scopeRevision,owner]);
 useEffect(()=>{
  setReport(null);setProfit(null);if(!active||!scope||!inventory?.scopes.some(s=>s.id===scope)){setLoading(false);return;}
  let current=true;setLoading(true);setError('');const at=Date.now();
  void Promise.resolve().then(()=>requestRef.current({action:'summary_read',query:{currency:selectedCurrency,at_ms:at,known_ms:0,market_offset:480,market_max_age:300000,fx_max_age:300000,valuation_policy:'fund_session_instant_v5',fund_scope:{id:scope,nav_max_age_ms:7*86400000}}})).then(r=>{if(!current)return;const value=r?.summary;if(!value||value.query.fund_scope?.id!==scope||value.query.currency!==selectedCurrency||value.query.at_ms!==at||value.fund_portfolio?.scope.id!==scope||owner&&value.fund_portfolio.scope.owner!==owner)throw Error('基金资产范围无法核实');setReportKey(readingKey);setReport(value);setProfit(currentFundProfit(value,r?.summary_fund_performance))}).catch(()=>{if(current)setError('基金资产读取失败，金额保持未知。')}).finally(()=>{if(current)setLoading(false)});
  return()=>{current=false};
 },[active,inventory,scope,selectedCurrency,owner,revision,scopeRevision]);
 const currentReport=reportKey===readingKey&&active?report:null;
 const currentProfit=currentFundProfit(currentReport,profit);
 const publishPerformance=workspace?.onPerformance;
 useLayoutEffect(()=>{publishPerformance?.(currentProfit);return()=>publishPerformance?.(null)},[publishPerformance,currentProfit]);
 const publish=workspace?.onValuation;
 useLayoutEffect(()=>{publish?.(currentReport);return()=>publish?.(null)},[publish,currentReport]);
 const values=fundSummaryValue(currentReport,scope,selectedCurrency);
 return <div className={`fund-summary-reading ${showSources?'fund-sources-reading workspace-form-layout':''}`} aria-label="基金市值与收益">
  {showSources?<><WorkspaceSectionHeading title="来源与口径" onBack={onBack} backLabel="返回基金汇总"/><div className="fund-summary-scope workspace-form-fields"><label>统计范围<select aria-label="基金统计范围" value={scope} disabled={scopeDirty} onChange={e=>{if(scopeDirty)return;explicitScope.current=e.target.value;setScope(e.target.value)}}><option value="">{inventory?.scopes.length?'请选择已确认范围':'暂无已确认范围'}</option>{inventory?.scopes.map(s=><option key={s.id} value={s.id}>{s.label}</option>)}</select></label><label>显示币种<select aria-label="基金显示币种" value={selectedCurrency} onChange={e=>setCurrency(e.target.value)}>{['CNY','USD','HKD'].map(code=><option key={code}>{code}</option>)}</select></label></div><WorkspaceFormActions><button type="button" aria-expanded={manageVisible} onClick={()=>setManageVisible(value=>!value)}>{manageVisible?'收起范围管理':'管理已确认统计范围'}</button></WorkspaceFormActions>{currentReport?.fund_portfolio&&<FundValuationSources value={currentReport.fund_portfolio} currency={selectedCurrency} masked={workspace?.masked??localMasked}/>}<p>基金市值不含现金和券商资产；在途、冲突及汇率缺口保留未知。</p></>:<FundSummaryView masked={workspace?.masked??localMasked} onMask={workspace?.onMask??(()=>setLocalMasked(value=>!value))} total={currentReport?.status==='complete_estimate'?currentReport.total:null} currency={selectedCurrency} scopeLabel="合计" sourceNavigation={null} fundAssets={values.confirmed??values.estimated} fundAssetsLabel={values.confirmed!==null?'确认市值':'持仓金额'} held={currentProfit?.held??undefined} cumulative={currentProfit?.cumulative??undefined} latest={currentProfit?.latest??undefined} latestDate={fundProfitDate(currentProfit?.latest_period)}/>}
  <WorkspacePanel active={showSources&&manageVisible}><div className="fund-scope-editor"><FundPortfolioScopePanel embedded key={`scope-editor:${owner}`} readonly={readonly||!scopeRequest} scopeId={scope} initialInventory={inventory} onDraftChange={setScopeDirty} active={showSources&&manageVisible} onSelect={id=>{explicitScope.current=id;setScope(id);setScopeRevision(value=>value+1)}} request={async operation=>{if(['summary_scope_view','account_principal_history','fund_calendar_observation_receipt'].includes(String(operation.action)))return requestRef.current(operation);if(readonly||!scopeRequest||!['summary_scope_prepare','summary_scope_finish','account_principal_record','fund_calendar_observation_record'].includes(String(operation.action)))throw Error('当前资料只读，无法修改统计范围。');return scopeRequest(operation)}}/></div></WorkspacePanel>
  <p role={error?'alert':'status'}>{error||(loading?'正在核对基金资产来源…':!scope?(showSources?'':'请在更多 → 来源与口径中选择基金统计范围。'):values.reason)}</p>
  {showSources&&currentReport&&<FundProfitSourcesView report={currentReport} profit={currentProfit} masked={workspace?.masked??localMasked} onOrders={groupId=>{if(currentProfit)setOrders({fingerprint:currentProfit.summary_fingerprint,groupId,at:currentProfit.at_ms,known:currentProfit.known_ms})}}/>}
  {showSources&&currentReport&&<small>资产时点 {new Date(currentReport.query.at_ms).toLocaleString('zh-CN')} · 净值最长时效 7 天 · 未纳入 {currentReport.fund_portfolio?.excluded_groups.length??0} 项</small>}
  {active&&workspace?.analysisSection&&workspace.onCloseAnalysis&&<AssetVisualizations key={`fund-analysis:${owner}:${revision}:${scope}:${selectedCurrency}`} owner={owner} masked={workspace.masked??localMasked} initialSection={workspace.analysisSection} current={currentReport} request={async operation=>{const result=await requestRef.current(operation);if(!result)throw Error('基金分析来源未读取');return result}} onBack={workspace.onCloseAnalysis}/>}
  {showSources&&currentReport&&currentProfit&&orders&&orders.fingerprint===currentProfit.summary_fingerprint&&orders.at===currentProfit.at_ms&&orders.known===currentProfit.known_ms&&<FundProfitOrdersView key={`${orders.fingerprint}:${orders.groupId}`} summary={currentReport} groupId={orders.groupId} masked={workspace?.masked??localMasked} request={operation=>requestRef.current(operation)} onBack={()=>setOrders(null)}/>}
 </div>;
}
