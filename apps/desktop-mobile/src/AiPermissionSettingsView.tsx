import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './ai-settings-layout.css';
import {WorkspaceIcon} from './WorkspaceIcon';

export function AiPermissionSettingsView({guest=false,blocked=false,ready=false,enabled=false,saving=false,disabled=false,error,notice,onToggle}:{guest?:boolean;blocked?:boolean;ready?:boolean;enabled?:boolean;saving?:boolean;disabled?:boolean;error?:string;notice?:string;onToggle?:()=>void}){
 if(!guest&&!blocked)return <section className="ai-permission-surface preference-settings-card" aria-label="AI使用许可"><div className="ai-permission-row"><WorkspaceIcon name="brain"/><div className="ai-permission-copy"><strong>AI 服务</strong><small>{ready?'外发前确认，生成结果由你审阅':'请先读取当前账号设置'}</small></div><button type="button" role="switch" aria-label="允许 AI 分析" aria-checked={enabled} disabled={disabled||!ready||saving} onClick={onToggle}><span/></button></div>{error&&<p role="alert">{error}；设置未确认保存。</p>}</section>;
 return <section className="ai-permission-surface preference-settings-card workspace-form-layout" aria-label="AI使用许可">
  <WorkspaceContentHeading title={guest?'AI 服务':'AI使用许可'} icon="brain" description={guest?'普通 AI 调用尚未接通，人工研究可继续使用。':'AI结果需本人审阅，正式记录仍由本人确认。'}/>
  <WorkspaceRecordFields rows={guest?[["研究资料","不会自动发送研究正文或私人金融资料"]]:blocked?[["私人设置","尚未打开，验证系统资产访问后读取"]]:[["候选动作",!ready?'尚未读取':enabled?'已允许':'未允许']]}/>
  {!guest&&!blocked&&<>{ready&&!enabled&&<p>现有服务配置可只读核对。</p>}<WorkspaceFormActions><button type="button" disabled={disabled} onClick={onToggle}>{saving?'正在保存…':enabled?'关闭 AI 候选动作':'允许 AI 候选动作'}</button></WorkspaceFormActions>{!ready&&<p>尚未读取当前身份的加密设置，不能更改 AI 动作许可。</p>}{error&&<p role="alert">{error}；AI 设置未确认保存。</p>}{notice&&<p role="status">{notice}</p>}</>}
 </section>;
}
