import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {researchBranch} from './researchPresentation';
import './research-decision-history.css';
export function ResearchDecisionSnapshotForm({publication,stage,context,reason,checked,busy,onStage,onContext,onChecked,onSave}:{publication:Record<string,any>;stage:string;context:string;reason:string;checked:boolean;busy:boolean;onStage:(value:string)=>void;onContext:(value:string)=>void;onChecked:(value:boolean)=>void;onSave:()=>void}){
 return <div className="research-decision-snapshot-form workspace-form-layout" role="group" aria-label="保存研究决策快照"><WorkspaceFormSection title="基于正式版本保存快照">
  <div className="research-decision-snapshot-summary"><WorkspaceRecordFields rows={[["引用正式版本",`版本 ${publication.version}`],["研究标题",publication.frozen_candidate.title],["分支",researchBranch(publication.frozen_candidate.branch)],["当时理由",reason.trim()?reason:'请先在上方填写人工发布／决策理由']]}/></div>
  <label>记录阶段<select aria-label="研究快照阶段" value={stage} onChange={e=>onStage(e.target.value)}><option value="plan">计划</option><option value="decision">决策</option></select></label>
  <label className="research-decision-context">当时上下文<textarea aria-label="研究决策上下文" value={context} onChange={e=>onContext(e.target.value)}/></label>
  <label><input aria-label="确认研究决策快照" type="checkbox" checked={checked} onChange={e=>onChecked(e.target.checked)}/>确认保存上述版本、理由和当时上下文</label>
  <WorkspaceFormActions><button disabled={busy||!checked||!reason.trim()||!context.trim()} onClick={onSave}>保存研究决策快照</button></WorkspaceFormActions>
 </WorkspaceFormSection></div>;
}
