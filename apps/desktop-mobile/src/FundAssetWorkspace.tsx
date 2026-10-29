import {PrivateDraftContext} from './PrivateCandidateCheckpoint';
import {fundFileReady,hasFundFile} from './fundFileSelection';
import {useFundSnapshotAssets} from './useFundSnapshotAssets';
import {FundSnapshotSummary,FundSnapshotHoldings,FundSnapshotAnalysis} from './FundSnapshotViews';
import {FundSnapshotImport} from './FundSnapshotImport';
import type {SnapshotRequest} from './fundSnapshotStore';
import {useWorkspaceSourceReading} from './useWorkspaceSourceReading';
import './asset-more-page.css';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {createContext,useContext,useEffect,useLayoutEffect,useRef,useState,type ReactNode} from 'react';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import './workspace-form-layout.css';
import {WorkspacePanel} from './WorkspacePanel';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useMobileBack} from './mobileBack';
import {AssetSourceNavigationContext} from './AssetSourceContext';
import {FundSummaryView} from './FundAssetPageView';
import './fund-assets-confirmed.css';
import type {FundProfit} from './fundProfitRead';
import type {CurrencyReport} from './CurrencySummaryPanel';
import type {AssetAnalysisSection} from './AssetOverview';
export const FundWorkspaceContext=createContext<{activeSection?:Section|null;masked:boolean;onMask:()=>void;onManage:()=>void;performance?:FundProfit|null;onPerformance?:(value:FundProfit|null)=>void;valuation?:CurrencyReport|null;onValuation?:(report:CurrencyReport|null)=>void;analysisSection?:AssetAnalysisSection|null;onCloseAnalysis?:()=>void}|null>(null);

type Section='holdings'|'confirmation'|'reconciliation'|'exposure';
const tabs=[['holdings','持仓'],['confirmation','交易确认'],['reconciliation','对账'],['exposure','底层暴露']] as const;

/** Presentation only: original panels own requests, confirmations and draft recovery. */
export function FundAssetWorkspace({holdings,confirmation,reconciliation,exposure,confirmationTarget,confirmationFocus,active,summary,blocked=false,onRequireAccess,onAnalysis,request,readonly=false,owner}:{holdings:ReactNode;confirmation:ReactNode;reconciliation:ReactNode;exposure:ReactNode;confirmationTarget?:unknown;confirmationFocus?:'orders'|'settlement';active:boolean;summary?:(sources:boolean,onBack:()=>void)=>ReactNode;blocked?:boolean;onRequireAccess?:()=>void;onAnalysis?:(section:AssetAnalysisSection)=>void;request?:SnapshotRequest;readonly?:boolean;owner?:string}){
 const [showSources,setShowSources]=useState(false),[masked,setMasked]=useState(false);
 const privateSession=useContext(PrivateDraftContext);
 const snapshots=useFundSnapshotAssets(blocked?undefined:request,active&&!blocked,privateSession?.scope??owner??'isolated');
 const opening=active&&!blocked&&!!request&&!snapshots.loaded&&!snapshots.current.length;
 const [ledgerMode,setLedgerMode]=useState(false);
 const [snapshotAnalysis,setSnapshotAnalysis]=useState(false);
 useMobileBack(active&&snapshotAnalysis,()=>setSnapshotAnalysis(false),40);
 const useSnapshots=active&&!blocked&&!!request&&!!snapshots.current.length&&!ledgerMode;
 const onSource=useContext(AssetSourceNavigationContext);
 const [section,setSection]=useState<Section>('holdings');
 const [openRevision,setOpenRevision]=useState(0);
 const focusTarget=useRef('');
 const content=useRef<HTMLElement>(null),more=useRef<HTMLButtonElement>(null);
 const sourceOrigin=useRef<{main:HTMLElement|null;scroll:number;focus:HTMLElement|null}|null>(null),returningFromSources=useRef(false);
 const handledConfirmation=useRef<unknown>(null);
 const morePage=useWorkspaceSourceReading<'more',HTMLDivElement>({active:active&&!blocked,scope:'funds',backPriority:30});
 const [performance,setPerformance]=useState<FundProfit|null>(null);
 const [valuation,setValuation]=useState<CurrencyReport|null>(null),[analysisSection,setAnalysisSection]=useState<AssetAnalysisSection|null>(null);
 useEffect(()=>{if(!active||blocked){setValuation(null);setPerformance(null);setSnapshotAnalysis(false);setLedgerMode(false);setAnalysisSection(null);setShowSources(false);sourceOrigin.current=null;returningFromSources.current=false;morePage.drop()}},[active,blocked]);
 const closeMore=()=>morePage.close();
 const closeSources=()=>{returningFromSources.current=true;setShowSources(false)};
 const openSources=()=>{
  if(blocked){onRequireAccess?.();return;}
  if(useSnapshots){closeMore();setSnapshotAnalysis(true);return;}
  const main=more.current?.closest<HTMLElement>('.investment-main')??null;
  sourceOrigin.current={main,scroll:main?.scrollTop??0,focus:more.current};
  closeMore();setShowSources(true);
 };
 useLayoutEffect(()=>{
  if(!active){sourceOrigin.current=null;returningFromSources.current=false;return;}
  if(showSources){const root=morePage.root.current,main=root?.closest<HTMLElement>('.investment-main');if(main)main.scrollTop=0;root?.querySelector<HTMLElement>('.fund-sources-reading .workspace-section-heading h2')?.focus({preventScroll:true});return;}
  if(returningFromSources.current){returningFromSources.current=false;const origin=sourceOrigin.current;sourceOrigin.current=null;if(origin?.main?.isConnected)origin.main.scrollTop=origin.scroll;if(origin?.focus?.isConnected)origin.focus.focus({preventScroll:true});}
 },[active,showSources]);
 function openAnalysis(next:AssetAnalysisSection){if(useSnapshots){closeMore();setSnapshotAnalysis(true);return}if(blocked){onRequireAccess?.();return}closeMore();if(onAnalysis)onAnalysis(next);else if(summary)setAnalysisSection(next);}
 useEffect(()=>{if(active&&confirmationTarget&&confirmationTarget!==handledConfirmation.current){handledConfirmation.current=confirmationTarget;focusTarget.current=confirmationFocus==='settlement'?'details[aria-label="基金结算与现金衔接"]':'details[aria-label="本地基金候选与独立确认"]';setSection('confirmation');setOpenRevision(value=>value+1)}},[active,confirmationTarget,confirmationFocus]);
 useEffect(()=>{const resume=()=>{if(active&&!blocked&&request&&owner&&hasFundFile(owner)){setSection('reconciliation');setShowSources(false);setSnapshotAnalysis(false)}};resume();window.addEventListener(fundFileReady,resume);return()=>window.removeEventListener(fundFileReady,resume)},[active,blocked,!!request,owner]);
 useMobileBack(active&&(section!=='holdings'||showSources),()=>{if(showSources)closeSources();else setSection('holdings')},20);
 useEffect(()=>{
  if(!openRevision)return;
  const panel=content.current?.querySelector<HTMLElement>(':scope > .workspace-domain-panel:not([hidden])');
  const first=panel?.querySelector<HTMLDetailsElement>(focusTarget.current||'details');
  if(first)first.open=true;
  (first??panel)?.querySelector<HTMLElement>('summary,button,input')?.focus({preventScroll:true});
 },[section,openRevision]);
 function open(next:Section,target=''){
  if(blocked){onRequireAccess?.();return;}
  focusTarget.current=target;
  setShowSources(false);
  morePage.close();
  setSection(next);
  setOpenRevision(value=>value+1);
 }
 return <FundWorkspaceContext.Provider value={{activeSection:active&&!blocked?section:null,masked,onMask:()=>setMasked(value=>!value),onManage:()=>open('reconciliation'),valuation:active&&!blocked?valuation:null,onValuation:setValuation,performance:active&&!blocked?performance:null,onPerformance:setPerformance,analysisSection:active&&!blocked?analysisSection:null,onCloseAnalysis:()=>setAnalysisSection(null)}}><div ref={morePage.root} className="fund-asset-workspace"><section ref={morePage.reader} hidden={!morePage.reading} className="asset-more-page"><WorkspaceSectionHeading title="更多" onBack={morePage.close} backLabel="返回资产"/><nav aria-label="基金更多">{!!snapshots.current.length&&<button type="button" onClick={()=>{setLedgerMode(v=>!v);closeMore();setSection('holdings')}}>{ledgerMode?'截图持仓':'交易账本'}</button>}{([['收益情况','收益分析'],['资产情况','配置分析'],['风险分析','风险分析']] as const).map(([id,label])=><button key={id} type="button" disabled={!useSnapshots&&!onAnalysis&&!summary} onClick={()=>openAnalysis(id)}>{label}</button>)}<button type="button" onClick={openSources}>来源与口径</button><button type="button" onClick={()=>open('reconciliation')}>导入截图与平台管理</button><button type="button" onClick={()=>open('confirmation')}>交易确认</button><button type="button" onClick={()=>open('exposure')}>底层暴露</button></nav></section>
  <section hidden={!!morePage.reading||section!=='holdings'||snapshotAnalysis} className="fund-asset-summary" aria-label="基金资产与操作">{useSnapshots?<FundSnapshotSummary saved={snapshots.current} histories={snapshots.histories} masked={masked} onMask={()=>setMasked(v=>!v)}/>:opening?<p role="status">{snapshots.error?'基金资料暂未打开，请重试。':'正在打开基金资产…'}</p>:summary&&!blocked?summary(showSources,closeSources):<FundSummaryView sourceNavigation={null} masked={masked} onMask={()=>setMasked(value=>!value)} scopeLabel="统计范围待读取" />}
   <div className="confirmed-asset-actions" hidden={showSources}>
    <button type="button" disabled={!useSnapshots&&!onAnalysis&&!summary} onClick={()=>openAnalysis('资产情况')}><WorkspaceIcon name="asset"/><span>资产分析</span></button>
    <button ref={more} type="button" onClick={event=>morePage.open('more',event.currentTarget)}><WorkspaceIcon name="more"/><span>更多</span></button>
   </div>
  </section>
  {snapshotAnalysis&&useSnapshots&&<section className="fund-asset-business"><FundSnapshotAnalysis saved={snapshots.current} histories={snapshots.histories} masked={masked} onBack={()=>setSnapshotAnalysis(false)}/></section>}
  {snapshots.error&&<p role="alert">{snapshots.error}<button type="button" onClick={()=>void snapshots.reload()}>重新读取截图资产</button></p>}
  <section ref={content} hidden={showSources||!!morePage.reading||snapshotAnalysis} className="fund-asset-business workspace-form-layout" aria-label="基金持仓与业务">
   {section!=='holdings'&&<WorkspaceSectionHeading title={tabs.find(([id])=>id===section)![1]} onBack={()=>setSection('holdings')} backLabel="返回基金资产"/>}
   <WorkspacePanel active={section==='holdings'}>{useSnapshots?<FundSnapshotHoldings saved={snapshots.current} histories={snapshots.histories} masked={masked} busy={snapshots.busy} errors={snapshots.quoteErrors} active={active&&section==='holdings'} onRefresh={()=>void snapshots.refresh(true)} onImport={()=>open('reconciliation')}/>:opening?null:holdings}</WorkspacePanel>
   <WorkspacePanel active={section==='confirmation'}>{confirmation}</WorkspacePanel>
   <WorkspacePanel active={section==='reconciliation'}>{request&&active&&!blocked&&<FundSnapshotImport owner={owner} ready={active&&!blocked&&snapshots.loaded&&section==='reconciliation'} request={request} readonly={readonly} existing={snapshots.all} histories={snapshots.histories} onSaved={async()=>{await snapshots.reload();setLedgerMode(false);setSection('holdings');requestAnimationFrame(()=>{const main=morePage.root.current?.closest<HTMLElement>('.investment-main');if(main)main.scrollTop=0})}}/>}{reconciliation}</WorkspacePanel>
   <WorkspacePanel active={section==='exposure'}>{exposure}</WorkspacePanel>
  </section>
 </div></FundWorkspaceContext.Provider>;
}
