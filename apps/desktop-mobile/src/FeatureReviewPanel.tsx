import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { type FeatureReviewChoice, type WorkspacePreferences } from './featureReviewCatalog';
import {browseFeatureReviews,featureReviewModules,type FeatureReviewModule} from './featureReviewBrowse';
import {featureReviewCopy} from './featureReviewCopy';
import {ResearchSelect} from './ResearchSelect';
import { validateFeatureReviewReceipt } from './featureReviewSave';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {WorkspaceListToolbar,WorkspaceListQuery,WorkspaceListEmpty} from './WorkspaceListLayout';
import './feature-review-confirmed.css';

export function FeatureReviewPanel({ preferences, disabled, onSave, showEngineering = false, onDirtyChange, readOnly = false,headingHidden=false }: {
  preferences?: WorkspacePreferences | null;
  disabled: boolean;
  onSave?: (value: WorkspacePreferences) => Promise<WorkspacePreferences>;
  showEngineering?: boolean;
  onDirtyChange?: (dirty: boolean) => void;
  readOnly?: boolean;
  headingHidden?:boolean;
}) {
  const [draft, setDraft] = useState<WorkspacePreferences | null>(preferences ?? null);
  const [dirty, setDirty] = useState(false);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState('');
  const [error, setError] = useState('');
  const [module,setModule]=useState<FeatureReviewModule|'all'>('all'),[query,setQuery]=useState('');
  const catalog=browseFeatureReviews(module,query,showEngineering);
  const alive = useRef(true);
  const accessGeneration = useRef(0);
  const hasPreferences=Boolean(preferences);
  useLayoutEffect(()=>{
    if(!readOnly&&hasPreferences)return;
    accessGeneration.current++;
    setDraft(null);setDirty(false);setSaving(false);setNotice('');setError('');
  },[readOnly,hasPreferences]);
  useEffect(() => { onDirtyChange?.(!readOnly && (dirty || saving)); }, [dirty, saving, onDirtyChange, readOnly]);
  useEffect(() => () => { onDirtyChange?.(false); }, [onDirtyChange]);
  useEffect(() => { alive.current = true; return () => { alive.current = false; }; }, []);
  useEffect(() => {
    if (!dirty && !saving && preferences && preferences.revision > (draft?.revision ?? -1)) setDraft(preferences);
  }, [preferences, dirty, saving, draft?.revision]);
  const conflict = Boolean(dirty && draft && preferences && preferences.revision > draft.revision);
  async function save() {
    if (readOnly || !draft || !onSave || disabled || saving || conflict) return;
    const generation=accessGeneration.current;
    setSaving(true); setError(''); setNotice('');
    try {
      const saved = validateFeatureReviewReceipt(await onSave(draft), draft.revision, draft.feature_review);
      if (!alive.current||generation!==accessGeneration.current) return;
      setDraft(saved); setDirty(false);
      setNotice(`功能审阅已保存 · 版本 ${saved.revision}。未删除数据或改变金融记录。`);
    } catch (failure) {
      if (alive.current&&generation===accessGeneration.current) setError(failure instanceof Error ? failure.message : String(failure));
    } finally { if (alive.current&&generation===accessGeneration.current) setSaving(false); }
  }
  return <section className="settings-card feature-review-panel workspace-form-layout" aria-label="功能审阅" data-readonly={readOnly||undefined}>
    {!headingHidden&&<h2>功能审阅</h2>}
    <p>{readOnly ? '只读审阅公共功能目录、建议入口与理由。验证身份并解锁资产后，可在原加密设置中记录本人的去留选择；此处不读取或展示私人选择。' : '记录功能去留与入口意见，保存到当前身份的加密设置。选择“暂缓使用”不会立即删除数据或隐藏功能；实际调整仍需单独落实。'}</p>
    {!readOnly && !preferences && <p>尚未读取当前身份设置，暂不能保存。设计预览不创建真实设置。</p>}
    <WorkspaceListToolbar className="feature-review-filters">
      <label className="feature-review-module-filter" data-review-module={module}>功能分类<ResearchSelect label="功能分类" value={module} onValueChange={value=>setModule(value as FeatureReviewModule|'all')}><option value="all">全部功能</option>{featureReviewModules.map(module=><option key={module.id} value={module.id}>{module.label}</option>)}</ResearchSelect></label>
      <WorkspaceListQuery label="搜索功能审阅" placeholder="搜索功能、入口或说明" value={query} onChange={value=>setQuery(value.slice(0,256))}/>
    </WorkspaceListToolbar>
    <p className="feature-review-result-count" aria-live="polite">显示 {catalog.count} 项，共 {catalog.total} 项</p>
    {!readOnly&&<div className="feature-review-save-area"><WorkspaceFormActions>
      <button type="button" disabled={disabled||saving||!draft||!onSave||!dirty||conflict} onClick={()=>void save()}>{saving?'正在保存功能审阅…':'保存功能审阅'}</button>
      {dirty&&<button type="button" disabled={disabled||saving||!preferences} onClick={()=>{setDraft(preferences??null);setDirty(false);setError('');setNotice('已放弃本次修改，使用最新已读设置。');}}>放弃修改，使用最新已读设置</button>}
    </WorkspaceFormActions>
      {conflict&&<p role="alert">设置已被另一操作更新。为避免覆盖，暂不能保存；请放弃本次修改并核对最新设置后重选。</p>}
      {error&&<p role="alert">{error} 本次选择仍保留，未报告保存成功。</p>}
      {notice&&<p role="status">{notice}</p>}
    </div>}
    <fieldset disabled={disabled || saving || !draft || !onSave}>
      {!catalog.count&&<WorkspaceListEmpty className="feature-review-empty" icon="search"><p>没有匹配的功能，试试其他分类或关键词。</p></WorkspaceListEmpty>}
      {catalog.groups.map(group=><section key={group.id} className="feature-review-group" aria-label={`${group.label}功能审阅`}><h3>{group.label}<small>{group.features.length} 项</small></h3>{group.features.map(feature => <div className="feature-review-row" data-feature-id={feature.id} key={feature.id}>
        <div><h4>{feature.name}</h4><p className="feature-review-entry">建议入口：{feature.entry}</p><details><summary>功能说明与入口建议</summary><p className="feature-review-description">{featureReviewCopy(feature,showEngineering).description}</p><p>建议入口：{feature.entry}</p><p>{featureReviewCopy(feature,showEngineering).reason}</p></details></div>
        {!readOnly && <label>你的决定<select aria-label={`${feature.name}的审阅决定`} value={draft?.feature_review[feature.id] ?? ''} onChange={event => {
          if (!draft) return;
          const choices = { ...draft.feature_review };
          if (event.target.value) choices[feature.id] = event.target.value as FeatureReviewChoice;
          else delete choices[feature.id];
          setDraft({ ...draft, feature_review: choices }); setDirty(true); setNotice(''); setError('');
        }}><option value="">待决定</option><option value="keep">保留</option><option value="adjust_entry">调整入口</option><option value="defer">暂缓使用</option></select></label>}
      </div>)}</section>)}
    </fieldset>
  </section>;
}
