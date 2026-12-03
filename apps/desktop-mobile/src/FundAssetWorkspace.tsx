import {WorkspaceEntryMenu,WorkspaceMenuEntry,WorkspaceMenuAction} from './WorkspaceEntryMenu';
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

type Section='holdings'|'confirmation'|'reconciliation'|'exposure'|'import';
const tabs=[['holdings','持仓'],['confirmation','交易确认'],['reconciliation','平台与对账'],['import','导入截图'],['exposure','底层暴露']] as const;

/** Presentation only: original panels own requests, confirmations and draft recovery. */
export function FundAssetWorkspace({holdings,confirmation,reconciliation,exposure,confirmationTarget,confirmationFocus,active,summary,blocked=false,onRequireAccess,onAnalysis,request,readonly=false,owner}:{holdings:ReactNode;confirmation:ReactNode;reconciliation:ReactNode;exposure:ReactNode;confirmationTarget?:unknown;confirmationFocus?:'orders'|'settlement';active:boolean;summary?:(sources:boolean,onBack:()=>void)=>ReactNode;blocked?:boolean;onRequireAccess?:()=>void;onAnalysis?:(section:AssetAnalysisSection)=>void;request?:SnapshotRequest;readonly?:boolean;owner?:string}){
 const [showSources,setShowSources]=useState(false),[masked,setMasked]=useState(false);
 const privateSession=useContext(PrivateDraftContext);
 const snapshots=useFundSnapshotAssets(blocked?undefined:request,active&&!blocked,privateSession?.scope??owner??'isolated');
 const opening=active&&!blocked&&!!request&&!snapshots.loaded&&!snapshots.current.length;
 const [ledgerMode,setLedgerMode]=useState(false);
 const analysisTrigger=useRef<HTMLButtonElement>(null);
 const analysisPage=useWorkspaceSourceReading<true,HTMLDivElement>({active:active&&!blocked,scope:privateSession?.scope??owner??'isolated',backPriority:40});
 const snapshotAnalysis=!!analysisPage.reading;
 function setSnapshotAnalysis(open:boolean){if(open){if(analysisTrigger.current)analysisPage.open(true,analysisTrigger.current)}else analysisPage.close()}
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
 useEffect(()=>{const resume=()=>{if(active&&!blocked&&request&&owner&&hasFundFile(owner)){setSection('import');setShowSources(false);setSnapshotAnalysis(false)}};resume();window.addEventListener(fundFileReady,resume);return()=>window.removeEventListener(fundFileReady,resume)},[active,blocked,!!request,owner]);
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
 return <FundWorkspaceContext.Provider value={{activeSection:active&&!blocked?section:null,masked,onMask:()=>setMasked(value=>!value),onManage:()=>open('reconciliation'),valuation:active&&!blocked?valuation:null,onValuation:setValuation,performance:active&&!blocked?performance:null,onPerformance:setPerformance,analysisSection:active&&!blocked?analysisSection:null,onCloseAnalysis:()=>setAnalysisSection(null)}}><WorkspaceEntryMenu active={!!morePage.reading&&active&&!blocked} scope={owner??'funds'} title="更多" onBack={closeMore} backLabel="返回基金资产"><div ref={node=>{morePage.root.current=node;analysisPage.root.current=node}} className="fund-asset-workspace">
 {!!snapshots.current.length&&<WorkspaceMenuAction label={ledgerMode?'截图持仓':'交易账本'} icon="book" order={10} onOpen={()=>{setLedgerMode(v=>!v);closeMore();setSection('holdings')}}/>}
 {useSnapshots?<WorkspaceMenuAction label="账户分析" icon="asset" order={20} onOpen={()=>openAnalysis('收益情况')}/>:([['收益情况','收益分析','trend'],['资产情况','配置分析','asset'],['风险分析','风险分析','shield']] as const).map(([id,label,icon],i)=><WorkspaceMenuAction key={id} label={label} icon={icon} order={20+i} disabled={!onAnalysis&&!summary} onOpen={()=>openAnalysis(id)}/>)}
 {useSnapshots?<WorkspaceMenuEntry label="资料来源" icon="file" order={30}>{snapshots.current.map(item=><section key={item.id}><h3>{item.snapshot.channel}</h3><p>{item.snapshot.asOf} · {item.snapshot.rows.length} 笔</p>{item.snapshot.sources.map(source=><p key={source.sha256}>{source.name}</p>)}</section>)}</WorkspaceMenuEntry>:<WorkspaceMenuAction label="来源与口径" icon="file" order={30} onOpen={openSources}/>}
 <WorkspaceMenuAction label="导入截图" icon="file" order={40} onOpen={()=>open('import')}/>
 <WorkspaceMenuAction label="平台与对账" icon="building" order={50} onOpen={()=>open('reconciliation')}/>
 <WorkspaceMenuAction label="交易确认" icon="check" order={60} onOpen={()=>open('confirmation')}/>
 <WorkspaceMenuAction label="底层暴露" icon="grid" order={70} onOpen={()=>open('exposure')}/>

  <section hidden={!!morePage.reading||section!=='holdings'||snapshotAnalysis} className="fund-asset-summary" aria-label="基金资产与操作">{useSnapshots?<FundSnapshotSummary saved={snapshots.current} histories={snapshots.histories} masked={masked} onMask={()=>setMasked(v=>!v)}/>:opening?<p role="status">{snapshots.error?'基金资料暂未打开，请重试。':'正在打开基金资产…'}</p>:summary&&!blocked?summary(showSources,closeSources):<FundSummaryView sourceNavigation={null} masked={masked} onMask={()=>setMasked(value=>!value)} scopeLabel="统计范围待读取" />}
   <div className="confirmed-asset-actions" hidden={showSources}>
    <button ref={analysisTrigger} type="button" disabled={!useSnapshots&&!onAnalysis&&!summary} onClick={()=>openAnalysis('收益情况')}><WorkspaceIcon name="asset"/><span>账户分析</span></button>
    {useSnapshots&&<button type="button" className="fund-refresh-action" disabled={snapshots.busy} onClick={()=>void snapshots.refresh(true)}><WorkspaceIcon name="sync"/><span>更新净值</span></button>}
    <button ref={more} type="button" onClick={event=>morePage.open('more',event.currentTarget)}><WorkspaceIcon name="more"/><span>更多</span></button>
   </div>
  </section>
  {snapshotAnalysis&&useSnapshots&&<section className="fund-asset-business"><FundSnapshotAnalysis request={blocked?undefined:request} scope={privateSession?.scope??owner??'isolated'} saved={snapshots.all} histories={snapshots.histories} masked={masked} onBack={()=>setSnapshotAnalysis(false)}/></section>}
  {snapshots.error&&<p role="alert">{snapshots.error}<button type="button" onClick={()=>void snapshots.reload()}>重新读取截图资产</button></p>}
  <section ref={content} hidden={showSources||!!morePage.reading||snapshotAnalysis} className="fund-asset-business workspace-form-layout" aria-label="基金持仓与业务">
   {section!=='holdings'&&section!=='import'&&<WorkspaceSectionHeading title={tabs.find(([id])=>id===section)![1]} onBack={()=>setSection('holdings')} backLabel="返回基金资产"/>}
   <WorkspacePanel active={section==='holdings'}>{useSnapshots?<FundSnapshotHoldings saved={snapshots.current} histories={snapshots.histories} masked={masked} busy={snapshots.busy} errors={snapshots.quoteErrors} active={active&&section==='holdings'} onImport={()=>open('import')}/>:opening?null:holdings}</WorkspacePanel>
   <WorkspacePanel active={section==='confirmation'}>{confirmation}</WorkspacePanel>
   <WorkspacePanel active={section==='import'}>{request&&active&&!blocked&&<FundSnapshotImport onBack={()=>setSection('holdings')} owner={owner} ready={active&&!blocked&&snapshots.loaded&&section==='import'} request={request} readonly={readonly} existing={snapshots.all} histories={snapshots.histories} onSaved={async()=>{await snapshots.reload();setLedgerMode(false);setSection('holdings');requestAnimationFrame(()=>{const main=morePage.root.current?.closest<HTMLElement>('.investment-main');if(main)main.scrollTop=0})}}/>}</WorkspacePanel><WorkspacePanel active={section==='reconciliation'}>{reconciliation}</WorkspacePanel>
   <WorkspacePanel active={section==='exposure'}>{exposure}</WorkspacePanel>
  </section>
 </div></WorkspaceEntryMenu></FundWorkspaceContext.Provider>;
}
