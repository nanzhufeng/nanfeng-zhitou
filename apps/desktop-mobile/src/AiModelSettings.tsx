import {useContext,useEffect,useRef,useState,type KeyboardEvent} from 'react';
import {ProviderKeyContext,ServiceSettingsContext,type ProviderCredential,type ProviderKeyBinding,type SavedService,type ServiceSettings} from './AiServiceConfiguration';
import type {PortableService} from './ConfigurationBackupPanel';
import {AiConnectionTest} from './AiConnectionTest';
import {WorkspaceIcon} from './WorkspaceIcon';
import {aiPlatforms,aiRoles,serviceForStage,platformOf,supportsPreset,validAiEndpoint,type AiPlatformId} from './aiServicePresets';
import './ai-model-settings.css';
import {publishAiSettings} from './aiSettingsChanges';
import {SettingsSourceHostContext} from './SettingsSourcePortal';
import {aiSettingsScope,readAiSettings,type AiSettingsSnapshot} from './aiSettingsSnapshot';

type Draft={provider:string;endpoint:string;model:string;secret:string;credential:ProviderCredential|null};
const signature=(service:SavedService)=>JSON.stringify([service.role,service.display_model,service.provider.provider,service.provider.endpoint,service.provider.model_id,service.provider.verification,service.credential.owner,service.credential.provider,service.credential.id,service.credential.version]);
const same=(service:SavedService|undefined,draft:Draft)=>!!service&&service.provider.provider===draft.provider&&service.provider.endpoint===draft.endpoint&&service.provider.model_id===draft.model&&JSON.stringify(service.credential)===JSON.stringify(draft.credential)&&!draft.secret;
// A display-only value, independent of the saved key and of its actual length.
const savedMask='•'.repeat(32);
const stages=aiRoles.map(({role,model})=>({role,display_model:model}));
const credentialMatches=(a:ProviderCredential,b:ProviderCredential)=>a.owner===b.owner&&a.provider===b.provider&&a.id===b.id&&a.version===b.version;
const pendingDraft=(definition:PortableService):Draft=>({provider:definition.provider,endpoint:definition.endpoint,model:definition.model_id,secret:'',credential:null});
function editableBindings(services:SavedService[]){
 return services.filter(({role,provider})=>supportsPreset(role,provider.provider,provider.endpoint));
}
function platformBinding(settings:ServiceSettings,platform:AiPlatformId):ProviderKeyBinding|undefined{
 const key=settings.provider_keys?.find(key=>platformOf(key.credential.provider,key.endpoint)===platform);
 if(key)return key;
 const service=settings.services.slice().reverse().find(service=>platformOf(service.provider.provider,service.provider.endpoint)===platform);
 return service?{endpoint:service.provider.endpoint,credential:service.credential}:undefined;
}
function presetDraft(info:(typeof aiRoles)[number],platform:AiPlatformId,settings?:ServiceSettings,service?:SavedService):Draft{
 const preset=aiPlatforms.find(p=>p.id===platform)!;
 const key=service?{endpoint:service.provider.endpoint,credential:service.credential}:settings&&platformBinding(settings,platform);
 return {
  provider:key?.credential.provider??preset.id,
  endpoint:key?.endpoint??preset.endpoint,
  model:service?.provider.model_id??(platform==='DeepSeek'&&'deepseek' in info?info.deepseek:info.slug),
  secret:'',
  credential:key?.credential??null,
 };
}
function editorFrom(settings:ServiceSettings){
 const editable=editableBindings(settings.services);
 const lastEditable=editable.at(-1);
 const preferred=lastEditable??settings.services.slice().reverse().find(service=>platformOf(service.provider.provider,service.provider.endpoint));
 const initialPlatform=preferred&&platformOf(preferred.provider.provider,preferred.provider.endpoint)||aiPlatforms[0].id;
 const drafts:Record<string,Draft>=Object.fromEntries(aiRoles.map(info=>{
  const binding=serviceForStage(editable,{role:info.role,display_model:info.model});
  const boundPlatform=binding&&platformOf(binding.provider.provider,binding.provider.endpoint);
  const platform=boundPlatform??(initialPlatform==='DeepSeek'&&'deepseek' in info?'DeepSeek':'OpenRouter');
  return [info.role,presetDraft(info,platform,settings,binding)];
 }));
 // Saving appends the updated role after the other saved lines.
 return {drafts,role:lastEditable?.role??'preliminary',platform:initialPlatform};
}

function groupKeys(event:KeyboardEvent<HTMLElement>){
 if(!['ArrowLeft','ArrowRight','ArrowUp','ArrowDown','Home','End'].includes(event.key))return;
 const buttons=Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>('button:not(:disabled)'));
 const at=buttons.indexOf(document.activeElement as HTMLButtonElement);if(at<0||!buttons.length)return;
 event.preventDefault();const next=event.key==='Home'?0:event.key==='End'?buttons.length-1:(at+(['ArrowLeft','ArrowUp'].includes(event.key)?-1:1)+buttons.length)%buttons.length;
 buttons[next].click();buttons[next].focus();
}
export function AiModelSettings(){
 const store=useContext(ServiceSettingsContext);
 const snapshot=useContext(SettingsSourceHostContext)?.aiSnapshot;
 const cacheScope=aiSettingsScope(snapshot,store);
 return <AiModelSettingsScope key={cacheScope} snapshot={snapshot} cacheScope={cacheScope}/>;
}
function AiModelSettingsScope({snapshot,cacheScope}:{snapshot?:AiSettingsSnapshot;cacheScope:string}){
 const store=useContext(ServiceSettingsContext),writer=useContext(ProviderKeyContext);
 const latest=useRef(store);latest.current=store;
 const [saved,setSaved]=useState<ServiceSettings|null>(()=>snapshot?.current?.scope===cacheScope?snapshot.current.settings:null);
 const [initial]=useState(()=>editorFrom(saved??{revision:0,services:[]}));
 const [drafts,setDrafts]=useState<Record<string,Draft>>(initial.drafts);
 const [role,setRole]=useState(initial.role),[busy,setBusy]=useState(false),[error,setError]=useState(''),[readFailed,setReadFailed]=useState(false),[unknown,setUnknown]=useState(false),[reload,setReload]=useState(0),[visible,setVisible]=useState(false);
 const [browsePlatform,setBrowsePlatform]=useState(initial.platform);
 const [testing,setTesting]=useState(false),[loading,setLoading]=useState(!saved);
 const mounted=useRef(true),pending=useRef(false),generation=useRef(0);
 const scope=`${store?.scope}:${store?.writable}:${reload}`,current=useRef(scope);current.current=scope;
 const [revealedKey,setRevealedKey]=useState(''),[revealing,setRevealing]=useState(false);
 const revealVersion=useRef(0),touchedRoles=useRef(new Set<string>());
 const coldSelection=useRef<{role:string;platform:AiPlatformId}|null>(null);
 function hideKey(){
  revealVersion.current++;setRevealing(false);setRevealedKey('');setVisible(false);
 }
 useEffect(()=>{mounted.current=true;return()=>{mounted.current=false;generation.current++;revealVersion.current++}},[]);
 useEffect(()=>{
  function obscure(){
   hideKey();
   setDrafts(old=>Object.fromEntries(Object.entries(old).map(([key,d])=>[key,{...d,secret:''}])));
  }
  function onVisibility(){if(document.visibilityState==='hidden')obscure()}
  window.addEventListener('blur',hideKey);
  window.addEventListener('pagehide',obscure);
  document.addEventListener('visibilitychange',onVisibility);
  return()=>{
   window.removeEventListener('blur',hideKey);
   window.removeEventListener('pagehide',obscure);
   document.removeEventListener('visibilitychange',onVisibility);
  };
 },[]);
 useEffect(()=>{
  let active=true;
  const issued=++generation.current;
  const currentRead=()=>active&&issued===generation.current;
  const warmed=reload===0?saved:null;
  touchedRoles.current.clear();coldSelection.current=null;hideKey();
  setLoading(!warmed);setError('');setReadFailed(false);setUnknown(false);
  const storage=latest.current;
  void (async()=>{
   try{
    const settings=await readAiSettings(snapshot,storage);
    if(!currentRead())return;
    const refreshed=!warmed||warmed.revision!==settings.revision;
    if(warmed&&refreshed&&touchedRoles.current.size){
     hideKey();setReadFailed(true);setError('模型线路已更新，请重新读取设置。');return;
    }
    const editor=editorFrom(settings);
    const chosen=coldSelection.current;
    let initialRole=editor.role;
    let platform=editor.platform;
    if(chosen){
     initialRole=chosen.role;platform=chosen.platform;
     const info=aiRoles.find(info=>info.role===initialRole)!;
     const binding=editableBindings(settings.services).find(s=>s.role===initialRole&&platformOf(s.provider.provider,s.provider.endpoint)===platform);
     editor.drafts[initialRole]=presetDraft(info,platform,settings,binding);
    }
    setSaved(settings);setLoading(false);
    if(refreshed){hideKey();setDrafts(editor.drafts);setRole(initialRole);setBrowsePlatform(platform);}

    // Restore definitions are independent of reading the confirmed model settings.
    try{
     const definitions:PortableService[]=await storage?.readPending?.()??[];
     if(!currentRead()||!Array.isArray(definitions))return;
     const supported=definitions.filter(({role,provider,endpoint})=>supportsPreset(role,provider,endpoint));
     const untouched=stages.filter(stage=>!touchedRoles.current.has(stage.role)&&!editor.drafts[stage.role]?.credential);
     const updates=Object.fromEntries(untouched.flatMap(stage=>{
      const definition=serviceForStage(supported,stage);
      return definition?[[stage.role,pendingDraft(definition)]]:[];
     }));
     if(Object.keys(updates).length){
      setDrafts(old=>({...old,...updates}));
      const initial=updates[initialRole];
      if(initial&&!touchedRoles.current.size)setBrowsePlatform(platformOf(initial.provider,initial.endpoint)??aiPlatforms[0].id);
     }
    }catch{return}
   }catch{if(currentRead()){
    setLoading(false);
    if(!warmed){setReadFailed(true);setError(saved?'未能重新读取模型设置，当前显示上次确认的配置。':'模型设置读取失败，请重新读取。');}
   }}
  })();
  return()=>{active=false};
 },[scope]);
 const info=aiRoles.find(r=>r.role===role)!,draft=drafts[role],stage=stages.find(s=>s.role===role);
 const binding=saved&&stage?serviceForStage(editableBindings(saved.services),stage):undefined;
 const savedCredential=draft?.credential;
 const platform=browsePlatform;
 const platformKey=saved&&platformBinding(saved,platform);
 const matchesKey=(endpoint:string,reference:ProviderCredential)=>!!savedCredential&&endpoint===draft.endpoint&&credentialMatches(reference,savedCredential);
 const keyIsStored=!!(platformKey&&matchesKey(platformKey.endpoint,platformKey.credential)
  ||saved?.services.some(service=>matchesKey(service.provider.endpoint,service.credential)));
 const disabled=loading||busy||unknown||readFailed||!saved||store?.writable===false;
 const editingDisabled=disabled||testing;
 const outdatedPreset=draft&&platform==='OpenRouter'&&(info.legacy as readonly string[]).includes(draft.model);
 function patch(value:Partial<Draft>,keepDraftVisibility=false){touchedRoles.current.add(role);if(!keepDraftVisibility||revealing||revealedKey)hideKey();setError('');setDrafts(old=>({...old,[role]:{...old[role],...value}}))}
 function platformDraft(value:string,id:AiPlatformId):Draft{
  const item=aiRoles.find(r=>r.role===value)!;
  const prior=drafts[value];
  const existing=saved?.services.slice().reverse().find(s=>s.role===value&&platformOf(s.provider.provider,s.provider.endpoint)===id);
  const preset=presetDraft(item,id,saved??undefined,existing);
  return prior&&platformOf(prior.provider,prior.endpoint)===id?{...preset,model:prior.model}:preset;
 }
 function selectRole(value:string){
  if(busy||testing||unknown||readFailed||value===role&&(!loading||coldSelection.current))return;
  if(loading)coldSelection.current={role:value,platform};
  touchedRoles.current.add(value);hideKey();
  const next=platformDraft(value,platform);
  const secret=draft&&draft.provider===next.provider&&draft.endpoint===next.endpoint?draft.secret:'';
  setDrafts(old=>({...Object.fromEntries(Object.entries(old).map(([key,d])=>[key,{...d,secret:''}])),[value]:{...next,secret}}));
  setRole(value);setError('');
 }
 function selectPlatform(id:AiPlatformId){
  if(!draft||busy||testing||unknown||readFailed||id===platform)return;
  const target=id==='DeepSeek'&&!('deepseek' in info)?'preliminary':role;
  if(loading)coldSelection.current={role:target,platform:id};
  touchedRoles.current.add(target);hideKey();
  const next=platformDraft(target,id);
  setDrafts(old=>({...Object.fromEntries(Object.entries(old).map(([key,d])=>[key,{...d,secret:''}])),[target]:next}));
  setRole(target);setBrowsePlatform(id);setError('');
 }
 async function toggleKey(){
  if(editingDisabled||!draft||!saved)return;
  touchedRoles.current.add(role);
  if(visible||revealedKey||revealing){hideKey();return}
  if(draft.secret||!savedCredential){setVisible(true);return}
  if(!keyIsStored||!store?.reveal)return;
  const ticket=++revealVersion.current;
  setRevealing(true);setError('');
  try{
   const key=await store.reveal(savedCredential,saved.revision);
   if(!mounted.current||ticket!==revealVersion.current)return;
   if(typeof key!=='string'||!key)throw Error();
   setRevealedKey(key);
  }catch(failure){
   if(mounted.current&&ticket===revealVersion.current)setError(failure==='AI_CREDENTIAL_UNREADABLE'
    ?'无法读取本机已保存的 API Key。可重新填写并保存。'
    :'无法读取已保存的 API Key，请重新打开设置后核对。');
  }finally{
   if(mounted.current&&ticket===revealVersion.current)setRevealing(false);
  }
 }
 async function save(){
  if(editingDisabled||pending.current||!draft||!stage||!saved||!store)return;
  hideKey();
  if(!draft.provider.trim()||draft.provider!==draft.provider.trim()||!validAiEndpoint(draft.endpoint)||!draft.model.trim()||/[\s\x00-\x1f]/.test(draft.model)){setError('请填写服务商、有效 HTTPS 接口和准确模型标识。');return}
  const secret=draft.secret.trim();
  if(/^•+$/.test(secret)){setError('请填写实际的 API Key。');return}
  if(!secret&&(draft.secret||!draft.credential)){setError('请先填写此服务平台的 API Key。');return}
  const expected=current.current,version=++generation.current,isCurrent=()=>mounted.current&&current.current===expected&&generation.current===version;
  let sent=false;pending.current=true;setBusy(true);setError('');
  touchedRoles.current.add(role);
  try{
   let credential=draft.credential;
   if(secret){if(!writer)throw Error();credential=await writer(draft.provider,secret);if(!isCurrent())return;
    if(!credential||credential.provider!==draft.provider||!credential.owner||!credential.id||!Number.isSafeInteger(credential.version)||credential.version<1)throw Error();
   }
   if(!credential)throw Error();
   const replacement:SavedService={role:stage.role,display_model:stage.display_model,provider:{provider:draft.provider,endpoint:draft.endpoint,model_id:draft.model,verification:'configured'},credential};
   const services=[...saved.services.filter(s=>s.role!==stage.role),replacement];
   sent=true;const receipt=await store.save({revision:saved.revision,services});
   if(!isCurrent())return;
   if(!receipt||receipt.revision!==saved.revision+1||!Array.isArray(receipt.services)||receipt.services.length!==services.length||receipt.services.some((s,i)=>signature(s)!==signature(services[i])))throw Error();
   if(snapshot){snapshot.pending=undefined;snapshot.current={scope:cacheScope,settings:receipt};}
   setSaved(receipt);setDrafts(old=>Object.fromEntries(Object.entries(old).map(([key,d])=>[key,{...d,secret:'',credential:key===role?credential:d.credential}])));publishAiSettings(store.scope);
  }catch{
   if(isCurrent()){
    if(sent)patch({secret:''});
    setUnknown(sent);
    setError(sent?'保存结果待核对，请重新读取设置后再操作。':'密钥未能安全保存，请检查本机凭据存储后重试。');
   }
  }
  finally{pending.current=false;if(mounted.current)setBusy(false)}
 }
 function cancel(){
  if(!draft||editingDisabled)return;
  const boundPlatform=binding&&platformOf(binding.provider.provider,binding.provider.endpoint);
  const reset=presetDraft(info,boundPlatform??platform,saved??undefined,binding);
  patch(reset);
  setBrowsePlatform(platformOf(reset.provider,reset.endpoint)??platform);
 }
 const keyVisible=visible||!!revealedKey;
 const showSavedMask=keyIsStored&&!draft?.secret&&!revealedKey;
 const configured=same(binding,draft);
 const selectedPreset=platform==='DeepSeek'&&'deepseek' in info?info.deepseek:info.slug;
 const testService=configured?binding!:stage&&savedCredential&&keyIsStored&&!draft.secret&&draft.model===selectedPreset
  ?{...stage,provider:{provider:draft.provider,endpoint:draft.endpoint,model_id:draft.model,verification:'configured' as const},credential:savedCredential}
  :null;
 const canCancel=!!saved&&!configured&&(!!draft?.secret||!!binding);
 return <section className="ai-model-settings" aria-label="模型服务设置">
  {draft&&<fieldset id="ai-service-editor" className="ai-service-editor" aria-busy={loading||busy} disabled={busy||testing||unknown||readFailed}>
   <legend>模型设置</legend><div className="ai-model-heading"><h3 className="ai-section-title">服务商与模型</h3>{keyIsStored&&<span>服务商已配置</span>}</div>
   <div className="ai-provider-browser">
    <div className="ai-platform-rail" role="tablist" aria-label="服务平台" aria-orientation="vertical" onKeyDown={groupKeys}>{aiPlatforms.map(p=><button key={p.id} type="button" role="tab" aria-selected={platform===p.id} tabIndex={platform===p.id?0:-1} onClick={()=>selectPlatform(p.id)}><img src={`/ai-brands/${p.brand}.png`} alt=""/><span>{p.name}</span></button>)}</div>
    <div className="ai-platform-models" role="radiogroup" aria-label="设置模型" onKeyDown={groupKeys}>
     {aiRoles.filter(item=>platform!=='DeepSeek'||'deepseek' in item).map(item=><button key={item.role} type="button" role="radio" aria-label={`${item.model} · ${item.name}`} aria-checked={(!!saved||!!coldSelection.current)&&item.role===role} tabIndex={item.role===role?0:-1} className="ai-model-option" onClick={()=>selectRole(item.role)}><input type="radio" aria-hidden="true" readOnly checked={(!!saved||!!coldSelection.current)&&item.role===role} tabIndex={-1}/><span><strong>{item.model}</strong><small>{item.name}</small></span></button>)}
    </div>
   </div>
   {outdatedPreset&&<div className="ai-legacy-model"><span>{draft.model}</span><button type="button" className="ai-cancel-edit" disabled={editingDisabled} onClick={()=>patch({model:info.slug})}>使用最新预设</button></div>}
   <div className="ai-line-heading"><label className="ai-key-label" htmlFor="ai-provider-key">API Key</label>{keyIsStored&&<span id="ai-key-status">已保存</span>}</div>
   <div className="ai-key-field">
    <WorkspaceIcon name="key"/>
    <div className="ai-key-input">
     <input id="ai-provider-key" aria-label="API Key" aria-describedby={keyIsStored?'ai-key-status':undefined}
     type={keyVisible?'text':'password'} disabled={editingDisabled} readOnly={!!revealedKey}
     autoComplete="off" spellCheck={false} autoCapitalize="none"
     value={revealedKey||(showSavedMask?savedMask:draft.secret)} placeholder={keyIsStored||!saved?undefined:'填写此平台的 API Key'}
     onFocus={event=>{if(showSavedMask)event.currentTarget.select()}}
     onCopy={event=>{if(revealedKey||showSavedMask)event.preventDefault()}} onDragStart={event=>{if(revealedKey||showSavedMask)event.preventDefault()}}
     onChange={event=>patch({secret:showSavedMask?event.target.value.replaceAll('•',''):event.target.value},true)}/>
    </div>
    <button type="button" aria-label={keyVisible?'隐藏 API Key':revealing?'取消显示 API Key':'显示 API Key'}
     aria-pressed={keyVisible} disabled={editingDisabled||!!savedCredential&&(!keyIsStored||!store?.reveal)&&!draft.secret}
     onClick={()=>void toggleKey()}><WorkspaceIcon name={keyVisible?'eye-off':'eye'}/></button>
   </div>
   <AiConnectionTest compact onBusyChange={value=>{if(value)hideKey();setTesting(value)}} actions={<button type="button" className="ai-save-service" onClick={()=>void save()} disabled={editingDisabled||configured||!draft.model||(!draft.credential&&!draft.secret)}>{keyIsStored&&!draft.secret?'保存线路':'保存'}</button>} store={loading||readFailed?undefined:store?.connection} scope={store?.scope??''} revision={saved?.revision??0} enabled={!disabled} service={testService}/>
   {canCancel&&<button type="button" className="ai-cancel-edit" disabled={editingDisabled} onClick={cancel}>取消修改</button>}
  </fieldset>}
  {error&&<p role="alert" className="ai-model-error">{error}</p>}
  {(readFailed||unknown)&&<button type="button" disabled={busy} onClick={()=>setReload(v=>v+1)}>重新读取模型设置</button>}
 </section>;
}
