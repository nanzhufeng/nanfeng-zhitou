import {serviceForStage,supportsPreset} from './aiServicePresets';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {createContext,useContext,useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {AiConnectionTest,type ConnectionStore} from './AiConnectionTest';
import type {PortableService} from './ConfigurationBackupPanel';
import {observeAiSettings} from './aiSettingsChanges';
export type ProviderCredential={owner:string;provider:string;id:string;version:number};
export type SaveProviderKey=(provider:string,secret:string)=>Promise<ProviderCredential>;
export const ProviderKeyContext=createContext<SaveProviderKey|undefined>(undefined);
export type Stage={role:string;display_model:string};
type Binding={provider:{provider:string;endpoint:string;model_id:string;verification:'configured'};credential:ProviderCredential};
export type ExternalConfiguration={stages:Binding[]};
export type SavedService=Binding&Stage;
export type ProviderKeyBinding={endpoint:string;credential:ProviderCredential};
export type ServiceSettings={revision:number;services:SavedService[];provider_keys?:ProviderKeyBinding[]};
export type ServiceSettingsStore={scope:string;writable?:boolean;read:()=>Promise<ServiceSettings>;reveal?:(reference:ProviderCredential,revision:number)=>Promise<string>;readPending?:()=>Promise<PortableService[]>;save:(value:ServiceSettings)=>Promise<ServiceSettings>;connection?:ConnectionStore;route?:(mode:string,risks:string[],includePreparation:boolean)=>Promise<Stage[]>};
export const ServiceSettingsContext=createContext<ServiceSettingsStore|undefined>(undefined);
type Draft={provider:string;endpoint:string;model:string;secret:string;credential:ProviderCredential|null};
const labels:Record<string,string>={'DeepSeek V4.1 Flash 1017':'DeepSeek Flash · 资料处理','DeepSeek V4 Pro 0813':'DeepSeek Pro · 初判','GPT-6.2 Sol':'Sol · 核心判断','GPT-6.1 Sol':'Sol · 核心判断','Claude Opus 5.5':'Opus · 独立复核','Claude Fable 5.2':'Fable · 手动极致','Claude Fable 5.1':'Fable · 手动极致','Grok 4.7':'Grok · 实时证据','DeepSeek V4 Flash':'DeepSeek Flash · 资料处理','DeepSeek V4 Pro':'DeepSeek Pro · 初判','GPT-5.6 Sol':'Sol · 核心判断','Claude Opus 5':'Opus · 独立复核','Claude Fable 5':'Fable · 手动极致','Grok 4.1 Fast':'Grok · 实时证据'};
export function AiServiceConfiguration({mode,risks,includePreparation,saveKey,onChange,loadRoute,compact=false}:{mode:string;risks:string[];includePreparation:boolean;saveKey?:SaveProviderKey;onChange:(config:ExternalConfiguration|null)=>void;loadRoute?:()=>Promise<Stage[]>;compact?:boolean}){
 const [route,setRoute]=useState<Stage[]>([]),[drafts,setDrafts]=useState<Draft[]>([]),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 const [saved,setSaved]=useState<ServiceSettings|null>(null);
 const [pending,setPending]=useState<PortableService[]>([]);
 const [saveUnknown,setSaveUnknown]=useState(false);
 const [readFailed,setReadFailed]=useState(false),[readRevision,setReadRevision]=useState(0);
 const store=useContext(ServiceSettingsContext);
 const storeRef=useRef(store);storeRef.current=store;
 const contextSave=useContext(ProviderKeyContext);const writer=saveKey??contextSave;
 const routeKey=JSON.stringify([mode,risks,includePreparation,store?.scope,store?.writable,readRevision]);
 const currentRoute=useRef(routeKey);currentRoute.current=routeKey;
 const mounted=useRef(true);useEffect(()=>{mounted.current=true;return()=>{mounted.current=false}},[]);
 useEffect(()=>observeAiSettings(scope=>{if(storeRef.current?.scope===scope)setReadRevision(v=>v+1)}),[]);
 useEffect(()=>{let active=true;setRoute([]);setDrafts([]);setSaved(null);setSaveUnknown(false);setReadFailed(false);onChange(null);setMessage('正在读取固定职责路由与本人已保存设置');
  const storage=storeRef.current;
  setPending([]);
  void Promise.all([loadRoute?loadRoute():storage?.route?storage.route(mode,risks,includePreparation):invoke<Stage[]>('identity_ai_route',{mode,risks,includePreparation}),storage?storage.read():Promise.resolve({revision:0,services:[]} as ServiceSettings),storage?.readPending?storage.readPending():Promise.resolve([] as PortableService[])]).then(([stages,settings,definitions])=>{if(active){
    if(!Array.isArray(definitions)||definitions.length>6||definitions.some(s=>!s||Object.keys(s).sort().join(',')!=='display_model,endpoint,model_id,provider,role'))throw Error();
    const services=compact?settings.services.filter(({role,provider})=>supportsPreset(role,provider.provider,provider.endpoint)):settings.services;
    setPending(definitions);setSaved({...settings,services});setRoute(stages);setDrafts(stages.map(s=>{const found=serviceForStage(services,s),unbound=serviceForStage(definitions,s);return found?{provider:found.provider.provider,endpoint:found.provider.endpoint,model:found.provider.model_id,secret:'',credential:found.credential}:unbound?{provider:unbound.provider,endpoint:unbound.endpoint,model:unbound.model_id,secret:'',credential:null}:{provider:'',endpoint:'',model:'',secret:'',credential:null}}));
    const selected=stages.map(s=>serviceForStage(services,s));
    if(selected.length&&selected.every(Boolean))onChange({stages:selected.map(s=>({provider:s!.provider,credential:s!.credential}))});
    setMessage(selected.length&&selected.every(Boolean)?'已配置 · 本人设置已回显，仅用于新任务；测试状态见逐职责安全回执，当前可调用性与凭据可读性未知。':'未配置 · 请填写实际服务并安全保存；连接尚未验证。');
  }}).catch(()=>{if(active){setReadFailed(true);setMessage('本人服务设置或职责路由读取失败；未应用缓存，请重新读取配置。')}});
  return()=>{active=false};
 },[routeKey,onChange,compact]);
 function update(index:number,patch:Partial<Draft>){onChange(null);setDrafts(old=>old.map((d,i)=>i===index?{...d,...patch}:d));}
 function cancelDraft(){if(!saved||busy||saveUnknown)return;
  const selected=route.map(s=>serviceForStage(saved.services,s));
  setDrafts(selected.map((s,i)=>{const unbound=serviceForStage(pending,route[i]);return s?{provider:s.provider.provider,endpoint:s.provider.endpoint,model:s.provider.model_id,secret:'',credential:s.credential}:unbound?{provider:unbound.provider,endpoint:unbound.endpoint,model:unbound.model_id,secret:'',credential:null}:{provider:'',endpoint:'',model:'',secret:'',credential:null}}));
  onChange(selected.length&&selected.every(Boolean)?{stages:selected.map(s=>({provider:s!.provider,credential:s!.credential}))}:null);
  setMessage('已放弃服务草稿，原配置未变；已安全保存的凭据版本仍留本机，不发送请求。');
 }
 async function save(index:number){const d=drafts[index];if(!writer||store?.writable===false)return;const expected=routeKey;setBusy(true);setMessage('正在安全保存凭据');
  // Move the secret out of the rendered draft before awaiting Native. No raw error output.
  const secret=d.secret;update(index,{secret:'',credential:null});
  try{const reference=await writer(d.provider,secret);if(!mounted.current||currentRoute.current!==expected)return;if(reference.provider!==d.provider||!reference.owner||!reference.id||reference.version<1)throw Error();update(index,{credential:reference});setMessage('凭据已在系统安全存储读回；点击“将逐职责配置用于新任务”保存服务设置。');}
  catch{if(mounted.current&&currentRoute.current===expected)setMessage('未取得系统安全保存与读回回执；配置未生效。请核对系统凭据存储后重新填写。');}
  finally{if(mounted.current)setBusy(false)}
 }
 async function freeze(){if(store?.writable===false||saveUnknown)return;const expected=routeKey;let sent=false;try{
   const stages=drafts.map(d=>{const url=new URL(d.endpoint);if(!d.credential||url.protocol!=='https:'||url.username||url.password||url.search||url.hash||!url.pathname.endsWith('/chat/completions')||!d.model.trim()||/\s/.test(d.model))throw Error();return {provider:{provider:d.provider,endpoint:d.endpoint,model_id:d.model,verification:'configured' as const},credential:d.credential};});
   if(!stages.length||!saved)throw Error();setBusy(true);onChange(null);
   if(store){const replacements=stages.map((s,i)=>({...s,role:route[i].role,display_model:route[i].display_model}));
     const services=[...saved.services.filter(s=>!replacements.some(v=>v.role===s.role)),...replacements];
     sent=true;const receipt=await store.save({revision:saved.revision,services});
     const signature=(s:SavedService)=>JSON.stringify([s.role,s.display_model,s.provider?.provider,s.provider?.endpoint,s.provider?.model_id,s.provider?.verification,s.credential?.owner,s.credential?.provider,s.credential?.id,s.credential?.version]);
     if(!receipt||receipt.revision!==saved.revision+1||!Array.isArray(receipt.services)||receipt.services.length!==services.length||receipt.services.some((s,i)=>signature(s)!==signature(services[i])))throw Error();
     if(!mounted.current||currentRoute.current!==expected)return;setSaved(receipt);setPending(old=>old.filter(p=>!replacements.some(v=>v.role===p.role&&v.display_model===p.display_model)));
   }
   if(!mounted.current||currentRoute.current!==expected)return;
   onChange({stages});setMessage(store?'已配置 · 本人服务设置已保存，仅影响新任务；测试状态见逐职责安全回执，保存操作未发送请求。':'逐职责配置已备妥，仅在创建新任务时冻结；还未发送请求。');
  }catch{if(mounted.current&&currentRoute.current===expected){onChange(null);setSaveUnknown(sent);setMessage(sent?'服务设置保存结果待核对：未取得完整同内容回执。请重新打开读取当前设置，核对前禁止再次保存。':'服务设置未生效：请核对完整配置、凭据可读性与设置版本；尚未发送保存。')}}finally{if(mounted.current)setBusy(false)}}
 if(compact)return <section className="ai-route-summary" aria-label="本次分析模型">{route.map(stage=>{const service=saved?serviceForStage(saved.services,stage):undefined;return <p key={stage.role}>{labels[stage.display_model]??stage.display_model} · {service?`${service.provider.provider} / ${service.provider.model_id}`:'待配置，请在上方模型设置中保存'}</p>})}{readFailed&&<><p role="alert">模型配置读取失败。</p><button type="button" onClick={()=>setReadRevision(v=>v+1)}>重新读取服务配置</button></>}</section>;
 return <section className="ai-service-configuration workspace-form-layout" aria-label="AI服务与逐职责配置"><p>密钥仅存本机系统安全存储，业务库只保存引用。职责名称不代表服务当前可用；实际模型标识须按本人权限核对，费用未知。</p>{pending.length>0&&<div role="status"><p>恢复定义待绑定 {pending.length} 项：尚无本机凭据和连接验证；不会自动启用 AI。绑定须本人明确允许 AI、保存本机凭据并确认原服务设置。</p><details className="ai-pending-bindings"><WorkspaceDisclosureSummary>待绑定服务详情</WorkspaceDisclosureSummary>{pending.map(p=><p key={`${p.role}:${p.display_model}`}>{p.role} · {p.display_model} · {p.provider} · {p.endpoint} · {p.model_id}</p>)}</details></div>}{store?.writable===false&&<p>AI 已关闭：本人已存设置可只读回显；不会发送请求。</p>}{route.map((s,i)=>{const d=drafts[i];return <fieldset key={i} disabled={busy||saveUnknown||store?.writable===false}><legend>{labels[s.display_model]??s.display_model}</legend><WorkspaceFormSection title="服务参数">
  <label>服务商<input aria-label={`AI服务商${i}`} value={d.provider} onChange={e=>update(i,{provider:e.target.value,credential:null,secret:''})}/></label>
  <label>接口地址（HTTPS）<input aria-label={`AI端点${i}`} value={d.endpoint} onChange={e=>update(i,{endpoint:e.target.value})} placeholder="已获授权的 /chat/completions 地址"/></label>
  <label>实际模型标识<input aria-label={`AI实际模型${i}`} value={d.model} onChange={e=>update(i,{model:e.target.value})}/></label>
  <label>访问密钥<input aria-label={`AI密钥${i}`} type="password" autoComplete="off" value={d.secret} onChange={e=>update(i,{secret:e.target.value,credential:null})}/></label>
  </WorkspaceFormSection><WorkspaceFormActions><button type="button" disabled={!writer||!d.provider.trim()||!d.secret||!!d.credential} onClick={()=>void save(i)}>安全保存本机凭据 · 职责 {i+1}</button></WorkspaceFormActions>
  <p>{d.credential?`已保存凭据引用 · 版本 ${d.credential.version}；已配置不等于已验证响应`:'尚未取得安全凭据引用'}</p>
  <AiConnectionTest store={store?.connection} scope={store?.scope??''} revision={saved?.revision??0} enabled={store?.writable!==false&&!busy} service={saved?.services.find(v=>v.role===s.role&&v.display_model===s.display_model&&v.provider.provider===d.provider&&v.provider.endpoint===d.endpoint&&v.provider.model_id===d.model&&JSON.stringify(v.credential)===JSON.stringify(d.credential))??null}/></fieldset>})}
  <WorkspaceFormActions><button type="button" disabled={busy||saveUnknown||store?.writable===false||!saved||!route.length||drafts.some(d=>!d.credential)} onClick={()=>void freeze()}>将逐职责配置用于新任务</button><button type="button" disabled={busy||saveUnknown||store?.writable===false||!saved||!route.length} onClick={cancelDraft}>放弃服务修改，使用最新已读设置</button></WorkspaceFormActions><p role="status">{message}</p>{(readFailed||saveUnknown)&&<WorkspaceFormActions><button type="button" disabled={busy} onClick={()=>setReadRevision(value=>value+1)}>重新读取服务配置</button></WorkspaceFormActions>}</section>;
}
