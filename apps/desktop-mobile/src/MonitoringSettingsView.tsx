import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {useLayoutEffect,useRef,useState} from 'react';
import {useMobileBack} from './mobileBack';
import {WorkspaceIcon} from './WorkspaceIcon';
import {MonitoringRulesPanel,type MonitoringState,type MonitoringRequest} from './MonitoringRulesPanel';
import './monitoring-confirmed.css';
export function MonitoringSettingsView({onWatchlist,onMarket,onTasks,namespace='guest',sourceId='current',onStateChange,request,ruleVersion,updatedAt,testResult}:{onWatchlist:()=>void;onMarket:()=>void;onTasks:()=>void;namespace?:string;sourceId?:string;onStateChange?:(state:MonitoringState)=>void;request?:MonitoringRequest;ruleVersion?:string;updatedAt?:string;testResult?:string}){
 const [editing,setEditing]=useState(false),[summary,setSummary]=useState<{version?:string;updatedAt?:string}>({});
 const root=useRef<HTMLDivElement>(null),origin=useRef<{scope:string;scroll:number;trigger:HTMLButtonElement}|null>(null);
 const scope=JSON.stringify([namespace,sourceId]);
 function openRules(trigger:HTMLButtonElement){origin.current={scope,scroll:root.current?.closest<HTMLElement>('.investment-main')?.scrollTop??0,trigger};setEditing(true);}
 useLayoutEffect(()=>{
  const main=root.current?.closest<HTMLElement>('.investment-main');
  if(editing){if(main)main.scrollTop=0;root.current?.querySelector<HTMLHeadingElement>('.monitoring-rules-editor .workspace-content-heading h3')?.focus({preventScroll:true});return;}
  const previous=origin.current;origin.current=null;
  if(previous?.scope===scope&&previous.trigger.isConnected){if(main)main.scrollTop=previous.scroll;previous.trigger.focus({preventScroll:true});}
 },[editing,scope]);
 useMobileBack(editing,()=>setEditing(false),40,()=>Boolean(root.current?.checkVisibility({visibilityProperty:true})));
 const entry=(title:string,note:string,icon:Parameters<typeof WorkspaceIcon>[0]['name'],action:()=>void)=><button className="monitoring-metric-entry" type="button" onClick={action}><WorkspaceIcon name={icon}/><span><strong>{title}</strong><small>{note}</small></span><span className="monitoring-source-state">来源待核对</span><WorkspaceIcon name="arrow"/></button>;
 return <div ref={root} className="monitoring-settings-view workspace-form-layout"><section hidden={editing} className="monitoring-settings-surface"><WorkspaceContentHeading icon="building" title="指标来源"/><div className="monitoring-source-groups"><div><h3>公司指标</h3>{entry('盈利预期修正','目标财年、修正窗口及来源','trend',onWatchlist)}{entry('每股自由现金流质量','财务期间、每股口径及来源','coins',onWatchlist)}</div><div><h3>市场指标</h3>{entry('VIX','波动环境、历史窗口及来源','holdings',onMarket)}{entry('VXN','科技股波动、历史窗口及来源','trend',onMarket)}</div></div></section>
 <section className="monitoring-settings-surface"><div hidden={editing}><WorkspaceContentHeading icon="sliders" title="监测与提醒规则"/><dl className="monitoring-rule-status"><div><dt>阈值版本</dt><dd>{summary.version??ruleVersion??'尚未读取'}</dd></div><div><dt>最近更新</dt><dd>{summary.updatedAt??updatedAt??'尚未读取'}</dd></div><div><dt>监测结果</dt><dd>{testResult??'尚无结果'}</dd></div></dl><button type="button" className="monitoring-task-entry" onClick={event=>openRules(event.currentTarget)}><WorkspaceIcon name="sliders"/><span><strong>阈值与规则</strong><small>核对规则、开关与历史版本</small></span><WorkspaceIcon name="arrow"/></button><button type="button" className="monitoring-task-entry" onClick={onTasks}><WorkspaceIcon name="bell"/><span><strong>研究与估值跟踪任务</strong><small>查看本机已保存的任务与运行记录</small></span><WorkspaceIcon name="arrow"/></button></div>
 <div hidden={!editing}><MonitoringRulesPanel key={`${namespace}:${sourceId}`} namespace={namespace} sourceId={sourceId} request={request} onStateChange={onStateChange} onSummary={setSummary} onBack={()=>setEditing(false)}/></div></section></div>;
}
