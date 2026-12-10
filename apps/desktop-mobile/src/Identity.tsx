import {BrokerCloseCollection} from './AssetMarketProvider';
import {isAccountAnalysisRead,isIdentityDisplayRead,retainsDisplaySession} from './identityDisplayRead';
import {retainVerifiedAccountAvatar} from './identityAvatar';
import {useIdentityReconnect} from './useIdentityReconnect';
import {assetRestoreDeadline} from './assetRestoreDeadline';
import {bindIbkrFileOwner} from './ibkrFileSelection';
import {bindEastmoneyFileOwner} from './eastmoneyFileSelection';
import {bindFundFileOwner} from './fundFileSelection';
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { Ledger, type LedgerDraftState, type LedgerEntryDraft, type LedgerTermRecoveryDraft, type LedgerFileRecoveryDraft, type LedgerPendingFileConfirmation, type LedgerResponse } from "./Ledger";
import { GoogleAccountEntry } from "./GoogleAccountEntry";
import { useOrdinaryAccountBinding } from './useOrdinaryAccountBinding';
import { InvestmentWorkspace } from "./InvestmentWorkspace";
import type { BuildInfo } from "./buildInformation";
import type { HomeRenderer } from "./MobileHome";
import type { WorkspaceView } from "./workspaceNavigation";
import type { WorkspacePreferences } from "./featureReviewCatalog";
import { createIdentityFinanceQueue } from "./identityFinanceQueue";
import type {DraftReceipt,DraftRef} from './PrivateCandidateCheckpoint';
import { validateReportCurrencyReceipt } from "./reportCurrencySave";
import { validateAiPermissionReceipt } from "./aiPermissionSave";
import { validateFeatureReviewReceipt } from "./featureReviewSave";
import {ProviderKeyContext,ServiceSettingsContext,type ProviderCredential,type ServiceSettings} from "./AiServiceConfiguration";
import {ConfigurationBackupContext,type PortableService} from './ConfigurationBackupPanel';
import {BrokerCredentialsContext,type BrokerStatus} from './BrokerTokenSettings';
import type {MonthReply} from './BrokerMonthSettings';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceIcon} from './WorkspaceIcon';
import './identity-entry-layout.css';
type Profile = { authority: string; user_id: string; username: string; email: string; device_id: string; verified_ms: number; expires_ms: number };
type Saved = { key: string; profile: Profile; offline_allowed: boolean; state: string };
type Result = { google_account?:boolean; google_avatar?:string|null; mode: string; profile: Profile | null; profiles: Saved[]; sample: string | null; preferences?: WorkspacePreferences | null; devices: { id: string; label: string; revoked: number; active: boolean }[]; message: string; error: string | null; access_id: string; finance: LedgerResponse | null;configuration?:any;private_task_draft?:DraftReceipt;private_task_draft_refs?:DraftRef[] };
type ServiceStatus = "checking" | "ready" | "offline" | "incompatible" | "unavailable";
type IdentityBridge = { invoke: typeof invoke; isAvailable: typeof isTauri };
const nativeBridge: IdentityBridge = { invoke, isAvailable: isTauri };
const reasons: Record<string, string> = {
  GOOGLE_NOT_CONFIGURED: "Google 登录配置尚未完成，请等待应用更新。",
  GOOGLE_LOGIN_CANCELLED: "已取消 Google 登录。",
  GOOGLE_ACCOUNT_UNAVAILABLE: "手机上没有可用的 Google 账号，请先在系统设置添加账号。",
  GOOGLE_LOGIN_UNAVAILABLE: "无法打开 Google 账号选择器，请检查 Google Play 服务后重试。",
  IDENTITY_WORKSPACE_MISSING: "原有本机资料未找到，已停止读取。",
  IDENTITY_WORKSPACE_UNAVAILABLE: "暂时无法读取原有本机资料，请稍后重试。",
  ASSET_ACCESS_LOCKED: "",
  ASSET_ACCESS_CHANGED: "",
  GOOGLE_SESSION_UNAVAILABLE: "无法读取已保存的 Google 会话，请稍后重试。",
  GOOGLE_LOGIN_PENDING: "Google 账号选择正在进行。",
  GOOGLE_CREDENTIAL_INVALID: "Google 凭据未通过检查，请重新选择账号。",
  GOOGLE_AUTH_REJECTED: "南枫云未接受 Google 授权，请检查登录配置后重试。",
  GOOGLE_EMAIL_UNVERIFIED: "Google 邮箱尚未通过验证。",
  GOOGLE_IDENTITY_REQUIRED: "请使用已验证的 Google 账号登录。",
  GOOGLE_DEVICE_MANAGEMENT_UNAVAILABLE: "Google 设备管理请前往 Google 账号的安全设置。",
  CLOUD_NETWORK_UNAVAILABLE: "南枫云连接失败，请检查网络后重试。",
  PREFERENCES_CONFLICT: "设置已经被另一操作更新，本次没有覆盖。请核对最新设置后重新选择。",
  NETWORK_UNAVAILABLE: "本机身份服务未连接。首次使用必须在线认证；已认证身份可明确选择离线进入。",
  INVALID_CREDENTIALS: "邮箱、用户名或密码不正确。", INVITE_INVALID: "邀请无效、已使用或已过期。",
  ACTIVATION_FAILED: "邀请激活未完成，账号可能已存在；请核对邀请。", INVALID_INPUT: "请核对输入，密码须为 12–128 个字符。",
  RATE_LIMITED: "尝试过于频繁，请一分钟后再试。", DEVICE_REVOKED: "此设备已撤销，本地身份已锁定。",
  SESSION_EXPIRED: "在线会话已过期。可重新登录，或明确选择已授权的离线使用。", SESSION_INVALID: "在线会话已失效，请重新登录。",
  IDENTITY_MISMATCH: "请求与当前身份不匹配，已拒绝。", NOT_SIGNED_IN: "请先登录或进入已授权的离线工作区。",
  AUTH_PROTOCOL: "身份服务响应无效，请检查本机服务版本。", RESET_INVALID: "恢复材料无效、已使用或过期。",
  ANDROID_OPERATION_UNAVAILABLE: "此动作尚未接通 Android 原生入口。",
};
const accessDeniedErrors = new Set(["DEVICE_REVOKED", "SESSION_EXPIRED", "SESSION_INVALID", "IDENTITY_MISMATCH", "NOT_SIGNED_IN"]);
export function Identity({ engineering, bridge = nativeBridge }: { engineering?: ReactNode; bridge?: IdentityBridge }) {
  const [state, setState] = useState<Result | null>(null);
  const [identityInitialized,setIdentityInitialized]=useState(false);
  const assetDisplayCache=useMemo(()=>new Map<string,unknown>(),[state?.profile?.authority,state?.profile?.user_id,state?.access_id]);
  useEffect(()=>{bindFundFileOwner(state?.profile?.user_id??'');bindEastmoneyFileOwner(state?.profile?.user_id??'');bindIbkrFileOwner(state?.profile?.user_id??'')},[state?.profile?.user_id]);
  useEffect(()=>()=>{bindFundFileOwner('');bindEastmoneyFileOwner('');bindIbkrFileOwner('')},[]);
  const ordinaryAccount = useOrdinaryAccountBinding(state?.google_account && state.profile ? state.profile : null);
  const [busy, setBusy] = useState(false);
  const [assetRestorePending,setAssetRestorePending]=useState(false);
  const [error, setError] = useState("");
  const [entryRecoveryError, setEntryRecoveryError] = useState("");
  const [identityRecoveryAction, setIdentityRecoveryAction] = useState<"login" | "google_login" | "offline" | "logout" | "activate" | null>(null);
  const lastIdentityAction=useRef("boot");
  const [available, setAvailable] = useState(false);
  const [identityUnsupported,setIdentityUnsupported]=useState(false);
  const [hasEngineering, setHasEngineering] = useState(false);
  const [android, setAndroid] = useState(false);
  const androidPlatform=useRef(false);
  const [buildInfo, setBuildInfo] = useState<BuildInfo | null>(null);
  const [serviceStatus, setServiceStatus] = useState<ServiceStatus>("checking");
  const [identifier, setIdentifier] = useState("");
  const [password, setPassword] = useState("");
  const [invite, setInvite] = useState("");
  const [activation, setActivation] = useState(false);
  const [sample, setSample] = useState("");
  const [resetEmail, setResetEmail] = useState("");
  const [resetToken, setResetToken] = useState("");
  const [resetPassword, setResetPassword] = useState("");
  const sequence = useRef(0);
  const financeQueue = useRef(createIdentityFinanceQueue());
  const activeDraft = useRef<LedgerDraftState>({ dirty: false, uncertain: false, label: "" });
  const entryDraft = useRef<{ owner: string; draft: LedgerEntryDraft } | null>(null);
  const pendingEntryRecovery = useRef(false);
  const termRecoveryDraft=useRef<{owner:string;draft:LedgerTermRecoveryDraft}|null>(null);
  const pendingTermRecovery=useRef(false);
  const fileRecoveryDraft=useRef<{owner:string;draft:LedgerFileRecoveryDraft}|null>(null);
  const pendingFileRecovery=useRef(false);
  const filePendingConfirmation=useRef<{owner:string;pending:LedgerPendingFileConfirmation}|null>(null);
  const pendingFileConfirmationRecovery=useRef(false);
  const draftSink = useRef<(next: LedgerDraftState) => void>(() => {});
  const reportDraft = useRef((next: LedgerDraftState) => { activeDraft.current = next; draftSink.current(next); }).current;
  const serviceSequence = useRef(0);
  const clearSensitiveDrafts = () => {
    financeQueue.current.invalidate(); activeDraft.current = {dirty:false,uncertain:false,label:""};
    entryDraft.current=null; pendingEntryRecovery.current=false;
    termRecoveryDraft.current=null; pendingTermRecovery.current=false;
    fileRecoveryDraft.current=null; pendingFileRecovery.current=false;
    filePendingConfirmation.current=null; pendingFileConfirmationRecovery.current=false;
  };
  useEffect(() => {
    if (!android) return;
    const clear = () => {
      clearSensitiveDrafts();
      // Keep the last authenticated display in memory for the same grant.
      // The native status gate hides it while away and before foreground revalidation.
      // Lock, owner change and grant replacement still discard it.
      setState(previous => previous ? {...previous, sample:null} : previous); setSample("");
    };
    const visibility = () => { if (document.visibilityState === 'hidden') clear(); };
    window.addEventListener('blur',clear);document.addEventListener('visibilitychange',visibility);
    return () => {window.removeEventListener('blur',clear);document.removeEventListener('visibilitychange',visibility);};
  },[android]);
  const reconnectState=useRef({state,busy});reconnectState.current={state,busy};
  const reconnectScope=`${state?.profile?.authority??''}:${state?.profile?.user_id??''}:${state?.access_id??''}`;
  const hasCurrentGrant=(owner:string,access:string)=>{
    const current=reconnectState.current.state;
    return !!current?.profile&&`${current.profile.authority}-${current.profile.user_id}`===owner&&current.access_id===access;
  };
  useIdentityReconnect(android&&state?.google_account===true&&state.mode==='offline'&&!!state.access_id,reconnectScope,()=>financeQueue.current.enqueue(async()=>{
    const now=reconnectState.current;
    if(now.busy||!now.state||now.state.mode!=='offline'||`${now.state.profile?.authority??''}:${now.state.profile?.user_id??''}:${now.state.access_id}`!==reconnectScope)return false;
    const result=await run({action:'check'},true);return result?.mode==='online';
  }));
  const unlockRefresh=useRef<()=>void>(()=>{});unlockRefresh.current=()=>{if(android)void run({action:"boot"}).then(result=>{if(result?.profile&&!result.access_id&&!result.error)setError("当前账号的资产恢复未完成，请重试。")})};
  useEffect(()=>{const ready=()=>unlockRefresh.current();window.addEventListener('nanfeng-asset-unlocked',ready);return()=>window.removeEventListener('nanfeng-asset-unlocked',ready)},[android]);
  async function unlockIdentity() {
    setBusy(true);setError("");
    try {
      const access=await bridge.invoke<{unlocked:boolean}>("asset_access_action",{request:{action:"unlock"}});
      if (!access.unlocked) throw new Error("系统验证未完成，身份资料保持锁定。");
      await run({action:"boot"});
    } catch(e) {setError(String(e));} finally {setBusy(false);}
  }
  async function checkService() {
    const seq = ++serviceSequence.current;
    setServiceStatus("checking");
    try {
      const status = await bridge.invoke<"ready" | "offline" | "incompatible">("identity_service_status");
      if (seq === serviceSequence.current) setServiceStatus(status);
    } catch { if (seq === serviceSequence.current) setServiceStatus("unavailable"); }
  }
  function checkGoogleAccount(){
    const current=reconnectState.current.state;
    if(!current?.google_account||!current.profile)return;
    const owner=`${current.profile.authority}-${current.profile.user_id}`,access=current.access_id;
    if(!access||!['online','offline'].includes(current.mode)){
      if(serviceStatus!=='checking')void checkService();
      return;
    }
    if(current.mode==='offline')return; // The existing offline reconnect owns these checks.
    void financeQueue.current.enqueue(async()=>{
      if(!hasCurrentGrant(owner,access)||reconnectState.current.busy)return;
      await run({action:'check'},true);
    }).catch(()=>{}); // A later account action can invalidate a queued read.
  }
  async function run(request: Record<string, unknown>, background=false) {
    const financeOperation = request.operation as { action?: unknown } | undefined;
    const quoteCollection=request.action==='finance'&&(financeOperation?.action==='broker_holding_close_sources'||financeOperation?.action==='broker_holding_day_record');
    const switchingGoogle=androidPlatform.current&&request.action==='google_login'&&state?.google_account&&state.profile;
    const previousGoogle=switchingGoogle&&state?{...state,mode:'remembered',access_id:'',finance:null,sample:null,preferences:null,profiles:[],devices:[]}:null;
    // A local reread resolves the original uncertain action, not a new user intent.
    if(!quoteCollection)lastIdentityAction.current=request.action==='boot'&&identityRecoveryAction?identityRecoveryAction:String(request.action);
    const seq = isIdentityDisplayRead(request)?sequence.current:++sequence.current;
    if(!isIdentityDisplayRead(request))setAssetRestorePending(false);
    const revokingCurrentDevice = request.action === "revoke" && request.device_id === state?.profile?.device_id;
    if(!background){setBusy(true); setError("");}
    if (android && request.action === "boot") {
      // Native rehydration must finish before readers may submit a private grant.
      financeQueue.current.invalidate();
      setState(previous => previous?.google_account && previous.profile
        ? {...previous, mode:"remembered", access_id:"", finance:null, sample:null, preferences:null}
        : previous);
    }
    if (["check", "google_login", "login", "offline", "logout"].includes(String(request.action))) setEntryRecoveryError("");
    if (["google_login", "login", "offline", "logout", "activate"].includes(String(request.action))) setIdentityRecoveryAction(null);
    if (["google_login", "login", "offline", "logout"].includes(String(request.action))) { clearSensitiveDrafts();setState(previousGoogle);setSample(""); }
    if (request.action === "check"&&!background) {
      financeQueue.current.invalidate();
      setState(previous => previous?.profile ? { ...previous, mode: "verification_pending",
        message: "正在重新核验会话；暂不接收新的财务操作。" } : previous);
    }
    if (revokingCurrentDevice) {
      financeQueue.current.invalidate();
      setState(previous => previous?.profile ? { ...previous, mode: "verification_pending",
        message: "正在撤销当前设备；暂不接收新的财务操作。" } : previous);
    }
    try {
      const restoreUntil=Date.now()+20000;
      const response=bridge.invoke<Result>("identity_action", { request });
      let result = await (androidPlatform.current&&request.action==='boot'?assetRestoreDeadline(response,restoreUntil):response);
      if (seq !== sequence.current) return;
      if(previousGoogle&&result.error==='GOOGLE_LOGIN_CANCELLED'){
        // Android discards the previous private grant before opening the chooser.
        // A cancelled chooser leaves the previously verified account remembered.
        result={...previousGoogle,message:'',error:result.error};
      }
      // Complete the local, authenticated display restore before mounting asset pages.
      // No biometric request here: an active native access grant is required already.
      if (androidPlatform.current && ["boot","google_login","login","offline"].includes(String(request.action)) && !result.error && result.profile && result.access_id && result.mode!=="verification_pending") {
        const owner=result.profile,access=result.access_id;
        // Publish the verified account's public workspace while the native vault opens.
        // Keep the private ledger unmounted and suppress duplicate automatic restore.
        setAssetRestorePending(true);setState({...result,mode:'remembered',access_id:'',finance:null,sample:null,preferences:null});
        const restored=await assetRestoreDeadline(bridge.invoke<Result>("identity_action",{request:{action:"finance",key:`${owner.authority}-${owner.user_id}`,access_id:access,operation:{action:"open",create:false}}}),request.action==='boot'?restoreUntil:Date.now()+20000);
        if(seq!==sequence.current)return;
        if(restored.error && (!restored.profile||restored.access_id!==access))result=restored;
        else if(restored.profile?.authority===owner.authority&&restored.profile.user_id===owner.user_id&&restored.access_id===access)result={...result,finance:restored.error?null:restored.finance};
        else throw Error("本地资产恢复身份不一致，请重新解锁资产。");
      }
      if (request.action === "save_preferences" && !result.error) {
        const saved = result.preferences;
        const priorRevision = request.expected_revision;
        if (!saved || typeof priorRevision !== "number" || !Number.isSafeInteger(saved.revision)
          || saved.revision <= priorRevision || saved.hide_financial_data !== request.hide_financial_data)
          throw new Error("隐私设置回执与本次选择不一致，请重读当前身份设置");
        validateReportCurrencyReceipt(saved, priorRevision, request.report_currency);
        validateAiPermissionReceipt(saved, priorRevision, request.ai_execution_enabled);
        validateFeatureReviewReceipt(saved, priorRevision, request.feature_review);
      }
      const accessDenied = Boolean(result.error && accessDeniedErrors.has(result.error));
      // A received native check failure has already locked its workspace. Only a
      // lost IPC reply is uncertain; never keep the old grant after an actual lock.
      const checkLocked = request.action === "check" && Boolean(result.error)
        && (!result.profile || !result.access_id);
      const assetAuthorizationLost = result.error === "ASSET_ACCESS_LOCKED" || result.error === "ASSET_ACCESS_CHANGED";
      const identityLocked = accessDenied || checkLocked;
      const rememberedAccount = android && !["logout","google_login","login","reset_password"].includes(String(request.action))
        ? (state?.google_account && state.profile ? state : result.google_account && result.profile ? result : null) : null;
      const accountNeedsAssetRecovery = Boolean(rememberedAccount &&
        (assetAuthorizationLost || identityLocked || result.error && !result.profile));
      const checkUnverified = request.action === "check" && Boolean(result.error) && !identityLocked && Boolean(state?.profile);
      // A failed check cannot authorize the cached ledger. Reuse the same
      // fail-closed draft recovery as a lost native reply.
      if (checkUnverified) throw new Error(reasons[result.error!] ?? result.error!);
      const preferenceWriteUnverified = request.action === "save_preferences" && Boolean(result.error) && !accessDenied && Boolean(state?.profile);
      let accepted = accountNeedsAssetRecovery
        ? {...result, google_account:true, google_avatar:rememberedAccount!.google_avatar, mode:"remembered",
            profile:rememberedAccount!.profile, access_id:"",finance:null,sample:null,preferences:null,profiles:[]}
        : assetAuthorizationLost && state?.google_account && state.profile
        ? { ...result, google_account:true, google_avatar:state.google_avatar, mode:"remembered", profile:state.profile,
            access_id:"",finance:null,sample:null,preferences:null,profiles:[] }
        : identityLocked
        ? { ...result, mode: "locked", profile: null, access_id: "", finance: null, sample: null, preferences: null,
            profiles: result.error === "DEVICE_REVOKED" ? result.profiles.map(saved => ({ ...saved, offline_allowed: false })) : result.profiles }
        : preferenceWriteUnverified ? { ...state!, message: result.message, error: result.error } : result;
      if(!accepted.error&&accepted.profile&&state?.profile&&accepted.profile.authority===state.profile.authority&&accepted.profile.user_id===state.profile.user_id&&accepted.access_id===state.access_id){
        // Identity-only receipts do not replace the current vault display. A
        // successful check/devices/preferences request normally has no finance
        // body; discarding it here leaves the next foreground mount empty.
        // Finance receipts (including close) still own their exact result, and
        // the owner/grant/error checks above prevent reuse after revocation.
        if(request.action!=='finance')accepted={...accepted,finance:accepted.finance??state.finance};
        if(accepted.mode==='offline'&&accepted.google_account)accepted={...accepted,google_avatar:accepted.google_avatar??state.google_avatar};
      }
      accepted=retainVerifiedAccountAvatar(accepted,state,String(request.action));
      if (identityLocked || assetAuthorizationLost || accepted.profile && state?.profile && (accepted.profile.authority !== state.profile.authority || accepted.profile.user_id !== state.profile.user_id)) {
        entryDraft.current = null;
        pendingEntryRecovery.current = false;
        termRecoveryDraft.current=null;
        pendingTermRecovery.current=false;
        fileRecoveryDraft.current=null;
        pendingFileRecovery.current=false;
        filePendingConfirmation.current=null;
        pendingFileConfirmationRecovery.current=false;
      }
      const discardedDraft = identityLocked && (activeDraft.current.dirty || activeDraft.current.uncertain)
        ? `${activeDraft.current.label || "财务草稿"}尚未保存，因身份锁定已从页面清除；未写入加密库，请重新验证后重填。已确认记录仍保留。` : "";
      if (identityLocked) activeDraft.current = { dirty: false, uncertain: false, label: "" };
      if (identityLocked || request.action === "finance" && (!accepted.profile || accepted.access_id !== request.access_id)) financeQueue.current.invalidate();
      // A rejected analysis read has no finance body. Keep the existing display
      // only when the runtime explicitly returned the same active grant.
      if (request.action === 'finance' && isAccountAnalysisRead(financeOperation?.action)
        && accepted.error && !accepted.finance && !identityLocked && !assetAuthorizationLost
        && ['online', 'offline'].includes(accepted.mode)
        && retainsDisplaySession(state, {...accepted, error:null, finance:state?.finance})) {
        return accepted;
      }
      if(isIdentityDisplayRead(request)&&retainsDisplaySession(state,accepted)){if(!quoteCollection)setError('');return accepted;}
      setIdentityInitialized(true);setState(accepted); setSample(accepted.sample ?? ""); setError(previousGoogle&&accepted.error==='GOOGLE_LOGIN_CANCELLED' ? '' : assetAuthorizationLost ? "" : accountNeedsAssetRecovery && accepted.error === "IDENTITY_MISMATCH"
        ? "资产访问已更新，请重新打开资产。" : accepted.error ? `${reasons[accepted.error] ?? accepted.error}${discardedDraft ? ` ${discardedDraft}` : ""}` : "");
      if (!result.error && ["boot", "google_login", "login", "offline", "logout", "activate"].includes(String(request.action))) setIdentityRecoveryAction(null);
      if (result.error === "NETWORK_UNAVAILABLE" || result.error === "AUTH_PROTOCOL") void checkService();
      return accepted;
    } catch (e) {
      if (seq === sequence.current) {
        if(androidPlatform.current&&['boot','google_login','login','offline'].includes(String(request.action)))setState(previous=>previous?.profile?{...previous,mode:'remembered',access_id:'',finance:null,sample:null,preferences:null}:previous);
        if (android && state?.google_account && state.profile &&
          /ASSET_ACCESS_LOCKED|ASSET_ACCESS_CHANGED|IDENTITY_MISMATCH|NOT_SIGNED_IN/.test(String(e))) {
          clearSensitiveDrafts();setSample("");
          setState(previous=>previous?.google_account&&previous.profile
            ? {...previous,mode:"remembered",access_id:"",finance:null,sample:null,preferences:null,profiles:[]} : previous);
          setError(/IDENTITY_MISMATCH|NOT_SIGNED_IN/.test(String(e))?"资产访问已更新，请重新打开资产。":"");
          return;
        }
        if (["ASSET_ACCESS_LOCKED","ASSET_ACCESS_CHANGED"].some(code=>String(e).includes(code))) {
          clearSensitiveDrafts();setSample("");
          setState(previous=>previous?{...previous,mode:previous.google_account&&previous.profile?"remembered":"locked",
            profile:previous.google_account?previous.profile:null,access_id:"",finance:null,sample:null,preferences:null,profiles:[]}:previous);
          setError("");
          return;
        }
        if(quoteCollection)return;
        // Session checks can change native authorization before their IPC response is lost.
        // Keep the profile shell for an in-place retry, but never reuse the old finance grant.
        let discardedDraft = "";
        if (request.action === "check" || revokingCurrentDevice) {
          const draft = activeDraft.current;
          if (draft.dirty || draft.uncertain || filePendingConfirmation.current) {
            const owner = state?.profile ? `${state.profile.authority}-${state.profile.user_id}` : "";
            const recoverable = request.action === "check" && !draft.uncertain && draft.label === "账务草稿"
              && entryDraft.current?.owner === owner;
            const recoverableTerm=request.action==="check"&&!draft.uncertain&&draft.label==="定存草稿"
              && termRecoveryDraft.current?.owner===owner;
            const recoverableFile=request.action==="check"&&!draft.uncertain&&draft.label==="文件草稿"
              && fileRecoveryDraft.current?.owner===owner;
            const recoverablePendingFile=request.action==="check"
              &&filePendingConfirmation.current?.owner===owner;
            pendingEntryRecovery.current = recoverable;
            pendingTermRecovery.current=recoverableTerm;
            pendingFileRecovery.current=recoverableFile;
            pendingFileConfirmationRecovery.current=Boolean(recoverablePendingFile);
            discardedDraft = recoverablePendingFile
              ? " 原文件确认结果仍待核对；已暂存原文件与审阅身份于当前窗口。重新核验同一身份、新访问及原资料库后先读取原文件确认回执，勿重复提交。"
              : recoverable || recoverableTerm || recoverableFile
              ? ` ${recoverableFile?(fileRecoveryDraft.current?.draft.review?"文件逐行审阅草稿":"文件映射草稿"):recoverableTerm?(termRecoveryDraft.current?.draft.kind==="settle"?"定存结清草稿":termRecoveryDraft.current?.draft.kind==="funding_correction"?"定存开户现金更正草稿":"定存开户草稿"):"账务草稿"}暂存于当前窗口；财务访问仍锁定，重新核验同一身份并重读原资料库与来源回执后才回填，关闭窗口会丢失此草稿。本人须手动生成新预览并重新核对，确认勾选不恢复。`
              : draft.uncertain
              ? ` ${draft.label || "文件确认"}结果仍待核对，页面输入已从页面清除；重新验证后先读取原确认回执，不要直接重复提交。`
              : ` ${draft.label || "财务草稿"}未保存，已从页面清除；请重新验证后重填。已确认记录仍保留。`;
          }
          if (!pendingEntryRecovery.current || revokingCurrentDevice) { entryDraft.current = null; pendingEntryRecovery.current = false; }
          if (!pendingTermRecovery.current || revokingCurrentDevice) {termRecoveryDraft.current=null;pendingTermRecovery.current=false;}
            if (!pendingFileRecovery.current || revokingCurrentDevice) {fileRecoveryDraft.current=null;pendingFileRecovery.current=false;}
            if (!pendingFileConfirmationRecovery.current || revokingCurrentDevice) {filePendingConfirmation.current=null;pendingFileConfirmationRecovery.current=false;}
          activeDraft.current = { dirty: false, uncertain: false, label: "" };
          financeQueue.current.invalidate();
          setState(previous => previous?.profile ? { ...previous,
            mode: "verification_failed", access_id: "", finance: null,
            message: revokingCurrentDevice
              ? "当前设备撤销结果不确定；财务访问保持隐藏，请重新检查当前会话。"
              : "会话核验结果不确定；财务访问保持隐藏，请重新检查当前会话。" } : previous);
        }
        if(previousGoogle)setState(null);
        setError(`${String(e)}${discardedDraft}`);
        if (["google_login", "login", "offline", "logout", "activate"].includes(String(request.action))) setIdentityRecoveryAction(request.action as "login" | "google_login" | "offline" | "logout" | "activate");
      }
      if (request.action === "save_preferences") throw e;
    }
    finally { if(seq===sequence.current){setAssetRestorePending(false);if(!background)setBusy(false);} }
  }
  useEffect(() => {
    if (!bridge.isAvailable()) return;
    let alive = true;
    bridge.invoke<BuildInfo & { identity: boolean; foundationProbe: boolean }>("build_capabilities").then(c => {
      if (alive) {androidPlatform.current=c.platform === "android";setAndroid(androidPlatform.current);}
      if (alive) setBuildInfo({ platform: c.platform, appVersion: c.appVersion, buildNumber: c.buildNumber, gitCommit: c.gitCommit, sourceState: c.sourceState, buildEpochSeconds: c.buildEpochSeconds });
      if (alive) setHasEngineering(c.foundationProbe === true);
      if (alive && c.identity) { setAvailable(true); void run({ action: "boot" }); void checkService(); }
      else if (alive) {setIdentityUnsupported(true);setServiceStatus("unavailable");}
    }).catch(() => { if (alive) setError("无法读取构建能力"); });
    return () => { alive = false; };
  }, [bridge]);
  // Resolve the local identity before mounting any route. A temporary guest
  // workspace could restore an unrelated page and request a biometric prompt.
  if(bridge.isAvailable()&&!identityUnsupported&&!identityInitialized&&!state){
    return error?<section className="identity-startup-retry" role="alert"><p>{error}</p><button type="button" disabled={busy} onClick={()=>void run({action:'boot'})}>重试</button></section>:null;
  }
  const profile = state?.profile;
  const key = profile ? `${profile.authority}-${profile.user_id}` : "";
  const activeProfile = profile ?? { username: "访客", email: "", device_id: "", verified_ms: 0 };
  if (state?.google_account && profile && !ordinaryAccount.namespace) return ordinaryAccount.error
    ? <section role="alert"><p>{ordinaryAccount.error}</p><button type="button" disabled={busy} onClick={ordinaryAccount.retry}>重试</button><button type="button" disabled={busy} onClick={()=>void run({action:'google_login'})}>重新选择账号</button></section>
    : null;
  if (profile) {
    const requestFinance=(operation:Record<string,unknown>,mayRun=()=>true)=>financeQueue.current.enqueue(async()=>{
      if(!mayRun())throw Error('当前财务读取已结束');
      if(reconnectState.current.state?.mode==="verification_pending")throw Error("会话核验中，暂不能进行财务操作；请等待核验结果。");
      const request={action:"finance",key,access_id:state.access_id,operation};
      const result=await run(request,isIdentityDisplayRead(request));
      if(!result||result.error||!result.finance)throw Error(result?.error?reasons[result.error]??result.error:"账本请求中断，请重新核对回执。");
      return result.finance;
    });
    const collectCloses=state.access_id&&!assetRestorePending&&state.finance?.unlocked&&!state.finance.readonly
      &&(state.mode==='online'||state.mode==='offline');
    const ledger = profile && state?.access_id && !assetRestorePending ? (page: WorkspaceView, navigate: (page: WorkspaceView) => void, onDraftStateChange: (state: LedgerDraftState) => void, renderHome?: HomeRenderer) => { draftSink.current = onDraftStateChange; return <Ledger key={key} displayCache={assetDisplayCache} initialFinance={state.finance??undefined} platform={android?"android":"windows"} identity={profile.username} identityOwner={profile.user_id} renderHome={renderHome} reportCurrency={state.preferences?.report_currency} aiExecutionEnabled={state.preferences?.ai_execution_enabled === true} page={page} onNavigate={navigate} onDraftStateChange={reportDraft} onEntryDraftChange={draft => {
      if (pendingEntryRecovery.current && !draft) return;
      entryDraft.current = draft ? { owner: key, draft } : null;
    }} restoreEntryDraft={pendingEntryRecovery.current && entryDraft.current?.owner === key ? entryDraft.current.draft : null} onEntryDraftRestored={restored => {
      pendingEntryRecovery.current = false;
      entryDraft.current = null;
      if (!restored) setEntryRecoveryError("账务草稿与当前身份资料库或账户不匹配，或证券映射已变化，未回填；请从当前资料库重新核对后录入。");
    }} onTermRecoveryDraftChange={draft=>{
      if(pendingTermRecovery.current&&!draft)return;
      termRecoveryDraft.current=draft?{owner:key,draft}:null;
    }} restoreTermRecoveryDraft={pendingTermRecovery.current&&termRecoveryDraft.current?.owner===key?termRecoveryDraft.current.draft:null} onTermRecoveryDraftRestored={restored=>{
      pendingTermRecovery.current=false;
      termRecoveryDraft.current=null;
      if(!restored)setEntryRecoveryError("定存草稿与当前资料库、账户、原定存或现金来源不匹配，未回填；请重读原账户并重新录入。");
    }} onFileRecoveryDraftChange={draft=>{
      if(pendingFileRecovery.current&&!draft)return;
      fileRecoveryDraft.current=draft?{owner:key,draft}:null;
    }} restoreFileRecoveryDraft={pendingFileRecovery.current&&fileRecoveryDraft.current?.owner===key?fileRecoveryDraft.current.draft:null} onFileRecoveryDraftRestored={restored=>{
      pendingFileRecovery.current=false;
      fileRecoveryDraft.current=null;
      if(!restored)setEntryRecoveryError("文件草稿与当前资料库、账户证券映射或原文件及确认回执不匹配，未回填；请重读原文件回执后再录入。");
    }} privateDraftSession={{scope:`${key}:${state.access_id}`,owner:profile.user_id,list:async()=>{
      const result=await bridge.invoke<Result>('identity_action',{request:{action:'private_task_draft_refs',key,access_id:state.access_id}});
      if(result.error||!Array.isArray(result.private_task_draft_refs)||result.profile?.user_id!==profile.user_id||result.access_id!==state.access_id)throw Error(result.error??'私人研究索引回执未核实。');
      return result.private_task_draft_refs;
    },request:async operation=>{
      const result=await bridge.invoke<Result>('identity_action',{request:{action:'private_task_draft',key,access_id:state.access_id,operation}});
      if(result.error||!result.private_task_draft||result.profile?.user_id!==profile.user_id||result.access_id!==state.access_id)throw Error(result.error??'私人草稿回执未核实。');
      return result.private_task_draft;
    },questionRequest:async operation=>{
      const result=await bridge.invoke<Result&{private_question_draft?:import('./questionDraft').QuestionReceipt}>('identity_action',{request:{action:'private_task_draft',key,access_id:state.access_id,operation}});
      if(result.error||!result.private_question_draft||result.profile?.user_id!==profile.user_id||result.access_id!==state.access_id)throw Error(result.error??'问题草稿回执未核实。');
      return result.private_question_draft;
    },valuationRequest:async operation=>{
      const result=await bridge.invoke<Result&{private_valuation_draft?:import('./PrivateValuationCheckpoint').ValuationDraftReceipt}>('identity_action',{request:{action:'private_task_draft',key,access_id:state.access_id,operation}});
      if(result.error||!result.private_valuation_draft||result.profile?.user_id!==profile.user_id||result.access_id!==state.access_id)throw Error(result.error??'私人估值检查点回执未核实。');
      return result.private_valuation_draft;
    },economicRequest:async operation=>{
      const result=await bridge.invoke<Result&{private_economic_pending?:import('./EconomicPendingCheckpoint').EconomicPendingReceipt}>('identity_action',{request:{action:'private_task_draft',key,access_id:state.access_id,operation}});
      if(result.error||!result.private_economic_pending||result.profile?.user_id!==profile.user_id||result.access_id!==state.access_id)throw Error('私人待核对检查点回执未核实。');
      return result.private_economic_pending;
    }}} onFilePendingConfirmationChange={pending=>{
      filePendingConfirmation.current=pending?{owner:key,pending}:null;
      if(!pending)pendingFileConfirmationRecovery.current=false;
    }} restoreFilePendingConfirmation={pendingFileConfirmationRecovery.current&&filePendingConfirmation.current?.owner===key?filePendingConfirmation.current.pending:null} transport={requestFinance} />; } : undefined;
    return <BrokerCredentialsContext.Provider value={{scope:`${key}:${state.access_id}`,owner:profile.user_id,month:android?async command=>{if(state.mode==='verification_pending')throw Error('IDENTITY_VERIFYING');try{return await bridge.invoke<MonthReply>('identity_broker_month',{key,accessId:state.access_id,command});}catch(error){if(!hasCurrentGrant(key,state.access_id))throw error;if(/ASSET_ACCESS_|IDENTITY_MISMATCH|DEVICE_REVOKED|NOT_SIGNED_IN/.test(String(error)))await run({action:'boot'});else if(/CancelledOrStale/.test(String(error)))await financeQueue.current.enqueue(()=>hasCurrentGrant(key,state.access_id)?run({action:'check'},true):Promise.resolve(undefined));throw error;}}:undefined,request:command=>financeQueue.current.enqueue(async()=>{if(state.mode==='verification_pending')throw Error('IDENTITY_VERIFYING');try{return await bridge.invoke<BrokerStatus>('identity_broker_credentials',{key,accessId:state.access_id,command});}catch(error){if(!hasCurrentGrant(key,state.access_id))throw error;if(/ASSET_ACCESS_|IDENTITY_MISMATCH|DEVICE_REVOKED|NOT_SIGNED_IN/.test(String(error)))await run({action:'boot'});throw error;}})}}><ConfigurationBackupContext.Provider value={state.access_id?{scope:`${key}:${state.access_id}`,owner:key,authority:profile.authority,principal:profile.user_id,android,request:operation=>financeQueue.current.enqueue(async()=>{const result=await run({action:'configuration_backup',key,access_id:state.access_id,operation});if(!result||result.error||!result.configuration)throw Error(result?.error??'配置结果未核实。');return result.configuration}),file:operation=>bridge.invoke('configuration_backup_file',{request:operation})}:undefined}><ServiceSettingsContext.Provider value={{scope:`${key}:${state.access_id}`,writable:state.preferences?.ai_execution_enabled===true&&state.mode!=='verification_pending'&&state.finance?.readonly!==true,route:(mode,risks,includePreparation)=>bridge.invoke('identity_ai_route',{mode,risks,includePreparation}),read:()=>bridge.invoke<ServiceSettings>('identity_ai_service_settings',{key,accessId:state.access_id,save:null}),reveal:async(reference,revision)=>{
      const accessId=state.access_id;
      const canReveal=()=>hasCurrentGrant(key,accessId)&&!!accessId&&reference.owner===profile.user_id
        &&reconnectState.current.state?.mode!=='verification_pending'
        &&reconnectState.current.state?.preferences?.ai_execution_enabled===true;
      if(!canReveal())throw Error('AI_CREDENTIAL_UNAVAILABLE');
      const secret=await bridge.invoke<string>('identity_provider_key_reveal',{key,accessId,revision,reference});
      if(!canReveal())throw Error('AI_CREDENTIAL_UNAVAILABLE');
      return secret;
    },readPending:async()=>{const result=await bridge.invoke<Result>('identity_action',{request:{action:'configuration_backup',key,access_id:state.access_id,operation:{action:'status'}}});if(result.error||!Array.isArray(result.configuration?.current_pending_bindings))throw Error('待绑定定义读取未核实。');return result.configuration.current_pending_bindings as PortableService[]},save:value=>bridge.invoke<ServiceSettings>('identity_ai_service_settings',{key,accessId:state.access_id,save:value}),connection:{supported:buildInfo?.platform==='windows'||buildInfo?.platform==='android',read:()=>bridge.invoke('identity_ai_connection_test',{key,accessId:state.access_id,test:null}),test:(revision,service,confirmed,retryAck)=>bridge.invoke('identity_ai_connection_test',{key,accessId:state.access_id,test:{revision,service,confirmed,retry_ack:retryAck}})}}}><ProviderKeyContext.Provider value={async(provider,secret)=>{
      if(!profile||!state.access_id||state.mode==='verification_pending')throw Error('会话不可用');
      const reference=await bridge.invoke<ProviderCredential>('identity_provider_key_save',{key,accessId:state.access_id,provider,secret});
      if(reference.owner!==profile.user_id)throw Error('凭据身份回执不一致');
      return reference;
    }}><InvestmentWorkspace key={key} foregroundFinance={collectCloses?<BrokerCloseCollection cache={assetDisplayCache} scope={JSON.stringify([key,state.access_id,state.finance?.location])} request={requestFinance}/>:undefined} ordinaryAccountNamespace={state.google_account ? ordinaryAccount.namespace : undefined} googleAccount={state.google_account===true} onAccountCheck={checkGoogleAccount} onSwitchGoogle={android?()=>void run({action:"google_login"}):undefined} assetRestorePending={assetRestorePending} googleAvatar={state.google_avatar} profile={activeProfile} sessionMode={state?.mode} busy={busy} feedback={{ message: state?.message, error: entryRecoveryError || error }} devices={state?.devices ?? []} onCheck={() => void run({ action: android && state.mode === "remembered" ? "boot" : "check" })} onDevices={() => void run({ action: "devices" })} onLogout={() => void run({ action: "logout" })} onRevoke={device_id => void run({ action: "revoke", device_id })} ledger={ledger} engineering={hasEngineering ? engineering : undefined} sample={sample} onSampleChange={setSample} onSaveSample={() => void run({ action: "save_sample", key, value: sample })} sampleEnabled={Boolean(profile)} buildInfo={buildInfo} preferences={state?.preferences} onSavePreferences={async preferences => {
      const result = await run({ action: "save_preferences", key, expected_revision: preferences.revision, feature_review: preferences.feature_review, hide_financial_data: preferences.hide_financial_data === true, report_currency: preferences.report_currency ?? null, ai_execution_enabled: preferences.ai_execution_enabled === true });
      if (!result || result.error || !result.preferences) throw new Error(result?.error ? reasons[result.error] ?? result.error : "设置保存未取得有效回执，请重读核对。");
      return result.preferences;
    }} /></ProviderKeyContext.Provider></ServiceSettingsContext.Provider></ConfigurationBackupContext.Provider></BrokerCredentialsContext.Provider>;
  }
  const identityProtectionSettings = <section className="identity-security-tools workspace-form-layout" aria-label="本机账号与连接">      {available && android && <section className="identity-entry-protection" aria-label="本机账号解锁"><p>使用指纹、面容或手机锁屏密码解锁已保存的账号资料。</p><WorkspaceFormActions><button type="button" disabled={busy} onClick={()=>void unlockIdentity()}>解锁本机账号</button></WorkspaceFormActions></section>}
      {available && <details className="identity-entry-service"  aria-label="登录连接检查"><summary>{serviceStatus==="ready"?"登录连接正常":serviceStatus==="checking"?"正在检查连接…":serviceStatus==="incompatible"?"登录服务需要更新":serviceStatus==="offline"?"登录服务暂不可用":"连接检查失败"}</summary>
        <p>{serviceStatus==="ready"?"登录后仍须验证会话与私人资料访问。":"请核对身份服务连接后重试。已授权身份可在下方明确选择离线进入。"}</p><WorkspaceFormActions><button type="button" onClick={()=>void checkService()} disabled={serviceStatus==="checking"}>重新检查</button></WorkspaceFormActions></details>}
</section>;
  const identitySettings = <div className="identity-settings identity-entry-layout workspace-form-layout" aria-label="身份与设备设置">

      {!available && <p role="status">当前环境未提供账号验证入口，普通功能仍可使用。</p>}
      {!profile && <section className="identity-auth-main" id="identity-entry">
        {android ? <GoogleAccountEntry busy={busy} available={available} onLogin={()=>void run({action:"google_login"})}/> : <>
        <form onSubmit={async e=>{e.preventDefault();const request=activation?{action:"activate",invite,password}:{action:"login",identifier,password,device_label:android?"Android 本地客户端":"Windows 本地客户端"};setPassword("");setInvite("");if(android){try{setBusy(true);const access=await bridge.invoke<{unlocked:boolean}>("asset_access_action",{request:{action:"unlock"}});if(!access.unlocked){setError("解锁未完成，请重试。");return;}}catch{setError("解锁未完成，请重试。");return;}finally{setBusy(false)}}void run(request);}}>
          <fieldset disabled={!available||busy}>
            <WorkspaceFormSection title={activation?"使用邀请码":"登录南枫智投"}>
              {activation?<label>邀请码<input autoComplete="off" type="password" required value={invite} onChange={e=>setInvite(e.target.value)} placeholder="输入一次性邀请码"/></label>:<label>邮箱或用户名<input autoComplete="username" required value={identifier} onChange={e=>setIdentifier(e.target.value)} placeholder="输入邮箱或用户名"/></label>}
              <label>密码<input type="password" autoComplete={activation?"new-password":"current-password"} required minLength={activation?12:1} maxLength={128} value={password} onChange={e=>setPassword(e.target.value)} placeholder={activation?"12–128 位密码":"输入密码"}/></label>
            </WorkspaceFormSection>
            <WorkspaceFormActions><button type="submit" disabled={serviceStatus!=="ready"}>{busy?"正在登录…":activation?"激活并登录":"登录"}</button><button type="button" onClick={()=>{setActivation(!activation);setPassword("");setInvite("");}}>{activation?"返回登录":"使用邀请码"}</button></WorkspaceFormActions>
          </fieldset>
        </form>
        {serviceStatus!=="ready"&&<p role="status">{serviceStatus==="checking"?"正在连接…":"登录服务暂时不可用。"}<button type="button" disabled={serviceStatus==="checking"||busy} onClick={()=>void checkService()}>重试连接</button></p>}<small>仅限已获邀请的账号。</small></>}
      </section>}
      {state&&!profile&&!!state.profiles.length&&<details className="identity-entry-known" aria-label="已保存账号"><summary>使用已保存账号</summary><ul>{state.profiles.map(p=><li key={p.key}><WorkspaceIcon name="shield"/><div><strong>{p.profile.username}</strong><small>上次在线 {new Date(p.profile.verified_ms).toLocaleString("zh-CN")}</small><small>{p.offline_allowed?"可离线进入":"需要重新登录"}</small></div><button type="button" disabled={busy||!p.offline_allowed} onClick={()=>void run({action:"offline",key:p.key})}>进入</button></li>)}</ul><p>离线登录仅适用于此前已验证的本机账号。</p></details>}
      {!profile&&!android&&<details className="identity-entry-reset"><summary>忘记密码</summary><p>当前恢复材料仅保存在本机，不会发送邮件。</p>
        <WorkspaceFormSection title="申请恢复材料"><label>受邀邮箱<input type="email" value={resetEmail} onChange={e=>setResetEmail(e.target.value)}/></label></WorkspaceFormSection>
        <WorkspaceFormActions><button type="button" disabled={busy||!available||serviceStatus!=="ready"||!resetEmail} onClick={()=>void run({action:"request_reset",email:resetEmail})}>请求恢复材料</button></WorkspaceFormActions>
        <form onSubmit={e=>{e.preventDefault();const request={action:"reset_password",token:resetToken,password:resetPassword};setResetToken("");setResetPassword("");void run(request);}}>
          <WorkspaceFormSection title="设置新密码"><label>恢复材料<input required type="password" autoComplete="off" value={resetToken} onChange={e=>setResetToken(e.target.value)}/></label><label>新密码<input required type="password" autoComplete="new-password" minLength={12} maxLength={128} value={resetPassword} onChange={e=>setResetPassword(e.target.value)}/></label></WorkspaceFormSection>
          <WorkspaceFormActions><button disabled={busy||!available||serviceStatus!=="ready"} type="submit">重置密码并撤销旧会话</button></WorkspaceFormActions>
        </form>
      </details>}
      {identityRecoveryAction&&<div className="identity-entry-recovery"><p>{({google_login:"Google 登录",login:"登录",offline:"离线进入",logout:"注销",activate:"邀请激活"} as const)[identityRecoveryAction]}结果尚未确认，私人资料保持隐藏。请重新读取本机身份状态后核对。</p><WorkspaceFormActions><button type="button" disabled={busy||!available} onClick={()=>void run({action:"boot"})}>重新读取本机身份状态</button></WorkspaceFormActions></div>}
      {hasEngineering&&engineering&&<details><summary>工程验证工具</summary>{engineering}</details>}
  </div>;
  return <InvestmentWorkspace key="guest-workspace" guest profile={activeProfile} busy={busy}
    feedback={{ message: state?.message, error,
      scope: state?.mode === 'locked' && !state.error && !error && !identityRecoveryAction && !['logout','request_reset','reset_password'].includes(lastIdentityAction.current) ? 'private_identity' : undefined }} devices={[]} onCheck={() => void run({ action: "boot" })}
    onDevices={() => {}} onLogout={() => {}} onRevoke={() => {}} sample={sample}
    onSampleChange={setSample} onSaveSample={() => {}} sampleEnabled={false}
    identitySettings={identitySettings} identityProtectionSettings={identityProtectionSettings} buildInfo={buildInfo} />;
}
