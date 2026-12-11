import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {PublicBackgroundTasks} from './PublicBackgroundTasks';
import './background-task-workspace.css';
import {OrdinaryResearchCompanyProvider} from './OrdinaryResearchCompanyContext';
import {AssetPlatformRangeContext,useOwnedPlatformRange} from './AssetPlatformRangeContext';
import {visiblePlatformSelection} from './assetPlatformRange';
import './workspace-navigation-depth.css';
import './workspace-elevation.css';
import {appSkin,skinStyle} from './appSkins';
import './app-skins.css';
import './app-dark.css';
import './app-typography.css';
import {useBottomNavigation} from './useBottomNavigation';
import './bottom-navigation-depth.css';
import {ServiceSettingsContext} from './AiServiceConfiguration';
import {readAiSettings,type AiSettingsSnapshot} from './aiSettingsSnapshot';
import {AiModelSettings} from './AiModelSettings';
import {AssetEntryGate} from './AssetEntryGate';
import {AccountProfileCard,GoogleAccountDetails} from './GoogleAccountEntry';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {ResearchWorkspaceToolsContext} from './ResearchWorkspaceTools';
import {WorkspaceTopbar} from './WorkspaceTopbar';
import {AiPermissionSettingsView} from './AiPermissionSettingsView';
import {PrivacySettingsView} from './PrivacySettingsView';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import type {JournalRelatedScope} from './JournalPageWorkspace';
import {AiTaskRecords} from './AiTaskRecords';
import type {WatchNotificationTarget} from './WatchPanel';
import {WorkspaceModuleHeading} from './WorkspaceModuleHeading';
import './workspace-operation-feedback.css';
import {SessionDeviceList} from './SessionDeviceList';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './preference-settings.css';
import './settings-data-layout.css';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspacePageHeading} from './WorkspacePageHeading';
import type {MarketInsight} from './MarketInsightPanel';
import {MonitoringSettingsView} from './MonitoringSettingsView';
import {SettingsSourceReturnContext,SourceFileReadingContext,SettingsSourceHostContext} from './SettingsSourcePortal';
import {SettingsManagementRow} from './SettingsManagementRow';
import {AssetSourceNavigationContext,AssetSourceContext,AssetLiveContext,type BrokerAssetSource} from './AssetSourceContext';
import { useCallback, useContext, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow, type Window as TauriWindow } from "@tauri-apps/api/window";
import "./workspace-settings.css";
import "./workspace-decisions.css";
import "./workspace-product.css";
import "./mobile-investment.css";
import { WorkspaceIcon as Icon } from "./WorkspaceIcon";
import "./approved-navigation.css";
import {MarketWorkspace} from "./MarketWorkspace";
import {SettingsIndex,AppearanceSettings,readDisplayPreferences,settingsTitle,themeColors} from "./SettingsIndex";
import "./approved-pages.css";
import "./confirmed-layout.css";
import "./confirmed-chrome.css";
import "./workspace-control-shapes.css";
import "./workspace-list-layout.css";
import {NotificationSettingsView} from './NotificationSettingsView';
import {SettingsPageLayout} from './SettingsPageLayout';
import {AccountSecuritySettings} from './AccountSecuritySettings';
import './research-workspace-shell.css';
import {ResearchPageHeading,ResearchPageLayout} from "./ResearchPageLayout";
import { PersonalMenu, type PersonalDestination } from "./PersonalMenu";
import { useMobileBack } from "./mobileBack";
import {WorkspaceConfirmDialog} from './WorkspaceConfirmDialog';
import { WorkspacePanel } from "./WorkspacePanel";
import { GuestWorkspace } from "./GuestWorkspace";
import { AboutPanel } from "./AboutPanel";
import type { BuildInfo } from "./buildInformation";
import type { WorkspacePreferences } from "./featureReviewCatalog";
import { savePrivacyPreference } from "./privacySave";
import { saveReportCurrencyPreference } from "./reportCurrencySave";
import { saveAiPermissionPreference } from "./aiPermissionSave";
import { mobileNavigation, mobileRouteGroup, researchNavigation, workspaceNavigation, workspaceRoutes, readWorkspaceNavigation, writeWorkspaceNavigation, type WorkspaceView } from "./workspaceNavigation";
import type { LedgerDraftState } from "./Ledger";
import { OrdinaryBackupPanel, checkedOrdinaryStatus, type OrdinaryBackupStatus } from './OrdinaryBackupPanel';
import {ConfigurationBackupPanel} from './ConfigurationBackupPanel';
import { useOrdinaryWatchlist } from './useOrdinaryWatchlist';
import { OrdinaryWatchlist } from './OrdinaryWatchlist';
import { MobileHome, type HomeRenderer } from './MobileHome';
import { useAssetAccess } from './useAssetAccess';
import { AssetAccessPanel } from './AssetAccessPanel';
import { OrdinaryResearch } from './OrdinaryResearch';
import type {DecisionReferenceSeed,FrozenResearchTarget} from './TypedDecisionPanel';

type Profile = { username: string; email: string; device_id: string; verified_ms: number };
type Device = { id: string; label: string; revoked: number; active: boolean };
type WindowLifecycle = Pick<TauriWindow, "onCloseRequested" | "destroy">;

/** Keep the focused editor inside its existing scroll viewport and fixed chrome. */
export function revealFocusedWorkspaceInput(root: HTMLElement): number {
  const view = root.ownerDocument.defaultView;
  const active = root.ownerDocument.activeElement;
  const editing = Boolean(view && active && root.contains(active) &&
      active.matches('textarea, select, input:not([type="checkbox"]):not([type="radio"]):not([type="button"]):not([type="submit"])'));
  root.classList.toggle('is-short-editor', editing && Boolean(view && view.innerWidth <= 1100 && view.innerHeight < 260));
  if (!view || !active || !editing) return 0;
  const field = active.getBoundingClientRect();
  if (!field.width || !field.height) return 0;
  let scroller = active.parentElement;
  while (scroller && root.contains(scroller)) {
    if (['auto', 'scroll'].includes(view.getComputedStyle(scroller).overflowY) &&
        scroller.scrollHeight > scroller.clientHeight + 1) break;
    scroller = scroller.parentElement;
  }
  if (!scroller || !root.contains(scroller)) return 0;
  const clip = scroller.getBoundingClientRect();
  const header = root.querySelector('.investment-topbar')?.getBoundingClientRect();
  const footer = root.querySelector('.mobile-bottom-nav')?.getBoundingClientRect();
  const top = Math.max(clip.top, header?.height ? header.bottom : 0);
  const bottom = Math.min(clip.bottom, view.innerHeight, footer?.height ? footer.top : view.innerHeight);
  if (bottom <= top + 24) return 0;
  const gap = 12;
  const delta = field.height > bottom - top - 2 * gap ? field.top - top - gap :
    field.bottom > bottom - gap ? field.bottom - bottom + gap :
    field.top < top + gap ? field.top - top - gap : 0;
  const before = scroller.scrollTop;
  if (Math.abs(delta) > 1) scroller.scrollTop += delta;
  return scroller.scrollTop - before;
}



type WorkspaceProps = {
  ordinaryAccountNamespace?: string;
  googleAccount?: boolean; googleAvatar?:string|null; onAccountCheck?:()=>void; onSwitchGoogle?:()=>void;
  preferences?: WorkspacePreferences | null;
  onSavePreferences?: (value: WorkspacePreferences) => Promise<WorkspacePreferences>;
  assetRestorePending?:boolean; profile: Profile; sessionMode?: string; busy: boolean; feedback?: { message?: string; error?: string; scope?: 'private_identity' };
  devices: Device[]; onCheck: () => void; onDevices: () => void; onLogout: () => void;
  onRevoke: (id: string) => void; ledger?: (view: WorkspaceView, navigate: (view: WorkspaceView) => void, onDraftStateChange: (state: LedgerDraftState) => void, renderHome?: HomeRenderer) => ReactNode;
  foregroundFinance?: ReactNode; engineering?: ReactNode; sample: string; onSampleChange: (value: string) => void;
  onSaveSample: () => void; sampleEnabled: boolean; guest?: boolean; identitySettings?: ReactNode; identityProtectionSettings?:ReactNode;
  buildInfo?: BuildInfo | null;
  windowLifecycle?: WindowLifecycle;
};
export function InvestmentWorkspace({ ordinaryAccountNamespace, assetRestorePending=false, googleAccount=false, googleAvatar, onAccountCheck, onSwitchGoogle, profile, sessionMode, busy, feedback, devices, onCheck, onDevices, onLogout, onRevoke, ledger, foregroundFinance, engineering, sample, onSampleChange, onSaveSample, sampleEnabled, guest = false, identitySettings, identityProtectionSettings, preferences, onSavePreferences, buildInfo, windowLifecycle }: WorkspaceProps) {
  const viewportRoot = useRef<HTMLElement>(null);
  useEffect(() => {
    const root = viewportRoot.current;
    if (!root) return;
    let frame = 0;
    const reveal = () => {
      window.cancelAnimationFrame(frame);
      frame = window.requestAnimationFrame(() => revealFocusedWorkspaceInput(root));
    };
    window.addEventListener('resize', reveal);
    window.visualViewport?.addEventListener('resize', reveal);
    root.addEventListener('focusin', reveal);
    root.addEventListener('focusout', reveal);
    return () => {
      window.cancelAnimationFrame(frame);
      window.removeEventListener('resize', reveal);
      window.visualViewport?.removeEventListener('resize', reveal);
      root.removeEventListener('focusin', reveal);
      root.removeEventListener('focusout', reveal);
    };
  }, []);
  const assetAccess = useAssetAccess(guest ? 'guest' : `account:${profile.username}:${profile.device_id}`, !ledger,assetRestorePending);
  const navigationOwner=guest?'guest':`account:${profile.username}:${profile.device_id}`;
  const platformRange=useOwnedPlatformRange(guest?'guest':`account:${profile.username}`);
  const activeNavigationOwner=useRef(navigationOwner);activeNavigationOwner.current=navigationOwner;
  const restoredNavigation=useMemo(()=>readWorkspaceNavigation(navigationOwner),[navigationOwner]);
  const [navigation,setNavigation]=useState(()=>({owner:navigationOwner,position:restoredNavigation}));
  const view=navigation.owner===navigationOwner?navigation.position.view:restoredNavigation.view;
  // One asset tab owns both broker and fund routes; retain its last root per identity.
  const lastAssetRoot=useRef<{owner:string;view:'portfolio'|'funds'}>({owner:navigationOwner,view:view==='funds'?'funds':'portfolio'});
  useLayoutEffect(()=>{
    if(lastAssetRoot.current.owner!==navigationOwner)lastAssetRoot.current={owner:navigationOwner,view:'portfolio'};
    if(view==='portfolio'||view==='funds')lastAssetRoot.current={owner:navigationOwner,view};
  },[navigationOwner,view]);
  const showBottomNavigation=useBottomNavigation(viewportRoot,view);
  useEffect(()=>{if(isTauri())void invoke('asset_access_action',{request:{action:'set_entry_active',active:!guest&&['portfolio','funds'].includes(view)}}).catch(()=>{});},[guest,view,navigationOwner]);
  const [assetEntryIntent,setAssetEntryIntent]=useState<string|null>(()=>!guest&&['portfolio','funds'].includes(view)?navigationOwner:null);
  useEffect(()=>{
    if(guest||assetEntryIntent!==navigationOwner||!['portfolio','funds'].includes(view))return;
    if(!assetAccess.required||!assetAccess.blocked||assetAccess.error||assetAccess.status?.deviceSecure===false||assetAccess.status?.reason.startsWith('native_auto_')&&!assetAccess.status.authenticating){setAssetEntryIntent(null);return;}
    if(!assetAccess.status||assetAccess.busy||assetAccess.status.authenticating||document.visibilityState==='hidden')return;
    setAssetEntryIntent(null);void assetAccess.request('unlock');
  },[view,navigationOwner,guest,assetEntryIntent,assetAccess.required,assetAccess.blocked,assetAccess.busy,assetAccess.status,assetAccess.error]);
  useEffect(()=>{if(!guest&&['portfolio','funds'].includes(view))setAssetEntryIntent(navigationOwner);},[navigationOwner,assetAccess.resumeRevision]);
  const readingPositions=useRef(new Map<WorkspaceView,number>());
  const readingOwner=useRef(navigationOwner);
  const readingScrollTop=useRef(0);
  useLayoutEffect(()=>{
    const scroller=viewportRoot.current?.querySelector<HTMLElement>('.investment-main');if(!scroller)return;
    const remember=()=>{readingScrollTop.current=scroller.scrollTop;};
    scroller.addEventListener('scroll',remember,{passive:true});
    return()=>scroller.removeEventListener('scroll',remember);
  },[]);
  useLayoutEffect(()=>{
    if(readingOwner.current!==navigationOwner){readingOwner.current=navigationOwner;readingPositions.current.clear();}
    const scroller=viewportRoot.current?.querySelector<HTMLElement>('.investment-main');
    const top=readingPositions.current.get(view)??0;
    // Most root switches stay at zero. A redundant scrollTop assignment forces
    // style/layout before the remaining commit effects can finish.
    if(scroller&&readingScrollTop.current!==top){scroller.scrollTop=top;readingScrollTop.current=scroller.scrollTop;}
  },[view,navigationOwner]);
  const lastBusinessView=useRef<WorkspaceView>(navigation.position.view==='settings'?'overview':navigation.position.view);
  useLayoutEffect(()=>{
    if(navigation.owner===navigationOwner)return;
    const position=restoredNavigation;lastBusinessView.current=position.view==='settings'?'overview':position.view;
    setNavigation({owner:navigationOwner,position});
  },[navigationOwner,navigation.owner,restoredNavigation]);
  const [monitoringState,setMonitoringState]=useState({dirty:false,uncertain:false});
  const [ordinaryMarketDirty,setOrdinaryMarketDirty]=useState(false);
  const [ordinaryMarketUncertain,setOrdinaryMarketUncertain]=useState(false);
  const [ordinaryResearchDirty,setOrdinaryResearchDirty]=useState(false);
  const [watchlistDraftDirty,setWatchlistDraftDirty]=useState(false);
  const [watchlistResearchTarget,setWatchlistResearchTarget]=useState<{namespace:string;sourceId:string;security:import('./ordinaryWatchlistStore').OrdinarySecurity;revision:number;origin?:'home'|'watchlist'|'security';fromDetail?:boolean}|null>(null);
  const securityHandoffRevision=useRef(0);
  const [ordinaryResearchUncertain,setOrdinaryResearchUncertain]=useState(false);
  const [ordinaryFrozenResearch,setOrdinaryFrozenResearch]=useState<{scope:string;target:FrozenResearchTarget;revision:number}|null>(null);
  const [ordinaryDecisionSeed,setOrdinaryDecisionSeed]=useState<DecisionReferenceSeed|null>(null);
  const [homeNotification,setHomeNotification]=useState<{scope:string;target:WatchNotificationTarget}|null>(null);
  const [ordinaryWatchDirty,setOrdinaryWatchDirty]=useState(false);
  const [ordinaryWatchUncertain,setOrdinaryWatchUncertain]=useState(false);
  const [ordinaryWatchRecoveryPage,setOrdinaryWatchRecoveryPage]=useState<'alerts'|'tasks'>('tasks');
  const [ordinaryJournalDirty,setOrdinaryJournalDirty]=useState(false);
  const [ordinaryJournalUncertain,setOrdinaryJournalUncertain]=useState(false);
  const ordinaryDecisionHandoff=(seed:DecisionReferenceSeed,trigger?:HTMLButtonElement,securityName?:string)=>{journalSourceOrigin.current=trigger?{scope:journalSourceScope,view:'research',target:{catalog:seed.catalog,instrument:seed.instrument,name:securityName||'当前研究公司'},scroll:viewportRoot.current?.querySelector('.investment-main')?.scrollTop??0,focus:trigger,restore:false}:null;setOrdinaryDecisionSeed(seed);navigate('journal');};
  const [ordinaryValuationDirty,setOrdinaryValuationDirty]=useState(false);
  const [ordinaryValuationUncertain,setOrdinaryValuationUncertain]=useState(false);
  const [draftResume,setDraftResume]=useState<{scope:string;view:WorkspaceView;revision:number}|null>(null);
  const ordinaryNamespace=guest?'guest':ordinaryAccountNamespace??`account:${profile.username}`;
  const [ordinarySource,setOrdinarySource]=useState<OrdinaryBackupStatus|null>(null);
  const sourceKnown=!isTauri()||ordinarySource?.namespace===ordinaryNamespace&&!ordinarySource.source_blocked;
  useEffect(()=>{
    if(!isTauri())return;let active=true;
    void invoke<OrdinaryBackupStatus>('ordinary_backup_action',{request:{action:'status',namespace:ordinaryNamespace}}).then(value=>{if(active)setOrdinarySource(checkedOrdinaryStatus(value,ordinaryNamespace))}).catch(()=>{if(active)setOrdinarySource(null)});
    return()=>{active=false};
  },[ordinaryNamespace]);
  const ordinarySourceId=sourceKnown?(ordinarySource?.active?.id??'current'):'unknown';
  const [marketResearchHandoff,setMarketResearchHandoff]=useState<{namespace:string;sourceId:string;insight:MarketInsight;revision:number}|null>(null);
  const marketHandoff=sourceKnown&&marketResearchHandoff?.namespace===ordinaryNamespace&&marketResearchHandoff.sourceId===ordinarySourceId?marketResearchHandoff:null;
  const handoffMarketResearch=(insight:MarketInsight)=>{if(!sourceKnown||ordinaryMarketUncertain)return;setMarketResearchHandoff(previous=>({namespace:ordinaryNamespace,sourceId:ordinarySourceId,insight,revision:(previous?.revision??0)+1}));navigate('research');};
  const ordinaryWatchlist = useOrdinaryWatchlist(ordinaryNamespace,{known:sourceKnown,readonly:Boolean(sourceKnown&&ordinarySource?.readonly),view:sourceKnown?ordinarySource?.active?.watchlist??null:null,id:ordinarySourceId});
  const journalSourceOrigin=useRef<{scope:string;view:'watchlist'|'research';target?:JournalRelatedScope;entryRevision?:number;scroll:number;focus:HTMLButtonElement;restore:boolean}|null>(null);
  const journalSourceScope=JSON.stringify([navigationOwner,ordinaryNamespace,ordinarySourceId]);
  const journalEntryRevision=useRef(0);
  const journalFrozenRevision=useRef(0);
  const journalFrozenOrigin=useRef<{scope:string;scroll:number;focus:HTMLElement|null;restore:boolean}|null>(null);
  function openJournalFrozenResearch(target:FrozenResearchTarget){
   if(!sourceKnown||activeNavigationOwner.current!==navigationOwner||ordinaryJournalUncertain||ordinaryResearchUncertain)return;
   journalFrozenOrigin.current={scope:journalSourceScope,scroll:viewportRoot.current?.querySelector('.investment-main')?.scrollTop??0,focus:document.activeElement instanceof HTMLElement?document.activeElement:null,restore:false};
   setOrdinaryFrozenResearch({scope:journalSourceScope,target:{...target},revision:++journalFrozenRevision.current});
   navigate('research');
   readingPositions.current.set('research',0);
  }
  function returnJournalFrozenResearch(){
   const origin=journalFrozenOrigin.current;
   if(!origin||origin.scope!==journalSourceScope)return;
   origin.restore=true;
   setOrdinaryFrozenResearch(null);
   readingPositions.current.set('journal',origin.scroll);
   navigate('journal',true);
  }
  useMobileBack(view==='research'&&ordinaryFrozenResearch?.scope===journalSourceScope,returnJournalFrozenResearch,23);
  useLayoutEffect(()=>{
   const origin=journalFrozenOrigin.current;
   if(!origin)return;
   if(origin.scope!==journalSourceScope||!['research','journal'].includes(view)){journalFrozenOrigin.current=null;setOrdinaryFrozenResearch(null);return;}
   if(view==='journal'&&origin.restore){
    journalFrozenOrigin.current=null;
    const main=viewportRoot.current?.querySelector<HTMLElement>('.investment-main');if(main)main.scrollTop=origin.scroll;
    if(origin.focus?.isConnected)origin.focus.focus({preventScroll:true});
   }
  },[view,journalSourceScope]);
  function openWatchlistNotes(focus:HTMLButtonElement){journalSourceOrigin.current={scope:journalSourceScope,view:'watchlist',entryRevision:++journalEntryRevision.current,scroll:viewportRoot.current?.querySelector('.investment-main')?.scrollTop??0,focus,restore:false};navigate('journal');}
  function openResearchJournal(focus:HTMLButtonElement,target:JournalRelatedScope){journalSourceOrigin.current={scope:journalSourceScope,view:'research',target:{...target},entryRevision:++journalEntryRevision.current,scroll:viewportRoot.current?.querySelector('.investment-main')?.scrollTop??0,focus,restore:false};navigate('journal');}
  function returnJournalSource(){const origin=journalSourceOrigin.current;if(!origin||origin.scope!==journalSourceScope)return;origin.restore=true;navigate(origin.view);}
  useMobileBack(view==='journal'&&journalSourceOrigin.current?.scope===journalSourceScope,returnJournalSource,15);
  useLayoutEffect(()=>{const origin=journalSourceOrigin.current;if(!origin)return;
   if(origin.scope!==journalSourceScope){journalSourceOrigin.current=null;return;}
   if(view==='research'&&journalFrozenOrigin.current?.scope===journalSourceScope&&!origin.restore)return;
   if(view===origin.view){journalSourceOrigin.current=null;if(origin.restore){const main=viewportRoot.current?.querySelector('.investment-main');if(main)main.scrollTop=origin.scroll;if(origin.focus.isConnected)origin.focus.focus({preventScroll:true});}}
   else if(!['journal',origin.view].includes(view))journalSourceOrigin.current=null;
  },[view,journalSourceScope]);
  const [homeShortcutEntry,setHomeShortcutEntry]=useState<{scope:string;revision:number;view:'market'|'watchlist'}|null>(null);
  const homeShortcutOrigin=useRef<{scope:string;view:'market'|'watchlist';scroll:number;focus:HTMLButtonElement}|null>(null);
  function openHomeShortcut(target:'market'|'watchlist',focus:HTMLButtonElement){
   readingPositions.current.set(target,0);
   homeShortcutOrigin.current={scope:journalSourceScope,view:target,scroll:viewportRoot.current?.querySelector('.investment-main')?.scrollTop??0,focus};
   setHomeShortcutEntry(previous=>({scope:journalSourceScope,view:target,revision:(previous?.revision??0)+1}));navigate(target);
  }
  const openHomeMarket=(focus:HTMLButtonElement)=>openHomeShortcut('market',focus);
  const openHomeWatchlist=(focus:HTMLButtonElement)=>openHomeShortcut('watchlist',focus);
  useMobileBack((view==='market'||view==='watchlist')&&homeShortcutOrigin.current?.view===view&&homeShortcutOrigin.current?.scope===journalSourceScope,()=>navigate('overview'),15);
  useLayoutEffect(()=>{
   const origin=homeShortcutOrigin.current;if(!origin)return;
   if(origin.scope!==journalSourceScope){homeShortcutOrigin.current=null;setHomeShortcutEntry(null);return;}
   if(view==='overview'){
    homeShortcutOrigin.current=null;setHomeShortcutEntry(null);const main=viewportRoot.current?.querySelector('.investment-main');if(main)main.scrollTop=origin.scroll;
    if(origin.focus.isConnected)origin.focus.focus({preventScroll:true});
   }else if(view!==origin.view&&!(
    ['settings','alerts','tasks'].includes(view)&&
    financialSettingsOrigin.current?.scope===journalSourceScope&&financialSettingsOrigin.current?.view===origin.view
   )){homeShortcutOrigin.current=null;setHomeShortcutEntry(null);}
  },[view,journalSourceScope]);
  const homeResearchOrigin=useRef<{owner:string;namespace:string;sourceId:string;scroll:number;focus:HTMLElement|null;rowKey:string;researchButton:boolean;recordButton:boolean;restore:boolean}|null>(null);
  const openSecurityModule=(security:import('./ordinaryWatchlistStore').OrdinarySecurity,mode:'research'|'valuation'|'opportunities',origin:'home'|'watchlist'|'security'='security',fromDetail=false)=>{
   if(origin!=='home')homeResearchOrigin.current=null;
   setWatchlistResearchTarget({namespace:ordinaryNamespace,sourceId:ordinarySourceId,security:{...security},revision:++securityHandoffRevision.current,origin,fromDetail});
   navigate(mode);
  };
  function openHomeReminder(target:WatchNotificationTarget){if(!sourceKnown||activeNavigationOwner.current!==navigationOwner)return;setHomeNotification({scope:JSON.stringify([navigationOwner,ordinaryNamespace,ordinarySourceId]),target:{...target}});navigate('alerts');}
  useEffect(()=>{if(view!=='alerts'||homeNotification?.scope!==JSON.stringify([navigationOwner,ordinaryNamespace,ordinarySourceId]))setHomeNotification(null);},[view,navigationOwner,ordinaryNamespace,ordinarySourceId]);
  function openHomeCompany(id:string){const entry=ordinaryWatchlist.state.view?.entries.find(row=>row.id===id);if(!sourceKnown||!entry){navigate('watchlist');return;}
   const focus=document.activeElement instanceof HTMLElement?document.activeElement:null;
   homeResearchOrigin.current={owner:navigationOwner,namespace:ordinaryNamespace,sourceId:ordinarySourceId,scroll:viewportRoot.current?.querySelector('.investment-main')?.scrollTop??0,focus,rowKey:focus?.closest<HTMLElement>('[data-home-company-id]')?.dataset.homeCompanyId??'',researchButton:focus?.classList.contains('home-open-research')??false,recordButton:focus?.classList.contains('home-today-row')??false,restore:false};openSecurityModule(entry,'research','home');
  }
  function returnHomeCompany(){const origin=homeResearchOrigin.current;if(origin)origin.restore=true;setWatchlistResearchTarget(null);navigate('overview');}
  useLayoutEffect(()=>{const origin=homeResearchOrigin.current;if(!origin)return;
   if(origin.owner!==navigationOwner||origin.namespace!==ordinaryNamespace||origin.sourceId!==ordinarySourceId){homeResearchOrigin.current=null;return;}
   if(view==='overview'&&origin.restore){homeResearchOrigin.current=null;const element=viewportRoot.current,main=element?.querySelector('.investment-main');if(main)main.scrollTop=origin.scroll;
    const row=[...element?.querySelectorAll<HTMLElement>('[data-home-company-id]')??[]].find(row=>row.dataset.homeCompanyId===origin.rowKey&&row.matches('.home-today-row')===origin.recordButton);
    const target=origin.focus&&element?.contains(origin.focus)?origin.focus:row?.matches('.home-today-row')?row:row?.querySelector<HTMLElement>(origin.researchButton?'.home-open-research':'.home-company-open');target?.focus({preventScroll:true});
   }else if(!['research','valuation','opportunities'].includes(view)&&!(view==='journal'&&journalSourceOrigin.current?.view==='research'&&journalSourceOrigin.current.scope===journalSourceScope))homeResearchOrigin.current=null;
  },[view,navigationOwner,ordinaryNamespace,ordinarySourceId]);

  const securityTarget=watchlistResearchTarget?.namespace===ordinaryNamespace&&watchlistResearchTarget.sourceId===ordinarySourceId?watchlistResearchTarget:null;
  const [personalMenu, setPersonalMenu] = useState<'personal' | 'all' | null>(null);
  const personalOrigin = useRef({view,page:'personal' as 'personal'|'all'});
  const personalDestination = useRef(false);
  const privateAccessOrigin=useRef<{view:WorkspaceView;personal:boolean}|null>(null);
  type SecondaryOrigin={owner:string;view:WorkspaceView;group:string;personal:boolean;menu:'personal'|'all'|null;scroll:number;focus:HTMLElement|null;privateOrigin:{view:WorkspaceView;personal:boolean}|null};
  const secondaryTrail=useRef<SecondaryOrigin[]>([]);
  const financialSettingsOrigin=useRef<{scope:string;view:WorkspaceView;scroll:number;focus:HTMLElement|null}|null>(null);
  const financialSettingsScope=JSON.stringify([navigationOwner,ordinaryNamespace,ordinarySourceId]);
  function openFinancialReminders(security:import('./ordinaryWatchlistStore').OrdinarySecurity,focus:HTMLButtonElement){
   if(!ordinaryWatchlist.state.view?.entries.some(entry=>entry.id===security.id))return;
   openMonitoringFromWorkspace(focus);
  }
  function openMonitoringFromWorkspace(focus:HTMLButtonElement){openConfigurationFromWorkspace('monitoring',focus)}
  function openConfigurationFromWorkspace(group:string,focus:HTMLElement|null){
   financialSettingsOrigin.current={scope:financialSettingsScope,view,scroll:viewportRoot.current?.querySelector('.investment-main')?.scrollTop??0,focus};
   navigate('settings');openSettingsGroup(group);settingsTrail.current=[];settingsReturn.current=null;
  }
  useEffect(()=>{const origin=financialSettingsOrigin.current;if(origin&&(origin.scope!==financialSettingsScope||!['settings','alerts','tasks'].includes(view)))financialSettingsOrigin.current=null;},[view,financialSettingsScope]);

  const secondaryReturnFocus=useRef<{owner:string;view:WorkspaceView;focus:HTMLElement|null}|null>(null);
  type SourceFileOrigin={owner:string;scroll:number;personal:boolean;label:string;focus:HTMLElement|null;fileOnly:boolean};
  const sourceFileOrigin=useRef<SourceFileOrigin|null>(null),sourceFileReturn=useRef<SourceFileOrigin|null>(null);

  useEffect(()=>{setPersonalMenu(null);personalDestination.current=false;secondaryTrail.current=[];sourceFileOrigin.current=null;sourceFileReturn.current=null;},[navigationOwner]);

  const [financialDraftState, setDraftState] = useState<LedgerDraftState>({dirty:false,uncertain:false,label:""});
  const draftForClose = useRef(financialDraftState);
  const closeLifecycle = useRef<WindowLifecycle | null>(null);
  const closeContinueButton = useRef<HTMLButtonElement | null>(null);
  const [pendingWindowClose, setPendingWindowClose] = useState(false);
  const [windowCloseError, setWindowCloseError] = useState("");
  useEffect(() => {
    const lifecycle = windowLifecycle ?? (isTauri() ? getCurrentWindow() : null);
    closeLifecycle.current = lifecycle;
    if (!lifecycle) return;
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    void lifecycle.onCloseRequested(event => {
      if (!draftForClose.current.dirty && !draftForClose.current.uncertain) return;
      event.preventDefault();
      setPersonalMenu(null);
      setWindowCloseError("");
      setPendingWindowClose(true);
    }).then(stop => { if (cancelled) stop(); else unlisten = stop; }).catch(error => {
      if (!cancelled) setWindowCloseError(`无法启用关闭前草稿保护：${String(error)}`);
    });
    return () => { cancelled = true; unlisten?.(); closeLifecycle.current = null; };
  }, [windowLifecycle]);
  useEffect(() => { if (pendingWindowClose) closeContinueButton.current?.focus(); }, [pendingWindowClose]);
  async function confirmAndExit() {
    try { const lifecycle=closeLifecycle.current; if(!lifecycle)throw new Error("关闭入口暂不可用。请继续编辑，稍后重试退出。"); await lifecycle.destroy(); }
    catch (error) { setWindowCloseError(`退出失败：${String(error)}`); }
  }
  const [pendingLogout, setPendingLogout] = useState(false);
  const [googleAccountAction,setGoogleAccountAction]=useState<'logout'|'switch'|null>(null);
  const closeGoogleAccountAction=()=>setGoogleAccountAction(null);
  useMobileBack(googleAccountAction!==null,closeGoogleAccountAction,1100);
  useEffect(() => { if (!ledger) { setDraftState({dirty:false,uncertain:false,label:""}); setPendingLogout(false); } }, [Boolean(ledger)]);
  const [settingsGroup,setSettingsGroup]=useState('index');
  const backupSettingsOpen=['backup-ordinary','backup-private','backup-configuration'].includes(settingsGroup);
  type SettingsOrigin={owner:string;group:string;scroll:number;focus:HTMLElement|null};
  const settingsTrail=useRef<SettingsOrigin[]>([]),settingsReturn=useRef<SettingsOrigin|null>(null);
  const backupParent=settingsTrail.current.at(-1)?.group==='recovery'?'账号恢复':'数据与备份';
  const settingsCurrent=useRef(settingsGroup);settingsCurrent.current=settingsGroup;
  useLayoutEffect(()=>{const origin=settingsReturn.current;if(!origin)return;settingsReturn.current=null;if(origin.owner!==navigationOwner)return;const main=viewportRoot.current?.querySelector<HTMLElement>('.investment-main');if(main)main.scrollTop=origin.scroll;if(origin.focus?.isConnected&&!origin.focus.closest('[hidden]'))origin.focus.focus({preventScroll:true});},[view,settingsGroup,navigationOwner]);
  useEffect(()=>{settingsTrail.current=[];settingsReturn.current=null;},[navigationOwner]);
  const [displayPreferences,setDisplayPreferences]=useState(readDisplayPreferences);
  const [assetSource,setAssetSource]=useState<BrokerAssetSource>('ibkr');
  const selectedPlatform=visiblePlatformSelection(view==='funds'?'funds':assetSource,platformRange.visible);
  useEffect(()=>{if(!['portfolio','funds'].includes(view)||!selectedPlatform)return;if(selectedPlatform==='funds'){if(view!=='funds')navigate('funds')}else{setAssetSource(selectedPlatform);if(view==='funds')navigate('portfolio')}},[selectedPlatform,view]);
  const settingsIndexOrigin=useRef<{owner:string;group:string;scroll:number;focus:HTMLButtonElement}|null>(null);
  function openSettingsGroup(id:string,resetScroll=true,trigger?:HTMLButtonElement){
   if(id==='sources')id='data';
   const parent=settingsCurrent.current;
   if(id!==parent){settingsTrail.current=id==='index'?[]:[...settingsTrail.current,{owner:navigationOwner,group:parent,scroll:viewportRoot.current?.querySelector<HTMLElement>('.investment-main')?.scrollTop??0,focus:trigger??(document.activeElement instanceof HTMLElement?document.activeElement:null)}].slice(-24);}
   settingsCurrent.current=id;
   if(trigger&&parent==='index')settingsIndexOrigin.current={owner:navigationOwner,group:id,scroll:viewportRoot.current?.querySelector('.investment-main')?.scrollTop??0,focus:trigger};setSourceDetailsOpen(false);setSettingsGroup(id);if(resetScroll)requestAnimationFrame(()=>{const scroller=viewportRoot.current?.querySelector<HTMLElement>('.investment-main');if(scroller)scroller.scrollTop=0;});}
  useLayoutEffect(()=>{
   const origin=settingsIndexOrigin.current;if(!origin)return;
   const descendant=['alerts','tasks','ai-records'].includes(view)&&secondaryTrail.current.some(item=>item.owner===navigationOwner&&item.view==='settings'&&item.group===origin.group);
   if(origin.owner!==navigationOwner||(view!=='settings'&&!descendant)){settingsIndexOrigin.current=null;return;}
   if(view==='settings'&&settingsGroup==='index'){
    settingsIndexOrigin.current=null;const main=viewportRoot.current?.querySelector('.investment-main');if(main)main.scrollTop=origin.scroll;
    const target=origin.focus.isConnected?origin.focus:[...viewportRoot.current?.querySelectorAll<HTMLButtonElement>('.settings-index button[data-settings-entry]')??[]].find(button=>button.dataset.settingsEntry===origin.group);
    target?.focus({preventScroll:true});
   }
  },[navigationOwner,view,settingsGroup]);
  const [sourceDetailsOpen,setSourceDetailsOpen]=useState(false),[sourceHost,setSourceHost]=useState<HTMLDivElement|null>(null),[dataHost,setDataHost]=useState<HTMLDivElement|null>(null),[brokerHost,setBrokerHost]=useState<HTMLDivElement|null>(null),[sessionHost,setSessionHost]=useState<HTMLDivElement|null>(null);
  const sourceOverviewScope=JSON.stringify([navigationOwner]);
  const sourceOverviewOrigin=useRef<{scope:string;scroll:number;focus:HTMLButtonElement}|null>(null),sourceOverviewTransition=useRef<{scope:string;open:boolean}|null>(null);
  const sourceSettingsChild=useRef<{scope:string;group:string;scroll:number;focus:HTMLButtonElement}|null>(null),sourceSettingsReturn=useRef<{scope:string;scroll:number;focus:HTMLButtonElement}|null>(null);
  function openSourceDetails(trigger:HTMLButtonElement){sourceOverviewOrigin.current={scope:sourceOverviewScope,scroll:viewportRoot.current?.querySelector<HTMLElement>('.investment-main')?.scrollTop??0,focus:trigger};sourceOverviewTransition.current={scope:sourceOverviewScope,open:true};setSourceDetailsOpen(true);}
  function closeSourceDetails(){sourceOverviewTransition.current={scope:sourceOverviewScope,open:false};setSourceDetailsOpen(false);}
  function openSourceSettingsChild(group:string,trigger:HTMLButtonElement){sourceSettingsChild.current={scope:sourceOverviewScope,group,scroll:viewportRoot.current?.querySelector<HTMLElement>('.investment-main')?.scrollTop??0,focus:trigger};openSettingsGroup(group);}
  useLayoutEffect(()=>{
    const transition=sourceOverviewTransition.current,main=viewportRoot.current?.querySelector<HTMLElement>('.investment-main');
    if(view!=='settings'||settingsGroup!=='data'||!main)return;
    if(transition&&transition.scope===sourceOverviewScope&&transition.open===sourceDetailsOpen){sourceOverviewTransition.current=null;if(transition.open){main.scrollTop=0;const detail=viewportRoot.current?.querySelector<HTMLElement>('.settings-source-detail');const heading=detail?.querySelector<HTMLElement>('.workspace-content-heading h2');(heading??detail)?.focus({preventScroll:true});}else{const origin=sourceOverviewOrigin.current;sourceOverviewOrigin.current=null;if(origin?.scope===sourceOverviewScope&&origin.focus.isConnected){main.scrollTop=origin.scroll;origin.focus.focus({preventScroll:true});}}}
    const returned=sourceSettingsReturn.current;if(returned&&!sourceDetailsOpen){sourceSettingsReturn.current=null;if(returned.scope===sourceOverviewScope&&returned.focus.isConnected){main.scrollTop=returned.scroll;returned.focus.focus({preventScroll:true});}}
  },[view,settingsGroup,sourceDetailsOpen,sourceOverviewScope]);
  useEffect(()=>{if(sourceOverviewOrigin.current?.scope!==sourceOverviewScope){sourceOverviewOrigin.current=null;sourceOverviewTransition.current=null;}if(sourceSettingsChild.current&&(sourceSettingsChild.current.scope!==sourceOverviewScope||view!=='settings'||settingsGroup!==sourceSettingsChild.current.group))sourceSettingsChild.current=null;},[sourceOverviewScope,view,settingsGroup]);

  const stockSearchOrigin=useRef<WorkspaceView|null>(null);
  const [stockSearchEntry,setStockSearchEntry]=useState<{namespace:string;query:string;revision:number}|null>(null);
  const [query, setQuery] = useState("");
  const [privacySaving, setPrivacySaving] = useState(false);
  const [privacyError, setPrivacyError] = useState("");
  const [privacyNotice, setPrivacyNotice] = useState("");
  const [privacyAcknowledged, setPrivacyAcknowledged] = useState(false);
  const [privacyOverride, setPrivacyOverride] = useState<{ revision: number; hidden: boolean } | null>(null);
  const [reportCurrencyDraft, setReportCurrencyDraft] = useState(preferences?.report_currency ?? "");
  const [reportCurrencyBase, setReportCurrencyBase] = useState({ revision: preferences?.revision ?? -1, value: preferences?.report_currency ?? "" });
  const [reportCurrencySaving, setReportCurrencySaving] = useState(false);
  const [reportCurrencyError, setReportCurrencyError] = useState("");
  const [reportCurrencyNotice, setReportCurrencyNotice] = useState("");
  const [aiSaving, setAiSaving] = useState(false);
  const [aiError, setAiError] = useState("");
  const [aiOverride, setAiOverride] = useState<{ owner:string; revision: number; enabled: boolean } | null>(null);
  const reportCurrencyDirty = reportCurrencyDraft !== reportCurrencyBase.value;
  const reportCurrencyConflict = reportCurrencyDirty && (preferences?.revision ?? -1) !== reportCurrencyBase.revision;
  useEffect(() => {
    if (!reportCurrencyDirty && !reportCurrencySaving && (preferences?.revision ?? -1) >= reportCurrencyBase.revision) {
      setReportCurrencyDraft(preferences?.report_currency ?? "");
      setReportCurrencyBase({ revision: preferences?.revision ?? -1, value: preferences?.report_currency ?? "" });
    }
  }, [preferences?.revision, preferences?.report_currency, reportCurrencyDirty, reportCurrencySaving, reportCurrencyBase.revision]);
  const settingsDirty = reportCurrencyDirty || reportCurrencySaving || monitoringState.dirty || monitoringState.uncertain;
  const auxiliaryDirty=ordinaryMarketDirty||settingsDirty||watchlistDraftDirty||ordinaryResearchDirty||ordinaryValuationDirty||ordinaryJournalDirty||ordinaryWatchDirty;
  const auxiliaryLabel=[ordinaryMarketDirty?"普通市场观察草稿":"",watchlistDraftDirty?"自选添加输入":"",ordinaryWatchDirty?"公开跟踪草稿":"",ordinaryJournalDirty?"普通决定草稿":"",ordinaryResearchDirty?"普通研究草稿":"",ordinaryValuationDirty?"普通估值与机会草稿":"",settingsDirty?"设置草稿":""].filter(Boolean).join("及");
  const ordinaryUncertain=monitoringState.uncertain||ordinaryMarketUncertain||ordinaryResearchUncertain||ordinaryValuationUncertain||ordinaryJournalUncertain||ordinaryWatchUncertain;
  const ordinaryRecovery=monitoringState.uncertain?{recoveryPage:"settings" as const,recoveryLabel:"指标规则保存"}:{recoveryPage:ordinaryMarketUncertain?'market' as const:ordinaryWatchUncertain?ordinaryWatchRecoveryPage:ordinaryJournalUncertain?'journal' as const:ordinaryResearchUncertain?'research' as const:'valuation' as const,recoveryLabel:ordinaryMarketUncertain?'普通市场观察保存':ordinaryWatchUncertain?'公开跟踪保存':ordinaryJournalUncertain?'普通决定保存':ordinaryResearchUncertain?'研究问题保存':'普通估值保存'};
  const financialPending = financialDraftState.dirty || financialDraftState.uncertain;
  const draftState: LedgerDraftState = financialPending
    ? { ...financialDraftState, uncertain:financialDraftState.uncertain||ordinaryUncertain, ...(!financialDraftState.uncertain&&ordinaryUncertain?ordinaryRecovery:{}), label: financialDraftState.label + (auxiliaryDirty ? "及"+auxiliaryLabel : "") }
    : { dirty: auxiliaryDirty, uncertain: ordinaryUncertain, label: auxiliaryLabel, ...(ordinaryUncertain?ordinaryRecovery:{}) };
  draftForClose.current = draftState;
  useMobileBack(pendingWindowClose, () => { setPendingWindowClose(false); setWindowCloseError(""); }, 10000);
  useMobileBack(pendingLogout, () => setPendingLogout(false), 50);
  useMobileBack(draftState.dirty || draftState.uncertain, () => {
    setPersonalMenu(null); setWindowCloseError(""); setPendingWindowClose(true);
  }, -100);
  const aiPermissionScope=`${navigationOwner}:${assetAccess.status?.generation??'none'}:${assetAccess.blocked}`;
  const currentAiPermissionScope=useRef(aiPermissionScope);currentAiPermissionScope.current=aiPermissionScope;
  useEffect(()=>{setAiSaving(false);setAiError('');setAiOverride(null)},[aiPermissionScope]);
  const privacyHidden = !guest && (privacyOverride && (preferences?.revision ?? -1) < privacyOverride.revision
    ? privacyOverride.hidden : preferences?.hide_financial_data === true);
  const aiEnabled = aiOverride?.owner===navigationOwner && (preferences?.revision ?? -1) < aiOverride.revision
    ? aiOverride.enabled : preferences?.ai_execution_enabled === true;
  async function savePrivacy(hidden: boolean) {
    if (!preferences || !onSavePreferences || busy || privacySaving || hidden && !privacyAcknowledged) return;
    setPrivacySaving(true); setPrivacyError(""); setPrivacyNotice("");
    try {
      const saved = await savePrivacyPreference(
        () => onSavePreferences({ ...preferences, hide_financial_data: hidden }), preferences, hidden,
      );
      setPrivacyOverride({ revision: saved.revision, hidden: saved.hide_financial_data === true });
      if (saved.hide_financial_data) { setDraftState({dirty:false,uncertain:false,label:""}); setPendingLogout(false); }
      setPrivacyAcknowledged(false);
      setPrivacyNotice(hidden ? "已保存：财务视图与其中的输出入口已隐藏。" : "已保存：当前身份的财务视图可见。" );
    } catch (failure) {
      setPrivacyAcknowledged(false);
      setPrivacyError(failure instanceof Error ? failure.message : String(failure));
    } finally { setPrivacySaving(false); }
  }
  async function saveReportCurrency() {
    if (!preferences || !onSavePreferences || busy || reportCurrencySaving || reportCurrencyConflict) return;
    setReportCurrencySaving(true); setReportCurrencyError(""); setReportCurrencyNotice("");
    try {
      const requested = reportCurrencyDraft || null;
      const saved = await saveReportCurrencyPreference(
        () => onSavePreferences({ ...preferences, report_currency: requested }), preferences, requested,
      );
      setReportCurrencyDraft(saved.report_currency ?? "");
      setReportCurrencyBase({ revision: saved.revision, value: saved.report_currency ?? "" });
      setReportCurrencyNotice("已保存默认报告币。历史冻结报告和账户原币不变。");
    } catch (failure) {
      setReportCurrencyError(failure instanceof Error ? failure.message : String(failure));
    } finally { setReportCurrencySaving(false); }
  }
  async function saveAiExecution(enabled: boolean) {
    if (!preferences || !onSavePreferences || busy || aiSaving || assetAccess.blocked) return;
    const scope=aiPermissionScope;
    setAiSaving(true); setAiError("");
    try {
      const saved = await saveAiPermissionPreference(
        () => onSavePreferences({ ...preferences, ai_execution_enabled: enabled }), preferences, enabled,
      );
      if(currentAiPermissionScope.current!==scope)return;
      setAiOverride({ owner:navigationOwner,revision: saved.revision, enabled });
    } catch (failure) {
      if(currentAiPermissionScope.current===scope)setAiError(failure instanceof Error ? failure.message : String(failure));
    } finally { if(currentAiPermissionScope.current===scope)setAiSaving(false); }
  }
  const navigate = (next: WorkspaceView, keepPersonal = false, restoringSecondary = false) => {
    if(activeNavigationOwner.current!==navigationOwner)return;
    if(securityTarget){
      const isWorkbench=researchNavigation.some(item=>item.id===next);
      const isSecondaryView=['alerts','tasks','ai-records'].includes(next);
      if(!isWorkbench&&!isSecondaryView){
        setWatchlistResearchTarget(previous=>previous?.revision===securityTarget.revision?null:previous);
      }
    }
    setAssetEntryIntent(!guest&&!restoringSecondary&&['portfolio','funds'].includes(next)?navigationOwner:null);
    const scroller=viewportRoot.current?.querySelector<HTMLElement>('.investment-main');
    if(scroller)readingPositions.current.set(view,scroller.scrollTop);
    if(view==='settings'&&settingsGroup==='data'&&sourceDetailsOpen&&next==='holdings'){const focus=document.activeElement;sourceFileOrigin.current={owner:navigationOwner,scroll:scroller?.scrollTop??0,personal:personalDestination.current,label:focus?.getAttribute('aria-label')??'',focus:focus instanceof HTMLElement?focus:null,fileOnly:focus?.getAttribute('aria-label')?.startsWith('打开来源 ')===true};readingPositions.current.set('holdings',0);}
    else if(next!=='holdings')sourceFileOrigin.current=null;else if(sourceFileOrigin.current)sourceFileOrigin.current.fileOnly=false;
    if(!restoringSecondary){
      if((next==='alerts'||next==='tasks'||next==='ai-records')&&next!==view){secondaryTrail.current=[...secondaryTrail.current,{owner:navigationOwner,view,group:settingsGroup,personal:personalDestination.current,menu:personalMenu,scroll:scroller?.scrollTop??0,focus:document.activeElement instanceof HTMLElement?document.activeElement:null,privateOrigin:privateAccessOrigin.current}].slice(-12);}
      else if(next!=='alerts'&&next!=='tasks'&&next!=='ai-records')secondaryTrail.current=[];
    }

    // Broker and fund are peer sources of the same asset workspace.
    if(next!==view&&['portfolio','funds'].includes(view)&&['portfolio','funds'].includes(next))readingPositions.current.set(next,scroller?.scrollTop??0);
    setPersonalMenu(null);
    if(!keepPersonal)personalDestination.current=false;
    if(next!=='settings')privateAccessOrigin.current=null;
    if(next==='settings'&&view!=='settings')lastBusinessView.current=view;
    const position={version:1 as const,view:next};
    setNavigation({owner:navigationOwner,position});writeWorkspaceNavigation(navigationOwner,position);
    if(!restoringSecondary){settingsTrail.current=[];settingsReturn.current=null;}settingsCurrent.current="index";
    setSettingsGroup("index");setQuery("");setStockSearchEntry(null);setPrivacyAcknowledged(false);setPendingLogout(false);
  };
  function navigateResearchTab(next:WorkspaceView){
    if(next===view||activeNavigationOwner.current!==navigationOwner)return;
    if(view==='research'&&next==='journal'&&ordinaryFrozenResearch?.scope===journalSourceScope){returnJournalFrozenResearch();return;}
    navigate(next,true);
  }
  function returnToArchivedSources(){
    const origin=sourceFileOrigin.current;if(!origin||origin.owner!==navigationOwner)return;
    sourceFileReturn.current=origin;readingPositions.current.set('settings',origin.scroll);
    navigate('settings',true,true);setSettingsGroup('data');setSourceDetailsOpen(true);personalDestination.current=origin.personal;
  }
  useMobileBack(view==='holdings'&&sourceFileOrigin.current?.owner===navigationOwner,returnToArchivedSources,25);
  useLayoutEffect(()=>{
    if(assetAccess.blocked||privacyHidden){sourceFileOrigin.current=null;sourceFileReturn.current=null;return;}
    const origin=sourceFileReturn.current;if(!origin||view!=='settings'||settingsGroup!=='data'||!sourceDetailsOpen)return;
    sourceFileReturn.current=null;if(origin.owner!==navigationOwner)return;
    const scroller=viewportRoot.current?.querySelector<HTMLElement>('.investment-main');if(!scroller)return;
    scroller.scrollTop=origin.scroll;const buttons=[...scroller.querySelectorAll<HTMLButtonElement>('.source-settings button')];
    const target=origin.focus?.isConnected&&origin.focus.getClientRects().length&&!origin.focus.closest('[hidden],[inert]')?origin.focus:origin.label?buttons.find(button=>button.getAttribute('aria-label')===origin.label):null;target?.focus({preventScroll:true});
  },[view,settingsGroup,sourceDetailsOpen,navigationOwner,assetAccess.blocked,privacyHidden]);
  function returnFromSecondary(){
    const origin=secondaryTrail.current.pop();
    if(!origin||origin.owner!==navigationOwner){navigate(view==='ai-records'?'research':'overview');return;}
    secondaryReturnFocus.current={owner:origin.owner,view:origin.view,focus:origin.focus};
    readingPositions.current.set(origin.view,origin.scroll);
    navigate(origin.view,true,true);setSettingsGroup(origin.group);
    personalDestination.current=origin.menu?false:origin.personal;privateAccessOrigin.current=origin.privateOrigin;setPersonalMenu(origin.menu);
  }
  useLayoutEffect(()=>{const origin=secondaryReturnFocus.current;if(!origin)return;if(origin.owner!==navigationOwner){secondaryReturnFocus.current=null;return;}if(origin.view!==view)return;secondaryReturnFocus.current=null;if(origin.focus?.isConnected&&!origin.focus.closest('[hidden]'))origin.focus.focus({preventScroll:true});},[view,navigationOwner,personalMenu]);
  useMobileBack((view==='alerts'||view==='tasks'||view==='ai-records')&&personalMenu===null,returnFromSecondary,20);
  function returnFromSettings(){
    if(settingsGroup==='data'&&sourceDetailsOpen){closeSourceDetails();return;}
    const previous=settingsTrail.current.pop();
    if(previous?.owner===navigationOwner){
      sourceSettingsChild.current=null;settingsReturn.current=previous;settingsCurrent.current=previous.group;setSourceDetailsOpen(false);setSettingsGroup(previous.group);return;
    }
    const sourceChild=sourceSettingsChild.current;if(sourceChild?.scope===sourceOverviewScope&&sourceChild.group===settingsGroup){sourceSettingsChild.current=null;sourceSettingsReturn.current=sourceChild;openSettingsGroup('sources',false);return;}
    const financialOrigin=financialSettingsOrigin.current;
    if(financialOrigin?.scope===financialSettingsScope){financialSettingsOrigin.current=null;secondaryReturnFocus.current={owner:navigationOwner,view:financialOrigin.view,focus:financialOrigin.focus};readingPositions.current.set(financialOrigin.view,financialOrigin.scroll);navigate(financialOrigin.view);return;}

    if(backupSettingsOpen){settingsCurrent.current='data';setSettingsGroup('data');return;}
    if(settingsGroup==='broker'){openSettingsGroup('data');return;}
    if(personalDestination.current&&settingsGroup==='login'){returnToPersonal();return;}
    if(settingsGroup!=='index'){openSettingsGroup('index',settingsIndexOrigin.current?.owner!==navigationOwner);return;}
    const origin=privateAccessOrigin.current;
    if(origin){navigate(origin.view,true);personalDestination.current=origin.personal;privateAccessOrigin.current=null;return;}
    if(personalDestination.current)returnToPersonal();else navigate(lastBusinessView.current);
  }
  useMobileBack(view==='settings'&&personalMenu===null,returnFromSettings,15);
  function openPersonalDestination(next: PersonalDestination) {
    privateAccessOrigin.current=null;
    personalOrigin.current = {view,page:personalMenu??'personal'};
    personalDestination.current = true;
    navigate(next === 'about' || next === 'account' ? 'settings' : next,true);
    if (next === 'account')setSettingsGroup('login');
    if (next === 'about')openSettingsGroup('about');
  }
  function returnToPersonal() {
    navigate(personalOrigin.current.view);
    personalDestination.current = false;
    setPersonalMenu(personalOrigin.current.page);
  }
  useMobileBack(personalDestination.current && personalMenu === null, returnToPersonal, 10);
  const requestLogout = () => { if (draftState.dirty || draftState.uncertain) setPendingLogout(true); else onLogout(); };
  const resumeDraftPage = (target:WorkspaceView) => {
    setDraftResume(previous=>({scope:journalSourceScope,view:target,revision:previous?.scope===journalSourceScope?previous.revision+1:1}));
    navigate(target);
  };
  const resumeAuxiliaryDraft = () => {
    if(monitoringState.uncertain){navigate('settings');openSettingsGroup('monitoring');return;}
    if(ordinaryUncertain){resumeDraftPage(ordinaryRecovery.recoveryPage);return;}
    if(ordinaryMarketDirty)navigate('market');
    else if(watchlistDraftDirty)navigate('watchlist');
    else if(ordinaryWatchDirty)navigate(ordinaryWatchRecoveryPage);
    else if(ordinaryJournalDirty)navigate('journal');
    else if(ordinaryResearchDirty)resumeDraftPage('research');
    else if(ordinaryValuationDirty)navigate('valuation');
    else if(settingsDirty){
      navigate('settings');
      if(monitoringState.dirty)openSettingsGroup('monitoring');
      else if(reportCurrencyDirty||reportCurrencySaving)openSettingsGroup('currency');
    }
  };
  const resumeLogoutDraft = () => {
    if(draftState.uncertain){
      if(!financialDraftState.uncertain&&monitoringState.uncertain){navigate('settings');openSettingsGroup('monitoring');}
      else if(!financialDraftState.uncertain&&ordinaryUncertain)resumeDraftPage(recoveryPage);
      else navigate(recoveryPage);
      return;
    }
    if(!financialPending&&auxiliaryDirty){resumeAuxiliaryDraft();return;}
    navigate(draftState.label.includes('文件')?'holdings':lastBusinessView.current);
  };

  const fundReadPending=draftState.uncertain&&draftState.label.includes("基金")&&!draftState.label.includes("文件");
  const valuationReadPending=draftState.uncertain&&draftState.label.includes("估值")&&!draftState.label.includes("文件")&&!fundReadPending;
  const recoveryPage=draftState.recoveryPage??(fundReadPending?"funds":valuationReadPending?"valuation":"holdings");
  const recoveryWarning=ordinaryValuationUncertain&&!financialDraftState.uncertain?'普通估值与机会保存结果尚未核实。请返回原表单核对本次记录。':draftState.recoveryLabel?`${draftState.recoveryLabel}结果尚未核实。请先返回原表单核对本次记录；退出或注销后重新登录须先核对，不能重复提交。`:null;
  const matches = workspaceNavigation.filter(item => item.label.includes(query.trim()));
  const securityMatches = query.trim() ? (ordinaryWatchlist.state.view?.entries??[]).filter(entry=>`${entry.name} ${entry.symbol}`.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())) : [];
  useMobileBack(view==='settings'&&settingsGroup==='data'&&sourceDetailsOpen,closeSourceDetails,35);
  const current = workspaceRoutes.find(item => item.id === view)!;
  const isResearchWorkspace=researchNavigation.some(item=>item.id===view);
  const [researchToolsFor,setResearchToolsFor]=useState<{view:WorkspaceView;owner:string}|null>(null);
  const [researchToolsOutlet,setResearchToolsOutlet]=useState<HTMLDivElement|null>(null);
  const privateResearchEntry=useRef<HTMLDetailsElement>(null);
  const privateResearchReturn=useRef<HTMLButtonElement|null>(null);
  const researchToolsOpen=isResearchWorkspace&&researchToolsFor?.view===view&&researchToolsFor.owner===journalSourceScope;
  const closeResearchTools=useCallback(()=>setResearchToolsFor(null),[]);
  useMobileBack(researchToolsOpen,closeResearchTools,950);
  useEffect(()=>{setResearchToolsFor(null);privateResearchReturn.current=null;if(privateResearchEntry.current)privateResearchEntry.current.open=false},[view,journalSourceScope]);
  const privateResearchAvailable=isResearchWorkspace&&Boolean(ledger)&&!guest&&!assetAccess.blocked&&!privacyHidden;
  const privateResearchLabel=view==='journal'?'私人日志与会议':view==='research'?'私人公司研究':'私人估值与机会';
  function openPrivateResearch(){
    const entry=privateResearchEntry.current;
    if(!entry||!privateResearchAvailable)return;
    privateResearchReturn.current=viewportRoot.current?.querySelector<HTMLButtonElement>('.research-topbar-more')??null;
    closeResearchTools();entry.open=true;
    requestAnimationFrame(()=>{if(entry.isConnected&&entry.open){entry.scrollIntoView({block:'start'});entry.querySelector('summary')?.focus({preventScroll:true});}});
  }

  const isAssetView=view==='portfolio'||view==='funds';
  const assetEntryMode=isAssetView?(assetAccess.blocked?'unlock':guest?'login':!ledger?'restore':privacyHidden?'privacy':null):null;
  const renderHome: HomeRenderer = sources => <MobileHome active={view==='overview'} onNavigate={navigate} {...sources} />;
  const panelRefresh=useMemo(()=>({}),[profile,ledger,preferences,sessionMode,ordinaryNamespace,ordinarySourceId,sourceKnown,ordinaryWatchlist.readonly,assetAccess.blocked,privacyHidden]);
  const aiSettingsStore=useContext(ServiceSettingsContext);
  const aiSettingsSnapshot=useMemo<AiSettingsSnapshot>(
    ()=>({epoch:`${aiPermissionScope}:${privacyHidden}`,current:null}),[aiPermissionScope,privacyHidden,aiSettingsStore?.scope,aiSettingsStore?.writable]);
  useEffect(()=>{
    if(guest||assetAccess.blocked||privacyHidden||!aiSettingsStore)return;
    void readAiSettings(aiSettingsSnapshot,aiSettingsStore).catch(()=>{});
  },[aiSettingsSnapshot,guest,assetAccess.blocked,privacyHidden]);
  return <ResearchWorkspaceToolsContext.Provider value={{view,outlet:researchToolsOpen?researchToolsOutlet:null,close:closeResearchTools,trigger:()=>viewportRoot.current?.querySelector<HTMLButtonElement>('.research-topbar-more')??null}}><OrdinaryResearchCompanyProvider scope={JSON.stringify([journalSourceScope,watchlistResearchTarget?.revision])}><AssetPlatformRangeContext.Provider value={platformRange}><SettingsSourceHostContext.Provider value={{target:sourceHost,dataTarget:dataHost,brokerTarget:brokerHost,sessionTarget:sessionHost,aiSnapshot:aiSettingsSnapshot,onBrokerSettings:trigger=>openConfigurationFromWorkspace('broker',trigger)}}><AssetSourceContext.Provider value={assetSource}><AssetLiveContext.Provider value={isAssetView&&!assetAccess.blocked&&!privacyHidden}><AssetSourceNavigationContext.Provider value={source=>{if(source==='funds')navigate('funds');else{setAssetSource(source);navigate('portfolio')}}}><main ref={viewportRoot} className={`investment-workspace workspace-product ${guest ? "is-guest" : ""}`} data-page={view} data-workspace-family={researchNavigation.some(item=>item.id===view)?'research':undefined} data-viewport-insets={isTauri() && /Android/i.test(navigator.userAgent) ? 'native' : undefined} data-chrome-layout="safe-viewport" data-workspace-depth={showBottomNavigation?"root":"detail"} data-bottom-navigation={showBottomNavigation?'visible':'hidden'} data-asset-entry={assetEntryMode??undefined} data-layout={['settings','alerts','tasks','ai-records'].includes(view)?'detail':'workspace'} data-settings-group={settingsGroup} data-skin={appSkin(view==='overview'&&displayPreferences.skin!=='dark'?'classic':displayPreferences.skin).id} data-density={displayPreferences.density} data-up={displayPreferences.up} style={{...skinStyle(view==='overview'&&displayPreferences.skin!=='dark'?'classic':displayPreferences.skin),'--ui-accent':themeColors[displayPreferences.theme]} as import('react').CSSProperties}>
    <aside className="investment-sidebar" inert={personalMenu !== null}>
      <div className="investment-brand"><strong>投资工作台</strong></div>
      <nav className="investment-nav" aria-label="主导航">
        {workspaceNavigation.filter(item => item.id !== "settings").map(item =>
          <button type="button" aria-label={item.label} aria-current={view === item.id ? "page" : undefined} className={view === item.id ? "is-active" : ""} key={item.id} onClick={() => {if(item.id==='market'){setHomeShortcutEntry(previous=>({scope:journalSourceScope,view:'market',revision:(previous?.revision??0)+1}));readingPositions.current.set('market',0);}navigate(item.id)}}><Icon name={item.icon} /><span>{item.label}</span></button>)}
      </nav>
      <button type="button" aria-label="设置" aria-current={view === "settings" ? "page" : undefined} className={`investment-settings ${view === "settings" ? "is-active" : ""}`} onClick={() => navigate("settings")}><Icon name="settings" /><span>设置</span></button>
    </aside>
    <section className="investment-main" inert={personalMenu !== null}>
      {!assetAccess.blocked&&!privacyHidden&&foregroundFinance}
      <WorkspaceTopbar onResearchTools={isResearchWorkspace?()=>setResearchToolsFor({view,owner:journalSourceScope}):undefined} researchToolsOpen={researchToolsOpen} accountName={guest?'':profile.username} accountAvatar={googleAccount&&!guest?googleAvatar:null} accountOwner={navigationOwner} label={isAssetView?'资产':researchNavigation.some(item=>item.id===view)?'研究':current.label} assetPage={isAssetView} assetSource={assetEntryMode?undefined:view==='funds'?'funds':view==='portfolio'?assetSource:undefined} personalOpen={personalMenu!==null} onPersonal={()=>setPersonalMenu('personal')} onSource={source=>{if(source==='funds')navigate('funds');else{setAssetSource(source);navigate('portfolio')}}} onSearch={()=>{if(activeNavigationOwner.current!==navigationOwner)return;stockSearchOrigin.current=view;navigate('watchlist');setStockSearchEntry({namespace:ordinaryNamespace,query:'',revision:Date.now()});}} onAlerts={()=>navigate('alerts')}/>

      {query.trim() && <section className="workspace-search-results" aria-label="功能查找结果">
        {securityMatches.map(entry=><button type="button" key={entry.id} onClick={()=>{setQuery('');openSecurityModule(entry,'research')}}>{entry.name} · {entry.symbol}</button>)}
        {matches.map(item => <button type="button" key={item.id} onClick={() => {setQuery('');navigate(item.id)}}>{item.label}</button>)}
        {!matches.length&&!securityMatches.length&&<p>没有匹配的公司、基金或功能。</p>}
      </section>}
      <div className="workspace-feedback" aria-busy={busy}>
        {!guest && ['offline','verification_pending','verification_failed'].includes(sessionMode ?? '') && <section hidden={view!=='settings'||settingsGroup!=='login'} className="workspace-session-notice" aria-label="当前身份状态" role="status">
          <span>{sessionMode==='offline'?'离线 · 未核验撤销状态':'状态待核验 · 财务操作已暂停'}</span>
          {!googleAccount && sessionMode!=='verification_pending' && <button type="button" disabled={busy} onClick={onCheck}>{sessionMode==='offline'?'重新验证在线会话':'检查当前会话'}</button>}
        </section>}
        {sourceKnown&&ordinarySource?.readonly&&['overview','market','watchlist','research','valuation','opportunities','journal','alerts','tasks','ai-records'].includes(view)&&<div className="ordinary-source-notice" role="status"><span>正在查看只读恢复资料</span><button type="button" onClick={()=>{navigate('settings');openSettingsGroup('data');}}>管理资料来源</button></div>}
        {(windowCloseError||feedback?.error)&&<div className="workspace-operation-feedback" tabIndex={windowCloseError||feedback?.error?0:undefined} aria-label="操作反馈" onKeyDown={event=>{if(event.key==="Escape")event.currentTarget.blur();}}>
        {windowCloseError && !pendingWindowClose && <p role="alert" className="workspace-feedback-error">{windowCloseError}。请先保存或确认当前草稿，再退出软件。</p>}
        {feedback?.error && <p role="alert" className="workspace-feedback-error">{feedback.error}</p>}
        </div>}
      </div>
      {personalDestination.current && view!=='alerts'&&view!=='tasks'&&view!=='ai-records' && view!=='settings' && <button type="button" className="personal-destination-back" onClick={returnToPersonal}><WorkspaceIcon name="arrow"/><span>返回个人中心</span></button>}

      <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view === 'overview'}><section className="workspace-page workspace-ordinary-page">
        <MobileHome active={view==='overview'} locked={false} onReminderOpen={openHomeReminder} researchSource={{namespace:ordinaryNamespace,sourceId:ordinarySourceId,known:sourceKnown,entries:ordinaryWatchlist.state.view?.entries??[],active:view==='overview'}} onNavigate={navigate} />
      </section></WorkspacePanel>
      <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view === 'watchlist'}><section className="workspace-page workspace-ordinary-page"><OrdinaryWatchlist onSearchClose={()=>{const previous=stockSearchOrigin.current;stockSearchOrigin.current=null;if(previous&&previous!=='watchlist')navigate(previous)}} searchEntry={stockSearchEntry?.namespace===ordinaryNamespace?stockSearchEntry:undefined} managementEntry={homeShortcutEntry?.scope===journalSourceScope&&homeShortcutEntry.view==='watchlist'?homeShortcutEntry.revision:undefined} key={ordinarySourceId} namespace={ordinaryNamespace} watchlist={ordinaryWatchlist} onReminders={openFinancialReminders} onNotes={openWatchlistNotes} onDraftChange={setWatchlistDraftDirty} active={view==='watchlist'} retainReadingOrigin={(['settings','alerts','tasks'].includes(view)&&financialSettingsOrigin.current?.scope===financialSettingsScope)||(Boolean(securityTarget?.fromDetail)&&researchNavigation.some(item=>item.id===view))} readBlocked={ordinaryResearchDirty||ordinaryResearchUncertain||ordinaryValuationDirty||ordinaryValuationUncertain||ordinaryJournalDirty||ordinaryJournalUncertain||ordinaryWatchDirty||ordinaryWatchUncertain} onResearch={security=>openSecurityModule(security,'research','security',true)} onOpenModule={(mode,security)=>openSecurityModule(security,mode,'security',true)} /></section></WorkspacePanel>
      <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view==='market'} preload><MarketWorkspace onSearch={query=>{stockSearchOrigin.current='market';navigate('watchlist');setStockSearchEntry({namespace:ordinaryNamespace,query,revision:Date.now()});}} volatilityEntry={homeShortcutEntry?.scope===journalSourceScope&&homeShortcutEntry.view==='market'?homeShortcutEntry.revision:undefined} onResearchHandoff={sourceKnown?handoffMarketResearch:undefined} onDraftChange={setOrdinaryMarketDirty} onUncertainChange={setOrdinaryMarketUncertain} key={ordinarySourceId} namespace={ordinaryNamespace} sourceId={ordinarySourceId} sourceKnown={sourceKnown} readonly={ordinaryWatchlist.readonly||!sourceKnown} active={view==='market'} onWatchlist={()=>navigate('watchlist')} onResearch={()=>navigate('research')} onRules={openMonitoringFromWorkspace}/></WorkspacePanel>
      {researchToolsOpen&&<WorkspaceConfirmDialog label="研究更多" title={`${researchNavigation.find(item=>item.id===view)?.label??'研究'} · 更多`} onCancel={closeResearchTools} dismissOnBackdrop className="research-tools-dialog"
        actions={<button type="button" onClick={closeResearchTools}>完成</button>}>
        <div className="research-tools-content" ref={setResearchToolsOutlet}/>
        {privateResearchAvailable&&<button type="button" className="research-private-tool" onClick={openPrivateResearch}>{privateResearchLabel}<WorkspaceIcon name="arrow"/></button>}
      </WorkspaceConfirmDialog>}
      {researchNavigation.some(item=>item.id===view)&&<div className="research-workspace-tabs"><ResearchPageHeading active={view} onNavigate={navigateResearchTab}/></div>}
      <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view === 'research'}><ResearchPageLayout><OrdinaryResearch onFrozenReturn={ordinaryFrozenResearch?.scope===journalSourceScope?returnJournalFrozenResearch:undefined} frozenResearchRequest={ordinaryFrozenResearch?.scope===journalSourceScope?ordinaryFrozenResearch:null} onJournal={openResearchJournal} embedded active={view==='research'} resumeDraftRevision={draftResume?.scope===journalSourceScope&&draftResume.view==='research'?draftResume.revision:undefined} marketInsightHandoff={marketHandoff} onMarketReturn={()=>navigate('market')} onMarketDismiss={()=>setMarketResearchHandoff(null)} onTasks={trigger=>{readingPositions.current.set('ai-records',0);navigate('ai-records');const origin=secondaryTrail.current.at(-1);if(origin)origin.focus=trigger;}} key={ordinarySourceId} displaySource={ordinarySourceId} readonly={ordinaryWatchlist.readonly} watchlistTarget={securityTarget} onTargetDismiss={()=>setWatchlistResearchTarget(null)} targetReturn={securityTarget?.origin==='home'?{label:'返回首页',onReturn:returnHomeCompany}:securityTarget?.fromDetail?{label:'返回个股详情',onReturn:()=>navigate('watchlist')}:undefined} namespace={guest?'guest':`account:${profile.username}`} entries={ordinaryWatchlist.state.view?.entries??[]} onDraftChange={setOrdinaryResearchDirty} onUncertainChange={setOrdinaryResearchUncertain} onDecisionHandoff={ordinaryDecisionHandoff} onWatchlist={()=>navigate('watchlist')}/></ResearchPageLayout></WorkspacePanel>
      <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view==='valuation'||view==='opportunities'}><OrdinaryResearch embedded active={view==='valuation'||view==='opportunities'} workspaceTabsShared key={ordinarySourceId} displaySource={ordinarySourceId} readonly={ordinaryWatchlist.readonly} mode={view==='opportunities'?'opportunities':'valuation'} watchlistTarget={securityTarget} onTargetDismiss={()=>setWatchlistResearchTarget(null)} targetReturn={securityTarget?.origin==='home'?{label:'返回首页',onReturn:returnHomeCompany}:securityTarget?.fromDetail?{label:'返回个股详情',onReturn:()=>navigate('watchlist')}:undefined} namespace={guest?'guest':`account:${profile.username}`} entries={ordinaryWatchlist.state.view?.entries??[]} onDraftChange={setOrdinaryValuationDirty} onUncertainChange={setOrdinaryValuationUncertain} onDecisionHandoff={ordinaryDecisionHandoff} onWatchlist={()=>navigate('watchlist')}/></WorkspacePanel>
      {view==='journal'&&!journalSourceOrigin.current&&securityTarget&&(securityTarget.fromDetail||securityTarget.origin==='home')&&
        <WorkspaceSectionHeading inline className="ordinary-research-target" title={securityTarget.origin==='home'?'来自首页':'来自个股'} backLabel={securityTarget.origin==='home'?'返回首页':'返回个股详情'} onBack={securityTarget.origin==='home'?returnHomeCompany:()=>navigate('watchlist')}/>}
      <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view === 'journal'}><OrdinaryResearch embedded active={view==='journal'} workspaceTabsShared key={ordinarySourceId} displaySource={ordinarySourceId} readonly={ordinaryWatchlist.readonly} mode="journal" onOpenResearch={openJournalFrozenResearch} journalEntryRevision={journalSourceOrigin.current?.scope===journalSourceScope?journalSourceOrigin.current.entryRevision:undefined} journalTarget={journalSourceOrigin.current?.scope===journalSourceScope?journalSourceOrigin.current.target:undefined} journalReturn={journalSourceOrigin.current?.scope===journalSourceScope?returnJournalSource:undefined} namespace={guest?'guest':`account:${profile.username}`} entries={ordinaryWatchlist.state.view?.entries??[]} decisionSeed={ordinaryDecisionSeed} onDraftChange={setOrdinaryJournalDirty} onUncertainChange={setOrdinaryJournalUncertain} onWatchlist={()=>navigate('watchlist')}/></WorkspacePanel>
      <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view==='alerts'||view==='tasks'||view==='ai-records'}><div className="secondary-workspace-page"><WorkspacePageHeading title={view==='alerts'?'提醒中心':'后台任务'} backLabel="返回来源页面" onBack={returnFromSecondary}/><div className={view==='alerts'?"secondary-workspace-content":"secondary-workspace-content background-task-content"}>
       {view!=='alerts'&&<WorkspaceSectionTabs className="background-task-tabs" label="后台任务类型" items={['跟踪任务','AI任务记录']} value={view==='ai-records'?'AI任务记录':'跟踪任务'} onChange={label=>navigate(label==='AI任务记录'?'ai-records':'tasks',true,true)}/>}
       <div className={view==='tasks'?'background-task-columns':'background-task-layout-pass'}><div className={view==='alerts'?'background-task-layout-pass':'background-task-main'}>
       <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view==='ai-records'}><AiTaskRecords workbench key={ordinarySourceId} scope={JSON.stringify([navigationOwner,ordinaryNamespace,ordinarySourceId])} ordinaryNamespace={ordinaryNamespace} active={view==='ai-records'} request={operation=>invoke('ordinary_research_action',{request:{namespace:ordinaryNamespace,security:null,operation}})}/></WorkspacePanel>
       <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view==='alerts'||view==='tasks'}><OrdinaryResearch notificationTarget={view==='alerts'&&homeNotification?.scope===JSON.stringify([navigationOwner,ordinaryNamespace,ordinarySourceId])?homeNotification.target:null} embedded active={view==='alerts'||view==='tasks'} key={ordinarySourceId} displaySource={ordinarySourceId} readonly={ordinaryWatchlist.readonly} mode={view==='tasks'?'tasks':'alerts'} namespace={guest?'guest':`account:${profile.username}`} entries={ordinaryWatchlist.state.view?.entries??[]} onDraftChange={setOrdinaryWatchDirty} onUncertainChange={setOrdinaryWatchUncertain} onWatchRecoveryPage={setOrdinaryWatchRecoveryPage} onWatchlist={()=>navigate('watchlist')}/></WorkspacePanel>
       </div>
       {view==='tasks'&&<PublicBackgroundTasks active={true}/>}
       </div>
      </div></div></WorkspacePanel>
      {guest && !isAssetView && !['settings','overview','watchlist','research','valuation','opportunities','journal','alerts','tasks','ai-records','market'].includes(view) && <section className="workspace-page workspace-guest-page"><header className="workspace-page-head"><div><h1>{current.label}</h1></div></header><GuestWorkspace view={view as Exclude<WorkspaceView,'settings'|'ai-records'>} onNavigate={navigate} onRequireAccess={()=>{privateAccessOrigin.current={view,personal:personalDestination.current};navigate('settings');setSettingsGroup('login')}} /></section>}
      {!ledger && !guest && !isAssetView && !assetAccess.blocked && !['settings','overview','watchlist','research','valuation','opportunities','journal','alerts','tasks','ai-records','market'].includes(view) && <section className="workspace-private-access asset-access-panel workspace-form-layout" aria-label="财务访问状态"><WorkspaceContentHeading title="财务访问尚未就绪" description="尚未取得当前账号的财务访问权限。原资料保持不变。"/><WorkspaceFormActions><button type="button" onClick={() => {navigate("settings");openSettingsGroup("login")}}>打开账户设置</button><button type="button" onClick={onCheck} disabled={busy}>检查当前会话</button></WorkspaceFormActions></section>}
      {/* Keep this keyed identity ledger at the same reconciliation position on every route. */}
      <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={['portfolio','funds','holdings','research','valuation','opportunities','journal'].includes(view) || view==='settings' && settingsGroup!=='about'}>
        {view==='holdings'&&sourceFileOrigin.current?.owner===navigationOwner&&!assetAccess.blocked&&!privacyHidden&&<WorkspaceSectionHeading className="source-file-return-heading" title={sourceFileOrigin.current.fileOnly?"文件来源核对":"账户与来源"} backLabel="返回已归档来源" onBack={returnToArchivedSources}/>}
        {assetEntryMode?<AssetEntryGate mode={assetEntryMode} pending={assetEntryMode==='restore'&&assetAccess.required&&!feedback?.error||assetEntryMode==='unlock'&&assetAccess.required&&!assetAccess.error&&(!assetAccess.status||assetAccess.status.deviceSecure&&assetEntryIntent===navigationOwner)} busy={assetEntryMode==='unlock'&&assetAccess.isAuthenticating()||assetEntryMode==='restore'&&busy} deviceSecure={assetAccess.status?.deviceSecure!==false} error={assetEntryMode==='restore'?feedback?.error:assetAccess.error} onUnlock={()=>void assetAccess.request(assetAccess.status?.deviceSecure===false?'configure':'unlock')} onResume={onCheck} onLogin={()=>openConfigurationFromWorkspace('login',document.activeElement instanceof HTMLElement?document.activeElement:null)} onPrivacy={()=>openConfigurationFromWorkspace('privacy',document.activeElement instanceof HTMLElement?document.activeElement:null)}/>:assetAccess.blocked ? !guest && !['settings','overview','watchlist','research','valuation','opportunities','journal','alerts','tasks','ai-records','market'].includes(view) && <div className="workspace-private-access"><AssetAccessPanel access={assetAccess} /></div> : privacyHidden ? ["portfolio","funds","holdings"].includes(view) && <section className="workspace-privacy-curtain workspace-private-access asset-access-panel workspace-form-layout" aria-label="财务内容已隐藏"><WorkspaceContentHeading title="财务内容已隐藏" description="隐私设置已隐藏财务内容，原资料仍保留在加密库。"/><WorkspaceFormActions><button type="button" onClick={event=>openConfigurationFromWorkspace('privacy',event.currentTarget)}>打开隐私设置</button></WorkspaceFormActions></section> : <details ref={isResearchWorkspace?privateResearchEntry:undefined} hidden={view==="settings"} onToggle={event=>{if(isResearchWorkspace&&!event.currentTarget.open){privateResearchReturn.current?.focus({preventScroll:true});privateResearchReturn.current=null;}}} className={["research","valuation","opportunities","journal"].includes(view) ? "workspace-private-research-entry workspace-form-layout" : "workspace-ledger-container"} open={!["research","valuation","opportunities","journal"].includes(view) || undefined} aria-label={view === "journal" ? "身份私有投资日志" : (view === "valuation"||view === "opportunities") ? "身份私有估值档案" : view === "research" ? "身份私有研究档案" : undefined}><WorkspaceDisclosureSummary hidden={!["research","valuation","opportunities","journal"].includes(view)}>{view === "journal" ? "私人日志与会议" : (view === "valuation"||view === "opportunities") ? "私人估值与机会" : "私人公司研究"}</WorkspaceDisclosureSummary><SettingsSourceReturnContext.Provider value={view==='holdings'&&sourceFileOrigin.current?.owner===navigationOwner}><SourceFileReadingContext.Provider value={view==='holdings'&&sourceFileOrigin.current?.owner===navigationOwner&&sourceFileOrigin.current.fileOnly===true}><ResearchWorkspaceToolsContext.Provider value={null}>{ledger?.(view,navigate,setDraftState,renderHome)}</ResearchWorkspaceToolsContext.Provider></SourceFileReadingContext.Provider></SettingsSourceReturnContext.Provider></details>}
      </WorkspacePanel>
      <WorkspacePanel retainWhileHidden refreshToken={panelRefresh} active={view === "settings" && settingsGroup !== "about"}><SettingsPageLayout title={settingsGroup==='index'?'设置':settingsTitle(settingsGroup)} backLabel={backupSettingsOpen?`返回${backupParent}`:financialSettingsOrigin.current?.scope===financialSettingsScope?(financialSettingsOrigin.current?.view==='market'?'返回市场':financialSettingsOrigin.current?.view==='portfolio'?'返回盈透更多':'返回来源页面'):sourceSettingsChild.current?.scope===sourceOverviewScope&&sourceSettingsChild.current.group===settingsGroup?'返回数据与备份':settingsGroup==='broker'?'返回数据与备份':settingsGroup==='data'&&sourceDetailsOpen?'返回数据与备份':settingsGroup==='index'?(privateAccessOrigin.current?'返回资产':personalDestination.current?'返回个人中心':'返回上一页'):'返回设置'} onBack={returnFromSettings}>
        {settingsGroup==='index'&&<SettingsIndex onOpen={(id,trigger)=>openSettingsGroup(id,true,trigger)}/>}
        <section hidden={settingsGroup!=='appearance'}><AppearanceSettings value={displayPreferences} onChange={setDisplayPreferences} onReportCurrency={!guest?()=>openSettingsGroup('currency'):undefined}/></section>
        <section hidden={settingsGroup!=='login'} className={`settings-card preference-settings-card account-session-settings workspace-form-layout has-account-cards`} aria-label="登录与账号管理">{guest?identitySettings:googleAccount?<GoogleAccountDetails avatar={googleAvatar} owner={navigationOwner} name={profile.username} email={profile.email} active={view==='settings'&&settingsGroup==='login'&&personalMenu===null} busy={busy} onCheck={onAccountCheck} onLogout={()=>setGoogleAccountAction('logout')} onSwitch={onSwitchGoogle?()=>setGoogleAccountAction('switch'):undefined}/>:<AccountProfileCard name={profile.username} email={profile.email} avatar={googleAvatar} owner={navigationOwner}><button type="button" className="google-account-check" onClick={()=>openSettingsGroup('devices')}>管理登录设备</button></AccountProfileCard>}</section>
        <section hidden={settingsGroup!=='notifications'} className="settings-group settings-notification-page">
          <NotificationSettingsView message={guest?'登录后可管理':assetAccess.blocked?'解锁资产后可管理':privacyHidden?'关闭财务隐藏后可管理':'打开资料库后可管理'}/>
          <div className="settings-session-host" ref={setSessionHost}/>
        </section>
        <section hidden={settingsGroup!=='broker'} className="settings-card preference-settings-card workspace-form-layout broker-connection-settings" aria-label="盈透连接">
          {(guest||!ledger||assetAccess.blocked||privacyHidden)&&<p>私人资料尚未打开。请先验证资产访问并打开原资料库，再管理券商连接。</p>}
          <div ref={setBrokerHost}/>
        </section>
        <section hidden={settingsGroup!=='monitoring'} className="monitoring-settings-mount"><MonitoringSettingsView key={`${ordinaryNamespace}:${ordinarySourceId}`} namespace={ordinaryNamespace} sourceId={ordinarySourceId} onStateChange={setMonitoringState} onWatchlist={()=>navigate('watchlist')} onMarket={()=>navigate('market')} onTasks={()=>navigate('tasks')}/></section>
        <section hidden={settingsGroup!=='recovery'} className="settings-card preference-settings-card account-session-settings workspace-form-layout"><p>使用原账号登录；本地加密备份的恢复与登录账号恢复分别核对。</p><WorkspaceFormActions>{guest?<button type="button" onClick={()=>openSettingsGroup('login')}>返回登录</button>:<button type="button" onClick={()=>openSettingsGroup('devices')}>查看登录设备</button>}<button type="button" onClick={event=>openSettingsGroup(guest?'data':'backup-private',true,event.currentTarget)}>恢复本机备份</button></WorkspaceFormActions></section>
        <section hidden={settingsGroup!=='data'&&!backupSettingsOpen} id="settings-data" tabIndex={-1} className="settings-group settings-data-layout workspace-form-layout" aria-label={settingsTitle(settingsGroup)}>
          <div hidden={settingsGroup!=='data'||sourceDetailsOpen} className="settings-data-overview">
            <section className="settings-management-card settings-management-group" aria-label="来源与连接">
              <h2>来源与连接</h2>
              <button className="settings-management-link" type="button" onClick={event=>openSourceDetails(event.currentTarget)}>
                <SettingsManagementRow icon="file" title="已归档来源"/><WorkspaceIcon name="arrow"/>
              </button>
              <button className="settings-management-link" type="button" onClick={event=>openSourceSettingsChild('broker',event.currentTarget)}>
                <SettingsManagementRow icon="sync" title="盈透连接"/><WorkspaceIcon name="arrow"/>
              </button>
            </section>
            <section className="settings-management-card settings-management-group" aria-label="备份与恢复">
              <h2>备份与恢复</h2>
              <button className="settings-management-link" type="button" onClick={event=>openSettingsGroup('backup-ordinary',true,event.currentTarget)}>
                <SettingsManagementRow icon="book" title="普通资料" description="自选与公开资料"/><WorkspaceIcon name="arrow"/>
              </button>
              {!guest&&<button className="settings-management-link" type="button" onClick={event=>openSettingsGroup('backup-private',true,event.currentTarget)}>
                <SettingsManagementRow icon="shield" title="私人资产" description="账本与加密备份"/><WorkspaceIcon name="arrow"/>
              </button>}
              {!guest&&!assetAccess.blocked&&<button className="settings-management-link" type="button" onClick={event=>openSettingsGroup('backup-configuration',true,event.currentTarget)}>
                <SettingsManagementRow icon="sliders" title="应用配置" description="偏好设置与 AI 配置"/><WorkspaceIcon name="arrow"/>
              </button>}
            </section>
          </div>
          <div className="settings-backup-page" hidden={settingsGroup!=='backup-ordinary'}>
            <OrdinaryBackupPanel embedded key={ordinaryNamespace} namespace={ordinaryNamespace} blocked={busy||auxiliaryDirty||ordinaryUncertain} transientBlocked={busy&&!auxiliaryDirty&&!ordinaryUncertain} blockedReason={busy?'当前操作尚未结束，请完成后再备份或切换资料。':ordinaryUncertain?`${ordinaryRecovery.recoveryLabel}结果待核对，请先查询原结果；不要重复保存。`:`${auxiliaryLabel}尚未处理。请先核对并保留草稿，或完成保存，再备份或切换资料。`} onResolveBlocked={!busy?resumeAuxiliaryDraft:undefined} onStatus={setOrdinarySource} />
          </div>
          {!guest&&<div className="settings-backup-page" hidden={settingsGroup!=='backup-private'} key={navigationOwner}>
            {(assetAccess.blocked||privacyHidden||!ledger)&&<div className="settings-management-card">
              <p>{assetAccess.blocked?'解锁资产后可管理备份。':privacyHidden?'关闭财务隐藏后可管理备份。':'打开资料库后可管理备份。'}</p>
            </div>}
            <div className="settings-private-data workspace-form-layout" ref={setDataHost}/>
          </div>}
          {!guest&&<div className="settings-backup-page" hidden={settingsGroup!=='backup-configuration'}>
            {assetAccess.blocked?<div className="settings-management-card"><p>解锁资产后可管理备份。</p></div>
              :view==='settings'&&settingsGroup!=='about'&&<ConfigurationBackupPanel embedded blocked={busy||auxiliaryDirty}/>}
          </div>}
          <div hidden={!sourceDetailsOpen} className="settings-source-detail" ref={setSourceHost}/>
        </section>
        <section id="settings-security" hidden={settingsGroup!=='security'} tabIndex={-1} className="settings-group workspace-form-layout" aria-label="账号与安全"><AccountSecuritySettings key={`security:${guest?'guest':profile.username}`} guest={guest} access={assetAccess} onDevices={()=>openSettingsGroup('devices')} onRecovery={()=>openSettingsGroup('recovery')} onPrivacy={trigger=>openSettingsGroup('privacy',true,trigger)}/>{identityProtectionSettings}</section>
        {guest && <>
          <section hidden={settingsGroup!=='devices'} className="settings-card preference-settings-card account-session-settings workspace-form-layout"><p>访客模式没有账号会话。登录后可查看当前账号的设备并撤销会话。</p><button type="button" onClick={()=>openSettingsGroup('login')}>登录与账号管理</button></section>
          <section hidden={settingsGroup!=='privacy'} id="settings-privacy" tabIndex={-1} className="privacy-settings-mount" aria-label="隐私与显示"><PrivacySettingsView guest/></section>
          <section hidden={settingsGroup!=='ai'} id="settings-ai" tabIndex={-1} className="ai-settings-mount" aria-label="AI 服务与模型"><AiPermissionSettingsView guest/></section>
        </>}
        {!guest && <>
        <section hidden={settingsGroup!=='privacy'} id="settings-privacy" tabIndex={-1} className="privacy-settings-mount workspace-privacy-settings" aria-label="隐私与显示"><PrivacySettingsView guest={false} hidden={privacyHidden} ready={Boolean(preferences)} acknowledged={privacyAcknowledged} busy={busy} saving={privacySaving} saveDisabled={busy||privacySaving||!preferences||!onSavePreferences||!privacyHidden&&!privacyAcknowledged} error={privacyError} notice={privacyNotice} onAcknowledged={setPrivacyAcknowledged} onToggle={()=>void savePrivacy(!privacyHidden)}/></section>
        <section hidden={settingsGroup!=='currency'} id="settings-currency" tabIndex={-1} className="settings-card preference-settings-card workspace-form-layout" aria-label="工作区与报表口径">
          <WorkspaceContentHeading title="报表显示" icon="coins" description="默认报告币用于新报表显示；原交易币种与已冻结报表保持原口径。"/><p>汇率未确认时，换算结果显示未知。</p>
          <WorkspaceFormSection title="显示设置"><label>默认报告币<select aria-label="默认报告币" value={reportCurrencyDraft} disabled={busy || reportCurrencySaving || !preferences} onChange={event => { setReportCurrencyDraft(event.target.value); setReportCurrencyError(""); setReportCurrencyNotice(""); }}>
            <option value="">自动选择（单一账户币种，否则 USD）</option>
            {["CNY", "USD", "HKD", "EUR", "JPY", "GBP"].map(currency => <option value={currency} key={currency}>{{CNY:"人民币",USD:"美元",HKD:"港元",EUR:"欧元",JPY:"日元",GBP:"英镑"}[currency]}（{currency}）</option>)}
            {reportCurrencyDraft && !["CNY", "USD", "HKD", "EUR", "JPY", "GBP"].includes(reportCurrencyDraft) && <option value={reportCurrencyDraft}>{reportCurrencyDraft}</option>}
          </select></label></WorkspaceFormSection>
          <WorkspaceFormActions><button type="button" disabled={busy || reportCurrencySaving || reportCurrencyConflict || !preferences || !onSavePreferences || !reportCurrencyDirty} onClick={() => void saveReportCurrency()}>{reportCurrencySaving ? "正在保存…" : "保存报告币偏好"}</button>
          {reportCurrencyDirty && <button type="button" className="secondary" disabled={busy || reportCurrencySaving} onClick={() => { setReportCurrencyDraft(preferences?.report_currency ?? ""); setReportCurrencyBase({ revision: preferences?.revision ?? -1, value: preferences?.report_currency ?? "" }); setReportCurrencyError(""); setReportCurrencyNotice("已放弃报告币修改，使用最新已读设置。"); }}>放弃报告币修改，使用最新已读设置</button>}</WorkspaceFormActions>
          {reportCurrencyConflict && <p role="alert">设置已被另一操作更新，报告币输入仍保留；请放弃本次修改并核对最新设置后重选。</p>}
          {!preferences && <p>尚未读取当前身份设置，不能保存报表口径。</p>}
          {reportCurrencyError && <p role="alert">{reportCurrencyError}；请先用“检查在线会话”重读当前身份设置，再决定是否重试。</p>}
          {reportCurrencyNotice && <p role="status">{reportCurrencyNotice}</p>}
        </section>
        <section hidden={settingsGroup!=='ai'} id="settings-ai" tabIndex={-1} className="ai-settings-mount" aria-label="AI 服务与模型">
          <AiPermissionSettingsView blocked={assetAccess.blocked} ready={Boolean(preferences)} enabled={aiEnabled} saving={aiSaving} disabled={busy || aiSaving || !preferences || !onSavePreferences} onToggle={()=>void saveAiExecution(!aiEnabled)} error={aiError}/>
          {view==='settings'&&settingsGroup==='ai'&&!assetAccess.blocked&&!privacyHidden&&
            <section className="ai-settings-controls workspace-form-layout"><AiModelSettings/></section>}
        </section>
        <section hidden={settingsGroup!=='devices'} id="settings-devices" tabIndex={-1} className="settings-card preference-settings-card account-session-settings workspace-form-layout"><p>核对登录设备与会话状态；撤销后，该设备需重新登录。</p>
          <WorkspaceFormActions><button type="button" onClick={onCheck} disabled={busy}>检查在线会话</button><button onClick={onDevices} disabled={busy}>读取设备列表</button><button className="danger-button" onClick={requestLogout} disabled={busy}>注销当前身份</button></WorkspaceFormActions>
          {pendingLogout && <div className="workspace-logout-confirm" role="alert"><p>{draftState.label || "财务草稿"}尚未保存。注销会丢弃当前输入；已确认记录保留在加密资料库。</p>
            {draftState.uncertain && <p>{recoveryWarning??(fundReadPending?"基金写入结果可能已保存。请先到资产中的基金核对本次原预览或来源；注销后须重新登录核对，不能直接重试。":valuationReadPending?"估值或机会写入结果可能已保存。请先到估值或机会观察核对原预览；注销后须重新登录核对，不能直接重试。":"文件确认结果可能已经写账，也可能没有写账。建议先读取当前文件的精确回执；注销后须重新登录核对，不能直接重试确认。")}</p>}
            <div className="settings-actions"><button type="button" onClick={resumeLogoutDraft}>{draftState.uncertain&&draftState.recoveryLabel?`先核对${draftState.recoveryLabel}结果`:fundReadPending ? "先核对基金保存结果" : valuationReadPending ? "先核对估值与机会保存结果" : draftState.uncertain ? "先核对文件回执" : draftState.label.includes("文件") ? "继续审阅文件" : "继续编辑当前工作区"}</button><button type="button" className="danger-button" disabled={busy} onClick={onLogout}>{draftState.uncertain ? "仍要注销，稍后重新登录核对回执" : "仍要注销并丢弃未保存输入"}</button></div>
          </div>}
          {devices.length > 0 && <SessionDeviceList devices={devices} current={profile.device_id} busy={busy} onRevoke={onRevoke}/>}
        </section>
        {!assetAccess.blocked && !privacyHidden && engineering && <details className="settings-card settings-sample"><summary>加密样本验收（非业务资料）</summary><p>用于验证加密保存与重新读取；不会同步或发送到外部服务。</p>
          <textarea aria-label="本地加密验收样本" value={sample} onChange={event => onSampleChange(event.target.value)} disabled={!sampleEnabled || busy} placeholder={sampleEnabled ? "输入仅在本机保存的验收样本" : "设计预览不写入真实样本"} />
          <button className="workspace-primary" onClick={onSaveSample} disabled={!sampleEnabled || busy}>保存本机样本 <Icon name="arrow" /></button>
        </details>}
        {!assetAccess.blocked && !privacyHidden && engineering && <details className="workspace-engineering-access"><summary>工程验证工具（独立于当前身份资料）</summary><div>{engineering}</div></details>}
        </>}
      </SettingsPageLayout></WorkspacePanel>
      {view==='settings'&&settingsGroup==='about'&&
        <AboutPanel buildInfo={buildInfo} onBack={returnFromSettings}/>}
    </section>
    <nav className="mobile-bottom-nav" hidden={!showBottomNavigation} aria-label="常用功能导航" inert={!showBottomNavigation || personalMenu !== null}>{mobileNavigation.map(item => <button type="button" key={item.id} aria-label={item.label} aria-current={mobileRouteGroup(view) === item.id ? 'page' : undefined} onClick={() => {if(item.id==='research')setWatchlistResearchTarget(null);if(item.id==='market'){setHomeShortcutEntry(previous=>({scope:journalSourceScope,view:'market',revision:(previous?.revision??0)+1}));readingPositions.current.set('market',0);}navigate(item.id==='portfolio'&&lastAssetRoot.current.owner===navigationOwner?lastAssetRoot.current.view:item.id)}}><Icon name={item.icon} /><span>{item.label}</span></button>)}</nav>
    {personalMenu && <PersonalMenu page={personalMenu} username={profile.username} avatar={googleAccount&&!guest?googleAvatar:null} owner={navigationOwner} guest={guest} onPage={setPersonalMenu} onClose={() => setPersonalMenu(null)} onNavigate={openPersonalDestination} />}
    {googleAccountAction&&<WorkspaceConfirmDialog
      label={googleAccountAction==='switch'?'切换 Google 账号':'退出登录'}
      title={googleAccountAction==='switch'?'切换 Google 账号':'退出登录'}
      onCancel={closeGoogleAccountAction} dismissOnBackdrop
      actions={<><button type="button" onClick={closeGoogleAccountAction}>取消</button>
        {(draftState.dirty||draftState.uncertain)&&<button type="button" onClick={()=>{closeGoogleAccountAction();resumeLogoutDraft()}}>{draftState.uncertain?'返回核对':'继续编辑'}</button>}
        <button type="button" className={googleAccountAction==='logout'?'danger-button':undefined} disabled={busy} onClick={()=>{
          closeGoogleAccountAction();
          if(googleAccountAction==='switch')onSwitchGoogle?.();
          else onLogout();
        }}>{googleAccountAction==='switch'?'选择 Google 账号':'确认退出'}</button></>}>
      <p>{googleAccountAction==='switch'?'选择另一个 Google 账号后，将打开该账号的资料。':'退出后，本机已保存的资料会保留。'}</p>
      {(draftState.dirty||draftState.uncertain)&&<p className="workspace-close-warning">{draftState.uncertain?(recoveryWarning??'有操作结果待核对。重新登录后请先核对原结果。'):`「${draftState.label||'草稿'}」尚未保存，继续将丢弃未保存内容。`}</p>}
    </WorkspaceConfirmDialog>}
    {pendingWindowClose && <WorkspaceConfirmDialog label="退出南枫智投" title="退出前确认" onCancel={()=>{setPendingWindowClose(false);setWindowCloseError("")}} actions={<><button type="button" ref={closeContinueButton} onClick={() => {setPendingWindowClose(false);setWindowCloseError("");resumeLogoutDraft()}}>{draftState.uncertain ? "返回核对回执" : "继续编辑"}</button><button type="button" className="danger-button" onClick={() => void confirmAndExit()}>{draftState.uncertain ? "退出，稍后核对回执" : "确认退出"}</button></>}>
      <p>{draftState.label || "财务草稿"}尚未保存。退出会结束当前编辑会话；已存检查点的草稿按原恢复规则保留，未落入检查点的输入和临时预览会丢失。已确认记录保持。</p>
      {draftState.uncertain && <p className="workspace-close-warning">{recoveryWarning??(fundReadPending?"基金写入结果可能已保存。请先到资产中的基金核对原预览或来源；若仍退出，重新登录后须先核对，不能重复提交。":valuationReadPending?"估值或机会写入结果可能已保存。请先到估值或机会观察核对原预览；若仍退出，重新登录后先核对，不能重复提交。":"文件确认结果可能已经写账，也可能没有写账。建议先返回文件页读取精确回执；若仍退出，重新登录后须先核对原回执，不要直接重复确认。")}</p>}
      {windowCloseError && <p role="alert" className="workspace-close-warning">{windowCloseError}</p>}
    </WorkspaceConfirmDialog>}
  </main></AssetSourceNavigationContext.Provider></AssetLiveContext.Provider></AssetSourceContext.Provider></SettingsSourceHostContext.Provider></AssetPlatformRangeContext.Provider></OrdinaryResearchCompanyProvider></ResearchWorkspaceToolsContext.Provider>;
}
