import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import type {DisplayPreferences} from './SettingsIndex';
import {WorkspaceIcon} from './WorkspaceIcon';
import './appearance-confirmed.css';
import {AppSkinSetting} from './AppSkinPicker';
const themeLabels:Record<string,string>={orange:'橙色',green:'绿色',purple:'紫色',black:'黑色',blue:'蓝色',pink:'粉色',yellow:'黄色'};
export function AppearanceSettingsView({value,themes,onChange,onReset,error,onReportCurrency}:{value:DisplayPreferences;themes:Record<string,string>;onChange:(value:DisplayPreferences)=>void;onReset:()=>void;error:string;onReportCurrency?:()=>void}){
 return <div className="appearance-settings-view" aria-label="外观与行情">
  <AppSkinSetting value={value.skin} onChange={skin=>onChange({...value,skin})}/>
  <section className="appearance-setting-surface"><WorkspaceContentHeading title="主题色" icon="palette"/><div className="appearance-theme-choices" role="group" aria-label="主题色">{Object.entries(themeLabels).map(([id,label])=><button type="button" key={id} aria-pressed={value.theme===id} onClick={()=>onChange({...value,theme:id})}><span className="appearance-theme-dot" style={{color:themes[id]}} aria-hidden="true"/><span>{label}</span><span className="appearance-choice-check">{value.theme===id&&<WorkspaceIcon name="check"/>}</span></button>)}</div></section>
  <section className="appearance-setting-surface"><WorkspaceContentHeading title="界面密度" icon="sliders"/><div className="appearance-density-choices" role="group" aria-label="界面密度">{([['comfortable','标准'],['compact','紧凑']] as const).map(([id,label])=><button type="button" key={id} aria-pressed={value.density===id} onClick={()=>onChange({...value,density:id})}><span className={`appearance-density-icon ${id}`} aria-hidden="true"><i/><i/><i/></span><span>{label}</span><span className="appearance-choice-check">{value.density===id&&<WorkspaceIcon name="check"/>}</span></button>)}</div></section>
  <section className="appearance-setting-surface"><WorkspaceContentHeading title="涨跌颜色" icon="trend"/><div className="appearance-quote-choices" role="group" aria-label="涨跌颜色">{([['red','红涨绿跌'],['green','绿涨红跌']] as const).map(([id,label])=><button type="button" key={id} aria-pressed={value.up===id} onClick={()=>onChange({...value,up:id})}><span className="appearance-market-legend" aria-hidden="true"><span style={{color:id==='red'?'#e3444b':'#138872'}}>涨</span><span style={{color:id==='red'?'#138872':'#e3444b'}}>跌</span></span><span>{label}</span><span className="appearance-choice-check">{value.up===id&&<WorkspaceIcon name="check"/>}</span></button>)}</div></section>
  {onReportCurrency&&<button type="button" className="appearance-currency-entry" onClick={onReportCurrency}><WorkspaceIcon name="coins"/><span>报表币种</span><span aria-hidden="true">›</span></button>}
  <button className="appearance-reset" type="button" onClick={onReset}><WorkspaceIcon name="review"/><span>恢复默认外观</span></button>{error&&<p className="appearance-save-error" role="alert">{error}</p>}
 </div>;
}
