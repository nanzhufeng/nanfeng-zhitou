import {useContext,useEffect,useRef,useState,type KeyboardEvent} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {ProviderKeyContext,ServiceSettingsContext,type ProviderCredential,type SavedService,type ServiceSettings,type Stage} from './AiServiceConfiguration';
import {AiConnectionTest} from './AiConnectionTest';
import {WorkspaceIcon} from './WorkspaceIcon';
import {aiPlatforms,aiRoles,serviceForStage,platformOf,validAiEndpoint} from './aiServicePresets';
import './ai-model-settings.css';
import {publishAiSettings} from './aiSettingsChanges';

type Draft={provider:string;endpoint:string;model:string;secret:string;credential:ProviderCredential|null};
const signature=(service:SavedService)=>JSON.stringify([service.role,service.display_model,service.provider.provider,service.provider.endpoint,service.provider.model_id,service.provider.verification,service.credential.owner,service.credential.provider,service.credential.id,service.credential.version]);
const same=(service:SavedService|undefined,draft:Draft)=>!!service&&service.provider.provider===draft.provider&&service.provider.endpoint===draft.endpoint&&service.provider.model_id===draft.model&&JSON.stringify(service.credential)===JSON.stringify(draft.credential)&&!draft.secret;
function groupKeys(event:KeyboardEvent<HTMLElement>){
 if(!['ArrowLeft','ArrowRight','ArrowUp','ArrowDown','Home','End'].includes(event.key))return;
 const buttons=Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>('button:not(:disabled)'));
 const at=buttons.indexOf(document.activeElement as HTMLButtonElement);if(at<0||!buttons.length)return;
 event.preventDefault();const next=event.key==='Home'?0:event.key==='End'?buttons.length-1:(at+(['ArrowLeft','ArrowUp'].includes(event.key)?-1:1)+buttons.length)%buttons.length;
 buttons[next].click();buttons[next].focus();
}
export function AiModelSettings(){
 const store=useContext(ServiceSettingsContext);
 return <AiModelSettingsScope key={JSON.stringify([store?.scope,store?.writable])}/>;
}
function AiModelSettingsScope(){
 const store=useContext(ServiceSettingsContext),writer=useContext(ProviderKeyContext);
 const latest=useRef(store);latest.current=store;
 const [saved,setSaved]=useState<ServiceSettings|null>(null),[stages,setStages]=useState<Stage[]>([]),[drafts,setDrafts]=useState<Record<string,Draft>>({});
 const [role,setRole]=useState('preliminary'),[busy,setBusy]=useState(false),[error,setError]=useState(''),[readFailed,setReadFailed]=useState(false),[unknown,setUnknown]=useState(false),[reload,setReload]=useState(0),[visible,setVisible]=useState(false);
 const [browsePlatform,setBrowsePlatform]=useState('OpenRouter');
 const [testing,setTesting]=useState(false);
 const mounted=useRef(true),pending=useRef(false),generation=useRef(0);
 const scope=`${store?.scope}:${store?.writable}:${reload}`,current=useRef(scope);current.current=scope;
 useEffect(()=>{mounted.current=true;return()=>{mounted.current=false;generation.current++}},[]);
 useEffect(()=>{
  let active=true;generation.current++;setSaved(null);setStages([]);setDrafts({});setError('');setReadFailed(false);setUnknown(false);setVisible(false);
  const storage=latest.current;
  const route=(mode:string,preparation=false)=>storage?.route?storage.route(mode,[],preparation):invoke<Stage[]>('identity_ai_route',{mode,risks:[],includePreparation:preparation});
  void Promise.all([storage?storage.read():Promise.reject(Error()),storage?.readPending?.()??Promise.resolve([]),Promise.all([route('manual_quick',true),route('manual_standard'),route('manual_deep'),route('manual_extreme'),route('realtime_sentiment')])]).then(([settings,definitions,routes])=>{
   if(!active)return;
   const unique=aiRoles.map(info=>routes.flat().find(s=>s.role===info.role&&s.display_model===info.model));
   if(unique.some(s=>!s)||!Array.isArray(settings.services)||!Number.isSafeInteger(settings.revision)||settings.revision<0)throw Error();
   const next:Record<string,Draft>={};
   for(const stage of unique as Stage[]){
    const found=serviceForStage(settings.services,stage),definition=serviceForStage(definitions,stage);
    // Keep existing and restored custom bindings byte-for-byte. Never guess a replacement.
    next[stage.role]=found?{provider:found.provider.provider,endpoint:found.provider.endpoint,model:found.provider.model_id,secret:'',credential:found.credential}:definition?{provider:definition.provider,endpoint:definition.endpoint,model:definition.model_id,secret:'',credential:null}:{provider:'OpenRouter',endpoint:aiPlatforms[0].endpoint,model:aiRoles.find(r=>r.role===stage.role)!.slug,secret:'',credential:settings.services.find(s=>s.provider.provider==='OpenRouter'&&s.provider.endpoint===aiPlatforms[0].endpoint)?.credential??null};
   }
   setStages(unique as Stage[]);setSaved(settings);setDrafts(next);setBrowsePlatform(platformOf(next.preliminary.provider,next.preliminary.endpoint));setRole('preliminary');
  }).catch(()=>{if(active){setReadFailed(true);setError('模型设置读取失败，请重新读取。')}});
  return()=>{active=false};
 },[scope]);
 const info=aiRoles.find(r=>r.role===role)!,draft=drafts[role],stage=stages.find(s=>s.role===role);
 const binding=saved&&stage?serviceForStage(saved.services,stage):undefined;
 const platform=browsePlatform;
 const disabled=busy||unknown||readFailed||!saved||store?.writable===false;
 const editingDisabled=disabled||testing;
 const outdatedPreset=draft&&platform==='OpenRouter'&&(info.legacy as readonly string[]).includes(draft.model);
 function patch(value:Partial<Draft>){setError('');setDrafts(old=>({...old,[role]:{...old[role],...value}}))}
 function platformDraft(value:string,id:string):Draft{
  const preset=aiPlatforms.find(p=>p.id===id)!,item=aiRoles.find(r=>r.role===value)!;
  const prior=drafts[value];
  const shared=saved?.services.find(s=>s.provider.provider===(prior&&platformOf(prior.provider,prior.endpoint)===id?prior.provider:id)&&s.provider.endpoint===(prior&&platformOf(prior.provider,prior.endpoint)===id?prior.endpoint:preset.endpoint))?.credential??null;
  if(prior&&platformOf(prior.provider,prior.endpoint)===id)return {...prior,credential:prior.credential??shared,secret:''};
  const existing=saved?.services.find(s=>s.role===value&&platformOf(s.provider.provider,s.provider.endpoint)===id);
  return existing?{provider:existing.provider.provider,endpoint:existing.provider.endpoint,model:existing.provider.model_id,secret:'',credential:existing.credential}:{provider:id==='custom'?'':id,endpoint:preset.endpoint,model:id==='OpenRouter'?item.slug:id==='DeepSeek'&&'deepseek' in item?item.deepseek:'',secret:'',credential:shared};
 }
 function selectRole(value:string){if(busy||testing||unknown||readFailed||!saved||value===role)return;const next=platformDraft(value,platform);const secret=draft&&draft.provider===next.provider&&draft.endpoint===next.endpoint?draft.secret:'';setDrafts(old=>({...Object.fromEntries(Object.entries(old).map(([key,d])=>[key,{...d,secret:''}])),[value]:{...next,secret}}));setRole(value);setVisible(false);setError('')}
 function selectPlatform(id:string){
  if(!draft||busy||testing||unknown||readFailed||!saved)return;
  if(id===platform)return;
  const target=id==='DeepSeek'&&!('deepseek' in info)?'preliminary':role;
  const next=platformDraft(target,id);setDrafts(old=>({...Object.fromEntries(Object.entries(old).map(([key,d])=>[key,{...d,secret:''}])),[target]:next}));setRole(target);setBrowsePlatform(id);setError('');setVisible(false);
 }
 async function save(){
  if(editingDisabled||pending.current||!draft||!stage||!saved||!store)return;
  if(!draft.provider.trim()||draft.provider!==draft.provider.trim()||!validAiEndpoint(draft.endpoint)||!draft.model.trim()||/[\s\x00-\x1f]/.test(draft.model)){setError('请填写服务商、有效 HTTPS 接口和准确模型标识。');return}
  if(!draft.secret&&!draft.credential){setError('请先填写此服务平台的 API Key。');return}
  const expected=current.current,version=generation.current,isCurrent=()=>mounted.current&&current.current===expected&&generation.current===version;
  let sent=false;pending.current=true;setBusy(true);setError('');setVisible(false);
  const secret=draft.secret;patch({secret:''});
  try{
   let credential=draft.credential;
   if(secret){if(!writer)throw Error();credential=await writer(draft.provider,secret);if(!isCurrent())return;
    if(!credential||credential.provider!==draft.provider||!credential.owner||!credential.id||!Number.isSafeInteger(credential.version)||credential.version<1)throw Error();
    setDrafts(old=>({...old,[role]:{...old[role],credential,secret:''}}));
   }
   if(!credential)throw Error();
   const replacement:SavedService={role:stage.role,display_model:stage.display_model,provider:{provider:draft.provider,endpoint:draft.endpoint,model_id:draft.model,verification:'configured'},credential};
   const services=[...saved.services.filter(s=>s.role!==stage.role),replacement];
   sent=true;const receipt=await store.save({revision:saved.revision,services});
   if(!isCurrent())return;
   if(!receipt||receipt.revision!==saved.revision+1||!Array.isArray(receipt.services)||receipt.services.length!==services.length||receipt.services.some((s,i)=>signature(s)!==signature(services[i])))throw Error();
   setSaved(receipt);setDrafts(old=>Object.fromEntries(Object.entries(old).map(([key,d])=>[key,{...d,secret:'',credential:key===role?credential:!d.credential&&d.provider===draft.provider?credential:d.credential}])));publishAiSettings(store.scope);
  }catch{if(isCurrent()){setUnknown(sent);setError(sent?'保存结果待核对，请重新读取设置后再操作。':'密钥未能安全保存，请检查本机凭据存储后重试。')}}
  finally{pending.current=false;if(mounted.current)setBusy(false)}
 }
 function cancel(){if(!draft||editingDisabled)return;const preset=aiPlatforms[0];patch(binding?{provider:binding.provider.provider,endpoint:binding.provider.endpoint,model:binding.provider.model_id,credential:binding.credential,secret:''}:{provider:preset.id,endpoint:preset.endpoint,model:info.slug,credential:saved?.services.find(s=>s.provider.provider===preset.id&&s.provider.endpoint===preset.endpoint)?.credential??null,secret:''});setBrowsePlatform(binding?platformOf(binding.provider.provider,binding.provider.endpoint):preset.id);setVisible(false)}
 return <section className="ai-model-settings" aria-label="模型服务设置">
  {store?.writable===false&&<p className="ai-model-warning">AI 已关闭，请在上方权限中启用后配置。</p>}
  {draft&&<fieldset id="ai-service-editor" className="ai-service-editor" disabled={busy||testing||unknown||readFailed}>
   <legend>模型设置</legend><h3 className="ai-section-title">服务商与模型</h3>
   <div className="ai-provider-browser">
    <div className="ai-platform-rail" role="tablist" aria-label="服务平台" aria-orientation="vertical" onKeyDown={groupKeys}>{aiPlatforms.map(p=><button key={p.id} type="button" role="tab" aria-selected={platform===p.id} tabIndex={platform===p.id?0:-1} onClick={()=>selectPlatform(p.id)}>{p.brand?<img src={`/ai-brands/${p.brand}.png`} alt=""/>:<WorkspaceIcon name="settings"/>}<span>{p.name}</span></button>)}</div>
    <div className="ai-platform-models" role="radiogroup" aria-label="设置模型" onKeyDown={groupKeys}>
     {aiRoles.filter(item=>platform!=='DeepSeek'||'deepseek' in item).map(item=><button key={item.role} type="button" role="radio" aria-label={`${item.model} · ${item.name}`} aria-checked={item.role===role} tabIndex={item.role===role?0:-1} className="ai-model-option" onClick={()=>selectRole(item.role)}><input type="radio" aria-hidden="true" readOnly checked={item.role===role} tabIndex={-1}/><span><strong>{item.model}</strong><small>{item.purpose}</small></span></button>)}
    </div>
   </div>
   <div className="ai-line-heading"><h3 className="ai-section-title">线路配置</h3>{!same(binding,draft)&&<button type="button" className="ai-cancel-edit" onClick={cancel}>取消修改</button>}</div>
   <div className="ai-provider-line">{aiPlatforms.find(p=>p.id===platform)?.brand?<img src={`/ai-brands/${aiPlatforms.find(p=>p.id===platform)!.brand}.png`} alt=""/>:<WorkspaceIcon name="settings"/>}<strong>{platform==='custom'?(draft.provider||'自定义服务'):platform}</strong><span>{info.name} · {same(binding,draft)?'已配置':draft.credential||draft.secret?'待保存':'待配置'}</span></div>
   <p className="ai-current-model">{draft.model}</p>{outdatedPreset&&<button type="button" className="ai-cancel-edit" disabled={editingDisabled} onClick={()=>patch({model:info.slug})}>使用最新预设</button>}
   {platform==='custom'&&<div className="ai-custom-fields"><label>服务商<input disabled={editingDisabled} aria-label="自定义服务商" value={draft.provider} onChange={e=>patch({provider:e.target.value,credential:null,secret:''})}/></label><label>接口地址<input disabled={editingDisabled} aria-label="自定义接口地址" value={draft.endpoint} placeholder="https://…/v1/chat/completions" onChange={e=>patch({endpoint:e.target.value})}/></label><label>模型标识<input disabled={editingDisabled} aria-label="自定义模型标识" value={draft.model} onChange={e=>patch({model:e.target.value})}/></label></div>}
   <label className="ai-key-label" htmlFor="ai-provider-key">API Key</label><div className="ai-key-field"><WorkspaceIcon name="key"/><input id="ai-provider-key" aria-label="API Key" type={visible?'text':'password'} disabled={editingDisabled} autoComplete="off" spellCheck={false} value={draft.secret} placeholder={draft.credential?'••••••••••••••••••••••••':'填写此平台的 API Key'} onChange={e=>patch({secret:e.target.value})}/><button type="button" aria-label={visible?'隐藏 API Key':'显示 API Key'} aria-pressed={visible} onClick={()=>setVisible(v=>!v)}><WorkspaceIcon name={visible?'eye-off':'eye'}/></button></div>
   <AiConnectionTest compact onBusyChange={setTesting} actions={<button type="button" className="ai-save-service" onClick={()=>void save()} disabled={editingDisabled||same(binding,draft)||!draft.model||(!draft.credential&&!draft.secret)}>保存</button>} store={store?.connection} scope={store?.scope??''} revision={saved?.revision??0} enabled={!disabled&&same(binding,draft)} service={same(binding,draft)?binding!:null}/>
  </fieldset>}
  {error&&<p role="alert" className="ai-model-error">{error}</p>}
  {(readFailed||unknown)&&<button type="button" disabled={busy} onClick={()=>setReload(v=>v+1)}>重新读取模型设置</button>}
 </section>;
}
