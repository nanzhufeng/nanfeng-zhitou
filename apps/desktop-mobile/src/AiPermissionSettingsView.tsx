import './ai-settings-layout.css';
import {WorkspaceIcon} from './WorkspaceIcon';

export function AiPermissionSettingsView({guest=false,blocked=false,ready=false,enabled=false,saving=false,disabled=false,error,onToggle}:{guest?:boolean;blocked?:boolean;ready?:boolean;enabled?:boolean;saving?:boolean;disabled?:boolean;error?:string;notice?:string;onToggle?:()=>void}){
 const known=!guest&&!blocked&&ready,checked=known&&enabled;
 const description=guest?'普通 AI 调用尚未接通，人工研究可继续使用。':blocked?'验证系统资产访问后读取':!ready?'尚未读取当前账号设置':saving?'正在保存设置…':'外发前确认，生成结果由你审阅';
 return <section className="ai-permission-surface preference-settings-card" aria-label="AI使用许可" aria-busy={saving||(!guest&&!blocked&&!ready)}>
  <div className="ai-permission-row"><WorkspaceIcon name="brain"/><div className="ai-permission-copy"><strong>AI 服务</strong><small>{description}</small></div><button type="button" role="switch" aria-label="允许 AI 分析" aria-checked={checked} disabled={disabled||!known||saving} onClick={()=>{if(known&&!disabled&&!saving)onToggle?.()}}><span/></button></div>
  {known&&error&&<p role="alert">{error}；设置未确认保存。</p>}
 </section>;
}
