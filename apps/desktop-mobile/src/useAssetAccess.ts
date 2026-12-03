import { useEffect, useRef, useState } from 'react';
import { invoke, isTauri } from '@tauri-apps/api/core';

export type AssetAccessStatus = {
  autoLockMinutes?: number;
  remainingMs?: number;
  supported: true; deviceSecure: boolean; unlocked: boolean; generation: string;
  scopeGeneration: string;
  authenticating: boolean; method: 'strong_biometric_or_device_credential' | 'device_credential'; reason: string;
};
export type AssetAccessAction = 'status' | 'unlock' | 'lock' | 'configure' | 'set_auto_lock';
export function validateAssetAccessStatus(value: unknown): AssetAccessStatus {
  const v = value as AssetAccessStatus;
  if (!v || v.supported !== true || typeof v.deviceSecure !== 'boolean' || typeof v.unlocked !== 'boolean'
    || typeof v.authenticating !== 'boolean' || typeof v.generation !== 'string' || !/^\d+$/.test(v.generation)
    || typeof v.scopeGeneration !== 'string' || !/^\d+$/.test(v.scopeGeneration)
    || !['strong_biometric_or_device_credential', 'device_credential'].includes(v.method)
    || typeof v.reason !== 'string' || v.unlocked && !v.deviceSecure) throw new Error('系统资产验证状态无法核对。');
  if(v.autoLockMinutes!==undefined&&![10,30,60,120,240,480,720,1440].includes(v.autoLockMinutes))throw Error('资产锁定时间无法核对。');
  if(v.remainingMs!==undefined&&(!Number.isSafeInteger(v.remainingMs)||v.remainingMs<0||v.remainingMs>86_400_000))throw Error('资产验证有效期无法核对。');
  return v;
}

// This state only controls presentation. Sensitive native calls independently verify a lease.
export function useAssetAccess(identityKey: string, needsIdentityRestore = true, identityRestorePending = false) {
  const [required, setRequired] = useState(isTauri());
  const [bound, setBound] = useState('');
  const [status, setStatus] = useState<AssetAccessStatus | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const sequence = useRef(0);
  const unlocking=useRef(false);
  const notifiedGeneration=useRef<string|null>(null);
  const restoreNeeded=useRef(needsIdentityRestore);restoreNeeded.current=needsIdentityRestore&&!identityRestorePending;
  const [resumeRevision,setResumeRevision]=useState(0);
  const away=useRef(false);
  const identity = useRef(identityKey);
  identity.current = identityKey;

  async function request(action: AssetAccessAction, minutes?:number) {
    if(unlocking.current)return;
    if(action==='unlock')unlocking.current=true;
    const operation = ++sequence.current;
    const owner = identity.current;
    setBusy(true); setError('');
    if (action === 'lock' || action === 'configure') setStatus(null);
    try {
      const result = validateAssetAccessStatus(await invoke('asset_access_action', { request: action==='set_auto_lock'?{action,minutes}:{ action } }));
      if (operation !== sequence.current || owner !== identity.current) return;
      setBound(owner); setStatus(result);
      if(result.unlocked&&(action==='unlock'||result.reason==='native_auto_authenticated'&&restoreNeeded.current)&&notifiedGeneration.current!==result.generation){notifiedGeneration.current=result.generation;window.dispatchEvent(new Event('nanfeng-asset-unlocked'));}
    } catch {
      if (operation === sequence.current && owner === identity.current) {
        if(action!=='set_auto_lock')setStatus(null); setError(action==='set_auto_lock'?'锁定时间未保存，请解锁后重试。':'系统资产验证未完成，请返回前台后重试。');
      }
    } finally { if(action==='unlock')unlocking.current=false;if (operation === sequence.current) setBusy(false); }
  }

  useEffect(() => {
    let disposed = false;
    ++sequence.current;unlocking.current=false; setStatus(null); setBound('');
    if (!isTauri()) { setRequired(false); return; }
    setRequired(true);
    void invoke<{ platform: string; assetAccess?: boolean }>('build_capabilities').then(capability => {
      if (disposed) return;
      if (capability.platform !== 'android') { setRequired(false); return; }
      if (!capability.assetAccess) { setError('此版本尚不支持系统资产验证。'); return; }
      // Mounting or changing the rendered identity must only inspect the native gate.
      // Native lifecycle and explicit Lock own revocation, not React remounts.
      void request('status');
    }).catch(() => { if (!disposed) setError('无法核对系统资产保护能力。'); });
    return () => { disposed = true; ++sequence.current; };
  }, [identityKey]);

  // A valid device lease can outlive the rendered identity's finance grant.
  // Restore that local identity automatically even when no new prompt was needed.
  useEffect(()=>{
    if(identityRestorePending){if(status?.unlocked)notifiedGeneration.current=status.generation;return;}
    if(!needsIdentityRestore){notifiedGeneration.current=null;return;}
    if(!required||busy||bound!==identityKey||!status?.unlocked||notifiedGeneration.current===status.generation)return;
    notifiedGeneration.current=status.generation;
    window.dispatchEvent(new Event('nanfeng-asset-unlocked'));
  },[needsIdentityRestore,identityRestorePending,required,busy,bound,identityKey,status]);

  useEffect(()=>{if(!status?.authenticating||unlocking.current)return;const timer=window.setTimeout(()=>void request('status'),100);return()=>window.clearTimeout(timer);},[status]);
  // Native monotonic time owns the deadline. This only refreshes presentation
  // when it expires; foreground use must not leave stale financial content visible.
  useEffect(()=>{
    if(!required||!status?.unlocked||status.remainingMs===undefined)return;
    const timer=window.setTimeout(()=>void request('status'),Math.max(1,status.remainingMs));
    return()=>window.clearTimeout(timer);
  },[required,status,identityKey]);

  useEffect(() => {
    if (!required || !status || status.unlocked || bound !== identityKey) return;
    // React has committed the locked tree before native preview cover is removed.
    void invoke('asset_access_action', { request: { action: 'acknowledge', generation: status.generation } }).catch(() => {});
  }, [required, status, bound, identityKey]);

  useEffect(() => {
    if (!required || !isTauri()) return;
    const hidden = () => {if(!unlocking.current){away.current=true;++sequence.current;setBusy(false);}setStatus(null);};
    const refresh = () => { if (document.visibilityState !== 'hidden') {if(!unlocking.current){if(away.current){away.current=false;setResumeRevision(n=>n+1);}void request('status');}} else hidden(); };
    window.addEventListener('blur', hidden);
    window.addEventListener('focus', refresh);
    document.addEventListener('visibilitychange', refresh);
    return () => {
      window.removeEventListener('blur', hidden); window.removeEventListener('focus', refresh);
      document.removeEventListener('visibilitychange', refresh);
    };
  }, [required, identityKey]);
  return { required, resumeRevision, status: bound === identityKey ? status : null,
    blocked: required && (bound !== identityKey || !status?.unlocked), busy, error, request, isAuthenticating:()=>unlocking.current };
}
